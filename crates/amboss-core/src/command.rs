// SPDX-License-Identifier: AGPL-3.0-or-later
//! Shell commands as the contract sees them (README "Command patterns"): shell lines split into
//! argv, wrappers unwrapped to the command they run, patterns matched against argv, and the
//! capability a command needs, from the conformance suite's command list.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use serde_json::Value;

const COMMAND_LIST: &str =
    include_str!("../../../contract/0.5.0/conformance/lists/command-capabilities.json");

/// How the contract sees one command (an argv, after unwrapping).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Class {
    /// Named by the vocabulary: needs these capabilities as `(field, value)`. `("forge", "read")`
    /// means any `forge` value.
    Needs(Vec<(String, String)>),
    /// No capability grants it (publishing, privilege changes, escapes, `git config`).
    Never,
    /// A program the vocabulary names, with a subcommand no capability covers.
    Uncovered,
    /// Anything else: allowed by a `commands` pattern or `run: project-code`.
    Plain,
}

#[derive(Debug)]
struct Entry {
    argv: Vec<String>,
    needs: Vec<(String, String)>,
    never: bool,
    /// Only applies in this context (`isolated`).
    context: Option<String>,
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
            Entry {
                argv: strings(&e["argv"]),
                never: needs.iter().any(|n| n == "never"),
                needs: needs
                    .iter()
                    .filter_map(|n| n.split_once(':'))
                    .map(|(f, v)| (f.to_string(), v.to_string()))
                    .collect(),
                context: e["context"].as_str().map(str::to_owned),
            }
        })
        .collect()
});

/// The capability `argv` needs in a skill with the given `context` (`isolated`|`conversation`).
#[must_use]
pub fn classify(argv: &[String], context: &str) -> Class {
    let argv = canonical(argv);
    let applies = |e: &&Entry| e.context.as_deref().is_none_or(|c| c == context);
    let best = ENTRIES
        .iter()
        .filter(applies)
        .filter(|e| {
            e.argv.len() <= argv.len() && e.argv.iter().zip(&argv).all(|(p, a)| p == "*" || p == a)
        })
        .max_by_key(|e| e.argv.len());
    match best {
        Some(e) if e.never => Class::Never,
        Some(e) => Class::Needs(e.needs.clone()),
        None if ENTRIES
            .iter()
            .filter(applies)
            .any(|e| e.argv.first() == argv.first()) =>
        {
            Class::Uncovered
        }
        None => Class::Plain,
    }
}

