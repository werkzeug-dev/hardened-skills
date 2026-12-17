// SPDX-License-Identifier: Apache-2.0
//! `amboss-run`: run a hardened skill's agent in a sandbox and review its changes as one patch.
//! The isolated profile of contract 0.1.0, as far as this runtime provides it.
//!
//! Harness-free: the caller (a harness integration) starts the agent and tells amboss what the
//! agent needs; amboss names no harness.
//!
//! 1. [`Prepared::new`] verifies the skill, resolves its grants and clones the project
//!    copy-on-write without what the skill may not read. Show [`Prepared::summary`], check
//!    [`Prepared::consent`], record it with [`Prepared::agree`].
//! 2. [`Prepared::start`] wraps the caller's [`Launch`] in Seatbelt behind the egress proxy and
//!    starts the broker. The caller registers [`Running::servers`] as the agent's MCP servers,
//!    routes its tool hook to [`gate::check`], and runs [`Running::launch`].
//! 3. [`Running::finish`] compares the clone with the project; [`Finished::apply`] on approval.
//!
//! ponytail: macOS (Seatbelt) only; Linux (bubblewrap) comes next.

pub mod gate;
pub mod mcp;
pub mod proxy;
pub mod review;
pub mod sandbox;
pub mod session;
pub mod tools;
pub mod workspace;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::{BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::mpsc;
use std::thread::JoinHandle;

use amboss_core::{consent, policy, skill};
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

pub use sandbox::AgentAccess;
use workspace::{Grants, Roots, Workspace};

/// A program to start: what the caller hands over and gets back wrapped. `env` is the complete
/// environment: start the program with exactly these variables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub env: Vec<(String, String)>,
}

/// The agent the caller starts, described without naming it.
#[derive(Debug, Clone)]
pub struct Agent {
    /// The agent's binary; it and its directory become readable.
    pub program: PathBuf,
    /// Hosts the agent itself needs (its model API, its sign-in).
    pub hosts: Vec<String>,
    pub access: AgentAccess,
    /// The agent uses the user's own agent state or login rather than a folder and credential of
    /// its own; the run is then not isolated (I3/I5).
    pub shares_user_state: bool,
    /// The caller routes the agent's tool calls to [`gate::check`] and blocks what it denies.
    /// Both session and sandboxed runs require this flag.
    pub checks_tools: bool,
}

/// What the caller decides for a run.
#[derive(Debug, Clone)]
pub struct Options {
    /// The directory the user works in; `$WORK_DIR`, and its repository is `$REPO_ROOT`.
    pub project: PathBuf,
    /// Where consent records and `$SKILL_STATE` folders live.
    pub state_root: PathBuf,
    /// The program that serves [`tools::serve`] and its leading arguments. amboss appends the
    /// gate configuration's path and, for a stand-in, `--mcp <server>`.
    pub tools: (PathBuf, Vec<String>),
    /// The user's MCP servers by name; every server the skill uses must be here.
    pub servers: BTreeMap<String, mcp::Server>,
    /// Where the skills a skill lists are, by name (for example from an approved toolbox). Names
    /// missing here are looked up next to the skill (registry layout).
    pub skills: BTreeMap<String, PathBuf>,
    /// Someone can answer the skill's questions (`asks: true`) during the run.
    pub interactive: bool,
    /// Let a skill that asks run without anyone to answer, on assumptions it states.
    pub assume: bool,
    /// Extra paths the sandbox may read for unusual tool setups; forbidden targets stay hidden.
    pub allow_read: Vec<PathBuf>,
    /// Read-only forge tokens for the agent's environment (for example `GH_TOKEN`); never the
    /// user's own login.
    pub forge_tokens: Vec<(String, String)>,
}

/// The user's answer to a confirmation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Yes,
    /// Yes, and the same for the rest of the run.
    Always,
    No,
}

/// How the broker reaches the user while the agent runs. Called from the broker's thread.
pub trait Ui: Send + Sync {
    /// Ask the user to allow what `question` describes; `always` offers [`Answer::Always`].
    /// `None` when nobody can answer.
    fn confirm(&self, question: &str, always: bool) -> Option<Answer>;
    /// Put the skill's question to the user; `None` when nobody can answer.
    fn ask(&self, question: &str) -> Option<String>;
}

const GITHUB_HOSTS: &[&str] = &[
    "github.com",
    "api.github.com",
    "uploads.github.com",
    "codeload.github.com",
    "objects.githubusercontent.com",
    "raw.githubusercontent.com",
];
/// Package registries by the manifest that selects them.
const REGISTRY_HOSTS: &[(&str, &[&str])] = &[
    (
        "package.json",
        &["registry.npmjs.org", "registry.yarnpkg.com"],
    ),
    (
        "Cargo.toml",
        &["crates.io", "index.crates.io", "static.crates.io"],
    ),
    ("pyproject.toml", &["pypi.org", "files.pythonhosted.org"]),
    ("requirements.txt", &["pypi.org", "files.pythonhosted.org"]),
    ("go.mod", &["proxy.golang.org", "sum.golang.org"]),
];

/// A run that is set up but not started: the private copy exists, consent is the caller's.
#[derive(Debug)]
pub struct Prepared {
    skill: Skill,
    roots: Roots,
    grants: Grants,
    servers: BTreeMap<String, mcp::Server>,
    helpers: Helpers,
    network: Vec<String>,
    unmet: Vec<String>,
    hidden_history: bool,
    record: Value,
    consent_file: PathBuf,
    agent: Agent,
    opts: Options,
    run_dir: PathBuf,
    ws: Workspace,
    tmp: tempfile::TempDir,
}

impl Prepared {
    /// Verify the hardened skill in `skill_dir` and set up its private copy of the project.
    pub fn new(skill_dir: &Path, agent: Agent, opts: Options) -> Result<Self> {
        if !agent.checks_tools {
            bail!("the reference runtime requires a harness that checks all tool calls");
        }
        if !cfg!(target_os = "macos") {
            bail!("amboss runs skills on macOS for now (Seatbelt); Linux (bubblewrap) is planned");
        }
        let skill = Skill::load(skill_dir)?;
        let name = &skill.name;
        refuse_unsupported(&skill)?;
        if policy::context(&skill.manifest) == "conversation" {
            bail!(
                "{name} works in the user's conversation (context: conversation), which an isolated \
run does not have; use a `session::Session` instead"
            );
        }
        if policy::asks(&skill.manifest) && !opts.interactive && !opts.assume {
            bail!(
                "{name} asks the user questions while it works, and nobody can answer during this \
run; run it interactively, or let it proceed on assumptions it states"
            );
        }
        let mut roots = Roots::detect(&opts.project)?;
        roots.skill_state = state_dir(&opts.state_root, &skill, roots.project());
        roots.output = format!("output/{name}");
        let grants = Grants::resolve(skill.caps(), &roots)?;
        let servers = user_servers(&skill, &opts.servers)?;

        let tmp = tempfile::Builder::new().prefix("amboss-run-").tempdir()?;
        let run_dir = tmp.path().canonicalize()?;
        for dir in ["tmp", "agent-tmp", "cache"] {
            std::fs::create_dir_all(run_dir.join(dir))?;
        }
        let staged = run_dir.join("skill");
        copy_dir(&skill.dir, &staged)?;
        if Skill::load(&staged)?.manifest != skill.manifest {
            bail!("skill changed during preparation");
        }
        let helpers = provide_skills(&skill, &opts.skills, Some(&run_dir.join("skills")))?;
        let ws = workspace::prepare(&roots, &grants, &run_dir.join("ws"))?;
        workspace::stage_temp(&roots, &grants, &run_dir.join("tmp"))?;

        let network = allowed_hosts(&grants, &roots, &agent.hosts);
        let hidden_history = ws.git && history_has_hidden(&ws, &grants);
        let unmet = unmet(&agent, hidden_history);
        let record = json!({
            "capabilities": skill.caps(),
            "context": policy::context(&skill.manifest),
            "activation": policy::activation(&skill.manifest),
            "asks": policy::asks(&skill.manifest),
            "signer": null,
            "manifest": skill::manifest_digest(&staged)?,
            "instructions": skill::digest(skill.manifest["files"].to_string().as_bytes()),
            "skills": helpers.digests,
            "roots": roots.project(),
            "enforcement": "not isolated",
            "runtime": {"disclosure": policy::disclosure_routes(skill.caps()), "agent": agent.settings(), "network": network, "allow_read": opts.allow_read,
                "tools": skill::digest(json!(opts.tools).to_string().as_bytes()), "assume": opts.assume, "interactive": opts.interactive,
                "forge_variables": opts.forge_tokens.iter().map(|(key,_)| key).collect::<Vec<_>>(),
                "work_dir": roots.work_dir, "home": roots.home, "temp": roots.temp, "limits": unmet},
            "mcp": servers.iter().map(|(n, s)| (n.clone(), s.identity())).collect::<BTreeMap<_, _>>(),
        });
        let consent_file = opts.state_root.join("consent").join(format!(
            "{}.json",
            short_id(
                name,
                &format!("{}\n{}", skill.identity, roots.project().display())
            )
        ));
        Ok(Self {
            skill,
            roots,
            grants,
            servers,
            helpers,
            network,
            unmet,
            hidden_history,
            record,
            consent_file,
            agent,
            opts,
            run_dir,
            ws,
            tmp,
        })
    }

