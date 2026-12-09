// SPDX-License-Identifier: AGPL-3.0-or-later
//! Permission gate: decides each action the agent takes against the skill's capabilities.
//!
//! Harness-free: the harness integration translates its own tool calls (a hook's input) into an
//! [`Action`] and calls [`check`], which answers with nothing (allowed) or the reason the agent
//! sees. Unknown tools are [`Action::Other`] and are denied. The gate is a guardrail that makes
//! the grants precise and tells the agent why; files, network and credentials are enforced by the
//! sandbox, the proxy and the broker, whatever the harness does with the answer.
//!
//! Outward actions never run inside the sandbox. The agent calls the `outward` tool of the
//! `amboss` MCP server instead ([`crate::tools`]); the broker outside the sandbox asks the user
//! and runs it.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use amboss_core::command::{self, Class};
use amboss_core::policy;
use anyhow::{Context, Result};
use serde_json::{Value, json};

/// Runs an outward action outside the sandbox after the user confirms it.
pub const OUTWARD: &str = "outward";
/// Asks the user a question (skills with `asks: true`).
pub const ASK: &str = "ask";

/// Commands that only read or change files inside the sandbox, or only start other commands
/// (which are checked themselves after unwrapping); always allowed.
const BUILTINS: &[&str] = &[
    "cd", "pwd", "echo", "printf", "true", "false", "test", "[", "cat", "ls", "head", "tail", "wc",
    "grep", "rg", "sort", "uniq", "diff", "which", "date", "basename", "dirname", "realpath",
    "mkdir", "touch", "cp", "mv", "rm", "awk", "tr", "cut", "jq", "sleep", "find", "xargs", "env",
    "nice", "timeout", "nohup", "time", "export", "set", "unset", "read", "local", "return",
    "exit", "shift", "source", ".", "type",
];

/// Shell keywords that may start a segment.
const KEYWORDS: &[&str] = &[
    "do", "done", "then", "else", "elif", "fi", "if", "while", "until", "esac", "{", "}", "!", "in",
];

#[derive(Debug)]
pub struct Config {
    pub caps: Value,
    pub context: String,
    pub workspace: PathBuf,
    /// Hosts the skill may reach (`host` means port 443, or `host:port`).
    pub network: Vec<String>,
    pub log: PathBuf,
    /// The broker's socket (outside-the-sandbox actions and questions).
    pub broker: PathBuf,
    /// Whether the `ask` tool is offered.
    pub asks: bool,
    /// Set when the skill runs in the user's session instead of the sandbox.
    pub(crate) session: Option<crate::session::Settings>,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        Self::from_json(&serde_json::from_str(&fs::read_to_string(path)?)?)
    }

    pub fn from_json(v: &Value) -> Result<Self> {
        let strings = |k: &str| -> Vec<String> {
            v[k].as_array()
                .into_iter()
                .flatten()
                .filter_map(|s| s.as_str().map(str::to_owned))
                .collect()
        };
        let path = |k: &str| -> Result<PathBuf> {
            Ok(PathBuf::from(v[k].as_str().with_context(|| k.to_string())?))
        };
        Ok(Self {
            caps: v["caps"].clone(),
            context: v["context"].as_str().unwrap_or("isolated").to_string(),
            workspace: path("workspace")?,
            network: strings("network"),
            log: path("log")?,
            broker: path("broker")?,
            asks: v["asks"] == true,
            session: if v["mode"] == "session" {
                Some(crate::session::Settings::load(v)?)
            } else {
                None
            },
        })
    }

    #[must_use]
    pub fn to_json(&self) -> Value {
        json!({
            "caps": self.caps,
            "context": self.context,
            "workspace": self.workspace,
            "network": self.network,
            "log": self.log,
            "broker": self.broker,
            "asks": self.asks,
        })
    }

    fn has(&self, field: &str, value: &str) -> bool {
        policy::has(&self.caps, field, value)
    }
}

