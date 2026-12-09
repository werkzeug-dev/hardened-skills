// SPDX-License-Identifier: AGPL-3.0-or-later
//! Reading skill directories: frontmatter, bundled files, digests, code detection.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde_json::Value;
use sha2::{Digest, Sha256};

pub const SKILL_MD: &str = "SKILL.md";
/// The frontmatter key holding the manifest. It is the last key, so its text runs from its line to
/// the closing `---`.
pub const HARDENED: &str = "hardened";
/// The `find_code` reason for native and WASM binaries, which no grant allows.
pub const NATIVE: &str = "is a native executable";
/// Optional detached signature over the manifest's text (a Sigstore bundle). Not pinned.
pub const SIGNATURE: &str = "hardened.sigstore.json";

/// Split a SKILL.md into (frontmatter YAML, body).
pub fn split(src: &str) -> Result<(&str, &str)> {
    let Some(rest) = src.strip_prefix("---\n") else {
        bail!("missing YAML frontmatter");
    };
    if let Some(body) = rest.strip_prefix("---\n") {
        return Ok(("", body));
    }
    let Some(end) = rest
        .find("\n---\n")
        .or_else(|| rest.ends_with("\n---").then(|| rest.len() - 4))
    else {
        bail!("unterminated frontmatter");
    };
    let body = rest.get(end + 5..).unwrap_or("");
    Ok((&rest[..end], body))
}

/// Parse frontmatter YAML into a JSON value (key order preserved).
pub fn frontmatter(src: &str) -> Result<Value> {
    let (yaml, _) = split(src)?;
    let value: Value = yaml_serde::from_str(yaml).context("frontmatter is not valid YAML")?;
    if !value.is_object() {
        bail!("frontmatter must be a mapping");
    }
    Ok(value)
}

/// Byte range of the `hardened:` block in a SKILL.md: from its line to the closing `---`.
/// `None` when the frontmatter has no `hardened` key.
pub fn manifest_range(src: &str) -> Result<Option<std::ops::Range<usize>>> {
    let (yaml, _) = split(src)?;
    let close = 4 + yaml.len() + usize::from(!yaml.is_empty());
    let mut offset = 4;
    let mut start = None;
    for line in yaml.split_inclusive('\n') {
        let top_level = !line.trim().is_empty() && !line.starts_with([' ', '\t', '#']);
        if start.is_some() && top_level {
            bail!("SKILL.md: `{HARDENED}` must be the last frontmatter key");
        }
        if top_level
            && line
                .strip_prefix(HARDENED)
                .is_some_and(|r| r.starts_with(':'))
        {
            start = Some(offset);
        }
        offset += line.len();
    }
    Ok(start.map(|s| s..close))
}

/// The manifest's exact text (`hardened:` and its indented lines), whose digest consent and
/// signatures bind.
pub fn manifest_text(dir: &Path) -> Result<String> {
    let src = fs::read_to_string(dir.join(SKILL_MD))
        .with_context(|| format!("reading {}/{SKILL_MD}", dir.display()))?;
    let Some(range) = manifest_range(&src)? else {
        bail!("SKILL.md has no `{HARDENED}` frontmatter: not a hardened skill");
    };
    Ok(src[range].to_string())
}

/// SKILL.md without its manifest: what `files` pins for SKILL.md.
pub fn without_manifest(src: &str) -> Result<String> {
    Ok(match manifest_range(src)? {
        Some(r) => [&src[..r.start], &src[r.end..]].concat(),
        None => src.to_string(),
    })
}

/// SKILL.md with `manifest` (the value of `hardened`) added as the last frontmatter key.
pub fn with_manifest(src: &str, manifest: &str) -> Result<String> {
    let (yaml, _) = split(src)?;
    let close = 4 + yaml.len() + usize::from(!yaml.is_empty());
    let block: String = manifest
        .lines()
        .map(|l| {
            if l.is_empty() {
                "\n".to_string()
            } else {
                format!("  {l}\n")
            }
        })
        .collect();
    Ok(format!(
        "{}{HARDENED}:\n{block}{}",
        &src[..close],
        &src[close..]
    ))
}

/// `sha256:<hex>` of the manifest's text.
pub fn manifest_digest(dir: &Path) -> Result<String> {
    Ok(digest(manifest_text(dir)?.as_bytes()))
}

/// The skill's manifest (the value of `hardened`, key order preserved).
pub fn manifest(dir: &Path) -> Result<Value> {
    let mut v = parse_manifest(&manifest_text(dir)?)?;
    Ok(v[HARDENED].take())
}

/// Parse manifest YAML: YAML 1.2, JSON-compatible subset only (no anchors, aliases, tags or
/// duplicate keys).
pub fn parse_manifest(src: &str) -> Result<Value> {
    if let Some((line, what)) = yaml_extras(src) {
        bail!("manifest line {line}: {what} are not allowed; write plain YAML");
    }
    if let Some((line, token)) = unquoted(src) {
        bail!("manifest line {line}: `{token}` must be a quoted string");
    }
    // Parsing into a YAML value rejects duplicate keys.
    let yaml: yaml_serde::Value =
        yaml_serde::from_str(src).context("the manifest is not valid YAML")?;
    let value = serde_json::to_value(yaml).context("the manifest is not plain data")?;
    if !value.is_object() {
        bail!("the manifest must be a mapping");
    }
    Ok(value)
}