    /// The skill's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.skill.name
    }

    /// The skills this skill lists that the run provides, by name, with their folder in the run.
    /// The caller MAY register them with the agent's own skill mechanism; the instructions also
    /// point the agent at their `SKILL.md`.
    #[must_use]
    pub fn skills(&self) -> Vec<(String, PathBuf)> {
        self.helpers
            .available
            .iter()
            .map(|(name, _, dir)| (name.clone(), dir.clone()))
            .collect()
    }

    /// Status of each contract requirement before launch. The harness must
    /// establish any unverified properties independently.
    #[must_use]
    pub fn enforcement(&self) -> BTreeMap<&'static str, &'static str> {
        let mut checks = BTreeMap::from([
            ("I1", "unverified"),
            ("I2", "unverified"),
            ("I3", "unverified"),
            ("I4", "unverified"),
            ("I5", "unverified"),
            ("I6", "unverified"),
            ("I7", "unverified"),
            ("I8", "unverified"),
            ("I9", "unverified"),
            ("I10", "unverified"),
            ("I11", "unverified"),
        ]);
        if !self.ws.git {
            checks.insert("I8", "verified");
        }
        if self.agent.shares_user_state || self.agent.access.keychain {
            checks.insert("I3", "failed");
            checks.insert("I5", "failed");
        }
        if !self.agent.hosts.is_empty() || self.grants.has("run", "install") {
            checks.insert("I4", "failed");
        }
        if self.hidden_history {
            checks.insert("I8", "failed");
        }
        checks
    }

    /// Identity, risk, grants with resolved paths, what is confirmed, and the enforcement level:
    /// what the user sees before agreeing.
    #[must_use]
    pub fn summary(&self) -> String {
        let mut text = describe(
            &self.skill,
            &self.roots,
            &self.network,
            &self.helpers,
            &self.servers,
            (false, &self.unmet),
            !self.opts.forge_tokens.is_empty(),
        );
        if self.disclosure_routes().contains(&"shared agent proxy") {
            text.push_str("\n  warning  child processes can send local data to the agent hosts");
        }
        let _ = write!(text, "\n  checks   {}", json!(self.enforcement()));
        let _ = write!(
            text,
            "\n  agent    {}\n  extra reads  {}",
            self.agent.settings(),
            json!(self.opts.allow_read)
        );
        let _ = write!(
            text,
            "\n  copy     {} files the skill may not read are hidden",
            self.ws.hidden
        );
        text
    }

    /// What consent this run needs, compared with what the user agreed to before in this project
    /// (README "Consent"). A first run asks.
    #[must_use]
    pub fn consent(&self) -> consent::Change {
        crate::check_consent(&self.consent_file, &self.record)
    }

    /// Record that the user agreed to this run's grants.
    pub fn agree(&self) -> Result<()> {
        crate::save_consent(&self.consent_file, &self.record, &self.disclosure_routes())
    }

    /// Declared external routes combined with local access.
    #[must_use]
    pub fn disclosure_routes(&self) -> Vec<&'static str> {
        let mut routes = policy::disclosure_routes(self.skill.caps());
        if !self.agent.hosts.is_empty() && policy::local_access(self.skill.caps()) {
            routes.push("shared agent proxy");
        }
        routes
    }

    /// Record explicit approval for both the grants and possible disclosure.
    pub fn agree_with_disclosure(&self) -> Result<()> {
        crate::save_consent(&self.consent_file, &self.record, &[])
    }

    /// The agent's instructions: the task, the run's rules and the skill.
    #[must_use]
    pub fn instructions(&self, task: &str) -> String {
        prompt(
            &self.skill.name,
            task,
            &self.skill.body,
            &self.run_dir.join("skill"),
            &self.helpers,
            (self.can_ask(), self.assumed()),
        )
    }

    fn can_ask(&self) -> bool {
        policy::asks(&self.skill.manifest) && self.opts.interactive && !self.opts.assume
    }

    fn assumed(&self) -> bool {
        policy::asks(&self.skill.manifest) && !self.can_ask()
    }

    /// Start the run: the egress proxy, the broker (which reaches the user through `ui`), and
    /// `launch` wrapped in the sandbox. `launch.cwd` is replaced by the private copy's working
    /// directory. Fails unless the user agreed ([`Self::agree`]) to these grants.
    #[allow(clippy::too_many_lines)] // one linear sequence; splitting it hides the order
    pub fn start(mut self, launch: Launch, ui: Arc<dyn Ui>) -> Result<Running> {
        if launch.program.canonicalize()? != self.agent.program.canonicalize()? {
            bail!("launch program differs from the approved agent");
        }
        let assumed = self.assumed();
        if let consent::Change::Ask(why) = self.consent() {
            bail!(
                "{} needs the user's consent first ({})",
                self.skill.name,
                why.join("; ")
            );
        }
        if self.grants.state_read {
            std::fs::create_dir_all(&self.roots.skill_state)?;
            self.roots.skill_state = self.roots.skill_state.canonicalize()?;
        }
        let proxy = proxy::start(
            self.network
                .iter()
                .filter(|h| !h.starts_with("localhost:"))
                .cloned()
                .collect(),
        )?;
        let run_dir = self.run_dir.clone();
        let gate_file = run_dir.join("gate.json");
        let cfg = gate::Config {
            caps: self.skill.caps().clone(),
            context: policy::context(&self.skill.manifest).to_string(),
            workspace: self.ws.root.clone(),
            network: self.network.clone(),
            log: run_dir.join("gate.log"),
            broker: run_dir.join("broker.sock"),
            asks: self.can_ask(),
            session: None,
        };
        std::fs::write(&gate_file, cfg.to_json().to_string())?;

        let (tools_program, tools_args) = &self.opts.tools;
        let tools_program = tools_program
            .canonicalize()
            .with_context(|| format!("the tools server {}", tools_program.display()))?;
        let server = |extra: &[&str]| {
            let mut args = tools_args.clone();
            args.push(gate_file.to_string_lossy().into_owned());
            args.extend(extra.iter().map(|s| (*s).to_string()));
            Launch {
                program: tools_program.clone(),
                args,
                cwd: self.ws.cwd.clone(),
                env: Vec::new(),
            }
        };
        let mut servers = vec![("amboss".to_string(), server(&[]))];
        for name in self.servers.keys() {
            servers.push((name.clone(), server(&["--mcp", name])));
        }

        let mut read = home_access(
            &self.grants,
            &self.roots,
            &[&self.agent.program, &tools_program],
            &self.opts.allow_read,
        );
        let mut write = Vec::new();
        if self.grants.state_read {
            read.push(self.roots.skill_state.clone());
        }
        if self.grants.state_write {
            write.push(self.roots.skill_state.clone());
        }
        let profile = sandbox::profile(&sandbox::Spec {
            home: self.roots.home.clone(),
            workspace: self.ws.root.clone(),
            run_dir: run_dir.clone(),
            read,
            write,
            agent: self.agent.access.clone(),
            fixed: vec![gate_file.clone()],
            proxy_port: proxy.port,
            localhost: self
                .network
                .iter()
                .filter_map(|h| h.strip_prefix("localhost:")?.parse().ok())
                .collect(),
        });
        let profile_file = run_dir.join("sandbox.sb");
        std::fs::write(&profile_file, &profile)?;

        // The caller's variables over the basics; the run's own (proxy, temp, git, gate) last.
        let mut env = base_env();
        env.extend(launch.env);
        env.extend(run_env(
            &run_dir,
            &self.grants,
            &self.roots,
            proxy.port,
            &self.opts.forge_tokens,
        )?);
        let env = last_wins(env);
        let mut args = vec![
            "-f".to_string(),
            profile_file.to_string_lossy().into_owned(),
            launch.program.to_string_lossy().into_owned(),
        ];
        args.extend(launch.args);
        let wrapped = Launch {
            program: PathBuf::from("/usr/bin/sandbox-exec"),
            args,
            cwd: self.ws.cwd.clone(),
            env,
        };

        let original_branches = self
            .grants
            .has("git", "local")
            .then(|| review::branches(&self.ws.root))
            .transpose()?;
        let listener = UnixListener::bind(&cfg.broker)?;
        let shared = Arc::new(Shared {
            name: self.skill.name.clone(),
            cfg,
            ws: self.ws,
            grants: self.grants,
        });
        let mcp = Mcp {
            servers: self.servers,
            clients: BTreeMap::new(),
            cwd: self.roots.project().to_path_buf(),
        };
        listener.set_nonblocking(true)?;
        let (stop, stopped) = mpsc::channel();
        let broker_shared = shared.clone();
        let handle =
            std::thread::spawn(move || broker(&listener, &broker_shared, mcp, &*ui, &stopped));
        Ok(Running {
            original_branches,
            stop,
            launch: wrapped,
            servers,
            shared,
            handle,
            proxy,
            roots: self.roots,
            assumed,
            run_dir,
            tmp: self.tmp,
        })
    }
}

