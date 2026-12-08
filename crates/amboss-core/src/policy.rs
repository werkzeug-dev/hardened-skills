// SPDX-License-Identifier: AGPL-3.0-or-later
//! Contract checks for hardened skills: schema, the rules the schema cannot express, integrity,
//! forbidden targets, risk classes. The contract's lists come from its conformance suite.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use anyhow::{Context, Result};
use serde_json::{Map, Value, json};

use crate::command::{self, Class};
use crate::{glob, skill};

static VALIDATOR: LazyLock<jsonschema::Validator> = LazyLock::new(|| {
    let schema: Value = serde_json::from_str(crate::SCHEMA).expect("embedded schema is JSON");
    jsonschema::validator_for(&schema).expect("embedded schema is valid")
});

const FORBIDDEN_LIST: &str =
    include_str!("../../../contract/0.5.0/conformance/lists/forbidden.json");
const REVIEW_LIST: &str =
    include_str!("../../../contract/0.5.0/conformance/lists/review-highlight.json");
const CODE_LIST: &str =
    include_str!("../../../contract/0.5.0/conformance/lists/code-extensions.json");

fn list(json: &str, keys: &[&str]) -> Vec<String> {
    let v: Value = serde_json::from_str(json).expect("contract list is JSON");
    keys.iter()
        .flat_map(|k| v[k].as_array().expect("list").iter())
        .filter_map(|s| s.as_str().map(str::to_owned))
        .collect()
}

/// Forbidden anywhere in a path.
static FORBIDDEN_ANYWHERE: LazyLock<Vec<String>> = LazyLock::new(|| {
    list(
        FORBIDDEN_LIST,
        &["credentials", "agent_configuration", "vcs_internals"],
    )
});
/// Forbidden directly under the home directory.
static FORBIDDEN_HOME: LazyLock<Vec<String>> =
    LazyLock::new(|| list(FORBIDDEN_LIST, &["private_data", "startup_and_persistence"]));
static REVIEW: LazyLock<Vec<String>> = LazyLock::new(|| {
    list(
        REVIEW_LIST,
        &["agent_instructions", "hooks_and_tasks", "ci"],
    )
});
static CODE_EXTENSIONS: LazyLock<Vec<String>> = LazyLock::new(|| list(CODE_LIST, &["extensions"]));

/// File extensions that make a file code (lower case).
#[must_use]
pub fn code_extensions() -> &'static [String] {
    &CODE_EXTENSIONS
}

/// Forbidden-target entries for the sandbox: (entry, applies only directly under home).
pub fn forbidden_entries() -> impl Iterator<Item = (&'static str, bool)> {
    FORBIDDEN_ANYWHERE
        .iter()
        .map(|e| (e.as_str(), false))
        .chain(FORBIDDEN_HOME.iter().map(|e| (e.as_str(), true)))
}

/// Whether `rel` (relative to a root, `/`-separated) is or lies in a forbidden target. With
/// `home`, the root is the user's home directory and the home-only lists apply too. Matching is
/// case-insensitive.
#[must_use]
pub fn forbidden(rel: &str, home: bool) -> bool {
    let segs: Vec<&str> = rel.split('/').filter(|s| !s.is_empty()).collect();
    let at = |entry: &str, i: usize| {
        let pat: Vec<&str> = entry.split('/').collect();
        i + pat.len() <= segs.len()
            && pat
                .iter()
                .zip(&segs[i..])
                .all(|(p, s)| glob::segment(p, s, true))
    };
    (0..segs.len()).any(|i| FORBIDDEN_ANYWHERE.iter().any(|e| at(e, i)))
        || (home && FORBIDDEN_HOME.iter().any(|e| at(e, 0)))
}

/// Whether a manifest path (`$PLACEHOLDER/...`) names a forbidden target.
#[must_use]
pub fn forbidden_path(path: &str) -> bool {
    let (root, rest) = path.split_once('/').unwrap_or((path, ""));
    forbidden(rest, root == "$USER_HOME")
}

/// Whether changes to `rel` (relative to the project) must be highlighted at review.
#[must_use]
pub fn highlight_in_review(rel: &str) -> bool {
    REVIEW.iter().any(|e| {
        if e.contains('/') {
            glob::matches(&format!("**/{e}"), rel)
        } else {
            rel.rsplit('/')
                .next()
                .is_some_and(|last| glob::segment(e, last, false))
        }
    })
}

