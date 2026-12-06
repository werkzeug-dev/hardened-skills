// SPDX-License-Identifier: AGPL-3.0-or-later
//! `amboss run`: run a hardened skill in a sandboxed agent and review its changes as one patch.
//! The isolated profile of contract 0.5.0, as far as this harness provides it.
//!
//! 1. Verify the skill, show its grants, get consent (recorded per skill and project).
//! 2. Clone the project copy-on-write and remove what the skill may not read.
//! 3. Run `claude -p` under Seatbelt: reads confined to the system, the toolchain and the grants;
//!    writes only in the run; network only through the egress proxy; every tool use checked by the
//!    permission gate. Outward actions and the user's MCP servers run outside the sandbox through
//!    the broker, which confirms them with the user.
//! 4. Compare the clone with the project; keep what the capabilities explain, drop the rest.
//! 5. Show one patch, apply it on approval.
//!
//! ponytail: macOS (Seatbelt) and Claude Code only; Linux (bubblewrap) and codex come next.

pub mod gate;
pub mod mcp;
pub mod proxy;
pub mod review;
pub mod sandbox;
pub mod workspace;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::{BufRead, BufReader, IsTerminal, Write};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use amboss_core::{consent, policy, skill};
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

use sandbox::AgentState;
use workspace::{Grants, Roots, Workspace};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Apply {
    /// Ask on the terminal (no terminal: keep the run for later).
    Ask,
    Yes,
    No,
}

#[derive(Debug)]
pub struct Options {
    pub task: String,
    pub apply: Apply,
    /// Keep the run directory (clone, logs, sandbox profile) afterwards.
    pub keep: bool,
    /// Let a skill with `asks: true` run without anyone to answer, on stated assumptions.
    pub assume: bool,
}

/// Hosts every run needs: the agent's own API.
const AGENT_HOSTS: &[&str] = &["api.anthropic.com"];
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
/// Environment variables that authenticate the agent without the keychain.
const AGENT_TOKENS: &[&str] = &["CLAUDE_CODE_OAUTH_TOKEN", "ANTHROPIC_API_KEY"];

/// Everything about the skill being run.
#[derive(Debug)]
struct Skill {
    name: String,
    body: String,
    dir: PathBuf,
    manifest: Value,
    /// `source.repo` + `source.path`, else the name.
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
        let name = fm["name"].as_str().unwrap_or("skill").to_string();
        let manifest = skill::manifest(dir)?;
        let identity = match (
            manifest["source"]["repo"].as_str(),
            manifest["source"]["path"].as_str(),
        ) {
            (Some(repo), Some(path)) => format!("{}/{}", repo.trim_end_matches('/'), path),
            _ => name.clone(),
        };
        Ok(Self {
            body: skill::split(&skill_md)?.1.to_string(),
            name,
            dir: dir.to_path_buf(),
            manifest,
            identity,
        })
    }

    fn caps(&self) -> &Value {
        &self.manifest["capabilities"]
    }
}