/// One thing the agent wants to do, as the harness integration reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Something that changes nothing and reads nothing (planning, to-do lists).
    Internal,
    /// Reading these files or listing these folders (absolute, or relative to the working
    /// directory). In a sandbox the sandbox confines reads.
    Read(Vec<PathBuf>),
    /// A shell command line.
    Exec(String),
    /// Creating, changing or deleting these files (absolute, or relative to the working
    /// directory).
    Edit(Vec<PathBuf>),
    /// Fetching a URL.
    Fetch(String),
    /// A web search run outside the proxy (by the model provider or the harness's search service).
    Search,
    /// A tool of an MCP server, by the names the server uses.
    Mcp { server: String, tool: String },
    /// Any other tool, by name. Denied.
    Other(String),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    Allow,
    /// Outward action: runs outside the sandbox after the user confirms. The text says what.
    Confirm(String),
    Deny(String),
}

/// Decide one action.
#[must_use]
pub fn decide(cfg: &Config, action: &Action) -> Decision {
    match action {
        Action::Internal | Action::Read(_) => Decision::Allow,
        Action::Exec(line) => decide_bash(cfg, line),
        Action::Edit(paths) => {
            let outside = paths
                .iter()
                .map(|p| cfg.workspace.join(p))
                .find(|p| !normal(p).starts_with(&cfg.workspace));
            match outside {
                None => Decision::Allow,
                Some(p) => Decision::Deny(format!(
                    "{} is outside {}; only files there may change",
                    p.display(),
                    cfg.workspace.display()
                )),
            }
        }
        Action::Fetch(url) => match url_authority(url) {
            Some((host, port)) if host_allowed(&cfg.network, &host, port) => Decision::Allow,
            Some((host, port)) => Decision::Deny(format!(
                "{host}:{port} is not in this skill's network allowlist"
            )),
            None => Decision::Deny(format!("cannot tell which host {url} is")),
        },
        Action::Search if cfg.has("provider", "search") => Decision::Allow,
        Action::Search => Decision::Deny("web search needs `provider: search`".into()),
        // amboss's own tools check their input when they run; the stand-ins for the user's
        // servers forward to the broker, which checks the grant again and confirms each call.
        Action::Mcp { server, .. } if server == "amboss" => Decision::Allow,
        Action::Mcp { server, tool } => {
            if policy::mcp_grant(&cfg.caps, server, tool).is_some() {
                Decision::Allow
            } else {
                Decision::Deny(format!(
                    "the MCP tool {server}/{tool} is not granted to this skill"
                ))
            }
        }
        Action::Other(tool) => {
            Decision::Deny(format!("the tool {tool} is not available to this skill"))
        }
    }
}

/// `path` without `.` and `..` components (lexically; the sandbox sees the real paths).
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

/// What the harness does with a tool call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Allow,
    /// Ask the user through the harness's own permission prompt (sessions only), with this
    /// description of what the agent wants to do.
    Ask(String),
    /// Refuse, with what the agent should be told.
    Deny(String),
}

/// The gate for a harness hook: decide `action` for the run or session named by `AMBOSS_GATE`
/// (set in the agent's environment) and log it. Outside amboss (`AMBOSS_GATE` unset) everything
/// is allowed.
#[must_use]
pub fn check(action: &Action) -> Verdict {
    let Some(path) = std::env::var_os(GATE_ENV) else {
        return Verdict::Allow;
    };
    let cfg = match Config::load(Path::new(&path)) {
        Ok(cfg) => cfg,
        Err(e) => {
            return Verdict::Deny(format!("amboss cannot read its gate configuration: {e:#}"));
        }
    };
    let verdict = match &cfg.session {
        Some(s) => crate::session::decide(&cfg, s, action),
        None => match decide(&cfg, action) {
            Decision::Allow => Verdict::Allow,
            Decision::Deny(why) => Verdict::Deny(why),
            Decision::Confirm(what) => Verdict::Deny(format!(
                "outward actions do not run in the sandbox. Run each one alone with the `{OUTWARD}` \
tool of the `amboss` MCP server, which asks the user and runs it with their credentials:\n{what}"
            )),
        },
    };
    let (outcome, message) = match &verdict {
        Verdict::Allow => ("allow", ""),
        Verdict::Ask(what) => ("ask", what.as_str()),
        Verdict::Deny(why) => ("deny", why.as_str()),
    };
    log(&cfg.log, outcome, &summarize(action), message);
    verdict
}

/// The environment variable that points the gate at a run's configuration.
pub const GATE_ENV: &str = "AMBOSS_GATE";

