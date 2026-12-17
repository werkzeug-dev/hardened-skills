// SPDX-License-Identifier: Apache-2.0
//! A skill in the user's own session: `context: conversation` skills, and isolated skills a user
//! chooses to use there. Always **not isolated** (contract "Conversation mapping"): the agent acts
//! with the user's own access where the harness's permission rules allow, and nothing is
//! reviewed afterwards.
//!
//! Consent works as for an isolated run. The gate maps each grant to allow, ask or deny; the
//! harness asks the user through its own permission prompt. One session runs one skill: the
//! caller starts an agent session for it and sets [`Session::env`] in that session.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use amboss_core::command::{self, Class};
use amboss_core::{consent, policy, skill};
use anyhow::{Result, bail};
use serde_json::{Value, json};

use crate::gate::{self, Action, Verdict};
use crate::workspace::{Grants, Roots};
use crate::{Agent, Helpers, Skill, describe, provide_skills, short_id};

/// What the caller decides for a session.
#[derive(Debug, Clone)]
pub struct Options {
    /// The directory the user works in; `$WORK_DIR`, and its repository is `$REPO_ROOT`.
    pub project: PathBuf,
    /// Where consent records, session gate configurations and `$SKILL_STATE` folders live.
    pub state_root: PathBuf,
    /// The user's MCP servers by name (their identity is part of consent); every server the
    /// skill uses must be here. In a session the agent calls them directly.
    pub servers: BTreeMap<String, crate::mcp::Server>,
    /// Where the skills a skill lists are, by name; others are looked up next to the skill.
    pub skills: BTreeMap<String, PathBuf>,
    /// The user chose at consent to allow edits inside `write` without asking each time.
    pub allow_writes: bool,
    /// The user chose at consent to allow `run: project-code` and `run: install` commands
    /// without asking each time.
    pub allow_commands: bool,
    /// MCP tools (`server/tool`) the user classified read-only: called without asking.
    pub read_only_mcp: Vec<String>,
}

/// A skill set up to run in the user's session.
#[derive(Debug)]
pub struct Session {
    skill: Skill,
    roots: Roots,
    servers: BTreeMap<String, crate::mcp::Server>,
    helpers: Helpers,
    record: Value,
    consent_file: PathBuf,
    opts: Options,
}

impl Session {
    /// Verify the hardened skill in `skill_dir` for use in a session of `agent`.
    pub fn new(skill_dir: &Path, agent: &Agent, opts: Options) -> Result<Self> {
        let skill = Skill::load(skill_dir)?;
        crate::refuse_unsupported(&skill)?;
        let name = &skill.name;
        if !agent.checks_tools {
            bail!(
                "{name} would run in the user's session, where only the gate maps its grants, and \
this agent's tool calls are not checked"
            );
        }
        let mut roots = Roots::detect(&opts.project)?;
        roots.skill_state = real(&crate::state_dir(&opts.state_root, &skill, roots.project()));
        roots.output = format!("output/{name}");
        // Resolving checks the grants against this machine (repository, home, symlinks).
        Grants::resolve(skill.caps(), &roots)?;
        let servers = crate::user_servers(&skill, &opts.servers)?;
        let helpers = provide_skills(&skill, &opts.skills, None)?;
        let record = json!({
            "capabilities": skill.caps(),
            "context": policy::context(&skill.manifest),
            "activation": policy::activation(&skill.manifest),
            "asks": policy::asks(&skill.manifest),
            "signer": null,
            "manifest": skill::manifest_digest(&skill.dir)?,
            "instructions": skill::digest(skill.manifest["files"].to_string().as_bytes()),
            "skills": helpers.digests,
            "roots": roots.project(),
            "enforcement": "not isolated",
            "runtime": {"disclosure": policy::disclosure_routes(skill.caps()), "agent": agent.settings(), "allow_writes": opts.allow_writes,
                "allow_commands": opts.allow_commands, "read_only_mcp": opts.read_only_mcp,
                "work_dir": roots.work_dir, "home": roots.home, "temp": roots.temp},
            "mcp": servers.iter().map(|(n, s)| (n.clone(), s.identity())).collect::<BTreeMap<_, _>>(),
        });
        let consent_file = opts.state_root.join("consent").join(format!(
            "{}.json",
            short_id(
                name,
                &format!("{}\n{}\nsession", skill.identity, roots.project().display())
            )
        ));
        Ok(Self {
            skill,
            roots,
            servers,
            helpers,
            record,
            consent_file,
            opts,
        })
    }