/// Run `skill_dir` (a hardened skill) on `task` in the current directory.
#[allow(clippy::too_many_lines)] // one linear sequence; splitting it hides the order
pub fn run(skill_dir: &Path, opts: &Options) -> Result<()> {
    if !cfg!(target_os = "macos") {
        bail!("amboss run needs macOS for now (Seatbelt); Linux support via bubblewrap is planned");
    }
    let skill = Skill::load(skill_dir)?;
    let name = skill.name.clone();
    if policy::context(&skill.manifest) == "conversation" {
        bail!(
            "{name} works in your conversation (context: conversation), which an isolated run does \
not have. Use it from your agent harness instead; `amboss run` is for isolated skills."
        );
    }
    let tty = std::io::stdin().is_terminal();
    let asks = policy::asks(&skill.manifest);
    if asks && !tty && !opts.assume {
        bail!(
            "{name} asks you questions while it works, and there is no terminal to answer on. Run it \
in a terminal, or pass --assume to let it proceed on assumptions it states."
        );
    }
    let can_ask = asks && tty && !opts.assume;

    let claude = which("claude").context(
        "`claude` (Claude Code) is not on PATH; amboss run uses it as the skill's agent",
    )?;
    let state_root = state_root()?;
    let mut roots = Roots::detect()?;
    roots.skill_state = state_root
        .join("skills")
        .join(short_id(&skill.name, &skill.identity));
    let grants = Grants::resolve(skill.caps(), &roots)?;
    let servers = mcp::resolve(skill.caps(), &roots.home, roots.project())?;
    let agent_state = if AGENT_TOKENS.iter().any(|k| std::env::var_os(k).is_some()) {
        "private"
    } else {
        "shared"
    };

    let tmp = tempfile::Builder::new().prefix("amboss-run-").tempdir()?;
    let run_dir = tmp.path().canonicalize()?;
    for dir in ["tmp", "agent-tmp", "cache", "agent"] {
        std::fs::create_dir_all(run_dir.join(dir))?;
    }
    let skill_copy = run_dir.join("skill");
    copy_dir(&skill.dir, &skill_copy)?;
    let helpers = provide_skills(&skill, &run_dir.join("skills"))?;
    let ws = workspace::prepare(&roots, &grants, &run_dir.join("ws"))?;
    workspace::stage_temp(&roots, &grants, &run_dir.join("tmp"))?;

    let network = allowed_hosts(&grants, &roots);
    let unmet = unmet(agent_state, &ws, &grants);
    let enforcement = if unmet.is_empty() {
        "isolated"
    } else {
        "not isolated"
    };
    eprintln!(
        "{}",
        describe(
            &skill,
            &roots,
            &network,
            &helpers,
            &servers,
            (enforcement, &unmet)
        )
    );
    let record = json!({
        "capabilities": skill.caps(),
        "context": policy::context(&skill.manifest),
        "asks": asks,
        "signer": null,
        "instructions": skill::digest(skill.manifest["files"].to_string().as_bytes()),
        "skills": helpers.digests,
        "roots": roots.project(),
        "enforcement": enforcement,
        "mcp": servers.iter().map(|(n, s)| (n.clone(), s.identity())).collect::<BTreeMap<_, _>>(),
    });
    let consent_file = state_root.join("consent").join(format!(
        "{}.json",
        short_id(
            &name,
            &format!("{}\n{}", skill.identity, roots.project().display())
        )
    ));
    get_consent(&name, &consent_file, &record, tty, opts.apply == Apply::Yes)?;

    if grants.state_read {
        std::fs::create_dir_all(&roots.skill_state)?;
        roots.skill_state = roots.skill_state.canonicalize()?;
    }
    let proxy = proxy::start(
        network
            .iter()
            .filter(|h| !h.starts_with("localhost:"))
            .cloned()
            .collect(),
    )?;
    let gate_cfg = gate::Config {
        caps: skill.caps().clone(),
        context: policy::context(&skill.manifest).to_string(),
        workspace: ws.root.clone(),
        network: network.clone(),
        mcp_read_only: Vec::new(),
        log: run_dir.join("gate.log"),
        broker: run_dir.join("broker.sock"),
        asks: can_ask,
    };
    let exe = write_gate(&run_dir, &gate_cfg, servers.keys())?;
    let agent = if agent_state == "private" {
        AgentState::Private(run_dir.join("agent"))
    } else {
        AgentState::Shared
    };
    let mut read = home_access(&grants, &roots, &[&exe, &claude]);
    let mut write = Vec::new();
    if grants.state_read {
        read.push(roots.skill_state.clone());
    }
    if grants.state_write {
        write.push(roots.skill_state.clone());
    }
    let profile = sandbox::profile(&sandbox::Spec {
        home: roots.home.clone(),
        workspace: ws.root.clone(),
        run_dir: run_dir.clone(),
        read,
        write,
        agent: agent.clone(),
        proxy_port: proxy.port,
        localhost: network
            .iter()
            .filter_map(|h| h.strip_prefix("localhost:")?.parse().ok())
            .collect(),
    });
    std::fs::write(run_dir.join("sandbox.sb"), &profile)?;
    let env = agent_env(&run_dir, &grants, &roots, &agent, proxy.port)?;

    eprintln!(
        "amboss: running {name} on a private copy ({} files hidden)",
        ws.hidden
    );
    let listener = UnixListener::bind(&gate_cfg.broker)?;
    let prompt = prompt(
        &name,
        &opts.task,
        &skill.body,
        &skill_copy,
        &helpers,
        (can_ask, asks && opts.assume),
    );
    let (ok, denied) = std::thread::scope(|scope| -> Result<(bool, bool)> {
        let mcp = Mcp {
            servers,
            clients: BTreeMap::new(),
            read_only: Vec::new(),
            cwd: roots.project().to_path_buf(),
        };
        scope.spawn(|| broker(&listener, &name, &gate_cfg, &ws, &grants, mcp));
        let result = run_agent(&claude, &run_dir, &ws, &prompt, &env);
        // Wake the broker so it sees the run is over.
        if let Ok(mut s) = std::os::unix::net::UnixStream::connect(&gate_cfg.broker) {
            let _ = writeln!(s, "{}", json!({ "kind": "stop" }));
        }
        result
    })?;

    let decisions = std::fs::read_to_string(run_dir.join("gate.log")).unwrap_or_default();
    report_activity(&proxy.blocked(), &decisions);

    let changes = workspace::diff(&ws)?;
    let mut review = review::build(&ws, &grants, changes)?;
    review.temp = workspace::temp_changes(&roots, &grants, &run_dir.join("tmp"))?;
    review.assumed = asks && opts.assume;
    if !review.is_empty() {
        review::print_diffs(&review, &ws);
    }
    eprintln!("\n{}", review::summary(&review));
    if !ok {
        eprintln!("amboss: the agent did not finish cleanly; review carefully.");
    }
    if denied {
        eprintln!(
            "amboss: the sandbox blocked a file access (\"Operation not permitted\"). If a tool on your \
machine needs a directory outside the project (a shim, toolchain or its config), allow it with \
AMBOSS_ALLOW_READ=<path>[:<path>…]."
        );
    }

    let apply = !review.is_empty()
        && match opts.apply {
            Apply::Yes => true,
            Apply::No => false,
            Apply::Ask => ask(&format!("Apply to {}?", ws.origin.display())),
        };
    if apply {
        review::apply(&review, &ws, &grants, (&run_dir.join("tmp"), &roots.temp))?;
        eprintln!("amboss: applied.");
    }
    if opts.keep || (!apply && !review.is_empty()) {
        let kept = tmp.keep();
        eprintln!("amboss: run kept at {}", kept.display());
    }
    Ok(())
}

