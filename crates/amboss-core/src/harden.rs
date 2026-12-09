// SPDX-License-Identifier: AGPL-3.0-or-later
//! `harden`: turn an ordinary skill into a hardened one (instruction-only skills).

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde_json::{Map, Value, json};

use crate::agent::{self, Agent};
use crate::{command, lint, policy, skill};

const MAX_AGENT_ROUNDS: usize = 3;

#[derive(Debug, Default)]
pub struct Options {
    /// Ask a local agent CLI to propose capabilities. `None` = deterministic only.
    pub agent: Option<Agent>,
    /// `source` (repo, path, commit, optional version and license).
    pub source: Option<Value>,
}

#[derive(Debug, Default)]
pub struct Report {
    /// Things the user should review: dropped grants, unmapped tools, agent notes.
    pub warnings: Vec<String>,
}

/// Harden the skill in `src` into the empty or missing directory `out`. `src` is never modified.
#[allow(clippy::too_many_lines)] // one linear sequence; splitting it hides the order
pub fn harden(src: &Path, out: &Path, opts: &Options) -> Result<Report> {
    let skill_md = fs::read_to_string(src.join(skill::SKILL_MD))
        .with_context(|| format!("reading {}/SKILL.md", src.display()))?;
    let mut report = Report::default();

    let blocking: Vec<String> = lint::lint(&skill_md)
        .into_iter()
        .filter(|f| f.message != lint::UNRESTRICTED_BASH)
        .map(|f| format!("SKILL.md:{}: {}", f.line, f.message))
        .collect();
    if !blocking.is_empty() {
        bail!("lint errors:\n  {}", blocking.join("\n  "));
    }
    let code = skill::find_code(src)?;
    if !code.is_empty() {
        bail!(
            "amboss cannot harden skills with scripts yet (contract {} allows them with `run: \
scripts`, which amboss does not run):\n  {}",
            crate::CONTRACT_VERSION,
            code.join("\n  ")
        );
    }

    let original = skill::frontmatter(&skill_md)?;
    if original.get(skill::HARDENED).is_some() {
        bail!("skill is already hardened");
    }
    let out_skill_md = only_allowed_keys(&original, &skill_md, &mut report.warnings)?;
    let files = skill::bundled_files(src)?;
    let mut digests = skill::digests(src)?;
    digests.insert(
        skill::SKILL_MD.into(),
        skill::digest(out_skill_md.as_bytes()),
    );

    let name = original["name"].as_str().map(str::to_owned);
    let capabilities = from_allowed_tools(original.get("allowed-tools"), &mut report.warnings);
    let mut manifest = assemble(
        &agent::Proposal {
            capabilities: capabilities.clone(),
            context: "isolated".into(),
            asks: false,
            skills: Vec::new(),
            notes: Vec::new(),
        },
        &digests,
        opts,
    );
    let mut errors = policy::check_manifest(&manifest, name.as_deref());

    if let Some(agent) = opts.agent {
        let texts: Vec<(String, String)> = files
            .iter()
            .filter(|rel| *rel != skill::SKILL_MD)
            .filter_map(|rel| {
                fs::read_to_string(src.join(rel))
                    .ok()
                    .map(|t| (rel.clone(), t))
            })
            .collect();
        errors = Vec::new();
        for round in 1..=MAX_AGENT_ROUNDS {
            let proposal = agent::propose(
                agent,
                &agent::Input {
                    skill_md: &skill_md,
                    files: &texts,
                    current: &capabilities,
                    feedback: &errors,
                },
            )?;
            let candidate = assemble(&proposal, &digests, opts);
            errors = policy::check_manifest(&candidate, name.as_deref());
            if errors.is_empty() {
                manifest = candidate;
                report
                    .warnings
                    .extend(proposal.notes.into_iter().map(|n| format!("{agent}: {n}")));
                break;
            }
            if round == MAX_AGENT_ROUNDS {
                bail!(
                    "{agent} did not produce valid capabilities after {round} rounds:\n  {}",
                    errors.join("\n  ")
                );
            }
        }
    }
    if !errors.is_empty() {
        bail!(
            "the manifest violates the contract:\n  {}",
            errors.join("\n  ")
        );
    }

    write_out(src, out, &files, &out_skill_md, &to_yaml(&manifest))?;
    let errors = policy::check_dir(out)?;
    if !errors.is_empty() {
        bail!(
            "internal error, output does not verify:\n  {}",
            errors.join("\n  ")
        );
    }
    Ok(report)
}

