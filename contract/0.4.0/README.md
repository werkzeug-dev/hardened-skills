# Hardened skill contract 0.4.0

A hardened skill is an [Agent Skill](https://agentskills.io/specification) plus a `hardened.yaml`
manifest next to its `SKILL.md`, and a `.wasm` bundle built from both.

```
tdd/
├── SKILL.md        # a plain Agent Skill, unchanged
├── hardened.yaml   # capabilities, digests of every other file (SKILL.md included)
└── tests.md
```

`SKILL.md` stays a plain Agent Skill, so the same directory works everywhere skills do, including
surfaces that reject unknown frontmatter keys (claude.ai uploads, the Skills API). Its frontmatter must
not contain `hardened` or `allowed-tools`: hardened skills pre-approve nothing.

| File | What it fixes |
|---|---|
| [hardened-skill.schema.json](hardened-skill.schema.json) | Shape of `hardened.yaml` |
| [skill.wit](skill.wit) | `hardened:skill@0.4.0`, the component interface of the bundle |

0.4.0 covers **instruction-only skills**: no scripts, so `tools()` returns `[]` and the world has no imports.

## Changes from 0.3.0

0.4.0 says *what a skill needs*, not how git or npm work inside. The sandbox is the boundary,
and the user reviews one patch at the end instead of answering prompts along the way.

- **Breaking:** `permissions` is replaced by `capabilities`.
- **Breaking:** no `approval` or `reason`. Which actions need confirmation is fixed by the contract
  ([Outward actions](#outward-actions)), and the harness writes all consent text itself.
- **Breaking:** one write scope. `write` covers the agent and every command it runs. Shell `writes`,
  `$GIT_DIR` and `$GIT_STAGED_FILES` are gone; git, forge and package work are capabilities.
- Commands never have more rights than the skill: they see only `read`, and their changes outside
  `write` are dropped from the patch, not failed.
- Ask-always files became [review guidance](#review-guidance) for harnesses, outside the contract.
- **Breaking:** the manifest moved from a `hardened:` frontmatter block to `hardened.yaml`, and `files`
  now pins `SKILL.md` too. Upload surfaces reject unknown frontmatter keys; `SKILL.md` is now untouched.
- New: [`runs`](#where-a-skill-runs) (`task` or `session`), `$TEMP_DIR`, readable `skills`.
- The WIT interface is unchanged apart from its version.

## Example

```yaml
# hardened.yaml
version: "0.4.0"
capabilities:
  read: [$REPO_ROOT/**]
  write: [$REPO_ROOT/.husky/pre-commit, $REPO_ROOT/.lintstagedrc, $REPO_ROOT/.prettierrc]
  git: [commit]
  run: [project-code, install]
  commands: [ls *, cat *]
files: { SKILL.md: "sha256:…", LICENSE: "sha256:…" }
hardened-by: { tool: amboss@0.2.0, agent: claude }
```

Every capability field is optional; an empty `capabilities: {}` means read nothing, change nothing.

## Where a skill runs

```yaml
version: "0.4.0"
runs: session        # default: task
```

| `runs` | The skill… | Runs | Enforcement |
|---|---|---|---|
| `task` (default) | does its work from a task description alone | in a fresh sandboxed agent ([How a run works](#how-a-run-works)); also usable in a session | enforced |
| `session` | needs the user's live conversation: interviews, grilling, "the current conversation", the last message, handing off | only in the user's main session | best-effort (harness permission rules) |

Why two modes: a sandboxed run starts a new agent that has the task but not the conversation and
cannot ask the user anything, the same as a skill with `context: fork` in Claude Code. Skills that
interview the user or summarize the conversation cannot work there; skills that do not need it gain
real enforcement there. A runner refuses `session` skills instead of running them half-blind.

- `run: agents` requires `runs: session`. An agent started from inside a sandboxed run would either
  die with the run or escape its sandbox, and would start in a copy that is thrown away.
- A task skill run in a session behaves as before; `task` only promises that it does not need one.

## Capabilities

| Field | Values | Grants |
|---|---|---|
| `read` | paths | read access, for the agent and every command |
| `write` | paths | changes that come back in the patch (implies `read`) |
| `git` | `read` | status, log, diff, show |
| | `branch` | create, switch and merge branches |
| | `commit` | stage and commit |
| | `push` | publish branches · outward |
| | `rewrite` | reset, rebase, amend |
| | `worktree` | extra worktrees |
| `forge` | `issues:read`, `pulls:read` | read issues, pull requests, diffs, labels on the repository's forge |
| | `issues:write`, `pulls:write` | comment, label, close, open, mark ready · outward |
| `run` | `project-code` | tests, builds, package scripts, hooks: code the repository defines |
| | `install` | add or update dependencies (manifest, lockfile, dependency directory) |
| | `agents` | start other agent sessions · outward |
| `commands` | patterns | other commands; `*` matches any arguments |
| `network` | hosts | reachable hosts, by any means |
| `mcp` | `server/tool` | MCP tools |

- Any `git` value implies `git: read`. `branch`, `commit` and `rewrite` change files in the worktree
  and therefore need no extra `write` entry for them.
- `git: commit` and `run: install` require `run: project-code`: hooks and install scripts run repository code.
- `forge` adds the forge's hosts and `run: install` adds the package registry hosts to `network`.
  The harness picks them from the repository's remote and package manager; for jj or other VCSs the
  harness maps `git` values to the equivalent operations or refuses the skill.
- `commands` exist for everything the vocabulary does not name (`open *`, `mktemp *`, `gh api *`).
  They add no access: a command runs with the skill's `read`, `write` and `network` and nothing else.

## Placeholders

| Placeholder | Means |
|---|---|
| `$USER_HOME` | home directory of the user running the harness |
| `$WORK_DIR` | directory the harness was started in |
| `$REPO_ROOT` | top level of the repository containing `$WORK_DIR`, for any VCS |
| `$SKILL_DIR` | the skill's own directory; always readable, never listed, never writable |
| `$TEMP_DIR` | the user's OS temp directory, for documents meant for another session (handoffs) |

`$TEMP_DIR` is shared with every other program, so paths under it name files directly in it
(`$TEMP_DIR/handoff-*.md`): never `$TEMP_DIR` itself, `$TEMP_DIR/*`, `$TEMP_DIR/**` or subdirectories.
In a sandboxed run the skill gets a private temp directory; listed files are copied in at the start
and written ones come back with the patch.

Paths are a placeholder, optionally followed by `/path`. `*` matches within one segment, `**` across
segments. The harness resolves placeholders itself and shows the user the resolved paths.

## How a run works

1. **Consent once**, when the skill is installed or first used: the harness shows the capabilities in its
   own words. A skill whose capabilities change asks again.
2. **Run sandboxed**: the skill's agent and its commands see `read`, write into a copy-on-write area,
   and reach only `network`. Writes never fail.
3. **Review once**: the harness shows one patch with the changes under `write` and those implied by
   `git` and `run: install`. Other changes are dropped and listed, with a way to keep them.
4. **Outward actions** are confirmed at the moment they happen (below).

## Outward actions

Actions whose effect leaves the machine cannot be undone by discarding a patch. The harness confirms
each one when it happens: `git: push`, `forge: *:write`, `run: agents`, and MCP tools not annotated
`readOnlyHint: true`. Skills cannot turn this off.

## Forbidden targets

Never valid in `read` or `write`, and hidden even when a broader path covers them:
- `$USER_HOME` itself, `$USER_HOME/**`, and `write` globs under `$USER_HOME`
- secrets: `.ssh`, `.gnupg`, `.aws`, `.config/gcloud`, `.env*`, keychains
- agent configuration: `.claude`, `.codex`, `.cursor`, `.agents` (anywhere)
- `.git` (anywhere); git access goes through `git` capabilities, never hooks or config

## Review guidance

Not part of the contract; recommended for harnesses and kept in the tool's policy so it can change
without a new contract version. Highlight changes to these files in the patch review:

| Category | Paths (anywhere in the tree) |
|---|---|
| Agent instructions | `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `.cursorrules`, `.github/copilot-instructions.md`, `SKILL.md` |
| Hooks and install scripts | `.husky/**`, `.pre-commit-config.yaml`, `lefthook.yml`, `.lintstagedrc*`, `package.json` |
| CI | `.github/workflows/**`, `.gitlab-ci.yml` |

## Other fields

**Skills.** Skills listed in `skills` are the skills this skill invokes or reads. Their files are
readable (they are verified hardened skills, never secrets). In a session each runs under its own
capabilities; capabilities are never merged. Inside a sandboxed run a listed task skill runs within
the caller's sandbox, so it gets at most the caller's capabilities; listed session skills are not
available there.

**Files.** Every file of the skill except `hardened.yaml` is listed with its SHA-256, `SKILL.md`
included. A skill or bundle whose files do not match is rejected.

## Enforcement levels

| Part | Enforced by | Strength |
|---|---|---|
| WASM tools | the component model (no imports in 0.4.0) | enforced |
| `runs: task` instructions and commands | sandboxed agent process: read set, copy-on-write writes returned as a patch, egress allowlist, outward confirmation | enforced |
| `runs: session`, or a task skill used in a session | harness permission rules mapped from `capabilities` | best-effort |

## Bundle layout (`.wasm`)

A component implementing `hardened:skill/skill-component`, with custom sections
`hardened-skill/hardened.yaml` and `hardened-skill/files/<path>` for each file listed in `files`.
