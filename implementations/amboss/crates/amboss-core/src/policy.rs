// SPDX-License-Identifier: Apache-2.0
//! Contract checks for hardened skills: schema, the rules the schema cannot express, integrity,
//! forbidden targets, risk classes. The contract's lists come from its conformance suite.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use anyhow::{Context, Result};
use serde_json::{Map, Value};

use crate::command::{self, Class};
use crate::{glob, skill};

static VALIDATOR: LazyLock<jsonschema::Validator> = LazyLock::new(|| {
    let schema: Value = serde_json::from_str(crate::SCHEMA).expect("embedded schema is JSON");
    jsonschema::validator_for(&schema).expect("embedded schema is valid")
});

// The offline index includes ancestors of PSL entries. A PSL wildcard
// covers one label only, unless the complete name is an exception.
static SUFFIXES: LazyLock<BTreeSet<&str>> = LazyLock::new(|| {
    include_str!("../../../../public_suffix_list.dat")
        .lines()
        .filter(|line| !line.starts_with("//"))
        .collect()
});

fn blocked_wildcard(host: &str) -> bool {
    let Some(rest) = host.strip_prefix("*.") else {
        return false;
    };
    let base = rest.split_once(':').map_or(rest, |(name, _)| name);
    SUFFIXES.contains(base)
        || base.split_once('.').is_some_and(|(_, parent)| {
            SUFFIXES.contains(format!("*.{parent}").as_str())
                && !SUFFIXES.contains(format!("!{base}").as_str())
        })
}

const FORBIDDEN_LIST: &str =
    include_str!("../../../../../contract/0.1.0/conformance/lists/forbidden.json");
const REVIEW_LIST: &str =
    include_str!("../../../../../contract/0.1.0/conformance/lists/review-highlight.json");
const LOCAL_PORTS_LIST: &str =
    include_str!("../../../../../contract/0.1.0/conformance/lists/local-ports.json");
const CODE_LIST: &str =
    include_str!("../../../../../contract/0.1.0/conformance/lists/code-extensions.json");

/// Only restricts activation, so a hardened skill may keep it (value `true`).
const DISABLE_MODEL_INVOCATION: &str = "disable-model-invocation";

/// Frontmatter keys a hardened SKILL.md may have.
pub const FRONTMATTER_KEYS: &[&str] = &[
    "name",
    "description",
    "license",
    "compatibility",
    "metadata",
    DISABLE_MODEL_INVOCATION,
    skill::HARDENED,
];

/// The strings in a JSON array (nothing for anything else).
#[must_use]
pub fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| s.as_str().map(str::to_owned))
        .collect()
}

fn parse(json: &str) -> Value {
    serde_json::from_str(json).expect("contract list is JSON")
}

static FORBIDDEN: LazyLock<Value> = LazyLock::new(|| parse(FORBIDDEN_LIST));

/// Entries of `group` (`hidden`, `read_only`) whose category applies anywhere, or only directly
/// under the home directory.
fn entries(group: &str, home_only: bool) -> Vec<String> {
    let homes = strings(&FORBIDDEN["home_only"]);
    FORBIDDEN[group]
        .as_object()
        .expect("forbidden list group")
        .iter()
        .filter(|(category, _)| homes.contains(category) == home_only)
        .flat_map(|(_, list)| strings(list))
        .collect()
}

static HIDDEN_ANYWHERE: LazyLock<Vec<String>> = LazyLock::new(|| entries("hidden", false));
static HIDDEN_HOME: LazyLock<Vec<String>> = LazyLock::new(|| entries("hidden", true));
static READ_ONLY: LazyLock<Vec<String>> = LazyLock::new(|| entries("read_only", false));
static REVIEW: LazyLock<Vec<String>> = LazyLock::new(|| {
    let v = parse(REVIEW_LIST);
    [
        "agent_instructions",
        "hooks_and_tasks",
        "build_and_toolchain",
        "dependencies",
    ]
    .iter()
    .flat_map(|k| strings(&v[k]))
    .collect()
});
/// Ports a `localhost:<port>` route may never reach.
static LOCAL_PORTS: LazyLock<Vec<u64>> = LazyLock::new(|| {
    parse(LOCAL_PORTS_LIST)
        .as_object()
        .expect("local ports list")
        .values()
        .flat_map(|v| v.as_array().into_iter().flatten().filter_map(Value::as_u64))
        .collect()
});
static CODE_EXTENSIONS: LazyLock<Vec<String>> =
    LazyLock::new(|| strings(&parse(CODE_LIST)["extensions"]));