/// Program by its name, and `git`'s global options dropped (`git -C x --no-pager log` → `git log`).
/// `-c` stays: it overrides configuration and is never granted.
fn canonical(argv: &[String]) -> Vec<String> {
    let mut out: Vec<String> = argv.to_vec();
    if let Some(first) = out.first_mut() {
        *first = program_name(first).to_string();
    }
    if out.first().is_some_and(|p| p == "git") {
        let mut rest = argv[1..].iter();
        let mut kept = vec!["git".to_string()];
        while let Some(w) = rest.next() {
            match w.as_str() {
                "-C" | "--git-dir" | "--work-tree" if kept.len() == 1 => {
                    rest.next();
                }
                "--no-pager" | "--no-optional-locks" | "-P" if kept.len() == 1 => {}
                _ => kept.push(w.clone()),
            }
        }
        out = kept;
    }
    out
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
/// `find -exec`, `sh -c`, …) removed. `Err` when that cannot be determined (code passed on the
/// command line, `awk` with `system`) or is never allowed (privilege changes).
#[allow(clippy::too_many_lines)] // one linear sequence; splitting it hides the order
pub fn unwrap(argv: &[String]) -> Result<Vec<Vec<String>>, String> {
    let Some(first) = argv.first() else {
        return Ok(Vec::new());
    };
    let name = program_name(first);
    let rest = &argv[1..];
    let flag = |w: &String| w.starts_with('-');
    let inner: Option<Vec<String>> = match name {
        "sudo" | "doas" | "su" | "pkexec" => {
            return Err(format!("`{name}` changes privileges and is never allowed"));
        }
        "env" => {
            let mut i = 0;
            while let Some(w) = rest.get(i) {
                match w.as_str() {
                    "-u" | "-C" | "-S" => i += 2,
                    "--" => {
                        i += 1;
                        break;
                    }
                    w if w.starts_with('-') || is_assignment(w) => i += 1,
                    _ => break,
                }
            }
            Some(rest[i.min(rest.len())..].to_vec())
        }
        "nice" => {
            let skip = match rest.first().map(String::as_str) {
                Some("-n") => 2,
                Some(w) if w.starts_with('-') => 1,
                _ => 0,
            };
            Some(rest[skip.min(rest.len())..].to_vec())
        }
        "timeout" | "gtimeout" => {
            let mut i = 0;
            while let Some(w) = rest.get(i) {
                match w.as_str() {
                    "-s" | "-k" => i += 2,
                    w if w.starts_with('-') => i += 1,
                    _ => break,
                }
            }
            Some(rest[(i + 1).min(rest.len())..].to_vec())
        }
        "command" | "builtin" if rest.first().is_some_and(|w| w == "-v" || w == "-V") => None,
        "nohup" | "time" | "exec" | "command" | "builtin" | "stdbuf" => {
            Some(rest.iter().skip_while(|w| flag(w)).cloned().collect())
        }
        "xargs" => {
            let mut i = 0;
            while let Some(w) = rest.get(i) {
                match w.as_str() {
                    "-n" | "-I" | "-L" | "-P" | "-d" | "-E" | "-s" | "-a" => i += 2,
                    w if w.starts_with('-') => i += 1,
                    _ => break,
                }
            }
            let cmd = rest[i.min(rest.len())..].to_vec();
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
        "sh" | "bash" | "zsh" | "dash" | "ksh" | "fish" => {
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
                        let words = without_assignments(&words);
                        if !words.is_empty() {
                            runs.extend(unwrap(&words)?);
                        }
                    }
                    return Ok(runs);
                }
            }
        }
        "python" | "python3" | "node" | "ruby" | "perl" | "php" | "osascript" | "deno" | "bun"
            if rest.iter().any(|w| {
                matches!(
                    w.as_str(),
                    "-c" | "-e" | "-E" | "-p" | "--eval" | "--print" | "eval"
                )
            }) =>
        {
            return Err(format!(
                "`{name}` with code on the command line cannot be checked; put it in a file"
            ));
        }
        "awk" | "gawk" | "mawk" | "nawk" => {
            let mut words = rest.iter();
            let mut program = None;
            while let Some(w) = words.next() {
                match w.as_str() {
                    "-F" | "-v" => {
                        words.next();
                    }
                    "-f" => return Err("`awk -f` runs a script that cannot be checked".into()),
                    w if w.starts_with('-') => {}
                    w => {
                        program = Some(w);
                        break;
                    }
                }
            }
            let program = program.unwrap_or("");
            if ["system", "|", "getline"]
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
        Some(cmd) if !cmd.is_empty() => unwrap(&without_assignments(&cmd)),
        _ => Ok(vec![argv.to_vec()]),
    }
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
        let c = |s: &str| classify(&argv(s), "isolated");
        let needs = |f: &str, v: &str| Class::Needs(vec![(f.into(), v.into())]);
        assert_eq!(c("git -C /x --no-pager status"), needs("git", "read"));
        assert_eq!(c("git commit --amend -m x"), needs("git", "rewrite"));
        assert_eq!(c("/usr/bin/git push"), needs("git", "push"));
        assert_eq!(c("git -c core.hooksPath=x status"), Class::Never);
        assert_eq!(c("git init"), Class::Uncovered);
        assert_eq!(c("gh issue comment 3"), needs("forge", "issues:write"));
        assert_eq!(c("gh repo view"), needs("forge", "read"));
        assert_eq!(c("npm publish"), Class::Never);
        assert_eq!(c("npm test"), needs("run", "project-code"));
        assert_eq!(c("open x"), Class::Never);
        assert_eq!(classify(&argv("open x"), "conversation"), Class::Plain);
        assert_eq!(c("mktemp -d"), Class::Plain);
    }
}