/// What the broker thread and the run share.
#[derive(Debug)]
struct Shared {
    name: String,
    cfg: gate::Config,
    ws: Workspace,
    grants: Grants,
}

/// A started run. The caller runs [`Self::launch`] and then calls [`Self::finish`].
#[derive(Debug)]
pub struct Running {
    original_branches: Option<review::Branches>,
    /// The agent's launch, wrapped in the sandbox, in the private copy.
    pub launch: Launch,
    /// MCP servers to register with the agent, by name: `amboss` (outward actions, questions)
    /// and a stand-in for each of the user's servers the skill uses, under that server's name.
    pub servers: Vec<(String, Launch)>,
    shared: Arc<Shared>,
    handle: JoinHandle<Result<()>>,
    stop: mpsc::Sender<()>,
    proxy: proxy::Proxy,
    roots: Roots,
    assumed: bool,
    run_dir: PathBuf,
    tmp: tempfile::TempDir,
}

impl Running {
    /// The agent is done: stop the broker and the proxy, and compare the private copy with the
    /// project.
    pub fn finish(self) -> Result<Finished> {
        drop(self.stop);
        self.handle
            .join()
            .map_err(|_| anyhow::anyhow!("broker panicked"))??;
        let decisions = std::fs::read_to_string(self.run_dir.join("gate.log")).unwrap_or_default();
        let activity = activity(&self.proxy.blocked(), &decisions);
        drop(self.proxy);
        let Shared { ws, grants, .. } =
            Arc::try_unwrap(self.shared).expect("the broker has stopped");
        if let Some(original) = self.original_branches
            && original != review::branches(&ws.origin)?
        {
            bail!("project branches changed during the run. Prepare a new run.");
        }
        let changes = workspace::diff(&ws)?;
        let mut review = review::build(&ws, &grants, changes)?;
        review.temp = workspace::temp_changes(&self.roots, &grants, &self.run_dir.join("tmp"))?;
        review.assumed = self.assumed;
        let run_tmp = self.run_dir.join("tmp");
        let snapshot = review::snapshot(&review, &ws, (&run_tmp, &self.roots.temp))?;
        let diff = review::diffs(&review, &ws, &run_tmp, false)?
            .lines()
            .map(plain)
            .collect::<Vec<_>>()
            .join("\n");
        if snapshot != review::snapshot(&review, &ws, (&run_tmp, &self.roots.temp))? {
            bail!("patch changed while preparing the review");
        }
        Ok(Finished {
            snapshot,
            diff,
            review,
            activity,
            ws,
            grants,
            roots: self.roots,
            run_dir: self.run_dir,
            tmp: self.tmp,
        })
    }
}

/// A finished run: one patch to review.
#[derive(Debug)]
pub struct Finished {
    snapshot: review::Snapshot,
    diff: String,
    review: review::Review,
    activity: String,
    ws: Workspace,
    grants: Grants,
    roots: Roots,
    run_dir: PathBuf,
    tmp: tempfile::TempDir,
}

impl Finished {
    /// Nothing to apply.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.review.is_empty()
    }

    /// Blocked hosts, denied actions, then what changed and what was dropped.
    #[must_use]
    pub fn summary(&self) -> String {
        format!("{}{}", self.activity, review::summary(&self.review))
    }

    /// New commits and the diffs of the files that would be applied.
    #[must_use]
    pub fn diffs(&self, color: bool) -> String {
        if color {
            return self
                .diff
                .lines()
                .map(|line| match line.as_bytes().first() {
                    Some(b'+') => format!("\x1b[32m{line}\x1b[0m\n"),
                    Some(b'-') => format!("\x1b[31m{line}\x1b[0m\n"),
                    _ => format!("{line}\n"),
                })
                .collect();
        }
        self.diff.clone()
    }

    /// Apply the patch to the user's project.
    pub fn apply(&self) -> Result<()> {
        review::apply(
            &self.review,
            &self.ws,
            &self.grants,
            (&self.run_dir.join("tmp"), &self.roots.temp),
            &self.snapshot,
        )
    }

    /// Keep the run directory (private copy, logs, sandbox profile) instead of deleting it.
    #[must_use]
    pub fn keep(self) -> PathBuf {
        self.tmp.keep()
    }
}

/// Later entries replace earlier ones with the same name.
fn last_wins(env: Vec<(String, String)>) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for (k, v) in env {
        out.retain(|(key, _)| *key != k);
        out.push((k, v));
    }
    out
}

/// The broker: outside the sandbox, answers the tools server's requests. Outward actions and MCP
/// calls are checked again here against the grants (the run can write files the tools server
/// reads), confirmed with the user and run with the user's credentials; questions go to the user.
fn broker(
    listener: &UnixListener,
    shared: &Shared,
    mut mcp: Mcp,
    ui: &dyn Ui,
    stopped: &mpsc::Receiver<()>,
) -> Result<()> {
    while matches!(stopped.try_recv(), Err(mpsc::TryRecvError::Empty)) {
        let mut stream = match listener.accept() {
            Ok((socket, _)) => socket,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                let _ = stopped.recv_timeout(std::time::Duration::from_millis(20));
                continue;
            }
            Err(e) => return Err(e.into()),
        };
        stream.set_nonblocking(false)?;
        let timeout = std::time::Duration::from_secs(5);
        let Ok(socket) = stream.try_clone() else {
            continue;
        };
        if stream.set_write_timeout(Some(timeout)).is_err() {
            continue;
        }
        let Ok(line) = mcp::frame(
            &mut BufReader::new(socket),
            std::time::Instant::now() + timeout,
        ) else {
            continue;
        };
        let request: Value = serde_json::from_slice(&line).unwrap_or(Value::Null);
        let (ok, output) = match request["kind"].as_str() {
            Some("ask") if shared.cfg.asks => {
                match ui.ask(request["question"].as_str().unwrap_or("")) {
                    Some(answer) => (true, answer),
                    None => (
                        false,
                        "nobody can answer; state your assumption instead".into(),
                    ),
                }
            }
            Some("outward") => {
                let argv: Vec<String> = request["argv"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|a| a.as_str().map(str::to_owned))
                    .collect();
                outward(shared, ui, &argv)
            }
            Some("mcp-list") => mcp.list(&shared.cfg, request["server"].as_str().unwrap_or("")),
            Some("mcp-call") => mcp.call(
                (shared, ui),
                request["server"].as_str().unwrap_or(""),
                request["tool"].as_str().unwrap_or(""),
                &request["arguments"],
            ),
            _ => (false, "unknown request".into()),
        };
        let _ = writeln!(stream, "{}", json!({ "ok": ok, "output": output }));
    }
    Ok(())
}

/// Everything about the skill being run.
#[derive(Debug)]
struct Skill {
    name: String,
    body: String,
    dir: PathBuf,
    manifest: Value,
    /// The canonical directory it was loaded from (with `name`, the skill's identity).
    identity: String,
}