/// File extensions that make a file code (lower case).
#[must_use]
pub fn code_extensions() -> &'static [String] {
    &CODE_EXTENSIONS
}

/// Hidden forbidden-target entries for the sandbox: (entry, applies only directly under home).
pub fn forbidden_entries() -> impl Iterator<Item = (&'static str, bool)> {
    HIDDEN_ANYWHERE
        .iter()
        .map(|e| (e.as_str(), false))
        .chain(HIDDEN_HOME.iter().map(|e| (e.as_str(), true)))
}

/// Read-only forbidden-target entries (committed agent instructions), carved out of hidden ones
/// (`.claude/skills` in `.claude`) outside the home directory.
#[must_use]
pub fn read_only_entries() -> &'static [String] {
    &READ_ONLY
}

/// The forbidden-target class of a path (README "Forbidden targets").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// Not listed, readable or writable.
    Hidden,
    /// Readable under a `read` grant, never writable.
    ReadOnly,
}

/// The forbidden-target class of `rel` (relative to a root, `/`-separated), if any. With `home`,
/// the root is the user's home directory: the home-only categories apply, and read-only entries
/// directly under it stay hidden (the user's own agent configuration). Case-insensitive.
#[must_use]
pub fn target(rel: &str, home: bool) -> Option<Target> {
    let segs: Vec<&str> = rel.split('/').filter(|s| !s.is_empty()).collect();
    let at = |entry: &str, i: usize| {
        let pat: Vec<&str> = entry.split('/').collect();
        i + pat.len() <= segs.len()
            && pat
                .iter()
                .zip(&segs[i..])
                .all(|(p, s)| glob::segment(p, s, true))
    };
    let hit = |list: &[String], i: usize| list.iter().any(|e| at(e, i));
    let read_only = |i: usize| !(home && i == 0) && hit(&READ_ONLY, i);
    let hidden = (0..segs.len()).any(|i| {
        (hit(&HIDDEN_ANYWHERE, i) || (home && i == 0 && hit(&HIDDEN_HOME, 0))) && !read_only(i)
    });
    if hidden {
        Some(Target::Hidden)
    } else if (0..segs.len()).any(read_only) {
        Some(Target::ReadOnly)
    } else {
        None
    }
}

/// Whether the hidden directory `rel` holds read-only targets to keep (`.claude` holds
/// `.claude/skills`), so it is walked rather than dropped whole. Outside the home directory.
#[must_use]
pub fn holds_read_only(rel: &str) -> bool {
    let name = rel.rsplit('/').next().unwrap_or(rel).to_lowercase();
    READ_ONLY
        .iter()
        .any(|e| e.to_lowercase().starts_with(&format!("{name}/")))
}

/// Whether `rel` is or lies in a hidden target ([`target`]).
#[must_use]
pub fn forbidden(rel: &str, home: bool) -> bool {
    target(rel, home) == Some(Target::Hidden)
}

