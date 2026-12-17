# amboss · Hardened Skills reference implementation

[Specification](../../contract/README.md) · [Conformance tests](../../contract/0.6.0/conformance/README.md)

Run the commands from the repository root.

Use `amboss` to check the files and permissions of [Agent Skills](https://agentskills.io/specification).
You can also add a permission manifest to an existing skill. The `hardened:` key comes last
in the frontmatter of `SKILL.md`.

**Experimental.** A file check cannot establish publisher identity or safe behaviour.
The reference runtime uses a macOS sandbox. It reports `not isolated` because it cannot
verify all 11 requirements of the draft contract. Other skill loaders can ignore the manifest.

## Start here

```bash
cargo install --locked --path implementations/amboss/crates/amboss
amboss inspect registry/research/1.3.1
amboss inspect --json registry/*/* > report.json
```

`inspect` reads the directories without starting a skill. It checks the manifest and file
digests. It reports the requested context, risk, grants, possible disclosure routes, unsupported
features and manifest digest. Compare the digest with a copy from a trusted source.

| Option | Effect |
|---|---|
| No options | Fail if a directory fails verification |
| `--deny-disclosure` | Also fail if a skill combines local access with an external route |
| `--require-support` | Also fail if a skill requires a feature that the runtime rejects |
| `--json` | Return the same exit status and a JSON array with a result for each directory |

The support check does not test the host, agent, helper skills or configured services.
The disclosure check examines grants. It cannot track data through model calls or project code.
For example, the following skill can read repository files and communicate with public hosts.

```markdown
---
name: research
description: Investigate a question against high-trust primary sources …
hardened:
  version: "0.6.0"
  capabilities:
    read: ["$REPO_ROOT/**"]
    write: ["$REPO_ROOT/**/*.md"]
    network: ["public"]
    provider: ["search"]
  files:
    SKILL.md: "sha256:985569f1…"   # this file without the hardened block
    LICENSE: "sha256:0e7ac423…"
  hardened-by: { tool: "amboss@0.1.0", by: "claude" }
---
```

Harnesses that read skills ignore unknown frontmatter keys, so a hardened skill still installs where
skills do; upload surfaces that check keys need the block removed first
([uploading](#uploading-to-claudeai-or-the-skills-api)).

amboss implements contract 0.6.0 (draft). See [contract/0.6.0](../../contract/0.6.0/README.md), its
[JSON Schema](../../contract/0.6.0/hardened-skill.schema.json) and
[conformance suite](../../contract/0.6.0/conformance/README.md); older versions stay in `contract/` for
reference. amboss checks wildcard hosts against the embedded Public Suffix List. It refuses to run what it has no machinery for
yet, rather than run it halfway: `tools` packages (no sandboxed installer), `run: scripts`,
`browser`, `*.` and `{label}` hosts (no wildcard enforcement or binding prompt), and services routed
over `http` or to MCP URLs and `~~` categories, or with accounts or credentials (no broker for them).
`via: cli` is refused by the contract itself until vendor profiles exist. `localhost` is not granted:
Seatbelt cannot limit it to servers the run starts.

## Usage

```bash
amboss harden path/to/skill --out hardened/skill                   # deterministic
amboss harden path/to/skill --out hardened/skill --agent claude    # or --agent codex
amboss lint hardened/skill
amboss pin hardened/skill                                         # after editing: re-pin digests
```

`harden` with `--source-repo` also needs `--source-commit` (the commit the skill came from);
`--source-version` is optional.

`--agent` hands the skill to your local `claude` or `codex` login to propose capabilities. The skill is
untrusted input, so the agent runs with no tools, read-only, in an empty directory; its proposal is
validated against the contract and you review the result.

Editing a hardened skill breaks its digests on purpose. `amboss pin` re-pins them and prints what
changed; capabilities stay as written, so update them too if the edit changes what the skill needs.

## Running a skill

Skills run through the `amboss-run` library, inside a harness integration of your choice.
The library names no harness: the caller
starts the agent and tells amboss what that agent needs. The runtime supports the
`context: isolated` workflow on macOS. Check `Prepared::enforcement()` for the status of I1 through I11.

```rust
let prepared = amboss_run::Prepared::new(skill_dir, agent, options)?;
show(prepared.summary());                  // identity, risk, grants with resolved paths, level
if let Change::Ask(why) = prepared.consent() {
    confirm_grants(&why)?;
    let routes = prepared.disclosure_routes();
    if routes.is_empty() {
        prepared.agree()?;
    } else {
        confirm_disclosure(&routes)?;
        prepared.agree_with_disclosure()?;
    }
}
let running = prepared.start(launch, ui)?; // the caller's launch, wrapped in the sandbox
// register running.servers as the agent's MCP servers, route its tool hook to gate::check,
// run running.launch with exactly its environment
let finished = running.finish()?;
show(finished.diffs(true)); show(finished.summary());
finished.apply()?;                         // on approval
```

What the caller provides:

- **The agent** (`Agent`): its binary, the hosts it needs (its model API), its state folders
  (`AgentAccess`: readable, writable, protected from changes, hidden), and whether it uses the user's
  own agent state or login, which makes the run not isolated (I3/I5).
- **The launch** (`Launch`): program, arguments and environment. amboss returns it wrapped in
  `sandbox-exec`, running in the private copy, with the proxy, private temp and caches, private git
  configuration and `AMBOSS_GATE` set.
- **A gate hook.** The harness translates each tool call into a `gate::Action` (`Read`, `Exec`,
  `Edit`, `Fetch`, `Search`, `Mcp`, …) and calls `gate::check`, which returns a `Verdict`: allow,
  ask (sessions only) or deny with the reason for the agent. The
  runtime refuses to start if the harness reports that it cannot check tools.
- **A tools server.** `Running::servers` are MCP servers to register with the agent: `amboss`
  (`outward` for pushes and forge writes, `ask` for skills with `asks: true`) and a stand-in for each
  of the user's MCP servers the skill uses. They are served by `tools::serve` from a binary the
  caller names in `Options::tools`.
- **The user's MCP servers** (`Options::servers`), for example from an approved toolbox. Services
  that need the user's login (Linear, Slack, …) reach skills this way, never as a network grant.
- **Known skills** (`Options::skills`, name → folder), for skills a skill lists; others are looked
  up next to it. `Prepared::skills()` returns them for the agent's own skill mechanism.
- **A `Ui`** for the broker: it confirms each outward action and MCP call and puts the skill's
  questions to the user.

What a run does:

- **Consent.** Recorded per skill and project, bound to the manifest's digest and the MCP servers'
  commands: unchanged skills run without asking, widened grants ask again, changed instructions are
  shown. `start` refuses a run the user has not agreed to.
- **Private copy.** The project is cloned copy-on-write; secrets, agent configuration and everything
  outside the skill's `read` are removed from the clone (and hidden from git).
- **Sandbox.** The agent and every command it starts run under Seatbelt: writes only in the clone,
  the home directory hidden except the tools they need, network only through an egress proxy that
  allows the skill's hosts and the agent's. `network: [public]` allows any public host on port 443
  but never localhost; `provider: [search]` allows the harness's web search, which runs outside the sandbox. A harness
  must turn off code mode (tools that run scripts calling other tools) or refuse the run.
- **Outward actions and MCP calls** never run in the sandbox, and the run never holds credentials for
  them. The broker outside the sandbox checks each against the grants and asks the user; pushes are
  checked to contain only commits inside `write`.
- **Skills it calls.** Skills listed in `skills` are found next to the skill (registry layout),
  checked against their pins and run inside the same sandbox. The runtime skips helpers with
  different grants, context or question permissions. It also skips nested helpers and helpers
  that need their own state or output directory. The summary lists skipped helpers.
- **State.** `$SKILL_STATE` is a per-skill, per-project directory under `Options::state_root`, kept
  between runs and not reviewed.
- **One patch.** New commits and file changes; changes outside `write` are dropped and listed, and
  ignored build files stay in the copy. The runtime checks the original files and the patch
  before application. A conflict requires another review. Application of multiple files is
  not atomic. Stop child processes and other writers before review.

### In the user's session

`context: conversation` skills (grilling, triage, …) need the user, so they run in the user's own
agent session, **not isolated**, following the contract's conversation mapping. The caller starts one
agent session per skill:

```rust
let session = amboss_run::session::Session::new(skill_dir, &agent, options)?; // needs checks_tools
show(session.summary());
// Use the same approval steps as for Prepared, including disclosure_routes().
obtain_session_consent(&session)?;
let env = session.env()?;   // set in the agent session; its tool hook calls gate::check
for (name, dir) in session.skills() { /* register with the agent's skill mechanism */ }
```

The gate allows reads inside `read`, asks for edits inside `write` (or allows them when the user chose
`allow_writes`), asks for commits, outward commands and granted MCP tools (except those the user
classified read-only), and denies everything outside the grants and every forbidden path. The harness
asks through its own permission prompt.

`implementations/amboss/crates/amboss-run/tests/run.rs` drives a whole run with `/bin/sh` as the agent, and a session's
consent and gate.

### Limits and upgrades

- Keep the state root in a private directory outside the project. This version separates state
  by project and skill. Old state stays in its original directory. The runtime asks for new
  consent. It also asks again if agent access, session permissions or resolved paths change.
- The harness must use the approved program, protect its launch environment, check tool calls,
  stop child processes and show the full patch before application. The agent and its children
  share proxy access. Git history can contain hidden files. Commits from the copy are unsigned.
- Only stdio MCP servers are supported. The broker limits messages to 8 MiB and tool lists
  to 64 pages. It sets a 30-second response deadline. A timeout does not cancel an action
  that a remote service has already accepted. Check its result before you retry.
- A session can change files directly. The harness must ask for permission as required.
  A conversation session has no final patch review.
- The private copy requires a scan of the visible files. Large repositories can take time.
  Tools that depend on external build daemons can fail in the sandbox.

## Uploading to claude.ai or the Skills API

Uploads accept only the Agent Skills frontmatter keys, so remove the `hardened:` block from the copy
you upload (from its line up to the closing `---`). The zip's top folder must be named after the
skill's `name`:

```bash
amboss lint registry/triage/1.3.1
mkdir -p dist && cp -R registry/triage/1.3.1 dist/triage
sed -i '' '/^hardened:/,/^---$/{/^---$/!d;}' dist/triage/SKILL.md
(cd dist && zip -r triage.zip triage)
```

Two caveats:

- **Nothing is enforced there.** claude.ai and the API run skills in their own sandbox, and the
  uploaded copy has no manifest; you get the reviewed files, not the capabilities. Enforcement needs a harness that
  implements the contract, for example through `amboss-run`.
- **Claude Code-only frontmatter is rejected.** Uploads allow only `name`, `description`, `license`,
  `compatibility`, `metadata` and `allowed-tools`, and `name` may not contain `claude` or `anthropic`.
  Registry skills that set `disable-model-invocation` (22, inherited from upstream), or are named
  like `claude-handoff`, are Claude Code skills. `amboss harden` keeps that key but drops any key
  the contract does not allow (such as `argument-hint`) with a warning; that changes the `SKILL.md`
  digest, not the instructions.

`$TEMP_DIR` is a private directory amboss creates inside the OS temp directory. Skills that say
`$TMPDIR` are pointed there: isolated runs set `TMPDIR` to the run's private temp, and in the
user's session a write directly in the OS temp directory is refused with the `$TEMP_DIR` path to
use instead.

## Layout

| Path | What |
|---|---|
| `contract/<version>/` | rules, JSON Schema and conformance suite, one directory per contract version |
| `registry/<skill>/<version>/` | hardened skills, verified by `cargo test` |
| `implementations/amboss/crates/amboss` | CLI |
| `implementations/amboss/crates/amboss-core` | skill model, lint, policy and command checks, consent, `harden`, agent hand-off |
| `implementations/amboss/crates/amboss-run` | harness-free runtime library: workspace clone, Seatbelt profile, egress proxy, gate, tools server, broker, patch review |

The toolchain is pinned in `rust-toolchain.toml`.

## License

[Apache-2.0](../../LICENSES/Apache-2.0.txt) covers the CLI, runtime and libraries.
[CC BY 4.0](../../LICENSES/CC-BY-4.0.txt) covers this guide.
Registry skills retain their upstream licenses.
