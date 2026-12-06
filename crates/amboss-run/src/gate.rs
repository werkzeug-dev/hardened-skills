// SPDX-License-Identifier: AGPL-3.0-or-later
//! Permission gate: a stdio MCP server inside the sandbox. Claude Code calls its `approve` tool
//! (`--permission-prompt-tool`) before every tool use that is not pre-approved; it allows what the
//! capabilities grant and denies the rest with a reason the agent can act on.
//!
//! Outward actions never run inside the sandbox, which holds no credentials for them. The agent
//! calls the gate's `outward` tool instead; the gate checks the grant and hands the action to the
//! broker in the amboss process outside the sandbox, which asks the user and runs it. The `ask`
//! tool (skills with `asks: true`) reaches the user the same way.
//!
//! Started with a server name, the gate stands in for that MCP server of the user's: it offers the
//! granted tools and forwards each call to the broker, which runs the real server outside the
//! sandbox and confirms calls the user has not marked read-only.

use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};

use amboss_core::command::{self, Class};
use anyhow::{Context, Result};
use serde_json::{Value, json};

/// The permission tool; Claude Code sees it as `mcp__amboss__approve`.
pub const TOOL: &str = "approve";
/// Runs an outward action outside the sandbox after the user confirms it.
pub const OUTWARD: &str = "outward";
/// Asks the user a question (skills with `asks: true`).
pub const ASK: &str = "ask";

/// Commands that only read or change files inside the sandbox, or only start other commands
/// (which are checked themselves after unwrapping); always allowed.
const BUILTINS: &[&str] = &[
    "cd", "pwd", "echo", "printf", "true", "false", "test", "[", "cat", "ls", "head", "tail", "wc",
    "grep", "rg", "sort", "uniq", "diff", "which", "date", "basename", "dirname", "realpath",
    "mkdir", "touch", "cp", "mv", "rm", "sed", "awk", "tr", "cut", "jq", "tee", "sleep", "find",
    "xargs", "env", "nice", "timeout", "nohup", "time", "export", "set", "unset", "read", "local",
    "return", "exit", "shift", "source", ".", "type",
];

/// Shell keywords that may start a segment.
const KEYWORDS: &[&str] = &[
    "do", "done", "then", "else", "elif", "fi", "if", "while", "until", "esac", "{", "}", "!", "in",
];

/// Tools that act only inside the sandbox.
const SAFE_TOOLS: &[&str] = &[
    "Read",
    "Glob",
    "Grep",
    "LS",
    "NotebookRead",
    "TodoWrite",
    "Task",
    "Agent",
    "Skill",
    "ToolSearch",
    "TaskCreate",
    "TaskUpdate",
    "TaskList",
    "TaskGet",
];
const EDIT_TOOLS: &[&str] = &["Edit", "Write", "MultiEdit", "NotebookEdit"];

#[derive(Debug)]
pub struct Config {
    pub caps: Value,
    pub context: String,
    pub workspace: PathBuf,
    /// Hosts the skill may reach (`host` means port 443, or `host:port`).
    pub network: Vec<String>,
    /// MCP tools the harness classifies as read-only.
    pub mcp_read_only: Vec<String>,
    pub log: PathBuf,
    /// The broker's socket (outside-the-sandbox actions and questions).
    pub broker: PathBuf,
    /// Whether the `ask` tool is offered.
    pub asks: bool,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let v: Value = serde_json::from_str(&fs::read_to_string(path)?)?;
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
            mcp_read_only: strings("mcp_read_only"),
            log: path("log")?,
            broker: path("broker")?,
            asks: v["asks"] == true,
        })
    }

    #[must_use]
    pub fn to_json(&self) -> Value {
        json!({
            "caps": self.caps,
            "context": self.context,
            "workspace": self.workspace,
            "network": self.network,
            "mcp_read_only": self.mcp_read_only,
            "log": self.log,
            "broker": self.broker,
            "asks": self.asks,
        })
    }

    fn has(&self, field: &str, value: &str) -> bool {
        let values = self.caps[field].as_array();
        values.is_some_and(|v| v.iter().any(|x| x == value))
            // Any `git` value implies `git: read`; any `forge` value implies reading metadata.
            || (value == "read"
                && matches!(field, "git" | "forge")
                && values.is_some_and(|v| !v.is_empty()))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    Allow,
    /// Outward action: runs outside the sandbox after the user confirms. The text says what.
    Confirm(String),
    Deny(String),
}