/// `$XDG_STATE_HOME/amboss` or `~/.local/state/amboss`: consent records and skill state.
fn state_root() -> Result<PathBuf> {
    let base = match std::env::var_os("XDG_STATE_HOME") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => {
            PathBuf::from(std::env::var_os("HOME").context("HOME is not set")?).join(".local/state")
        }
    };
    Ok(base.join("amboss"))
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

/// Ask for consent when the record says so (README "Consent"), and record it.
fn get_consent(name: &str, file: &Path, record: &Value, tty: bool, yes: bool) -> Result<()> {
    let before: Option<Value> = std::fs::read_to_string(file)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());
    let reasons = match before.as_ref().map(|b| consent::change(b, record)) {
        Some(consent::Change::None) => return Ok(()),
        Some(consent::Change::Notify(what)) => {
            eprintln!("amboss: since you last agreed, {}.", what.join("; "));
            std::fs::write(file, record.to_string())?;
            return Ok(());
        }
        Some(consent::Change::Ask(what)) => what,
        None => vec!["first run of this skill in this project".to_string()],
    };
    eprintln!("amboss: consent needed ({}).", reasons.join("; "));
    if yes {
        eprintln!("amboss: agreed with --yes.");
    } else if !tty {
        bail!("run {name} once in a terminal to agree to its grants, or pass --yes");
    } else if !ask(&format!("Run {name} with these grants?")) {
        bail!("not run");
    }
    std::fs::create_dir_all(file.parent().expect("consent dir"))?;
    std::fs::write(file, record.to_string())?;
    Ok(())
}