impl Skill {
    fn load(dir: &Path) -> Result<Self> {
        let errors = policy::check_dir(dir)?;
        if !errors.is_empty() {
            bail!(
                "{} does not verify:\n  {}",
                dir.display(),
                errors.join("\n  ")
            );
        }
        let skill_md = std::fs::read_to_string(dir.join(skill::SKILL_MD))?;
        let fm = skill::frontmatter(&skill_md)?;
        let name = fm["name"].as_str().unwrap_or_default().to_string();
        // Agent Skills names; the name becomes paths (`$OUTPUT_DIR`, state) and consent text.
        if name.is_empty()
            || !name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            bail!(
                "{}: the skill's name must be lowercase letters, digits and hyphens",
                dir.display()
            );
        }
        let manifest = skill::manifest(dir)?;
        // README "Identity": where it was loaded from, never the claimed `source`. In the registry
        // layout (`<name>/<version>/`) the identity is `<name>/`, so an upgrade keeps its consent
        // record and state; its changed digest still asks again.
        let dir = dir.canonicalize()?;
        let version = dir
            .file_name()
            .and_then(|v| v.to_str())
            .is_some_and(|v| v.starts_with(|c: char| c.is_ascii_digit()));
        let at = match dir.parent() {
            Some(p) if version && p.file_name().is_some_and(|n| n == name.as_str()) => p,
            _ => &dir,
        };
        Ok(Self {
            body: skill::split(&skill_md)?.1.to_string(),
            identity: at.display().to_string(),
            name,
            dir,
            manifest,
        })
    }

    fn caps(&self) -> &Value {
        &self.manifest["capabilities"]
    }
}

/// Refuse what the contract allows but amboss cannot do yet, rather than do it halfway.
pub(crate) fn refuse_unsupported(skill: &Skill) -> Result<()> {
    let why = policy::unsupported(skill.caps());
    if why.is_empty() {
        Ok(())
    } else {
        bail!(
            "amboss cannot run {} yet:\n  {}",
            skill.name,
            why.join("\n  ")
        )
    }
}

/// The user's servers for the skill's `via: mcp` services. A missing server refuses the skill,
/// unless its service is optional: then the service is skipped.
pub(crate) fn user_servers(
    skill: &Skill,
    available: &BTreeMap<String, mcp::Server>,
) -> Result<BTreeMap<String, mcp::Server>> {
    let name = &skill.name;
    let mut servers = BTreeMap::new();
    for (server, optional) in mcp::granted_servers(skill.caps()) {
        if server == "amboss" {
            bail!("{name} uses an MCP server named `amboss`, which is amboss's own");
        }
        match available.get(&server) {
            Some(config) => {
                servers.insert(server, config.clone());
            }
            None if optional => {}
            None => bail!("{name} uses the MCP server `{server}`, which is not available"),
        }
    }
    Ok(servers)
}

fn check_consent(path: &Path, record: &Value) -> consent::Change {
    match std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
    {
        Some(before) => consent::change(&before, record),
        None => consent::Change::Ask(vec![
            "no valid consent for this skill in this project".into(),
        ]),
    }
}

fn save_consent(path: &Path, record: &Value, unapproved: &[&str]) -> Result<()> {
    if !unapproved.is_empty() {
        bail!(
            "local data can leave through {}. Obtain explicit approval before calling agree_with_disclosure",
            unapproved.join(", ")
        );
    }
    let dir = path.parent().context("missing consent directory")?;
    std::fs::create_dir_all(dir)?;
    let file = tempfile::NamedTempFile::new_in(dir)?;
    serde_json::to_writer(file.as_file(), record)?;
    file.persist(path)?;
    Ok(())
}

fn state_dir(root: &Path, skill: &Skill, project: &Path) -> PathBuf {
    let id = |bytes: &[u8]| skill::digest(bytes)["sha256:".len()..].to_string();
    root.join("skills")
        .join(id(project.as_os_str().as_encoded_bytes()))
        .join(short_id(&skill.name, &skill.identity))
}

impl Agent {
    fn settings(&self) -> Value {
        json!({"program": self.program, "hosts": self.hosts, "checks_tools": self.checks_tools,
            "shares_user_state": self.shares_user_state, "read": self.access.read,
            "write": self.access.write, "hide": self.access.hide, "protect": self.access.protect,
            "keychain": self.access.keychain})
    }
}

/// `<name>-<first 12 hex digits of sha256(key)>`.
fn short_id(name: &str, key: &str) -> String {
    let digest = skill::digest(key.as_bytes());
    let safe: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    format!("{safe}-{}", &digest["sha256:".len().."sha256:".len() + 12])
}

/// Requirements of the isolated profile this run does not meet, in words.
fn unmet(agent: &Agent, hidden_history: bool) -> Vec<String> {
    let mut out = vec![
        "I4: the agent and its children share one proxy.".to_string(),
        "I11: the harness must stop all child processes.".to_string(),
    ];
    if agent.shares_user_state || agent.access.keychain {
        out.push(
            "I3/I5: the agent uses the user's own agent state or login, so the run can change \
agent configuration and reach the login"
                .to_string(),
        );
    }
    if hidden_history {
        out.push(
            "I8: the repository's history contains files this skill may not read (git can show \
them)"
                .into(),
        );
    }
    out
}

/// Whether any path in the project's history is one the skill may not read.
fn history_has_hidden(ws: &Workspace, grants: &Grants) -> bool {
    let Ok(out) = Command::new("git")
        .arg("-C")
        .arg(&ws.origin)
        .args(["log", "--all", "--format=", "--name-only", "-z"])
        .output()
    else {
        return true;
    };
    if !out.status.success() {
        return true;
    }
    String::from_utf8_lossy(&out.stdout)
        .split('\0')
        .filter(|l| !l.is_empty())
        .any(|p| policy::forbidden(p, false) || !grants.sees(p))
}

/// The basics every program expects, from the caller's own environment.
fn base_env() -> Vec<(String, String)> {
    [
        "PATH", "HOME", "USER", "LOGNAME", "SHELL", "LANG", "LC_ALL", "TERM",
    ]
    .iter()
    .filter_map(|k| Some(((*k).to_string(), std::env::var(k).ok()?)))
    .collect()
}

/// What the run sets over the agent's environment: proxy, private temp and caches, private git
/// and forge config, scoped forge tokens, the gate's configuration.
fn run_env(
    run_dir: &Path,
    grants: &Grants,
    roots: &Roots,
    port: u16,
    forge_tokens: &[(String, String)],
) -> Result<Vec<(String, String)>> {
    let mut env: Vec<(String, String)> = Vec::new();
    let mut set = |k: &str, v: &Path| env.push((k.to_string(), v.to_string_lossy().into_owned()));
    let proxy = PathBuf::from(format!("http://127.0.0.1:{port}"));
    for key in [
        "HTTPS_PROXY",
        "HTTP_PROXY",
        "ALL_PROXY",
        "https_proxy",
        "http_proxy",
        "all_proxy",
    ] {
        set(key, &proxy);
    }
    let local = Path::new("localhost,127.0.0.1");
    set("NO_PROXY", local);
    set("no_proxy", local);
    set("TMPDIR", &run_dir.join("tmp"));
    // zsh writes heredocs to $TMPPREFIX (default /tmp/zsh), not $TMPDIR.
    set("TMPPREFIX", &run_dir.join("agent-tmp/zsh"));
    // Caches the run fills stay in the run: shared caches are code other builds run later.
    let cache = run_dir.join("cache");
    for (key, dir) in [
        ("XDG_CACHE_HOME", ""),
        ("npm_config_cache", "npm"),
        ("npm_config_store_dir", "pnpm-store"),
        ("YARN_CACHE_FOLDER", "yarn"),
        ("BUN_INSTALL_CACHE_DIR", "bun"),
        ("PIP_CACHE_DIR", "pip"),
        ("UV_CACHE_DIR", "uv"),
        ("GOCACHE", "go-build"),
    ] {
        set(key, &cache.join(dir));
    }
    set("CARGO_HOME", &cargo_home(run_dir, roots, grants)?);
    if grants.has("run", "install") {
        set("GOMODCACHE", &cache.join("go-mod"));
    }
    // Git: the user's identity, no global configuration (credential helpers, hooks, aliases).
    let gitconfig = run_dir.join("gitconfig");
    let mut config = String::from("[commit]\n\tgpgsign = false\n[tag]\n\tgpgsign = false\n");
    for key in ["user.name", "user.email"] {
        if let Ok(out) = Command::new("git").args(["config", "--get", key]).output() {
            let value = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !value.is_empty() {
                let (section, field) = key.split_once('.').expect("dotted key");
                let _ = write!(config, "[{section}]\n\t{field} = {value}\n");
            }
        }
    }
    std::fs::write(&gitconfig, config)?;
    set("GIT_CONFIG_GLOBAL", &gitconfig);
    set("GIT_CONFIG_NOSYSTEM", Path::new("1"));
    set("GIT_TERMINAL_PROMPT", Path::new("0"));
    set("GH_CONFIG_DIR", &run_dir.join("gh"));
    set("GH_PROMPT_DISABLED", Path::new("1"));
    set(gate::GATE_ENV, &run_dir.join("gate.json"));
    // Scoped, read-only forge tokens the caller provides; never the user's own login.
    env.extend(forge_tokens.iter().cloned());
    Ok(env)
}