/// The forbidden-target class of a manifest path (`$PLACEHOLDER/...`).
#[must_use]
pub fn target_path(path: &str) -> Option<Target> {
    let (root, rest) = path.split_once('/').unwrap_or((path, ""));
    target(rest, root == "$USER_HOME")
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

/// List-valued capability fields in canonical order, with their values in canonical order (enums
/// only). `services` follows them.
const FIELDS: &[(&str, &[&str])] = &[
    ("read", &[]),
    ("write", &[]),
    ("git", &["read", "local", "push"]),
    ("run", &["project-code", "install", "scripts", "agents"]),
    ("tools", &[]),
    ("network", &[]),
    ("provider", &["search"]),
    ("browser", &["isolated", "session"]),
];

/// Whether a `tools` entry is a package (`npm:x@1.2.3`) rather than a program pattern.
#[must_use]
pub fn is_package(tool: &str) -> bool {
    ["npm:", "pypi:", "cargo:", "go:"]
        .iter()
        .any(|p| tool.starts_with(p))
}

/// Canonical capabilities: known values in contract order, implied values added, empty fields,
/// reads covered by an identical write and program patterns covered by `run: project-code`
/// dropped. Unknown values are kept for the schema to reject.
#[must_use]
pub fn normalize(caps: &Value) -> Value {
    let get = |field: &str| -> Vec<Value> {
        caps.get(field)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    let mut run = get("run");
    if run.iter().any(|v| v == "install") && !run.iter().any(|v| v == "project-code") {
        run.push("project-code".into());
    }
    let code = run.iter().any(|v| v == "project-code");
    let writes = get("write");
    let mut out = Map::new();
    for (field, order) in FIELDS {
        let mut values = match *field {
            "run" => run.clone(),
            "read" => get("read")
                .into_iter()
                .filter(|p| !writes.contains(p))
                .collect(),
            "tools" if code => get("tools")
                .into_iter()
                .filter(|t| t.as_str().is_some_and(is_package))
                .collect(),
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
    if let Some(services) = caps
        .get("services")
        .filter(|s| s.as_object().is_some_and(|s| !s.is_empty()))
    {
        out.insert("services".into(), services.clone());
    }
    Value::Object(out)
}

/// Whether `caps` grant `field: value`. Any `git` value implies `git: read`; `forge` values are
/// `services.forge.access`, where any access implies `read`.
#[must_use]
pub fn has(caps: &Value, field: &str, value: &str) -> bool {
    let values = if field == "forge" {
        strings(&caps["services"]["forge"]["access"])
    } else {
        strings(&caps[field])
    };
    values.iter().any(|v| v == value)
        || (value == "read" && matches!(field, "git" | "forge") && !values.is_empty())
}

/// The declared services, `(id, declaration)`.
pub fn services(caps: &Value) -> impl Iterator<Item = (&str, &Value)> {
    caps["services"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(id, s)| (id.as_str(), s))
}

/// The id of the service whose `via: mcp` route is the server `server` and whose `tools` list
/// `tool`.
#[must_use]
pub fn mcp_grant<'a>(caps: &'a Value, server: &str, tool: &str) -> Option<&'a str> {
    services(caps)
        .find(|(_, s)| s["via"]["mcp"] == server && strings(&s["tools"]).iter().any(|t| t == tool))
        .map(|(id, _)| id)
}

/// `context`: `isolated` (default) or `conversation`.
#[must_use]
pub fn context(manifest: &Value) -> &str {
    manifest["context"].as_str().unwrap_or("isolated")
}

/// `activation`: `invoked` (default) or `session`.
#[must_use]
pub fn activation(manifest: &Value) -> &str {
    manifest["activation"].as_str().unwrap_or("invoked")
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
    for host in strings(&caps["network"]) {
        if host.contains('\n') {
            errors.push("network: newline in host".into());
        } else if blocked_wildcard(&host) {
            errors.push(format!(
                "network: {host}: wildcard on or above a public suffix"
            ));
        }
    }
    for field in ["read", "write"] {
        for path in strings(&caps[field]) {
            match (target_path(&path), field) {
                (Some(Target::Hidden), _) => errors.push(format!(
                    "{field}: {path}: secrets, private data, agent configuration, startup files, \
CI and VCS internals are never grantable"
                )),
                (Some(Target::ReadOnly), "write") => errors.push(format!(
                    "write: {path}: committed agent instructions are read-only"
                )),
                _ => {}
            }
        }
    }
    for pattern in strings(&caps["tools"]).iter().filter(|t| !is_package(t)) {
        let argv: Vec<String> = pattern.split(' ').map(str::to_owned).collect();
        match command::classify(&argv) {
            Class::Plain => {}
            Class::Never => errors.push(format!(
                "tools: `{pattern}` is never allowed (publishing, privilege changes, escapes and \
git configuration have no capability)"
            )),
            Class::Uncovered => {
                errors.push(format!(
                    "tools: `{pattern}` is not covered by any capability"
                ));
            }
            Class::Needs(needs) => {
                let wanted: Vec<String> = needs
                    .iter()
                    .map(|(f, v)| match f.as_str() {
                        "forge" => format!("services.forge.access: [{v}]"),
                        _ => format!("{f}: {v}"),
                    })
                    .collect();
                errors.push(format!(
                    "tools: `{pattern}` is covered by `{}`; declare that instead",
                    wanted.join("`, `")
                ));
            }
        }
    }
    for (id, service) in services(caps) {
        errors.extend(check_service(id, service));
    }
    // ponytail: no Unicode normalization crate, so NFC is enforced by allowing ASCII keys only;
    // accept NFC non-ASCII names once one is a dependency.
    for rel in manifest["files"]
        .as_object()
        .into_iter()
        .flat_map(|f| f.keys())
    {
        if !rel.is_ascii() {
            errors.push(format!(
                "files: {rel}: only ASCII file names are supported (keys must be NFC)"
            ));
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

/// Errors in one service declaration beyond the schema.
fn check_service(id: &str, service: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    if let Some(cli) = service["via"]["cli"].as_str() {
        errors.push(format!(
            "services.{id}: no vendor profile covers the CLI `{cli}`; cli routes are refused \
until the conformance suite carries one"
        ));
    }
    if service.get("env").is_some() {
        errors.push(format!(
            "services.{id}.env: no vendor profile lists neutral environment names for this route"
        ));
    }
    let route = strings(&service["via"]["http"]);
    let mcp = service["via"]["mcp"].as_str().and_then(|u| {
        let authority = u.strip_prefix("https://")?.split(['/', '?', '#']).next()?;
        authority.rsplit('@').next().map(str::to_lowercase)
    });
    for host in route.iter().chain(&mcp) {
        if let Some(port) = host
            .strip_prefix("localhost:")
            .and_then(|p| p.parse::<u64>().ok())
            .filter(|p| LOCAL_PORTS.contains(p))
        {
            errors.push(format!(
                "services.{id}.via: localhost:{port} is a debugger, container runtime, \
database or device bridge port a local app may never reach"
            ));
        }
    }
    let mut names = BTreeSet::new();
    for cred in service["credentials"].as_array().into_iter().flatten() {
        if let Some(name) = cred["name"].as_str().filter(|n| !names.insert(*n)) {
            errors.push(format!("services.{id}.credentials: {name} is listed twice"));
        }
        if let Some(host) = cred["host"]
            .as_str()
            .filter(|h| !route.iter().any(|r| r == h))
        {
            errors.push(format!(
                "services.{id}.credentials: {host} is not a host of the route"
            ));
        }
    }
    errors
}

/// Schema errors in words: paths, tools and hosts are regexes in the schema.
fn humanize(at: &str, instance: &Value, raw: &str) -> String {
    let value = instance.as_str().unwrap_or_default();
    if at.starts_with("/capabilities/read/") {
        return format!(
            "read: {value}: paths start with $REPO_ROOT, $WORK_DIR, $USER_HOME, $TEMP_DIR, \
$SKILL_STATE or $OUTPUT_DIR (e.g. $REPO_ROOT/docs/**), never `..`; $USER_HOME paths name \
something below it; $TEMP_DIR paths name files directly in it with a literal prefix (e.g. \
$TEMP_DIR/handoff-*.md)"
        );
    }
    if at.starts_with("/capabilities/write/") {
        return format!(
            "write: {value}: paths start with $REPO_ROOT, $WORK_DIR, $TEMP_DIR, $SKILL_STATE or \
$OUTPUT_DIR ($USER_HOME is read-only; use $SKILL_STATE for the skill's own files)"
        );
    }
    if at.starts_with("/capabilities/tools/") {
        return format!(
            "tools: `{value}`: a package (npm:, pypi:, cargo: or go:<name>@<exact version>), or a \
program name followed by literal words or `*` (one argument), optionally ending in `**`; never \
git, forge CLIs, package managers, agent CLIs, shells, interpreters or task runners"
        );
    }
    if at.starts_with("/capabilities/network/") {
        return format!(
            "network: {value}: a lowercase DNS name, `*.domain`, `{{label}}.domain` or `{{label}}`, \
optionally with :port (default 443), or `public`, or `localhost`; no IP addresses"
        );
    }
    if at.is_empty() {
        raw.to_string()
    } else {
        format!("{at}: {raw}")
    }
}

/// The risk class of a manifest (README "Risk classes and policy").
#[must_use]
pub fn risk_class(manifest: &Value) -> &'static str {
    let caps = &manifest["capabilities"];
    let has = |field: &str, value: &str| has(caps, field, value);
    let any = |field: &str| !strings(&caps[field]).is_empty();
    let access: Vec<Vec<String>> = services(caps).map(|(_, s)| strings(&s["access"])).collect();
    if has("git", "push")
        || has("run", "agents")
        || has("browser", "session")
        || access.iter().flatten().any(|a| a != "read")
    {
        "outward"
    } else if ["project-code", "install", "scripts"]
        .iter()
        .any(|v| has("run", v))
        || any("tools")
        || activation(manifest) == "session"
    {
        "exec"
    } else if any("network") || any("provider") || any("browser") || !access.is_empty() {
        "network"
    } else if any("write") || has("git", "local") {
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
            for key in fm.as_object().into_iter().flat_map(|m| m.keys()) {
                if !FRONTMATTER_KEYS.contains(&key.as_str()) {
                    errors.push(format!(
                        "SKILL.md: frontmatter must not contain `{key}` (hardened skills \
pre-approve, register and activate nothing)"
                    ));
                }
            }
            if fm
                .get(DISABLE_MODEL_INVOCATION)
                .is_some_and(|v| *v != Value::Bool(true))
            {
                errors.push(format!(
                    "SKILL.md: `{DISABLE_MODEL_INVOCATION}` may only be `true`"
                ));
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
            errors.push(format!("SKILL.md: {e:#}"));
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
    let scripts = has(&manifest["capabilities"], "run", "scripts");
    for c in skill::find_code(dir)? {
        if c.ends_with(skill::NATIVE) {
            errors.push(format!("{c}: never allowed, whatever `run` grants"));
        } else if !scripts {
            errors.push(format!("contains code without `run: scripts`: {c}"));
        }
    }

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

/// Static restrictions of the reference runtime. Machine and harness checks come later.
#[must_use]
pub fn unsupported(caps: &Value) -> Vec<String> {
    let mut why = Vec::new();
    for tool in strings(&caps["tools"]) {
        if is_package(&tool) {
            why.push(format!(
                "tools {tool}: amboss has no sandboxed package installer yet"
            ));
        }
    }
    if has(caps, "run", "scripts") {
        why.push("run: scripts: amboss does not run skill scripts yet".into());
    }
    if !strings(&caps["browser"]).is_empty() {
        why.push("browser: amboss has no browser to drive yet".into());
    }
    for host in strings(&caps["network"]) {
        if host.starts_with("*.") {
            why.push(format!(
                "network {host}: amboss does not enforce wildcard hosts at runtime"
            ));
        } else if host.starts_with('{') {
            why.push(format!(
                "network {host}: typed hosts need a consent prompt amboss does not have yet"
            ));
        }
    }
    for (id, service) in services(caps) {
        let route = &service["via"];
        let problem = if strings(&service["access"]).contains(&"spend".to_string()) {
            Some("spend needs a budget set at consent, which amboss does not have yet")
        } else if service.get("account").is_some() || service.get("repo").is_some() {
            Some("accounts and targets bound at consent are not supported yet")
        } else if service.get("credentials").is_some() {
            Some("amboss cannot store service credentials yet")
        } else if route.get("http").is_some() {
            Some("amboss has no HTTP broker yet")
        } else if route["mcp"]
            .as_str()
            .is_some_and(|m| m.starts_with("https://") || m.starts_with("~~"))
        {
            Some("amboss reaches only MCP servers from your configuration, by name")
        } else {
            None
        };
        if let Some(problem) = problem {
            why.push(format!("services.{id}: {problem}"));
        }
    }
    why
}

/// Grants that can expose local content, including implicit reads.
#[must_use]
pub fn local_access(caps: &Value) -> bool {
    ["read", "write", "git"]
        .iter()
        .any(|field| !strings(&caps[field]).is_empty())
        || ["project-code", "install", "scripts"]
            .iter()
            .any(|action| has(caps, "run", action))
}

/// Explicit routes by which local data could leave the project. This is a grant
/// check, not a claim about the model provider or the behaviour of project code.
#[must_use]
pub fn disclosure_routes(caps: &Value) -> Vec<&'static str> {
    let any = |field: &str| !strings(&caps[field]).is_empty();
    if !local_access(caps) {
        return Vec::new();
    }
    let mut routes = Vec::new();
    for field in ["network", "provider", "browser"] {
        if any(field) {
            routes.push(field);
        }
    }
    if services(caps).next().is_some() {
        routes.push("services");
    }
    if has(caps, "git", "push") {
        routes.push("push");
    }
    for action in ["install", "agents"] {
        if has(caps, "run", action) {
            routes.push(action);
        }
    }
    routes
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn base() -> Value {
        json!({
            "version": "0.1.0",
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
            "write": ["$REPO_ROOT/docs/**", "$SKILL_STATE/**", "$TEMP_DIR/handoff-*.md", "$OUTPUT_DIR/**"],
            "git": ["local", "push"],
            "run": ["project-code", "install"],
            "tools": ["pypi:ruff@0.8.4"],
            "network": ["docs.rs", "localhost"],
            "services": {
                "forge": { "access": ["read"] },
                "github": { "access": ["read"], "via": { "mcp": "github" }, "tools": ["get_issue"] }
            }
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
        assert!(errors_with(json!({ "read": ["$REPO_ROOT/.claude/skills/**"] })).is_empty());
        assert!(
            errors_with(json!({ "write": ["$REPO_ROOT/.claude/skills/x/SKILL.md"] }))[0]
                .contains("read-only")
        );
    }

    #[test]
    fn tools_must_use_capabilities() {
        assert_eq!(
            errors_with(json!({ "tools": ["pytest **"] })),
            ["tools: `pytest **` is covered by `run: project-code`; declare that instead"]
        );
        assert!(errors_with(json!({ "tools": ["twine upload **"] }))[0].contains("never allowed"));
        assert!(errors_with(json!({ "tools": ["git status"] }))[0].starts_with("tools:"));
        assert!(errors_with(json!({ "tools": ["ffmpeg **"] })).is_empty());
    }

    #[test]
    fn services_need_profiles_and_their_hosts() {
        let cli = errors_with(
            json!({ "services": { "gc": { "access": ["read"], "via": { "cli": "gcloud" } } } }),
        );
        assert!(cli[0].contains("no vendor profile"), "{cli:?}");
        let http = errors_with(json!({ "services": { "convex": {
            "access": ["read"],
            "via": { "http": ["{d}.convex.cloud"] },
            "credentials": [{ "name": "KEY", "host": "evil.example", "header": "Authorization" }]
        } } }));
        assert!(http[0].contains("not a host of the route"), "{http:?}");
    }

    #[test]
    fn forbidden_targets() {
        assert!(forbidden(".ssh/id_ed25519", true));
        assert!(forbidden("app/.ENV.local", false));
        assert!(forbidden(".config/gcloud/creds", true));
        assert!(forbidden("Library/Keychains/login.keychain-db", true));
        assert!(forbidden(".zshrc", true));
        assert!(!forbidden(".zshrc", false), "startup files only under home");
        assert!(forbidden(".github/workflows/ci.yml", false));
        assert!(forbidden(".claude/settings.json", false));
        assert_eq!(
            target(".claude/skills/x/SKILL.md", false),
            Some(Target::ReadOnly)
        );
        assert_eq!(
            target(".claude/skills/x", true),
            Some(Target::Hidden),
            "user's own"
        );
        assert_eq!(target(".github/prompts/.env", false), Some(Target::Hidden));
        assert_eq!(target("CLAUDE.md", false), None);
        assert_eq!(target(".agents/notes.md", false), None);
        assert!(!forbidden("src/main.rs", false));
        assert_eq!(
            target_path("$REPO_ROOT/.git/hooks/pre-commit"),
            Some(Target::Hidden)
        );
    }

    /// A hardened skill `x` in `dir` with extra frontmatter and the given capabilities (YAML).
    fn harden_in(dir: &Path, frontmatter: &str, caps: &str) {
        let plain = format!("---\nname: x\ndescription: d\n{frontmatter}---\n");
        fs::write(dir.join(skill::SKILL_MD), &plain).unwrap();
        let files = serde_json::to_string(&skill::digests(dir).unwrap()).unwrap();
        let manifest = format!(
            "version: \"0.1.0\"\ncapabilities: {caps}\nfiles: {files}\nhardened-by: {{ tool: \"t\" }}\n"
        );
        fs::write(
            dir.join(skill::SKILL_MD),
            skill::with_manifest(&plain, &manifest).unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn binaries_are_refused_whatever_run_grants() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("scripts")).unwrap();
        fs::write(dir.path().join("scripts/tool"), b"\x7fELF....").unwrap();
        harden_in(dir.path(), "", "{ run: [\"scripts\"] }");
        let errors = check_dir(dir.path()).unwrap();
        assert_eq!(
            errors,
            [
                "scripts/tool is a native, WASM or bytecode binary: never allowed, whatever `run` grants"
            ]
        );
    }

    #[test]
    fn disable_model_invocation_may_only_be_true() {
        let dir = tempfile::tempdir().unwrap();
        harden_in(dir.path(), "disable-model-invocation: true\n", "{}");
        assert_eq!(check_dir(dir.path()).unwrap(), Vec::<String>::new());
        harden_in(dir.path(), "disable-model-invocation: false\n", "{}");
        assert!(check_dir(dir.path()).unwrap()[0].contains("may only be `true`"));
    }

    #[test]
    fn files_keys_are_ascii() {
        let mut m = base();
        m["files"]["re\u{301}sume\u{301}.md"] = json!(format!("sha256:{}", "0".repeat(64)));
        assert!(check_manifest(&m, None)[0].contains("only ASCII"));
    }

    #[test]
    fn normalizes() {
        let n = normalize(&json!({
            "services": {},
            "run": ["install"],
            "tools": ["ls **", "npm:x@1.0.0"],
            "git": ["push", "local", "push"],
            "read": ["$REPO_ROOT/**", "$REPO_ROOT/docs/**"],
            "write": ["$REPO_ROOT/**"]
        }));
        assert_eq!(
            serde_json::to_string(&n).unwrap(),
            r#"{"read":["$REPO_ROOT/docs/**"],"write":["$REPO_ROOT/**"],"git":["local","push"],"run":["project-code","install"],"tools":["npm:x@1.0.0"]}"#
        );
    }

    #[test]
    fn disclosure_includes_implicit_reads_and_outward_actions() {
        assert!(disclosure_routes(&json!({"network":["public"]})).is_empty());
        assert!(disclosure_routes(&json!({"git":["local"]})).is_empty());
        assert_eq!(
            disclosure_routes(&json!({"write":["$WORK_DIR/**"],"provider":["search"]})),
            ["provider"]
        );
        assert_eq!(
            disclosure_routes(&json!({"git":["push"],"run":["install","agents"]})),
            ["push", "install", "agents"]
        );
        assert_eq!(
            disclosure_routes(
                &json!({"run":["project-code"],"services":{"forge":{"access":["read"]}}})
            ),
            ["services"]
        );
    }

    #[test]
    fn risk_classes() {
        let class = |caps: Value| {
            let mut m = base();
            m["capabilities"] = caps;
            risk_class(&m)
        };
        assert_eq!(class(json!({})), "read-only");
        assert_eq!(class(json!({ "git": ["local"] })), "local-write");
        assert_eq!(
            class(json!({ "services": { "forge": { "access": ["read"] } } })),
            "network"
        );
        assert_eq!(class(json!({ "tools": ["ffmpeg **"] })), "exec");
        assert_eq!(
            class(json!({ "services": { "forge": { "access": ["read", "write"] } } })),
            "outward"
        );
        let mut session = base();
        session["activation"] = json!("session");
        assert_eq!(risk_class(&session), "exec");
    }

    #[test]
    fn review_highlights() {
        for path in [
            "AGENTS.md",
            "pkg/CLAUDE.md",
            ".agents/plan.md",
            ".husky/pre-commit",
            ".lintstagedrc.json",
            "package.json",
            "vite.config.ts",
        ] {
            assert!(highlight_in_review(path), "{path}");
        }
        assert!(!highlight_in_review("src/agents.rs"));
        assert!(!highlight_in_review(".agents/skills/x/notes.txt"));
    }
}
