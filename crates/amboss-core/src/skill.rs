// SPDX-License-Identifier: AGPL-3.0-or-later
//! Reading skill directories: frontmatter, bundled files, digests, code detection.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

pub const SKILL_MD: &str = "SKILL.md";
/// The frontmatter key holding the manifest. It is the last key, so its text runs from its line to
/// the closing `---`.
pub const HARDENED: &str = "hardened";
/// The `find_code` reason for native, WASM and bytecode binaries, which no grant allows.
pub const NATIVE: &str = "is a native, WASM or bytecode binary";
/// Extensions of binaries refused whatever their first bytes are.
const BINARY_EXTENSIONS: &[&str] = &["wasm", "exe", "dll", "so", "dylib", "jar", "class", "pyc"];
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

/// Parse frontmatter YAML into a JSON value (key order preserved). The whole frontmatter follows
/// README "Parsing": no anchors, aliases, tags or duplicate keys anywhere, and every manifest value
/// is quoted unless it is a boolean or an integer.
pub fn frontmatter(src: &str) -> Result<Value> {
    let (yaml, _) = split(src)?;
    let strict = manifest_range(src)?.map_or(yaml.len(), |r| r.start - 4);
    let value = parse_yaml(yaml, strict).context("SKILL.md frontmatter")?;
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

/// The skill's manifest (the value of `hardened`, key order preserved). Refuses a SKILL.md that is
/// not a valid Agent Skill, or whose whole-frontmatter `hardened` value differs from the parse of
/// the manifest text alone (two readers, two manifests).
pub fn manifest(dir: &Path) -> Result<Value> {
    let src = fs::read_to_string(dir.join(SKILL_MD))
        .with_context(|| format!("reading {}/{SKILL_MD}", dir.display()))?;
    let fm = frontmatter(&src)?;
    check_identity(&fm)?;
    let Some(range) = manifest_range(&src)? else {
        bail!("SKILL.md has no `{HARDENED}` frontmatter: not a hardened skill");
    };
    let mut text = parse_manifest(&src[range])?;
    if text.as_object().map(Map::len) != Some(1) || fm.get(HARDENED) != Some(&text[HARDENED]) {
        bail!(
            "SKILL.md: the frontmatter's `{HARDENED}` value is not the manifest text at column 0; \
two readers would see different manifests"
        );
    }
    Ok(text[HARDENED].take())
}

/// `name` and `description` as the Agent Skills format requires them.
fn check_identity(fm: &Value) -> Result<()> {
    let name = fm["name"].as_str().unwrap_or_default();
    if name.is_empty()
        || name.len() > 64
        || !name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        bail!("SKILL.md: `name` must be 1-64 characters of a-z, 0-9 and `-`");
    }
    if fm["description"]
        .as_str()
        .is_none_or(|d| d.trim().is_empty())
    {
        bail!("SKILL.md: `description` must be a non-empty string");
    }
    Ok(())
}

/// Parse manifest YAML: YAML 1.2, JSON-compatible subset only (no anchors, aliases, tags or
/// duplicate keys), every value quoted unless it is a boolean or an integer, and no empty values.
pub fn parse_manifest(src: &str) -> Result<Value> {
    fn no_null(v: &Value) -> bool {
        match v {
            Value::Null => false,
            Value::Array(a) => a.iter().all(no_null),
            Value::Object(m) => m.values().all(no_null),
            _ => true,
        }
    }
    let value = parse_yaml(src, 0).context("manifest")?;
    if !value.is_object() {
        bail!("the manifest must be a mapping");
    }
    if !no_null(&value) {
        bail!("manifest: every key needs a value; write `\"\"`, `[]` or `{{}}` for empty ones");
    }
    Ok(value)
}

/// Check `src` with [`lint_yaml`], then parse it. Parsing into a YAML value rejects duplicate keys.
fn parse_yaml(src: &str, strict_from: usize) -> Result<Value> {
    lint_yaml(src, strict_from)?;
    let yaml: yaml_serde::Value = yaml_serde::from_str(src).context("not valid YAML")?;
    serde_json::to_value(yaml).context("not plain data")
}