/// A private `CARGO_HOME` that sees the user's registry read-only (offline builds keep working),
/// or a copy-on-write clone of it when the skill may install dependencies.
fn cargo_home(run_dir: &Path, roots: &Roots, grants: &Grants) -> Result<PathBuf> {
    let ours = run_dir.join("cargo");
    std::fs::create_dir_all(&ours)?;
    let theirs = roots.home.join(".cargo");
    for name in ["registry", "git", "bin", "config.toml", "config"] {
        let src = theirs.join(name);
        if !src.exists() {
            continue;
        }
        if grants.has("run", "install") && matches!(name, "registry" | "git") {
            copy_dir(&src, &ours.join(name))?;
        } else {
            std::os::unix::fs::symlink(&src, ours.join(name))?;
        }
    }
    Ok(ours)
}

fn outward(shared: &Shared, ui: &dyn Ui, argv: &[String]) -> (bool, String) {
    let Shared {
        name,
        cfg,
        ws,
        grants,
    } = shared;
    if !matches!(gate::decide_argv(cfg, argv), gate::Decision::Confirm(_)) {
        return (false, "not an outward action this skill may take".into());
    }
    let shown = argv.iter().map(|a| plain(a)).collect::<Vec<_>>().join(" ");
    let question =
        format!("{name} wants to run this outside the sandbox, with your credentials:\n{shown}");
    match ui.confirm(&question, false) {
        Some(Answer::Yes | Answer::Always) => {}
        Some(Answer::No) => return (false, "the user declined this outward action".into()),
        None => {
            return (
                false,
                "outward actions need confirmation, but there is no terminal to ask on".into(),
            );
        }
    }
    let result = match amboss_core::command::program_name(&argv[0]) {
        "git" => review::push(ws, grants, argv),
        "gh" | "glab" => review::forge(ws, argv),
        other => Err(anyhow::anyhow!(
            "amboss cannot run `{other}` outside the sandbox"
        )),
    };
    match result {
        Ok(out) => (true, out),
        Err(e) => (false, format!("{e:#}")),
    }
}

/// The user's MCP servers the skill uses, started on first use outside the sandbox.
struct Mcp {
    servers: BTreeMap<String, mcp::Server>,
    clients: BTreeMap<String, mcp::Client>,
    /// Where servers start: the project itself, as they would from the agent.
    cwd: PathBuf,
}

impl Mcp {
    fn client(&mut self, server: &str) -> Result<&mut mcp::Client> {
        if !self.clients.contains_key(server) {
            let config = self
                .servers
                .get(server)
                .with_context(|| format!("the MCP server {server} is not available"))?;
            let client = mcp::Client::start(config, &self.cwd)?;
            self.clients.insert(server.to_string(), client);
        }
        Ok(self.clients.get_mut(server).expect("inserted"))
    }

    /// The server's tools the skill is granted, for the gate standing in for it.
    fn list(&mut self, cfg: &gate::Config, server: &str) -> (bool, String) {
        let result = self.client(server).and_then(mcp::Client::tools);
        match result {
            Ok(tools) => {
                let granted: Vec<Value> = tools
                    .into_iter()
                    .filter(|t| {
                        granted_mcp(
                            cfg,
                            &format!("{server}/{}", t["name"].as_str().unwrap_or("")),
                        )
                    })
                    .collect();
                (true, Value::from(granted).to_string())
            }
            Err(e) => (false, format!("{e:#}")),
        }
    }

    /// One call: checked against the grants (held here, not in the run's writable gate config),
    /// confirmed, then run.
    fn call(
        &mut self,
        (shared, ui): (&Shared, &dyn Ui),
        server: &str,
        tool: &str,
        arguments: &Value,
    ) -> (bool, String) {
        let (name, cfg) = (&shared.name, &shared.cfg);
        let full = format!("{server}/{tool}");
        if !granted_mcp(cfg, &full) {
            return (
                false,
                format!("the MCP tool {full} is not granted to this skill"),
            );
        }
        // ponytail: no vendor profiles and no classification at consent yet, so every call is
        // unclassified: outward, confirmed each time, and refused for a read-only service.
        if !mcp_writes(cfg, server, tool) {
            return (
                false,
                format!(
                    "{full} is not classified as a read, and this skill declares only read access \
to its service"
                ),
            );
        }
        let shown = serde_json::to_string_pretty(arguments).unwrap_or_default();
        let question = format!(
            "{name} wants to call the MCP tool {} outside the sandbox, with these arguments:\n{}",
            plain(&full),
            shown.lines().map(plain).collect::<Vec<_>>().join("\n")
        );
        match ui.confirm(&question, false) {
            Some(Answer::Yes | Answer::Always) => {}
            Some(Answer::No) => {
                return (false, format!("the user declined the call to {full}"));
            }
            None => {
                return (
                    false,
                    "MCP calls need confirmation, but there is no terminal to ask on".into(),
                );
            }
        }
        match self.client(server).and_then(|c| c.call(tool, arguments)) {
            Ok(result) => (true, result.to_string()),
            Err(e) => (false, format!("{e:#}")),
        }
    }
}

fn granted_mcp(cfg: &gate::Config, full: &str) -> bool {
    full.split_once('/')
        .is_some_and(|(server, tool)| policy::mcp_grant(&cfg.caps, server, tool).is_some())
}

/// Whether the service granting `server/tool` declares more than `read` access. When it does
/// not, only calls classified as reads are allowed.
fn mcp_writes(cfg: &gate::Config, server: &str, tool: &str) -> bool {
    policy::mcp_grant(&cfg.caps, server, tool).is_some_and(|id| {
        policy::strings(&cfg.caps["services"][id]["access"])
            .iter()
            .any(|a| a != "read")
    })
}

/// Blocked hosts and every decision that was not an allow, one per line.
fn activity(blocked: &BTreeMap<String, usize>, decisions: &str) -> String {
    let mut out = String::new();
    if !blocked.is_empty() {
        let list: Vec<String> = blocked.iter().map(|(h, n)| format!("{h} ({n})")).collect();
        let _ = writeln!(out, "Blocked network: {}", list.join(", "));
    }
    for line in decisions.lines() {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let outcome = v["outcome"].as_str().unwrap_or("");
        if outcome != "allow" {
            let msg = v["message"].as_str().unwrap_or("");
            let msg = msg.lines().next().unwrap_or("");
            let sep = if msg.is_empty() { "" } else { " — " };
            let _ = writeln!(
                out,
                "{outcome}: {}{sep}{msg}",
                v["summary"].as_str().unwrap_or("")
            );
        }
    }
    out
}

fn prompt(
    name: &str,
    task: &str,
    body: &str,
    skill_dir: &Path,
    helpers: &Helpers,
    (can_ask, assumed): (bool, bool),
) -> String {
    let dir = skill_dir.to_string_lossy();
    // Skills name their own folder with the variable of the agent they were written for.
    let body = body
        .replace("${CLAUDE_SKILL_DIR}", &dir)
        .replace("$SKILL_DIR", &dir);
    let mut others = String::new();
    if !helpers.available.is_empty() {
        others.push_str(
            "- Other skills you may use: read a skill's SKILL.md and follow it when the task calls for \
it. Here they run with this skill's permissions, not their own.\n",
        );
        for (skill, desc, path) in &helpers.available {
            let _ = writeln!(others, "  - {skill}: {desc} ({}/SKILL.md)", path.display());
        }
    }
    if !helpers.unavailable.is_empty() {
        let _ = writeln!(
            others,
            "- Not available here: {}. Do without them, or say in your answer that the user should \
run them in their own session.",
            helpers.unavailable.join("; ")
        );
    }
    let questions = if can_ask {
        format!(
            "- Where the instructions say to ask or confirm, ask the user with the `{}` tool of the \
`amboss` MCP server and wait for the answer. Keep questions short and few.\n",
            gate::ASK
        )
    } else if assumed {
        "- Nobody will answer questions during this run: the user chose to let you proceed on \
assumptions. Where the instructions say to ask or confirm, decide yourself and state every \
assumption you make in your final answer.\n"
            .to_string()
    } else {
        "- You cannot ask the user questions during this run. Where the instructions say to ask, make \
the most reasonable assumption and list your assumptions in your final answer.\n"
            .to_string()
    };
    format!(
        "You are running the hardened skill `{name}` in a sandbox. Follow the skill's instructions \
below to do the task.\n\nTask: {task}\n\nEnvironment:\n\
- Your working directory is a private copy of the user's project that contains only what this skill \
may read. Your changes come back to the user as one patch to review; changes outside what the skill \
may write are dropped.\n\
- The skill's own files are in {dir}. Read them when the instructions refer to them.\n\
- Network access is limited to the hosts the skill declares.\n\
- Outward actions (git push, forge writes such as comments, labels or pull requests) do not work \
with the shell here. Run each one alone with the `{outward}` tool of the `amboss` MCP server; the \
user confirms it and it runs with their credentials.\n\
{questions}\
- If a tool use is denied, the message says why; adapt instead of retrying the same thing.\n\
{others}\n<skill name=\"{name}\">\n{body}\n</skill>\n",
        outward = gate::OUTWARD
    )
}

