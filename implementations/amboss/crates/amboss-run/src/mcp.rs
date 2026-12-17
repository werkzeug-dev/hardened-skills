// SPDX-License-Identifier: Apache-2.0
//! The user's MCP servers, reached from outside the sandbox (README "MCP tools").
//!
//! Servers often hold credentials, and a run never holds outward-capable credentials, so they do
//! not start inside the sandbox. The caller says which servers the user has (for example from the
//! approved toolbox); the tools server in the sandbox offers the granted tools and forwards each
//! call to the broker, which talks to the real server over stdio.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const TIMEOUT: Duration = Duration::from_secs(30);
const MAX_FRAME: usize = 8 * 1024 * 1024;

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
    /// Bind consent to argument boundaries and configured variables without
    /// displaying possible secrets in arguments or the environment.
    #[must_use]
    pub fn identity(&self) -> String {
        let config = json!([self.command, self.args, self.env]);
        format!(
            "{} ({})",
            crate::plain(&self.command),
            amboss_core::skill::digest(config.to_string().as_bytes())
        )
    }
}

/// The servers of `via: mcp` services, with whether the service is `optional`.
#[must_use]
pub fn granted_servers(caps: &Value) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = amboss_core::policy::services(caps)
        .filter_map(|(_, s)| Some((s["via"]["mcp"].as_str()?.to_string(), s["optional"] == true)))
        .collect();
    out.sort();
    out.dedup_by(|a, b| {
        a.0 == b.0 && {
            b.1 &= a.1;
            true
        }
    });
    out
}

/// A running stdio server.
#[derive(Debug)]
pub struct Client {
    child: Child,
    stdin: UnixStream,
    stdout: BufReader<UnixStream>,
    next_id: u64,
}

impl Client {
    /// Start the server in `cwd` with the user's environment plus its configured `env`, and
    /// complete the MCP handshake.
    pub fn start(server: &Server, cwd: &Path) -> Result<Self> {
        let (stdin, input) = UnixStream::pair()?;
        let (stdout, output) = UnixStream::pair()?;
        stdin.set_write_timeout(Some(TIMEOUT))?;
        let mut cmd = Command::new(&server.command);
        cmd.args(&server.args)
            .envs(&server.env)
            .current_dir(cwd)
            .stdin(OwnedFd::from(input))
            .stdout(OwnedFd::from(output))
            .stderr(Stdio::null());
        let child = cmd
            .spawn()
            .with_context(|| format!("starting {}", server.identity()))?;
        let stdout = BufReader::new(stdout);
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
        let deadline = Instant::now() + TIMEOUT;
        for _ in 0..64 {
            let params = if cursor.is_null() {
                json!({})
            } else {
                json!({ "cursor": cursor })
            };
            let page = self.request_until("tools/list", &params, deadline)?;
            tools.extend(page["tools"].as_array().into_iter().flatten().cloned());
            cursor = page["nextCursor"].clone();
            if cursor.is_null() {
                return Ok(tools);
            }
        }
        bail!("MCP tools/list exceeded 64 pages")
    }

    /// Call one tool; returns the MCP result (`content`, `isError`, …) as the server sent it.
    pub fn call(&mut self, tool: &str, arguments: &Value) -> Result<Value> {
        self.request(
            "tools/call",
            &json!({ "name": tool, "arguments": arguments }),
        )
    }

    fn request(&mut self, method: &str, params: &Value) -> Result<Value> {
        self.request_until(method, params, Instant::now() + TIMEOUT)
    }

    fn request_until(&mut self, method: &str, params: &Value, deadline: Instant) -> Result<Value> {
        self.next_id += 1;
        let id = self.next_id;
        self.send(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }))?;
        loop {
            let line = frame(&mut self.stdout, deadline)?;
            let msg: Value = serde_json::from_slice(&line).context("invalid MCP response")?;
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
        let mut bytes = serde_json::to_vec(msg)?;
        bytes.push(b'\n');
        if bytes.len() > MAX_FRAME {
            bail!("MCP request exceeds 8 MiB");
        }
        self.stdin.write_all(&bytes)?;
        Ok(())
    }
}