    /// The skill's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.skill.name
    }

    /// The skill's folder and the folders of the skills it lists, by name, to register with the
    /// agent's own skill mechanism.
    #[must_use]
    pub fn skills(&self) -> Vec<(String, PathBuf)> {
        std::iter::once((self.skill.name.clone(), self.skill.dir.clone()))
            .chain(
                self.helpers
                    .available
                    .iter()
                    .map(|(n, _, d)| (n.clone(), d.clone())),
            )
            .collect()
    }

    /// What the user sees before agreeing.
    #[must_use]
    pub fn summary(&self) -> String {
        let network = self.skill.caps()["network"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|h| h.as_str().map(str::to_owned))
            .collect::<Vec<_>>();
        let description = describe(
            &self.skill,
            &self.roots,
            &network,
            &self.helpers,
            &self.servers,
            (
                true,
                &["runs in your session with your own access, as far as the grants allow; nothing \
is reviewed afterwards"
                    .to_string()],
            ),
            true,
        );
        format!(
            "{description}\n  automatic edits: {}  commands: {}  read-only MCP tools: {}",
            self.opts.allow_writes,
            self.opts.allow_commands,
            crate::plain(&self.opts.read_only_mcp.join(", "))
        )
    }

    /// What consent this session needs (a first use asks).
    #[must_use]
    pub fn consent(&self) -> consent::Change {
        crate::check_consent(&self.consent_file, &self.record)
    }

    /// Record that the user agreed.
    pub fn agree(&self) -> Result<()> {
        crate::save_consent(&self.consent_file, &self.record, &self.disclosure_routes())
    }

    /// Declared external routes combined with local access.
    #[must_use]
    pub fn disclosure_routes(&self) -> Vec<&'static str> {
        policy::disclosure_routes(self.skill.caps())
    }

    /// Record explicit approval for both the grants and possible disclosure.
    pub fn agree_with_disclosure(&self) -> Result<()> {
        crate::save_consent(&self.consent_file, &self.record, &[])
    }

    /// Write the session's gate configuration and return the variables to set in the agent's
    /// session, so its tool hook reaches [`gate::check`]. Fails unless the user agreed.
    pub fn env(&self) -> Result<Vec<(String, String)>> {
        if let consent::Change::Ask(why) = self.consent() {
            bail!(
                "{} needs the user's consent first ({})",
                self.skill.name,
                why.join("; ")
            );
        }
        for (dir, digest) in std::iter::once((&self.skill.dir, &self.record["manifest"])).chain(
            self.helpers
                .available
                .iter()
                .map(|(name, _, dir)| (dir, &self.record["skills"][name])),
        ) {
            Skill::load(dir)?;
            if *digest != skill::manifest_digest(dir)? {
                bail!("skill changed after consent");
            }
        }
        let dir = self.opts.state_root.join("sessions");
        std::fs::create_dir_all(&dir)?;
        let dir = tempfile::Builder::new()
            .prefix(&format!("{}-", self.skill.name))
            .tempdir_in(&dir)?
            .keep();
        let file = dir.join("gate.json");
        let mut readable: Vec<PathBuf> = vec![self.skill.dir.clone()];
        readable.extend(self.helpers.available.iter().map(|(_, _, d)| real(d)));
        let network = network(self.skill.caps());
        let config = json!({
            "mode": "session",
            "caps": self.skill.caps(),
            "context": policy::context(&self.skill.manifest),
            "workspace": self.roots.project(),
            "network": network,
            "servers": self.servers.keys().collect::<Vec<_>>(),
            "log": dir.join("gate.log"),
            "broker": dir.join("none.sock"),
            "asks": false,
            "roots": roots_json(&self.roots),
            "readable": readable,
            "allow_writes": self.opts.allow_writes,
            "allow_commands": self.opts.allow_commands,
            "read_only_mcp": self.opts.read_only_mcp,
        });
        std::fs::write(&file, config.to_string())?;
        Ok(vec![(
            gate::GATE_ENV.to_string(),
            file.to_string_lossy().into_owned(),
        )])
    }
}

