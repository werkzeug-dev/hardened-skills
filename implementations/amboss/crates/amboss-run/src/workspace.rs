// SPDX-License-Identifier: Apache-2.0
//! The skill's view of the project: a copy-on-write clone that holds only what it may read,
//! and the changes it made, found by comparing the clone with the original afterwards.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use amboss_core::{glob, policy};
use anyhow::{Context, Result, bail};
use serde_json::Value;

/// Files `run: install` may change: manifests, lockfiles, dependency directories.
pub const INSTALL_GLOBS: &[&str] = &[
    "**/package.json",
    "**/package-lock.json",
    "**/npm-shrinkwrap.json",
    "**/pnpm-lock.yaml",
    "**/yarn.lock",
    "**/bun.lock",
    "**/bun.lockb",
    "**/node_modules/**",
    "**/Cargo.toml",
    "**/Cargo.lock",
    "**/pyproject.toml",
    "**/uv.lock",
    "**/poetry.lock",
    "**/requirements*.txt",
    "**/go.mod",
    "**/go.sum",
];

/// Where placeholders point on this machine.
#[derive(Debug)]
pub struct Roots {
    pub home: PathBuf,
    pub work_dir: PathBuf,
    pub repo_root: Option<PathBuf>,
    /// `$TEMP_DIR`: a private (0700) directory for hardened skills in the OS temp directory.
    pub temp: PathBuf,
    /// This skill's persistent directory (`$SKILL_STATE`), created on first use.
    pub skill_state: PathBuf,
    /// `$OUTPUT_DIR`, relative to the project: `output/<name>` (README "Paths": the default; amboss
    /// does not let the user pick another yet).
    pub output: String,
}

impl Roots {
    /// Placeholders for a user working in `work_dir`.
    pub fn detect(work_dir: &Path) -> Result<Self> {
        let home = PathBuf::from(std::env::var_os("HOME").context("HOME is not set")?);
        let work_dir = work_dir.canonicalize()?;
        let repo_root = repo_root(&work_dir);
        Ok(Self {
            home: home.canonicalize()?,
            work_dir,
            repo_root,
            temp: private_temp(&std::env::temp_dir().canonicalize()?.join("hardened-skills"))?,
            skill_state: PathBuf::new(),
            output: "output/skill".into(),
        })
    }

    /// The directory that gets cloned: the repository, or the working directory outside one.
    #[must_use]
    pub fn project(&self) -> &Path {
        self.repo_root.as_deref().unwrap_or(&self.work_dir)
    }
}

/// `dir`, created with mode 0700 if missing; refused if it is not a directory of ours.
fn private_temp(dir: &Path) -> Result<PathBuf> {
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
    if let Err(e) = fs::DirBuilder::new().mode(0o700).create(dir)
        && e.kind() != std::io::ErrorKind::AlreadyExists
    {
        return Err(e).with_context(|| format!("creating {}", dir.display()));
    }
    let meta = fs::symlink_metadata(dir)?;
    let uid = fs::metadata(std::env::var_os("HOME").context("HOME is not set")?)?.uid();
    if !meta.is_dir() || meta.uid() != uid {
        bail!(
            "{} is not a directory you own; refusing it as $TEMP_DIR",
            dir.display()
        );
    }
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    Ok(dir.to_path_buf())
}

fn repo_root(dir: &Path) -> Option<PathBuf> {
    [
        ("git", &["rev-parse", "--show-toplevel"][..]),
        ("jj", &["root"][..]),
    ]
    .iter()
    .find_map(|(tool, args)| {
        let out = Command::new(tool)
            .args(*args)
            .current_dir(dir)
            .output()
            .ok()?;
        let path = String::from_utf8(out.stdout).ok()?;
        (out.status.success() && !path.trim().is_empty())
            .then(|| PathBuf::from(path.trim()).canonicalize().ok())
            .flatten()
    })
}