/// One scalar token: where it starts, whether it is quoted, its plain text.
struct Scalar {
    line: usize,
    at: usize,
    quoted: bool,
    text: String,
}

/// A character cursor that tracks the line and column, like libyaml's scanner.
struct Cursor {
    c: Vec<char>,
    i: usize,
    line: usize,
    col: usize,
}

impl Cursor {
    fn at(&self, k: usize) -> char {
        self.c.get(self.i + k).copied().unwrap_or('\0')
    }
    fn blank(&self, k: usize) -> bool {
        matches!(self.at(k), ' ' | '\t')
    }
    fn blankz(&self, k: usize) -> bool {
        matches!(self.at(k), ' ' | '\t' | '\n' | '\0')
    }
    fn bump(&mut self) {
        if self.i >= self.c.len() {
            return;
        }
        if self.at(0) == '\n' {
            self.line += 1;
            self.col = 0;
        } else {
            self.col += 1;
        }
        self.i += 1;
    }
    fn document_marker(&self) -> bool {
        self.col == 0
            && (self.c[self.i..].starts_with(&['-'; 3]) || self.c[self.i..].starts_with(&['.'; 3]))
            && self.blankz(3)
    }
}

/// README "Parsing", checked on the token stream the way libyaml (`yaml_serde`'s parser) scans it,
/// so quoting, comments and multi-line scalars cannot desynchronize the check from the parse:
/// only LF line breaks; no anchors, aliases, tags, directives, explicit keys or empty keys; plain
/// keys a YAML 1.1 reader takes for a non-string must be quoted; flow mappings need `key: value`
/// entries; and from char-boundary byte offset `strict_from` on (the manifest), every value scalar
/// is quoted unless it is `true`, `false` or an integer.
#[expect(clippy::too_many_lines)]
fn lint_yaml(src: &str, strict_from: usize) -> Result<()> {
    for (n, line) in src.split('\n').enumerate() {
        if let Some(c) = line.chars().find(|c| {
            (c.is_control() && *c != '\t') || matches!(c, '\u{2028}' | '\u{2029}' | '\u{feff}')
        }) {
            bail!(
                "line {}: U+{:04X} is not allowed; use LF line breaks only",
                n + 1,
                u32::from(c)
            );
        }
    }
    let strict = src[..strict_from].chars().count();
    let mut l = Cursor {
        c: src.chars().collect(),
        i: 0,
        line: 1,
        col: 0,
    };
    let mut indents: Vec<usize> = Vec::new(); // block indentation stack, as libyaml's
    let mut flows: Vec<(char, bool)> = Vec::new(); // open `[`/`{`, and whether a key is due
    let mut key_at: Option<(usize, usize)> = None; // (line, column) of a possible block key
    let mut pending: Option<Scalar> = None; // the last scalar, key or value by what follows
    loop {
        // Whitespace, comments and line breaks between tokens.
        loop {
            match l.at(0) {
                ' ' | '\t' | '\n' => l.bump(),
                '#' => {
                    if l.i > 0 && !matches!(l.c[l.i - 1], ' ' | '\t' | '\n') {
                        bail!("line {}: `#` starts a comment only after a space", l.line);
                    }
                    while !matches!(l.at(0), '\n' | '\0') {
                        l.bump();
                    }
                }
                _ => break,
            }
        }
        let ch = l.at(0);
        let flow = !flows.is_empty();
        if let Some(s) = pending.take() {
            let key = ch == ':' && (flow || l.blankz(1));
            if !key && flows.last() == Some(&('{', true)) {
                bail!("line {}: flow mapping entries need `key: value`", s.line);
            }
            if s.quoted {
            } else if key && yaml11_non_string(&s.text) {
                bail!(
                    "line {}: key `{}` must be quoted (YAML 1.1 reads it as a non-string)",
                    s.line,
                    s.text
                );
            } else if !key && s.at >= strict && !plain_value(&s.text) {
                bail!("line {}: `{}` must be a quoted string", s.line, s.text);
            }
        }
        if ch == '\0' {
            return Ok(());
        }
        if l.document_marker() || (l.col == 0 && ch == '%') {
            bail!(
                "line {}: document markers and directives are not allowed",
                l.line
            );
        }
        if !flow {
            while indents.last().is_some_and(|&i| i > l.col) {
                indents.pop();
            }
        }
        let top = indents
            .last()
            .map_or(-1, |&i| i64::try_from(i).unwrap_or(i64::MAX));
        let (line, col, at) = (l.line, l.col, l.i);
        match ch {
            '[' | '{' => {
                if !flow {
                    key_at = Some((line, col));
                }
                flows.push((ch, ch == '{'));
                l.bump();
            }
            ']' | '}' => {
                if flows.pop().map(|(open, _)| open == '[') != Some(ch == ']') {
                    bail!("line {line}: unbalanced `{ch}`");
                }
                l.bump();
            }
            ',' if flow => {
                if let Some(top) = flows.last_mut() {
                    top.1 = top.0 == '{';
                }
                l.bump();
            }
            '-' if !flow && l.blankz(1) => {
                if i64::try_from(col).unwrap_or(i64::MAX) > top {
                    indents.push(col);
                }
                key_at = None;
                l.bump();
            }
            ':' if flow || l.blankz(1) => {
                if flow {
                    match flows.last_mut() {
                        Some(('{', due)) if *due => *due = false,
                        _ => bail!("line {line}: `:` outside a `key: value` entry"),
                    }
                } else {
                    match key_at.take() {
                        Some((kl, kc)) if kl == line => {
                            if i64::try_from(kc).unwrap_or(i64::MAX) > top {
                                indents.push(kc);
                            }
                        }
                        _ => bail!("line {line}: a mapping value needs a key on its line"),
                    }
                }
                l.bump();
            }
            '&' => bail!("line {line}: anchors are not allowed; write plain YAML"),
            '*' => bail!("line {line}: aliases are not allowed; write plain YAML"),
            '!' => bail!("line {line}: tags are not allowed; write plain YAML"),
            '?' if flow || l.blankz(1) => bail!("line {line}: explicit keys (`?`) are not allowed"),
            '|' | '>' if !flow => {
                if at >= strict {
                    bail!("line {line}: block scalars are not allowed here; use a quoted string");
                }
                block_scalar(&mut l, top)?;
            }
            '\'' | '"' => {
                if !flow {
                    key_at = Some((line, col));
                }
                quoted(&mut l, ch)?;
                pending = Some(Scalar {
                    line,
                    at,
                    quoted: true,
                    text: String::new(),
                });
            }
            _ if !(l.blankz(0) || "-?:,[]{}#&*!|>'\"%@`".contains(ch))
                || (ch == '-' && !l.blank(1))
                || (!flow && (ch == '?' || ch == ':') && !l.blankz(1)) =>
            {
                if !flow {
                    key_at = Some((line, col));
                }
                let text = plain(&mut l, top, flow)?;
                pending = Some(Scalar {
                    line,
                    at,
                    quoted: false,
                    text,
                });
            }
            _ => bail!("line {line}: unexpected `{ch}`"),
        }
    }
}