/// Decide one tool use.
#[must_use]
pub fn decide(cfg: &Config, tool: &str, input: &Value) -> Decision {
    if SAFE_TOOLS.contains(&tool) {
        return Decision::Allow;
    }
    if EDIT_TOOLS.contains(&tool) {
        let path = input["file_path"]
            .as_str()
            .or_else(|| input["notebook_path"].as_str())
            .unwrap_or("");
        return if Path::new(path).starts_with(&cfg.workspace) {
            Decision::Allow
        } else {
            Decision::Deny(format!(
                "{tool} may only change files inside {}",
                cfg.workspace.display()
            ))
        };
    }
    if tool == format!("mcp__amboss__{OUTWARD}") || tool == format!("mcp__amboss__{ASK}") {
        return Decision::Allow; // checked when the tool runs
    }
    if let Some(rest) = tool.strip_prefix("mcp__") {
        let name = rest.replacen("__", "/", 1);
        let granted = cfg.caps["mcp"]
            .as_array()
            .is_some_and(|v| v.iter().any(|t| t == name.as_str()));
        return if !granted {
            Decision::Deny(format!("the MCP tool {name} is not granted to this skill"))
        } else if cfg.mcp_read_only.contains(&name) {
            Decision::Allow
        } else {
            Decision::Confirm(format!("MCP tool {name}"))
        };
    }
    match tool {
        "Bash" => decide_bash(cfg, input["command"].as_str().unwrap_or("")),
        "WebFetch" => {
            let url = input["url"].as_str().unwrap_or("");
            match url_authority(url) {
                Some((host, port)) if host_allowed(&cfg.network, &host, port) => Decision::Allow,
                Some((host, port)) => Decision::Deny(format!(
                    "{host}:{port} is not in this skill's network allowlist"
                )),
                None => Decision::Deny(format!("cannot tell which host {url} is")),
            }
        }
        "WebSearch" => Decision::Deny(
            "web search runs outside the sandbox's network allowlist and is not available".into(),
        ),
        _ => Decision::Deny(format!("the tool {tool} is not available to this skill")),
    }
}

/// `(host, port)` of an `http(s)://` URL.
#[must_use]
pub fn url_authority(url: &str) -> Option<(String, u16)> {
    let (scheme, rest) = url.split_once("://")?;
    let authority = rest.split(['/', '?', '#']).next()?;
    let authority = authority.rsplit('@').next()?;
    let default = match scheme {
        "https" => 443,
        "http" => 80,
        _ => return None,
    };
    match authority.rsplit_once(':') {
        Some((host, port)) => Some((host.to_lowercase(), port.parse().ok()?)),
        None => Some((authority.to_lowercase(), default)),
    }
}

/// Whether `host:port` is granted: `host` grants port 443, `host:port` that port.
#[must_use]
pub fn host_allowed(allowed: &[String], host: &str, port: u16) -> bool {
    allowed
        .iter()
        .any(|a| *a == format!("{host}:{port}") || (port == 443 && a == host))
}