/// Re-pin `files` in the hardened skill's manifest to the files on disk, keeping the rest of the
/// manifest as written. Returns the changes (`+ added`, `~ changed`, `- removed`).
pub fn pin(dir: &Path) -> Result<Vec<String>> {
    let manifest = skill::manifest(dir)?;
    let digests = skill::digests(dir)?;
    let pinned = manifest["files"].as_object().cloned().unwrap_or_default();
    let mut changes: Vec<String> = digests
        .iter()
        .filter_map(|(rel, d)| match pinned.get(rel) {
            None => Some(format!("+ {rel}")),
            Some(p) if p != d => Some(format!("~ {rel}")),
            Some(_) => None,
        })
        .collect();
    changes.extend(
        pinned
            .keys()
            .filter(|rel| !digests.contains_key(*rel))
            .map(|rel| format!("- {rel}")),
    );
    if changes.is_empty() {
        return Ok(changes);
    }
    let path = dir.join(skill::SKILL_MD);
    let skill_md = fs::read_to_string(&path)?;
    let range = skill::manifest_range(&skill_md)?.context("SKILL.md has no manifest")?;
    let mut block = String::from("  files:\n");
    // SKILL.md first, as harden writes it.
    let ordered = digests
        .iter()
        .filter(|(rel, _)| *rel == skill::SKILL_MD)
        .chain(digests.iter().filter(|(rel, _)| *rel != skill::SKILL_MD));
    for (rel, d) in ordered {
        let key = yaml_serde::to_string(&json!(rel))?;
        let _ = writeln!(block, "    {}: \"{d}\"", key.trim_end());
    }
    // `files:` is a manifest key, indented by two; its entries end at the next such key.
    let text = &skill_md[range.clone()];
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let start = lines
        .iter()
        .position(|l| l.starts_with("  files:"))
        .context("the manifest has no `files:`")?;
    let end = lines[start + 1..]
        .iter()
        .position(|l| {
            !l.trim().is_empty() && !l.starts_with("   ") && !l.trim_start().starts_with('#')
        })
        .map_or(lines.len(), |i| start + 1 + i);
    let text = [lines[..start].concat(), block, lines[end..].concat()].concat();
    let updated = [&skill_md[..range.start], &text, &skill_md[range.end..]].concat();

    let mut expected = manifest;
    expected["files"] = json!(digests);
    if skill::parse_manifest(&text)?[skill::HARDENED] != expected {
        bail!(
            "could not update `files` in place; edit {} by hand",
            path.display()
        );
    }
    fs::write(&path, updated)?;
    Ok(changes)
}

/// SKILL.md stays byte-identical unless frontmatter keys other than the contract's have to go
/// (`allowed-tools`, `hooks`, …: hardened skills pre-approve, register and activate nothing).
fn only_allowed_keys(
    frontmatter: &Value,
    skill_md: &str,
    warnings: &mut Vec<String>,
) -> Result<String> {
    let mut fm = frontmatter.as_object().cloned().unwrap_or_default();
    let extra: Vec<String> = fm
        .keys()
        .filter(|k| !policy::FRONTMATTER_KEYS.contains(&k.as_str()))
        .cloned()
        .collect();
    if extra.is_empty() {
        return Ok(skill_md.to_string());
    }
    for key in extra {
        fm.remove(&key);
        if key != "allowed-tools" {
            warnings.push(format!("dropped frontmatter key `{key}`"));
        }
    }
    skill::render(&Value::Object(fm), skill::split(skill_md)?.1)
}

