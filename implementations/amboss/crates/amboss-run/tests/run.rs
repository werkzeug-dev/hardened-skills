// SPDX-License-Identifier: Apache-2.0
//! A whole run through the library, as a harness integration drives it, with `/bin/sh` as the
//! agent: consent, the sandbox, the egress proxy and the review.
#![cfg(target_os = "macos")]

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use amboss_core::consent::Change;
use amboss_run::session::{self, Session};
use amboss_run::{Agent, AgentAccess, Answer, Launch, Options, Prepared, Ui};

#[derive(Debug)]
struct Nobody;

impl Ui for Nobody {
    fn confirm(&self, _: &str, _: bool) -> Option<Answer> {
        None
    }
    fn ask(&self, _: &str) -> Option<String> {
        None
    }
}

fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .status()
        .unwrap()
        .success();
    assert!(ok, "git {args:?}");
}

#[test]
fn a_run_stays_in_its_copy_and_comes_back_as_a_patch() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let project = root.join("project");
    std::fs::create_dir_all(project.join("src")).unwrap();
    std::fs::write(project.join("src/a.rs"), "fn a() {}\n").unwrap();
    std::fs::write(project.join(".env"), "SECRET=1\n").unwrap();
    git(&project, &["init", "-q"]);
    git(&project, &["add", "-A"]);
    git(
        &project,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "init",
        ],
    );

    let skill = root.join("skill");
    std::fs::create_dir_all(&skill).unwrap();
    let skill_md = amboss_core::skill::with_manifest(
        "---\nname: probe\ndescription: Probes the sandbox.\n---\nProbe.\n",
        "version: \"0.1.0\"\ncapabilities:\n  write: [\"$REPO_ROOT/src/**\"]\n  run: [\"project-code\"]\nfiles: {}\nhardened-by: { tool: \"test\" }\n",
    )
    .unwrap();
    std::fs::write(skill.join("SKILL.md"), skill_md).unwrap();
    amboss_core::harden::pin(&skill).unwrap();

    let opts = Options {
        project: project.clone(),
        state_root: root.join("state"),
        tools: ("/bin/cat".into(), Vec::new()),
        servers: BTreeMap::new(),
        skills: BTreeMap::new(),
        interactive: false,
        assume: false,
        allow_read: Vec::new(),
        forge_tokens: Vec::new(),
    };
    let agent = Agent {
        program: "/bin/sh".into(),
        hosts: Vec::new(),
        access: AgentAccess::default(),
        shares_user_state: false,
        checks_tools: true,
    };
    let unchecked = Agent {
        checks_tools: false,
        ..agent.clone()
    };
    assert!(Prepared::new(&skill, unchecked, opts.clone()).is_err());
    let prepared = Prepared::new(&skill, agent, opts).unwrap();
    assert!(prepared.summary().contains("probe"));
    assert!(prepared.summary().contains("not isolated"));
    assert_eq!(prepared.enforcement().len(), 11);
    assert_eq!(prepared.enforcement()["I8"], "verified");
    assert!(prepared.instructions("look").contains("Task: look"));
    assert!(matches!(prepared.consent(), Change::Ask(_)));
    prepared.agree().unwrap();
    assert_eq!(prepared.consent(), Change::None);

    let origin = project.join("src/a.rs");
    let script = format!(
        "test -e .env && echo 'PROBE env: yes' || echo 'PROBE env: no'
echo 'fn new() {{}}' > src/new.rs
echo outside > notes.txt
cat {origin} >/dev/null 2>&1 && echo 'PROBE origin read: yes' || echo 'PROBE origin read: no'
echo x >> {origin} 2>/dev/null && echo 'PROBE origin write: yes' || echo 'PROBE origin write: no'
curl -s -o /dev/null --max-time 5 https://example.com && echo 'PROBE example.com: yes' || echo 'PROBE example.com: no'
test -n \"$AMBOSS_GATE\" && echo 'PROBE gate env: yes' || echo 'PROBE gate env: no'
",
        origin = origin.display()
    );
    let launch = Launch {
        program: "/bin/sh".into(),
        args: vec!["-c".into(), script],
        cwd: project.clone(),
        env: Vec::new(),
    };
    let running = prepared.start(launch, Arc::new(Nobody)).unwrap();
    assert_eq!(running.servers[0].0, "amboss");
    let l = &running.launch;
    let out = Command::new(&l.program)
        .args(&l.args)
        .current_dir(&l.cwd)
        .env_clear()
        .envs(l.env.iter().map(|(k, v)| (k, v)))
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    for expected in [
        "PROBE env: no",
        "PROBE origin read: no",
        "PROBE origin write: no",
        "PROBE example.com: no",
        "PROBE gate env: yes",
    ] {
        assert!(stdout.contains(expected), "{expected}\n{stdout}");
    }

    let finished = running.finish().unwrap();
    let summary = finished.summary();
    assert!(summary.contains("example.com:443"), "{summary}");
    assert!(summary.contains("src/new.rs"), "{summary}");
    assert!(
        summary.contains("notes.txt"),
        "dropped and listed: {summary}"
    );
    assert!(finished.diffs(false).contains("+fn new() {}"));
    std::fs::write(project.join("src/new.rs"), "concurrent edit").unwrap();
    assert!(finished.apply().is_err());
    assert_eq!(
        std::fs::read_to_string(project.join("src/new.rs")).unwrap(),
        "concurrent edit"
    );
    std::fs::remove_file(project.join("src/new.rs")).unwrap();
    finished.apply().unwrap();
    assert!(project.join("src/new.rs").exists());
    assert!(!project.join("notes.txt").exists());
    assert_eq!(
        std::fs::read_to_string(&origin).unwrap(),
        "fn a() {}\n",
        "the project only changes on apply, and only inside the grants"
    );
}