fn decide_bash(cfg: &Config, line: &str) -> Decision {
    let mut outward = Vec::new();
    for seg in command::segments(line) {
        let Some(words) = command::words(&seg) else {
            return Decision::Deny(format!(
                "cannot tell what `{seg}` runs (the program is a variable or substitution)"
            ));
        };
        let words = command::without_assignments(&words);
        // Shell keywords: the command (if any) follows them; `for x in …` only assigns.
        let words: Vec<String> = match words.first().map(String::as_str) {
            Some("for" | "case" | "select") => continue,
            Some(k) if KEYWORDS.contains(&k) => words[1..].to_vec(),
            _ => words,
        };
        if words.is_empty() {
            continue;
        }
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
    if BUILTINS.contains(&program) || KEYWORDS.contains(&program) {
        return Decision::Allow;
    }
    let line = argv.join(" ");
    match command::classify(argv, &cfg.context) {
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
            "`{line}` is never allowed here (publishing, privilege changes, opening things outside \
the sandbox and git configuration have no capability)"
        )),
        Class::Uncovered => Decision::Deny(format!("`{line}` is not covered by any capability")),
        Class::Plain => {
            let listed = cfg.caps["commands"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .any(|p| command::matches(p, argv, &which));
            if listed || cfg.has("run", "project-code") {
                Decision::Allow
            } else {
                Decision::Deny(format!("`{program}` is not in this skill's commands"))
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
        ("git", "push") | ("forge", "issues:write" | "pulls:write") | ("run", "agents")
    )
}

/// Serve the gate over stdio until Claude Code closes it; with `server`, stand in for that MCP
/// server.
pub fn serve(config: &Path, server: Option<&str>) -> Result<()> {
    let cfg = Config::load(config)?;
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    for line in BufReader::new(stdin.lock()).lines() {
        let line = line?;
        let Ok(msg) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let Some(id) = msg.get("id").cloned() else {
            continue;
        }; // notifications
        let result = match msg["method"].as_str().unwrap_or("") {
            "initialize" => Ok(json!({
                "protocolVersion": msg["params"]["protocolVersion"].as_str().unwrap_or("2025-06-18"),
                "capabilities": { "tools": {} },
                "serverInfo": { "name": server.unwrap_or("amboss"), "version": env!("CARGO_PKG_VERSION") }
            })),
            "ping" => Ok(json!({})),
            "tools/list" if server.is_some() => {
                broker(&cfg, &json!({ "kind": "mcp-list", "server": server }))
                    .and_then(|out| serde_json::from_str(&out).map_err(|e| e.to_string()))
                    .map(|tools: Value| json!({ "tools": tools }))
                    .map_err(|e| json!({ "code": -32603, "message": e }))
            }
            "tools/call" if server.is_some() => {
                let reply = broker(
                    &cfg,
                    &json!({
                        "kind": "mcp-call",
                        "server": server,
                        "tool": msg["params"]["name"],
                        "arguments": msg["params"]["arguments"],
                    }),
                );
                Ok(match reply.map(|out| serde_json::from_str::<Value>(&out)) {
                    Ok(Ok(result)) => result,
                    Ok(Err(e)) => {
                        json!({ "content": [{ "type": "text", "text": e.to_string() }], "isError": true })
                    }
                    Err(e) => {
                        json!({ "content": [{ "type": "text", "text": e }], "isError": true })
                    }
                })
            }
            "tools/list" => Ok(json!({ "tools": tools(&cfg) })),
            "tools/call" => {
                let args = &msg["params"]["arguments"];
                let text = match msg["params"]["name"].as_str().unwrap_or("") {
                    OUTWARD => outward(&cfg, args["command"].as_str().unwrap_or("")),
                    ASK if cfg.asks => broker(
                        &cfg,
                        &json!({
                            "kind": "ask",
                            "question": args["question"].as_str().unwrap_or(""),
                        }),
                    ),
                    _ => Ok(answer(
                        &cfg,
                        args["tool_name"].as_str().unwrap_or(""),
                        &args["input"],
                    )
                    .to_string()),
                };
                Ok(match text {
                    Ok(t) => json!({ "content": [{ "type": "text", "text": t }] }),
                    Err(e) => {
                        json!({ "content": [{ "type": "text", "text": e }], "isError": true })
                    }
                })
            }
            other => Err(json!({ "code": -32601, "message": format!("unknown method {other}") })),
        };
        let reply = match result {
            Ok(r) => json!({ "jsonrpc": "2.0", "id": id, "result": r }),
            Err(e) => json!({ "jsonrpc": "2.0", "id": id, "error": e }),
        };
        writeln!(stdout, "{reply}")?;
        stdout.flush()?;
    }
    Ok(())
}

fn tools(cfg: &Config) -> Vec<Value> {
    let mut tools = vec![
        json!({
            "name": TOOL,
            "description": "Decides whether a tool use is allowed for this hardened skill.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "tool_name": { "type": "string" },
                    "input": { "type": "object" },
                    "tool_use_id": { "type": "string" }
                },
                "required": ["tool_name", "input"]
            }
        }),
        json!({
            "name": OUTWARD,
            "description": "Run one outward action (git push, a forge write such as gh issue \
        comment or gh pr create) outside the sandbox with the user's credentials, after the user \
        confirms it. Pass exactly one command, no pipes or &&.",
            "inputSchema": {
                "type": "object",
                "properties": { "command": { "type": "string" } },
                "required": ["command"]
            }
        }),
    ];
    if cfg.asks {
        tools.push(json!({
            "name": ASK,
            "description": "Ask the user a question and wait for the answer. Use it where the \
        skill's instructions say to confirm or ask.",
            "inputSchema": {
                "type": "object",
                "properties": { "question": { "type": "string" } },
                "required": ["question"]
            }
        }));
    }
    tools
}

