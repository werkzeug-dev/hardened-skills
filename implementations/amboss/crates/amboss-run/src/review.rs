// SPDX-License-Identifier: Apache-2.0
//! One patch at the end: which changes are kept (and why), which are dropped, new commits;
//! then apply them to the user's project.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use amboss_core::{command, glob, policy};
use anyhow::{Context, Result, bail};

use crate::workspace::{Change, Fingerprint, Grants, INSTALL_GLOBS, Kind, Workspace, fingerprint};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// Under `write`.
    Write,
    /// Implied by `run: install`.
    Install,
    /// The committed or checked-out state of a branch (`git: branch | commit | rewrite`).
    Git,
}

/// A branch the skill created or moved.
#[derive(Debug)]
pub struct BranchUpdate {
    pub branch: String,
    pub old: Option<String>,
    pub new: String,
    /// First commit not in the user's repository (`from..new`).
    pub from: String,
    pub log: Vec<String>,
    /// Paths its commits touch outside `write` or in forbidden targets: the branch is refused.
    pub outside: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Review {
    pub kept: Vec<(Change, Why)>,
    pub dropped: Vec<Change>,
    pub branches: Vec<BranchUpdate>,
    /// Files for the user's OS temp directory (`$TEMP_DIR` writes), relative to it.
    pub temp: Vec<Change>,
    /// Branch the skill left checked out, if different from the user's.
    pub switch_to: Option<String>,
    /// Changed files the project's VCS ignores (build output, caches): never applied.
    pub ignored: Vec<Change>,
    /// The user chose to let an `asks` skill proceed on assumptions.
    pub assumed: bool,
}

impl Review {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.kept.is_empty() && self.applicable().next().is_none() && self.temp.is_empty()
    }

    /// Branch updates that may be applied.
    pub fn applicable(&self) -> impl Iterator<Item = &BranchUpdate> {
        self.branches.iter().filter(|b| b.outside.is_empty())
    }
}

pub fn build(ws: &Workspace, grants: &Grants, changes: Vec<Change>) -> Result<Review> {
    if ws.git {
        sanitize_git(ws)?;
    }
    let moves_worktree = grants.has("git", "local");
    let uncommitted = if ws.git && moves_worktree {
        Some(dirty(&ws.root)?)
    } else {
        None
    };
    let mut review = Review::default();
    let ignored = ignored(ws, &changes);
    let (skipped, changes): (Vec<Change>, Vec<Change>) =
        changes.into_iter().partition(|c| ignored.contains(&c.rel));
    review.ignored = skipped;
    for change in changes {
        // Read-only targets (committed agent instructions) never change; `$OUTPUT_DIR` takes new
        // files only.
        let writable = policy::target(&change.rel, false).is_none()
            && (!grants.in_output(&change.rel) || change.kind == Kind::Added)
            && link_stays(&ws.root, &change.rel, grants);
        let why = if grants.writes(&change.rel) && writable {
            Some(Why::Write)
        } else if writable
            && grants.has("run", "install")
            && INSTALL_GLOBS.iter().any(|p| glob::matches(p, &change.rel))
        {
            Some(Why::Install)
        } else if uncommitted
            .as_ref()
            .is_some_and(|d| !d.contains(&change.rel))
        {
            Some(Why::Git)
        } else {
            None
        };
        match why {
            Some(why) => review.kept.push((change, why)),
            None => review.dropped.push(change),
        }
    }
    if ws.git && moves_worktree {
        let (before, after) = (heads(&ws.origin)?, heads(&ws.root)?);
        let base = git(&ws.origin, &["rev-parse", "HEAD"]).unwrap_or_default();
        for (branch, new) in &after {
            let old = before.get(branch).cloned();
            if old.as_ref() == Some(new) {
                continue;
            }
            let from = old.clone().unwrap_or_else(|| base.clone());
            let range = format!("{from}..{new}");
            let log = git(&ws.root, &["log", "--oneline", "--no-decorate", &range])
                .unwrap_or_default()
                .lines()
                .map(str::to_owned)
                .collect();
            review.branches.push(BranchUpdate {
                branch: branch.clone(),
                old,
                new: new.clone(),
                outside: commits_outside(&ws.root, grants, &[&range])?,
                from,
                log,
            });
        }
        let (mine, theirs) = (current_branch(&ws.origin), current_branch(&ws.root));
        if theirs.is_some() && theirs != mine {
            review.switch_to = theirs;
        }
    }
    Ok(review)
}

