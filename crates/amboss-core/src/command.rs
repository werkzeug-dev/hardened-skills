// SPDX-License-Identifier: AGPL-3.0-or-later
//! Shell commands as the contract sees them (README "Tools"): shell lines split into
//! argv, wrappers unwrapped to the command they run, patterns matched against argv, and the
//! capability a command needs, from the conformance suite's command list.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use serde_json::Value;

const COMMAND_LIST: &str =
    include_str!("../../../contract/0.6.0/conformance/lists/command-capabilities.json");

/// How the contract sees one command (an argv, after unwrapping).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Class {
    /// Named by the vocabulary: needs these capabilities as `(field, value)`. `forge` values are
    /// `services.forge.access`.
    Needs(Vec<(String, String)>),
    /// No capability grants it (publishing, privilege changes, escapes, `git config`).
    Never,
    /// A program the vocabulary names, with a subcommand no capability covers.
    Uncovered,
    /// Anything else: allowed by a `tools` pattern or `run: project-code`.
    Plain,
}

#[derive(Debug)]
struct Entry {
    /// Program and non-option words; `*` is one argument, `**` any number.
    argv: Vec<String>,
    /// Options (`-x`, `--opt`) that must appear anywhere in the arguments.
    options: Vec<String>,
    needs: Vec<(String, String)>,
    never: bool,
}

static ENTRIES: LazyLock<Vec<Entry>> = LazyLock::new(|| {
    let list: Value = serde_json::from_str(COMMAND_LIST).expect("command list is JSON");
    let strings = |v: &Value| -> Vec<String> {
        v.as_array()
            .into_iter()
            .flatten()
            .filter_map(|s| s.as_str().map(str::to_owned))
            .collect()
    };
    list["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .map(|e| {
            let needs = strings(&e["needs"]);
            let (options, argv) = strings(&e["argv"])
                .into_iter()
                .enumerate()
                .partition(|(i, w)| *i > 0 && w.starts_with('-'));
            let words = |v: Vec<(usize, String)>| v.into_iter().map(|(_, w)| w).collect();
            Entry {
                argv: words(argv),
                options: words(options),
                never: needs.iter().any(|n| n == "never"),
                needs: needs
                    .iter()
                    .filter_map(|n| n.split_once(':'))
                    .map(|(f, v)| (f.to_string(), v.to_string()))
                    .collect(),
            }
        })
        .collect()
});

/// The capability `argv` needs.
#[must_use]
pub fn classify(argv: &[String]) -> Class {
    let Some((plain, options)) = canonical(argv) else {
        return Class::Never;
    };
    let best = ENTRIES
        .iter()
        .filter(|e| {
            words_match(&e.argv, &plain) && e.options.iter().all(|o| has_option(&options, o))
        })
        // The most specific entry wins; on a tie, `never`.
        .max_by_key(|e| (e.argv.len() + e.options.len(), e.never));
    match best {
        Some(e) if e.never => Class::Never,
        Some(e) => Class::Needs(e.needs.clone()),
        None if ENTRIES.iter().any(|e| e.argv.first() == plain.first()) => Class::Uncovered,
        None => Class::Plain,
    }
}

