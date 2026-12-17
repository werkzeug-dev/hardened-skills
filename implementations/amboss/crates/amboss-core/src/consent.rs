// SPDX-License-Identifier: Apache-2.0
//! Consent (README "Consent"): what a harness does before a run, given the consent record and the
//! skill now. Records are JSON objects with `capabilities`, `context`, `activation`, `asks`, `signer`,
//! `manifest` (manifest digest), `instructions` (digest of the files), `skills` (name → resolved manifest digest), `roots`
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
    if before["runtime"] != after["runtime"] {
        ask.push(
            "agent access, resolved paths, runtime limits or automatic permissions changed".into(),
        );
    }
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
    // A server missing from the record was skipped (optional) or new: binding it asks.
    for (server, identity) in after["mcp"].as_object().into_iter().flatten() {
        if before["mcp"].get(server) != Some(identity) {
            ask.push(format!("the MCP server {server} now runs {identity}"));
        }
    }
    if before["enforcement"] == "isolated" && after["enforcement"] == "not isolated" {
        ask.push("this run is not isolated".into());
    }
    if before["skills"] != after["skills"] {
        ask.push("a skill it uses resolves to a different version".into());
    }
    if !ask.is_empty() {
        return Change::Ask(ask);
    }
    if before["manifest"] == after["manifest"] && before["instructions"] == after["instructions"] {
        return Change::None;
    }
    let why = vec!["its manifest, instructions or files changed".to_string()];
    // Only a verified signature from the consented signer (equal, checked above) lets a changed
    // manifest through, and only for low risk classes, which grant no scripts, so no executable
    // file can run. `signer` is null until the harness verifies signatures.
    let low = matches!(policy::risk_class(after), "read-only" | "local-write");
    if after["signer"].is_string() && low {
        Change::Notify(why)
    } else {
        Change::Ask(why)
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
                .any(|p| glob::covers(&p, value))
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
        // Each credential with where it is sent and how it is kept, defaults applied.
        let creds = |s: &Value| -> Vec<Value> {
            s["credentials"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|c| {
                    serde_json::json!([
                        c["name"],
                        c["host"],
                        c["header"],
                        c["secret"] != false,
                        c["optional"] == true
                    ])
                })
                .collect()
        };
        if old.is_null() {
            out.push(format!("new service {id}"));
        } else if !subset("access")
            || !subset("tools")
            || ["via", "account", "env", "repo"]
                .iter()
                .any(|k| old[*k] != service[*k])
            || !creds(service).iter().all(|c| creds(old).contains(c))
        {
            out.push(format!("service {id} changed"));
        }
    }
    out
}