/// The granted hosts the gate allows. As in an isolated run, `localhost` is not granted (the
/// summary says so).
fn network(caps: &Value) -> Vec<String> {
    policy::strings(&caps["network"])
        .into_iter()
        .filter(|h| h != "localhost")
        .collect()
}

fn roots_json(roots: &Roots) -> Value {
    json!({
        "home": roots.home,
        "work_dir": roots.work_dir,
        "repo_root": roots.repo_root,
        "temp": roots.temp,
        "skill_state": roots.skill_state,
        "output": roots.output,
    })
}

fn roots_from(v: &Value) -> Option<Roots> {
    let path = |k: &str| v[k].as_str().map(PathBuf::from);
    Some(Roots {
        home: path("home")?,
        work_dir: path("work_dir")?,
        repo_root: path("repo_root"),
        temp: path("temp")?,
        skill_state: path("skill_state")?,
        output: v["output"].as_str()?.to_string(),
    })
}

/// The session's settings beyond the gate's common configuration.
#[derive(Debug)]
pub(crate) struct Settings {
    roots: Roots,
    grants: Grants,
    readable: Vec<PathBuf>,
    allow_writes: bool,
    allow_commands: bool,
    read_only_mcp: Vec<String>,
    /// MCP servers bound at consent; skipped optional services are absent.
    servers: Vec<String>,
}

impl Settings {
    pub(crate) fn load(config: &Value) -> Result<Self> {
        let Some(roots) = roots_from(&config["roots"]) else {
            bail!("the session's gate configuration has no roots");
        };
        let grants = Grants::resolve(&config["caps"], &roots)?;
        let list = |k: &str| -> Vec<String> {
            config[k]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|s| s.as_str().map(str::to_owned))
                .collect()
        };
        Ok(Self {
            roots,
            grants,
            readable: list("readable").into_iter().map(PathBuf::from).collect(),
            allow_writes: config["allow_writes"] == true,
            allow_commands: config["allow_commands"] == true,
            read_only_mcp: list("read_only_mcp"),
            servers: list("servers"),
        })
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Access {
    Forbidden,
    None,
    Read,
    Write,
}

/// What the skill may do with `path` (absolute, or relative to the working directory): the
/// stricter of what it names and where its symlinks lead.
fn access(s: &Settings, path: &Path) -> Access {
    let abs = normal(&s.roots.work_dir.join(path));
    let named = access_at(s, &abs);
    let real = real(&abs);
    if real == abs {
        named
    } else {
        named.min(access_at(s, &real))
    }
}

/// `path` with symlinks resolved: its longest existing ancestor, canonical, plus the rest.
fn real(path: &Path) -> PathBuf {
    path.ancestors()
        .find_map(|a| Some(a.canonicalize().ok()?.join(path.strip_prefix(a).ok()?)))
        .unwrap_or_else(|| path.to_path_buf())
}

fn access_at(s: &Settings, abs: &Path) -> Access {
    let roots = &s.roots;
    let abs = abs.to_path_buf();
    let rel = |base: &Path| -> Option<String> {
        abs.strip_prefix(base)
            .ok()
            .map(|r| r.to_string_lossy().into_owned())
    };
    let in_home = rel(&roots.home);
    if in_home
        .as_deref()
        .is_some_and(|r| policy::forbidden(r, true))
    {
        return Access::Forbidden;
    }
    let project = rel(roots.project());
    if let Some(r) = &project {
        if policy::forbidden(r, false) {
            return Access::Forbidden;
        }
        // Read-only targets never change; `$OUTPUT_DIR` takes new files only (amboss cannot tell
        // which existing files this session created, so it changes none).
        if s.grants.writes(r)
            && policy::target(r, false).is_none()
            && !(s.grants.in_output(r) && abs.exists())
        {
            return Access::Write;
        }
        if s.grants.sees(r) {
            return Access::Read;
        }
    }
    if abs.starts_with(&roots.skill_state) && (s.grants.state_read || s.grants.state_write) {
        return if s.grants.state_write {
            Access::Write
        } else {
            Access::Read
        };
    }
    if abs.parent() == Some(roots.temp.as_path()) {
        let name = abs.file_name().unwrap_or_default().to_string_lossy();
        if s.grants
            .temp_write
            .iter()
            .any(|p| amboss_core::glob::matches(p, &name))
        {
            return Access::Write;
        }
        if s.grants
            .temp_read
            .iter()
            .any(|p| amboss_core::glob::matches(p, &name))
        {
            return Access::Read;
        }
    }
    if s.grants.home_read.iter().any(|h| abs.starts_with(h))
        || s.readable.iter().any(|d| abs.starts_with(d))
    {
        return Access::Read;
    }
    Access::None
}

fn normal(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            c => out.push(c),
        }
    }
    out
}