fn summarize(action: &Action) -> String {
    let s = match action {
        Action::Internal => "internal".to_string(),
        Action::Read(paths) => format!(
            "read: {}",
            paths
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Action::Exec(line) => format!("exec: {line}"),
        Action::Edit(paths) => format!(
            "edit: {}",
            paths
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Action::Fetch(url) => format!("fetch: {url}"),
        Action::Search => "search".into(),
        Action::Mcp { server, tool } => format!("mcp: {server}/{tool}"),
        Action::Other(tool) => format!("tool: {tool}"),
    };
    let first = s.lines().next().unwrap_or("");
    first.chars().take(160).collect()
}

/// `(host, port)` of an `http(s)://` URL. `None` for anything a client could read differently:
/// backslashes, control characters or spaces, a user part (`user@host`), or a host that is not
/// a plain DNS name or a bracketed IPv6 address.
#[must_use]
pub fn url_authority(url: &str) -> Option<(String, u16)> {
    if url.contains(|c: char| c == '\\' || c.is_control() || c.is_whitespace()) {
        return None;
    }
    let (scheme, rest) = url.split_once("://")?;
    let authority = rest.split(['/', '?', '#']).next()?.to_lowercase();
    let default = match scheme.to_lowercase().as_str() {
        "https" => 443,
        "http" => 80,
        _ => return None,
    };
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port)) if !port.contains(']') => (host, port.parse().ok()?),
        _ => (authority.as_str(), default),
    };
    let ipv6 = host
        .strip_prefix('[')
        .and_then(|h| h.strip_suffix(']'))
        .is_some_and(|h| {
            h.chars()
                .all(|c| c.is_ascii_hexdigit() || c == ':' || c == '.')
        });
    let name = !host.is_empty()
        && host
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-');
    (ipv6 || name).then(|| (host.to_string(), port))
}

/// Whether `host:port` is granted: `host` grants port 443, `host:port` that port, `public` every
/// public DNS name on port 443: not an IP literal (`127.1` and `0x7f000001` included), a
/// single label, a name ending in a dot, or `localhost`. Addresses are checked when connecting.
#[must_use]
pub fn host_allowed(allowed: &[String], host: &str, port: u16) -> bool {
    let last = host.rsplit('.').next().unwrap_or(host);
    let literal =
        host.starts_with('[') || last.chars().all(|c| c.is_ascii_digit()) || last.starts_with("0x");
    let public = !literal
        && host.contains('.')
        && !host.ends_with('.')
        && !host.starts_with('.')
        && host != "localhost"
        && !host.ends_with(".localhost");
    allowed.iter().any(|a| {
        *a == format!("{host}:{port}")
            || (port == 443 && a == host)
            || (port == 443 && a == "public" && public)
    })
}

fn decide_bash(cfg: &Config, line: &str) -> Decision {
    let mut outward = Vec::new();
    for seg in command::segments(line) {
        let Some(words) = command::words(&seg) else {
            return Decision::Deny(format!(
                "cannot tell what `{seg}` runs (the program is a variable or substitution)"
            ));
        };
        // Shell keywords: the command (if any) follows them; `for x in …` only assigns.
        // Assignments stay: `unwrap` refuses the ones that can start programs.
        let bare = command::without_assignments(&words);
        let words: Vec<String> = match bare.first().map(String::as_str) {
            Some("for" | "case" | "select") => continue,
            Some(k) if KEYWORDS.contains(&k) => bare[1..].to_vec(),
            _ => words,
        };
        let runs = match command::unwrap(&words) {
            Ok(runs) => runs,
            Err(why) => return Decision::Deny(why),
        };
        for argv in runs {
            match decide_argv(cfg, &argv) {
                Decision::Allow => {}
                Decision::Confirm(what) => outward.push(what),
                deny @ Decision::Deny(_) => return deny,
            }
        }
    }
    if outward.is_empty() {
        Decision::Allow
    } else {
        Decision::Confirm(outward.join("\n"))
    }
}