/// First anchor, alias or tag: a node starting with `&`, `*` or `!` outside quotes and comments.
/// Inside plain scalars these characters are data (`ls *`, `$REPO_ROOT/**`).
fn yaml_extras(src: &str) -> Option<(usize, &'static str)> {
    for (n, line) in src.lines().enumerate() {
        let mut quote = None;
        for (i, c) in line.char_indices() {
            let before = line[..i].trim_end();
            let node_start = before.is_empty()
                || before.ends_with([':', '[', '{', ',', '?'])
                || before == "-"
                || before.ends_with(" -");
            match (quote, c) {
                (Some(q), c) if c == q => quote = None,
                (None, '\'' | '"') if node_start => quote = Some(c),
                (None, '#') if line[..i].ends_with(' ') || i == 0 => break,
                (None, '&' | '*' | '!') if node_start => {
                    let what = match c {
                        '&' => "anchors",
                        '*' => "aliases",
                        _ => "tags",
                    };
                    return Some((n + 1, what));
                }
                _ => {}
            }
        }
    }
    None
}

/// First scalar that is not a mapping key, a boolean, an integer or a quoted string (README
/// "Parsing": YAML 1.1 and 1.2 readers must agree).
fn unquoted(src: &str) -> Option<(usize, String)> {
    for (n, line) in src.lines().enumerate() {
        let b = line.as_bytes();
        let mut quote = None;
        let mut i = 0;
        while i < b.len() {
            let c = b[i];
            if let Some(q) = quote {
                if q == b'"' && c == b'\\' {
                    i += 1;
                } else if c == q {
                    quote = None;
                }
                i += 1;
                continue;
            }
            let before = line.get(..i).unwrap_or("").trim_end();
            let node_start = before.is_empty()
                || before.ends_with([':', '[', '{', ',', '?'])
                || before == "-"
                || before.ends_with(" -");
            match c {
                b'#' if i == 0 || b[i - 1] == b' ' => break,
                b' ' | b'\t' | b'[' | b'{' | b']' | b'}' | b',' => {}
                b'"' | b'\'' if node_start => quote = Some(c),
                b'-' if node_start && b.get(i + 1).is_none_or(|x| *x == b' ') => {}
                _ if node_start => {
                    let rest = line.get(i..).unwrap_or("");
                    let end = rest.find([',', ']', '}']).unwrap_or(rest.len());
                    let token = rest[..end].split(" #").next().unwrap_or("");
                    let key = token
                        .find(": ")
                        .or_else(|| token.trim_end().strip_suffix(':').map(str::len));
                    if let Some(colon) = key {
                        i += colon + 1;
                        continue;
                    }
                    let token = token.trim();
                    if !matches!(token, "true" | "false") && token.parse::<i64>().is_err() {
                        return Some((n + 1, token.to_string()));
                    }
                    i += end;
                    continue;
                }
                _ => {}
            }
            i += 1;
        }
    }
    None
}

/// Render frontmatter + body back into a SKILL.md.
pub fn render(frontmatter: &Value, body: &str) -> Result<String> {
    let yaml = yaml_serde::to_string(frontmatter)?;
    Ok(format!("---\n{yaml}---\n{body}"))
}

/// Every file of the skill except the signature, as sorted `/`-separated relative paths. Skips `.git`.
pub fn bundled_files(dir: &Path) -> Result<Vec<String>> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) -> Result<()> {
        for entry in fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
            let entry = entry?;
            let path = entry.path();
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                bail!("{}: symlinks are not allowed in a skill", path.display());
            }
            if kind.is_dir() {
                if entry.file_name() != ".git" {
                    walk(root, &path, out)?;
                }
                continue;
            }
            let rel = rel_path(root, &path);
            if rel != SIGNATURE {
                out.push(rel);
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out)?;
    out.sort();
    Ok(out)
}

fn rel_path(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .expect("walked path is under root")
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// `sha256:<hex>` of the given bytes.
#[must_use]
pub fn digest(bytes: &[u8]) -> String {
    use std::fmt::Write;
    Sha256::digest(bytes)
        .iter()
        .fold(String::from("sha256:"), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        })
}

/// Digest of every bundled file, keyed by relative path; SKILL.md without its manifest.
pub fn digests(dir: &Path) -> Result<BTreeMap<String, String>> {
    bundled_files(dir)?
        .into_iter()
        .map(|rel| {
            let mut bytes = fs::read(dir.join(&rel)).with_context(|| format!("reading {rel}"))?;
            if rel == SKILL_MD
                && let Ok(src) = std::str::from_utf8(&bytes)
            {
                bytes = without_manifest(src)?.into_bytes();
            }
            Ok((rel, digest(&bytes)))
        })
        .collect()
}

