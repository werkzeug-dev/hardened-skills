// SPDX-License-Identifier: AGPL-3.0-or-later
//! The user's MCP servers, reached from outside the sandbox (README "MCP tools").
//!
//! Servers often hold credentials, and a run never holds outward-capable credentials, so they do
//! not start inside the sandbox. The caller says which servers the user has (for example from the
//! approved toolbox); the tools server in the sandbox offers the granted tools and forwards each
//! call to the broker, which talks to the real server over stdio.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

/// A stdio MCP server of the user's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Server {
    pub command: String,
    pub args: Vec<String>,
    /// Set on top of the caller's environment (credentials, configuration).
    pub env: BTreeMap<String, String>,
}

impl Server {
    /// What consent binds to: the command and its arguments.
    #[must_use]
    pub fn identity(&self) -> String {
        std::iter::once(self.command.as_str())
            .chain(self.args.iter().map(String::as_str))
            .collect::<Vec<_>>()
            .join(" ")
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
        let mut cmd = Command::new(&server.command);
        cmd.args(&server.args)
            .envs(&server.env)
            .current_dir(cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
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
    fn identity_is_the_command_line() {
        let server = Server {
            command: "gh-mcp".into(),
            args: vec!["serve".into(), "--read-only".into()],
            env: BTreeMap::from([("TOKEN".into(), "x".into())]),
        };
        assert_eq!(server.identity(), "gh-mcp serve --read-only");
    }

    #[test]
    fn granted_servers_are_unique() {
        let caps = json!({ "mcp": ["github/get_issue", "github/list_issues", "linear/get"] });
        assert_eq!(granted_servers(&caps), ["github", "linear"]);
    }
}