/// Commands that only read, or only start other commands (checked themselves after unwrapping).
const READ_ONLY: &[&str] = &[
    "cd", "pwd", "echo", "printf", "true", "false", "test", "[", "cat", "ls", "head", "tail", "wc",
    "grep", "rg", "sort", "uniq", "diff", "which", "date", "basename", "dirname", "realpath", "tr",
    "cut", "jq", "sleep", "xargs", "env", "nice", "timeout", "nohup", "time", "export", "set",
    "unset", "read", "local", "return", "exit", "shift", "type", "file", "stat",
];

/// Decide one action in a session (contract "Conversation mapping").
pub(crate) fn decide(cfg: &gate::Config, s: &Settings, action: &Action) -> Verdict {
    match action {
        Action::Internal => Verdict::Allow,
        Action::Read(paths) => worst(paths.iter().map(|p| match access(s, p) {
            Access::Forbidden => Verdict::Deny(format!("{} is never readable", p.display())),
            Access::Read | Access::Write => Verdict::Allow,
            Access::None => Verdict::Ask(format!("read {}", p.display())),
        })),
        Action::Edit(paths) => worst(paths.iter().map(|p| match access(s, p) {
            Access::Forbidden => Verdict::Deny(format!("{} may never change", p.display())),
            Access::Write if s.allow_writes => Verdict::Allow,
            Access::Write => Verdict::Ask(format!("change {}", p.display())),
            Access::Read | Access::None => Verdict::Deny(match temp_hint(s, p) {
                Some(there) => format!(
                    "{} is outside what this skill may change; this skill's temp directory \
($TEMP_DIR) is {}, write it there",
                    p.display(),
                    there.display()
                ),
                None => format!("{} is outside what this skill may change", p.display()),
            }),
        })),
        Action::Exec(line) => exec(cfg, s, line),
        Action::Fetch(url) => match gate::url_authority(url) {
            Some((host, port)) if gate::host_allowed(&cfg.network, &host, port) => Verdict::Allow,
            Some((host, port)) => Verdict::Deny(format!(
                "{host}:{port} is not in this skill's network allowlist"
            )),
            None => Verdict::Deny(format!("cannot tell which host {url} is")),
        },
        Action::Search if s.grants.has("provider", "search") => {
            Verdict::Ask("search the web (the queries go to the search service)".into())
        }
        Action::Search => Verdict::Deny("web search needs `provider: search`".into()),
        Action::Mcp { server, tool } => {
            let name = format!("{server}/{tool}");
            let Some(id) = policy::mcp_grant(&cfg.caps, server, tool) else {
                return Verdict::Deny(format!("the MCP tool {name} is not granted to this skill"));
            };
            if !s.servers.contains(server) {
                return Verdict::Deny(format!("{id} was skipped at consent"));
            }
            let writes = policy::strings(&cfg.caps["services"][id]["access"])
                .iter()
                .any(|a| a != "read");
            if s.read_only_mcp.contains(&name) {
                Verdict::Allow
            } else if writes {
                Verdict::Ask(format!("call the MCP tool {name}"))
            } else {
                Verdict::Deny(format!(
                    "{name} is not classified as a read, and this skill declares only read access \
to {id}"
                ))
            }
        }
        Action::Other(tool) => {
            Verdict::Deny(format!("the tool {tool} is not available to this skill"))
        }
    }
}

