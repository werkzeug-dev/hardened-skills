# Hardened skill contract 0.2.0

A hardened skill is an [Agent Skill](https://agentskills.io/specification) whose `SKILL.md`
frontmatter carries a `hardened:` block, plus a `.wasm` bundle built from it.

| File | What it fixes |
|---|---|
| [hardened-skill.schema.json](hardened-skill.schema.json) | Shape of the frontmatter |
| [skill.wit](skill.wit) | `hardened:skill@0.2.0`, the component interface of the bundle |

0.2.0 covers **instruction-only skills**: no scripts, so `tools()` returns `[]` and the world has no imports.

## Changes from 0.1.0

- **Breaking:** every file and shell grant must state `approval: auto | ask`. There is no default.
- **Breaking:** writes to [ask-always paths](#ask-always-paths) must be `approval: ask`.
- File grants accept a `reason`; it is required with `approval: ask`, as for shell grants.
- The WIT interface is unchanged apart from its version.

## Rules the schema cannot express

**Placeholders.** File grants start with `$HOME`, `$DIR` (the harness's working directory),
`$REPO` (git root of `$DIR`) or `$SKILL` (the skill's own directory, always readable).
The harness resolves them at consent time and shows the user the resolved paths.
A skill declaring `$REPO` is unusable outside a git repository.

**Globs.** `*` matches within one path segment, `**` across segments. `write` implies `read`.

**Approval.** Every file and shell grant says `approval: auto` (allowed without asking) or
`approval: ask` (the harness asks the user before each matching write or command, showing the `reason`).
In the sandboxed runner, writes under `ask` grants are shown separately in the patch before it is applied.
Commands with outward effects (posting, closing, pushing) should be `ask`.

**Forbidden grants**, even when the pattern is valid:
- `$HOME/**`, and any write grant on `$HOME` that is not a single named file or directory
- secrets: `.ssh`, `.gnupg`, `.aws`, `.config/gcloud`, `.env*`, keychains
- agent configuration: `.claude`, `.codex`, `.cursor`, `.agents` (anywhere), since a skill could change its own permissions there
- git internals: `.git/hooks/**`, `.git/config`, since writing them yields code execution
- writes to the skill's own directory (`$SKILL`)

### Ask-always paths

Files that change how future agents, hooks or CI behave. Editing them can be a skill's legitimate job,
but never silently. A write grant naming one of them must be `approval: ask`:

| Category | Paths (anywhere in the tree) |
|---|---|
| Agent instructions | `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `.cursorrules`, `.github/copilot-instructions.md`, `SKILL.md` |
| Commit and install hooks | `.husky/**`, `.pre-commit-config.yaml`, `lefthook.yml`, `.lintstagedrc*`, `package.json` (its `scripts` run on install) |
| CI | `.github/workflows/**`, `.gitlab-ci.yml` |

**Carve-outs.** Harnesses apply both lists even when a broader grant covers the path:
`$REPO/**` with `approval: auto` never includes `.git/hooks` (forbidden) and asks before writing `AGENTS.md` (ask-always).

**Network.** Hosts the skill may reach by any means, including commands it runs.

**Skills.** Skills listed in `skills` are invoked as separate skills with their own permissions;
permissions are never merged.

**Files.** Every bundled file except `SKILL.md` is listed with its SHA-256. A bundle whose files
do not match is rejected.

## Enforcement levels

| Part | Enforced by | Strength |
|---|---|---|
| WASM tools | the component model (no imports in 0.2.0) | enforced |
| Instructions | running the skill in its own sandboxed agent process: read-only workspace, copy-on-write writes returned as a patch, egress allowlist | enforced per process |
| Instructions inside the main session | harness permission rules mapped from `permissions` | best-effort |

## Bundle layout (`.wasm`)

A component implementing `hardened:skill/skill-component`, with custom sections
`hardened-skill/SKILL.md` and `hardened-skill/files/<path>` for each bundled file.
