// SPDX-License-Identifier: AGPL-3.0-or-later
//! `amboss`: harden Agent Skills, check them against the contract, and run them sandboxed.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use amboss_core::agent::Agent;
use amboss_core::{harden, lint, policy, skill};
use anyhow::{Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use serde_json::json;

#[derive(Debug, Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Lint skills. Directories with a `hardened.yaml` are also checked against the contract.
    Lint {
        /// Skill directories or SKILL.md files.
        #[arg(required = true)]
        paths: Vec<PathBuf>,
    },
    /// Turn a skill into a hardened skill (instruction-only skills).
    Harden {
        /// Skill directory to harden. Never modified.
        skill: PathBuf,
        /// Output directory; must be missing or empty.
        #[arg(long, short)]
        out: PathBuf,
        /// Let a local agent CLI propose capabilities (it runs with no tools, read-only).
        #[arg(long, value_enum)]
        agent: Option<AgentArg>,
        /// Upstream repository (https URL), recorded as `source`.
        #[arg(long, requires_all = ["source_path", "source_commit"])]
        source_repo: Option<String>,
        /// Path of the skill inside the upstream repository.
        #[arg(long, requires = "source_repo")]
        source_path: Option<String>,
        /// Upstream commit (full hash).
        #[arg(long, requires = "source_repo")]
        source_commit: Option<String>,
        /// Upstream version.
        #[arg(long, requires = "source_repo")]
        source_version: Option<String>,
        /// Upstream license (SPDX).
        #[arg(long, requires = "source_repo")]
        source_license: Option<String>,
    },
    /// Re-pin file digests in `hardened.yaml` after editing a hardened skill.
    ///
    /// Capabilities stay as they are: if the edit changes what the skill needs, update them too.
    Pin {
        /// Hardened skill directory.
        skill: PathBuf,
    },
    /// Run a hardened skill on a task in a sandbox, then review its changes as one patch.
    ///
    /// The skill works on a private copy of the project that holds only what it may read. Writes
    /// stay in that copy, network goes only to declared hosts, and outward actions (push, posting
    /// to the forge) run outside the sandbox after you confirm them. macOS only for now.
    Run {
        /// Hardened skill: a directory, or a name found in the project's `.claude/skills`,
        /// `~/.claude/skills` or `AMBOSS_SKILLS`.
        skill: PathBuf,
        /// What the skill should do.
        #[arg(required = true, trailing_var_arg = true)]
        task: Vec<String>,
        /// Answer yes for you: agree to the skill's grants and apply its changes. Outward
        /// actions are still confirmed one by one.
        #[arg(long, short, conflicts_with = "no_apply")]
        yes: bool,
        /// Never apply; keep the run for inspection.
        #[arg(long)]
        no_apply: bool,
        /// Keep the run directory (copy, logs, sandbox profile) afterwards.
        #[arg(long)]
        keep: bool,
        /// Let a skill that asks questions run without anyone to answer; it states its
        /// assumptions instead.
        #[arg(long)]
        assume: bool,
    },
    /// Permission gate used by `run` (an MCP server on stdio).
    #[command(hide = true)]
    Gate {
        config: PathBuf,
        /// Stand in for this MCP server of the user's.
        #[arg(long)]
        mcp: Option<String>,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum AgentArg {
    Claude,
    Codex,
}

impl From<AgentArg> for Agent {
    fn from(a: AgentArg) -> Self {
        match a {
            AgentArg::Claude => Agent::Claude,
            AgentArg::Codex => Agent::Codex,
        }
    }
}

fn main() -> ExitCode {
    match run(Cli::parse().command) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}

/// `Ok(false)` = ran fine but found problems.
fn run(command: Command) -> Result<bool> {
    match command {
        Command::Lint { paths } => {
            let mut clean = true;
            for path in paths {
                clean &= lint_path(&path)?;
            }
            Ok(clean)
        }
        Command::Harden {
            skill,
            out,
            agent,
            source_repo,
            source_path,
            source_commit,
            source_version,
            source_license,
        } => {
            let source = source_repo.map(|repo| {
                let mut s = json!({ "repo": repo, "path": source_path, "commit": source_commit });
                if let Some(version) = source_version {
                    s["version"] = version.into();
                }
                if let Some(license) = source_license {
                    s["license"] = license.into();
                }
                s
            });
            let opts = harden::Options {
                agent: agent.map(Into::into),
                source,
            };
            let report = harden::harden(&skill, &out, &opts)?;
            for w in &report.warnings {
                eprintln!("warning: {w}");
            }
            println!("hardened {} -> {}", skill.display(), out.display());
            Ok(true)
        }
        Command::Run {
            skill,
            task,
            yes,
            no_apply,
            keep,
            assume,
        } => {
            let apply = match (yes, no_apply) {
                (true, _) => amboss_run::Apply::Yes,
                (_, true) => amboss_run::Apply::No,
                _ => amboss_run::Apply::Ask,
            };
            amboss_run::run(
                &amboss_run::locate(&skill)?,
                &amboss_run::Options {
                    task: task.join(" "),
                    apply,
                    keep,
                    assume,
                },
            )?;
            Ok(true)
        }
        Command::Gate { config, mcp } => {
            amboss_run::gate::serve(&config, mcp.as_deref())?;
            Ok(true)
        }
        Command::Pin { skill } => {
            let changes = harden::pin(&skill)?;
            if changes.is_empty() {
                println!("{}: digests already match", skill.display());
            }
            for c in &changes {
                println!("{c}");
            }
            let errors = policy::check_dir(&skill)?;
            report(&skill, &errors);
            Ok(errors.is_empty())
        }
    }
}

fn lint_path(path: &Path) -> Result<bool> {
    let (dir, file) = if path.is_dir() {
        (Some(path), path.join(skill::SKILL_MD))
    } else {
        (None, path.to_path_buf())
    };
    let src = fs::read_to_string(&file).with_context(|| format!("reading {}", file.display()))?;
    let mut clean = true;
    for f in lint::lint(&src) {
        clean = false;
        println!("{}:{}: error: {}", file.display(), f.line, f.message);
    }
    if let Some(dir) = dir.filter(|d| d.join(skill::HARDENED_YAML).exists()) {
        let errors = policy::check_dir(dir)?;
        report(dir, &errors);
        clean &= errors.is_empty();
    }
    Ok(clean)
}

fn report(dir: &Path, errors: &[String]) {
    for e in errors {
        println!("{}: error: {e}", dir.display());
    }
}
