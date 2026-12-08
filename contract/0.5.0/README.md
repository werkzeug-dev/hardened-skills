# Hardened skill contract 0.5.0 (draft)

**Status: draft.** Not published; `amboss` implements it. Published versions are immutable; this one may
change until it is published.

A hardened skill is an [Agent Skill](https://agentskills.io/specification) whose frontmatter
carries a manifest, `hardened`, that declares what the skill needs and pins every file. A **harness** (the program
that runs agents: Claude Code, Codex, an IDE, a cloud sandbox) reads the manifest, asks the user for
consent once, enforces what it can, and says plainly what it cannot.

The contract has two layers:

| Layer | What it fixes | Who implements it |
|---|---|---|
| [Manifest](#manifest) | what a skill declares, how it is verified, how consent works | every harness |
| [Isolated profile](#isolated-profile) | how a harness runs a skill so the declaration is enforced | harnesses that can sandbox |

A harness that implements only the manifest layer is conforming; it MUST label the skills it runs
as not isolated ([Enforcement levels](#enforcement-levels)).

The key words MUST, MUST NOT, SHOULD, SHOULD NOT and MAY are to be read as described in
[RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) and [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174)
when, and only when, they appear in all capitals.

## Contents

1. [Terms](#terms)
2. [Skill layout](#skill-layout)
3. [Manifest](#manifest)
4. [Capabilities](#capabilities)
5. [Paths](#paths)
6. [Forbidden targets](#forbidden-targets)
7. [Outward actions and credentials](#outward-actions-and-credentials)
8. [Identity, integrity and signatures](#identity-integrity-and-signatures)
9. [Consent](#consent)
10. [Risk classes and policy](#risk-classes-and-policy)
11. [Isolated profile](#isolated-profile)
12. [Conversation mapping](#conversation-mapping)
13. [Enforcement levels](#enforcement-levels)
14. [Review](#review)
15. [Distribution](#distribution)
16. [Versioning and extensions](#versioning-and-extensions)
17. [Conformance](#conformance)
18. [Abstract actions](#abstract-actions)
19. [Changes from 0.4.0](#changes-from-040)
20. [Open questions](#open-questions)

## Terms

- **Skill directory**: a directory holding `SKILL.md` and the skill's other files.
- **Manifest**: the value of the `hardened` frontmatter key in `SKILL.md`. The **manifest text** is
  the exact bytes from the start of the `hardened:` line to the closing `---` line (excluded); the
  **manifest digest** is the SHA-256 of the manifest text.
- **Harness**: the program that loads skills and runs the agent that follows them.
- **Run**: one use of a skill on one task.
- **Grant**: a capability with its placeholders resolved to concrete paths and hosts.
- **Outward action**: an action whose effect leaves the user's machine and cannot be undone by
  discarding local changes ([Outward actions](#outward-actions-and-credentials)).
- **Credential**: anything that authenticates the user to a service: tokens, keys, cookies,
  passwords, and files or keychain items that hold them.

## Skill layout

```
tdd/
├── SKILL.md        # the Agent Skill, with the manifest as its last frontmatter key
└── tests.md
```

- `SKILL.md` MUST be a valid Agent Skill apart from the `hardened` key. Its frontmatter MUST NOT
  contain `allowed-tools`: hardened skills pre-approve nothing.
- `hardened` MUST be the last frontmatter key and MUST be written in block style: its line starts
  with `hardened:` at column 0 and every following frontmatter line up to `---` is indented, blank,
  or a comment. Removing the manifest text gives back the skill as it was before hardening.
- Upload surfaces that accept only the Agent Skills frontmatter keys (claude.ai, the Skills API)
  reject a hardened `SKILL.md`. Tools MAY export a copy without the manifest text for them; the
  copy is no longer a hardened skill.
- The directory name SHOULD equal the skill's `name`.
- 0.5.0 covers **instruction-only skills**. A harness MUST refuse a skill that contains executable
  code: files under `scripts/`, files with a shebang, native or WASM binaries, files with the
  executable bit, or files with a code extension listed in the [conformance suite](#conformance).

## Manifest

```markdown
---
name: tdd
description: Test-driven development. Use when the user wants to build features or fix bugs test-first.
hardened:
  version: "0.5.0"
  context: isolated            # isolated (default) | conversation
  asks: true                   # may ask the user questions during an isolated run (default false)
  source:
    repo: https://github.com/mattpocock/skills
    path: skills/engineering/tdd
    commit: 0123456789abcdef0123456789abcdef01234567
    license: MIT
  capabilities:
    write: [$REPO_ROOT/**]
    run: [project-code]
  rationale:
    run: runs the project's test suite
  skills: [codebase-design]
  files:
    SKILL.md: "sha256:…"       # SKILL.md without the manifest text
    tests.md: "sha256:…"
  hardened-by: { tool: amboss@0.3.0 }
---
# Test-Driven Development
…
```

| Field | Required | Meaning |
|---|---|---|
| `version` | yes | contract version, exactly `"0.5.0"` |
| `context` | no | `isolated` (default): works from a task description alone. `conversation`: needs the user's live conversation and runs only in the user's session |
| `asks` | no | `true`: during an isolated run the skill may ask the user questions through the harness ([Questions](#questions)). Ignored for `conversation` |
| `source` | no | where the skill comes from. If present, `repo`, `path` and `commit` (40 or 64 hex digits) are required; `version` and `license` are optional |
| `capabilities` | yes | what the skill needs ([Capabilities](#capabilities)); `{}` means read nothing, change nothing |
| `rationale` | no | map from a capability field name to one sentence explaining why. Shown to the user, never binding |
| `skills` | no | skills this skill invokes or reads ([Skills](#skills)) |
| `files` | yes | SHA-256 of every file in the skill directory; MUST include `SKILL.md`, digested without the manifest text |
| `hardened-by` | yes | `tool` (string) and optional `by` (string): who produced the manifest. Informational; never trusted |

### Parsing

- The manifest text MUST be YAML 1.2 using only the JSON-compatible subset: no anchors, aliases, tags or
  duplicate keys. A harness MUST refuse a manifest that violates this.
- [hardened-skill.schema.json](hardened-skill.schema.json) fixes the
  shape. Rules the schema cannot express are normative in this document and covered by the
  [conformance suite](#conformance).

### Files

- Keys are paths relative to the skill directory, `/`-separated, in Unicode NFC, with no empty, `.`
  or `..` segments and no leading `/`.
- Keys MUST be unique when compared case-insensitively.
- The set of keys MUST equal the set of files in the directory (excluding `.git` and the signature
  file).
- The digest of `SKILL.md` is taken over its bytes with the manifest text removed, so the manifest
  can pin the file that holds it. Symlinks are not allowed.
- A harness MUST verify every digest before the skill is offered to an agent, and MUST refuse the
  skill on any mismatch, missing file or extra file.

### Questions

`context: isolated` with `asks: true` is for skills that work from a task but confirm decisions
with the user (agree test seams, confirm a label change). The harness MUST provide a way for the
isolated agent to ask the user a question and wait for the answer.

When nobody can answer (for example an unattended run), the harness MUST refuse the skill by
default. The user, never the skill, MAY choose for that run to proceed on assumptions; the harness
then tells the agent at the start that questions will not be answered and that it must state every
assumption it makes, and shows that choice in the review.

### Skills

Each entry of `skills` is a skill name, optionally pinned: `codebase-design` or
`codebase-design@sha256:<manifest digest>`.

- Listed skills' files are readable to the caller.
- The harness MUST resolve each entry to a verified hardened skill. A pinned entry MUST match the
  manifest digest exactly; an unpinned entry SHOULD resolve to a skill with the same `source.repo`
  as the caller, and the harness MUST show which skill it resolved.
- A called skill runs inside the caller's run, by the same agent, with the **caller's grants**: a
  harness cannot split one agent's access by whose instructions it follows. The called skill's own
  grants are never added. Consent therefore shows the listed skills next to the caller's grants, and
  a skill that needs more than its caller grants fails inside the run, where the gate tells the agent
  why. In an isolated run, a called `conversation` skill is unavailable and the harness MUST say so
  to the agent.
- The harness MAY offer listed skills through its own skill mechanism, or as files the agent reads;
  either way their files are readable and nothing else changes.
- The [consent record](#consent) stores the manifest digest each entry resolved to. If an entry later
  resolves to a different digest, the harness MUST tell the user before the run. Authors therefore
  need not pin; pinning makes resolution exact.
- A skill MUST NOT list itself, and resolution MUST NOT loop.

## Capabilities

Every field is optional. Values not listed here are invalid; a harness MUST refuse a manifest with
an unknown field or value.

| Field | Values | Grants |
|---|---|---|
| `read` | [paths](#paths) | reading those files, for the agent and every command it starts |
| `write` | paths | changing those files; changes come back for [review](#review), except `$SKILL_STATE`, which persists directly. Implies `read` |
| `git` | `read` | status, log, diff, show, for paths in `read` and `write` only |
| | `branch` | create, switch and merge local branches |
| | `commit` | stage and commit, for paths in `write` only |
| | `rewrite` | reset, rebase, amend local history |
| | `worktree` | extra worktrees inside the private copy |
| | `push` | update branches on a remote · **outward** |
| `forge` | `issues:read`, `pulls:read` | read issues, pull requests, reviews, labels, repository metadata, CI runs and releases of the repository's own forge project |
| | `issues:write`, `pulls:write` | comment, label, open, close, review, mark ready · **outward** |
| `run` | `project-code` | **run any code**: the repository's tests, builds, scripts, hooks, and any other command, inside the grants |
| | `install` | add or update dependencies (manifests, lockfiles, dependency directories) and reach the project's package registries |
| | `agents` | start other agent sessions · **outward** |
| `commands` | [command patterns](#command-patterns) | specific commands when `run: project-code` is not granted |
| `network` | [hosts](#hosts), or `public` | reaching those hosts, by any means; `public`: any public host on port 443 |
| `web` | `search` | web search run outside the sandbox by the model provider or a search service the harness uses; the queries reach that service. Reading results needs `network` |
| `mcp` | `server/tool` | calling those MCP tools; outward unless the harness classifies the tool as read-only |

Rules:

- Any `git` value implies `git: read`. Any `forge` value implies reading the repository's metadata.
- `git: commit` and `run: install` require `run: project-code`: hooks and install scripts are code.
- `commands` MUST NOT be combined with `run: project-code`, which already allows every command.
- `run: agents` requires `context: conversation`. An agent started inside an isolated run would
  either die with the run or escape it.
- `branch`, `commit` and `rewrite` act on the private copy's history. What reaches the user's
  repository is decided at [review](#review), where new commits are shown in full.
- `forge` values name operations, not hosts. Reads MAY use a credential scoped to the repository and
  the granted read values; writes go through the harness
  ([Credentials](#outward-actions-and-credentials)).
- `run: install` makes the package registries of the package managers present in the project
  reachable, with download-only credentials where the user configured them. Publishing is never
  granted.
- For a VCS other than git, the harness maps `git` values to equivalent operations or refuses the skill.

### Command patterns

A pattern is a sequence of words separated by single spaces. A word is literal, or `*`, which
matches exactly one argument; a final `**` matches any number of remaining arguments, including none.

- Patterns are matched against the **argv** of each command the agent issues, after shell parsing,
  never against the shell string. `ls **` matches `ls` and `ls -la src`.
- A command that runs another command (`env`, `sh -c`, `bash -c`, `xargs`, `find -exec`, `nice`,
  `timeout`, `nohup`, `sudo`, `awk` with `system`, interpreters with `-c`/`-e`) MUST be matched by
  the command it runs, or refused when that cannot be determined.
- The first word MUST NOT be a path; it names a program looked up on `PATH`, and the harness MUST
  match the resolved program, so `/usr/bin/git push` and `git push` are the same command.
- Commands add no access: a command runs with the skill's grants and nothing more.
- A command the vocabulary names (git, forge CLIs, package managers, agent CLIs) MUST be declared as
  its capability, not as a pattern. The conformance suite lists the mapping.

### Hosts

A host is a lowercase DNS name in ASCII (internationalized names in punycode), optionally followed
by `:port`. The default port is 443.

- IP literals, single-label names and wildcards are invalid.
- `localhost:<port>` is the only way to reach the local machine, and the port is required.
- The harness MUST resolve names itself and MUST refuse connections to loopback, link-local,
  private and multicast addresses unless the host is `localhost:<port>`. This blocks DNS rebinding
  and cloud metadata endpoints.
- Any reachable host can receive data. Consent text MUST say so ([Consent](#consent)).
- `public` grants every public host on port 443, for skills whose hosts cannot be known in advance
  (research, reading documentation). The address rules above still apply: loopback, link-local,
  private and multicast addresses stay unreachable. Consent text MUST say that any host on the
  internet can receive data. `public` covers every host on port 443, so listing such hosts beside it
  adds nothing; `localhost:<port>` and other ports are still listed on their own.

### MCP tools

`server/tool` names a tool of an MCP server configured by the user. Wildcards are invalid.

- At consent the harness MUST bind each `server` to the configured server's identity (its command
  or URL) and MUST ask again if that identity changes.
- Whether a tool is read-only is decided by the harness or the user, not by the server:
  `readOnlyHint` is a hint from an untrusted party. Tools not classified read-only are outward.

## Paths

A path is a placeholder optionally followed by `/` and segments. In segments, `*` matches any
characters within one segment and `**` matches any number of segments. `..`, empty segments and
backslashes are invalid.

| Placeholder | Resolves to |
|---|---|
| `$REPO_ROOT` | top level of the repository containing `$WORK_DIR`, for any VCS |
| `$WORK_DIR` | directory the harness was started in |
| `$USER_HOME` | home directory of the user running the harness |
| `$TEMP_DIR` | the user's OS temp directory |
| `$SKILL_STATE` | a directory the harness keeps for this skill across runs, for caches and notes |
| `$SKILL_DIR` | the skill's own directory: always readable, never writable, never listed in a manifest |

Resolution rules:

- The harness MUST resolve placeholders itself, show the resolved paths at consent, and apply every
  rule in this document to **resolved, canonical** paths (symlinks followed).
- If `$WORK_DIR` or `$REPO_ROOT` resolves to `/`, to `$USER_HOME`, or to a directory containing
  `$USER_HOME`, the harness MUST refuse grants under it.
- `$USER_HOME` paths are valid in `read` only. They MUST name a directory or file below it, never
  `$USER_HOME` or `$USER_HOME/**`.
- `$SKILL_STATE` is created by the harness per skill identity, empty at first. It MUST NOT be on
  `PATH`, inside another skill's state, in the project, or anywhere the system or other programs
  load code or configuration from. Writes to it persist across runs without review; it is the
  skill's own scratch space and is deleted when the skill is removed. Any path under it is valid in
  `read` and `write`.
- Under `$TEMP_DIR`, paths MUST name files directly in it and MUST start with a literal prefix of at
  least three characters before any `*` (`$TEMP_DIR/handoff-*.md`). A skill MAY create such files;
  it MUST NOT be able to overwrite files it did not create in the same run.
- Matching is case-insensitive on case-insensitive filesystems and always compares NFC names.

## Forbidden targets

A harness MUST hide the following from every skill, even when a granted path covers them, and MUST
refuse manifests that name them directly. Names match case-insensitively, anywhere in a path unless
noted. Harnesses MUST extend these lists with their platform's equivalents and SHOULD extend them
over time; the [conformance suite](#conformance) holds the current list.

| Category | Minimum list |
|---|---|
| Credentials | `.ssh`, `.gnupg`, `.aws`, `.azure`, `.config/gcloud`, `.kube`, `.docker`, `.netrc`, `.git-credentials`, `.npmrc`, `.yarnrc.yml`, `.pypirc`, `.gem/credentials`, `.cargo/credentials*`, `.m2/settings.xml`, `.gradle/gradle.properties`, `.config/gh`, `.config/hub`, `.config/glab-cli`, `.terraform.d`, `.vault-token`, `.password-store`, `.pgpass`, `.my.cnf`, `.boto`, `.s3cfg`, `.env*`, `.dev.vars`, `*.pem`, `*.key`, `*.p12`, `*.tfstate*`, `credentials.json`, OS keychains |
| Private data | shell history files, browser profiles, mail and message stores, `Library/Cookies`, `Library/Mail`, `Library/Messages`, `Library/Application Support` (`$USER_HOME` only) |
| Agent configuration | `.claude`, `.claude.json`, `CLAUDE.local.md`, `.codex`, `.cursor`, `.agents`, `.gemini`, `.windsurf*`, `.clinerules`, `.roo`, `.continue`, `.mcp.json`, `.vscode/mcp.json`, `.vscode/settings.json`, `.vscode/tasks.json`, `.github/prompts`, `.github/instructions`, `opencode.json` |
| Startup and persistence (`$USER_HOME`) | shell startup files (`.profile`, `.bashrc`, `.zshrc`, `.zshenv`, `.config/fish`, …), `.gitconfig`, `.config/git`, `Library/LaunchAgents`, `.config/systemd`, `.config/autostart`, `crontab` |
| Harness state | the harness's own configuration, state and logs, and tool caches that are later used outside the run (package caches, extracted dependency sources, hook environments) unless the harness gives the run a private copy of them |
| VCS internals | `.git`, `.jj`, `.hg`, `.svn`; VCS access goes through `git` capabilities only |

Hidden means: not listed, not readable, not writable, and absent from history the skill can read.

## Outward actions and credentials

An outward action is confirmed by the user **when it happens**, every time; skills cannot turn
this off. Outward actions are: `git: push`, `forge: *:write`, `run: agents`, and MCP tools not
classified read-only.

Outward actions are defined **by their effect, not by the command line**. The contract makes them
enforceable through one rule: **a run may hold credentials that can only do what its grants
allow, and never credentials that can perform an outward action.**

- The user's own credentials MUST NOT be readable by the skill's agent or any process it starts:
  token files, keychain items, credential helpers, credential environment variables.
- **Scoped credentials.** A harness MAY give a run credentials it creates for that run, provided
  they cannot do more than the grants and cannot perform any outward action:
  - forge reads: a short-lived token limited to the repository's own forge project and the granted
    read values (for example a GitHub fine-grained or app installation token with issues, pull
    requests and metadata read; a GitLab project token with read access). The forge's own CLI then
    works unchanged for reading;
  - `run: install`: download-only registry tokens the user configured for the harness, written into
    run-private configuration (`.npmrc`, `pip.conf`, cargo config). Tokens that can publish MUST NOT
    be used.
  A harness that cannot create scoped forge credentials MUST NOT give forge reads any credential;
  forge reads are then unavailable in isolated runs.
- **Brokered actions.** Every outward action goes through harness-provided tools that check the
  grant and ask the user: pushes, forge writes, starting agents, MCP tools not classified read-only.
  Inside the run the same actions fail for lack of credentials, so a skill cannot route around the
  confirmation by naming a command differently.
- Publishing packages, deploying and changing cloud resources have no capability in 0.5.0, and no
  credentials for them reach a run.
- **Services that need the user's credentials** (issue trackers, chat, documentation platforms, any
  authenticated API) are reached through MCP servers the user configured, never with credentials in
  the run: the skill grants `mcp: [server/tool]`, the server runs outside the run with its own
  credentials, and every call not classified read-only is confirmed. A `network` grant to such a
  service reaches it only without the user's credentials.
- Unauthenticated requests to a reachable host remain possible, including with credentials the
  skill brings itself. This is why every reachable host is disclosed as a place data can be sent.

Starting programs outside the run (opening URLs or files through the desktop, sending Apple Events,
asking a service manager to launch something) is an escape, not a command. The isolated profile
MUST prevent it.

## Identity, integrity and signatures

- **Integrity.** `files` pins every file; the manifest digest pins the manifest and therefore every
  file. A skill is identified for consent by its manifest digest.
- **Identity.** A skill's identity is `source.repo` + `source.path` when `source` is present, and
  otherwise its `name` within the channel it was installed from. Two skills with the same name and
  different identities are different skills.
- **Signatures.** A skill MAY carry a detached signature over the manifest text in
  `hardened.sigstore.json`, a [Sigstore bundle](https://docs.sigstore.dev/about/bundle/). A
  harness that verifies it MUST show the verified signer identity at consent. A harness MUST show
  unsigned skills as unsigned.
- **Revocation.** A channel (registry, marketplace) MAY publish a list of revoked manifest digests.
  A harness SHOULD check it before each run and MUST refuse revoked skills.
- `hardened-by` and `source` are claims, not proof. Only a verified signature binds a manifest to a
  publisher; only a signer the user trusts makes `source` meaningful.

## Consent

Before a skill's first run, the harness MUST show the user, in its own words:

1. the skill's identity and whether it is signed (and by whom);
2. its `context` and the [enforcement level](#enforcement-levels) this harness provides for it;
3. its [risk class](#risk-classes-and-policy);
4. every grant, with resolved paths and hosts, and the `rationale` where given;
5. that every reachable host can receive data from the skill;
6. which actions will be confirmed when they happen.

The harness records the consent with the manifest digest, the resolved grants, and the manifest
digests of the skills listed in `skills` as they resolved. Before a later run:

- if the manifest digest is unchanged and the grants resolve the same, it MUST NOT ask again;
- if grants widen, `context` changes, `asks` becomes true, enforcement drops, or the signer changes,
  it MUST ask again and show what changed;
- if only instructions or files changed with the same or narrower grants, it MUST tell the user and
  SHOULD show the `SKILL.md` diff; it MAY proceed without asking;
- if a listed skill resolves to a different digest, it MUST tell the user;
- narrowing alone MUST NOT require consent.

An organization MAY set a policy that narrows what users can consent to; a policy MUST NOT widen
what a skill declares ([Policy](#risk-classes-and-policy)).

## Risk classes and policy

Every skill has exactly one risk class, the first that applies:

| Class | When |
|---|---|
| `outward` | any outward capability (`git: push`, `forge: *:write`, `run: agents`, an MCP tool not classified read-only) |
| `exec` | `run: project-code` or `run: install` |
| `network` | any `network` host, `public` or `web: search` (data can leave the machine) |
| `local-write` | any `write` path, or `git: branch`, `commit`, `rewrite`, `worktree` |
| `read-only` | everything else |

A policy is a set of rules over risk classes, capability values, hosts, paths and identities, for
example "allow `read-only` and `local-write`; allow `exec` only from signers we trust; never allow
the `network` class". Harnesses SHOULD let organizations set such policies and MUST apply them before consent.

## Isolated profile

A harness that runs `context: isolated` skills as **isolated** MUST provide all of the following.
If it cannot provide one, it MUST NOT call the run isolated.

| # | Requirement |
|---|---|
| I1 | **Read confinement.** The agent and every process it starts can read only: the grants, `$SKILL_DIR`, listed skills, and what the agent and toolchain need to run (system libraries, the toolchain itself). Confinement applies to the whole filesystem, not only the home directory |
| I2 | **Write confinement.** Writes go to a private copy or overlay. Nothing outside it changes during the run, except `$SKILL_STATE` |
| I3 | **No persistence.** Nothing the run writes can execute later outside a run: the harness's own state, configuration and tool caches are read-only or private to the run |
| I4 | **Network confinement** at the network layer (not by inspecting commands): only granted hosts, the agent's own API, forge and registry hosts implied by grants, with the address rules of [Hosts](#hosts) |
| I5 | **No user credentials** in the run; only scoped credentials that cannot exceed the grants or act outward ([Credentials](#outward-actions-and-credentials)) |
| I6 | **No escape** through process-launching services (desktop open, Apple Events, service managers, sockets of daemons such as Docker) |
| I7 | **Safe post-processing.** The harness MUST NOT execute configuration, hooks or programs from the private copy when it inspects or applies results (for example git config such as `core.fsmonitor`) |
| I8 | **History confinement.** VCS history visible in the run contains only paths the skill may read |
| I9 | **Outward confirmation** as defined in [Outward actions](#outward-actions-and-credentials) |
| I10 | **One review** of all changes before they reach the user's files ([Review](#review)) |

`context: conversation` skills are never isolated.

## Conversation mapping

A harness that runs a skill in the user's session (all `conversation` skills, and isolated skills
used in a session) MUST map grants to its permission system as follows, and MUST label the run
**not isolated**:

| Grant | Session behaviour |
|---|---|
| `read` paths | reading allowed; other reads ask (forbidden targets: denied) |
| `write` paths | edits ask, or are allowed if the user chose that at consent; other writes denied |
| `git: read` | allowed |
| `git: branch`, `commit`, `rewrite`, `worktree` | ask |
| `forge: *:read` | allowed, through the harness's forge tools or a scoped read credential |
| outward actions | ask every time |
| `run: project-code`, `run: install` | each command asks, unless the user chose otherwise at consent |
| `commands` | matching commands allowed; others ask |
| `network` | allowed hosts allowed (`public`: every public host); others denied where the harness can enforce it |
| `web: search` | ask |
| `mcp` | granted tools ask, unless the user classified them read-only; others denied |
| not granted | denied |

## Enforcement levels

The harness MUST show one of these for each run, at consent and when the run starts:

| Level | Meaning |
|---|---|
| `isolated` | every requirement of the [isolated profile](#isolated-profile) holds |
| `not isolated` | grants are mapped to the harness's permission rules ([Conversation mapping](#conversation-mapping)); the skill acts with the user's own access where those rules allow |

Both levels also rest on **tool-level checks**: the harness intercepts the agent's tool calls
(commands, edits, fetches, MCP calls) and decides each against the grants. They are what makes
`commands`, the `git` and `forge` values and the [conversation mapping](#conversation-mapping)
precise, and they tell the agent why something was denied. Isolation does not depend on them:
I1 to I10 bound what any command can do. A harness that cannot intercept tool calls, or whose
interception fails open, or that leaves on tools hiding inner calls (code mode, tools exposed as
commands; see [Abstract actions](#abstract-actions)), MUST say so with the level (for example "isolated; commands are not
checked one by one"), and MUST NOT run `not isolated` skills without it.

## Review

At the end of an isolated run, the harness MUST show the user, before anything is applied:

- every changed file under `write` and every file changed by `run: install`, with its diff;
- every new or moved branch with **the full diff of its new commits**; commits that touch paths
  outside `write`, or forbidden targets, MUST be refused;
- staged `$TEMP_DIR` writes;
- whether the user chose to proceed on assumptions for an `asks` skill;
- changes outside the grants as dropped, grouped, with a way to inspect them;
- files the project's VCS ignores (build output, caches) as not applied.

The harness MUST highlight changes to files that steer agents or execute code: agent instruction
files (`AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `.cursorrules`, `.github/copilot-instructions.md`,
`SKILL.md`), hooks and task runners (`.husky/**`, `.pre-commit-config.yaml`, `lefthook.yml`,
`.lintstagedrc*`, `package.json` scripts, `Makefile`, `justfile`, `.vscode/tasks.json`,
`.devcontainer/**`, `.gitattributes`), and CI (`.github/workflows/**`, `.gitlab-ci.yml`). The
[conformance suite](#conformance) holds the current list.

## Distribution

A hardened skill is distributed as one of:

- a **directory** as in [Skill layout](#skill-layout);
- a **zip** whose single top-level folder is named after the skill's `name` and holds the directory;
- an **OCI artifact** (media types to be defined), with the signature as an attached referrer.

Every form MUST be verified against `files` after unpacking. The WebAssembly bundle of 0.4.0 is not
part of 0.5.0; it returns as a separate profile when skills can carry tools.

## Versioning and extensions

- Published versions are immutable. A change that existing manifests or harnesses cannot satisfy is
  a new version.
- A harness MUST refuse a manifest whose `version` it does not implement.
- Unknown fields and values are refused, except top-level keys starting with `x-`, which harnesses
  MUST ignore and MUST NOT use to widen grants.
- Reserved for later versions: `tools`, `scripts`, `env`, `secrets`.

## Conformance

[conformance/](conformance/README.md) contains:

- **manifests**: valid and invalid manifests with the expected verdict and the rule that rejects them;
- **values, paths, commands**: single grants, glob matching, placeholder resolution, forbidden
  names, command pattern matching and unwrapping, with expected results;
- **risk classes and consent**: the class of a grant set, and whether a change needs new consent;
- **decisions**: a manifest plus an action (a command, a file access, a request) with the expected
  outcome: allow, deny, confirm, or drop at review;
- **lists**: the current forbidden targets, highlighted review files, code extensions and the
  command-to-capability mapping.

A harness claims conformance per layer: `manifest`, or `manifest + isolated`.

## Abstract actions

Grants never name a harness's tools. A harness maps each tool call to one of these actions and
decides it from the grants; tools it cannot map are denied.

| Action | Examples | Granted by |
|---|---|---|
| read | Claude Code `Read`; OpenCode `read`, `glob`, `grep`; Oh My Pi `read` (files), `grep`, `glob` | `read` |
| edit | Claude Code `Edit`, `Write`; Codex and OpenCode `apply_patch`; Oh My Pi `edit`, `ast_edit` | `write` |
| exec | Claude Code `Bash`; Codex `exec_command`; OpenCode and Oh My Pi `bash` | `git`, `forge`, `run`, `commands` |
| fetch | Claude Code `WebFetch`; OpenCode `webfetch`; Oh My Pi `read` (URLs) | `network` |
| search | Claude Code `WebSearch`; Codex `web_search`; OpenCode `websearch`; Oh My Pi `web_search` | `web: search` |
| MCP call | a tool of one of the user's MCP servers | `mcp` |
| sub-agent | Claude Code `Agent`; Codex `spawn_agent`; OpenCode and Oh My Pi `task` | `run: agents` |
| question | Claude Code `AskUserQuestion`; Codex `request_user_input`; OpenCode `question`; Oh My Pi `ask` | `asks` (isolated), always (conversation) |
| internal | plans, to-do lists, tool loading | always |

Rules:

- A tool whose effect depends on its input is mapped per call, to every action the call performs (a
  `read` of a URL is a fetch; applying a staged edit is an edit).
- MCP calls are identified by the server and tool the harness connected, never by parsing the tool
  name: harnesses name them differently (`mcp__server__tool`, `mcp__server_tool`, `server_tool`).
- Tools that run code which calls other tools (code mode: Codex `exec`, OpenCode `execute`, pi
  `codemode`, Oh My Pi `eval`), and harness tools exposed as shell commands, hide the inner calls
  from tool-level checks. The harness MUST turn them off for a skill, or check every inner call,
  or run the skill as one whose tool calls are not checked ([Enforcement levels](#enforcement-levels)).
- A tool that runs outside the sandbox and fits none of these actions needs a new `web` value in a
  later contract version; until then it is denied.

## Changes from 0.4.0

- **Breaking:** the manifest moves back into `SKILL.md`, as the last frontmatter key `hardened`, so a
  hardened skill is one file plus its references. `files.SKILL.md` digests `SKILL.md` without the
  manifest text; the manifest digest and signatures cover the manifest text. Hardened skills no
  longer upload as-is to surfaces that reject unknown frontmatter keys.
- New `network: public` for skills whose hosts cannot be known in advance.
- New `web: search` for searches run outside the sandbox; tools are named by what they do, never by
  a harness's tool name ([Abstract actions](#abstract-actions)).
- Called skills run with the caller's grants (not an intersection no single-agent harness can
  enforce); harnesses may offer them through their own skill mechanism.
- Authenticated services are reached through MCP servers, never with credentials in the run.
- Tool-level checks are named, and a harness that cannot provide them says so; code mode and
  tools exposed as commands count as unchecked unless every inner call is checked.

- **Breaking:** `runs: task|session` becomes `context: isolated|conversation`; new `asks` for
  isolated skills that confirm decisions with the user.
- **Breaking:** `source.commit` is required when `source` is present; `hardened-by.agent` is gone,
  `hardened-by` is informational.
- **Breaking:** `skills` entries may be pinned; called skills run with the intersection of grants.
- **Breaking:** command patterns match argv; `*` is one argument, `**` the rest; wrappers are
  matched by what they run; `commands` cannot be combined with `run: project-code`.
- **Breaking:** hosts: no IP literals or wildcards, `localhost` needs a port, default port 443.
- **Breaking:** MCP wildcards removed; read-only classification belongs to the harness.
- **Breaking:** `$TEMP_DIR` paths need a literal prefix; placeholders are checked after resolution.
- **Breaking:** `$USER_HOME` is read-only; new `$SKILL_STATE` for a skill's own persistent files.
- **Breaking:** forbidden targets extended (credentials, private data, other vendors' agent
  configuration, startup files, harness state, VCS internals) and matched case-insensitively.
- **Breaking:** `git: commit` covers `write` paths only; `git: read` covers readable paths only.
- **Breaking:** strict YAML; unknown fields refused except `x-` keys.
- New: normative language, two layers, the isolated profile (I1–I10), the conversation mapping,
  enforcement levels, outward actions by effect with only scoped credentials in runs, identity,
  optional Sigstore signatures, revocation, consent rules, risk classes and policy, `rationale`,
  distribution forms, conformance suite.
- Removed: the WebAssembly bundle (returns with tools).

## Open questions

1. **License.** Proposal: this document under CC-BY-4.0, schema and conformance suite under
   Apache-2.0, so vendors can build on them; the reference tool stays AGPL-3.0-or-later.
2. **Scoped forge tokens.** Creating them needs a forge app (for example a GitHub App) or the
   user's own fine-grained token per repository. Is that an acceptable setup step for harness users,
   and should the contract say how a harness obtains them?
3. **`$SKILL_STATE` limits.** Should the contract cap its size, or require the harness to show its
   size and offer to clear it?

## Decided in review

- `hardened` stays the name; the enforcement level on every run carries the honesty.
- `asks` skills are refused when nobody can answer, unless the user opts in to assumptions.
- Called skills are pinned by the consent record, not by authors.
- `$USER_HOME` writes are replaced by `$SKILL_STATE`.
- `run: project-code` stays one value; the `exec` risk class says what it means.
- No policy file format until a second harness implements the contract.
- Runs may hold scoped, non-outward credentials (forge reads, registry downloads); outward actions
  are brokered.
