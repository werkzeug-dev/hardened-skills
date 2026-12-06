# Hardened skill contract 0.3.0

A hardened skill is an [Agent Skill](https://agentskills.io/specification) whose `SKILL.md`
frontmatter carries a `hardened:` block, plus a `.wasm` bundle built from it.

| File | What it fixes |
|---|---|
| [hardened-skill.schema.json](hardened-skill.schema.json) | Shape of the frontmatter |
| [skill.wit](skill.wit) | `hardened:skill@0.3.0`, the component interface of the bundle |

0.3.0 covers **instruction-only skills**: no scripts, so `tools()` returns `[]` and the world has no imports.

## Changes from 0.2.0

- **Breaking:** placeholders renamed (see [Placeholders](#placeholders)).
- **Breaking:** `files` applies only to the agent's own tools. Shell commands are read-only unless
  their grant lists `writes`.
- New: `writes` on shell grants, `$GIT_DIR`, `$GIT_STAGED_FILES`.
- The WIT interface is unchanged apart from its version.

## Placeholders

| Placeholder | Means | Kind |
|---|---|---|
| `$USER_HOME` | home directory of the user running the harness | root |
| `$WORK_DIR` | directory the harness was started in | root |
| `$REPO_ROOT` | top level of the repository containing `$WORK_DIR`, for any VCS (`git rev-parse --show-toplevel`, `jj root`) | root |
| `$SKILL_DIR` | the skill's own directory; always readable, never writable | root |
| `$GIT_DIR` | git directory of `$REPO_ROOT` (`git rev-parse --git-dir`; a file-backed `.git` in worktrees) | root, git only |
| `$GIT_STAGED_FILES` | the files in the git index when a command starts | file set, git only |

- Roots stand alone or are followed by `/path`. File sets always stand alone and appear only in `writes`.
- Placeholders for one VCS carry its name as a prefix. A skill using `$GIT_*` needs git; a skill using
  `$REPO_ROOT` needs a repository. The harness refuses the skill at consent time if they are missing.
- The harness resolves placeholders itself, never through a shell, and shows the user the resolved paths.

**Globs.** `*` matches within one path segment, `**` across segments. `write` implies `read`.

## Two write scopes

| Scope | Declared in | Applies to |
|---|---|---|
| Agent | `permissions.files` | writes by the agent's own tools (edit, write) |
| Command | `writes` on a shell grant | the command **and every process it starts**: hooks, scripts, their children |

The scopes never mix. A write by the agent is checked against `files`; a write by a process against the
`writes` of the command that started it. The same path may appear in both. A command without `writes`
runs read-only.

```yaml
shell:
- command: npm install -D *
  approval: ask
  reason: install dev dependencies
  writes: [$REPO_ROOT/package.json, $REPO_ROOT/package-lock.json, $REPO_ROOT/node_modules/**]
- { command: cat *, approval: auto, reason: read config files }      # read-only
```

**Overlapping commands.** If a command line matches several shell grants, their `writes` are joined
and the strictest `approval` applies (`ask` beats `auto`).

**`$GIT_STAGED_FILES`** is a snapshot taken when the command starts. Re-staging those files is a write
to `$GIT_DIR/index`, which must be listed as well.

## Approval

Every file and shell grant says `approval: auto` (allowed without asking) or `approval: ask`
(the harness asks before each matching write or command, showing the `reason`, which is then required).
For process writes the command's `approval` counts. In the sandboxed runner, writes land in a
copy-on-write area and `ask` writes are shown separately in the patch before it is applied.
Commands with outward effects (posting, closing, pushing) should be `ask`.

## Forbidden targets

Never grantable, in `files` or `writes`, and denied even when a broader grant covers them:
- `$USER_HOME` itself, `$USER_HOME/**`, and write grants on `$USER_HOME` that are not a single named file or directory
- secrets: `.ssh`, `.gnupg`, `.aws`, `.config/gcloud`, `.env*`, keychains
- agent configuration: `.claude`, `.codex`, `.cursor`, `.agents` (anywhere)
- git hooks and config: `$GIT_DIR` itself, `$GIT_DIR/*`, `$GIT_DIR/**`, `$GIT_DIR/hooks/**`, `$GIT_DIR/config`, and the same under any `.git` directory
- writes to `$SKILL_DIR`

## Ask-always targets

Files that change how future agents, hooks or CI behave. A grant (`files` entry or command whose
`writes`) naming one of them must be `approval: ask`:

| Category | Paths (anywhere in the tree) |
|---|---|
| Agent instructions | `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `.cursorrules`, `.github/copilot-instructions.md`, `SKILL.md` |
| Commit and install hooks | `.husky/**`, `.pre-commit-config.yaml`, `lefthook.yml`, `.lintstagedrc*`, `package.json` (its `scripts` run on install) |
| CI | `.github/workflows/**`, `.gitlab-ci.yml` |

Harnesses also ask before such a write when only a broader `auto` grant covers it.

## Other fields

**Network.** Hosts the skill may reach by any means, including commands it runs.

**Skills.** Skills listed in `skills` are invoked as separate skills with their own permissions;
permissions are never merged.

**Files.** Every bundled file except `SKILL.md` is listed with its SHA-256. A bundle whose files
do not match is rejected.

## Enforcement levels

| Part | Enforced by | Strength |
|---|---|---|
| WASM tools | the component model (no imports in 0.3.0) | enforced |
| Instructions and commands | the skill runs in its own sandboxed agent process; each command in its own sandbox with its `writes`; copy-on-write workspace returned as a patch; egress allowlist | enforced per process |
| Instructions inside the main session | harness permission rules mapped from `permissions`; `writes` shown when asking | best-effort |

## Bundle layout (`.wasm`)

A component implementing `hardened:skill/skill-component`, with custom sections
`hardened-skill/SKILL.md` and `hardened-skill/files/<path>` for each bundled file.
