# hardened-skills

`amboss` turns ordinary [Agent Skills](https://agentskills.io/specification) into **hardened skills**:
the skill unchanged plus a `hardened.yaml` that declares everything it may touch and pins every file.

```
SKILL.md (any) ──amboss harden──► SKILL.md + hardened.yaml ──amboss run──► sandboxed run, one reviewed patch
```

`SKILL.md` stays a plain Agent Skill, so a hardened skill still installs anywhere skills do
([uploading](#uploading-to-claudeai-or-the-skills-api)).

Contract 0.5.0 covers instruction-only skills (no scripts). See [contract/0.5.0](contract/0.5.0/README.md),
its [JSON Schema](contract/0.5.0/hardened-skill.schema.json) and [conformance suite](contract/0.5.0/conformance/README.md);
older versions stay in `contract/` for reference.

## Usage

```bash
cargo install --path crates/amboss
```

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

```bash
cd my-project
amboss run registry/triage/1.3.1 "triage issue 42"     # a directory
amboss run triage "triage issue 42"                    # or a name, see below
amboss run --yes tdd "add parsing for dates"           # flags go before the skill
```

Everything after the skill is the task, so `--yes` after it becomes part of the task.

A name is looked up in the project's `.claude/skills`, then `~/.claude/skills`, then the directories in
`AMBOSS_SKILLS` (flat `<name>/` or registry `<name>/<version>/`, highest version wins). Since `SKILL.md`
stays plain, a hardened skill installed in `.claude/skills` works both in Claude Code and with `amboss run`.

`amboss run` implements the contract's isolated profile for `context: isolated` skills (macOS for now,
with Claude Code). Skills marked `context: conversation` need your live conversation (interviews,
handoffs) and are refused; use them from your agent harness.

- **Consent.** Before the run you see the skill's identity, risk class, grants with resolved paths
  and the enforcement level. Your answer is recorded per skill and project, bound to the manifest's
  digest: unchanged skills run without asking, widened grants ask again, changed instructions are
  shown. `--yes` agrees for you and applies the result; outward actions are still confirmed.
- **Enforcement level.** `isolated` when every rule of the profile holds, otherwise `not isolated`
  with the reasons (for example I8: the repository's history contains files the skill may not read).
- **Agent login.** With `CLAUDE_CODE_OAUTH_TOKEN` (from `claude setup-token`) or `ANTHROPIC_API_KEY`
  set, the agent gets private state and the keychain stays closed. Without, it shares your
  `~/.claude` login (keychain open, other sessions' transcripts hidden) and the run is reported as
  not isolated.
- **Private copy.** The project is cloned copy-on-write; secrets, agent configuration and everything
  outside the skill's `read` are removed from the clone (and hidden from git).
- **Sandbox.** The agent and every command it starts run under Seatbelt: writes only in the clone,
  the home directory hidden except the tools they need, network only through an egress proxy that
  allows the skill's hosts.
- **Gate.** Every tool use is checked against the capabilities; commands match by argv, wrappers
  (`env`, `xargs`, `sh -c`, …) are unwrapped; denials tell the agent why.
- **Outward actions** (`git: push`, `forge: *:write`) never run in the sandbox and the run never holds
  credentials for them. The agent asks a broker outside the sandbox; you confirm each one on your
  terminal, and pushes are checked to contain only commits inside `write`. Forge reads use
  `AMBOSS_GH_TOKEN` / `AMBOSS_GITLAB_TOKEN` if set.
- **MCP tools.** `mcp: [server/tool]` uses a stdio server you configured in Claude Code
  (`claude mcp add --scope user|local`). It runs outside the sandbox with its own credentials; the
  agent sees only the granted tools. Each call is shown with its arguments and confirmed (`a`
  allows that tool for the rest of the run). Consent records the server's command and asks again
  if it changes.
- **Questions.** Skills with `asks: true` ask you through the broker. Without a terminal, `--assume`
  lets them run and state their assumptions instead.
- **Skills it calls.** Skills listed in `skills` are found next to the skill (registry layout), checked
  against their pins and run inside the same sandbox.
- **State.** `$SKILL_STATE` is a per-skill, per-project directory under `$XDG_STATE_HOME/amboss`
  (default `~/.local/state/amboss`), kept between runs and not reviewed.
- **One patch.** Before the run you see what the skill may do, with resolved paths. At the end you see
  new commits and file changes; changes outside `write` are dropped and listed, and files your
  `.gitignore` ignores (`target/`, `node_modules/`) are never applied. Apply with `y` (or `--yes` /
  `--no-apply`; `--keep` keeps the run directory).

If a tool on your machine needs a directory the sandbox hides (a shim, a toolchain, its config),
the run says so; allow it with `AMBOSS_ALLOW_READ=<path>[:<path>…]`. Secrets and agent configuration
stay hidden even then. Tools on `PATH` under your home directory, with their install and
`~/.config/<tool>` directories, are allowed automatically.

Known limits: commits made in the sandbox are unsigned; contents of hidden tracked files stay in the
clone's git objects (reported as I8); skills it calls run with the caller's grants, not the
intersection; only stdio MCP servers from user or local scope are used (no HTTP servers, no project
`.mcp.json`), and a server that hangs holds the run; tools that hand work to a daemon outside
the sandbox (build caches such as kache or an sccache server) fail, because their socket is a way out.

## Uploading to claude.ai or the Skills API

A hardened skill uploads as-is: `hardened.yaml` is just one more file next to `SKILL.md`. The zip's
top folder must be named after the skill's `name`:

```bash
amboss lint registry/triage/1.3.1
mkdir -p dist && cp -R registry/triage/1.3.1 dist/triage
(cd dist && zip -r triage.zip triage)
```

Two caveats:

- **Nothing is enforced there.** claude.ai and the API run skills in their own sandbox and ignore
  `hardened.yaml`; you get the reviewed files, not the capabilities. Enforcement needs `amboss run` or
  a harness that implements the contract.
- **Claude Code-only frontmatter is rejected.** Uploads allow only `name`, `description`, `license`,
  `compatibility`, `metadata` and `allowed-tools`, and `name` may not contain `claude` or `anthropic`.
  Skills that use keys like `disable-model-invocation` or `argument-hint` (22 and 4 of the registry
  skills, inherited from upstream), or are named like `claude-handoff`, are Claude Code skills; amboss
  does not rewrite them, because that would change their behavior and break their digests.

## Layout

| Path | What |
|---|---|
| `contract/<version>/` | rules, JSON Schema and conformance suite, one directory per contract version |
| `registry/<skill>/<version>/` | hardened skills, verified by `cargo test` |
| `crates/amboss` | CLI |
| `crates/amboss-core` | skill model, lint, policy and command checks, consent, `harden`, agent hand-off |
| `crates/amboss-run` | `amboss run`: workspace clone, Seatbelt profile, egress proxy, permission gate, broker, patch review |

The toolchain is pinned in `rust-toolchain.toml`.

## License

AGPL-3.0-or-later. Skills in `registry/` keep their upstream licenses.