/// Capability fields in canonical order, with their values in canonical order (enums only).
const FIELDS: &[(&str, &[&str])] = &[
    ("read", &[]),
    ("write", &[]),
    (
        "git",
        &["read", "branch", "commit", "rewrite", "worktree", "push"],
    ),
    (
        "forge",
        &["issues:read", "issues:write", "pulls:read", "pulls:write"],
    ),
    ("run", &["project-code", "install", "agents"]),
    ("commands", &[]),
    ("network", &[]),
    ("web", &["search"]),
    ("mcp", &[]),
];

/// Canonical capabilities: known values in contract order, implied values added, empty fields
/// and reads covered by an identical write dropped. Unknown values are kept for the schema to reject.
#[must_use]
pub fn normalize(caps: &Value) -> Value {
    let get = |field: &str| -> Vec<Value> {
        caps.get(field)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    let mut run = get("run");
    let needs_code = get("git").contains(&json!("commit")) || run.contains(&json!("install"));
    if needs_code && !run.contains(&json!("project-code")) {
        run.push(json!("project-code"));
    }
    let writes = get("write");
    let mut out = Map::new();
    for (field, order) in FIELDS {
        let mut values = match *field {
            "run" => run.clone(),
            "read" => get("read")
                .into_iter()
                .filter(|p| !writes.contains(p))
                .collect(),
            // `run: project-code` already allows every command.
            "commands" if run.contains(&json!("project-code")) => Vec::new(),
            _ => get(field),
        };
        let mut seen = Vec::new();
        values.retain(|v| {
            let new = !seen.contains(v);
            seen.push(v.clone());
            new
        });
        if !order.is_empty() {
            values.sort_by_key(|v| order.iter().position(|o| v == o).unwrap_or(order.len()));
        }
        if !values.is_empty() {
            out.insert((*field).into(), Value::Array(values));
        }
    }
    Value::Object(out)
}

/// `context`: `isolated` (default) or `conversation`.
#[must_use]
pub fn context(manifest: &Value) -> &str {
    manifest["context"].as_str().unwrap_or("isolated")
}

/// `asks`: whether an isolated run may ask the user questions.
#[must_use]
pub fn asks(manifest: &Value) -> bool {
    manifest["asks"] == true
}

/// Skill name of a `skills` entry (`name` or `name@sha256:…`).
#[must_use]
pub fn skill_name(entry: &str) -> &str {
    entry.split_once('@').map_or(entry, |(n, _)| n)
}

/// Errors in a manifest (the `hardened` frontmatter): schema violations plus the contract's other rules.
/// `name` is the skill's own name, if known.
#[must_use]
pub fn check_manifest(manifest: &Value, name: Option<&str>) -> Vec<String> {
    let mut errors: Vec<String> = VALIDATOR
        .iter_errors(manifest)
        .map(|e| humanize(&e.instance_path().to_string(), e.instance(), &e.to_string()))
        .collect();
    errors.dedup();
    if !errors.is_empty() {
        return errors;
    }
    let caps = &manifest["capabilities"];
    let strings = |v: &Value| -> Vec<String> {
        v.as_array()
            .into_iter()
            .flatten()
            .filter_map(|s| s.as_str().map(str::to_owned))
            .collect()
    };
    for field in ["read", "write"] {
        for path in strings(&caps[field]) {
            if forbidden_path(&path) {
                errors.push(format!(
                    "{field}: {path}: secrets, private data, agent configuration, startup files \
and VCS internals are never grantable"
                ));
            }
        }
    }
    let ctx = context(manifest);
    for pattern in strings(&caps["commands"]) {
        let argv: Vec<String> = pattern.split(' ').map(str::to_owned).collect();
        match command::classify(&argv, ctx) {
            Class::Plain => {}
            Class::Never => errors.push(format!(
                "commands: `{pattern}` is never allowed in a {ctx} skill (publishing, privilege \
changes, escapes and git configuration have no capability)"
            )),
            Class::Uncovered => errors.push(format!(
                "commands: `{pattern}` is not covered by any capability"
            )),
            Class::Needs(needs) => {
                let wanted: Vec<String> = needs
                    .iter()
                    .map(|(f, v)| match (f.as_str(), v.as_str()) {
                        ("forge", "read") => "forge: issues:read` or `forge: pulls:read".into(),
                        _ => format!("{f}: {v}"),
                    })
                    .collect();
                errors.push(format!(
                    "commands: `{pattern}` is covered by `{}`; declare that instead",
                    wanted.join("`, `")
                ));
            }
        }
    }
    if let Some(name) = name {
        for entry in strings(&manifest["skills"]) {
            if skill_name(&entry) == name {
                errors.push(format!("skills: {name} lists itself"));
            }
        }
    }
    errors
}

/// Schema errors in words: path and command patterns are regexes in the schema.
fn humanize(at: &str, instance: &Value, raw: &str) -> String {
    let value = instance.as_str().unwrap_or_default();
    if at.starts_with("/capabilities/read/") {
        return format!(
            "read: {value}: paths start with $REPO_ROOT, $WORK_DIR, $USER_HOME, $TEMP_DIR or \
$SKILL_STATE (e.g. $REPO_ROOT/docs/**), never `..`; $USER_HOME paths name something below it; \
$TEMP_DIR paths name files directly in it with a literal prefix (e.g. $TEMP_DIR/handoff-*.md)"
        );
    }
    if at.starts_with("/capabilities/write/") {
        return format!(
            "write: {value}: paths start with $REPO_ROOT, $WORK_DIR, $TEMP_DIR or $SKILL_STATE \
($USER_HOME is read-only; use $SKILL_STATE for the skill's own files)"
        );
    }
    if at.starts_with("/capabilities/commands/") {
        return format!(
            "commands: `{value}`: a program name, then literal words or `*` (one argument), \
optionally ending in `**` (the remaining arguments)"
        );
    }
    if at.starts_with("/capabilities/network/") {
        return format!(
            "network: {value}: a lowercase DNS name, optionally with :port (default 443), or \
localhost:<port>, or `public` for every public host; no IP addresses or wildcards"
        );
    }
    if at.is_empty() {
        raw.to_string()
    } else {
        format!("{at}: {raw}")
    }
}

/// The risk class of a skill's capabilities (README "Risk classes"). `mcp_read_only` lists the
/// MCP tools the harness classifies as read-only.
#[must_use]
pub fn risk_class(caps: &Value, mcp_read_only: &[&str]) -> &'static str {
    let has = |field: &str, value: &str| {
        caps[field]
            .as_array()
            .is_some_and(|v| v.iter().any(|x| x == value))
    };
    let any = |field: &str| caps[field].as_array().is_some_and(|v| !v.is_empty());
    let outward_mcp = caps["mcp"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .any(|t| !mcp_read_only.contains(&t));
    if has("git", "push")
        || has("forge", "issues:write")
        || has("forge", "pulls:write")
        || has("run", "agents")
        || outward_mcp
    {
        "outward"
    } else if has("run", "project-code") || has("run", "install") {
        "exec"
    } else if any("network") || any("web") {
        "network"
    } else if any("write")
        || ["branch", "commit", "rewrite", "worktree"]
            .iter()
            .any(|v| has("git", v))
    {
        "local-write"
    } else {
        "read-only"
    }
}

/// Errors in a hardened skill directory: plain SKILL.md, valid manifest, no code, digests match.
pub fn check_dir(dir: &Path) -> Result<Vec<String>> {
    let src = fs::read_to_string(dir.join(skill::SKILL_MD))
        .with_context(|| format!("reading {}/SKILL.md", dir.display()))?;
    let mut errors = Vec::new();
    let name = match skill::frontmatter(&src) {
        Ok(fm) => {
            if fm.get("allowed-tools").is_some() {
                errors.push("SKILL.md: frontmatter must not contain `allowed-tools`".into());
            }
            if fm.get(skill::HARDENED).is_none() {
                errors.push(format!(
                    "not a hardened skill: SKILL.md has no `{}` frontmatter. Harden it first: \
amboss harden {} --out <dir>",
                    skill::HARDENED,
                    dir.display()
                ));
                return Ok(errors);
            }
            fm["name"].as_str().map(str::to_owned)
        }
        Err(e) => {
            errors.push(format!("SKILL.md: {e}"));
            return Ok(errors);
        }
    };
    let manifest = match skill::manifest(dir) {
        Ok(m) => m,
        Err(e) => {
            errors.push(format!("{e:#}"));
            return Ok(errors);
        }
    };
    errors.extend(check_manifest(&manifest, name.as_deref()));
    errors.extend(
        skill::find_code(dir)?
            .into_iter()
            .map(|c| format!("contains code: {c}")),
    );

    let on_disk = skill::digests(dir)?;
    let pinned = manifest["files"].as_object();
    let mut lower = BTreeSet::new();
    for rel in pinned.into_iter().flat_map(|p| p.keys()) {
        if !lower.insert(rel.to_lowercase()) {
            errors.push(format!(
                "files: {rel} differs from another key only in case"
            ));
        }
    }
    for (rel, digest) in &on_disk {
        match pinned.and_then(|p| p.get(rel)) {
            None => errors.push(format!("files: {rel} is bundled but not pinned")),
            Some(d) if d != digest => {
                errors.push(format!(
                    "files: {rel} does not match its digest (changed on purpose? amboss pin {})",
                    dir.display()
                ));
            }
            Some(_) => {}
        }
    }
    for rel in pinned.into_iter().flat_map(|p| p.keys()) {
        if !on_disk.contains_key(rel) {
            errors.push(format!("files: {rel} is pinned but missing"));
        }
    }
    Ok(errors)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Value {
        json!({
            "version": "0.5.0",
            "capabilities": {},
            "files": { "SKILL.md": "sha256:0000000000000000000000000000000000000000000000000000000000000000" },
            "hardened-by": { "tool": "manual" }
        })
    }

    fn errors_with(caps: Value) -> Vec<String> {
        let mut v = base();
        v["capabilities"] = caps;
        check_manifest(&v, None)
    }

    #[test]
    fn accepts_minimal_and_full() {
        assert!(check_manifest(&base(), None).is_empty());
        let full = errors_with(json!({
            "read": ["$REPO_ROOT/**", "$USER_HOME/.config/acme/config.toml"],
            "write": ["$REPO_ROOT/docs/**", "$SKILL_STATE/**", "$TEMP_DIR/handoff-*.md"],
            "git": ["commit", "push"],
            "forge": ["issues:read"],
            "run": ["project-code", "install"],
            "network": ["docs.rs", "localhost:3000"],
            "mcp": ["github/get_issue"]
        }));
        assert!(full.is_empty(), "{full:?}");
    }

    #[test]
    fn explains_path_errors() {
        assert_eq!(
            errors_with(json!({ "write": ["$USER_HOME/.cache/x"] }))[0]
                .split(':')
                .next(),
            Some("write")
        );
        assert!(
            errors_with(json!({ "read": ["$REPO_ROOT/app/.Env.local"] }))[0]
                .contains("never grantable")
        );
    }

    #[test]
    fn commands_must_use_capabilities() {
        assert_eq!(
            errors_with(json!({ "commands": ["git push"] })),
            ["commands: `git push` is covered by `git: push`; declare that instead"]
        );
        assert_eq!(
            errors_with(json!({ "commands": ["git init"] })),
            ["commands: `git init` is not covered by any capability"]
        );
        assert!(errors_with(json!({ "commands": ["open *"] }))[0].contains("never allowed"));
        let mut conv = base();
        conv["context"] = json!("conversation");
        conv["capabilities"] = json!({ "commands": ["open *"] });
        assert!(check_manifest(&conv, None).is_empty());
    }

    #[test]
    fn forbidden_targets() {
        assert!(forbidden(".ssh/id_ed25519", true));
        assert!(forbidden("app/.ENV.local", false));
        assert!(forbidden(".config/gcloud/creds", true));
        assert!(forbidden("Library/Keychains/login.keychain-db", true));
        assert!(forbidden(".zshrc", true));
        assert!(!forbidden(".zshrc", false), "startup files only under home");
        assert!(!forbidden("proj/.zshrc", true));
        assert!(!forbidden("src/main.rs", false));
        assert!(forbidden_path("$REPO_ROOT/.git/hooks/pre-commit"));
    }

    #[test]
    fn normalizes() {
        let n = normalize(&json!({
            "mcp": [],
            "run": ["install"],
            "commands": ["ls **"],
            "git": ["push", "commit", "push"],
            "read": ["$REPO_ROOT/**", "$REPO_ROOT/docs/**"],
            "write": ["$REPO_ROOT/**"]
        }));
        assert_eq!(
            serde_json::to_string(&n).unwrap(),
            r#"{"read":["$REPO_ROOT/docs/**"],"write":["$REPO_ROOT/**"],"git":["commit","push"],"run":["project-code","install"]}"#
        );
    }

    #[test]
    fn review_highlights() {
        for path in [
            "AGENTS.md",
            "pkg/CLAUDE.md",
            ".husky/pre-commit",
            ".lintstagedrc.json",
            "package.json",
            ".github/workflows/ci.yml",
        ] {
            assert!(highlight_in_review(path), "{path}");
        }
        assert!(!highlight_in_review("src/agents.rs"));
    }
}