/// Reasons this skill contains executable code (scripts or binaries). Empty if it has none.
pub fn find_code(dir: &Path) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for rel in bundled_files(dir)? {
        let path: PathBuf = dir.join(&rel);
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let head = read_head(&path)?;
        let reason = if rel.starts_with("scripts/") {
            Some("lives in scripts/")
        } else if crate::policy::code_extensions().contains(&ext) {
            Some("has a code file extension")
        } else if head.starts_with(b"#!") {
            Some("starts with a shebang")
        } else if is_native_binary(&head) {
            Some(NATIVE)
        } else if is_executable(&path)? {
            Some("has the executable bit set")
        } else {
            None
        };
        if let Some(reason) = reason {
            out.push(format!("{rel} {reason}"));
        }
    }
    Ok(out)
}

fn read_head(path: &Path) -> Result<Vec<u8>> {
    use std::io::Read;
    let mut head = Vec::with_capacity(4);
    fs::File::open(path)?.take(4).read_to_end(&mut head)?;
    Ok(head)
}

fn is_native_binary(head: &[u8]) -> bool {
    head.starts_with(b"\x7fELF")
        || head.starts_with(b"MZ")
        || head.starts_with(b"\0asm")
        || [
            [0xfe, 0xed, 0xfa, 0xce],
            [0xfe, 0xed, 0xfa, 0xcf],
            [0xce, 0xfa, 0xed, 0xfe],
            [0xcf, 0xfa, 0xed, 0xfe],
            [0xca, 0xfe, 0xba, 0xbe],
        ]
        .iter()
        .any(|magic| head.starts_with(magic))
}

#[cfg(unix)]
fn is_executable(path: &Path) -> Result<bool> {
    use std::os::unix::fs::PermissionsExt;
    Ok(fs::metadata(path)?.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
#[expect(clippy::unnecessary_wraps)]
fn is_executable(_: &Path) -> Result<bool> {
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_and_render_round_trip() {
        let src = "---\nname: a\ndescription: b\n---\n# Body\n";
        let (yaml, body) = split(src).unwrap();
        assert_eq!(yaml, "name: a\ndescription: b");
        assert_eq!(body, "# Body\n");
        let fm = frontmatter(src).unwrap();
        assert_eq!(fm["name"], "a");
        assert_eq!(render(&fm, body).unwrap(), src);
        assert!(split("no frontmatter").is_err());
        assert!(split("---\nname: a\n").is_err());
    }

    #[test]
    fn the_manifest_is_the_last_frontmatter_key() {
        let plain = "---\nname: a\ndescription: b\n---\n# Body\n";
        let hardened =
            with_manifest(plain, "version: \"0.6.0\"\nfiles: { SKILL.md: \"x\" }\n").unwrap();
        assert_eq!(
            hardened,
            "---\nname: a\ndescription: b\nhardened:\n  version: \"0.6.0\"\n  files: { SKILL.md: \"x\" }\n---\n# Body\n"
        );
        let range = manifest_range(&hardened).unwrap().unwrap();
        assert!(hardened[range].starts_with("hardened:\n"));
        assert_eq!(without_manifest(&hardened).unwrap(), plain);
        assert_eq!(
            frontmatter(&hardened).unwrap()["hardened"]["version"],
            "0.6.0"
        );
        assert!(manifest_range("---\nhardened:\n  a: 1\nname: a\n---\n").is_err());
        assert_eq!(manifest_range(plain).unwrap(), None);
    }

    #[test]
    fn manifests_are_plain_yaml() {
        assert!(
            parse_manifest("c: { tools: [\"ls **\", 'mktemp *'] }\nr:\n  - \"$REPO_ROOT/**\"\n")
                .is_ok()
        );
        assert!(parse_manifest("a: { b: true, c: -3, \"d e\": \"x\\\"y\" } # z\n").is_ok());
        for unquoted in [
            "a: 1.0\n",
            "a: [x]\n",
            "a: { b: no }\n",
            "a: |\n  x\n",
            "a:\n  - null\n",
        ] {
            assert!(parse_manifest(unquoted).is_err(), "{unquoted}");
        }
        for bad in [
            "a: &x [1]\nb: *x\n",
            "a: 1\na: 2\n",
            "a: !!str 1\n",
            "a:\n  - *x\n",
        ] {
            assert!(parse_manifest(bad).is_err(), "{bad}");
        }
        assert!(parse_manifest("a: '&x' # *y\n").is_ok());
    }

    #[test]
    fn finds_code() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        fs::write(d.join(SKILL_MD), "---\nname: a\n---\n").unwrap();
        fs::write(d.join("notes.md"), "plain").unwrap();
        fs::create_dir(d.join("scripts")).unwrap();
        fs::write(d.join("scripts/run.md"), "x").unwrap();
        fs::write(d.join("tool.py"), "print()").unwrap();
        fs::write(d.join("run"), "#!/bin/sh\n").unwrap();
        fs::write(d.join("blob"), b"\x7fELF....").unwrap();
        let found = find_code(d).unwrap();
        assert_eq!(
            found,
            [
                "blob is a native executable",
                "run starts with a shebang",
                "scripts/run.md lives in scripts/",
                "tool.py has a code file extension",
            ]
        );
        assert_eq!(digests(d).unwrap()["notes.md"], digest(b"plain"));
    }
}
