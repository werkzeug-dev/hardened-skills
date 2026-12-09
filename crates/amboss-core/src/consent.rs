// SPDX-License-Identifier: AGPL-3.0-or-later
//! Consent (README "Consent"): what a harness does before a run, given the consent record and the
//! skill now. Records are JSON objects with `capabilities`, `context`, `activation`, `asks`, `signer`,
//! `instructions` (digest of the files), `skills` (name → resolved manifest digest), `roots`
//! (where placeholders resolved), `enforcement` and `mcp` (server name → the configured server's
//! command or URL).

use serde_json::Value;

use crate::{glob, policy};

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
    if before["activation"] != after["activation"] {
        ask.push(format!("activation is now {}", after["activation"]));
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
    let values = |field: &str| policy::strings(&before[field]);
    let has = |field: &str, value: &str| values(field).iter().any(|v| v == value);
    let code = has("run", "project-code");
    let covered = |field: &str, value: &str| -> bool {
        let paths = |fields: &[&str]| {
            fields
                .iter()
                .flat_map(|f| values(f))
                .any(|p| glob::matches(&p, value))
        };
        match field {
            "read" => paths(&["read", "write"]),
            "write" => paths(&["write"]),
            "git" if value == "read" => !values("git").is_empty(),
            "run" if value == "scripts" => has("run", value) || code,
            "tools" => has("tools", value) || (code && !policy::is_package(value)),
            // `public` covers every public host on port 443, not other ports, typed hosts or
            // the run's own servers.
            "network" => {
                has("network", value)
                    || (has("network", "public")
                        && value != "localhost"
                        && !value.starts_with('{')
                        && value.split_once(':').is_none_or(|(_, port)| port == "443"))
            }
            _ => has(field, value),
        }
    };
    let mut out = Vec::new();
    for (field, list) in after.as_object().into_iter().flatten() {
        if field == "services" {
            continue;
        }
        for value in policy::strings(list) {
            if !covered(field, &value) {
                out.push(format!("new grant {field}: {value}"));
            }
        }
    }
    for (id, service) in policy::services(after) {
        let old = &before["services"][id];
        let subset = |key: &str| {
            let had = policy::strings(&old[key]);
            policy::strings(&service[key])
                .into_iter()
                .all(|v| had.contains(&v))
        };
        let names = |s: &Value| -> Vec<Value> {
            s["credentials"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|c| c["name"].clone())
                .collect()
        };
        if old.is_null() {
            out.push(format!("new service {id}"));
        } else if !subset("access")
            || !subset("tools")
            || ["via", "account", "env", "repo"]
                .iter()
                .any(|k| old[*k] != service[*k])
            || !names(service).iter().all(|n| names(old).contains(n))
        {
            out.push(format!("service {id} changed"));
        }
    }
    out
}