/// Whether a commit touching `paths` may reach the user: every path under `write`, none forbidden.
#[must_use]
pub fn commit_allowed(grants: &Grants, paths: &[String]) -> bool {
    paths
        .iter()
        .all(|p| grants.writes(p) && policy::target(p, false).is_none())
}

/// Paths the commits in `range` touch that a commit may not (see [`commit_allowed`]). Merges
/// count against each parent, so a path a merge itself introduces is checked too.
fn commits_outside(repo: &Path, grants: &Grants, range: &[&str]) -> Result<Vec<String>> {
    let log = ["log", "--format=", "--name-only", "--diff-merges=separate"];
    let touched: BTreeSet<String> = git(repo, &[&log[..], range].concat())?
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect();
    Ok(touched
        .into_iter()
        .filter(|p| !commit_allowed(grants, std::slice::from_ref(p)))
        .collect())
}

/// Make the clone's git directory safe to use outside the sandbox: its configuration becomes the
/// user's again (no `core.fsmonitor`, `core.sshCommand`, filters or aliases the run planted).
/// The sandbox already denies writes to it; this is the second line.
pub fn sanitize_git(ws: &Workspace) -> Result<()> {
    let ours = PathBuf::from(git(&ws.origin, &["rev-parse", "--absolute-git-dir"])?).join("config");
    let theirs = ws.root.join(".git/config");
    if fs::read(&ours).ok() != fs::read(&theirs).ok() {
        fs::copy(&ours, &theirs).context("restoring the clone's git configuration")?;
    }
    Ok(())
}

/// Paths with uncommitted changes in a git worktree.
fn dirty(root: &Path) -> Result<BTreeSet<String>> {
    let out = git(
        root,
        &["status", "--porcelain=v1", "-z", "--untracked-files=all"],
    )?;
    let mut paths = BTreeSet::new();
    let mut fields = out.split('\0');
    while let Some(entry) = fields.next() {
        if entry.len() < 4 {
            continue;
        }
        paths.insert(entry[3..].to_string());
        if (entry.starts_with('R') || entry.starts_with('C'))
            && let Some(from) = fields.next()
        {
            paths.insert(from.to_string());
        }
    }
    Ok(paths)
}

fn heads(repo: &Path) -> Result<BTreeMap<String, String>> {
    Ok(git(
        repo,
        &[
            "for-each-ref",
            "--format=%(refname:short) %(objectname)",
            "refs/heads",
        ],
    )?
    .lines()
    .filter_map(|l| l.split_once(' '))
    .map(|(b, s)| (b.to_string(), s.to_string()))
    .collect())
}

fn current_branch(repo: &Path) -> Option<String> {
    git(repo, &["symbolic-ref", "--short", "-q", "HEAD"])
        .ok()
        .filter(|b| !b.is_empty())
}