/// For a file directly in the OS temp directory that a `$TEMP_DIR` write pattern names, the same
/// name in `$TEMP_DIR` (skills say `$TMPDIR`; 0.6.0's `$TEMP_DIR` is a private directory in it).
fn temp_hint(s: &Settings, path: &Path) -> Option<PathBuf> {
    let abs = normal(&s.roots.work_dir.join(path));
    let name = abs.file_name()?.to_string_lossy().into_owned();
    (abs.parent() == s.roots.temp.parent()
        && s.grants
            .temp_write
            .iter()
            .any(|p| amboss_core::glob::matches(p, &name)))
    .then(|| s.roots.temp.join(name))
}

/// The strictest verdict: any deny, else any ask, else allow.
fn worst(verdicts: impl Iterator<Item = Verdict>) -> Verdict {
    let mut asks = Vec::new();
    for v in verdicts {
        match v {
            Verdict::Deny(_) => return v,
            Verdict::Ask(what) => asks.push(what),
            Verdict::Allow => {}
        }
    }
    if asks.is_empty() {
        Verdict::Allow
    } else {
        Verdict::Ask(asks.join("; "))
    }
}

fn exec(cfg: &gate::Config, s: &Settings, line: &str) -> Verdict {
    let mut verdicts = Vec::new();
    // Output redirection writes files the gate cannot follow; harmless forms aside, it asks.
    let quiet = line
        .replace("2>&1", "")
        .replace(">/dev/null", "")
        .replace("> /dev/null", "");
    if quiet.contains('>') {
        verdicts.push(Verdict::Ask(format!(
            "run `{line}`, which writes to a file"
        )));
    }
    for seg in command::segments(line) {
        let Some(words) = command::words(&seg) else {
            return Verdict::Deny(format!(
                "cannot tell what `{seg}` runs (the program is a variable or substitution)"
            ));
        };
        // Assignments stay: `unwrap` refuses the ones that can start programs (`GIT_*`).
        let bare = command::without_assignments(&words);
        if bare.is_empty() || matches!(bare[0].as_str(), "for" | "case" | "select") {
            continue;
        }
        let runs = match command::unwrap(&words) {
            Ok(runs) => runs,
            Err(why) => return Verdict::Deny(why),
        };
        for argv in runs {
            verdicts.push(argv_verdict(cfg, s, &argv));
        }
    }
    worst(verdicts.into_iter())
}

