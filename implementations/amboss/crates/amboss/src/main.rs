// SPDX-License-Identifier: Apache-2.0
//! `amboss`: harden Agent Skills and check them against the contract. Running them is the
//! `amboss-run` library's job, driven by a harness integration.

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
    /// Verify hardened directories and report permissions without running any skill.
    Inspect {
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Emit a JSON array, including failures.
        #[arg(long)]
        json: bool,
        /// Fail if local access and external routes are both declared.
        #[arg(long)]
        deny_disclosure: bool,
        /// Fail if the reference runtime lacks a requested feature.
        #[arg(long)]
        require_support: bool,
    },
    /// Lint skills. Hardened skills (with `hardened` frontmatter) are also checked against the contract.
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
    /// Re-pin file digests in the `hardened` frontmatter after editing a hardened skill.
    ///
    /// Capabilities stay as they are: if the edit changes what the skill needs, update them too.
    Pin {
        /// Hardened skill directory.
        skill: PathBuf,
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
        Command::Inspect {
            paths,
            json,
            deny_disclosure,
            require_support,
        } => Ok(inspect(&paths, json, deny_disclosure, require_support)),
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
    // A manifest whose frontmatter fails the strict parse is still checked, so the error shows.
    let hardened = skill::frontmatter(&src).is_ok_and(|fm| fm.get(skill::HARDENED).is_some())
        || skill::split(&src).is_ok_and(|(fm, _)| {
            fm.lines()
                .any(|l| l.starts_with("hardened:") || l.starts_with("\"hardened\""))
        });
    if let Some(dir) = dir.filter(|_| hardened) {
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

fn inspect(paths: &[PathBuf], machine: bool, deny: bool, require: bool) -> bool {
    let mut reports = Vec::new();
    let mut success = true;
    for path in paths {
        let label = path.to_string_lossy().escape_debug().to_string();
        let checked = policy::check_dir(path).and_then(|errors| {
            anyhow::ensure!(errors.is_empty(), "{}", errors.join(", "));
            Ok((skill::manifest(path)?, skill::manifest_digest(path)?))
        });
        let mut row = json!({"path": path.to_string_lossy(), "policy_pass":false, "integrity": "failed", "publisher": "unverified",
            "enforcement": "none"});
        match checked {
            Err(error) => {
                success = false;
                row["error"] = json!(error.to_string());
                if !machine {
                    println!("{label}  FAILED  {}", error.to_string().escape_debug());
                }
            }
            Ok((m, digest)) => {
                let caps = &m["capabilities"];
                let routes = policy::disclosure_routes(caps);
                let missing = policy::unsupported(caps);
                let risk = policy::risk_class(&m);
                let context = policy::context(&m);
                let pass = (routes.is_empty() || !deny) && (missing.is_empty() || !require);
                success &= pass;
                row["manifest_digest"] = json!(digest);
                row["integrity"] = json!("verified");
                row["policy_pass"] = json!(pass);
                row["context"] = json!(context);
                row["risk"] = json!(risk);
                row["capabilities"] = caps.clone();
                row["unsupported"] = json!(missing);
                row["disclosure_routes"] = json!(routes);
                if !machine {
                    println!(
                        "{label}  requested context {context}  risk {risk}  integrity verified"
                    );
                    println!("  manifest  {digest}");
                    println!("  grants  {caps}");
                    if !routes.is_empty() {
                        println!("  local data can leave through {}", routes.join(", "));
                    }
                    for reason in missing {
                        println!("  unsupported  {reason:?}");
                    }
                    if !pass {
                        println!("  FAILED policy");
                    }
                }
            }
        }
        reports.push(row);
    }
    if machine {
        println!("{}", json!(reports));
    } else {
        println!("Static inspection only. Publisher unverified. No permissions enforced.");
    }
    success
}