/// `argv` as entries see it: the program by its name and its non-option words in order, and
/// separately its options (everything after `--` is a word). Dropped first: `git`'s harmless
/// global options (`git -C x --no-pager log` → `git log`) and the forge CLIs' project options
/// (`gh pr -R o/r merge` → `gh pr merge`). `None` for `git` with any other global option (`-c`,
/// `--config-env`, `--exec-path`, …): they override configuration and are never granted.
fn canonical(argv: &[String]) -> Option<(Vec<String>, Vec<String>)> {
    let Some(first) = argv.first() else {
        return Some((Vec::new(), Vec::new()));
    };
    let program = program_name(first);
    let mut rest = argv[1..].iter().peekable();
    if program == "git" {
        while let Some(w) = rest.next_if(|w| w.starts_with('-')) {
            match w.as_str() {
                "-C" | "--git-dir" | "--work-tree" => {
                    rest.next();
                }
                "--no-pager" | "--no-optional-locks" | "-P" => {}
                _ => return None,
            }
        }
    }
    let project: &[&str] = match program {
        "gh" => &["-R", "--repo", "--hostname"],
        "glab" => &["-R", "--repo"],
        "tea" => &[
            "-r", "--repo", "-R", "--remote", "-l", "--login", "-o", "--output",
        ],
        _ => &[],
    };
    let (mut plain, mut options, mut end) = (vec![program.to_string()], Vec::new(), false);
    while let Some(w) = rest.next() {
        if end || w == "-" || !w.starts_with('-') {
            plain.push(w.clone());
        } else if w == "--" {
            end = true;
        } else if project.contains(&w.as_str()) {
            rest.next();
        } else if !project.iter().any(|o| {
            // `--repo=o/r`, `-Ro/r`
            w.strip_prefix(o)
                .is_some_and(|v| v.starts_with('=') || !o.starts_with("--"))
        }) {
            options.push(w.clone());
        }
    }
    Some((plain, options))
}

/// Entry words against argument words: literal, `*` one word, `**` any number; a prefix.
fn words_match(pattern: &[String], args: &[String]) -> bool {
    match pattern.split_first() {
        None => true,
        Some((p, rest)) if p == "**" => (0..=args.len()).any(|i| words_match(rest, &args[i..])),
        Some((p, rest)) => args
            .split_first()
            .is_some_and(|(a, tail)| (p == "*" || p == a) && words_match(rest, tail)),
    }
}

/// Whether `options` has `option`: `-x` also inside a cluster (`-ix`), `--opt` also as
/// `--opt=value` or an abbreviation (`--ex`), as git accepts them.
fn has_option(options: &[String], option: &str) -> bool {
    options.iter().any(
        |w| match (option.strip_prefix("--"), w.strip_prefix("--")) {
            (Some(long), Some(given)) => {
                let given = given.split('=').next().unwrap_or(given);
                !given.is_empty() && long.starts_with(given)
            }
            (None, None) => w[1..].contains(&option[1..]),
            _ => false,
        },
    )
}

/// `/usr/bin/git` → `git`.
#[must_use]
pub fn program_name(word: &str) -> &str {
    word.rsplit('/').next().unwrap_or(word)
}

/// Whether `argv` matches a `commands` pattern: words are literal, `*` is exactly one argument,
/// a final `**` any number of remaining arguments. A program given as a path matches only if it
/// is the program `resolve` finds for the pattern's name.
pub fn matches(pattern: &str, argv: &[String], resolve: &dyn Fn(&str) -> Option<PathBuf>) -> bool {
    let pat: Vec<&str> = pattern.split(' ').collect();
    let (Some(program), Some(given)) = (pat.first(), argv.first()) else {
        return false;
    };
    let same_program = if given.contains('/') {
        let given = Path::new(given);
        let given = given.canonicalize().unwrap_or_else(|_| given.to_path_buf());
        resolve(program).is_some_and(|p| p == given)
    } else {
        given == program
    };
    same_program && rest_matches(&pat[1..], &argv[1..])
}

fn rest_matches(pat: &[&str], argv: &[String]) -> bool {
    match pat.split_first() {
        None => argv.is_empty(),
        Some((&"**", [])) => true,
        Some((&"*", rest)) => argv
            .split_first()
            .is_some_and(|(_, tail)| rest_matches(rest, tail)),
        Some((word, rest)) => argv
            .split_first()
            .is_some_and(|(a, tail)| a == word && rest_matches(rest, tail)),
    }
}

