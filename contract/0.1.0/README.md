# Hardened skill contract 0.1.0

A hardened skill is an [Agent Skill](https://agentskills.io/specification) whose `SKILL.md`
frontmatter carries a `hardened:` block, plus a `.wasm` bundle built from it.

| File | What it fixes |
|---|---|
| [hardened-skill.schema.json](hardened-skill.schema.json) | Shape of the frontmatter |
| [skill.wit](skill.wit) | `hardened:skill@0.1.0`, the component interface of the bundle |

0.1.0 covers **instruction-only skills**: no scripts, so `tools()` returns `[]` and the world has no imports.

## Rules the schema cannot express

**Placeholders.** File grants start with `$HOME`, `$DIR` (the harness's working directory),
`$REPO` (git root of `$DIR`) or `$SKILL` (the skill's own directory, always readable).
The harness resolves them at consent time and shows the user the resolved paths.
A skill declaring `$REPO` is unusable outside a git repository.

**Globs.** `*` matches within one path segment, `**` across segments. `write` implies `read`.

**Forbidden grants**, even when the pattern is valid:
- `$HOME/**`, and any write grant on `$HOME` that is not a single named file or directory
- secrets: `.ssh`, `.gnupg`, `.aws`, `.config/gcloud`, `.env*`, keychains
- agent configuration: `.claude`, `.codex`, `.cursor`, `.agents` (anywhere), since a skill could change its own permissions there
- git internals: `.git/hooks/**`, `.git/config`, since writing them yields code execution

Harnesses deny these paths even when a broader grant covers them: `$REPO/**` never includes `.git/hooks`.

**Shell.** `command` is matched against the full command line; `*` matches any arguments.
`approval: ask` means the harness asks the user before each matching command.
Commands with outward effects (posting, closing, pushing) should be `ask`.

**Network.** Hosts the skill may reach by any means, including commands it runs.

**Skills.** Skills listed in `skills` are invoked as separate skills with their own permissions;
permissions are never merged.

**Files.** Every bundled file except `SKILL.md` is listed with its SHA-256. A bundle whose files
do not match is rejected.

## Enforcement levels

| Part | Enforced by | Strength |
|---|---|---|
| WASM tools | the component model (no imports in 0.1.0) | enforced |
| Instructions | running the skill in its own sandboxed agent process: read-only workspace, copy-on-write writes returned as a patch, egress allowlist | enforced per process |
| Instructions inside the main session | harness permission rules mapped from `permissions` | best-effort |

## Bundle layout (`.wasm`)

A component implementing `hardened:skill/skill-component`, with custom sections
`hardened-skill/SKILL.md` and `hardened-skill/files/<path>` for each bundled file.