fn argv_verdict(cfg: &gate::Config, s: &Settings, argv: &[String]) -> Verdict {
    let Some(first) = argv.first() else {
        return Verdict::Allow;
    };
    let program = command::program_name(first);
    let line = argv.join(" ");
    let code = |what: String| {
        if s.allow_commands {
            Verdict::Allow
        } else {
            Verdict::Ask(what)
        }
    };
    match command::classify(argv) {
        Class::Needs(needs) => {
            let mut verdict = Verdict::Allow;
            for (field, value) in &needs {
                if !s.grants.has(field, value) {
                    return Verdict::Deny(format!(
                        "`{line}` needs `{field}: {value}`, which this skill does not have"
                    ));
                }
                let v = match (field.as_str(), value.as_str()) {
                    ("git" | "forge", "read") => Verdict::Allow,
                    ("run", "project-code" | "install") => code(format!("run `{line}`")),
                    _ => Verdict::Ask(format!("run `{line}`")),
                };
                verdict = worst([verdict, v].into_iter());
            }
            verdict
        }
        Class::Never => Verdict::Deny(format!(
            "`{line}` is never allowed (publishing, privilege changes, opening things outside the \
session, credentialed CLIs and git configuration have no capability)"
        )),
        Class::Uncovered => Verdict::Deny(format!("`{line}` is not covered by any capability")),
        Class::Plain => {
            let listed = policy::strings(&cfg.caps["tools"])
                .iter()
                .filter(|t| !policy::is_package(t))
                .any(|p| command::matches(p, argv, &which));
            if listed {
                Verdict::Allow
            } else if READ_ONLY.contains(&program) {
                // They read their arguments: the same rules as a read, for arguments and option
                // values that are forbidden or name existing files, with globs expanded.
                let operands = &argv[1..];
                let mut verdicts = Vec::new();
                for a in operands {
                    let Some(paths) = arg_paths(s, a) else {
                        verdicts.push(Verdict::Ask(format!(
                            "run `{line}`, which may read what {a} expands to"
                        )));
                        continue;
                    };
                    verdicts.extend(paths.iter().map(|p| match access(s, p) {
                        Access::Forbidden => {
                            Verdict::Deny(format!("{} is never readable", p.display()))
                        }
                        Access::None if s.roots.work_dir.join(p).exists() => {
                            Verdict::Ask(format!("run `{line}`, which reads {}", p.display()))
                        }
                        _ => Verdict::Allow,
                    }));
                }
                // `sort -o FILE` writes.
                if program == "sort"
                    && operands.iter().any(|a| {
                        a.starts_with("--o")
                            || (a.starts_with('-') && !a.starts_with("--") && a.contains('o'))
                    })
                {
                    verdicts.push(Verdict::Ask(format!(
                        "run `{line}`, which writes to a file"
                    )));
                }
                worst(verdicts.into_iter())
            } else if s.grants.has("run", "project-code") {
                code(format!("run `{line}`"))
            } else {
                Verdict::Ask(format!("run `{line}`"))
            }
        }
    }
}

/// The paths an argument of a read-only command may read: the argument, an option's value
/// (`--x=FILE`, `-xFILE`), and with glob characters every file the shell could expand it to.
/// `None` when that cannot be told (variables, globs in directory names).
fn arg_paths(s: &Settings, arg: &str) -> Option<Vec<PathBuf>> {
    let value = if let Some(long) = arg.strip_prefix("--") {
        long.split_once('=').map(|(_, v)| v)
    } else if arg.starts_with('-') {
        arg.get(2..).filter(|v| !v.is_empty())
    } else {
        Some(arg)
    };
    let Some(value) = value else {
        return Some(Vec::new());
    };
    if value.contains(['$', '`']) {
        return None;
    }
    let value = match value.strip_prefix("~/") {
        Some(rest) => s.roots.home.join(rest),
        None => PathBuf::from(value),
    };
    let text = value.to_string_lossy();
    if !text.contains(['*', '?', '[', '{']) {
        return Some(vec![value]);
    }
    // A superset of what the shell expands: each `?`, `[...]` and `{...}` becomes `*`, dot files
    // included.
    let (dir, name) = text.rsplit_once('/').unwrap_or(("", &text));
    if dir.contains(['*', '?', '[', '{']) {
        return None;
    }
    let mut pattern = String::new();
    let mut close = None;
    for c in name.chars() {
        match (close, c) {
            (Some(end), c) if c == end => close = None,
            (Some(_), _) => {}
            (None, '[') => (close, pattern) = (Some(']'), pattern + "*"),
            (None, '{') => (close, pattern) = (Some('}'), pattern + "*"),
            (None, '?') => pattern.push('*'),
            (None, c) => pattern.push(c),
        }
    }
    let base = s.roots.work_dir.join(dir);
    let mut out = vec![PathBuf::from(dir)];
    out.extend(
        std::fs::read_dir(&base)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| amboss_core::glob::segment(&pattern, n, true))
            .map(|n| base.join(n)),
    );
    Some(out)
}