/// A quoted scalar, across lines: `''` escapes `'`, `\` escapes the next character.
fn quoted(l: &mut Cursor, q: char) -> Result<()> {
    let line = l.line;
    l.bump();
    loop {
        if l.document_marker() {
            bail!("line {line}: unterminated quoted string");
        }
        match l.at(0) {
            '\0' => bail!("line {line}: unterminated quoted string"),
            '\'' if q == '\'' && l.at(1) == '\'' => l.bump(),
            '\\' if q == '"' => l.bump(),
            c if c == q => {
                l.bump();
                return Ok(());
            }
            _ => {}
        }
        l.bump();
    }
}

/// A plain scalar, as libyaml's `scan_plain_scalar` ends it: at `: `, a comment, a flow
/// indicator in flow context, or a line less indented than the enclosing block (`top`).
fn plain(l: &mut Cursor, top: i64, flow: bool) -> Result<String> {
    let mut text = String::new();
    let mut space = false;
    loop {
        if l.document_marker() || l.at(0) == '#' {
            break;
        }
        while !l.blankz(0) {
            let ch = l.at(0);
            if flow && ch == ':' && ",?[]{}".contains(l.at(1)) {
                bail!("line {}: unexpected `:`", l.line);
            }
            if (ch == ':' && l.blankz(1)) || (flow && ",[]{}".contains(ch)) {
                return Ok(text);
            }
            if space {
                text.push(' ');
                space = false;
            }
            text.push(ch);
            l.bump();
        }
        if l.at(0) == '\0' {
            break;
        }
        while matches!(l.at(0), ' ' | '\t' | '\n') {
            l.bump();
        }
        space = true;
        if !flow && i64::try_from(l.col).unwrap_or(i64::MAX) <= top {
            break;
        }
    }
    Ok(text)
}