/// The `outward` tool: check the command, then let the broker confirm and run it.
fn outward(cfg: &Config, command_line: &str) -> Result<String, String> {
    let segments = command::segments(command_line);
    let [segment] = segments.as_slice() else {
        return Err("pass exactly one command".into());
    };
    let argv = command::words(segment).ok_or("cannot tell what this command runs")?;
    if command::unwrap(&argv).map_err(|e| e.clone())? != [argv.clone()] {
        return Err("pass the command itself, without wrappers".into());
    }
    let result = match decide_argv(cfg, &argv) {
        Decision::Confirm(_) => broker(cfg, &json!({ "kind": "outward", "argv": argv })),
        Decision::Allow => Err("not an outward action; run it with Bash".into()),
        Decision::Deny(why) => Err(why),
    };
    let (outcome, message) = match &result {
        Ok(_) => ("ran", String::new()),
        Err(e) => ("declined", e.clone()),
    };
    log(
        &cfg.log,
        outcome,
        OUTWARD,
        &format!("outward: {command_line}"),
        &message,
    );
    result
}

/// One request to the broker outside the sandbox.
fn broker(cfg: &Config, request: &Value) -> Result<String, String> {
    let talk = || -> std::io::Result<Value> {
        let mut stream = UnixStream::connect(&cfg.broker)?;
        writeln!(stream, "{request}")?;
        let mut line = String::new();
        BufReader::new(stream).read_line(&mut line)?;
        Ok(serde_json::from_str(&line).unwrap_or(Value::Null))
    };
    let reply = talk().map_err(|e| format!("amboss is not reachable: {e}"))?;
    let output = reply["output"].as_str().unwrap_or("").to_string();
    if reply["ok"] == true {
        Ok(output)
    } else {
        Err(output)
    }
}

/// The permission answer Claude Code expects.
fn answer(cfg: &Config, tool: &str, input: &Value) -> Value {
    let summary = summarize(tool, input);
    let (allowed, outcome, message) = match decide(cfg, tool, input) {
        Decision::Allow => (true, "allow", String::new()),
        // The call goes to the broker, which confirms it with the user.
        Decision::Confirm(_) if tool.starts_with("mcp__") => (true, "allow", String::new()),
        Decision::Deny(why) => (false, "deny", why),
        Decision::Confirm(what) => (
            false,
            "redirect",
            format!(
                "outward actions do not run in the sandbox. Run each one alone with the \
mcp__amboss__{OUTWARD} tool, which asks the user and runs it with their credentials:\n{what}"
            ),
        ),
    };
    log(&cfg.log, outcome, tool, &summary, &message);
    if allowed {
        json!({ "behavior": "allow", "updatedInput": input })
    } else {
        json!({ "behavior": "deny", "message": message })
    }
}