/// Requirements of the isolated profile this run does not meet, in words.
fn unmet(agent_state: &str, ws: &Workspace, grants: &Grants) -> Vec<String> {
    let mut out = Vec::new();
    if agent_state == "shared" {
        out.push(
            "I3/I5: the agent uses your ~/.claude state and keychain login, so the run can change \
agent configuration and reach keychain items (set CLAUDE_CODE_OAUTH_TOKEN from `claude \
setup-token` to isolate it)"
                .to_string(),
        );
    }
    if ws.git && ws.hidden > 0 && history_has_hidden(ws, grants) {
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
        .args(["log", "--all", "--format=", "--name-only"])
        .output()
    else {
        return true;
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.is_empty())
        .any(|p| policy::forbidden(p, false) || !grants.sees(p))
}

/// Write the permission gate's config and the MCP config that starts it; returns the amboss binary.
/// Each MCP server the skill uses gets a gate standing in for it under its own name.
fn write_gate<'a>(
    run_dir: &Path,
    cfg: &gate::Config,
    servers: impl Iterator<Item = &'a String>,
) -> Result<PathBuf> {
    let config = run_dir.join("gate.json");
    std::fs::write(&config, cfg.to_json().to_string())?;
    let exe = std::env::current_exe()?.canonicalize()?;
    let mut entries = serde_json::Map::new();
    entries.insert(
        "amboss".into(),
        json!({ "type": "stdio", "command": exe, "args": ["gate", config] }),
    );
    for name in servers {
        entries.insert(
            name.clone(),
            json!({ "type": "stdio", "command": exe, "args": ["gate", config, "--mcp", name] }),
        );
    }
    std::fs::write(
        run_dir.join("mcp.json"),
        json!({ "mcpServers": entries }).to_string(),
    )?;
    Ok(exe)
}

/// The agent's environment: proxy, private temp and caches, private git and forge config,
/// scoped forge tokens, and the agent's own login.
fn agent_env(
    run_dir: &Path,
    grants: &Grants,
    roots: &Roots,
    agent: &AgentState,
    port: u16,
) -> Result<Vec<(String, String)>> {
    let mut env: Vec<(String, String)> = Vec::new();
    let mut set = |k: &str, v: &Path| env.push((k.to_string(), v.to_string_lossy().into_owned()));
    for key in [
        "PATH", "HOME", "USER", "LOGNAME", "SHELL", "LANG", "LC_ALL", "TERM",
    ] {
        if let Some(v) = std::env::var_os(key) {
            set(key, Path::new(&v));
        }
    }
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
    // The agent's own scratch, apart from the skill's temp directory.
    set("CLAUDE_CODE_TMPDIR", &run_dir.join("agent-tmp"));
    // zsh writes heredocs to $TMPPREFIX (default /tmp/zsh), not $TMPDIR.
    set("TMPPREFIX", &run_dir.join("agent-tmp/zsh"));
    if let AgentState::Private(dir) = agent {
        set("CLAUDE_CONFIG_DIR", dir);
        for key in AGENT_TOKENS {
            if let Some(v) = std::env::var_os(key) {
                set(key, Path::new(&v));
            }
        }
    }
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
    // Scoped, read-only forge tokens the user created for amboss; never their own login.
    for (ours, theirs) in [
        ("AMBOSS_GH_TOKEN", "GH_TOKEN"),
        ("AMBOSS_GITLAB_TOKEN", "GITLAB_TOKEN"),
    ] {
        if let Some(v) = std::env::var_os(ours) {
            set(theirs, Path::new(&v));
        }
    }
    set("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", Path::new("1"));
    set("DISABLE_AUTOUPDATER", Path::new("1"));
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

fn run_agent(
    claude: &Path,
    run_dir: &Path,
    ws: &Workspace,
    prompt: &str,
    env: &[(String, String)],
) -> Result<(bool, bool)> {
    let mut cmd = Command::new("/usr/bin/sandbox-exec");
    cmd.arg("-f")
        .arg(run_dir.join("sandbox.sb"))
        .arg(claude)
        .args(["-p", "--output-format", "stream-json", "--verbose"])
        .args([
            "--setting-sources",
            "",
            "--strict-mcp-config",
            "--no-session-persistence",
        ])
        .arg("--mcp-config")
        .arg(run_dir.join("mcp.json"))
        .args([
            "--permission-prompt-tool",
            &format!("mcp__amboss__{}", gate::TOOL),
        ])
        .args(["--allowedTools", "Read", "Glob", "Grep", "LS", "TodoWrite"])
        .current_dir(&ws.cwd)
        .env_clear()
        .envs(env.iter().map(|(k, v)| (k, v)))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped());
    let mut child = cmd.spawn().context("starting the sandboxed agent")?;
    {
        let mut stdin = child.stdin.take().expect("piped");
        stdin.write_all(prompt.as_bytes())?;
    }
    let stdout = child.stdout.take().expect("piped");
    let mut blocked = false;
    for line in BufReader::new(stdout).lines() {
        blocked |= print_event(&line?);
    }
    Ok((child.wait()?.success(), blocked))
}