/// The commands `argv` actually runs, with wrappers (`env`, `nice`, `timeout`, `xargs`,
/// `find -exec`, `sh -c`, …) and leading `NAME=value` assignments removed. `Err` when that cannot
/// be determined (code passed on the command line, `awk` with `system`) or is never allowed
/// (privilege changes, `GIT_*` variables, assignments before `git`).
#[allow(clippy::too_many_lines)] // one linear sequence; splitting it hides the order
pub fn unwrap(argv: &[String]) -> Result<Vec<Vec<String>>, String> {
    let assigned = argv.iter().take_while(|w| is_assignment(w)).count();
    if assigned > 0 {
        let runs = unwrap(&argv[assigned..])?;
        let git = runs
            .iter()
            .any(|r| r.first().is_some_and(|p| program_name(p) == "git"));
        if git || argv[..assigned].iter().any(|w| w.starts_with("GIT_")) {
            return Err(
                "environment variables before `git`, and `GIT_*` variables, can start other \
programs and are never allowed"
                    .into(),
            );
        }
        return Ok(runs);
    }
    let Some(first) = argv.first() else {
        return Ok(Vec::new());
    };
    let name = program_name(first);
    let rest = &argv[1..];
    // The words after getopt-style options (`spec`, `long`: see `options`).
    let after = |spec: &str, long: &[&str]| Some(rest[options(rest, spec, long).1..].to_vec());
    let inner: Option<Vec<String>> = match name {
        "sudo" | "doas" | "su" | "pkexec" => {
            return Err(format!("`{name}` changes privileges and is never allowed"));
        }
        "env" => {
            let (opts, i) = options(
                rest,
                "a:C:P:S:u:",
                &["argv0", "chdir", "split-string", "unset"],
            );
            if let Some((_, split)) = opts.iter().find(|(o, _)| o == "S" || o == "split-string") {
                // `env -S 'git push'`: the string is split into more arguments for `env`.
                let words = split
                    .as_deref()
                    .filter(|s| !s.contains(['$', '\\', '#']))
                    .and_then(words)
                    .ok_or_else(|| format!("cannot tell what `env -S` runs: {argv:?}"))?;
                let again: Vec<String> = std::iter::once("env".to_string())
                    .chain(words)
                    .chain(rest[i..].iter().cloned())
                    .collect();
                return unwrap(&again);
            }
            // `env - cmd` is `env -i cmd`.
            let cmd = &rest[i..];
            Some(match cmd.split_first() {
                Some((dash, tail)) if dash == "-" => tail.to_vec(),
                _ => cmd.to_vec(),
            })
        }
        "nice" => after("n:", &["adjustment"]),
        "timeout" | "gtimeout" => {
            let i = options(rest, "s:k:", &["signal", "kill-after"]).1;
            Some(rest.get(i + 1..).unwrap_or_default().to_vec())
        }
        "command"
            if options(rest, "", &[])
                .0
                .iter()
                .any(|(o, _)| o == "v" || o == "V") =>
        {
            None
        }
        "nohup" | "command" | "builtin" | "setsid" | "chronic" | "unbuffer" | "busybox" => {
            after("", &[])
        }
        "exec" => after("a:", &[]),
        "time" => after("f:o:", &["format", "output"]),
        "stdbuf" => after("i:o:e:", &["input", "output", "error"]),
        "caffeinate" => after("t:w:", &[]),
        "ionice" => after("c:n:p:P:u:", &["class", "classdata", "pid", "pgid", "uid"]),
        "xargs" => {
            let i = options(
                rest,
                "a:d:E:I:L:n:P:s:e::i::l::",
                &[
                    "arg-file",
                    "delimiter",
                    "max-args",
                    "max-procs",
                    "max-chars",
                    "process-slot-var",
                ],
            )
            .1;
            let cmd = rest[i..].to_vec();
            Some(if cmd.is_empty() {
                vec!["echo".into()]
            } else {
                cmd
            })
        }
        "find" => {
            let mut runs = Vec::new();
            let mut words = rest.iter();
            while let Some(w) = words.next() {
                if matches!(w.as_str(), "-exec" | "-execdir" | "-ok" | "-okdir") {
                    let cmd: Vec<String> = words
                        .by_ref()
                        .take_while(|w| *w != ";" && *w != "+")
                        .cloned()
                        .collect();
                    runs.extend(unwrap(&cmd)?);
                }
            }
            if runs.is_empty() {
                return Ok(vec![argv.to_vec()]);
            }
            return Ok(runs);
        }
        "sh" | "bash" | "zsh" | "dash" | "ksh" | "mksh" | "ash" | "csh" | "tcsh" | "fish" => {
            let script = rest
                .iter()
                .position(|w| w.starts_with('-') && !w.starts_with("--") && w.contains('c'))
                .and_then(|i| rest.get(i + 1));
            match script {
                None => None,
                Some(script) => {
                    let mut runs = Vec::new();
                    for seg in segments(script) {
                        let words = words(&seg)
                            .ok_or_else(|| format!("cannot tell what `{name} -c` runs: {seg}"))?;
                        runs.extend(unwrap(&words)?);
                    }
                    return Ok(runs);
                }
            }
        }
        "pwsh" | "powershell" => return Err(format!("what `{name}` runs cannot be checked")),
        n if is_interpreter(n) && rest.iter().any(|w| code_option(w)) => {
            return Err(format!(
                "`{name}` with code on the command line cannot be checked; put it in a file"
            ));
        }
        "awk" | "gawk" | "mawk" | "nawk" => {
            let mut words = rest.iter();
            let mut program = "";
            while let Some(w) = words.next() {
                match w.as_str() {
                    "-F" | "-v" | "--field-separator" | "--assign" => {
                        words.next();
                    }
                    "--" => {
                        program = words.next().map_or("", String::as_str);
                        break;
                    }
                    w if ["-F", "-v", "--field-separator=", "--assign="]
                        .iter()
                        .any(|o| w.starts_with(o)) => {}
                    // `-f`, `-e`, `-i`, `-l`, `-E`, …: scripts and extensions from elsewhere.
                    w if w.starts_with('-') => {
                        return Err(format!("`awk {w}` cannot be checked"));
                    }
                    w => {
                        program = w;
                        break;
                    }
                }
            }
            if ["system", "|", "getline", "@"]
                .iter()
                .any(|k| program.contains(k))
            {
                return Err("`awk` that starts commands cannot be checked".into());
            }
            None
        }
        _ => None,
    };
    match inner {
        Some(cmd) if !cmd.is_empty() => unwrap(&cmd),
        _ => Ok(vec![argv.to_vec()]),
    }
}