/// The skill's capabilities with placeholders resolved.
#[derive(Debug)]
pub struct Grants {
    pub caps: Value,
    /// Patterns relative to the project root.
    pub read: Vec<String>,
    pub write: Vec<String>,
    /// Absolute paths under the home directory, read in place.
    pub home_read: Vec<PathBuf>,
    /// `$SKILL_STATE` is readable / writable (in place, not reviewed).
    pub state_read: bool,
    pub state_write: bool,
    /// File-name patterns directly in `$TEMP_DIR`: copied in when listed, copied back when written.
    pub temp_read: Vec<String>,
    pub temp_write: Vec<String>,
    /// `$OUTPUT_DIR` relative to the project, when granted: new files only.
    pub output: Option<String>,
}

impl Grants {
    pub fn resolve(caps: &Value, roots: &Roots) -> Result<Self> {
        let work_rel = roots
            .work_dir
            .strip_prefix(roots.project())
            .unwrap_or(Path::new(""))
            .to_string_lossy()
            .into_owned();
        let mut grants = Self {
            caps: caps.clone(),
            read: Vec::new(),
            write: Vec::new(),
            home_read: Vec::new(),
            state_read: false,
            state_write: false,
            temp_read: Vec::new(),
            temp_write: Vec::new(),
            output: None,
        };
        for (field, write) in [("read", false), ("write", true)] {
            for path in caps[field].as_array().into_iter().flatten() {
                let path = path.as_str().unwrap_or("");
                let (root, rest) = path.split_once('/').unwrap_or((path, ""));
                let rel = match root {
                    "$REPO_ROOT" | "$WORK_DIR" => {
                        let base = if root == "$REPO_ROOT" {
                            roots.repo_root.as_deref().with_context(|| {
                                format!(
                                    "the skill needs a repository ($REPO_ROOT), but {} is not in one",
                                    roots.work_dir.display()
                                )
                            })?
                        } else {
                            &roots.work_dir
                        };
                        if base == Path::new("/") || roots.home.starts_with(base) {
                            bail!(
                                "{root} is {}, which is or contains your home directory; run the \
skill from inside a project",
                                base.display()
                            );
                        }
                        check_symlinks(base, rest, roots)?;
                        if root == "$REPO_ROOT" {
                            rest.to_string()
                        } else {
                            [work_rel.as_str(), rest]
                                .iter()
                                .filter(|s| !s.is_empty())
                                .copied()
                                .collect::<Vec<_>>()
                                .join("/")
                        }
                    }
                    "$USER_HOME" => {
                        // Globs stop at the last literal directory; the sandbox grants that subtree
                        // (forbidden targets inside stay hidden).
                        let literal: Vec<&str> =
                            rest.split('/').take_while(|s| !s.contains('*')).collect();
                        grants.home_read.push(roots.home.join(literal.join("/")));
                        continue;
                    }
                    "$SKILL_STATE" => {
                        grants.state_read = true;
                        grants.state_write |= write;
                        continue;
                    }
                    "$TEMP_DIR" => {
                        if write {
                            grants.temp_write.push(rest.to_string());
                        } else {
                            grants.temp_read.push(rest.to_string());
                        }
                        continue;
                    }
                    "$OUTPUT_DIR" => {
                        grants.output = Some(roots.output.clone());
                        [roots.output.as_str(), rest]
                            .iter()
                            .filter(|s| !s.is_empty())
                            .copied()
                            .collect::<Vec<_>>()
                            .join("/")
                    }
                    other => bail!("unknown placeholder {other}"),
                };
                let rel = if rel.is_empty() { "**".into() } else { rel };
                if write {
                    grants.write.push(rel);
                } else {
                    grants.read.push(rel);
                }
            }
        }
        Ok(grants)
    }

    #[must_use]
    pub fn has(&self, field: &str, value: &str) -> bool {
        policy::has(&self.caps, field, value)
    }

    /// Whether `rel` lies in `$OUTPUT_DIR`, where only new files may be written. Case-insensitive,
    /// like [`Self::writes`] and the filesystem.
    #[must_use]
    pub fn in_output(&self, rel: &str) -> bool {
        let rel = rel.to_ascii_lowercase();
        self.output.as_deref().is_some_and(|o| {
            let o = o.to_ascii_lowercase();
            rel == o || rel.starts_with(&format!("{o}/"))
        })
    }

    /// `git` values that need the repository's git directory in the clone.
    #[must_use]
    pub fn uses_git(&self) -> bool {
        self.caps["git"].as_array().is_some_and(|v| !v.is_empty())
    }