/// A partial line or repeated notifications cannot reset the response deadline.
pub(crate) fn frame(reader: &mut BufReader<UnixStream>, deadline: Instant) -> Result<Vec<u8>> {
    let mut line = Vec::new();
    loop {
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .context("response timed out")?;
        // macOS can reject a timeout update after the sender exits. Drain
        // queued bytes without waiting in that case, even on the first read.
        if let Err(e) = reader.get_ref().set_read_timeout(Some(remaining)) {
            if e.kind() != std::io::ErrorKind::InvalidInput {
                return Err(e.into());
            }
            reader.get_ref().set_nonblocking(true)?;
        }
        let buf = reader
            .fill_buf()
            .context("reading response before deadline")?;
        if buf.is_empty() {
            bail!("connection closed before complete response");
        }
        let end = buf.iter().position(|&b| b == b'\n');
        let n = end.map_or(buf.len(), |i| i + 1);
        if line.len() + n > MAX_FRAME {
            bail!("message exceeds 8 MiB");
        }
        line.extend_from_slice(&buf[..n]);
        reader.consume(n);
        if end.is_some() {
            return Ok(line);
        }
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
    fn response_deadlines_and_multiple_frames() {
        let (mut sender, receiver) = UnixStream::pair().unwrap();
        sender.write_all(b"first\nsecond\npartial").unwrap();
        let mut reader = BufReader::new(receiver);
        let deadline = Instant::now() + Duration::from_millis(100);
        assert_eq!(frame(&mut reader, deadline).unwrap(), b"first\n");
        assert_eq!(frame(&mut reader, deadline).unwrap(), b"second\n");
        assert!(frame(&mut reader, deadline).is_err());
    }

    #[test]
    fn message_limit_includes_newline() {
        for size in [MAX_FRAME - 1, MAX_FRAME, MAX_FRAME + 1] {
            let (mut sender, receiver) = UnixStream::pair().unwrap();
            let writer = std::thread::spawn(move || {
                let mut data = vec![b'x'; size];
                data[size - 1] = b'\n';
                let _ = sender.write_all(&data);
            });
            let result = frame(&mut BufReader::new(receiver), Instant::now() + TIMEOUT);
            assert_eq!(
                result.is_ok(),
                size <= MAX_FRAME,
                "size {size}, error {:?}",
                result.as_ref().err()
            );
            if size > MAX_FRAME {
                assert!(result.unwrap_err().to_string().contains("exceeds"));
            }
            writer.join().unwrap();
        }
    }

    #[test]
    fn stdio_handshake_and_list() {
        let server = Server {
            command: "/bin/sh".into(),
            args: vec![
                "-c".into(),
                r#"read -r a
echo '{"id":1,"result":{}}'
read -r b
read -r c
echo '{"id":2,"result":{"tools":[{"name":"demo"}]}}'"#
                    .into(),
            ],
            env: BTreeMap::new(),
        };
        let mut client = Client::start(&server, Path::new("/")).unwrap();
        assert_eq!(client.tools().unwrap(), [json!({"name":"demo"})]);
    }

    #[test]
    fn identity_is_the_command_line_and_env() {
        let mut server = Server {
            command: "gh-mcp".into(),
            args: vec!["serve".into(), "--read-only".into()],
            env: BTreeMap::new(),
        };
        let original = server.identity();
        server.args = vec!["serve --read-only".into()];
        assert_ne!(original, server.identity());
        server.args.push("secret-argument".into());
        server.env.insert("TOKEN".into(), "secret-a".into());
        let a = server.identity();
        assert!(a.starts_with("gh-mcp (sha256:") && !a.contains("secret"));
        server.env.insert("TOKEN".into(), "secret-b".into());
        assert_ne!(server.identity(), a);
    }

    #[test]
    fn granted_servers_are_unique() {
        let caps = json!({ "services": {
            "gh": { "access": ["read"], "via": { "mcp": "github" }, "tools": ["get_issue"] },
            "gh-write": { "access": ["write"], "via": { "mcp": "github" }, "tools": ["create_issue"], "optional": true },
            "linear": { "access": ["read"], "via": { "mcp": "linear" }, "tools": ["get"], "optional": true },
            "forge": { "access": ["read"] }
        } });
        assert_eq!(
            granted_servers(&caps),
            [("github".to_string(), false), ("linear".to_string(), true)]
        );
    }
}