fn summarize(tool: &str, input: &Value) -> String {
    let s = input["command"]
        .as_str()
        .or_else(|| input["file_path"].as_str())
        .or_else(|| input["url"].as_str())
        .map_or_else(|| input.to_string(), str::to_owned);
    let first = s.lines().next().unwrap_or("");
    format!("{tool}: {}", first.chars().take(160).collect::<String>())
}

fn log(path: &Path, outcome: &str, tool: &str, summary: &str, message: &str) {
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(
            f,
            "{}",
            json!({ "outcome": outcome, "tool": tool, "summary": summary, "message": message })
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
            mcp_read_only: vec![],
            log: "/dev/null".into(),
            broker: "/dev/null".into(),
            asks: false,
        }
    }

    fn bash(c: &Config, cmd: &str) -> Decision {
        decide(c, "Bash", &json!({ "command": cmd }))
    }

    #[test]
    fn bash_decisions() {
        let c = cfg(json!({ "git": ["read", "commit"], "run": ["project-code"] }));
        assert_eq!(bash(&c, "git -C /x --no-pager status"), Decision::Allow);
        let forge = cfg(json!({ "forge": ["pulls:read"] }));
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
        assert!(matches!(bash(&c, "$cmd"), Decision::Deny(_)));
        assert_eq!(
            bash(&c, "for f in a b; do git log -1 \"$f\"; done"),
            Decision::Allow
        );

        let ro =
            cfg(json!({ "commands": ["mktemp -d"], "forge": ["issues:read", "issues:write"] }));
        assert_eq!(bash(&ro, "ls -la && mktemp -d"), Decision::Allow);
        assert!(matches!(bash(&ro, "mktemp -d x"), Decision::Deny(_)));
        assert!(matches!(bash(&ro, "open index.html"), Decision::Deny(_)));
        assert!(matches!(bash(&ro, "cargo test"), Decision::Deny(_)));
        assert_eq!(bash(&ro, "gh issue view 3"), Decision::Allow);
        assert_eq!(
            bash(&ro, "gh issue comment 3 --body hi"),
            Decision::Confirm("gh issue comment 3 --body hi".into())
        );
    }

    #[test]
    fn tool_decisions() {
        let c = cfg(json!({ "mcp": ["github/get_issue"] }));
        assert_eq!(
            decide(&c, "Edit", &json!({ "file_path": "/run/ws/a.md" })),
            Decision::Allow
        );
        assert!(matches!(
            decide(&c, "Write", &json!({ "file_path": "/etc/x" })),
            Decision::Deny(_)
        ));
        let fetch = |url: &str| decide(&c, "WebFetch", &json!({ "url": url }));
        assert_eq!(fetch("https://docs.rs/x"), Decision::Allow);
        assert!(matches!(fetch("https://docs.rs:8443/"), Decision::Deny(_)));
        assert!(matches!(fetch("http://docs.rs/"), Decision::Deny(_)));
        assert_eq!(fetch("http://localhost:3000/"), Decision::Allow);
        assert!(matches!(fetch("https://evil.example/"), Decision::Deny(_)));
        assert!(matches!(
            decide(&c, "WebSearch", &json!({})),
            Decision::Deny(_)
        ));
        assert!(matches!(
            decide(&c, "mcp__github__get_issue", &json!({})),
            Decision::Confirm(_)
        ));
        assert!(matches!(
            decide(&c, "mcp__github__delete_repo", &json!({})),
            Decision::Deny(_)
        ));
    }
}
