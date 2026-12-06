// SPDX-License-Identifier: AGPL-3.0-or-later
//! amboss's MCP server inside the sandbox, started by the agent like any stdio MCP server.
//!
//! As `amboss` it offers `outward` (git push, forge writes) and, for skills with `asks: true`,
//! `ask`. With a server name it stands in for that MCP server of the user's and offers only the
//! granted tools. Every call goes to the broker in the harness process outside the sandbox, which
//! checks it, asks the user and runs it.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;

use amboss_core::command;
use anyhow::Result;
use serde_json::{Value, json};

use crate::gate::{ASK, Config, Decision, OUTWARD, decide_argv, log};

/// Serve amboss's tools over stdio until the agent closes the connection; with `server`, stand
/// in for that MCP server of the user's. `config` is the run's gate configuration.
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
                    other => Err(format!("unknown tool {other}")),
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
    let mut tools = vec![json!({
        "name": OUTWARD,
        "description": "Run one outward action (git push, a forge write such as gh issue \
    comment or gh pr create) outside the sandbox with the user's credentials, after the user \
    confirms it. Pass exactly one command, no pipes or &&.",
        "inputSchema": {
            "type": "object",
            "properties": { "command": { "type": "string" } },
            "required": ["command"]
        }
    })];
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
