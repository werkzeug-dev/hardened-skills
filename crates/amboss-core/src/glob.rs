// SPDX-License-Identifier: AGPL-3.0-or-later
//! Contract globs on `/`-separated paths: `*` within one segment, `**` across zero or more segments.

/// Whether `path` matches `pattern` (both relative, or both starting with the same placeholder).
#[must_use]
pub fn matches(pattern: &str, path: &str) -> bool {
    let pat: Vec<&str> = pattern.split('/').filter(|s| !s.is_empty()).collect();
    let segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    match_segments(&pat, &segs, false)
}

/// Whether every path `new` matches is also matched by `old` (consent: a recorded grant covers a
/// new one). Sound, not complete: `new` is covered if it equals `old`, has no `*` and matches
/// `old`, or lies under `old`'s literal `<prefix>/**`.
#[must_use]
pub fn covers(old: &str, new: &str) -> bool {
    if old == new || (!new.contains('*') && matches(old, new)) {
        return true;
    }
    old.strip_suffix("/**").is_some_and(|prefix| {
        !prefix.contains('*')
            && new
                .strip_prefix(prefix)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    })
}

/// Like [`matches`], ignoring ASCII case (forbidden targets, review lists).
#[must_use]
pub fn matches_nocase(pattern: &str, path: &str) -> bool {
    let pat: Vec<&str> = pattern.split('/').filter(|s| !s.is_empty()).collect();
    let segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    match_segments(&pat, &segs, true)
}

/// Whether one segment matches one segment pattern (`*` only).
#[must_use]
pub fn segment(pattern: &str, seg: &str, nocase: bool) -> bool {
    match_segment(pattern.as_bytes(), seg.as_bytes(), nocase)
}

fn match_segments(pat: &[&str], segs: &[&str], nocase: bool) -> bool {
    match pat.split_first() {
        None => segs.is_empty(),
        Some((&"**", rest)) => (0..=segs.len()).any(|i| match_segments(rest, &segs[i..], nocase)),
        Some((p, rest)) => segs.split_first().is_some_and(|(s, tail)| {
            match_segment(p.as_bytes(), s.as_bytes(), nocase) && match_segments(rest, tail, nocase)
        }),
    }
}

fn match_segment(p: &[u8], s: &[u8], nocase: bool) -> bool {
    match p.split_first() {
        None => s.is_empty(),
        Some((b'*', rest)) => (0..=s.len()).any(|i| match_segment(rest, &s[i..], nocase)),
        Some((c, rest)) => s.split_first().is_some_and(|(d, tail)| {
            (c == d || (nocase && c.eq_ignore_ascii_case(d))) && match_segment(rest, tail, nocase)
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_globs() {
        assert!(matches("**", "a/b/c"));
        assert!(matches("**/GLOSSARY.md", "GLOSSARY.md"));
        assert!(matches("**/GLOSSARY.md", "docs/x/GLOSSARY.md"));
        assert!(matches("docs/adr/**", "docs/adr/0001-x.md"));
        assert!(matches("docs/**", "docs"));
        assert!(!matches("docs/adr/**", "docs/other.md"));
        assert!(matches(".lintstagedrc*", ".lintstagedrc.json"));
        assert!(!matches("*.md", "docs/a.md"));
        assert!(matches_nocase(".env*", ".ENV"));
        assert!(!matches(".env*", ".ENV"));
    }

    #[test]
    fn coverage() {
        assert!(covers("$REPO_ROOT/docs/**", "$REPO_ROOT/docs/adr/**"));
        assert!(covers("$REPO_ROOT/docs/**", "$REPO_ROOT/docs/*.md"));
        assert!(covers("docs/*", "docs/a.md"));
        assert!(!covers("$REPO_ROOT/*", "$REPO_ROOT/**"));
        assert!(!covers("docs/*", "docs/**"));
        assert!(!covers("*/SKILL.md", "**/SKILL.md"));
        assert!(!covers("$REPO_ROOT/docs/**", "$REPO_ROOT/docsx/**"));
    }
}