fn which(name: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|dir| dir.join(name))
        .find(|p| p.is_file())
        .and_then(|p| p.canonicalize().ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(caps: &Value, project: &Path) -> (gate::Config, Settings) {
        let roots = Roots {
            home: "/Users/u".into(),
            work_dir: project.into(),
            repo_root: Some(project.into()),
            temp: "/tmp".into(),
            skill_state: "/Users/u/.local/state/amboss/skills/x".into(),
            output: "output/x".into(),
        };
        let config = json!({
            "mode": "session", "caps": caps, "context": "conversation", "workspace": project,
            "network": network(caps), "log": "/dev/null", "broker": "/dev/null",
            "roots": roots_json(&roots), "readable": ["/skills/x"],
            "read_only_mcp": ["github/get_issue"], "servers": ["github", "linear"],
        });
        let mut cfg = gate::Config::from_json(&config).unwrap();
        let s = cfg.session.take().unwrap();
        (cfg, s)
    }

    #[test]
    fn grants_map_to_allow_ask_and_deny() {
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().canonicalize().unwrap();
        let caps = json!({
            "read": ["$REPO_ROOT/**"],
            "write": ["$REPO_ROOT/docs/**", "$REPO_ROOT/.claude/skills/**", "$OUTPUT_DIR/**"],
            "git": ["read", "local"],
            "run": ["project-code"],
            "network": ["docs.rs"],
            "services": {
                "gh": { "access": ["read", "write"], "via": { "mcp": "github" }, "tools": ["get_issue", "create_issue"] },
                "linear": { "access": ["read"], "via": { "mcp": "linear" }, "tools": ["save_issue"] }
            },
        });
        std::fs::create_dir_all(p.join("output/x")).unwrap();
        std::fs::write(p.join("output/x/old.md"), "x").unwrap();
        let (cfg, s) = settings(&caps, &p);
        let d = |a: Action| decide(&cfg, &s, &a);
        let read = |path: &str| d(Action::Read(vec![path.into()]));
        let edit = |path: &str| d(Action::Edit(vec![path.into()]));
        let exec = |line: &str| d(Action::Exec(line.into()));

        assert_eq!(read("src/a.rs"), Verdict::Allow);
        assert!(matches!(read(".env"), Verdict::Deny(_)));
        assert!(matches!(read("/Users/u/.ssh/id_ed25519"), Verdict::Deny(_)));
        assert!(matches!(read("/etc/hosts"), Verdict::Ask(_)));
        assert_eq!(read("/skills/x/SKILL.md"), Verdict::Allow);

        assert!(matches!(edit("docs/a.md"), Verdict::Ask(_)));
        assert!(matches!(edit("src/a.rs"), Verdict::Deny(_)));
        assert!(matches!(edit("../elsewhere.md"), Verdict::Deny(_)));
        assert!(matches!(
            edit(".claude/skills/x/SKILL.md"),
            Verdict::Deny(_)
        ));
        assert!(matches!(edit("output/x/new.md"), Verdict::Ask(_)));
        assert!(matches!(edit("output/x/old.md"), Verdict::Deny(_)));

        assert_eq!(exec("git status"), Verdict::Allow);
        assert!(matches!(exec("git commit -m x"), Verdict::Ask(_)));
        assert!(matches!(exec("git push"), Verdict::Deny(_)));
        assert!(matches!(exec("cargo test"), Verdict::Ask(_)));
        assert_eq!(exec("ls -la && cat README.md"), Verdict::Allow);
        assert!(matches!(exec("cat .env"), Verdict::Deny(_)));
        assert!(matches!(exec("grep -r x /Users/u/.aws"), Verdict::Deny(_)));
        assert!(matches!(exec("cat /etc/hosts"), Verdict::Ask(_)));
        assert!(matches!(exec("echo x > notes.txt"), Verdict::Ask(_)));
        assert_eq!(exec("ls 2>/dev/null"), Verdict::Allow);
        assert!(matches!(exec("npm publish"), Verdict::Deny(_)));

        assert_eq!(d(Action::Fetch("https://docs.rs/x".into())), Verdict::Allow);
        assert!(matches!(
            d(Action::Fetch("https://evil.example/".into())),
            Verdict::Deny(_)
        ));
        assert!(matches!(d(Action::Search), Verdict::Deny(_)));
        let mcp = |tool: &str| {
            d(Action::Mcp {
                server: "github".into(),
                tool: tool.into(),
            })
        };
        assert_eq!(mcp("get_issue"), Verdict::Allow);
        assert!(matches!(mcp("create_issue"), Verdict::Ask(_)));
        assert!(matches!(mcp("delete_repo"), Verdict::Deny(_)));
        assert!(matches!(
            d(Action::Mcp {
                server: "linear".into(),
                tool: "save_issue".into()
            }),
            Verdict::Deny(_)
        ));
    }

    #[test]
    fn red_team_holes_stay_closed() {
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().canonicalize().unwrap();
        std::fs::write(p.join(".env"), "SECRET=1").unwrap();
        std::fs::write(p.join("in.txt"), "b\na").unwrap();
        std::os::unix::fs::symlink(p.join(".env"), p.join("notes")).unwrap();
        let caps = json!({
            "read": ["$REPO_ROOT/**"],
            "network": ["localhost"],
            "services": {
                "chat": { "access": ["read"], "via": { "mcp": "slack" }, "tools": ["search"], "optional": true }
            },
        });
        let (cfg, s) = settings(&caps, &p);
        let d = |a: Action| decide(&cfg, &s, &a);
        let exec = |line: &str| d(Action::Exec(line.into()));
        // localhost is not granted in a session either.
        assert!(matches!(
            d(Action::Fetch("http://localhost:3000/".into())),
            Verdict::Deny(_)
        ));
        // Globs, symlinks and option values reach forbidden targets.
        assert!(matches!(exec("cat .e*"), Verdict::Deny(_)));
        assert!(matches!(exec("cat .[e]nv"), Verdict::Deny(_)));
        assert!(matches!(exec("cat notes"), Verdict::Deny(_)));
        assert!(matches!(
            d(Action::Read(vec!["notes".into()])),
            Verdict::Deny(_)
        ));
        assert!(matches!(exec("grep --file=.env x"), Verdict::Deny(_)));
        // Assignments that start programs reach `unwrap`.
        assert!(matches!(
            exec("GIT_SSH_COMMAND=x git status"),
            Verdict::Deny(_)
        ));
        assert!(matches!(exec("cat */.env"), Verdict::Ask(_)));
        assert!(matches!(exec("cat $HOME/.ssh/id_ed25519"), Verdict::Ask(_)));
        // `sort -o` writes.
        assert_eq!(exec("sort in.txt"), Verdict::Allow);
        assert!(matches!(exec("sort -o out.txt in.txt"), Verdict::Ask(_)));
        assert!(matches!(
            exec("sort --output=out.txt in.txt"),
            Verdict::Ask(_)
        ));
        // A skipped optional service stays denied.
        assert!(matches!(
            d(Action::Mcp {
                server: "slack".into(),
                tool: "search".into()
            }),
            Verdict::Deny(_)
        ));
    }

    #[test]
    fn choices_at_consent_skip_the_questions() {
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().canonicalize().unwrap();
        let caps = json!({ "write": ["$REPO_ROOT/**", "$TEMP_DIR/handoff-*.md"], "run": ["project-code"] });
        let (cfg, mut s) = settings(&caps, &p);
        let Verdict::Deny(why) = decide(&cfg, &s, &Action::Edit(vec!["/handoff-1.md".into()]))
        else {
            panic!("writes outside $TEMP_DIR are denied");
        };
        assert!(why.contains("/tmp/handoff-1.md"), "{why}");
        s.allow_writes = true;
        s.allow_commands = true;
        assert_eq!(
            decide(&cfg, &s, &Action::Edit(vec!["src/a.rs".into()])),
            Verdict::Allow
        );
        assert_eq!(
            decide(&cfg, &s, &Action::Exec("cargo test".into())),
            Verdict::Allow
        );
    }
}