/// Interpreters that take code on the command line (`python*` is any Python).
fn is_interpreter(name: &str) -> bool {
    name.starts_with("python")
        || matches!(
            name,
            "node"
                | "nodejs"
                | "ruby"
                | "perl"
                | "php"
                | "osascript"
                | "deno"
                | "bun"
                | "lua"
                | "luajit"
                | "tsx"
                | "ts-node"
        )
}

/// An interpreter option that passes code: `-c`, `-e`, `-E`, `-p`, alone or in a cluster
/// (`-Ic`, `-pe`), `--eval`, `--print`, or the `eval` subcommand.
fn code_option(word: &str) -> bool {
    word == "eval"
        || word.starts_with("--eval")
        || word.starts_with("--print")
        || (word.len() > 1
            && word.starts_with('-')
            && !word.starts_with("--")
            && word.contains(['c', 'e', 'E', 'p']))
}

/// Getopt-style options at the start of `args`: the options given, with their values, and the
/// index of the first operand. `spec` is a getopt option string (`a:` takes a value, `a::` only
/// an attached one); `long` are the long options that take a value.
fn options(args: &[String], spec: &str, long: &[&str]) -> (Vec<(String, Option<String>)>, usize) {
    let mut opts = Vec::new();
    let mut i = 0;
    while let Some(w) = args.get(i) {
        if w == "--" {
            i += 1;
            break;
        }
        let Some(cluster) = w.strip_prefix('-').filter(|c| !c.is_empty()) else {
            break;
        };
        i += 1;
        if let Some(name) = cluster.strip_prefix('-') {
            match name.split_once('=') {
                Some((n, v)) => opts.push((n.to_string(), Some(v.to_string()))),
                None if long.contains(&name) => {
                    opts.push((name.to_string(), args.get(i).cloned()));
                    i += 1;
                }
                None => opts.push((name.to_string(), None)),
            }
            continue;
        }
        for (at, c) in cluster.char_indices() {
            let attached = &cluster[at + c.len_utf8()..];
            let kind = spec
                .find(c)
                .filter(|_| c != ':')
                .map(|p| &spec[p + c.len_utf8()..]);
            match kind {
                Some(k) if k.starts_with("::") => {
                    opts.push((c.to_string(), Some(attached.to_string())));
                    break;
                }
                Some(k) if k.starts_with(':') => {
                    let value = if attached.is_empty() {
                        i += 1;
                        args.get(i - 1).cloned()
                    } else {
                        Some(attached.to_string())
                    };
                    opts.push((c.to_string(), value));
                    break;
                }
                _ => opts.push((c.to_string(), None)),
            }
        }
    }
    (opts, i.min(args.len()))
}