    /// Whether `rel` is under a `write` path. Case-insensitive, like the filesystem.
    #[must_use]
    pub fn writes(&self, rel: &str) -> bool {
        self.write.iter().any(|p| glob::matches_nocase(p, rel))
    }

    /// Whether the skill may read `rel` (relative to the project).
    #[must_use]
    pub fn sees(&self, rel: &str) -> bool {
        self.sees_everything() || self.visible(rel)
    }

    fn visible(&self, rel: &str) -> bool {
        self.read
            .iter()
            .chain(&self.write)
            .any(|p| glob::matches_nocase(p, rel))
            || (self.has("run", "install") && INSTALL_GLOBS.iter().any(|p| glob::matches(p, rel)))
    }

    fn sees_everything(&self) -> bool {
        self.read.iter().chain(&self.write).any(|p| p == "**")
    }
}

/// Refuse a grant whose literal part resolves, through symlinks, outside its root or into a
/// forbidden target (`$REPO_ROOT/link/**` with `link -> ~/.ssh`).
fn check_symlinks(base: &Path, rest: &str, roots: &Roots) -> Result<()> {
    let literal: Vec<&str> = rest
        .split('/')
        .filter(|s| !s.is_empty())
        .take_while(|s| !s.contains('*'))
        .collect();
    let Ok(resolved) = base.join(literal.join("/")).canonicalize() else {
        return Ok(()); // does not exist yet
    };
    let into_home = resolved
        .strip_prefix(&roots.home)
        .is_ok_and(|r| policy::forbidden(&r.to_string_lossy(), true));
    if !resolved.starts_with(base) || into_home {
        bail!(
            "{}/{rest} resolves to {}, outside the project; refusing the grant",
            base.display(),
            resolved.display()
        );
    }
    Ok(())
}

/// The clone the skill runs in.
#[derive(Debug)]
pub struct Workspace {
    /// The user's project, never touched until apply.
    pub origin: PathBuf,
    /// The clone.
    pub root: PathBuf,
    /// Working directory inside the clone (mirrors `$WORK_DIR`).
    pub cwd: PathBuf,
    /// Files visible to the skill at start, relative to `root`.
    pub baseline: BTreeMap<String, Fingerprint>,
    /// Whether the clone carries the git directory.
    pub git: bool,
    /// Files and directories removed from the clone (secrets, outside `read`).
    pub hidden: usize,
}

/// Clone the project into `dest` (copy-on-write on APFS) and remove what the skill may not see.
pub fn prepare(roots: &Roots, grants: &Grants, dest: &Path) -> Result<Workspace> {
    let origin = roots.project().to_path_buf();
    if grants.uses_git() && origin.join(".git").is_file() {
        bail!(
            "{} is a linked git worktree; its git directory lives outside the project, so `git` \
capabilities cannot be confined. Run the skill from the main worktree.",
            origin.display()
        );
    }
    let status = Command::new("cp")
        .args(["-c", "-R", "-p"])
        .arg(&origin)
        .arg(dest)
        .status()
        .context("running cp")?;
    if !status.success() {
        bail!("could not clone {} into the sandbox", origin.display());
    }
    let root = dest.canonicalize()?;
    let mut ws = Workspace {
        cwd: root.join(
            roots
                .work_dir
                .strip_prefix(&origin)
                .unwrap_or(Path::new("")),
        ),
        origin,
        root,
        baseline: BTreeMap::new(),
        git: grants.uses_git(),
        hidden: 0,
    };
    let everything = grants.sees_everything();
    prune(&ws.root.clone(), "", grants, everything, &mut ws)?;
    if ws.git {
        hide_from_git(&ws.root)?;
    }
    Ok(ws)
}

