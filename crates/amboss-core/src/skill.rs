// SPDX-License-Identifier: AGPL-3.0-or-later
//! Reading skill directories: frontmatter, bundled files, digests, code detection.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde_json::Value;
use sha2::{Digest, Sha256};

pub const SKILL_MD: &str = "SKILL.md";
/// The manifest next to SKILL.md; everything else in the directory is pinned by it.
pub const HARDENED_YAML: &str = "hardened.yaml";
/// Optional detached signature over the manifest (a Sigstore bundle). Not pinned.
pub const SIGNATURE: &str = "hardened.yaml.sigstore.json";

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

/// Parse the skill's `hardened.yaml` (key order preserved).
pub fn manifest(dir: &Path) -> Result<Value> {
    let path = dir.join(HARDENED_YAML);
    parse_manifest(
        &fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?,
    )
}

/// Parse `hardened.yaml` contents: YAML 1.2, JSON-compatible subset only (no anchors, aliases,
/// tags or duplicate keys).
pub fn parse_manifest(src: &str) -> Result<Value> {
    if let Some((line, what)) = yaml_extras(src) {
        bail!("hardened.yaml:{line}: {what} are not allowed; write plain YAML");
    }
    // Parsing into a YAML value rejects duplicate keys.
    let yaml: yaml_serde::Value =
        yaml_serde::from_str(src).context("hardened.yaml is not valid YAML")?;
    let value = serde_json::to_value(yaml).context("hardened.yaml is not plain data")?;
    if !value.is_object() {
        bail!("hardened.yaml must be a mapping");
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

/// Render frontmatter + body back into a SKILL.md.
pub fn render(frontmatter: &Value, body: &str) -> Result<String> {
    let yaml = yaml_serde::to_string(frontmatter)?;
    Ok(format!("---\n{yaml}---\n{body}"))
}

/// Every file of the skill except hardened.yaml and its signature, as sorted `/`-separated relative paths. Skips `.git`.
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
            if rel != HARDENED_YAML && rel != SIGNATURE {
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

/// Digest of every bundled file, keyed by relative path.
pub fn digests(dir: &Path) -> Result<BTreeMap<String, String>> {
    bundled_files(dir)?
        .into_iter()
        .map(|rel| {
            let bytes = fs::read(dir.join(&rel)).with_context(|| format!("reading {rel}"))?;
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
            Some("is a native executable")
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
    fn manifests_are_plain_yaml() {
        assert!(parse_manifest("c: { commands: [ls **, mktemp *] }\nr: [$REPO_ROOT/**]\n").is_ok());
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