/// The broker: outside the sandbox, answers the gate's requests. Outward actions are checked
/// again here against the grants (the run can write the gate's config file), confirmed on the
/// terminal and run with the user's credentials; questions are put to the user.
fn broker(
    listener: &UnixListener,
    name: &str,
    cfg: &gate::Config,
    ws: &Workspace,
    grants: &Grants,
    mut mcp: Mcp,
) {
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        let mut line = String::new();
        if BufReader::new(&stream).read_line(&mut line).is_err() {
            continue;
        }
        let request: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
        let (ok, output) = match request["kind"].as_str() {
            Some("stop") => return,
            Some("ask") if cfg.asks => {
                let question = request["question"].as_str().unwrap_or("");
                match prompt_tty(&format!(
                    "\n\x1b[1mamboss: {name} asks:\x1b[0m\n  {}\n> ",
                    question.replace('\n', "\n  ")
                )) {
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
                outward(name, cfg, ws, grants, &argv)
            }
            Some("mcp-list") => mcp.list(cfg, request["server"].as_str().unwrap_or("")),
            Some("mcp-call") => mcp.call(
                name,
                cfg,
                request["server"].as_str().unwrap_or(""),
                request["tool"].as_str().unwrap_or(""),
                &request["arguments"],
            ),
            _ => (false, "unknown request".into()),
        };
        let _ = writeln!(stream, "{}", json!({ "ok": ok, "output": output }));
    }
}