/// The manifest as YAML in which every string is quoted (README "Parsing"): lists and small
/// mappings inline, the rest in block style.
#[must_use]
pub fn to_yaml(manifest: &Value) -> String {
    fn key(k: &str) -> String {
        let plain = k.starts_with(|c: char| c.is_ascii_alphanumeric() || "._$".contains(c))
            && k.chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_./$@".contains(c));
        if plain {
            k.to_string()
        } else {
            json!(k).to_string()
        }
    }
    fn inline(v: &Value) -> String {
        match v {
            Value::Array(items) => format!(
                "[{}]",
                items.iter().map(inline).collect::<Vec<_>>().join(", ")
            ),
            Value::Object(m) if m.is_empty() => "{}".into(),
            Value::Object(m) => format!(
                "{{ {} }}",
                m.iter()
                    .map(|(k, v)| format!("{}: {}", key(k), inline(v)))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            scalar => scalar.to_string(),
        }
    }
    fn block(v: &Value, indent: usize, out: &mut String) {
        for (k, v) in v.as_object().into_iter().flatten() {
            let nested = v.as_object().is_some_and(|m| {
                !m.is_empty()
                    && ((indent == 0 && k != "hardened-by") || m.values().any(Value::is_object))
            });
            if nested {
                let _ = writeln!(out, "{:indent$}{}:", "", key(k));
                block(v, indent + 2, out);
            } else {
                let _ = writeln!(out, "{:indent$}{}: {}", "", key(k), inline(v));
            }
        }
    }
    let mut out = String::new();
    block(manifest, 0, &mut out);
    out
}

/// The manifest (the value of `hardened` in SKILL.md's frontmatter).
fn assemble(
    proposal: &agent::Proposal,
    digests: &std::collections::BTreeMap<String, String>,
    opts: &Options,
) -> Value {
    let mut m = Map::new();
    m.insert("version".into(), crate::CONTRACT_VERSION.into());
    if proposal.context != "isolated" {
        m.insert("context".into(), proposal.context.clone().into());
    }
    if proposal.asks && proposal.context == "isolated" {
        m.insert("asks".into(), true.into());
    }
    if let Some(source) = &opts.source {
        m.insert("source".into(), source.clone());
    }
    m.insert(
        "capabilities".into(),
        policy::normalize(&to_contract(&proposal.capabilities)),
    );
    if !proposal.skills.is_empty() {
        m.insert("skills".into(), json!(proposal.skills));
    }
    // SKILL.md first: it is the file reviewers look for.
    let files: Map<String, Value> = digests
        .iter()
        .filter(|(rel, _)| *rel == skill::SKILL_MD)
        .chain(digests.iter().filter(|(rel, _)| *rel != skill::SKILL_MD))
        .map(|(rel, d)| (rel.clone(), json!(d)))
        .collect();
    m.insert("files".into(), Value::Object(files));
    let mut by = json!({ "tool": concat!("amboss@", env!("CARGO_PKG_VERSION")) });
    if let Some(agent) = opts.agent {
        by["by"] = agent.to_string().into();
    }
    m.insert("hardened-by".into(), by);
    Value::Object(m)
}

fn write_out(
    src: &Path,
    out: &Path,
    files: &[String],
    skill_md: &str,
    manifest: &str,
) -> Result<()> {
    if out.exists() && fs::read_dir(out)?.next().is_some() {
        bail!("{} exists and is not empty", out.display());
    }
    for rel in files {
        let dst = out.join(rel);
        fs::create_dir_all(dst.parent().expect("file has a parent"))?;
        fs::copy(src.join(rel), &dst).with_context(|| format!("copying {rel}"))?;
    }
    fs::create_dir_all(out)?;
    fs::write(
        out.join(skill::SKILL_MD),
        skill::with_manifest(skill_md, manifest)?,
    )?;
    Ok(())
}

/// Translate Claude Code `allowed-tools` into harness-neutral capabilities.
fn from_allowed_tools(value: Option<&Value>, warnings: &mut Vec<String>) -> Value {
    let tokens: Vec<String> = match value {
        Some(Value::String(s)) => split_tools(s),
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(Value::as_str)
            .flat_map(split_tools)
            .collect(),
        _ => Vec::new(),
    };
    let mut caps = json!({
        "read": [], "write": [], "git": [], "forge": [], "run": [],
        "tools": [], "network": [], "provider": [], "mcp": []
    });
    let mut add = |field: &str, value: String| {
        caps[field]
            .as_array_mut()
            .expect("field is a list")
            .push(json!(value));
    };
    for token in tokens {
        let (tool, arg) = match token.split_once('(') {
            Some((t, rest)) => (t, rest.strip_suffix(')').map(str::trim)),
            None => (token.as_str(), None),
        };
        match (tool, arg) {
            ("Bash", None | Some("*" | "")) => {
                warnings.push("dropped unrestricted Bash from allowed-tools".into());
            }
            ("Bash", Some(cmd)) => {
                // `git add:*` and `git add *` both mean "git add with any arguments".
                let pattern = cmd
                    .strip_suffix(":*")
                    .or_else(|| cmd.strip_suffix(" *"))
                    .map_or_else(|| cmd.to_string(), |p| format!("{p} **"));
                let argv: Vec<String> = pattern.split_whitespace().map(str::to_owned).collect();
                match command::classify(&argv) {
                    command::Class::Needs(c) => {
                        for (field, value) in c {
                            add(&field, value);
                        }
                    }
                    command::Class::Plain if valid_pattern(&argv) => add("tools", argv.join(" ")),
                    command::Class::Plain => warnings.push(format!(
                        "dropped `Bash({cmd})`: not a command pattern (`*` is one argument, a final `**` the rest)"
                    )),
                    command::Class::Never | command::Class::Uncovered => {
                        warnings.push(format!("dropped `Bash({cmd})`: no capability covers it"));
                    }
                }
            }
            ("Read" | "Grep" | "Glob" | "LS", arg) => add("read", claude_path(arg, warnings)),
            ("Edit" | "Write" | "MultiEdit" | "NotebookEdit", arg) => {
                let path = claude_path(arg, warnings);
                if path.starts_with("$USER_HOME") {
                    warnings.push(format!(
                        "dropped `{token}`: $USER_HOME is read-only; use $SKILL_STATE for the skill's own files"
                    ));
                } else {
                    add("write", path);
                }
            }
            ("WebFetch", Some(arg)) if arg.starts_with("domain:") => {
                add("network", arg["domain:".len()..].into());
            }
            ("WebSearch", _) => add("provider", "search".into()),
            ("WebFetch", _) => warnings.push(format!(
                "dropped unrestricted {tool}; declare the hosts it needs"
            )),
            (t, None) if t.starts_with("mcp__") => match t["mcp__".len()..].split_once("__") {
                Some((server, tool)) => add("mcp", format!("{server}/{tool}")),
                None => warnings.push(format!(
                    "dropped `{t}`: name the MCP tools the skill needs, wildcards are not allowed"
                )),
            },
            _ => warnings.push(format!(
                "allowed-tools entry `{token}` has no harness-neutral equivalent; dropped"
            )),
        }
    }
    caps.as_object_mut()
        .expect("caps is a mapping")
        .retain(|_, v| v.as_array().is_some_and(|v| !v.is_empty()));
    caps
}

/// Capabilities in the agent's flat shape (`forge` and `mcp` as lists, like 0.5.0) → the contract's:
/// `services.forge`, and one `via: mcp` service per server. MCP services get read and write
/// access: unclassified tools are outward anyway, and the author narrows them.
fn to_contract(flat: &Value) -> Value {
    let mut caps = flat.clone();
    let Some(map) = caps.as_object_mut() else {
        return caps;
    };
    let forge = policy::strings(&map.remove("forge").unwrap_or_default());
    let mcp = policy::strings(&map.remove("mcp").unwrap_or_default());
    let mut services = Map::new();
    if !forge.is_empty() {
        let access = if forge.iter().any(|v| v == "write") {
            json!(["read", "write"])
        } else {
            json!(["read"])
        };
        services.insert("forge".into(), json!({ "access": access }));
    }
    for entry in mcp {
        let Some((server, tool)) = entry.split_once('/') else {
            continue;
        };
        let id: String = server
            .to_ascii_lowercase()
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect::<Vec<_>>()
            .join("-");
        let service = services.entry(id).or_insert_with(
            || json!({ "access": ["read", "write"], "via": { "mcp": server }, "tools": [] }),
        );
        service["tools"]
            .as_array_mut()
            .expect("tools")
            .push(tool.into());
    }
    if !services.is_empty() {
        map.insert("services".into(), Value::Object(services));
    }
    caps
}

/// Words are literal or `*`; only the last may be `**`.
fn valid_pattern(argv: &[String]) -> bool {
    argv.iter().enumerate().all(|(i, w)| {
        w == "*"
            || (w == "**" && i + 1 == argv.len())
            || (i > 0 || !w.contains('/')) && !w.contains('*')
    })
}

/// Claude Code path rule → placeholder path. No argument means the whole working directory.
fn claude_path(arg: Option<&str>, warnings: &mut Vec<String>) -> String {
    match arg {
        None | Some("" | "*" | "**") => "$WORK_DIR/**".into(),
        Some(p) if p.starts_with("~/") => format!("$USER_HOME/{}", &p[2..]),
        Some(p) if p.starts_with("./") => format!("$WORK_DIR/{}", &p[2..]),
        Some(p) if p.starts_with('/') => {
            warnings.push(format!(
                "absolute path rule `{p}` is not portable; narrowed to $WORK_DIR/**"
            ));
            "$WORK_DIR/**".into()
        }
        Some(p) => format!("$WORK_DIR/{p}"),
    }
}

/// Split an `allowed-tools` string on spaces/commas outside parentheses.
fn split_tools(s: &str) -> Vec<String> {
    let (mut out, mut cur, mut depth) = (Vec::new(), String::new(), 0u32);
    for c in s.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            c if depth == 0 && (c.is_whitespace() || c == ',') => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
                continue;
            }
            _ => {}
        }
        cur.push(c);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_tool_lists() {
        assert_eq!(
            split_tools("Read, Bash(git add *) mcp__gh__get_issue"),
            ["Read", "Bash(git add *)", "mcp__gh__get_issue"]
        );
    }

    #[test]
    fn maps_allowed_tools() {
        let mut warnings = Vec::new();
        let tools = json!(
            "Read Edit(./docs/**) Edit(~/.cache/x) Bash Bash(git status) Bash(git commit:*) Bash(git config:*) Bash(npm run:*) Bash(jq *) WebFetch(domain:docs.rs) WebSearch mcp__github__get_issue mcp__slack Task"
        );
        let p = policy::normalize(&to_contract(&from_allowed_tools(
            Some(&tools),
            &mut warnings,
        )));
        assert_eq!(
            p,
            json!({
                "read": ["$WORK_DIR/**"],
                "write": ["$WORK_DIR/docs/**"],
                "git": ["read", "local"],
                "run": ["project-code"],
                "network": ["docs.rs"],
                "provider": ["search"],
                "services": {
                    "github": { "access": ["read", "write"], "via": { "mcp": "github" }, "tools": ["get_issue"] }
                }
            })
        );
        assert_eq!(warnings.len(), 5, "{warnings:?}");
    }

    #[test]
    fn hardens_instruction_only_skill() {
        let tmp = tempfile::tempdir().unwrap();
        let (src, out) = (tmp.path().join("src"), tmp.path().join("out"));
        fs::create_dir_all(src.join("refs")).unwrap();
        fs::write(
            src.join("SKILL.md"),
            "---\nname: demo\ndescription: Demo skill.\nallowed-tools: Read Bash\nargument-hint: x\n---\n# Demo\n",
        )
        .unwrap();
        fs::write(src.join("refs/a.md"), "ref").unwrap();

        let report = harden(&src, &out, &Options::default()).unwrap();
        assert_eq!(
            report.warnings,
            [
                "dropped frontmatter key `argument-hint`",
                "dropped unrestricted Bash from allowed-tools"
            ]
        );
        assert!(policy::check_dir(&out).unwrap().is_empty());

        let fm = skill::frontmatter(&fs::read_to_string(out.join("SKILL.md")).unwrap()).unwrap();
        assert!(fm.get("allowed-tools").is_none() && fm.get("argument-hint").is_none());
        let manifest = skill::manifest(&out).unwrap();
        assert_eq!(
            manifest["capabilities"],
            json!({ "read": ["$WORK_DIR/**"] })
        );
        assert_eq!(manifest["files"]["refs/a.md"], skill::digest(b"ref"));
        assert!(
            fs::read_to_string(out.join("SKILL.md"))
                .unwrap()
                .ends_with("---\n# Demo\n")
        );

        let again = harden(&src, &out, &Options::default()).unwrap_err();
        assert!(again.to_string().contains("not empty"));
    }

    #[test]
    fn keeps_plain_skill_md_byte_identical() {
        let tmp = tempfile::tempdir().unwrap();
        let (src, out) = (tmp.path().join("src"), tmp.path().join("out"));
        fs::create_dir_all(&src).unwrap();
        let original = "---\nname: demo\ndescription: 'Quoted: kept as is.'\nmetadata:\n  team: x\n---\n# Demo\n";
        fs::write(src.join("SKILL.md"), original).unwrap();
        harden(&src, &out, &Options::default()).unwrap();
        let hardened = fs::read_to_string(out.join("SKILL.md")).unwrap();
        assert_eq!(skill::without_manifest(&hardened).unwrap(), original);
        assert_eq!(
            skill::manifest(&out).unwrap()["files"]["SKILL.md"],
            skill::digest(original.as_bytes())
        );
        let again = harden(&out, &tmp.path().join("again"), &Options::default()).unwrap_err();
        assert!(again.to_string().contains("already hardened"));
    }

    #[test]
    fn pins_changed_files_and_keeps_the_rest() {
        let tmp = tempfile::tempdir().unwrap();
        let (src, out) = (tmp.path().join("src"), tmp.path().join("out"));
        fs::create_dir_all(&src).unwrap();
        fs::write(
            src.join("SKILL.md"),
            "---\nname: demo\ndescription: d\n---\n",
        )
        .unwrap();
        fs::write(src.join("old.md"), "old").unwrap();
        harden(&src, &out, &Options::default()).unwrap();
        let manifest = out.join(skill::SKILL_MD);
        let edited = fs::read_to_string(&manifest)
            .unwrap()
            .replace(
                "capabilities: {}",
                "capabilities: { read: [\"$REPO_ROOT/docs/**\"] }",
            )
            .replace("hardened:\n", "hardened:\n  # reviewed\n")
            .replace("description: d", "description: e");
        fs::write(&manifest, edited).unwrap();
        fs::remove_file(out.join("old.md")).unwrap();
        fs::write(out.join("new.md"), "new").unwrap();
        assert_eq!(pin(&out).unwrap(), ["~ SKILL.md", "+ new.md", "- old.md"]);
        assert!(policy::check_dir(&out).unwrap().is_empty());
        let text = fs::read_to_string(&manifest).unwrap();
        assert!(text.contains("hardened:\n  # reviewed\n"));
        assert!(text.contains("capabilities: { read: [\"$REPO_ROOT/docs/**\"] }"));
        assert!(pin(&out).unwrap().is_empty());
    }

    #[test]
    fn refuses_scripts() {
        let tmp = tempfile::tempdir().unwrap();
        let src = tmp.path().join("src");
        fs::create_dir_all(src.join("scripts")).unwrap();
        fs::write(
            src.join("SKILL.md"),
            "---\nname: demo\ndescription: d\n---\n",
        )
        .unwrap();
        fs::write(src.join("scripts/run.sh"), "echo").unwrap();
        let err = harden(&src, &tmp.path().join("out"), &Options::default()).unwrap_err();
        assert!(
            err.to_string()
                .contains("cannot harden skills with scripts")
        );
    }

    #[test]
    fn writes_quoted_yaml() {
        let m = json!({
            "version": "0.6.0",
            "capabilities": { "read": ["$REPO_ROOT/**"], "services": { "forge": { "access": ["read"] } } },
            "files": { "SKILL.md": "sha256:x", "a b.md": "sha256:y" },
            "hardened-by": { "tool": "amboss@1" }
        });
        let yaml = to_yaml(&m);
        assert_eq!(
            yaml,
            "version: \"0.6.0\"\ncapabilities:\n  read: [\"$REPO_ROOT/**\"]\n  services:\n    forge: { access: [\"read\"] }\nfiles:\n  SKILL.md: \"sha256:x\"\n  \"a b.md\": \"sha256:y\"\nhardened-by: { tool: \"amboss@1\" }\n"
        );
        assert_eq!(skill::parse_manifest(&yaml).unwrap(), m);
    }
}