/// Skills listed in `skills`, as far as this run can provide them.
#[derive(Debug, Default)]
struct Helpers {
    /// (name, description, directory in the run).
    available: Vec<(String, String, PathBuf)>,
    /// "name (why)".
    unavailable: Vec<String>,
    /// Name → manifest digest each available skill resolved to (for the consent record).
    digests: BTreeMap<String, String>,
}

/// Copy the listed skills next to the run. They are looked up beside the skill being run:
/// `<registry>/<name>/<version>/` (highest version) or `<dir>/<name>/`. Pinned entries must
/// match their manifest digest; unpinned ones must come from the same source repository.
fn provide_skills(
    skill: &Skill,
    known: &BTreeMap<String, PathBuf>,
    into: Option<&Path>,
) -> Result<Helpers> {
    let mut helpers = Helpers::default();
    let our_repo = skill.manifest["source"]["repo"].as_str();
    for entry in skill.manifest["skills"].as_array().into_iter().flatten() {
        let entry = entry.as_str().unwrap_or_default();
        let name = policy::skill_name(entry);
        let pin = entry.split_once('@').map(|(_, d)| d);
        let mut unavailable = |why: &str| helpers.unavailable.push(format!("{name} ({why})"));
        let Some(dir) = known
            .get(name)
            .cloned()
            .or_else(|| find_skill(&skill.dir, name))
        else {
            unavailable("not found");
            continue;
        };
        let Ok(other) = Skill::load(&dir) else {
            unavailable("does not verify");
            continue;
        };
        if refuse_unsupported(&other).is_err() {
            unavailable("needs what amboss cannot provide yet");
            continue;
        }
        let digest = skill::manifest_digest(&dir)?;
        match pin {
            Some(pin) if pin != digest => {
                unavailable("does not match its pinned digest");
                continue;
            }
            None if our_repo.is_none() || other.manifest["source"]["repo"].as_str() != our_repo => {
                unavailable("comes from another source; pin it to use it");
                continue;
            }
            _ => {}
        }
        if into.is_some() && policy::context(&other.manifest) == "conversation" {
            unavailable("needs the user's conversation");
            continue;
        }
        if other.name != name
            || other.caps() != skill.caps()
            || policy::asks(&other.manifest) != policy::asks(&skill.manifest)
            || policy::context(&other.manifest) != policy::context(&skill.manifest)
            || other.manifest.get("skills").is_some()
            || ["read", "write"]
                .iter()
                .flat_map(|k| policy::strings(&other.caps()[k]))
                .any(|p| p.starts_with("$SKILL_STATE") || p.starts_with("$OUTPUT_DIR"))
        {
            unavailable("needs a separate permission boundary");
            continue;
        }
        // An isolated run gets copies inside the run; a session reads them in place.
        let dst = match into {
            Some(into) => {
                std::fs::create_dir_all(into)?;
                let dst = into.join(name);
                copy_dir(&dir, &dst)?;
                if Skill::load(&dst)?.manifest != other.manifest
                    || skill::manifest_digest(&dst)? != digest
                {
                    bail!("helper changed during preparation");
                }
                dst
            }
            None => dir.clone(),
        };
        let desc = skill::frontmatter(&std::fs::read_to_string(dir.join(skill::SKILL_MD))?)?
            ["description"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        helpers.digests.insert(name.to_string(), digest);
        helpers.available.push((name.to_string(), desc, dst));
    }
    Ok(helpers)
}

fn find_skill(skill_dir: &Path, name: &str) -> Option<PathBuf> {
    let parent = skill_dir.parent()?;
    lookup(parent, name).or_else(|| lookup(parent.parent()?, name))
}

/// `<dir>/<name>/` or, in registry layout, the highest `<dir>/<name>/<version>/`.
fn lookup(dir: &Path, name: &str) -> Option<PathBuf> {
    let flat = dir.join(name);
    if flat.join(skill::SKILL_MD).is_file() {
        return Some(flat);
    }
    std::fs::read_dir(&flat)
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.join(skill::SKILL_MD).is_file())
        .max_by_key(|p| version_key(p))
}

/// `1.10.0` sorts after `1.9.0`.
fn version_key(path: &Path) -> Vec<u64> {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .split(['.', '-'])
        .map(|part| part.parse().unwrap_or(0))
        .collect()
}