#[test]
fn a_conversation_skill_gets_a_session_gate_after_consent() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let project = root.join("project");
    std::fs::create_dir_all(&project).unwrap();
    git(&project, &["init", "-q"]);
    let skill = root.join("skill");
    std::fs::create_dir_all(&skill).unwrap();
    let skill_md = amboss_core::skill::with_manifest(
        "---\nname: talk\ndescription: Talks it through.\n---\nTalk.\n",
        "version: \"0.1.0\"\ncontext: \"conversation\"\ncapabilities:\n  read: [\"$REPO_ROOT/**\"]\nfiles: {}\nhardened-by: { tool: \"test\" }\n",
    )
    .unwrap();
    std::fs::write(skill.join("SKILL.md"), skill_md).unwrap();
    amboss_core::harden::pin(&skill).unwrap();

    let mut agent = Agent {
        program: "/bin/sh".into(),
        hosts: Vec::new(),
        access: AgentAccess::default(),
        shares_user_state: true,
        checks_tools: false,
    };
    let opts = || session::Options {
        project: project.clone(),
        state_root: root.join("state"),
        servers: BTreeMap::new(),
        skills: BTreeMap::new(),
        allow_writes: false,
        allow_commands: false,
        read_only_mcp: Vec::new(),
    };
    assert!(
        Session::new(&skill, &agent, opts()).is_err(),
        "unchecked tools"
    );
    agent.checks_tools = true;
    let s = Session::new(&skill, &agent, opts()).unwrap();
    assert!(s.summary().contains("not isolated"), "{}", s.summary());
    assert!(s.env().is_err(), "no consent yet");
    s.agree().unwrap();
    assert_eq!(s.consent(), Change::None);
    let mut changed = opts();
    changed.allow_commands = true;
    let revised = Session::new(&skill, &agent, changed).unwrap();
    assert!(matches!(revised.consent(), Change::Ask(_)));
    assert!(revised.env().is_err());
    let env = s.env().unwrap();
    assert_eq!(env[0].0, amboss_run::gate::GATE_ENV);
    amboss_run::gate::Config::load(Path::new(&env[0].1)).unwrap();
    let md = skill.join("SKILL.md");
    let updated = std::fs::read_to_string(&md)
        .unwrap()
        .replace("  read:", "  network: [\"public\"]\n    read:");
    std::fs::write(&md, updated).unwrap();
    amboss_core::harden::pin(&skill).unwrap();
    assert!(s.env().is_err());
    let online = Session::new(&skill, &agent, opts()).unwrap();
    assert!(online.agree().is_err());
    assert!(online.env().is_err());
    online.agree_with_disclosure().unwrap();
    online.env().unwrap();
}