fn prune(
    dir: &Path,
    prefix: &str,
    grants: &Grants,
    everything: bool,
    ws: &mut Workspace,
) -> Result<()> {
    let mut entries: Vec<_> = fs::read_dir(dir)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in &entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let rel = join(prefix, &name);
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)?;
        if name == ".git" && ws.git {
            // kept for `git` capabilities; never part of the patch
        } else if name == ".git"
            || (policy::forbidden(&rel, false) && !(meta.is_dir() && policy::holds_read_only(&rel)))
        {
            remove(&path, &meta)?;
            ws.hidden += 1;
        } else if meta.is_dir() {
            prune(&path, &rel, grants, everything, ws)?;
        } else if everything || grants.visible(&rel) {
            ws.baseline.insert(
                rel,
                fingerprint(&path)?.context("file disappeared during preparation")?,
            );
        } else {
            remove(&path, &meta)?;
            ws.hidden += 1;
        }
    }
    Ok(())
}

/// Tracked files removed from the clone would show up as deleted (and could be committed as
/// deletions). Mark them skip-worktree so git leaves them alone.
// ponytail: their contents are still in the object database (`git show HEAD:.env`); a filtered
// clone (`git clone --filter`) would close that.
fn hide_from_git(root: &Path) -> Result<()> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "--deleted", "-z"])
        .output()?;
    if out.stdout.is_empty() {
        return Ok(());
    }
    let mut child = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["update-index", "--skip-worktree", "-z", "--stdin"])
        .stdin(std::process::Stdio::piped())
        .spawn()?;
    std::io::Write::write_all(child.stdin.as_mut().expect("piped"), &out.stdout)?;
    drop(child.stdin.take());
    if !child.wait()?.success() {
        bail!("could not hide removed files from git in the sandbox");
    }
    Ok(())
}

/// Copy the user's temp files the skill may see into the run's private temp directory.
pub fn stage_temp(roots: &Roots, grants: &Grants, run_tmp: &Path) -> Result<()> {
    for name in temp_files(&roots.temp)? {
        if grants
            .temp_read
            .iter()
            .chain(&grants.temp_write)
            .any(|p| glob::matches(p, &name))
        {
            fs::copy(roots.temp.join(&name), run_tmp.join(&name))?;
        }
    }
    Ok(())
}

/// Files the skill created in its temp directory that `$TEMP_DIR` write patterns let back out.
/// Files that already exist in the user's temp directory are never overwritten.
pub fn temp_changes(roots: &Roots, grants: &Grants, run_tmp: &Path) -> Result<Vec<Change>> {
    let mut changes = Vec::new();
    for name in temp_files(run_tmp)? {
        if !grants.temp_write.iter().any(|p| glob::matches(p, &name)) {
            continue;
        }
        if fs::symlink_metadata(roots.temp.join(&name))
            .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
        {
            changes.push(Change {
                rel: name,
                kind: Kind::Added,
            });
        }
    }
    Ok(changes)
}

/// Regular files directly in `dir`.
fn temp_files(dir: &Path) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if fs::symlink_metadata(entry.path())?.is_file() {
            out.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    out.sort();
    Ok(out)
}

fn remove(path: &Path, meta: &fs::Metadata) -> Result<()> {
    if meta.is_dir() {
        fs::remove_dir_all(path)?;
    } else {
        fs::remove_file(path)?;
    }
    Ok(())
}