/// Identity, risk, grants with resolved paths, what is confirmed, and the enforcement level.
#[allow(clippy::too_many_lines)] // one linear sequence; splitting it hides the order
fn describe(
    skill: &Skill,
    roots: &Roots,
    network: &[String],
    helpers: &Helpers,
    servers: &BTreeMap<String, mcp::Server>,
    (session, unmet): (bool, &[String]),
    forge_token: bool,
) -> String {
    let caps = skill.caps();
    let list = |field: &str| -> Vec<String> {
        caps[field]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect()
    };
    let resolve = |path: &str| -> String {
        let (root, rest) = path.split_once('/').unwrap_or((path, ""));
        let base = match root {
            "$REPO_ROOT" => roots.repo_root.clone().unwrap_or_default(),
            "$WORK_DIR" => roots.work_dir.clone(),
            "$USER_HOME" => roots.home.clone(),
            "$TEMP_DIR" => roots.temp.clone(),
            "$SKILL_STATE" => roots.skill_state.clone(),
            "$OUTPUT_DIR" => roots.project().join(&roots.output),
            _ => return path.to_string(),
        };
        let abs = if rest.is_empty() {
            base
        } else {
            base.join(rest)
        };
        abs.display().to_string()
    };
    let mut lines = vec![format!(
        "amboss: {} ({}, unsigned)",
        skill.name, skill.identity
    )];
    let source = &skill.manifest["source"];
    if let Some(repo) = source["repo"].as_str() {
        let path = source["path"].as_str().unwrap_or_default();
        lines.push(format!("  source   {repo} {path} (claimed, unverified)"));
    }
    let asks = if policy::asks(&skill.manifest) {
        ", asks you questions"
    } else {
        ""
    };
    let activation = if policy::activation(&skill.manifest) == "session" {
        "; while on, its instructions apply to everything the agent does in the session"
    } else {
        ""
    };
    lines.push(format!(
        "  risk     {} ({}{asks}{activation})",
        policy::risk_class(&skill.manifest),
        policy::context(&skill.manifest)
    ));
    let write = list("write");
    for path in list("read").iter().filter(|p| !write.contains(p)) {
        lines.push(format!("  read     {}", resolve(path)));
    }
    for path in &write {
        let how = if session {
            "direct session change"
        } else if path.starts_with("$SKILL_STATE") {
            "kept between runs, not reviewed"
        } else if path.starts_with("$TEMP_DIR") || path.starts_with("$OUTPUT_DIR") {
            "new files only, reviewed"
        } else {
            "reviewed as a patch"
        };
        lines.push(format!("  change   {} ({how})", resolve(path)));
    }
    for field in ["git", "run", "tools"] {
        let values = list(field);
        if !values.is_empty() {
            lines.push(format!("  {field:<8} {}", values.join(", ")));
        }
    }
    let hosts: Vec<&str> = network
        .iter()
        .map(String::as_str)
        .filter(|h| *h != "localhost")
        .collect();
    if hosts.contains(&"public") {
        let others: Vec<&str> = hosts
            .iter()
            .copied()
            .filter(|h| *h != "public" && h.contains(':'))
            .collect();
        let also = if others.is_empty() {
            String::new()
        } else {
            format!(", and {}", others.join(", "))
        };
        lines.push(format!(
            "  network  any public host{also} (any host on the internet can receive data from the \
skill)"
        ));
    } else if !hosts.is_empty() {
        lines.push(format!(
            "  network  {} (each can receive data from the skill)",
            hosts.join(", ")
        ));
    }
    if list("network").iter().any(|h| h == "localhost") {
        lines.push(
            "  note     localhost is not granted: amboss cannot limit it to servers the skill \
starts"
                .into(),
        );
    }
    if !list("provider").is_empty() {
        lines.push(
            "  provider search (the queries leave the sandbox for the search service)".into(),
        );
    }
    let forge = policy::strings(&caps["services"]["forge"]["access"]);
    if !forge.is_empty() {
        lines.push(format!(
            "  forge    {} on this repository's forge",
            forge.join(", ")
        ));
        if !forge_token {
            lines.push(
                "  note     forge reads have no credential: provide a read-only token for this \
repository"
                    .into(),
            );
        }
    }
    let outward: Vec<&str> = [
        ("git", "push", "git push"),
        ("forge", "write", "forge writes"),
        ("run", "agents", "sub-agents"),
    ]
    .iter()
    .filter(|(f, v, _)| policy::has(caps, f, v))
    .map(|(_, _, label)| *label)
    .collect();
    if !outward.is_empty() {
        lines.push(format!("  confirm  {} (each time)", outward.join(", ")));
    }
    for (id, service) in policy::services(caps) {
        let Some(server) = service["via"]["mcp"].as_str() else {
            continue;
        };
        let via = servers.get(server).map_or_else(
            || "skipped: not configured".to_string(),
            mcp::Server::identity,
        );
        let access = policy::strings(&service["access"]);
        let calls = if access.iter().all(|a| a == "read") {
            "calls not classified as reads are refused"
        } else {
            "calls not classified as reads are confirmed each time"
        };
        lines.push(format!(
            "  service  {id}: {} via the MCP server {server} (`{via}`); {}; {calls}",
            policy::strings(&service["tools"]).join(", "),
            access.join(", ")
        ));
    }
    if let Some(rationale) = skill.manifest["rationale"].as_object() {
        for (field, why) in rationale {
            lines.push(format!(
                "  why      {field}: {:?} (the author's words)",
                why.as_str().unwrap_or_default()
            ));
        }
    }
    if !helpers.available.is_empty() {
        let names: Vec<&str> = helpers
            .available
            .iter()
            .map(|(n, _, _)| n.as_str())
            .collect();
        lines.push(format!(
            "  uses     {} (with this skill's grants)",
            names.join(", ")
        ));
    }
    for reason in &helpers.unavailable {
        lines.push(format!("  skipped  {reason}"));
    }
    let routes = policy::disclosure_routes(caps);
    if !routes.is_empty() {
        lines.push(format!(
            "  warning  local data can leave through {}. Approval covers these routes.",
            routes.join(", ")
        ));
    }
    lines.push("  level    not isolated".into());
    for reason in unmet {
        lines.push(format!("           {reason}"));
    }
    // Author text (names, ids, tools, paths, source, rationale) is in these lines: one line each.
    lines
        .iter()
        .map(|l| plain(l))
        .collect::<Vec<_>>()
        .join("\n")
}

/// `s` as single-line plain text: control, bidirectional and invisible characters escaped
/// (README "Author text").
fn plain(s: &str) -> String {
    s.chars()
        .map(|c| {
            let hidden = c.is_control()
                || matches!(c, '\u{061c}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
                    | '\u{2060}'..='\u{2069}' | '\u{feff}');
            if hidden {
                c.escape_unicode().to_string()
            } else {
                c.to_string()
            }
        })
        .collect()
}

/// Hosts the skill may reach: `host` (port 443), `host:port` or `localhost:port`.
fn allowed_hosts(grants: &Grants, roots: &Roots, agent_hosts: &[String]) -> Vec<String> {
    let mut hosts: Vec<String> = agent_hosts.to_vec();
    hosts.extend(
        grants.caps["network"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|h| h.as_str().map(str::to_owned)),
    );
    hosts.retain(|h| h != "localhost");
    let forge = grants.has("forge", "read");
    if forge && let Some(host) = remote_host(roots.project()) {
        if host == "github.com" {
            hosts.extend(GITHUB_HOSTS.iter().map(|s| (*s).to_string()));
        } else {
            hosts.push(host);
        }
    }
    if grants.has("run", "install") {
        // The project's package managers, by their manifests at the root; all if none is found.
        let found: Vec<&&[&str]> = REGISTRY_HOSTS
            .iter()
            .filter(|(manifest, _)| roots.project().join(manifest).exists())
            .map(|(_, hosts)| hosts)
            .collect();
        let registries = if found.is_empty() {
            REGISTRY_HOSTS.iter().map(|(_, h)| h).collect()
        } else {
            found
        };
        hosts.extend(
            registries
                .into_iter()
                .flat_map(|h| h.iter().map(|s| (*s).to_string())),
        );
    }
    hosts.sort();
    hosts.dedup();
    hosts
}

/// Host of the `origin` remote: `https://host/...` or `git@host:...`.
fn remote_host(repo: &Path) -> Option<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["remote", "get-url", "origin"])
        .output()
        .ok()?;
    let url = String::from_utf8(out.stdout).ok()?;
    let url = url.trim();
    let rest = url
        .split_once("://")
        .map_or_else(|| url.split_once('@').map_or(url, |(_, r)| r), |(_, r)| r);
    let host = rest.split(['/', ':']).next()?;
    let host = host.rsplit('@').next()?;
    (!host.is_empty()).then(|| host.to_lowercase())
}

/// Paths outside the system the agent and its tools may read: the agent's and the tools
/// server's binaries, tools on `PATH` with their install and config directories, toolchains for
/// skills that run code, the caller's extra paths, and `$USER_HOME` grants. Forbidden targets
/// inside stay hidden (the sandbox denies them after these allows).
fn home_access(
    grants: &Grants,
    roots: &Roots,
    binaries: &[&Path],
    extra: &[PathBuf],
) -> Vec<PathBuf> {
    let home = &roots.home;
    let code = grants.has("run", "project-code") || grants.has("run", "install");
    let mut read: Vec<PathBuf> = Vec::new();
    // The agent and the gate, wherever they are installed. Versioned installs
    // (e.g. ~/.local/share/<agent>/versions/x) need their directory.
    for bin in binaries {
        read.push((*bin).to_path_buf());
        if let Some(parent) = bin.parent() {
            read.push(parent.to_path_buf());
        }
    }
    // Tools on PATH that live in the home directory, with their install and config directories
    // (`~/.local/lib/kache/shims` → `~/.local/lib/kache` and `~/.config/kache`).
    for dir in std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()) {
        if !dir.starts_with(home) || dir == *home {
            continue;
        }
        if (dir.ends_with("bin") || dir.ends_with("shims"))
            && let Some(tool) = dir.parent().filter(|t| t != home)
        {
            if let Some(name) = tool.file_name() {
                read.push(home.join(".config").join(name));
            }
            read.push(tool.to_path_buf());
        }
        read.push(dir);
    }
    // The caller's additions for unusual setups; never part of a skill.
    read.extend(extra.iter().filter(|p| *p != home).cloned());
    if code {
        let rel = |list: &[&str]| -> Vec<PathBuf> { list.iter().map(|p| home.join(p)).collect() };
        read.extend(rel(&[
            ".cargo",
            ".rustup",
            ".nvm",
            ".bun",
            ".volta",
            ".deno",
            "go",
            ".pyenv",
            ".asdf",
            ".local/share/mise",
            ".config/mise",
            ".local/share/pnpm",
            "Library/pnpm",
        ]));
    }
    read.extend(grants.home_read.iter().cloned());
    let mut read: Vec<PathBuf> = read
        .into_iter()
        .filter(|p| {
            !p.strip_prefix(home)
                .is_ok_and(|r| policy::forbidden(&r.to_string_lossy(), true))
        })
        .filter_map(|p| p.canonicalize().ok())
        .collect();
    read.sort();
    read.dedup();
    read
}