/// Decide one command (already unwrapped).
#[must_use]
pub fn decide_argv(cfg: &Config, argv: &[String]) -> Decision {
    let Some(first) = argv.first() else {
        return Decision::Allow;
    };
    let program = command::program_name(first);
    // `sort -o file` writes a file.
    let writes = program == "sort"
        && argv[1..].iter().any(|w| {
            w.starts_with("--o") || (!w.starts_with("--") && w.starts_with('-') && w.contains('o'))
        });
    if (BUILTINS.contains(&program) && !writes) || KEYWORDS.contains(&program) {
        return Decision::Allow;
    }
    let line = argv.join(" ");
    match command::classify(argv) {
        Class::Needs(needs) => {
            let mut outward = false;
            for (field, value) in &needs {
                if !cfg.has(field, value) {
                    return Decision::Deny(format!(
                        "`{line}` needs `{field}: {value}`, which this skill does not have"
                    ));
                }
                outward |= is_outward(field, value);
            }
            if outward {
                Decision::Confirm(line)
            } else {
                Decision::Allow
            }
        }
        Class::Never => Decision::Deny(format!(
            "`{line}` is never allowed (publishing, privilege changes, opening things outside the \
sandbox, credentialed CLIs and git configuration have no capability)"
        )),
        Class::Uncovered => Decision::Deny(format!("`{line}` is not covered by any capability")),
        Class::Plain => {
            let listed = policy::strings(&cfg.caps["tools"])
                .iter()
                .filter(|t| !policy::is_package(t))
                .any(|p| command::matches(p, argv, &which));
            if listed || cfg.has("run", "project-code") {
                Decision::Allow
            } else {
                Decision::Deny(format!("`{program}` is not in this skill's tools"))
            }
        }
    }
}

fn which(name: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|dir| dir.join(name))
        .find(|p| p.is_file())
        .and_then(|p| p.canonicalize().ok())
}

fn is_outward(field: &str, value: &str) -> bool {
    matches!(
        (field, value),
        ("git", "push") | ("forge", "write") | ("run", "agents")
    )
}

