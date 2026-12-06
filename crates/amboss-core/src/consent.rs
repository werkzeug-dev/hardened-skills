// SPDX-License-Identifier: AGPL-3.0-or-later
//! Consent (README "Consent"): what a harness does before a run, given the consent record and the
//! skill now. Records are JSON objects with `capabilities`, `context`, `asks`, `signer`,
//! `instructions` (digest of the files), `skills` (name → resolved manifest digest), `roots`
//! (where placeholders resolved), `enforcement` and `mcp` (server name → the configured server's
//! command or URL).

use serde_json::Value;

use crate::glob;

#[derive(Debug, PartialEq, Eq)]
pub enum Change {
    /// Run without asking.
    None,
    /// Tell the user what changed; the run may proceed.
    Notify(Vec<String>),
    /// Ask for consent again, showing what changed.
    Ask(Vec<String>),
}

/// Compare the consent record `before` with the skill `after`.
#[must_use]
pub fn change(before: &Value, after: &Value) -> Change {
    let mut ask = Vec::new();
    if before["roots"] != after["roots"] {
        ask.push("the grants resolve to different paths (another project)".to_string());
    }
    ask.extend(widened(&before["capabilities"], &after["capabilities"]));
    if before["context"] != after["context"] {
        ask.push(format!("context is now {}", after["context"]));
    }
    if before["asks"] != true && after["asks"] == true {
        ask.push("the skill may now ask you questions".into());
    }
    if before["signer"] != after["signer"] {
        ask.push(match after["signer"].as_str() {
            Some(s) => format!("signed by {s} now"),
            None => "no longer signed".into(),
        });
    }
    for (server, identity) in after["mcp"].as_object().into_iter().flatten() {
        if before["mcp"].get(server).is_some_and(|b| b != identity) {
            ask.push(format!("the MCP server {server} now runs {identity}"));
        }
    }
    if before["enforcement"] == "isolated" && after["enforcement"] == "not isolated" {
        ask.push("this run is not isolated".into());
    }
    if !ask.is_empty() {
        return Change::Ask(ask);
    }
    let mut notify = Vec::new();
    if before["instructions"] != after["instructions"] {
        notify.push("its instructions or files changed".to_string());
    }
    if before["skills"] != after["skills"] {
        notify.push("a skill it uses resolves to a different version".into());
    }
    if notify.is_empty() {
        Change::None
    } else {
        Change::Notify(notify)
    }
}

/// Capabilities in `after` that `before` does not cover.
fn widened(before: &Value, after: &Value) -> Vec<String> {
    let values = |caps: &Value, field: &str| -> Vec<String> {
        caps[field]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect()
    };
    let has = |field: &str, value: &str| values(before, field).iter().any(|v| v == value);
    let covered = |field: &str, value: &str| -> bool {
        let paths = |fields: &[&str]| {
            fields
                .iter()
                .flat_map(|f| values(before, f))
                .any(|p| glob::matches(&p, value))
        };
        match field {
            "read" => paths(&["read", "write"]),
            "write" => paths(&["write"]),
            "git" if value == "read" => !values(before, "git").is_empty(),
            "commands" => has("commands", value) || has("run", "project-code"),
            // `public` covers every host on port 443, not other ports or the local machine.
            "network" => {
                has("network", value) || (has("network", "public") && !value.contains(':'))
            }
            _ => has(field, value),
        }
    };
    let mut out = Vec::new();
    for (field, list) in after.as_object().into_iter().flatten() {
        for value in list
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            if !covered(field, value) {
                out.push(format!("new grant {field}: {value}"));
            }
        }
    }
    out
}