fn copy_dir(src: &Path, dst: &Path) -> Result<()> {
    let ok = Command::new("cp")
        .args(["-c", "-R", "-p"])
        .arg(src)
        .arg(dst)
        .status()?
        .success();
    if !ok {
        bail!("could not copy {}", src.display());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompt_embeds_skill() {
        let helpers = Helpers {
            available: vec![("tdd".into(), "Test first.".into(), "/run/skills/tdd".into())],
            unavailable: vec!["grilling (needs the user's conversation)".into()],
            digests: BTreeMap::new(),
        };
        let p = prompt(
            "demo",
            "fix it",
            "Read ${CLAUDE_SKILL_DIR}/ref.md",
            Path::new("/run/skill"),
            &helpers,
            (true, false),
        );
        assert!(p.contains("  - tdd: Test first. (/run/skills/tdd/SKILL.md)"));
        assert!(p.contains("Not available here: grilling (needs the user's conversation)."));
        assert!(p.contains("Task: fix it"));
        assert!(p.contains("Read /run/skill/ref.md"));
        assert!(p.contains("the `ask` tool of the `amboss` MCP server"));
        assert!(p.contains("the `outward` tool of the `amboss` MCP server"));
        assert!(p.contains("<skill name=\"demo\">"));
    }

    /// A hardened skill `name` in `dir` with these manifest lines (`capabilities` and more).
    fn make_skill(dir: &Path, name: &str, manifest: &str) -> Result<Skill> {
        std::fs::create_dir_all(dir)?;
        let md = skill::with_manifest(
            &format!("---\nname: {name}\ndescription: Test.\n---\nDo it.\n"),
            &format!(
                "version: \"0.1.0\"\n{manifest}files: {{}}\nhardened-by: {{ tool: \"test\" }}\n"
            ),
        )?;
        std::fs::write(dir.join(skill::SKILL_MD), md)?;
        amboss_core::harden::pin(dir)?;
        Skill::load(dir)
    }

    #[test]
    fn identity_is_the_location_and_author_text_is_escaped() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let manifest = "context: \"conversation\"\nsource: {\"repo\": \"https://github.com/o/r\", \
\"path\": \"skills/x\", \"commit\": \"0123456789abcdef0123456789abcdef01234567\", \
\"license\": \"MIT\"}\ncapabilities: {\"write\": [\"$OUTPUT_DIR/**\"], \"run\": [\"agents\"]}\n";
        let mut a = make_skill(&root.join("a/demo"), "demo", manifest).unwrap();
        let b = make_skill(&root.join("b/demo"), "demo", manifest).unwrap();
        // The same claimed source from another place is another skill.
        assert_ne!(short_id("demo", &a.identity), short_id("demo", &b.identity));
        assert!(make_skill(&root.join("c"), "Demo", "capabilities: {}\n").is_err());
        // Versions of one registry skill share an identity.
        let v1 = make_skill(&root.join("reg/demo/1.0.0"), "demo", manifest).unwrap();
        let v2 = make_skill(&root.join("reg/demo/1.1.0"), "demo", manifest).unwrap();
        assert_eq!(v1.identity, v2.identity);
        // Author text that got past validation still renders on one line.
        a.manifest["source"]["path"] = json!("skills/x\u{202e}\nlevel isolated");

        let roots = Roots {
            home: root.join("home"),
            work_dir: root.join("p"),
            repo_root: Some(root.join("p")),
            temp: root.join("t"),
            skill_state: root.join("s"),
            output: "output/demo".into(),
        };
        let text = describe(
            &a,
            &roots,
            &[],
            &Helpers::default(),
            &BTreeMap::new(),
            (false, &[]),
            true,
        );
        assert!(text.contains(
            "  source   https://github.com/o/r skills/x\\u{202e}\\u{a}level isolated (claimed, \
unverified)"
        ));
        assert!(text.contains("\\u{202e}") && !text.contains('\u{202e}'));
        assert_eq!(text.lines().filter(|l| l.starts_with("level")).count(), 0);
        assert!(text.contains(&format!("{}/output/demo/**", root.join("p").display())));
        assert!(text.contains("confirm  sub-agents"));
        assert!(!text.contains("network"), "{text}");
    }

    #[test]
    fn state_is_scoped_and_helpers_cannot_inherit_different_grants() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let helper = make_skill(&root.join("helper"), "helper", "capabilities: {}\n").unwrap();
        let digest = skill::manifest_digest(&helper.dir).unwrap();
        let main = make_skill(
            &root.join("main"),
            "main",
            &format!(
                "capabilities: {{\"write\":[\"$WORK_DIR/**\"]}}\nskills: [\"helper@{digest}\"]\n"
            ),
        )
        .unwrap();
        assert_ne!(
            state_dir(root, &main, Path::new("/a")),
            state_dir(root, &main, Path::new("/b"))
        );
        let helpers = provide_skills(&main, &BTreeMap::new(), None).unwrap();
        assert_eq!(
            helpers.unavailable,
            ["helper (needs a separate permission boundary)"]
        );
        assert!(helpers.available.is_empty());
    }

    #[test]
    fn unsupported_helpers_and_spend_are_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        make_skill(
            &root.join("helper"),
            "helper",
            "capabilities: {\"network\": [\"*.example.com\"]}\n",
        )
        .unwrap();
        let main = make_skill(
            &root.join("main"),
            "main",
            "capabilities: {}\nskills: [\"helper\"]\n",
        )
        .unwrap();
        let helpers = provide_skills(&main, &BTreeMap::new(), None).unwrap();
        assert!(helpers.available.is_empty(), "{:?}", helpers.available);
        assert_eq!(
            helpers.unavailable,
            ["helper (needs what amboss cannot provide yet)"]
        );

        let spend = make_skill(
            &root.join("spend"),
            "spend",
            "capabilities: {\"services\": {\"gh\": {\"access\": [\"read\", \"spend\"], \"via\": \
{\"mcp\": \"github\"}, \"tools\": [\"run\"]}}}\n",
        )
        .unwrap();
        let err = refuse_unsupported(&spend).unwrap_err().to_string();
        assert!(err.contains("spend needs a budget"), "{err}");
    }

    struct Recorder(std::sync::Mutex<Vec<(String, bool)>>);

    impl Ui for Recorder {
        fn confirm(&self, question: &str, always: bool) -> Option<Answer> {
            self.0.lock().unwrap().push((question.to_string(), always));
            Some(Answer::No)
        }
        fn ask(&self, _: &str) -> Option<String> {
            None
        }
    }

    #[test]
    fn mcp_calls_are_refused_or_confirmed_each_time() {
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().canonicalize().unwrap();
        let caps = json!({ "services": {
            "gh": { "access": ["read", "write"], "via": { "mcp": "github" }, "tools": ["create_issue"] },
            "chat": { "access": ["read"], "via": { "mcp": "slack" }, "tools": ["search"] }
        } });
        let roots = Roots {
            home: p.join("home"),
            work_dir: p.clone(),
            repo_root: Some(p.clone()),
            temp: p.join("t"),
            skill_state: p.join("s"),
            output: "output/x".into(),
        };
        let shared = Shared {
            name: "x".into(),
            cfg: gate::Config::from_json(&json!({
                "caps": caps, "workspace": p, "network": [], "log": "/dev/null", "broker": "/dev/null"
            }))
            .unwrap(),
            ws: Workspace {
                origin: p.clone(),
                root: p.clone(),
                cwd: p.clone(),
                baseline: BTreeMap::new(),
                git: false,
                hidden: 0,
            },
            grants: Grants::resolve(&caps, &roots).unwrap(),
        };
        let ui = Recorder(std::sync::Mutex::new(Vec::new()));
        let mut mcp = Mcp {
            servers: BTreeMap::new(),
            clients: BTreeMap::new(),
            cwd: p.clone(),
        };
        // A read-only service: an unclassified call is refused without asking.
        let (ok, _) = mcp.call((&shared, &ui), "slack", "search", &json!({}));
        assert!(!ok && ui.0.lock().unwrap().is_empty());
        // A service that writes: confirmed, never "always", arguments escaped.
        let (ok, _) = mcp.call(
            (&shared, &ui),
            "github",
            "create_issue",
            &json!({ "title": "a\u{202e}b" }),
        );
        let asked = ui.0.lock().unwrap();
        assert!(!ok && asked.len() == 1 && !asked[0].1);
        assert!(asked[0].0.contains("\\u{202e}") && !asked[0].0.contains('\u{202e}'));
    }

    #[test]
    fn short_ids_are_stable() {
        assert_eq!(short_id("tdd", "x"), short_id("tdd", "x"));
        assert_ne!(short_id("tdd", "x"), short_id("tdd", "y"));
        assert!(short_id("a/b", "x").starts_with("a_b-"));
    }
}