fn join(prefix: &str, name: &str) -> String {
    if prefix.is_empty() {
        name.to_string()
    } else {
        format!("{prefix}/{name}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Added,
    Modified,
    Deleted,
}

impl Kind {
    #[must_use]
    pub fn letter(self) -> char {
        match self {
            Kind::Added => 'A',
            Kind::Modified => 'M',
            Kind::Deleted => 'D',
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub rel: String,
    pub kind: Kind,
}

/// Differences from the initial private copy. Concurrent user edits are separate.
pub fn diff(ws: &Workspace) -> Result<Vec<Change>> {
    let mut now = BTreeSet::new();
    collect(&ws.root, "", &mut now)?;
    let mut changes = Vec::new();
    for rel in &now {
        let before = ws.baseline.get(rel);
        if before != fingerprint(&ws.root.join(rel))?.as_ref() {
            changes.push(Change {
                rel: rel.clone(),
                kind: if before.is_none() {
                    Kind::Added
                } else {
                    Kind::Modified
                },
            });
        }
    }
    for rel in ws.baseline.keys().filter(|rel| !now.contains(*rel)) {
        changes.push(Change {
            rel: rel.clone(),
            kind: Kind::Deleted,
        });
    }
    changes.sort_by(|a, b| a.rel.cmp(&b.rel));
    Ok(changes)
}

fn collect(dir: &Path, prefix: &str, out: &mut BTreeSet<String>) -> Result<()> {
    let mut entries: Vec<_> = fs::read_dir(dir)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in &entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let rel = join(prefix, &name);
        let dir = fs::symlink_metadata(entry.path())?.is_dir();
        if name == ".git"
            || (policy::forbidden(&rel, false) && !(dir && policy::holds_read_only(&rel)))
        {
            continue;
        }
        if dir {
            collect(&entry.path(), &rel, out)?;
        } else {
            out.insert(rel);
        }
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fingerprint {
    Link(PathBuf),
    File { mode: u32, digest: [u8; 32] },
}

/// Compare contents and mode without following the final symlink or trusting timestamps.
pub(crate) fn fingerprint(path: &Path) -> Result<Option<Fingerprint>> {
    use sha2::{Digest, Sha256};
    use std::os::unix::fs::PermissionsExt;
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    if meta.is_symlink() {
        return Ok(Some(Fingerprint::Link(fs::read_link(path)?)));
    }
    if !meta.is_file() {
        bail!("unsupported file type at {}", path.display());
    }
    let mut hash = Sha256::new();
    let mut file = fs::File::open(path)?;
    let mut buffer = [0; 16384];
    loop {
        let n = std::io::Read::read(&mut file, &mut buffer)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
    }
    Ok(Some(Fingerprint::File {
        mode: meta.permissions().mode(),
        digest: hash.finalize().into(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn roots(dir: &Path) -> Roots {
        Roots {
            home: dir.join("home"),
            work_dir: dir.join("proj"),
            repo_root: Some(dir.join("proj")),
            temp: dir.join("ostmp"),
            skill_state: dir.join("state"),
            output: "output/x".into(),
        }
    }

    #[test]
    fn clones_prunes_and_diffs() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().canonicalize().unwrap();
        let proj = dir.join("proj");
        for (rel, text) in [
            ("docs/GLOSSARY.md", "g"),
            ("src/main.rs", "fn main() {}"),
            (".env", "SECRET=1"),
            (".claude/settings.json", "{}"),
            (".git/HEAD", "ref"),
        ] {
            fs::create_dir_all(proj.join(rel).parent().unwrap()).unwrap();
            fs::write(proj.join(rel), text).unwrap();
        }
        let caps = json!({ "write": ["$REPO_ROOT/**/GLOSSARY.md"] });
        let grants = Grants::resolve(&caps, &roots(&dir)).unwrap();
        let ws = prepare(&roots(&dir), &grants, &dir.join("clone")).unwrap();

        assert_eq!(ws.baseline.keys().collect::<Vec<_>>(), ["docs/GLOSSARY.md"]);
        assert_eq!(ws.hidden, 4, "src/main.rs, .env, .claude, .git");
        assert!(!ws.root.join(".env").exists());

        fs::write(ws.root.join("docs/GLOSSARY.md"), "g2").unwrap();
        fs::write(ws.root.join("notes.md"), "n").unwrap();
        fs::write(ws.root.join(".env.local"), "leak").unwrap();
        let changes = diff(&ws).unwrap();
        assert_eq!(
            changes,
            [
                Change {
                    rel: "docs/GLOSSARY.md".into(),
                    kind: Kind::Modified
                },
                Change {
                    rel: "notes.md".into(),
                    kind: Kind::Added
                },
            ]
        );
        fs::remove_file(ws.root.join("docs/GLOSSARY.md")).unwrap();
        assert_eq!(diff(&ws).unwrap()[0].kind, Kind::Deleted);
    }

    #[test]
    fn hidden_tracked_files_stay_out_of_git() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().canonicalize().unwrap();
        let proj = dir.join("proj");
        fs::create_dir_all(&proj).unwrap();
        fs::write(proj.join(".env"), "SECRET=1").unwrap();
        fs::write(proj.join("a.md"), "a").unwrap();
        let git = |args: &[&str]| {
            assert!(
                Command::new("git")
                    .arg("-C")
                    .arg(&proj)
                    .args(args)
                    .status()
                    .unwrap()
                    .success()
            );
        };
        git(&["init", "-q"]);
        git(&["add", "-A"]);
        git(&[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "init",
        ]);
        let caps =
            json!({ "write": ["$REPO_ROOT/**"], "git": ["commit"], "run": ["project-code"] });
        let grants = Grants::resolve(&caps, &roots(&dir)).unwrap();
        let ws = prepare(&roots(&dir), &grants, &dir.join("clone")).unwrap();
        assert!(!ws.root.join(".env").exists());
        let status = Command::new("git")
            .arg("-C")
            .arg(&ws.root)
            .args(["status", "--porcelain"])
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8_lossy(&status.stdout),
            "",
            "deleted .env must not show"
        );
    }

    #[test]
    fn temp_files_go_in_and_out_by_pattern() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().canonicalize().unwrap();
        let (os, run) = (dir.join("ostmp"), dir.join("run"));
        fs::create_dir_all(&os).unwrap();
        fs::create_dir_all(&run).unwrap();
        fs::write(os.join("handoff-old.md"), "old").unwrap();
        fs::write(os.join("other-app.log"), "private").unwrap();
        let grants = Grants::resolve(
            &json!({ "write": ["$TEMP_DIR/handoff-*.md"] }),
            &roots(&dir),
        )
        .unwrap();
        assert_eq!(grants.temp_write, ["handoff-*.md"]);

        stage_temp(&roots(&dir), &grants, &run).unwrap();
        assert!(run.join("handoff-old.md").exists());
        assert!(
            !run.join("other-app.log").exists(),
            "unrelated temp files stay hidden"
        );

        fs::write(run.join("handoff-old.md"), "overwritten").unwrap();
        fs::write(run.join("handoff-new.md"), "new").unwrap();
        fs::write(run.join("scratch.txt"), "junk").unwrap();
        assert_eq!(
            temp_changes(&roots(&dir), &grants, &run).unwrap(),
            [Change {
                rel: "handoff-new.md".into(),
                kind: Kind::Added
            }]
        );
    }

    #[test]
    fn resolves_placeholders() {
        let dir = Path::new("/p");
        let roots = Roots {
            home: dir.join("home"),
            work_dir: dir.join("proj/sub"),
            repo_root: Some(dir.join("proj")),
            temp: dir.join("ostmp"),
            skill_state: dir.join("state"),
            output: "output/x".into(),
        };
        let caps = json!({
            "read": ["$REPO_ROOT", "$USER_HOME/.config/acme/*.toml"],
            "write": ["$WORK_DIR/out/**", "$SKILL_STATE/**", "$OUTPUT_DIR/**"]
        });
        let g = Grants::resolve(&caps, &roots).unwrap();
        assert!(g.writes("output/x/report.html") && g.in_output("output/x/report.html"));
        assert!(!g.in_output("output/xy/report.html"));
        assert_eq!(g.read, ["**"]);
        assert_eq!(g.write, ["sub/out/**", "output/x/**"]);
        assert_eq!(g.home_read, [dir.join("home/.config/acme")]);
        assert!(g.state_read && g.state_write);
        let home_repo = Roots {
            repo_root: Some(dir.join("home")),
            work_dir: dir.join("home/proj"),
            ..roots
        };
        assert!(Grants::resolve(&json!({ "read": ["$REPO_ROOT/**"] }), &home_repo).is_err());
        let none = Roots {
            repo_root: None,
            ..home_repo
        };
        assert!(Grants::resolve(&json!({ "read": ["$REPO_ROOT/**"] }), &none).is_err());
    }

    #[test]
    fn output_dir_ignores_case() {
        let g = Grants::resolve(
            &json!({ "write": ["$OUTPUT_DIR/**"] }),
            &roots(Path::new("/p")),
        )
        .unwrap();
        assert!(
            g.writes("Output/X/report.html"),
            "writes is case-insensitive"
        );
        assert!(g.in_output("Output/X/report.html"), "so in_output must be");
        assert!(g.in_output("OUTPUT/x"));
        assert!(!g.in_output("Output/xy/report.html"));
    }
}