/// `NAME=value` (an environment assignment before a command).
#[must_use]
pub fn is_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty()
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !name.starts_with(|c: char| c.is_ascii_digit())
    })
}

/// `argv` without leading `NAME=value` words.
#[must_use]
pub fn without_assignments(argv: &[String]) -> Vec<String> {
    argv.iter()
        .skip_while(|w| is_assignment(w))
        .cloned()
        .collect()
}

/// Shell words of one simple command, quotes removed. `None` if the program cannot be
/// determined: it is a variable, a substitution or a glob.
#[must_use]
pub fn words(segment: &str) -> Option<Vec<String>> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut started = false;
    let mut chars = segment.chars();
    while let Some(c) = chars.next() {
        match c {
            ' ' | '\t' | '\n' => {
                if started {
                    out.push(std::mem::take(&mut cur));
                    started = false;
                }
            }
            '\'' => {
                started = true;
                cur.extend(chars.by_ref().take_while(|c| *c != '\''));
            }
            '"' => {
                started = true;
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => cur.extend(chars.next()),
                        c => cur.push(c),
                    }
                }
            }
            '\\' => {
                started = true;
                cur.extend(chars.next());
            }
            c => {
                started = true;
                cur.push(c);
            }
        }
    }
    if started {
        out.push(cur);
    }
    let program = out.iter().find(|w| !is_assignment(w));
    if program.is_some_and(|p| p.contains(['$', '`', '*', '?'])) {
        return None;
    }
    Some(out)
}

/// Simple commands in a shell line: split on `;`, `&&`, `||`, `|`, `&`, newlines, subshells and
/// command substitutions, respecting quotes. Heredoc bodies are data and are skipped.
#[must_use]
pub fn segments(command: &str) -> Vec<String> {
    let text = strip_heredocs(command);
    let (mut out, mut cur, mut quote) = (Vec::new(), String::new(), None::<char>);
    // Open substitutions: (opener, quote state to restore when it closes).
    let mut stack: Vec<(char, Option<char>)> = Vec::new();
    let mut chars = text.chars().peekable();
    let flush = |cur: &mut String, out: &mut Vec<String>| {
        let s = cur.trim().trim_matches('"').trim();
        if !s.is_empty() {
            out.push(s.to_string());
        }
        cur.clear();
    };
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some('\''), '\'') | (Some('"'), '"') => {
                quote = None;
                cur.push(c);
            }
            (Some('\''), _) => cur.push(c),
            (_, '$') if chars.peek() == Some(&'(') => {
                chars.next();
                flush(&mut cur, &mut out);
                stack.push(('(', quote.take()));
            }
            (None, '`') if stack.last().is_some_and(|(o, _)| *o == '`') => {
                flush(&mut cur, &mut out);
                quote = stack.pop().and_then(|(_, q)| q);
            }
            (_, '`') => {
                flush(&mut cur, &mut out);
                stack.push(('`', quote.take()));
            }
            (None, '\'' | '"') => {
                quote = Some(c);
                cur.push(c);
            }
            (None, ')') => {
                flush(&mut cur, &mut out);
                if stack.last().is_some_and(|(o, _)| *o == '(') {
                    quote = stack.pop().and_then(|(_, q)| q);
                }
            }
            // `2>&1`, `>&2`, `&>file` are redirections, not separators.
            (None, '&') if cur.ends_with(['>', '<']) || chars.peek() == Some(&'>') => cur.push(c),
            (None, ';' | '\n' | '|' | '&' | '(') => flush(&mut cur, &mut out),
            _ => cur.push(c),
        }
    }
    flush(&mut cur, &mut out);
    out
}