pub(crate) fn log(path: &Path, outcome: &str, summary: &str, message: &str) {
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(
            f,
            "{}",
            json!({ "outcome": outcome, "summary": summary, "message": message })
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(caps: Value) -> Config {
        Config {
            caps,
            context: "isolated".into(),
            workspace: "/run/ws".into(),
            network: vec!["docs.rs".into(), "localhost:3000".into()],
            log: "/dev/null".into(),
            broker: "/dev/null".into(),
            asks: false,
            session: None,
        }
    }

    fn bash(c: &Config, cmd: &str) -> Decision {
        decide(c, &Action::Exec(cmd.into()))
    }

    #[test]
    fn bash_decisions() {
        let c = cfg(json!({ "git": ["read", "local"], "run": ["project-code"] }));
        assert_eq!(bash(&c, "git -C /x --no-pager status"), Decision::Allow);
        let forge = cfg(json!({ "services": { "forge": { "access": ["read"] } } }));
        assert_eq!(bash(&forge, "gh repo view --json name"), Decision::Allow);
        assert!(matches!(bash(&c, "gh repo view"), Decision::Deny(_)));
        assert_eq!(
            bash(
                &c,
                "git add -A && git commit -m \"$(cat <<'EOF'\nmsg\nEOF\n)\""
            ),
            Decision::Allow
        );
        assert_eq!(bash(&c, "cargo test"), Decision::Allow);
        assert_eq!(
            bash(&c, "git status; git push origin main"),
            Decision::Deny(
                "`git push origin main` needs `git: push`, which this skill does not have".into()
            )
        );
        assert!(matches!(bash(&c, "env FOO=1 git push"), Decision::Deny(_)));
        assert!(matches!(bash(&c, "sh -c 'git push'"), Decision::Deny(_)));
        assert!(matches!(
            bash(&c, "git -c core.hooksPath=/tmp status"),
            Decision::Deny(_)
        ));
        assert!(matches!(bash(&c, "npm publish"), Decision::Deny(_)));
        assert!(matches!(bash(&c, "python3 -c 'x'"), Decision::Deny(_)));
        assert!(matches!(
            bash(&c, "GIT_SSH_COMMAND=x git fetch"),
            Decision::Deny(_)
        ));
        let none = cfg(json!({}));
        assert_eq!(bash(&none, "sort a | uniq"), Decision::Allow);
        assert!(matches!(bash(&none, "sort -o b a"), Decision::Deny(_)));
        assert!(matches!(bash(&none, "sort -ob a"), Decision::Deny(_)));
        assert!(matches!(
            bash(&none, "sort --output=b a"),
            Decision::Deny(_)
        ));
        assert!(matches!(bash(&none, "echo x | tee b"), Decision::Deny(_)));
        assert!(matches!(bash(&c, "$cmd"), Decision::Deny(_)));
        assert_eq!(
            bash(&c, "for f in a b; do git log -1 \"$f\"; done"),
            Decision::Allow
        );

        let ro = cfg(json!({
            "tools": ["mktemp -d"],
            "services": { "forge": { "access": ["read", "write"] } }
        }));
        assert_eq!(bash(&ro, "ls -la && mktemp -d"), Decision::Allow);
        assert!(matches!(bash(&ro, "mktemp -d x"), Decision::Deny(_)));
        assert!(matches!(bash(&ro, "open index.html"), Decision::Deny(_)));
        assert!(matches!(bash(&ro, "cargo test"), Decision::Deny(_)));
        assert_eq!(bash(&ro, "gh issue view 3"), Decision::Allow);
        assert!(matches!(bash(&ro, "gh pr merge 3"), Decision::Deny(_)));
        assert!(matches!(
            bash(&ro, "gcloud projects list"),
            Decision::Deny(_)
        ));
        assert_eq!(
            bash(&ro, "gh issue comment 3 --body hi"),
            Decision::Confirm("gh issue comment 3 --body hi".into())
        );
    }

    #[test]
    fn action_decisions() {
        let c = cfg(json!({ "services": {
            "gh": { "access": ["read"], "via": { "mcp": "github" }, "tools": ["get_issue"] }
        } }));
        let edit = |p: &str| decide(&c, &Action::Edit(vec![p.into()]));
        assert_eq!(edit("/run/ws/a.md"), Decision::Allow);
        assert_eq!(edit("docs/a.md"), Decision::Allow);
        assert!(matches!(edit("/etc/x"), Decision::Deny(_)));
        assert!(matches!(edit("../outside.md"), Decision::Deny(_)));
        let fetch = |url: &str| decide(&c, &Action::Fetch(url.into()));
        assert_eq!(fetch("https://docs.rs/x"), Decision::Allow);
        assert!(matches!(fetch("https://docs.rs:8443/"), Decision::Deny(_)));
        assert!(matches!(fetch("http://docs.rs/"), Decision::Deny(_)));
        assert_eq!(fetch("http://localhost:3000/"), Decision::Allow);
        assert!(matches!(fetch("https://evil.example/"), Decision::Deny(_)));
        let public = vec!["public".to_string()];
        assert!(host_allowed(&public, "docs.rs", 443));
        assert!(!host_allowed(&public, "docs.rs", 8443));
        assert!(!host_allowed(&public, "localhost", 443));
        for url in [
            "https://evil.example\\@docs.rs/",
            "https://user@docs.rs/",
            "https://docs.rs%2f@x/",
            "https://docs.rs\t/",
        ] {
            assert_eq!(url_authority(url), None, "{url}");
        }
        for url in [
            "https://127.0.0.1/",
            "https://169.254.169.254/",
            "https://127.1/",
            "https://0x7f000001/",
            "https://[::1]/",
            "https://intranet/",
            "https://localhost./",
            "https://docs.rs./",
            "https://app.localhost/",
        ] {
            let (host, port) = url_authority(url).unwrap();
            assert!(!host_allowed(&public, &host, port), "{url}");
        }
        assert!(matches!(decide(&c, &Action::Search), Decision::Deny(_)));
        let mcp = |server: &str, tool: &str| {
            decide(
                &c,
                &Action::Mcp {
                    server: server.into(),
                    tool: tool.into(),
                },
            )
        };
        assert_eq!(mcp("github", "get_issue"), Decision::Allow);
        assert!(matches!(mcp("github", "delete_repo"), Decision::Deny(_)));
        assert_eq!(mcp("amboss", "outward"), Decision::Allow);
        assert_eq!(decide(&c, &Action::Internal), Decision::Allow);
        assert!(matches!(
            decide(&c, &Action::Other("Teleport".into())),
            Decision::Deny(_)
        ));
    }
}