fn outward(
    name: &str,
    cfg: &gate::Config,
    ws: &Workspace,
    grants: &Grants,
    argv: &[String],
) -> (bool, String) {
    if !matches!(gate::decide_argv(cfg, argv), gate::Decision::Confirm(_)) {
        return (false, "not an outward action this skill may take".into());
    }
    let shown = argv.join(" ");
    let question = format!(
        "\n\x1b[1mamboss: {name} wants to run this outside the sandbox, with your credentials:\x1b[0m\n  {shown}\nAllow? [y/N] "
    );
    match prompt_tty(&question).as_deref().map(str::trim) {
        Some("y" | "Y" | "yes") => {}
        Some(_) => return (false, "the user declined this outward action".into()),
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
    /// `server/tool`s the user let run without confirming, for this run.
    read_only: Vec<String>,
    /// Where servers start: the project itself, as they would from Claude Code.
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
    /// confirmed unless the user marked the tool read-only for this run, then run.
    fn call(
        &mut self,
        name: &str,
        cfg: &gate::Config,
        server: &str,
        tool: &str,
        arguments: &Value,
    ) -> (bool, String) {
        let full = format!("{server}/{tool}");
        if !granted_mcp(cfg, &full) {
            return (
                false,
                format!("the MCP tool {full} is not granted to this skill"),
            );
        }
        if !self.read_only.contains(&full) {
            let shown = serde_json::to_string_pretty(arguments).unwrap_or_default();
            let question = format!(
                "\n\x1b[1mamboss: {name} wants to call the MCP tool {full} outside the sandbox, \
with these arguments:\x1b[0m\n  {}\nAllow? [y/N, a = always for {full} in this run] ",
                shown.replace('\n', "\n  ")
            );
            match prompt_tty(&question).as_deref().map(str::trim) {
                Some("y" | "Y" | "yes") => {}
                Some("a" | "A") => self.read_only.push(full.clone()),
                Some(_) => return (false, format!("the user declined the call to {full}")),
                None => {
                    return (
                        false,
                        "MCP calls need confirmation, but there is no terminal to ask on".into(),
                    );
                }
            }
        }
        match self.client(server).and_then(|c| c.call(tool, arguments)) {
            Ok(result) => (true, result.to_string()),
            Err(e) => (false, format!("{e:#}")),
        }
    }
}

fn granted_mcp(cfg: &gate::Config, full: &str) -> bool {
    cfg.caps["mcp"]
        .as_array()
        .is_some_and(|v| v.iter().any(|t| t == full))
}

/// Print `question` on the terminal and read one line.
fn prompt_tty(question: &str) -> Option<String> {
    let mut tty = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/tty")
        .ok()?;
    write!(tty, "{question}").ok()?;
    let mut line = String::new();
    BufReader::new(tty).read_line(&mut line).ok()?;
    Some(line.trim_end().to_string())
}

/// Print one stream-json event; returns whether a tool hit a sandbox denial.
fn print_event(line: &str) -> bool {
    let Ok(v) = serde_json::from_str::<Value>(line) else {
        return false;
    };
    match v["type"].as_str() {
        Some("user") => {
            return v["message"]["content"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|b| b["type"] == "tool_result")
                .any(|b| b["content"].to_string().contains("Operation not permitted"));
        }
        Some("assistant") => {
            for block in v["message"]["content"].as_array().into_iter().flatten() {
                match block["type"].as_str() {
                    Some("text") => println!("{}", block["text"].as_str().unwrap_or("").trim()),
                    Some("tool_use") => {
                        let input = &block["input"];
                        let what = input["command"]
                            .as_str()
                            .or_else(|| input["file_path"].as_str())
                            .or_else(|| input["pattern"].as_str())
                            .or_else(|| input["url"].as_str())
                            .or_else(|| input["question"].as_str())
                            .unwrap_or("");
                        let first = what.lines().next().unwrap_or("");
                        eprintln!(
                            "  \u{2192} {} {first}",
                            block["name"].as_str().unwrap_or("?")
                        );
                    }
                    _ => {}
                }
            }
        }
        Some("result") if v["is_error"] == true => {
            eprintln!(
                "amboss: agent error: {}",
                v["result"].as_str().unwrap_or("")
            );
        }
        _ => {}
    }
    false
}

fn report_activity(blocked: &BTreeMap<String, usize>, decisions: &str) {
    if !blocked.is_empty() {
        let list: Vec<String> = blocked.iter().map(|(h, n)| format!("{h} ({n})")).collect();
        eprintln!("\nBlocked network: {}", list.join(", "));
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
            eprintln!(
                "{outcome}: {}{sep}{msg}",
                v["summary"].as_str().unwrap_or("")
            );
        }
    }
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
            "- Where the instructions say to ask or confirm, ask the user with the mcp__amboss__{} \
tool and wait for the answer. Keep questions short and few.\n",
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
with Bash here. Run each one alone with the mcp__amboss__{outward} tool; the user confirms it and \
it runs with their credentials.\n\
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
fn provide_skills(skill: &Skill, into: &Path) -> Result<Helpers> {
    let mut helpers = Helpers::default();
    let our_repo = skill.manifest["source"]["repo"].as_str();
    for entry in skill.manifest["skills"].as_array().into_iter().flatten() {
        let entry = entry.as_str().unwrap_or_default();
        let name = policy::skill_name(entry);
        let pin = entry.split_once('@').map(|(_, d)| d);
        let mut unavailable = |why: &str| helpers.unavailable.push(format!("{name} ({why})"));
        let Some(dir) = find_skill(&skill.dir, name) else {
            unavailable("not found next to this skill");
            continue;
        };
        let Ok(other) = Skill::load(&dir) else {
            unavailable("does not verify");
            continue;
        };
        let digest = skill::digest(&std::fs::read(dir.join(skill::HARDENED_YAML))?);
        match pin {
            Some(pin) if pin != digest => {
                unavailable("does not match its pinned digest");
                continue;
            }
            None if other.manifest["source"]["repo"].as_str() != our_repo => {
                unavailable("comes from another source; pin it to use it");
                continue;
            }
            _ => {}
        }
        if policy::context(&other.manifest) == "conversation" {
            unavailable("needs the user's conversation");
            continue;
        }
        std::fs::create_dir_all(into)?;
        let dst = into.join(name);
        copy_dir(&dir, &dst)?;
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

/// Where `amboss run <name>` looks for skills, most specific first.
fn skill_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(roots) = Roots::detect() {
        dirs.push(roots.project().join(".claude/skills"));
        dirs.push(roots.home.join(".claude/skills"));
    }
    if let Some(extra) = std::env::var_os("AMBOSS_SKILLS") {
        dirs.extend(std::env::split_paths(&extra));
    }
    dirs
}

/// Resolve the `skill` argument: an existing path, or a skill name looked up in the project's
/// `.claude/skills`, `~/.claude/skills` and the directories in `AMBOSS_SKILLS`.
pub fn locate(skill: &Path) -> Result<PathBuf> {
    if skill.exists() {
        return Ok(skill.to_path_buf());
    }
    let name = skill.to_string_lossy();
    let dirs = skill_dirs();
    if skill.components().count() == 1
        && let Some(found) = dirs.iter().find_map(|d| lookup(d, &name))
    {
        return Ok(found);
    }
    let searched: Vec<String> = dirs.iter().map(|d| format!("  {}", d.display())).collect();
    bail!(
        "no skill `{name}`: not a path, and not found in\n{}\nPass a skill directory, or add a \
skills directory to AMBOSS_SKILLS.",
        searched.join("\n")
    )
}

/// Identity, risk, grants with resolved paths, what is confirmed, and the enforcement level.
#[allow(clippy::too_many_lines)] // one linear sequence; splitting it hides the order
fn describe(
    skill: &Skill,
    roots: &Roots,
    network: &[String],
    helpers: &Helpers,
    servers: &BTreeMap<String, mcp::Server>,
    (level, unmet): (&str, &[String]),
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
    let asks = if policy::asks(&skill.manifest) {
        ", asks you questions"
    } else {
        ""
    };
    lines.push(format!(
        "  risk     {} (isolated{asks})",
        policy::risk_class(caps, &[])
    ));
    let write = list("write");
    for path in list("read").iter().filter(|p| !write.contains(p)) {
        lines.push(format!("  read     {}", resolve(path)));
    }
    for path in &write {
        let how = if path.starts_with("$SKILL_STATE") {
            "kept between runs, not reviewed"
        } else if path.starts_with("$TEMP_DIR") {
            "new files only, reviewed"
        } else {
            "reviewed as a patch"
        };
        lines.push(format!("  change   {} ({how})", resolve(path)));
    }
    for field in ["git", "forge", "run"] {
        let values = list(field);
        if !values.is_empty() {
            lines.push(format!("  {field:<8} {}", values.join(", ")));
        }
    }
    let commands = list("commands");
    if !commands.is_empty() {
        lines.push(format!("  commands {}", commands.join(", ")));
    }
    lines.push(format!(
        "  network  {} (each can receive data from the skill)",
        network.join(", ")
    ));
    let forge_reads = list("forge").iter().any(|v| v.ends_with(":read"));
    if forge_reads
        && std::env::var_os("AMBOSS_GH_TOKEN").is_none()
        && std::env::var_os("AMBOSS_GITLAB_TOKEN").is_none()
    {
        lines.push(
            "  note     forge reads have no credential: set AMBOSS_GH_TOKEN (or AMBOSS_GITLAB_TOKEN) \
to a read-only token for this repository"
                .into(),
        );
    }
    let outward: Vec<&str> = [
        ("git", "push", "git push"),
        ("forge", "issues:write", "issue writes"),
        ("forge", "pulls:write", "pull request writes"),
    ]
    .iter()
    .filter(|(f, v, _)| list(f).iter().any(|x| x == v))
    .map(|(_, _, label)| *label)
    .collect();
    if !outward.is_empty() {
        lines.push(format!(
            "  confirm  {} (each time, outside the sandbox)",
            outward.join(", ")
        ));
    }
    for (server, config) in servers {
        let tools: Vec<String> = list("mcp")
            .into_iter()
            .filter(|t| t.split_once('/').is_some_and(|(s, _)| s == server))
            .collect();
        lines.push(format!(
            "  mcp      {} via `{}` (each call confirmed, outside the sandbox)",
            tools.join(", "),
            config.identity()
        ));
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
    lines.push(format!("  level    {level}"));
    for reason in unmet {
        lines.push(format!("           {reason}"));
    }
    lines.join("\n")
}

/// Hosts the skill may reach: `host` (port 443), `host:port` or `localhost:port`.
fn allowed_hosts(grants: &Grants, roots: &Roots) -> Vec<String> {
    let mut hosts: Vec<String> = AGENT_HOSTS.iter().map(|s| (*s).to_string()).collect();
    hosts.extend(
        grants.caps["network"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|h| h.as_str().map(str::to_owned)),
    );
    let forge = grants.caps["forge"]
        .as_array()
        .is_some_and(|v| !v.is_empty());
    if (forge || grants.uses_git())
        && let Some(host) = remote_host(roots.project())
    {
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

/// Paths outside the system the agent and its tools may read: the agent's binary, tools on `PATH`
/// with their install and config directories, toolchains for skills that run code, the user's
/// `AMBOSS_ALLOW_READ`, and `$USER_HOME` grants. Forbidden targets inside stay hidden (the
/// sandbox denies them after these allows).
fn home_access(grants: &Grants, roots: &Roots, binaries: &[&Path]) -> Vec<PathBuf> {
    let home = &roots.home;
    let code = grants.has("run", "project-code") || grants.has("run", "install");
    let mut read: Vec<PathBuf> = Vec::new();
    // The agent and the gate, wherever they are installed. Versioned installs
    // (e.g. ~/.local/share/claude/versions/x) need their directory.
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
    // The user's own additions for unusual setups; never part of a skill.
    read.extend(allow_read_env(home));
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

/// `AMBOSS_ALLOW_READ`: extra paths the sandbox may read (`:`-separated, `~/` allowed).
/// Forbidden targets stay hidden.
fn allow_read_env(home: &Path) -> Vec<PathBuf> {
    let Some(value) = std::env::var_os("AMBOSS_ALLOW_READ") else {
        return Vec::new();
    };
    std::env::split_paths(&value)
        .map(|p| match p.strip_prefix("~") {
            Ok(rest) => home.join(rest),
            Err(_) => p,
        })
        .filter(|p| {
            let forbidden = p
                .strip_prefix(home)
                .is_ok_and(|r| policy::forbidden(&r.to_string_lossy(), true));
            if forbidden || p == home {
                eprintln!("amboss: ignoring AMBOSS_ALLOW_READ entry {}", p.display());
            }
            !forbidden && p != home
        })
        .collect()
}

fn which(name: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|dir| dir.join(name))
        .find(|p| p.is_file())
        .and_then(|p| p.canonicalize().ok())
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

fn ask(question: &str) -> bool {
    if !std::io::stdin().is_terminal() {
        return false;
    }
    eprint!("{question} [y/N] ");
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).is_ok() && matches!(line.trim(), "y" | "Y" | "yes")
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
        assert!(p.contains("mcp__amboss__ask"));
        assert!(p.contains("mcp__amboss__outward"));
        assert!(p.contains("<skill name=\"demo\">"));
    }

    #[test]
    fn short_ids_are_stable() {
        assert_eq!(short_id("tdd", "x"), short_id("tdd", "x"));
        assert_ne!(short_id("tdd", "x"), short_id("tdd", "y"));
        assert!(short_id("a/b", "x").starts_with("a_b-"));
    }
}