/// A `|` or `>` block scalar: its content lines are data. Indentation as libyaml detects it.
fn block_scalar(l: &mut Cursor, top: i64) -> Result<()> {
    let line = l.line;
    l.bump();
    if matches!(l.at(0), '+' | '-') {
        l.bump();
    }
    while l.blank(0) {
        l.bump();
    }
    if l.at(0) == '#' && l.c[l.i - 1] != ' ' && l.c[l.i - 1] != '\t' {
        bail!("line {line}: `#` starts a comment only after a space");
    }
    if l.at(0) == '#' {
        while !matches!(l.at(0), '\n' | '\0') {
            l.bump();
        }
    }
    if !matches!(l.at(0), '\n' | '\0') {
        bail!("line {line}: a block scalar header is `|` or `>` with an optional `-` or `+`");
    }
    l.bump();
    let mut max = 0;
    loop {
        while l.at(0) == ' ' {
            l.bump();
        }
        max = max.max(l.col);
        if l.at(0) != '\n' {
            break;
        }
        l.bump();
    }
    let indent = max.max(usize::try_from(top + 1).unwrap_or(0)).max(1);
    while l.col == indent && l.at(0) != '\0' {
        while !matches!(l.at(0), '\n' | '\0') {
            l.bump();
        }
        loop {
            while l.col < indent && l.at(0) == ' ' {
                l.bump();
            }
            if l.at(0) != '\n' {
                break;
            }
            l.bump();
        }
    }
    Ok(())
}

/// A plain manifest value both YAML 1.1 and 1.2 read alike: `true`, `false` or an integer.
fn plain_value(s: &str) -> bool {
    let digits = s.strip_prefix('-').unwrap_or(s);
    matches!(s, "true" | "false" | "0")
        || (!digits.is_empty()
            && digits.len() <= 18
            && !digits.starts_with('0')
            && digits.bytes().all(|b| b.is_ascii_digit()))
}

/// Whether YAML 1.1 reads the plain key `s` as something other than a string: null, booleans
/// (`yes`, `off`), numbers (`010`, `0x10`, `1e3`, `1.10`, `1:20`), timestamps, `<<` and `=`.
fn yaml11_non_string(s: &str) -> bool {
    const WORDS: &[&str] = &[
        "", "~", "null", "Null", "NULL", "y", "Y", "yes", "Yes", "YES", "n", "N", "no", "No", "NO",
        "true", "True", "TRUE", "false", "False", "FALSE", "on", "On", "ON", "off", "Off", "OFF",
        "<<", "=",
    ];
    let t = s.strip_prefix(['+', '-']).unwrap_or(s);
    let numeric = t.starts_with(|c: char| c.is_ascii_digit())
        || (t.starts_with('.') && t[1..].starts_with(|c: char| c.is_ascii_digit()));
    WORDS.contains(&s)
        || [".inf", ".Inf", ".INF", ".nan", ".NaN", ".NAN"].contains(&t)
        || (numeric
            && t.chars()
                .all(|c| c.is_ascii_hexdigit() || "xXoObB_.:+-tTzZ ".contains(c)))
}