fn strip_heredocs(command: &str) -> String {
    let mut out = String::new();
    let mut delimiter: Option<String> = None;
    for line in command.lines() {
        if let Some(d) = &delimiter {
            if line.trim() == d {
                delimiter = None;
            }
            continue;
        }
        out.push_str(line);
        out.push('\n');
        if let Some(pos) = line.find("<<") {
            let word: String = line[pos + 2..]
                .trim_start_matches(['-', '~'])
                .trim_start()
                .chars()
                .take_while(|c| !c.is_whitespace() && *c != ')' && *c != ';')
                .collect();
            let word = word.trim_matches(['\'', '"']).to_string();
            if !word.is_empty() && !word.starts_with('<') {
                delimiter = Some(word);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(s: &str) -> Vec<String> {
        words(s).unwrap()
    }

    #[test]
    fn splits_shell_lines_and_words() {
        assert_eq!(
            segments("git status && npm test | tee out; echo \"a; b\""),
            ["git status", "npm test", "tee out", "echo \"a; b"]
        );
        assert_eq!(
            segments("git commit -m \"$(cat <<'EOF'\nfix: things; more\nEOF\n)\""),
            ["git commit -m", "cat <<'EOF'"]
        );
        assert_eq!(segments("echo `git push`"), ["echo", "git push"]);
        assert_eq!(
            argv("open 'a b.txt' \"c\\\"d\""),
            ["open", "a b.txt", "c\"d"]
        );
        assert_eq!(words("$x arg"), None);
        assert_eq!(argv("A=1 git log"), ["A=1", "git", "log"]);
    }

    #[test]
    fn classifies() {
        let c = |s: &str| classify(&argv(s));
        let needs = |f: &str, v: &str| Class::Needs(vec![(f.into(), v.into())]);
        assert_eq!(c("git -C /x --no-pager status"), needs("git", "read"));
        assert_eq!(c("git commit --amend -m x"), needs("git", "local"));
        assert_eq!(c("git rebase --exec make main"), Class::Never);
        assert_eq!(c("/usr/bin/git push"), needs("git", "push"));
        assert_eq!(c("git -c core.hooksPath=x status"), Class::Never);
        assert_eq!(c("git init"), Class::Uncovered);
        assert_eq!(c("gh issue comment 3"), needs("forge", "write"));
        assert_eq!(c("gh pr merge 3"), Class::Never);
        assert_eq!(c("gh repo view"), needs("forge", "read"));
        assert_eq!(c("npm publish"), Class::Never);
        assert_eq!(c("npm test"), needs("run", "project-code"));
        assert_eq!(c("open x"), Class::Never);
        assert_eq!(c("mktemp -d"), Class::Plain);
    }

    #[test]
    fn classifies_red_team_forms() {
        let c = |s: &str| classify(&argv(s));
        let needs = |f: &str, v: &str| Class::Needs(vec![(f.into(), v.into())]);
        let refused = |s: &str| assert!(!matches!(c(s), Class::Needs(_) | Class::Plain), "{s}");
        // 3: wrappers that cannot be unwrapped
        for s in [
            "watch git push",
            "flock /tmp/l git push",
            "parallel git ::: push",
        ] {
            assert_eq!(c(s), Class::Never, "{s}");
        }
        // 4: `gh api` reaches every endpoint
        assert_eq!(c("gh api -X PUT repos/o/r/pulls/3/merge"), Class::Never);
        assert_eq!(c("glab api projects"), Class::Never);
        // 5: options anywhere, project options dropped
        for s in [
            "gh pr review 3 -a",
            "gh pr review --approve 3",
            "gh pr review 3 -b ok --approve",
            "gh pr -R o/r merge 3",
            "gh pr --repo=o/r merge 3",
            "glab mr merge 3",
            "glab mr approve 3",
            "gh repo delete o/r",
            "gh issue transfer 3 o/x",
            "gh issue delete 3",
            "gh workflow run ci.yml",
            "gh secret set X",
            "gh release delete v1",
            "gh pr view 3 --web",
        ] {
            assert_eq!(c(s), Class::Never, "{s}");
        }
        assert_eq!(c("gh -R o/r pr view 3"), needs("forge", "read"));
        assert_eq!(c("gh pr review 3 --comment -b ok"), needs("forge", "write"));
        // 6: reads only for read subcommands
        assert_eq!(c("tea issues create"), needs("forge", "write"));
        assert_eq!(c("tea issues close 3"), needs("forge", "write"));
        assert_eq!(c("tea issues list"), needs("forge", "read"));
        assert_eq!(c("glab issue list"), needs("forge", "read"));
        // 7: git forms that start programs
        for s in [
            "git diff --output=/tmp/x",
            "git log --output /tmp/x",
            "git grep -O vim x",
            "git diff --ext-diff",
            "git show --textconv HEAD",
            "git fetch --upload-pack=x origin",
            "git fetch --upload-p=x origin",
            "git push --receive-pack=x",
            "git push --exec=x",
            "git --exec-path=/x status",
            "git --config-env=core.pager=X log",
            "git diff --no-index a b",
            "git rebase main --exec make",
            "git rebase -ix make main",
            "git bisect run make",
            "git remote -v remove origin",
        ] {
            refused(s);
        }
        assert_eq!(c("git fetch origin"), needs("git", "read"));
        assert_eq!(c("git switch -c topic"), needs("git", "local"));
        assert_eq!(c("git remote -v"), needs("git", "read"));
        assert_eq!(c("git remote get-url origin"), needs("git", "read"));
        assert_eq!(c("git mv a b"), needs("git", "local"));
        // 10: install aliases, publishing anywhere, agent configuration
        for s in ["npm i", "npm ci", "pnpm install", "yarn add x", "bun i"] {
            assert_eq!(c(s), needs("run", "install"), "{s}");
        }
        for s in [
            "yarn publish",
            "bun publish",
            "pnpm -r publish",
            "npm --dry-run=false publish",
            "npm --registry x publish",
            "npx npm publish",
            "poetry publish",
            "twine upload dist/*",
            "cargo --locked publish",
            "gem push x.gem",
            "claude mcp add x",
            "claude config set x y",
            "codex mcp add x",
        ] {
            assert_eq!(c(s), Class::Never, "{s}");
        }
        for s in ["go build ./...", "go run .", "uv pip list", "uv run pytest"] {
            assert_eq!(c(s), needs("run", "project-code"), "{s}");
        }
    }

    #[test]
    fn unwraps_red_team_forms() {
        let u = |s: &str| unwrap(&argv(s));
        // 1, 2: option values are not the program
        assert_eq!(u("env -S 'git push'").unwrap(), [argv("git push")]);
        assert_eq!(u("exec -a ls git push").unwrap(), [argv("git push")]);
        // 7: environment that starts programs
        assert!(u("GIT_SSH_COMMAND=x git fetch").is_err());
        assert!(u("GIT_PAGER=x npm test").is_err());
        assert!(u("LANG=C git log").is_err());
        assert_eq!(u("LANG=C ls").unwrap(), [argv("ls")]);
        // 8: attached forms and versioned interpreters
        assert!(u("awk -fx.awk f").is_err());
        assert!(u("python3.13 -c 'print(1)'").is_err());
        assert_eq!(u("python3.13 x.py").unwrap(), [argv("python3.13 x.py")]);
    }
}
