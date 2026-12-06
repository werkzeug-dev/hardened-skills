// SPDX-License-Identifier: AGPL-3.0-or-later
//! The user's MCP servers, reached from outside the sandbox (README "MCP tools").
//!
//! Servers often hold credentials, and a run never holds outward-capable credentials, so they do
//! not start inside the sandbox. The gate offers the granted tools to the agent and forwards each
//! call to the broker, which talks to the server configured in Claude Code over stdio.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

/// A server as configured in Claude Code (user or local scope).
#[derive(Debug, Clone, PartialEq)]
pub struct Server {
    pub config: Value,
}

impl Server {
    /// What consent binds to: the command and its arguments, or the URL.
    #[must_use]
    pub fn identity(&self) -> String {
        let c = &self.config;
        if let Some(url) = c["url"].as_str() {
            return url.to_string();
        }
        let mut parts = vec![c["command"].as_str().unwrap_or("").to_string()];
        parts.extend(
            c["args"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|a| a.as_str().map(str::to_owned)),
        );
        parts.join(" ")
    }

    fn is_stdio(&self) -> bool {
        self.config["command"].is_string()
            && matches!(self.config["type"].as_str(), None | Some("stdio"))
    }
}

/// `server` of each granted `server/tool`.
#[must_use]
pub fn granted_servers(caps: &Value) -> Vec<String> {
    let mut out: Vec<String> = caps["mcp"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| Some(t.as_str()?.split_once('/')?.0.to_string()))
        .collect();
    out.sort();
    out.dedup();
    out
}

/// Look up the granted servers in Claude Code's configuration (`~/.claude.json`): the project's
/// local scope first, then user scope. Project `.mcp.json` files are not used: they come with the
/// repository.
pub fn resolve(caps: &Value, home: &Path, project: &Path) -> Result<BTreeMap<String, Server>> {
    let names = granted_servers(caps);
    if names.is_empty() {
        return Ok(BTreeMap::new());
    }
    let file = home.join(".claude.json");
    let config: Value = std::fs::read_to_string(&file)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(Value::Null);
    lookup(&config, &names, project)
}

fn lookup(config: &Value, names: &[String], project: &Path) -> Result<BTreeMap<String, Server>> {
    let local = &config["projects"][project.to_string_lossy().as_ref()]["mcpServers"];
    let mut out = BTreeMap::new();
    for name in names {
        if name == "amboss" {
            bail!("an MCP server named `amboss` collides with amboss's own tools; rename it");
        }
        let Some(found) = [local, &config["mcpServers"]]
            .into_iter()
            .find_map(|scope| scope.get(name.as_str()).filter(|v| v.is_object()))
        else {
            bail!(
                "the skill uses the MCP server `{name}`, which is not configured in Claude Code. Add \
it with `claude mcp add --scope user {name} -- <command>` (or --scope local for this project)."
            );
        };
        let server = Server {
            config: found.clone(),
        };
        if !server.is_stdio() {
            bail!(
                "the MCP server `{name}` is reached over HTTP ({}); amboss run supports stdio servers \
only for now",
                server.identity()
            );
        }
        out.insert(name.clone(), server);
    }
    Ok(out)
}

/// A running stdio server.
#[derive(Debug)]
pub struct Client {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: u64,
}

impl Client {
    /// Start the server in `cwd` with the user's environment plus its configured `env`, and
    /// complete the MCP handshake.
    pub fn start(server: &Server, cwd: &Path) -> Result<Self> {
        let c = &server.config;
        let mut cmd = Command::new(c["command"].as_str().context("no command")?);
        cmd.args(
            c["args"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str),
        )
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
        for (k, v) in c["env"].as_object().into_iter().flatten() {
            if let Some(v) = v.as_str() {
                cmd.env(k, v);
            }
        }
        let mut child = cmd
            .spawn()
            .with_context(|| format!("starting {}", server.identity()))?;
        let stdin = child.stdin.take().context("stdin")?;
        let stdout = BufReader::new(child.stdout.take().context("stdout")?);
        let mut client = Self {
            child,
            stdin,
            stdout,
            next_id: 0,
        };
        client.request(
            "initialize",
            &json!({
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": { "name": "amboss", "version": env!("CARGO_PKG_VERSION") }
            }),
        )?;
        client.send(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }))?;
        Ok(client)
    }

    /// The server's tools, as it describes them.
    pub fn tools(&mut self) -> Result<Vec<Value>> {
        let mut tools = Vec::new();
        let mut cursor = Value::Null;
        loop {
            let params = if cursor.is_null() {
                json!({})
            } else {
                json!({ "cursor": cursor })
            };
            let page = self.request("tools/list", &params)?;
            tools.extend(page["tools"].as_array().into_iter().flatten().cloned());
            cursor = page["nextCursor"].clone();
            if cursor.is_null() {
                return Ok(tools);
            }
        }
    }

    /// Call one tool; returns the MCP result (`content`, `isError`, …) as the server sent it.
    pub fn call(&mut self, tool: &str, arguments: &Value) -> Result<Value> {
        self.request(
            "tools/call",
            &json!({ "name": tool, "arguments": arguments }),
        )
    }

    // ponytail: no timeout; a server that never answers holds the broker until the run ends.
    fn request(&mut self, method: &str, params: &Value) -> Result<Value> {
        self.next_id += 1;
        let id = self.next_id;
        self.send(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }))?;
        loop {
            let mut line = String::new();
            if self.stdout.read_line(&mut line)? == 0 {
                bail!("the MCP server closed its output");
            }
            let Ok(msg) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            if msg.get("method").is_some() {
                // A request from the server (roots, sampling, elicitation): not offered.
                if let Some(their_id) = msg.get("id") {
                    self.send(&json!({ "jsonrpc": "2.0", "id": their_id,
                        "error": { "code": -32601, "message": "not supported by amboss" } }))?;
                }
                continue;
            }
            if msg["id"] != id {
                continue;
            }
            if let Some(err) = msg.get("error") {
                bail!(
                    "{}",
                    err["message"].as_str().unwrap_or("the MCP server failed")
                );
            }
            return Ok(msg["result"].clone());
        }
    }

    fn send(&mut self, msg: &Value) -> Result<()> {
        writeln!(self.stdin, "{msg}")?;
        self.stdin.flush()?;
        Ok(())
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_up_local_then_user_scope() {
        let config = json!({
            "mcpServers": {
                "github": { "type": "stdio", "command": "gh-mcp", "args": ["serve"] },
                "web": { "type": "http", "url": "https://mcp.example.com" }
            },
            "projects": { "/p": { "mcpServers": { "github": { "command": "local-gh" } } } }
        });
        let names = |n: &[&str]| n.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
        let found = lookup(&config, &names(&["github"]), Path::new("/p")).unwrap();
        assert_eq!(found["github"].identity(), "local-gh");
        let found = lookup(&config, &names(&["github"]), Path::new("/q")).unwrap();
        assert_eq!(found["github"].identity(), "gh-mcp serve");
        assert!(lookup(&config, &names(&["web"]), Path::new("/p")).is_err());
        assert!(lookup(&config, &names(&["nope"]), Path::new("/p")).is_err());
        assert!(lookup(&config, &names(&["amboss"]), Path::new("/p")).is_err());
    }

    #[test]
    fn granted_servers_are_unique() {
        let caps = json!({ "mcp": ["github/get_issue", "github/list_issues", "linear/get"] });
        assert_eq!(granted_servers(&caps), ["github", "linear"]);
    }
}