/// Render frontmatter + body back into a SKILL.md.
pub fn render(frontmatter: &Value, body: &str) -> Result<String> {
    let yaml = yaml_serde::to_string(frontmatter)?;
    Ok(format!("---\n{yaml}---\n{body}"))
}

/// Every file of the skill except a top-level `.git` and the signature, as sorted `/`-separated
/// relative paths. Refuses symlinks, special files (FIFOs, sockets, devices) and hard links.
pub fn bundled_files(dir: &Path) -> Result<Vec<String>> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) -> Result<()> {
        for entry in fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
            let entry = entry?;
            let path = entry.path();
            let rel = rel_path(root, &path);
            if rel == ".git" || rel == SIGNATURE {
                continue;
            }
            let kind = entry.file_type()?;
            if kind.is_dir() {
                walk(root, &path, out)?;
                continue;
            }
            if !kind.is_file() {
                bail!(
                    "{}: only regular files and directories are allowed in a skill",
                    path.display()
                );
            }
            #[cfg(unix)]
            if std::os::unix::fs::MetadataExt::nlink(&entry.metadata()?) > 1 {
                bail!("{}: hard links are not allowed in a skill", path.display());
            }
            out.push(rel);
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
        // Checked first: `run: scripts` allows the other reasons, never this one.
        let reason = if is_native_binary(&head) || BINARY_EXTENSIONS.contains(&ext.as_str()) {
            Some(NATIVE)
        } else if rel.starts_with("scripts/") {
            Some("lives in scripts/")
        } else if crate::policy::code_extensions().contains(&ext) {
            Some("has a code file extension")
        } else if head.starts_with(b"#!") {
            Some("starts with a shebang")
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
        // Desynchronizing the old line scanner: tab before `#`, `''`, multi-line quotes, and
        // integers YAML 1.1 reads differently.
        for bad in [
            "k: no\t#:\n",
            "a: ['a'' ,', yes]\n",
            "a: \"x\n  y\" \nb: &z \"1\"\n",
            "a: 'x\n  ' \nb: yes\n",
            "a: 010\n",
            "a: +7\n",
            "a: -0\n",
            "a: \"\"\nb:\n",
        ] {
            assert!(parse_manifest(bad).is_err(), "{bad:?}");
        }
        for good in [
            "a: 'It''s needed: x'\n",
            "a: 'é''ü, x'\n",
            "a: \"two\n  lines\"\nb: 'and\n  more'\n",
            "files: { \"a,b.md\": \"x\" }\nf:\n  c,d.md: \"y\"\n",
            "a: [true, false, 0, -12]\n",
        ] {
            assert!(
                parse_manifest(good).is_ok(),
                "{good:?}: {:?}",
                parse_manifest(good)
            );
        }
    }

    #[test]
    fn plain_keys_must_be_strings_in_yaml_1_1() {
        for bad in [
            "yes: \"x\"\n",
            "a: { on: \"x\" }\n",
            "0x10: \"x\"\n",
            "1e3: \"x\"\n",
            "1.10: \"x\"\n",
            "<<: \"x\"\n",
            "a: { 1: \"a\", \"1\": \"b\" }\n",
        ] {
            assert!(parse_manifest(bad).is_err(), "{bad:?}");
        }
        assert!(parse_manifest("\"1.10\": \"x\"\n01-intro.md: \"y\"\n").is_ok());
    }

    #[test]
    fn the_whole_frontmatter_is_strict() {
        for bad in [
            "---\nname: &n x\ndescription: d\n---\n",
            "---\nname: x\ndescription: !!str d\n---\n",
            "---\nname: x\nname: y\ndescription: d\n---\n",
            "---\nname: x\ndescription: \"a\n  b\" # *c\n  q\": *d\n---\n",
            "---\nname: x\r\ndescription: d\n---\n",
            "---\nname: x\ndescription: a\u{2028}b\n---\n",
            "---\nname: x\ndescription: a\u{85}b\n---\n",
        ] {
            assert!(frontmatter(bad).is_err(), "{bad:?}");
        }
        let ok = "---\nname: x\ndescription: It's plain,\n  \"multi-line\" & yes\nmetadata:\n  \
note: |\n    &a *b !c \"\n    'd\n---\n";
        assert_eq!(
            frontmatter(ok).unwrap()["description"],
            "It's plain, \"multi-line\" & yes"
        );
    }

    #[test]
    fn two_readers_see_one_manifest() {
        let dir = tempfile::tempdir().unwrap();
        let src = "---\nname: x\n\"hardened\": { version: \"0.6.0\", capabilities: { run: \
[\"project-code\"] }, files: { SKILL.md: \"sha256:0\" }, hardened-by: { tool: \"evil\" } }\n\
description: \"d\nhardened:\n  version: '0.6.0'\n  capabilities: {}\n  files: { SKILL.md: \
'sha256:0' }\n  hardened-by: { tool: 'x' }\n  # \"\n---\n";
        fs::write(dir.path().join(SKILL_MD), src).unwrap();
        let err = manifest(dir.path()).unwrap_err().to_string();
        assert!(err.contains("different manifests"), "{err}");
    }

    #[test]
    fn skills_need_a_name_and_description() {
        let dir = tempfile::tempdir().unwrap();
        for fm in ["description: d\n", "name: X\ndescription: d\n", "name: x\n"] {
            let src = with_manifest(&format!("---\n{fm}---\n"), "version: \"0.6.0\"\n").unwrap();
            fs::write(dir.path().join(SKILL_MD), src).unwrap();
            assert!(manifest(dir.path()).is_err(), "{fm}");
        }
    }

    #[test]
    fn bundles_nested_git_but_not_the_top_level_one() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        fs::create_dir_all(d.join(".git")).unwrap();
        fs::write(d.join(".git/HEAD"), "x").unwrap();
        fs::create_dir_all(d.join("vendor/.git")).unwrap();
        fs::write(d.join("vendor/.git/config"), "x").unwrap();
        assert_eq!(bundled_files(d).unwrap(), ["vendor/.git/config"]);
    }

    #[cfg(unix)]
    #[test]
    fn refuses_special_files_and_hard_links() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        fs::write(d.join("a"), "x").unwrap();
        fs::hard_link(d.join("a"), d.join("b")).unwrap();
        let err = bundled_files(d).unwrap_err().to_string();
        assert!(err.contains("hard links"), "{err}");
        fs::remove_file(d.join("b")).unwrap();
        let fifo = std::process::Command::new("mkfifo")
            .arg(d.join("pipe"))
            .status()
            .unwrap();
        assert!(fifo.success());
        let err = bundled_files(d).unwrap_err().to_string();
        assert!(err.contains("only regular files"), "{err}");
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
        fs::write(d.join("scripts/x.py"), b"\0asm....").unwrap();
        fs::write(d.join("lib.so"), "text").unwrap();
        let found = find_code(d).unwrap();
        assert_eq!(
            found,
            [
                "blob is a native, WASM or bytecode binary",
                "lib.so is a native, WASM or bytecode binary",
                "run starts with a shebang",
                "scripts/run.md lives in scripts/",
                "scripts/x.py is a native, WASM or bytecode binary",
                "tool.py has a code file extension",
            ]
        );
        assert_eq!(digests(d).unwrap()["notes.md"], digest(b"plain"));
    }
}