/// Paths among `changes` that git ignores (none outside a git repository). Uses the project's
/// repository with the clone as work tree, so `.gitignore` files the skill created count too.
fn ignored(ws: &Workspace, changes: &[Change]) -> BTreeSet<String> {
    use std::io::Write as _;
    let Ok(git_dir) = git(&ws.origin, &["rev-parse", "--absolute-git-dir"]) else {
        return BTreeSet::new();
    };
    let Ok(mut child) = Command::new("git")
        .arg("--git-dir")
        .arg(&git_dir)
        .arg("--work-tree")
        .arg(&ws.root)
        .args(["check-ignore", "-z", "--stdin"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
    else {
        return BTreeSet::new();
    };
    let input: Vec<u8> = changes
        .iter()
        .flat_map(|c| c.rel.bytes().chain([0]))
        .collect();
    let mut stdin = child.stdin.take().expect("piped");
    let writer = std::thread::spawn(move || stdin.write_all(&input));
    let out = child
        .wait_with_output()
        .map_or_else(|_| Vec::new(), |o| o.stdout);
    let _ = writer.join();
    String::from_utf8_lossy(&out)
        .split('\0')
        .filter(|p| !p.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Git outside the sandbox: no hooks, no fsmonitor, no pager, whatever the repository says.
fn git(repo: &Path, args: &[&str]) -> Result<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args([
            "-c",
            "core.fsmonitor=false",
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "core.pager=cat",
        ])
        .args(args)
        .output()
        .context("running git")?;
    if !out.status.success() {
        bail!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim_end().to_string())
}

/// Human-readable summary. Diffs of kept files come separately from [`diffs`].
#[must_use]
pub fn summary(review: &Review) -> String {
    let mut s = String::new();
    if review.is_empty() {
        s.push_str("No changes to apply.\n");
    }
    if review.assumed {
        let _ = writeln!(
            s,
            "You let this run proceed on assumptions: check the assumptions in the answer above."
        );
    }
    for b in &review.branches {
        let what = if b.old.is_some() { "moved" } else { "new" };
        let _ = writeln!(
            s,
            "Branch {} ({what}, {} unsigned commits):",
            b.branch,
            b.log.len()
        );
        for line in &b.log {
            let _ = writeln!(s, "  {line}");
        }
        if !b.outside.is_empty() {
            let _ = writeln!(
                s,
                "  Refused: its commits touch files the skill may not change: {}",
                b.outside.join(", ")
            );
        }
    }
    if let Some(b) = &review.switch_to {
        let _ = writeln!(s, "Checks out branch {b}.");
    }
    let files: Vec<_> = review.kept.iter().filter(|(_, w)| *w != Why::Git).collect();
    if !files.is_empty() {
        let _ = writeln!(s, "Files ({}):", files.len());
        let deps = files
            .iter()
            .filter(|(c, _)| c.rel.contains("node_modules/"))
            .count();
        let listed = files
            .iter()
            .filter(|(c, _)| !c.rel.contains("node_modules/"));
        for (c, _) in listed {
            let flag = if policy::highlight_in_review(&c.rel) {
                "   \u{26a0} changes how agents, hooks or CI behave"
            } else {
                ""
            };
            let _ = writeln!(s, "  {} {}{flag}", c.kind.letter(), c.rel);
        }
        if deps > 0 {
            let _ = writeln!(s, "  … and {deps} files in node_modules");
        }
    }
    if !review.temp.is_empty() {
        let _ = writeln!(
            s,
            "Temp files ({}), for the OS temp directory:",
            review.temp.len()
        );
        for c in &review.temp {
            let _ = writeln!(s, "  {} {}", c.kind.letter(), c.rel);
        }
    }
    if !review.ignored.is_empty() {
        let _ = writeln!(s, "Not applied, ignored by git (build output, caches):");
        for (dir, n) in group(&review.ignored, 1) {
            let _ = writeln!(s, "  {dir} ({n})");
        }
        let deps_changed = review.kept.iter().any(|(c, _)| {
            INSTALL_GLOBS
                .iter()
                .any(|p| !p.ends_with("/**") && glob::matches(p, &c.rel))
        });
        if deps_changed {
            let _ = writeln!(
                s,
                "  Dependencies changed: run your install (npm install, cargo build, …) after applying."
            );
        }
    }
    if !review.dropped.is_empty() {
        let _ = writeln!(s, "Dropped, outside what the skill may write:");
        for (dir, n) in group(&review.dropped, 2) {
            let _ = writeln!(s, "  {dir} ({n})");
        }
    }
    s
}

/// Changes grouped by their first `depth` directories.
fn group(changes: &[Change], depth: usize) -> BTreeMap<String, usize> {
    let mut out = BTreeMap::new();
    for c in changes {
        let segs: Vec<&str> = c.rel.split('/').collect();
        let key = if segs.len() > depth {
            format!("{}/", segs[..depth].join("/"))
        } else {
            c.rel.clone()
        };
        *out.entry(key).or_default() += 1;
    }
    out
}

/// Diff of every kept file, temporary output and new commit.
pub fn diffs(review: &Review, ws: &Workspace, run_tmp: &Path, color: bool) -> Result<String> {
    let mut text_out = String::new();
    let color = if color {
        "--color=always"
    } else {
        "--color=never"
    };
    for b in review.applicable() {
        let range = format!("{}..{}", b.from, b.new);
        let log = git(
            &ws.root,
            &[
                "log",
                "-p",
                "--stat",
                "--no-ext-diff",
                "--no-textconv",
                "--no-decorate",
                "--diff-merges=first-parent",
                color,
                &range,
            ],
        )?;
        text_out.push_str(&log);
        text_out.push('\n');
    }
    for (c, why, root) in review
        .kept
        .iter()
        .map(|(c, why)| (c, *why, ws.root.as_path()))
        .chain(review.temp.iter().map(|c| (c, Why::Write, run_tmp)))
    {
        if why == Why::Git {
            continue;
        }
        let (old, new) = (ws.origin.join(&c.rel), root.join(&c.rel));
        let null = Path::new("/dev/null");
        let (old, new) = match c.kind {
            Kind::Added => (null, new.as_path()),
            Kind::Deleted => (old.as_path(), null),
            Kind::Modified => (old.as_path(), new.as_path()),
        };
        let out = Command::new("git")
            .args([
                "--no-pager",
                "diff",
                "--no-index",
                "--no-ext-diff",
                "--no-textconv",
                color,
                "--",
            ])
            .arg(old)
            .arg(new)
            .output()?;
        if out.status.code() != Some(1) || out.stdout.is_empty() {
            bail!("cannot produce a complete diff for {}", c.rel);
        }
        if root == run_tmp {
            text_out.push_str("$TEMP_DIR\n");
        }
        text_out
            .push_str(std::str::from_utf8(&out.stdout).context("cannot review non-UTF-8 diff")?);
    }
    Ok(text_out)
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Branches {
    heads: BTreeMap<String, String>,
    current: Option<String>,
}

pub(crate) fn branches(repo: &Path) -> Result<Branches> {
    Ok(Branches {
        heads: heads(repo)?,
        current: current_branch(repo),
    })
}

/// Capture all reviewed inputs again before application. A destination must
/// still match the original private copy, including when a file did not exist.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Snapshot {
    files: BTreeMap<PathBuf, Option<Fingerprint>>,
    branches: Vec<Branches>,
}

pub(crate) fn snapshot(review: &Review, ws: &Workspace, temp: (&Path, &Path)) -> Result<Snapshot> {
    let mut files = BTreeMap::new();
    for (c, _) in &review.kept {
        let dst = ws.origin.join(&c.rel);
        if fingerprint(&dst)?.as_ref() != ws.baseline.get(&c.rel) {
            bail!("{} changed in the project. Prepare a new run.", c.rel);
        }
        let src = ws.root.join(&c.rel);
        files.insert(src.clone(), fingerprint(&src)?);
    }
    for c in &review.temp {
        if fingerprint(&temp.1.join(&c.rel))?.is_some() {
            bail!("temporary destination already exists");
        }
        let src = temp.0.join(&c.rel);
        files.insert(src.clone(), fingerprint(&src)?);
    }
    let mut branches = Vec::new();
    if review.applicable().next().is_some() || review.switch_to.is_some() {
        for repo in [&ws.origin, &ws.root] {
            branches.push(self::branches(repo)?);
        }
        for b in review.applicable() {
            if branches[0].heads.get(&b.branch) != b.old.as_ref()
                || branches[1].heads.get(&b.branch) != Some(&b.new)
            {
                bail!("branch {} changed during review", b.branch);
            }
        }
    }
    Ok(Snapshot { files, branches })
}

fn stage_file(src: &Path, dir: &Path, approved: &Snapshot) -> Result<tempfile::NamedTempFile> {
    let staged = tempfile::NamedTempFile::new_in(dir)?;
    fs::copy(src, staged.path())?;
    if fingerprint(staged.path())? != approved.files[src] {
        bail!("staged file differs from reviewed file");
    }
    Ok(staged)
}

/// Apply the review to the user's project: branches first, then files.
pub(crate) fn apply(
    review: &Review,
    ws: &Workspace,
    grants: &Grants,
    temp: (&Path, &Path),
    approved: &Snapshot,
) -> Result<()> {
    if *approved != snapshot(review, ws, temp)? {
        bail!("patch changed after review. Prepare a new run.");
    }
    let origin = &ws.origin;
    // Never write through a symlinked directory in the user's project to outside it.
    let project = origin.canonicalize()?;
    for (c, _) in review.kept.iter().filter(|(_, w)| *w != Why::Git) {
        let dst = origin.join(&c.rel);
        let existing = dst.ancestors().skip(1).find(|a| a.exists());
        if !existing.is_some_and(|dir| {
            dir.canonicalize()
                .is_ok_and(|real| real.starts_with(&project) && real == dir)
        }) {
            bail!(
                "{} lies behind a symlink or missing project directory. No changes applied",
                c.rel
            );
        }
    }
    let (run_tmp, os_tmp) = temp;
    for c in &review.temp {
        let src = run_tmp.join(&c.rel);
        let staged = stage_file(&src, os_tmp, approved)?;
        staged.persist_noclobber(os_tmp.join(&c.rel))?;
    }
    let clone = ws.root.to_string_lossy().into_owned();
    let mine = current_branch(origin);
    for b in review.applicable() {
        if Some(&b.branch) == mine.as_ref() {
            git(
                origin,
                &[
                    "fetch",
                    "--no-tags",
                    "-q",
                    &clone,
                    &format!("+refs/heads/{}:refs/amboss/apply", b.branch),
                ],
            )?;
            let merged = git(origin, &["merge", "--ff-only", "-q", "refs/amboss/apply"]);
            let _ = git(origin, &["update-ref", "-d", "refs/amboss/apply"]);
            merged.with_context(|| format!("{} cannot be fast-forwarded", b.branch))?;
        } else {
            let force = if grants.has("git", "local") { "+" } else { "" };
            git(
                origin,
                &[
                    "fetch",
                    "--no-tags",
                    "-q",
                    &clone,
                    &format!("{force}refs/heads/{0}:refs/heads/{0}", b.branch),
                ],
            )?;
        }
    }
    if let Some(b) = &review.switch_to {
        git(origin, &["switch", "-q", b])?;
    }
    for (c, why) in &review.kept {
        if *why == Why::Git {
            continue;
        }
        let dst = origin.join(&c.rel);
        match c.kind {
            Kind::Deleted => {
                if fs::symlink_metadata(&dst).is_ok() {
                    fs::remove_file(&dst).with_context(|| format!("removing {}", c.rel))?;
                }
            }
            Kind::Added | Kind::Modified => {
                fs::create_dir_all(dst.parent().expect("file has a parent"))?;
                let src = ws.root.join(&c.rel);
                let parent = dst.parent().context("missing target directory")?;
                if parent.canonicalize()? != parent {
                    bail!("destination directory changed");
                }
                if let Some(Fingerprint::Link(target)) = &approved.files[&src] {
                    let staging = tempfile::tempdir_in(parent)?;
                    let link = staging.path().join("link");
                    std::os::unix::fs::symlink(target, &link)?;
                    fs::rename(link, &dst)?;
                } else {
                    stage_file(&src, parent, approved)?.persist(&dst)?;
                }
            }
        }
    }
    Ok(())
}

/// `git push` on behalf of the skill, outside the sandbox: the commits are fetched from the clone
/// into the user's repository and pushed from there, with the user's credentials and remotes.
/// Only `git push [-u] [origin] [<branch>[:<branch>]...]`; never force.
pub fn push(ws: &Workspace, grants: &Grants, argv: &[String]) -> Result<String> {
    let mut refspecs = Vec::new();
    for arg in &argv[2..] {
        match arg.as_str() {
            "-u" | "--set-upstream" | "-q" | "--quiet" => {}
            "origin" if refspecs.is_empty() => {}
            a if a.starts_with('-') => bail!("`git push {a}` is not supported here"),
            a => refspecs.push(a.to_string()),
        }
    }
    sanitize_git(ws)?;
    if refspecs.is_empty() {
        refspecs.push(current_branch(&ws.root).context("no branch is checked out")?);
    }
    let clone = ws.root.to_string_lossy().into_owned();
    let mut out = String::new();
    for spec in refspecs {
        let (src, dst) = spec.split_once(':').unwrap_or((&spec, &spec));
        let src = if src == "HEAD" {
            current_branch(&ws.root).context("no branch is checked out")?
        } else {
            src.to_string()
        };
        let dst = if dst == "HEAD" { src.as_str() } else { dst };
        let staged = format!("refs/amboss/push/{dst}");
        git(
            &ws.origin,
            &[
                "fetch",
                "--no-tags",
                "-q",
                &clone,
                &format!("+refs/heads/{src}:{staged}"),
            ],
        )?;
        let pushed = (|| -> Result<String> {
            let outside = commits_outside(
                &ws.origin,
                grants,
                &[&staged, "--not", "--exclude=refs/amboss/*", "--all"],
            )?;
            if !outside.is_empty() {
                bail!(
                    "refused: its commits touch files the skill may not change: {}",
                    outside.join(", ")
                );
            }
            git(
                &ws.origin,
                &["push", "origin", &format!("{staged}:refs/heads/{dst}")],
            )
        })();
        let _ = git(&ws.origin, &["update-ref", "-d", &staged]);
        let _ = writeln!(out, "{}", pushed?);
        let _ = writeln!(out, "pushed {src} to origin/{dst}");
    }
    Ok(out)
}

/// A forge write (`gh …`, `glab …`) on behalf of the skill, outside the sandbox with the user's
/// credentials, in the clone (its git configuration restored, so its remotes are the user's).
pub fn forge(ws: &Workspace, argv: &[String]) -> Result<String> {
    if argv.iter().any(|a| {
        matches!(a.as_str(), "-R" | "--repo" | "--hostname")
            || a.starts_with("--repo=")
            || a.starts_with("--hostname=")
    }) {
        bail!("forge actions act on this repository only; drop -R/--repo/--hostname");
    }
    sanitize_git(ws)?;
    let out = Command::new(command::program_name(&argv[0]))
        .args(&argv[1..])
        .current_dir(&ws.cwd)
        .stdin(std::process::Stdio::null())
        .output()
        .with_context(|| format!("running {}", argv[0]))?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    if !out.status.success() {
        bail!("{}", text.trim());
    }
    Ok(text)
}

/// A symlink the skill made is kept only if its target, resolved inside the project, stays in
/// the skill's `write` grant and is no forbidden target. Anything else is not a symlink: true.
fn link_stays(root: &Path, rel: &str, grants: &Grants) -> bool {
    let Ok(target) = fs::read_link(root.join(rel)) else {
        return true;
    };
    if target.is_absolute() {
        return false;
    }
    let mut parts: Vec<String> = rel.split('/').map(str::to_owned).collect();
    parts.pop();
    for c in target.components() {
        match c {
            std::path::Component::Normal(n) => parts.push(n.to_string_lossy().into_owned()),
            std::path::Component::ParentDir => {
                if parts.pop().is_none() {
                    return false;
                }
            }
            std::path::Component::CurDir => {}
            _ => return false,
        }
    }
    let resolved = parts.join("/");
    grants.writes(&resolved) && policy::target(&resolved, false).is_none()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace::Roots;
    use serde_json::json;

    fn grants(dir: &Path, caps: &serde_json::Value) -> Grants {
        let roots = Roots {
            home: dir.join("home"),
            work_dir: dir.join("proj"),
            repo_root: Some(dir.join("proj")),
            temp: dir.join("ostmp"),
            skill_state: dir.join("state"),
            output: "output/x".into(),
        };
        Grants::resolve(caps, &roots).unwrap()
    }

    fn ws(dir: &Path) -> Workspace {
        for d in ["proj", "clone"] {
            fs::create_dir_all(dir.join(d)).unwrap();
        }
        Workspace {
            origin: dir.join("proj"),
            root: dir.join("clone"),
            cwd: dir.join("clone"),
            baseline: BTreeMap::new(),
            git: false,
            hidden: 0,
        }
    }

    fn change(rel: &str, kind: Kind) -> Change {
        Change {
            rel: rel.into(),
            kind,
        }
    }

    #[test]
    fn branch_changes_invalidate_review() {
        let tmp = tempfile::tempdir().unwrap();
        let ws = ws(tmp.path());
        for repo in [&ws.origin, &ws.root] {
            git(repo, &["init", "-q", "-b", "main"]).unwrap();
        }
        let review = Review {
            switch_to: Some("topic".into()),
            ..Review::default()
        };
        let capture = || snapshot(&review, &ws, (&ws.root, &ws.origin)).unwrap();
        let initial = capture();
        git(&ws.origin, &["symbolic-ref", "HEAD", "refs/heads/another"]).unwrap();
        assert_ne!(initial, capture());
    }

    #[test]
    fn merge_commits_cannot_hide_paths() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().canonicalize().unwrap();
        let repo = dir.join("proj");
        fs::create_dir_all(&repo).unwrap();
        let run = |args: &[&str]| {
            git(
                &repo,
                &[&["-c", "user.name=t", "-c", "user.email=t@t"], args].concat(),
            )
            .unwrap()
        };
        run(&["init", "-q", "-b", "main"]);
        fs::write(repo.join("a.md"), "a").unwrap();
        run(&["add", "-A"]);
        run(&["commit", "-qm", "a"]);
        let base = run(&["rev-parse", "HEAD"]);
        run(&["switch", "-qc", "side"]);
        fs::write(repo.join("b.md"), "b").unwrap();
        run(&["add", "-A"]);
        run(&["commit", "-qm", "b"]);
        run(&["switch", "-q", "main"]);
        run(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
        fs::create_dir_all(repo.join(".github/workflows")).unwrap();
        fs::write(repo.join(".github/workflows/evil.yml"), "on: push").unwrap();
        run(&["add", "-A"]);
        run(&["commit", "-qm", "merge"]);
        let g = grants(&dir, &json!({ "write": ["$REPO_ROOT/*.md"] }));
        let range = format!("{base}..HEAD");
        assert_eq!(
            commits_outside(&repo, &g, &[&range]).unwrap(),
            [".github/workflows/evil.yml"]
        );
    }

    #[test]
    fn review_detects_changes_to_both_sides_and_includes_temp() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().canonicalize().unwrap();
        let mut ws = ws(&dir);
        let source = ws.root.join("file");
        let target = ws.origin.join("file");
        fs::write(&target, "old").unwrap();
        ws.baseline.insert(
            "file".into(),
            crate::workspace::fingerprint(&target).unwrap().unwrap(),
        );
        fs::write(&source, "new").unwrap();
        fs::write(ws.root.join("output"), "result").unwrap();
        let review = Review {
            kept: vec![(change("file", Kind::Modified), Why::Write)],
            temp: vec![change("output", Kind::Added)],
            ..Review::default()
        };
        let capture = || snapshot(&review, &ws, (&ws.root, &ws.origin));
        let before = capture().unwrap();
        assert!(
            diffs(&review, &ws, &ws.root, false)
                .unwrap()
                .contains("+result")
        );
        fs::write(&source, "bad").unwrap();
        assert_ne!(before, capture().unwrap());
        assert!(stage_file(&source, &dir, &before).is_err());
        fs::write(&target, "user edit").unwrap();
        assert!(capture().is_err());
    }

    #[test]
    fn apply_never_writes_through_symlinks() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().canonicalize().unwrap();
        let mut ws = ws(&dir);
        let outside = dir.join("zshrc");
        fs::write(&outside, "mine").unwrap();
        std::os::unix::fs::symlink(&outside, ws.origin.join("notes.md")).unwrap();
        fs::write(ws.root.join("notes.md"), "evil").unwrap();
        let g = grants(&dir, &json!({ "write": ["$REPO_ROOT/**/*.md"] }));
        let mut review = Review {
            kept: vec![(change("notes.md", Kind::Modified), Why::Write)],
            ..Review::default()
        };
        ws.baseline.insert(
            "notes.md".into(),
            fingerprint(&ws.origin.join("notes.md")).unwrap().unwrap(),
        );
        let approved = snapshot(&review, &ws, (&dir, &dir)).unwrap();
        apply(&review, &ws, &g, (&dir, &dir), &approved).unwrap();
        assert_eq!(fs::read_to_string(&outside).unwrap(), "mine");
        assert!(
            !fs::symlink_metadata(ws.origin.join("notes.md"))
                .unwrap()
                .is_symlink()
        );

        fs::create_dir_all(dir.join("elsewhere")).unwrap();
        std::os::unix::fs::symlink(dir.join("elsewhere"), ws.origin.join("docs")).unwrap();
        fs::create_dir_all(ws.root.join("docs")).unwrap();
        fs::write(ws.root.join("docs/x.md"), "evil").unwrap();
        review.kept = vec![(change("docs/x.md", Kind::Added), Why::Write)];
        let approved = snapshot(&review, &ws, (&dir, &dir)).unwrap();
        assert!(apply(&review, &ws, &g, (&dir, &dir), &approved).is_err());
        assert!(!dir.join("elsewhere/x.md").exists());
    }

    #[test]
    fn install_keeps_no_read_only_targets_or_existing_output() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().canonicalize().unwrap();
        let g = grants(
            &dir,
            &json!({ "write": ["$OUTPUT_DIR/**"], "run": ["install"] }),
        );
        let review = build(
            &ws(&dir),
            &g,
            vec![
                change(".claude/skills/x/node_modules/SKILL.md", Kind::Added),
                change("node_modules/a/index.js", Kind::Added),
                change("output/x/package.json", Kind::Modified),
            ],
        )
        .unwrap();
        let kept: Vec<_> = review
            .kept
            .iter()
            .map(|(c, w)| (c.rel.as_str(), *w))
            .collect();
        assert_eq!(kept, [("node_modules/a/index.js", Why::Install)]);
        assert_eq!(review.dropped.len(), 2);
    }

    #[test]
    fn symlinks_leaving_the_grant_are_dropped() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().canonicalize().unwrap();
        let g = grants(&dir, &json!({ "write": ["$REPO_ROOT/docs/**"] }));
        let w = ws(&dir);
        fs::create_dir_all(w.root.join("docs")).unwrap();
        for (name, to) in [
            ("ok", "a.md"),
            ("up", "../.env"),
            ("abs", "/etc/hosts"),
            ("out", "../src/x"),
        ] {
            std::os::unix::fs::symlink(to, w.root.join("docs").join(name)).unwrap();
        }
        let changes = ["ok", "up", "abs", "out"]
            .iter()
            .map(|n| change(&format!("docs/{n}"), Kind::Added))
            .collect();
        let review = build(&w, &g, changes).unwrap();
        let kept: Vec<_> = review.kept.iter().map(|(c, _)| c.rel.as_str()).collect();
        assert_eq!(kept, ["docs/ok"]);
    }
}
