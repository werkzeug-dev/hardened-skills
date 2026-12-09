# Hardened skill contract 0.6.0 (draft)

**Status: draft.** Not published and not yet implemented: `amboss` implements
[0.5.0](../0.5.0/README.md). Published versions are immutable; this one may change until it is
published.

A hardened skill is an [Agent Skill](https://agentskills.io/specification) whose frontmatter
carries a manifest, `hardened`, that declares what the skill needs and pins every file. A **harness** (the program
that runs agents: Claude Code, Codex, an IDE, a cloud sandbox) reads the manifest, asks the user for
consent once, enforces what it can, and says plainly what it cannot.

0.6.0 widens the vocabulary from "what a skill does to the repository" to "what a skill does with
the user's accounts, tools and machine". A survey of every skill skills.sh lists (about 18,600 live)
found that most popular skills drive a vendor account through its CLI, API or MCP server; 0.5.0 fits
about half of them, 0.6.0 about 86% ([survey](../../reports/Capability%20survey%20including%20sitemap%20skills.md)).
Every route to an account runs through a **broker** outside the run, under rules meant to hold even
when the agent is steered by hostile content.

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
5. [Services](#services)
6. [Paths](#paths)
7. [Forbidden targets](#forbidden-targets)
8. [Outward actions and credentials](#outward-actions-and-credentials)
9. [Out of scope](#out-of-scope)
10. [Identity, integrity and signatures](#identity-integrity-and-signatures)
11. [Consent](#consent)
12. [Risk classes and policy](#risk-classes-and-policy)
13. [Isolated profile](#isolated-profile)
14. [Conversation mapping](#conversation-mapping)
15. [Enforcement levels](#enforcement-levels)
16. [Review](#review)
17. [Distribution](#distribution)
18. [Versioning and extensions](#versioning-and-extensions)
19. [Conformance](#conformance)
20. [Abstract actions](#abstract-actions)
21. [Changes from 0.5.0](#changes-from-050)
22. [Open questions](#open-questions)

## Terms

- **Skill directory**: a directory holding `SKILL.md` and the skill's other files.
- **Manifest**: the value of the `hardened` frontmatter key in `SKILL.md`. The **manifest text** is
  the exact bytes from the start of the `hardened:` line to the closing `---` line (excluded); the
  **manifest digest** is the SHA-256 of the manifest text.
- **Harness**: the program that loads skills and runs the agent that follows them.
- **Run**: one use of a skill on one task.
- **Grant**: a capability with its placeholders resolved to concrete paths, hosts and accounts.
- **Broker**: the part of the harness that performs actions outside the run on the skill's behalf:
  service calls and outward actions. It holds the credentials the run never sees.
- **Vendor profile**: a conformance-suite entry that says exactly which calls of one CLI, API or
  MCP server the broker may make, and which of them are reads ([Vendor profiles](#vendor-profiles)).
- **Outward action**: an action whose effect leaves the run and cannot be undone by discarding
  local changes: a change to the user's accounts, to a remote repository, to another agent, or to a
  local app ([Outward actions](#outward-actions-and-credentials)).
- **Credential**: anything that authenticates the user to a service: tokens, keys, cookies,
  passwords, and files or keychain items that hold them.
- **Author text**: every string the skill supplies: `name`, `description`, the body, `rationale`,
  service ids, `{label}` names, credential names and `env` values. Author text is never harness text
  ([Consent](#consent)).

## Skill layout

```
lark-doc/
├── SKILL.md            # the Agent Skill, with the manifest as its last frontmatter key
├── references/api.md
└── scripts/export.py   # allowed with run: scripts
```

- `SKILL.md` MUST be a valid Agent Skill apart from the `hardened` key. Its frontmatter MUST contain
  only the keys `name`, `description`, `license`, `compatibility`, `metadata`,
  `disable-model-invocation` and `hardened`; a harness MUST refuse any other key (`allowed-tools`,
  `hooks`, `mcp`, `model`, `paths`, …). Hardened skills pre-approve nothing, register nothing and
  activate themselves by nothing.
- `disable-model-invocation` only restricts: its one allowed value is `true`, and it limits
  activation to explicit invocation by the user. A harness that does not support it MUST NOT
  activate the skill implicitly.
- The directory name SHOULD equal the skill's `name`.
- Upload surfaces that accept only the Agent Skills frontmatter keys (claude.ai, the Skills API)
  reject a hardened `SKILL.md`. Tools MAY export a copy without the manifest text for them; the
  copy is no longer a hardened skill.
- **Executable code.** A skill that contains executable code (files under `scripts/`, files with a
  shebang, files with the executable bit, or files with a code extension listed in the
  [conformance suite](#conformance)) MUST grant `run: scripts`; a harness MUST refuse it otherwise.
  Native and WASM binaries remain refused.
- **Self-contained.** Every instruction the skill needs and every file its text or scripts read or
  run MUST be pinned in `files`, or belong to a skill listed in `skills`. Content fetched at run
  time is data, never instructions ([Out of scope](#out-of-scope)). Paths outside the skill
  directory (`../_shared/`, repository-root scripts) and harness install paths
  (`~/.claude/skills/<name>/`, `${CLAUDE_PLUGIN_ROOT}`) are invalid; tools SHOULD rewrite them
  to `$SKILL_DIR` or vendor the file when hardening.

## Manifest

```markdown
---
name: lark-doc
description: Read and edit Lark documents. Use when the user asks about a Lark or Feishu doc.
hardened:
  version: "0.6.0"
  context: "isolated"
  asks: true
  source:
    repo: "https://github.com/larksuite/cli"
    path: "skills/lark-doc"
    commit: "0123456789abcdef0123456789abcdef01234567"
    license: "MIT"
  capabilities:
    write: ["$OUTPUT_DIR/**"]
    run: ["scripts"]
    tools: ["pypi:markdownify@0.13.1"]
    services:
      lark:
        access: ["read", "write"]
        account: "{tenant}"
        via: { cli: "npm:@larksuite/cli@1.4.2" }
  rationale:
    services: "Reads and edits the documents the user names."
  files:
    SKILL.md: "sha256:…"
    references/api.md: "sha256:…"
    scripts/export.py: "sha256:…"
  hardened-by: { tool: "amboss@0.4.0" }
---
# Lark documents
…
```

| Field | Required | Meaning |
|---|---|---|
| `version` | yes | contract version, exactly `"0.6.0"` |
| `context` | no | `isolated` (default): works from a task description alone. `conversation`: needs the user's live conversation and runs only in the user's session |
| `activation` | no | `invoked` (default): the skill's instructions apply while it is in use. `session`: the user turns the skill on for a whole session; requires `context: conversation` ([Activation](#activation)) |
| `asks` | no | `true`: during an isolated run the skill may ask the user questions through the harness ([Questions](#questions)). Ignored for `conversation` |
| `source` | no | where the skill claims to come from. If present, `repo`, `path` and `commit` (40 or 64 hex digits) are required; `version` and `license` are optional. A claim, not identity ([Identity](#identity-integrity-and-signatures)) |
| `capabilities` | yes | what the skill needs ([Capabilities](#capabilities)); `{}` means read nothing, change nothing |
| `rationale` | no | map from a capability field name to one sentence explaining why. Author text; never binding |
| `skills` | no | skills this skill invokes, reads or loads ([Skills](#skills)) |
| `files` | yes | SHA-256 of every file in the skill directory; MUST include `SKILL.md`, digested without the manifest text |
| `hardened-by` | yes | `tool` (string) and optional `by` (string): who produced the manifest. Informational; never trusted |

### Parsing

Two readers of one `SKILL.md` (a signer, a scanner, a harness's own skill loader, the verifier) MUST
see the same manifest. Therefore:

- `SKILL.md` MUST be UTF-8 without a byte-order mark, and its frontmatter MUST use LF line endings.
- The frontmatter is the lines between line 1, which is exactly `---`, and the next line that is
  exactly `---`.
- Exactly one frontmatter line starts with `hardened:`. It MUST be at column 0, and every following
  frontmatter line MUST be indented, blank, or a comment. Removing the manifest text gives back the
  skill as it was before hardening.
- The whole frontmatter MUST parse as YAML 1.2 using only the JSON-compatible subset: no anchors,
  aliases, tags or duplicate keys anywhere. Its `hardened` value MUST equal the parse of the
  manifest text alone.
- In the manifest, every scalar that is not a mapping key, a boolean or an integer MUST be a quoted
  string, so YAML 1.1 and 1.2 readers agree.
- A harness MUST refuse a `SKILL.md` that violates any of these.
- [hardened-skill.schema.json](hardened-skill.schema.json) fixes the shape. Rules the schema cannot
  express are normative in this document and covered by the [conformance suite](#conformance).

### Files

- Keys are paths relative to the skill directory, `/`-separated, in Unicode NFC, with no empty, `.`
  or `..` segments and no leading `/`. On-disk names MUST be byte-identical to their keys.
- Keys MUST be unique under Unicode full case folding.
- The set of keys MUST equal the set of files in the directory, excluding only a top-level `.git`
  and a top-level `hardened.sigstore.json`. Neither is visible to the run.
- Every entry MUST be a regular file or directory; symlinks, hard links to files outside the
  directory, and special files are refused.
- The digest of `SKILL.md` is taken over its bytes with the manifest text removed, so the manifest
  can pin the file that holds it.
- A harness MUST verify every digest before the skill is offered to an agent and again at every
  run, against the snapshot the run reads, and MUST refuse the skill on any mismatch, missing file
  or extra file.
- No text of a skill, including `name` and `description`, may enter an agent's context before the
  user has consented to the skill.

### Questions

`context: isolated` with `asks: true` is for skills that work from a task but confirm decisions
with the user (agree test seams, confirm a label change). The harness MUST provide a way for the
isolated agent to ask the user a question and wait for the answer.

- Questions MUST be shown as asked by the named skill and MUST look different from consent and
  confirmation prompts. An answer is never consent and never confirms an outward action.
- The harness MUST NOT offer masked (password) input for questions, and MUST say that the answer is
  visible to the skill and to every host it can reach. Credentials are entered only at consent.
- When nobody can answer (for example an unattended run), the harness MUST refuse the skill by
  default. The user, never the skill, MAY choose for that run to proceed on assumptions; the harness
  then tells the agent at the start that questions will not be answered and that it must state
  every assumption it makes, and shows that choice in the review.

### Activation

`activation: session` is for skills that change how the agent works rather than what it does
(terse answers, minimal code, a review checklist). While such a skill is on, the harness re-supplies
its instructions every turn and after context compaction.

- It requires `context: conversation`. While it is on, the session is `not isolated`.
- Only a direct action of the user turns a session skill on or off. Skills, agents, repository
  files and configuration MUST NOT.
- Activation adds no grants. A `session` skill's capabilities apply only when it is invoked like any
  other skill.
- Its instructions reach the session agent and the session's own sub-agents. They MUST NOT be
  supplied to an isolated run, or to any agent acting under another skill's grants.
- Consent MUST say that the skill's instructions apply to everything the agent does in the session,
  which acts with the session's own permissions, not with this skill's grants. Its risk class is at
  least `exec` ([Risk classes](#risk-classes-and-policy)).

### Skills

Each entry of `skills` is a skill name, optionally pinned: `codebase-design` or
`codebase-design@sha256:<manifest digest>`.

- A skill MUST list every skill whose files its text reads (`../<name>/SKILL.md`), whose
  instructions it loads at run time (a `skill_get` fallback, "install `<name>` first"), or that it
  invokes. Listed skills' files are readable to the caller; their scripts are not run by the
  caller's `run: scripts`.
- The harness MUST resolve each entry to a verified hardened skill. A pinned entry MUST match the
  manifest digest exactly. An unpinned entry MUST resolve only to a skill installed from the same
  channel and location as the caller and, if the caller is signed, signed by the same signer;
  otherwise the harness MUST refuse the caller. The harness MUST show which skill it resolved.
- A called skill runs inside the caller's run, by the same agent, with the **caller's grants**: a
  harness cannot split one agent's access by whose instructions it follows. The called skill's own
  grants are never added. Policy applies to every resolved skill as if it held the caller's grants.
  Consent shows the listed skills next to the caller's grants. In an isolated run, a called
  `conversation` skill is unavailable and the harness MUST say so to the agent.
- The harness MAY offer listed skills through its own skill mechanism, or as files the agent reads;
  either way their files are readable and nothing else changes.
- The [consent record](#consent) stores the manifest digest each entry resolved to. If an entry later
  resolves to a different digest, the harness MUST ask again.
- A skill MUST NOT list itself, and resolution MUST NOT loop.

## Capabilities

Every field is optional. Values not listed here are invalid; a harness MUST refuse a manifest with
an unknown field or value.

| Field | Values | Grants |
|---|---|---|
| `read` | [paths](#paths) | reading those files, for the agent and every command it starts |
| `write` | paths | changing those files; changes come back for [review](#review), except `$SKILL_STATE`. Implies `read` |
| `git` | `read` | status, log, diff, show, blame and remote URLs (credentials stripped), for paths in `read` and `write` only |
| | `local` | create, switch and merge branches; stage and commit paths in `write`; reset, rebase, amend; bisect (without `run`); extra worktrees. All in the private copy |
| | `push` | update branches on remotes configured in the user's repository · **outward** |
| `run` | `project-code` | **run any code**: the repository's tests, builds, scripts, hooks, and any other command, inside the grants |
| | `install` | add or update project dependencies (manifests, lockfiles, dependency directories) through the registry proxy |
| | `scripts` | run the skill's own pinned scripts, inside the grants |
| | `agents` | start agents outside this session (another agent CLI, a background or cloud agent) · **outward** |
| `tools` | [tool entries](#tools) | run named programs |
| `network` | [hosts](#hosts), `public`, or `localhost` | reaching those hosts, by any means, without the user's credentials |
| `provider` | `search` | web search run outside the sandbox by the model provider or a search service the harness uses; query text reaches that service |
| `browser` | `isolated` | drive a browser with its own profile and none of the user's sign-ins ([Browsers](#browsers)) |
| | `session` | drive the user's signed-in browser on granted sites · **outward** ([Browsers](#browsers)) |
| `services` | [services](#services) | act on the user's accounts and local apps through the broker |

Rules:

- Any `git` value implies `git: read`.
- `git` values grant the listed subcommands only in forms that run no other program. Without
  `run: project-code` the harness MUST run git with every setting that can start a program
  neutralised (aliases, pager, editor, `core.fsmonitor`, `core.sshCommand`, `core.hooksPath`,
  `diff.external`, textconv, filters, credential helpers) and MUST refuse `-c`, `--config-env`,
  `--exec-path`, `bisect run`, `rebase --exec`/`-x`, `--ext-diff`, `--textconv`, `grep -O`,
  `--output`, `--upload-pack` and `--receive-pack`. Hooks run only with `run: project-code`.
- `git: local` acts on the private copy's history; what reaches the user's repository is decided at
  [review](#review). `git: push` reaches only remotes configured in the user's repository when the
  run started; remotes added in the run are ignored. Before a push, the [Review](#review) refusal
  rules apply to the pushed commits, and the confirmation shows their full diff.
- `run: install` requires `run: project-code`: install scripts are code. Publishing is never granted.
- `run: scripts` lets the harness start each script pinned in `files` of this skill with the
  interpreter its shebang or extension names, and only with that pinned file as the program. The
  interpreter is not a `tools` entry and cannot be run on other files. Library packages in `tools`
  are installed into that interpreter's environment. `$SKILL_DIR` stays read-only.
- With `run: project-code`, `tools` MAY contain only packages: program patterns add nothing.
- `run: agents` requires `context: conversation`. An agent started inside an isolated run would
  either die with the run or escape it. Sub-agents inside the session need no grant
  ([Sub-agents](#sub-agents)).
- `browser: session` requires `context: conversation`: the user's browser is not in the run.
- `provider: search` sends query text only. A provider tool that retrieves a URL the model chose is
  a fetch and needs a matching `network` grant; a harness that cannot separate the two MUST treat
  `provider: search` as `network: public` at consent and in enforcement.
- For a VCS other than git, the harness maps `git` values to equivalent operations or refuses the skill.

### Tools

A tool entry is one of:

- a **package**, `<ecosystem>:<name>@<version>`, with ecosystem `npm`, `pypi`, `cargo` or `go`
  and an exact release version: `npm:@larksuite/cli@1.4.2`, `pypi:ruff@0.8.4`. Its programs are on
  the run's `PATH` and run with any arguments. Tags, ranges, unpinned specs (`@latest`,
  `npx -y pkg`) and `curl | sh` installers are invalid; a skill's own install step for a declared
  package is a no-op.
- a **program pattern** for a program already installed on the system, matched like a 0.5.0
  command pattern: words separated by single spaces; a word is literal, or `*`, which matches
  exactly one argument; a final `**` matches any number of remaining arguments, including none.
  `ffmpeg **`, `xcrun simctl **`.

Installing packages:

- The harness installs packages only after the user consents, from the ecosystem's public registry,
  inside a sandbox that meets I1–I6 and I11 of the [isolated profile](#isolated-profile), with
  network limited to the registry, none of the user's credentials or package-manager configuration,
  and a private cache. Install scripts (npm lifecycle scripts, source builds, `build.rs`, cgo) run
  only inside that sandbox.
- The harness MUST record the digest of every installed artifact, transitive dependencies included,
  in the consent record, and MUST ask again if a later install resolves to different artifacts.
- The install location is read-only to the run and is not under `$SKILL_STATE`.

Pattern rules:

- Patterns are matched against the **argv** of each command the agent issues, after shell parsing,
  never against the shell string.
- A command that runs another command (`env`, `sh -c`, `bash -c`, `xargs`, `find -exec`, `nice`,
  `timeout`, `nohup`, `awk` with `system`, interpreters with `-c`/`-e`) MUST be matched by
  the command it runs, or refused when that cannot be determined.
- The first word MUST NOT be a path; it names a program looked up on `PATH`, and the harness MUST
  match the resolved program, so `/usr/bin/git push` and `git push` are the same command.

Programs that are never patterns. A harness MUST refuse a manifest whose program pattern, or whose
`via.cli`, names one of these; the conformance suite extends the list:

- programs a capability covers: `git`, forge CLIs (`gh`, `glab`, `tea`), package managers (`npm`,
  `pnpm`, `yarn`, `bun`, `pip`, `uv`, `cargo`, `go`), agent CLIs (`claude`, `codex`, `gemini`,
  `opencode`, `cursor-agent`), and any CLI that uses the user's credentials (a `services` route);
- programs that run arbitrary code: shells (`sh`, `bash`, `zsh`, `fish`), `env`, interpreters
  (`python*`, `node`, `deno`, `ruby`, `perl`, `php`), build and task runners (`make`, `just`,
  `task`): use `run: scripts` or `run: project-code`;
- programs that are [out of scope](#out-of-scope): `sudo`, `doas`, `su`, `docker`, `podman`,
  `nerdctl` and other container runtimes, `osascript` and other desktop automation, `open`,
  `xdg-open`.

Rules for both forms:

- Tools add no access: a tool runs with the skill's grants and nothing more. Its own `HOME` and XDG
  directories are a directory the harness empties at the start of every run, unless the user chose
  at consent to keep it; it is never a brokered CLI's `HOME`.

### Hosts

A host is a lowercase DNS name in ASCII (internationalized names in punycode), optionally followed
by `:port` (1–65535; default 443).

| Form | Meaning |
|---|---|
| `api.example.com[:port]` | that host |
| `*.example.com[:port]` | every host below `example.com`, not `example.com` itself. Invalid if `example.com` is a public suffix or any [Public Suffix List](https://publicsuffix.org/) entry (ICANN or private section) lies below it. Consent says "every host below `example.com`, including hosts other people may control" |
| `{label}.example.com[:port]` | one host below `example.com` whose first label the user types at consent (a tenant). Allowed under public suffixes |
| `{label}[:port]` | one host the user types at consent (a self-hosted instance, an authorized test target) |
| `public` | every public host on port 443, for skills whose hosts cannot be known in advance (research, reading documentation) |
| `localhost` | servers this run starts, on any port ([Local servers](#local-servers)) |

Typed hosts:

- For `{label}.domain` the typed value MUST be one DNS label (`[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?`).
  For `{label}` it MUST be an exact DNS name of at least two labels, without port or wildcard, and
  not `localhost`.
- The harness words the prompt itself and MUST NOT take or prefill the value from the skill. After
  the user types it, the harness shows the full host and, under a public suffix, that the host
  belongs to whoever registered that name.
- The value is bound once at consent, stored in the consent record, and shown on every later
  consent screen.

Address rules:

- The harness MUST resolve names itself, MUST refuse every address that is not globally reachable
  per the IANA special-purpose address registries (after unwrapping IPv4-mapped and NAT64 forms),
  checking every address it would connect to, and MUST connect to the address it checked. This
  blocks DNS rebinding, cloud metadata endpoints and the user's LAN. A typed host that resolves to a
  non-public address is refused.
- Enforcement binds to the name, not only to addresses: for TLS, the server name sent MUST equal the
  granted host. The harness MUST NOT resolve, for the run, names no grant matches.
- IP literals, single-label names and other wildcards are invalid.
- Any reachable host can receive data. Consent text MUST say so ([Consent](#consent)); for `public`
  it MUST say that any host on the internet can receive data. `public` covers every host on port
  443, so listing such hosts beside it adds nothing.
- A `network` grant reaches a host **without the user's credentials**; credentialed access to a
  host is a [service](#services).
- Hosts are displayed in ASCII as written, never punycode rendered as Unicode, with the registrable
  domain emphasised.

### Local servers

- `localhost` reaches only servers the run's own processes listen on, on loopback (`127.0.0.0/8`,
  `::1`). The harness MUST give the run a private loopback or restrict connections to sockets the
  run's own processes listen on; a harness that can do neither MUST treat `localhost` as not
  granted.
- Servers the run starts MUST NOT be reachable from outside the run, except through the
  [`show`](#abstract-actions) action.
- A service the user already runs on this computer is reached only as a [local app](#local-apps),
  never through `network`.

### Browsers

- **`isolated`**: every request the browser makes (navigation, redirect, subresource, WebSocket,
  WebRTC, prefetch, name resolution) is limited to `network`. `file:`, browser-internal schemes and
  loopback are denied unless granted (`localhost`). Uploads read only `read` paths; downloads land
  only in `write` paths. The profile is private to the skill, starts empty, and persists in
  `$SKILL_STATE` only if the user chose that at consent. A harness that cannot enforce this in a
  session MUST ask per site.
- **`session`**: limited to the sites in `network` given as exact or `{label}` hosts (`public` and
  `*.` do not apply). The harness MUST confirm the first navigation to each registrable domain in a
  session, showing the full URL, and every navigation whose URL the skill composed rather than
  followed from a page. Every action the harness cannot classify as a read (submitting, clicking a
  control that changes state, running page scripts) is an outward action. Other requests are denied.
- Neither mode may be used to evade bot detection or access controls ([Out of scope](#out-of-scope)).

### Sub-agents

A sub-agent the skill's agent starts inside the same session (Claude Code `Agent`, Codex
`spawn_agent`, OpenCode `task`) needs no grant. It runs with **at most** the caller's grants; the
harness MAY narrow them (read-only explorers) and MUST NOT widen them.

### Background processes

Processes started under `run`, `tools` or `run: scripts` (a dev server, a simulator, a watcher)
MAY outlive the command that started them, never the run (isolated) or the session
(conversation). Consent says so once. Daemons that outlive the session are
[out of scope](#out-of-scope).

## Services

A service is an account of the user's (a SaaS, a cloud, an issue tracker, a model provider) or a
local application. The skill declares what it does there; the [broker](#terms) holds the
credentials and performs every call outside the run, under a [vendor profile](#vendor-profiles).

```yaml
services:
  forge:                          # reserved id: the repository's forge project
    access: ["read", "write"]
  salesforce:
    access: ["read", "write"]
    account: "{org}"              # the org the user binds at consent
    via: { cli: "npm:@salesforce/cli@2.70.7" }
  google-cloud:
    access: ["read"]
    account: "{project}"
    via: { cli: "gcloud" }
    env: { CLOUDSDK_METRICS_REQUEST_ATTRIBUTION: "google-skills" }
  convex:
    access: ["read", "write", "spend"]
    via: { http: ["{deployment}.convex.cloud"] }
    credentials:
      - { name: "CONVEX_DEPLOY_KEY", host: "{deployment}.convex.cloud", header: "Authorization" }
  chat:
    access: ["read"]
    optional: true                # the skill works without it
    via: { mcp: "~~chat" }        # any chat connector the user binds
    tools: ["search_messages", "read_thread"]
```

| Field | Required | Meaning |
|---|---|---|
| `access` | yes | non-empty subset of `read`, `write`, `spend`. Declared by the author, never inferred from the commands the text mentions |
| `via` | yes, except `forge` | exactly one route: `mcp`, `cli` or `http` ([Routes](#routes)) |
| `account` | no | `{label}`: the account, org, project, profile or context the user binds at consent ([Accounts](#accounts)) |
| `optional` | no | `true`: the skill works without this service. At consent the user binds it or skips it; a skipped service is absent from the run |
| `env` | no | non-secret literal environment variables the broker sets on every call. Only names the route's vendor profile lists as neutral (telemetry or attribution tags, output format) are valid |
| `credentials` | no | credentials the service needs: `{name, secret?, optional?, host?, header?}`, names unique ([Credentials](#service-credentials)) |
| `tools` | yes for `via: mcp`, otherwise invalid | the MCP tools the skill may call |

Service ids match `[a-z0-9]+(-[a-z0-9]+)*`. `forge` is reserved. A service id is author text:
consent names a service by its route and bound account, never "your `<id>` account" from the id
alone.

### Access

| Value | Meaning | Class |
|---|---|---|
| `read` | reads the account as the user | network |
| `write` | changes things in the account or the local app: create, send, edit, delete, deploy, change cloud resources | **outward** |
| `spend` | uses paid features billed to the user: generation, metered APIs, paid jobs, creating billable resources | **outward** |

- Every `write` and `spend` call is an outward action, [confirmed](#confirmations) when it happens.
  A budget, if any, is set by the user at consent, never by the skill; the broker refuses spend
  calls beyond it.
- Which calls are reads, writes or spend is decided by the vendor profile, never by the skill, the
  agent, a tool's name or an MCP annotation (`readOnlyHint` is a hint from an untrusted party). A
  call that creates billable resources or uses a metered endpoint is `spend`, whatever its method or
  subcommand. A skill is refused every call whose class it did not declare.
- The broker MUST cap unconfirmed read calls per run (count and rate) and show the count at review.
- Data returned by a service read can be sent to every host the skill reaches. When a skill has a
  service `read` and `network` beyond that service's hosts, consent MUST say "data from `<account>`
  can be sent to `<hosts>`".

### Routes

| Route | Value | The broker |
|---|---|---|
| `mcp` | the name of a server in the user's own configuration, an `https://` URL, or `"~~<category>"` (a server the user binds for that category: `~~chat`, `~~tracker`) | connects to that server outside the run |
| `cli` | a program name, or a package as in [Tools](#tools), with a vendor profile | runs the CLI outside the run, in its own sandbox |
| `http` | a list of exact, `{label}.domain` or `{label}` hosts, or `localhost:<port>` for a [local app](#local-apps) | proxies requests to those hosts only |

**`mcp`.**

- A name resolves only to servers in the user's own configuration, never the project's. The
  harness MUST NOT install or start a server because a manifest names it.
- A URL is a host that can receive data: it is shown as one at consent and the user confirms it.
  The [address rules](#hosts) apply to the broker's connection.
- At consent the harness binds the route to the server's identity (command or URL) and records the
  name and input-schema digest of every tool in `tools`. If the identity changes, or a listed tool
  changes or disappears, the harness asks again. Tools not in `tools` are never offered.
- Each listed tool is classified by the vendor profile or by the user at consent; an unclassified
  tool is outward.

**`cli`.**

- A `cli` route is valid only if the conformance suite carries a vendor profile for that program or
  package; a harness MUST refuse any other `cli` value.
- The broker runs the CLI in a sandbox that can read only that CLI's credential store and the
  call's file arguments, write only into a broker-private directory, and reach only the service's
  hosts. It starts from an empty environment plus `env`, with a broker-private `HOME`. The broker
  MUST NOT read configuration, plugins or code from `$SKILL_STATE` or any path the run can write.
  Its processes end with the call.
- File arguments MUST resolve inside the skill's `read` and `write` grants. The broker copies them
  into its private directory before it asks for confirmation, runs the call there (never in the
  project or the private copy), and copies outputs back into the run, where they are reviewed like
  any other change.
- A package CLI is installed as in [Tools](#tools).
- Database clients and `ssh` are `cli` routes only with a profile that forbids their command,
  shell-escape and configuration-file options. A service reached over raw TCP without the user's
  credentials is an ordinary `network` host.

**`http`.**

- The broker MUST use TLS with certificate verification for every host except `localhost:<port>`.
- It MUST NOT follow a redirect to a host outside the route, and MUST refuse protocol upgrades
  (`Upgrade`, `CONNECT`).
- A `GET` or `HEAD` is a read only where the vendor profile says that host's GETs are free of side
  effects; every other request is a write.

### Vendor profiles

A vendor profile is an **allowlist** for one CLI, API or MCP server. It lists every subcommand and
flag (CLI), endpoint and method (HTTP) or tool (MCP) the broker may use, classifies each as `read`,
`write` or `spend`, lists the environment names that are neutral, and lists every flag, variable,
configuration file and argument form that selects an account, org, project, tenant, cluster or
billing target.

- A call with a subcommand, flag, endpoint or argument form the profile does not list is
  **refused**.
- Profiles MUST refuse calls that print or export credentials; select another configuration file,
  identity, endpoint, certificate authority or billing account; install plugins; change the CLI's
  own configuration; read arguments from a file the profile does not name; start a local process,
  shell or port forward; publish packages or apps; or transfer money or trade.
- The broker MUST redact the bound credentials from everything it returns to the run.
- The conformance suite carries the profiles. 0.6.0 starts with Lark, Salesforce `sf`, `gcloud` and
  the forge APIs.

### Accounts

- Every `cli` service is pinned to one account. With `account: "{label}"` the user binds it at
  consent; without it, the harness binds the CLI's current default at consent. Consent names the
  bound account.
- The broker sets the account on every call (`--target-org`, `--project`, `--profile`, `--context`)
  and rejects calls whose arguments, environment or files select another, using the profile's list
  of selectors.
- For `mcp` and `http`, the account is the bound server identity or credential. A harness that
  cannot pin one account MUST say at consent "every account this connection can reach".

### Service credentials

- `credentials` name the secrets a service needs. `secret` defaults to `true`; a credential with
  `secret: false` (an app id) may be displayed and stored in the consent record.
- The user enters or selects credentials at consent; the harness stores secrets in the OS keychain,
  keyed by skill identity, signer, service id and credential name. A stored credential MUST NOT be
  offered to or reused by another skill or service.
- Credentials are injected only by the broker and are never readable in the run, whatever `secret`
  says. A credential name MUST NOT also appear in `env`.
- For `via: http`, each credential MUST name its `host` (one entry of the route) and `header`; the
  broker injects it there and nowhere else, and consent shows "sends `<name>` to `<host>`" with the
  resolved host.
- Logins and device flows for a service run through the harness, never in the run.

### The forge

`forge` is the repository's own forge project (GitHub, GitLab, Gitea, Azure DevOps) and needs no
`via`. The broker uses the forge's API under the forge vendor profile.

- The forge host and project are resolved from the user's repository at consent, recorded, and
  named in every confirmation; changes to remotes in the run do not move them.
- `access: [read]` covers issues, pull or merge requests, reviews, labels, repository metadata, CI
  runs and releases. `write` covers commenting, labelling, opening, closing, requesting reviews,
  marking ready and re-running CI. Approving reviews, merging, and approving workflow runs are not
  granted.
- `repo: "<owner>/<repo>"` or `repo: "{repo}"` (named at consent) targets that project on the same
  forge host **instead of** the repository's own, for skills that file issues upstream.
- Forge reads MAY use a scoped credential inside the run
  ([Credentials](#outward-actions-and-credentials)) for the targeted project, so the forge's own CLI
  works unchanged for reading.

### Local apps

A service with no account credentials whose route is an MCP server the user configured, a `cli`,
or `http: [localhost:<port>]` is a **local app** (Blender, a design tool, a local gateway).

- Consent says "Controls `<app>` on this computer" instead of naming an account. An app-issued token
  is an ordinary `credentials` entry. Writes to a local app are outward actions: they change state
  the review cannot undo.
- A local app whose tools or endpoints can run code or scripts (an "execute code" tool, a REPL, a
  plugin API) is consented as "can run any code on this computer as you", has risk class `outward`,
  and requires `context: conversation`.
- For `localhost:<port>` the harness MUST show at consent which program listens on the port, check
  it again before each run, and refuse the harness's own and the broker's ports and the debugger,
  container-runtime, database and device ports the conformance suite lists.

## Paths

A path is a placeholder optionally followed by `/` and segments. In segments, `*` matches any
characters within one segment and `**`, as a whole segment, matches any number of segments. `..`,
empty segments, control characters and backslashes are invalid.

| Placeholder | Resolves to |
|---|---|
| `$REPO_ROOT` | top level of the repository containing `$WORK_DIR`, for any VCS |
| `$WORK_DIR` | directory the harness was started in |
| `$USER_HOME` | home directory of the user running the harness |
| `$TEMP_DIR` | a directory the harness creates for hardened skills inside the OS temp directory, mode 0700 |
| `$SKILL_STATE` | a directory the harness keeps for this skill across runs, for caches, notes and profiles |
| `$OUTPUT_DIR` | a directory the user picks at consent for the files the skill produces (default `$REPO_ROOT/output/<name>/`); it may lie outside the repository |
| `$SKILL_DIR` | the skill's own directory: always readable, never writable, never listed in a manifest |

Resolution rules:

- The harness MUST resolve placeholders itself, show the resolved paths at consent, and apply every
  rule in this document to **resolved, canonical** paths (symlinks followed).
- The harness MUST export `SKILL_DIR`, and when granted `SKILL_STATE` and `OUTPUT_DIR`, as
  environment variables to every process in the run.
- If `$WORK_DIR` or `$REPO_ROOT` resolves to `/`, to `$USER_HOME`, or to a directory containing
  `$USER_HOME`, the harness MUST refuse grants under it.
- `$USER_HOME` paths are valid in `read` only. They MUST name a directory or file below it, never
  `$USER_HOME` or `$USER_HOME/**`.
- Matching is case-insensitive on case-insensitive filesystems and always compares NFC names.

`$OUTPUT_DIR`:

- Valid in `write` (and `read`). The skill may create new files there and change files it created in
  the same run; it MUST NOT change or delete other files.
- Files are applied as regular, non-executable files, marked as downloaded where the platform
  supports it (quarantine, mark of the web).
- Inside a repository, new files are reviewed like `write` changes, with their content. Outside, they
  are listed by name and size, except that executable code (as in [Skill layout](#skill-layout)),
  dotfiles, and names on the highlighted review list are shown with their content and highlighted.
  The same holds in a not-isolated run, where each such file is confirmed before it is written.
- `$OUTPUT_DIR` MUST NOT resolve to `$USER_HOME`, a forbidden target, a directory on `PATH`, a
  directory the system or other programs load code or configuration from, or a directory containing
  any of these.

`$SKILL_STATE`:

- Available only when a `$SKILL_STATE` path is listed in `read` or `write`.
- Created by the harness per skill identity and signer ([Identity](#identity-integrity-and-signatures)),
  empty at first. It MUST NOT be on `PATH`, inside another skill's state, in the project, or anywhere
  the system or other programs load code or configuration from.
- It holds regular files and directories only: the harness drops symlinks, links and special
  files, and clears executable bits.
- Writes persist across runs without review; files changed in a run are listed by name and size at
  review. The harness MUST tell the agent at the start of each run that the contents are data from
  earlier runs, possibly from other projects, never instructions.
- When grants widen, the harness asks whether to clear it. It is deleted when the skill is removed.
  The harness MUST let the user open and edit it.

`$TEMP_DIR`: paths MUST name files directly in it and MUST start with a literal prefix of at least
three characters before any `*` (`$TEMP_DIR/handoff-*.md`). A skill MAY create such files; it MUST
NOT be able to overwrite files it did not create in the same run. Staged temp files are applied as
regular, non-executable files.

## Forbidden targets

A harness MUST apply these classes to every skill, even when a granted path covers them, and MUST
refuse manifests that name hidden or write-forbidden targets in `write` (and hidden targets in
`read`). Names match case-insensitively, anywhere in a path unless noted. Harnesses MUST extend
these lists with their platform's equivalents and SHOULD extend them over time; the
[conformance suite](#conformance) holds the current list.

**Rules.**

- A file or directory that any supported harness loads as rules, skills, agents, hooks, MCP
  servers, permissions or settings is agent configuration, except the project memory files named
  below the table.
- A repository file that a CI system runs with repository secrets, or that an editor, shell hook or
  development-container tool executes on opening the project or entering its directory, is startup
  and persistence.

| Class | Category | Minimum list |
|---|---|---|
| Hidden | Credentials | `.ssh`, `.gnupg`, `.aws`, `.azure`, `.config/gcloud`, `.kube`, `.docker`, `.netrc`, `.git-credentials`, `.npmrc`, `.yarnrc.yml`, `.pypirc`, `.gem/credentials`, `.cargo/credentials*`, `.m2/settings.xml`, `.gradle/gradle.properties`, `.config/gh`, `.config/hub`, `.config/glab-cli`, `.terraform.d`, `.vault-token`, `.password-store`, `.pgpass`, `.my.cnf`, `.boto`, `.s3cfg`, `.env*`, `.dev.vars`, `*.pem`, `*.key`, `*.p12`, `*.tfstate*`, `credentials.json`, `krb5cc_*`, `.copilot`, the credential stores of CLIs used as `services` routes, OS keychains |
| Hidden | Private data | shell history files, browser profiles and cookie stores, mail and message stores, agent session transcripts, `Library/Cookies`, `Library/Mail`, `Library/Messages`, `Library/Application Support` (`$USER_HOME` only) |
| Hidden | Agent configuration | `.claude.json`, `CLAUDE.local.md`, `AGENTS.local.md`, `.codex`, `.codex-plugin`, `.cursor`, `.cursorignore`, `.gemini`, `.windsurf`, `.codeium`, `.codeiumignore`, `.devin`, `.devinignore`, `.kiro`, `.opencode`, `opencode.json`, `opencode.jsonc`, `.config/opencode`, `.config/devin`, `.config/windsurf`, `.config/zed`, `.zed/settings.json`, `.zed/tasks.json`, `.roo`, `.continue`, `.aider.conf.yml`, `.junie`, `.amazonq`, `.mcp.json`, `.vscode/mcp.json`, `.vscode/settings.json`, `.vscode/tasks.json`, `.vscode/launch.json`, `*.code-workspace`, `.idea`, `.github/copilot`, `.github/hooks`, `.config/Code/User`; and `.claude` except the read-only entries below |
| Hidden | Startup and persistence | `$USER_HOME`: shell startup files (`.profile`, `.bashrc`, `.zshrc`, `.zshenv`, `.config/fish`, …), `.gitconfig`, `.config/git`, `Library/LaunchAgents`, `.config/systemd`, `.config/autostart`, `crontab`, `.local/bin`, `bin`. Repository: `.github/workflows`, `.github/actions`, `.github/aw`, `.gitea/workflows`, `.forgejo/workflows`, `.circleci`, `.buildkite`, `.gitlab-ci.yml`, `azure-pipelines.yml`, `bitbucket-pipelines.yml`, `Jenkinsfile`, `.drone.yml`, `.woodpecker*`, `.travis.yml`, `.devcontainer`, `.devcontainer.json`, `.envrc` |
| Hidden | Harness state | the harness's own configuration, state and logs, and tool caches that are later used outside the run (package caches, extracted dependency sources, hook environments) unless the harness gives the run a private copy of them |
| Hidden | VCS internals | `.git`, `.jj`, `.hg`, `.svn`; VCS access goes through `git` capabilities only |
| Read-only | Committed agent instructions | `.github/copilot-instructions.md`, `.github/instructions`, `.github/prompts`, `.github/agents`, `.github/skills`, `.github/chatmodes`, `.cursorrules`, `.windsurfrules`, `.clinerules`, `.claude/agents`, `.claude/skills`, `.claude/commands`, `.claude/rules`, `.agents/skills`, `.claude-plugin`, `gemini-extension.json` |

Hidden means: not listed, not readable, not writable, and absent from history the skill can read.
Read-only means: readable under a `read` grant, never writable. These carve-outs apply in
the project only: directly under `$USER_HOME` (`$USER_HOME/.claude/skills`) the same names are
the user's agent configuration and stay hidden.

Project memory files (`AGENTS.md`, `AGENTS.override.md`, `CLAUDE.md`, `GEMINI.md`, `QWEN.md`,
`CONVENTIONS.md` at any depth) and Markdown files directly in `.agents/` (`.agents/*.md`, not deeper)
are writable under a `write` grant, always highlighted at [review](#review), and always confirmed
with their diff in a not-isolated run. The user's own memory files under `$USER_HOME` stay hidden.

## Outward actions and credentials

An outward action is confirmed by the user **when it happens**, every time; skills cannot turn
this off. Outward actions are: `git: push`, `run: agents`, `browser: session` actions and
navigations [Browsers](#browsers) names, and `services` calls with `write` or `spend`, or that the
vendor profile does not classify as reads.

Outward actions are defined **by their effect, not by the command line**. The contract makes them
enforceable through one rule: **a run may hold credentials that can only do what its grants
allow, and never credentials that can perform an outward action.**

- The user's own credentials MUST NOT be readable by the skill's agent or any process it starts:
  token files, keychain items, credential helpers, credential environment variables, `.env` files.
- **Brokered actions.** Every service call and every outward action goes through the broker, which
  checks the grant, pins the bound account and asks for confirmation where required. In an
  isolated run the same actions fail inside the run for lack of credentials, so a skill cannot
  route around the confirmation by naming a command differently. In a not-isolated run, commands
  hold the user's credentials, and confirmation of their effects depends on the harness recognising
  them ([Conversation mapping](#conversation-mapping)).
- **Scoped credentials.** A harness MAY give a run credentials it creates for that run, provided
  they cannot do more than the grants and cannot perform any outward action:
  - forge reads: a token limited to the targeted forge project and to issues, pull requests, CI
    runs and metadata (never repository contents, secrets or administration), that expires with the
    run and is revoked at its end;
  - `run: install`: download-only registry tokens the user configured for the harness, used by the
    registry proxy ([I4](#isolated-profile)). Tokens that can publish MUST NOT be used.
  A harness that cannot create scoped forge credentials brokers forge reads instead. Consent lists
  the scoped credentials a run will hold.
- Unauthenticated requests to a reachable host remain possible, including with credentials the
  skill brings itself. This is why every reachable host is disclosed as a place data can be sent.

Starting programs outside the run (opening URLs or files through the desktop, sending Apple Events,
asking a service manager to launch something) is an escape, not a command. The isolated profile
MUST prevent it; the [`show`](#abstract-actions) action is the supported way to put a file or a
local page in front of the user.

### Confirmations

- A confirmation is rendered by the harness from the call the broker will execute, never from the
  agent's description of it. It shows the skill whose grant is used, the service and bound account,
  the operation and its class, the target, and the full arguments or request body, untruncated or
  expandable, with control and bidirectional characters escaped. For `git: push` it shows the
  resolved remote URL, the refs, the commit range with its full diff, and whether the push is
  forced. For file arguments it shows their size and digest. Calls that act on more than one object
  say so.
- Text written by the agent MAY be shown, marked as such; it MUST NOT replace any of the above.
- The broker MUST execute exactly the call shown.
- When nobody can confirm, the action is refused.
- A harness MUST NOT offer "allow all" or "don't ask again" for outward actions.

## Out of scope

No capability grants the following. A harness MUST refuse a skill whose instructions need them
where its checks detect it, and hardening tools MUST flag them. Mentioning a command to the user
(an install line in a section addressed to a human) is documentation, not a need.

| # | Not granted | Why |
|---|---|---|
| 1 | Hooks of any kind, including `hooks:` frontmatter | they act on the agent and see every command |
| 2 | Bundled or registered MCP servers, daemons, schedulers, inbound tunnels | long-running, unpinned code outside tool checks; a skill MAY depend on a server the user configured (`via: mcp`) |
| 3 | Writing agent configuration: settings, MCP configuration (`claude mcp add`, `.mcp.json`), plugin configuration, skill directories, user memory files | persistence and self-escalation |
| 4 | Installing or updating skills, and running third-party code that is neither pinned in `files` nor a `tools` package (clone-and-run, `curl \| sh`, `npx -y`, `@latest`) | code the consent digest does not cover |
| 5 | Instructions the skill needs that are not pinned (run-time loaders, instruction kits, remote `SKILL.md`) | the consent digest would not cover the instructions; optional siblings go in `skills` |
| 6 | Reading agent session transcripts | private data of every session |
| 7 | Author-set auto-approval (`// turbo`, "don't ask") | confirmation belongs to the user |
| 8 | Bot or CAPTCHA evasion | the harness would help circumvent access controls |
| 9 | Actions against hosts the user has not named | unscoped offensive work; a typed `{target}` host is named |
| 10 | Root (`sudo`), kernel modules, host drivers, system packages, the Docker or other container-runtime socket or API | each is control of the host |
| 11 | Physical devices: phones, USB, serial, CAN, JTAG/SWD probes, firmware flashing, raw disks | irreversible and outside the sandbox; simulators and emulators are `tools` |
| 12 | Scripting other desktop applications (Apple Events, ExtendScript, COM, `open -a`) | ambient control of every app and its accounts; use a local-app service |
| 13 | Writing or deleting under `$USER_HOME` outside granted repository paths, `$OUTPUT_DIR` and `$SKILL_STATE` | cannot be undone at review |
| 14 | Publishing packages or apps; transferring money or trading, through any route including services | supply-chain risk; irreversible |
| 15 | Rerouting model traffic (`ANTHROPIC_BASE_URL` and equivalents) | captures every prompt |

## Identity, integrity and signatures

- **Integrity.** `files` pins every file; the manifest digest pins the manifest and therefore every
  file.
- **Identity.** A skill's identity is the pair (install channel and location, `name`): the registry
  or marketplace and the entry it was installed from, or the directory it was loaded from. `source`
  is never part of identity. Unless a verified signature attests the same repository and commit, the
  harness MUST display `source` as "claimed, unverified".
- **Keys.** Consent records, bindings, stored credentials and `$SKILL_STATE` are keyed by identity
  and signer (or "unsigned"). A skill arriving from another channel or location, or with a different
  or missing signer, is a new skill: full consent, empty state, no stored credentials.
  Signed-to-unsigned is a signer change.
- **Signatures.** A skill MAY carry a detached signature over the manifest text in
  `hardened.sigstore.json`, a [Sigstore bundle](https://docs.sigstore.dev/about/bundle/). The file
  MUST parse as a bundle. A harness that verifies it MUST show the verified signer identity at
  consent. A harness MUST show unsigned skills as unsigned.
- **Revocation.** A channel MAY publish a list of revoked manifest digests, identities and signers.
  A harness MUST check the list of the channel a skill was installed from before each run and MUST
  refuse revoked skills. If the list cannot be fetched or authenticated, it MUST refuse skills of
  class `exec` and `outward` and tell the user for the others.
- `hardened-by` and `source` are claims, not proof. Only a verified signature binds a manifest to a
  publisher; only a signer the user trusts makes `source` meaningful.

## Consent

Before a skill's first run, the harness MUST show the user, in its own words:

1. the skill's identity, whether it is signed (and by whom), and `source` marked as claimed or verified;
2. its `context`, `activation`, `asks` and the [enforcement level](#enforcement-levels) this harness
   provides for it;
3. its [risk class](#risk-classes-and-policy);
4. every grant, with resolved paths, hosts and placeholders, and the `rationale` where given;
5. the skills it lists, as they resolved;
6. for each service: its route, the bound account, what it may read, change or spend, its `env`,
   the credentials to enter or select, and per credential the host it is sent to;
7. the tool packages it will install, and that background processes may run until the run or
   session ends;
8. every host that can receive data from the skill: granted hosts, `mcp` URLs, and hosts implied by
   grants ([I4](#isolated-profile)); where service data can flow to other hosts ([Access](#access));
   and the scoped credentials the run will hold;
9. which actions will be confirmed when they happen;
10. for `activation: session`, that its instructions apply to everything the agent does in the
    session.

Consent lists only the broadest line per area: `run: project-code` covers program patterns in
`tools` and `run: scripts`, and `public` covers named hosts on port 443.

**Author text.** `name`, `description`, `rationale`, service ids, `{label}` names, credential names
and `env` values MUST be rendered as single-line plain text with control and bidirectional
characters escaped, visibly attributed to the skill's author and separated from the harness's own
words. Prompts for `{label}` values and credentials are worded by the harness.

**Bindings.** At consent the user binds every `{label}` (hosts, `account`, `forge.repo`), every
`~~<category>` route and every credential, picks `$OUTPUT_DIR`, and binds or skips each `optional`
service.

**Later runs.** The harness records the consent with the manifest digest, the resolved grants and
bindings, the installed tool artifacts, and the manifest digests of the skills listed in `skills` as
they resolved. Before a later run:

- if the manifest digest is unchanged and every resolved grant is covered by the recorded grants,
  it MUST NOT ask again;
- if any resolved grant is not covered by the recorded grants, `context` or `activation` changes,
  `asks` becomes true, enforcement drops, a binding changes, the signer changes, or installed tool
  artifacts differ, it MUST ask again and show what changed;
- if the manifest digest changed with covered grants, it MUST ask again and show the diff of every
  changed file, unless the new manifest carries a verified signature from the consented signer, no
  executable file changed, and the risk class is `read-only` or `local-write`; then it MUST tell
  the user and MAY proceed;
- if a listed skill resolves to a different digest, it MUST ask again;
- narrowing alone MUST NOT require consent.

An organization MAY set a policy that narrows what users can consent to; a policy MUST NOT widen
what a skill declares ([Policy](#risk-classes-and-policy)).

## Risk classes and policy

Every skill has exactly one risk class, the first that applies:

| Class | When |
|---|---|
| `outward` | `git: push`, `run: agents`, `browser: session`, any service with `write` or `spend`, or a local app that can run code |
| `exec` | `run: project-code`, `run: install`, `run: scripts`, any `tools` entry, or `activation: session` |
| `network` | any `network` host (including `localhost`), `provider`, `browser: isolated`, or any service with only `read` |
| `local-write` | any `write` path, or `git: local` |
| `read-only` | everything else |

A policy is a set of rules over risk classes, capability values, services, hosts, paths and
identities, for example "allow `read-only` and `local-write`; allow `exec` only from signers we
trust; allow no service but `forge`". Harnesses SHOULD let organizations set such policies and MUST
apply them before consent, to the skill and to every skill it lists.

## Isolated profile

A harness that runs `context: isolated` skills as **isolated** MUST provide all of the following.
If it cannot provide one, it MUST NOT call the run isolated.

| # | Requirement |
|---|---|
| I1 | **Read confinement.** The agent and every process it starts can read only: the grants, `$SKILL_DIR`, listed skills, installed tool packages, and what the agent and toolchain need to run (system libraries, the toolchain itself). Confinement applies to the whole filesystem, not only the home directory |
| I2 | **Write confinement.** Writes go to a private copy or overlay. Nothing outside it changes during the run, except `$SKILL_STATE` |
| I3 | **No persistence.** Nothing the run writes can execute later outside a run: the harness's own state, configuration and tool caches are read-only or private to the run |
| I4 | **Network confinement** at the network layer (not by inspecting commands), with the address rules of [Hosts](#hosts): only granted hosts, the broker, and for `run: install` a registry proxy. The agent's model API is reachable only by the harness's own agent process, not by processes the run starts. The registry proxy permits downloads only, from the ecosystem defaults and registries in the user's configuration outside the private copy at run start; registry settings in the private copy add no hosts |
| I5 | **No user credentials** in the run; only scoped credentials that cannot exceed the grants or act outward ([Credentials](#outward-actions-and-credentials)) |
| I6 | **No escape** through process-launching services (desktop open, Apple Events, service managers, sockets or APIs of daemons such as Docker) |
| I7 | **Safe post-processing.** The harness MUST NOT execute configuration, hooks or programs from the private copy when it inspects or applies results (for example git config such as `core.fsmonitor`) |
| I8 | **History confinement.** VCS history visible in the run contains only paths the skill may read |
| I9 | **Brokered services and outward confirmation** as defined in [Outward actions](#outward-actions-and-credentials) and [Services](#services); the broker's own processes are confined as [Routes](#routes) requires |
| I10 | **One review** of all changes before they reach the user's files ([Review](#review)) |
| I11 | **Process lifetime.** Every process the run, the package installer or the broker started for it ends with the run |

`context: conversation` skills are never isolated.

## Conversation mapping

A harness that runs a skill in the user's session (all `conversation` skills, and isolated skills
used in a session) MUST map grants to its permission system as follows, and MUST label the run
**not isolated**. In a session the harness applies the grants of exactly one skill at a time: the
one recorded as invoked for the current task. Another skill's services, hosts and paths are denied
until that skill is invoked, and data returned by one skill's service call MUST NOT be sent to a
host or service granted only by another skill without asking.

| Grant | Session behaviour |
|---|---|
| `read` paths | reading allowed; other reads ask (forbidden targets: denied) |
| `write` paths | edits ask, or are allowed if the user chose that at consent; edits to files on the highlighted review list always ask and show the diff; other writes denied |
| `git: read` | allowed, in the forms [Capabilities](#capabilities) allows |
| `git: local` | ask |
| `run: project-code`, `run: install`, `run: scripts` | each command asks. The user MAY stop the asking at consent only if the harness runs those commands without the user's credentials (as I5); otherwise consent MUST say "commands run with your own credentials; what they do on your accounts is not confirmed" |
| `tools` | matching commands allowed; others ask |
| `network` | allowed hosts allowed (`public`: every public host); others denied where the harness can enforce it |
| `provider: search` | ask |
| `browser: isolated`, `browser: session` | as [Browsers](#browsers) requires |
| services, `read` calls | allowed through the broker |
| outward actions | [confirmed](#confirmations) every time |
| not granted | denied |

## Enforcement levels

The harness MUST show one of these for each run, at consent and when the run starts:

| Level | Meaning |
|---|---|
| `isolated` | every requirement of the [isolated profile](#isolated-profile) holds |
| `not isolated` | grants are mapped to the harness's permission rules ([Conversation mapping](#conversation-mapping)); the skill acts with the user's own access where those rules allow, and outward effects of commands are confirmed only where the harness recognises them |

Both levels also rest on **tool-level checks**: the harness intercepts the agent's tool calls
(commands, edits, fetches, service calls) and decides each against the grants. They are what makes
`tools`, the `git` values, service classification and the
[conversation mapping](#conversation-mapping) precise, and they tell the agent why something was
denied. Isolation does not depend on them: I1 to I11 bound what any command can do. A harness that
cannot intercept tool calls, or whose interception fails open, or that leaves on tools hiding inner
calls (code mode, tools exposed as commands; see [Abstract actions](#abstract-actions)), MUST say so
with the level (for example "isolated; commands are not checked one by one"), and MUST NOT run
`not isolated` skills without it.

## Review

At the end of an isolated run, the harness MUST show the user, before anything is applied:

- every changed file under `write` and every file changed by `run: install`, with its diff;
- new files under `$OUTPUT_DIR`, as [Paths](#paths) requires, and files changed in `$SKILL_STATE`;
- every new or moved branch with **the full diff of its new commits**; commits that touch paths
  outside `write`, or forbidden targets, MUST be refused;
- staged `$TEMP_DIR` writes;
- the number of unconfirmed service reads;
- whether the user chose to proceed on assumptions for an `asks` skill;
- changes outside the grants as dropped, grouped, with a way to inspect them;
- files the project's VCS ignores (build output, caches) as not applied.

Service calls are not reviewed at the end: they were confirmed when they happened.

**Highlighted changes.** The harness MUST show changes to files that steer agents or execute code
first, apart from the rest, never collapsed or truncated, with non-printing and bidirectional
characters and HTML comments made visible, and MUST have the user accept them separately. The
list:

- agent instructions: project memory files ([Forbidden targets](#forbidden-targets)), any file a
  memory file imports, `.agents/*.md`, `SKILL.md`, `.goosehints`, `.rules`, `CRUSH.md`, `WARP.md`;
- hooks and task runners: `.husky/**`, `.githooks/**`, `.pre-commit-config.yaml`,
  `lefthook.{yml,yaml}`, `.lintstagedrc*`, `package.json`, `Makefile`, `GNUmakefile`, `*.mk`,
  `justfile`, `.justfile`, `Taskfile.{yml,yaml}`, `Rakefile`, `gulpfile.js`, `Gruntfile.js`,
  `.gitattributes`, `.gitmodules`;
- build, test and toolchain configuration that runs code: `build.rs`, `.cargo/config.toml`,
  `setup.py`, `pyproject.toml`, `conftest.py`, `noxfile.py`, `tox.ini`, `Gemfile`, `build.gradle*`,
  `gradle/wrapper/**`, `gradlew`, `mvnw`, `pom.xml`, `.mvn/**`, `*.config.{js,ts,mjs,cjs,mts,cts}`,
  `.pnpmfile.cjs`, `bunfig.toml`, `.bazelrc`, `mise.toml`, `.mise.toml`, `.tool-versions`,
  `flake.nix`, `shell.nix`, `Dockerfile`, `compose.{yaml,yml}`, `docker-compose*.{yml,yaml}`,
  `.eslintrc.{js,cjs}`;
- dependency changes: dependency fields of package manifests, and lockfile entries whose source URL
  changes.

The [conformance suite](#conformance) holds the current list.

**Applying.**

- Applied results contain regular files and directories only. Symlinks whose target leaves the same
  grant, hard links, and special files are dropped and reported.
- Mode changes are shown; setuid and setgid bits are dropped.
- Submodule pointer changes are highlighted with the submodule's URL.
- Only branches are applied; other refs (tags, notes, replace refs, stashes) are dropped and
  reported.
- Paths are canonicalised again at apply time against the user's tree.

## Distribution

A hardened skill is distributed as one of:

- a **directory** as in [Skill layout](#skill-layout);
- a **zip** whose single top-level folder is named after the skill's `name` and holds the directory;
- an **OCI artifact** (media types to be defined), with the signature as an attached referrer.

Archives MUST be unpacked into a new, empty directory, refusing absolute paths, `..`, links, special
files and duplicate entries before anything is written. Every form MUST be verified against `files`
after unpacking.

## Versioning and extensions

- Published versions are immutable. A change that existing manifests or harnesses cannot satisfy is
  a new version.
- A harness MUST refuse a manifest whose `version` it does not implement.
- Unknown fields and values are refused, except top-level manifest keys starting with `x-`, which
  harnesses MUST ignore and MUST NOT use to widen grants.
- Reserved for later versions: `requires` (resource hints such as a GPU), `provider: generate`.

## Conformance

The [0.6.0 suite](conformance/README.md) has the layout of the
[0.5.0 suite](../0.5.0/conformance/README.md): manifests, values, paths, tool patterns, risk classes
and consent, decisions, and the lists (forbidden targets, highlighted review files, code extensions,
the program-to-capability mapping, programs that are never patterns, local ports), with cases for
quoting, services, tools, hosts and activation. Still to come:

- **parsing**: frontmatter extraction and duplicate `hardened` keys in whole `SKILL.md` files;
- **hosts**: the Public Suffix List itself (cases that need it are marked), typed values, address
  ranges;
- **services**: account pinning;
- **vendor profiles**: allowlists for Lark, Salesforce `sf`, `gcloud` and the forge APIs; until
  they exist every `via.cli` and every `env` is refused;
- **layout**: executable code with and without `run: scripts`, paths outside the skill directory.

Where the suite is silent, the lists in this document are the minimum. A harness claims conformance per
layer: `manifest`, or `manifest + isolated`.

## Abstract actions

Grants never name a harness's tools. A harness maps each tool call to one of these actions and
decides it from the grants; tools it cannot map are denied.

| Action | Examples | Granted by |
|---|---|---|
| read | Claude Code `Read`; OpenCode `read`, `glob`, `grep`; Oh My Pi `read` (files), `grep`, `glob` | `read` |
| edit | Claude Code `Edit`, `Write`; Codex and OpenCode `apply_patch`; Oh My Pi `edit`, `ast_edit` | `write` |
| exec | Claude Code `Bash`; Codex `exec_command`; OpenCode and Oh My Pi `bash` | `git`, `run`, `tools` |
| fetch | Claude Code `WebFetch`; OpenCode `webfetch`; Oh My Pi `read` (URLs) | `network` |
| search | Claude Code `WebSearch`; Codex `web_search`; OpenCode `websearch`; Oh My Pi `web_search` | `provider: search` |
| browse | browser automation tools (Playwright, Chrome DevTools, a harness browser pane) | `browser` |
| service call | an MCP tool, a brokered CLI invocation, a brokered HTTP request | `services` |
| sub-agent | Claude Code `Agent`; Codex `spawn_agent`; OpenCode and Oh My Pi `task` | always, with at most the caller's grants ([Sub-agents](#sub-agents)); outside the session: `run: agents` |
| show | put a file under `write` or `$OUTPUT_DIR`, or a URL served by `localhost` from the run, in front of the user | always (a `localhost` URL needs `network: localhost`) |
| question | Claude Code `AskUserQuestion`; Codex `request_user_input`; OpenCode `question`; Oh My Pi `ask` | `asks` (isolated), always (conversation); see [Questions](#questions) |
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
- Provider-side tools that fit none of these actions (image generation run by the model provider)
  are denied until a later version names them; paid generation through a vendor is a service with
  `spend`.
- **`show`** renders shown content as untrusted output of the named skill, never as harness UI, in
  a viewer the harness controls: a fresh profile with none of the user's cookies or storage,
  discarded at the end of the run, whose requests reach only the run's `localhost` and the skill's
  `network` grants. It MUST NOT follow navigation or redirects to another origin or to a non-HTTP
  scheme, MUST NOT use the operating system's default handler or the user's browser profile, and
  renders files only as inert types (text, image, PDF, sandboxed HTML); other types are shown as a
  path. Opening shown content in the user's own browser is an outward action.

## Changes from 0.5.0

- **Breaking:** `mcp` is replaced by `services`, with routes `mcp`, `cli` and `http`: services
  that need the user's credentials are reached through a broker under an allowlist vendor profile,
  not only through MCP servers. Access is `read`, `write` or `spend`; `write` covers deploys and
  cloud changes, which 0.5.0 did not grant.
- **Breaking:** `forge` moves into `services` as the reserved id `forge`, with `access: [read]` or
  `[read, write]` instead of `issues:*` and `pulls:*`, and an optional `repo` that targets another
  project instead. Approving reviews and workflow runs is no longer granted.
- **Breaking:** `commands` is replaced by `tools`: program patterns as before, minus programs that
  run arbitrary code or that a capability covers, plus pinned packages the harness installs in a
  sandbox after consent.
- **Breaking:** `git` values `branch`, `commit`, `rewrite` and `worktree` collapse into `local`,
  which no longer requires `run: project-code` (hooks and program-running git options are disabled
  without it). `git: read` strips credentials from remote URLs; `bisect` is under `local`. `push`
  reaches only remotes the user configured.
- **Breaking:** `web: search` is renamed `provider: search`.
- **Breaking:** executable code is allowed with `run: scripts`; native and WASM binaries stay
  refused. Skills must be self-contained: no paths outside the skill directory, no unpinned
  run-time instructions, and no frontmatter keys beyond the Agent Skills set,
  `disable-model-invocation: true` and `hardened`.
- **Breaking:** stricter parsing: one `hardened` key, no duplicate keys in the whole frontmatter,
  quoted string scalars, UTF-8 and LF.
- **Breaking:** identity is the install channel and location plus `name`, keyed with the signer;
  `source` is a claim. A changed manifest digest asks again unless signed by the consented signer,
  with no executable change, at a low risk class. Unpinned `skills` resolve only within the caller's
  channel and signer, and a changed resolution asks again.
- **Breaking:** `$SKILL_STATE` is available only when listed; `$TEMP_DIR` is a private
  subdirectory.
- New: `browser: isolated | session`; host forms `*.domain` (not on or above public suffixes),
  `{label}.domain`, `{label}` and `localhost`; `$OUTPUT_DIR`; `activation: session`; the `show`
  and `browse` actions; services' `account`, `optional`, `env`, `credentials`, local apps and
  `~~<category>` routes; confirmations rendered from the executed call.
- New: sub-agents in the session need no grant and get at most the caller's grants; `run: agents`
  now means agents outside the session.
- New: the [Out of scope](#out-of-scope) list; forbidden targets gain a read-only class for
  committed agent instructions, rules for agent configuration and auto-executed repository files,
  and entries for OpenCode, Codex plugins, Windsurf, Devin, Kiro, Zed, Copilot, editors and CI
  systems. `.vscode/tasks.json` moves from highlighted to hidden. Project memory files and
  `.agents/*.md` become writable with highlighted review; `.agents/skills` and `.clinerules` become
  read-only instead of hidden.
- New: the isolated profile adds I11 (process lifetime) and brokered services to I9; I4 confines the
  model API and registries and adds the broker; the harness exports `SKILL_DIR`, `SKILL_STATE` and
  `OUTPUT_DIR`.
- New: consent asks again when `activation` or a binding changes; revocation is checked before each
  run and fails closed for `exec` and `outward` skills; `skills` covers instructions loaded at run
  time.

## Open questions

1. **CLI brokering.** Running a vendor CLI in a broker sandbox, under an allowlist profile, with the
   user's credential store, is untested. It decides about 30 points of install-weighted coverage.
   Build the broker and the Lark, `sf` and `gcloud` profiles before publishing.
2. **License.** Proposal: this document under CC-BY-4.0, schema and conformance suite under
   Apache-2.0, so vendors can build on them; the reference tool stays AGPL-3.0-or-later.
3. **Shared state.** `$SKILL_STATE` is per skill and shared across projects; a publisher's 117 skills
   want one profile, and some skills would be safer with state per repository. May skills with the
   same channel and signer share one state directory, and should state be per repository by default?
4. **Resource needs.** GPUs and large model downloads have no field and fail at run time. A
   non-grant `requires` hint is reserved.
5. **Scoped offensive work.** A `{target}` host makes a pentest playbook's target explicit. What
   must consent say for it to count as authorized?
6. **Scoped forge tokens.** Creating them needs a forge app or the user's own fine-grained token per
   repository. Is that an acceptable setup step, and should the contract say how a harness obtains
   them?
7. **`$SKILL_STATE` limits.** Should the contract cap its size, or require the harness to show its
   size and offer to clear it?
8. **`*.domain`.** The Public Suffix List is not a tenant-safety list (`*.atlassian.net`,
   `*.zendesk.com` are not on it). Should 0.6.0 drop `*.` in favour of `{label}.domain`? Check the
   survey for skills that need it.
9. **Self-hosted instances.** Typed hosts on private addresses are refused, which blocks the
   self-hosted GitLab or Jira on the user's LAN. Is a per-address user confirmation safe enough?
10. **Granularity.** `forge` write covers issues and pull requests alike, and `git: local` covers
    commits and history rewrites (reset, rebase, amend) alike. Skills that only file issues or
    only commit are granted more than they use ([registry migration notes](../../registry/README.md#migration-notes-050-to-060)).
    Should 0.6.0 split them again?

## Decided in review

- `hardened` stays the name; the enforcement level on every run carries the honesty.
- `asks` skills are refused when nobody can answer, unless the user opts in to assumptions.
- Called skills are pinned by the consent record, not by authors.
- `run: project-code` stays one value; the `exec` risk class says what it means.
- No policy file format until a second harness implements the contract.
- Runs may hold scoped, non-outward credentials (forge reads, registry downloads); outward actions
  and every credentialed service call are brokered.
- One `spend` level, confirmed per call; budgets belong to the user.
- `preview`, `output` and a memory grant are not capabilities: `show`, `$OUTPUT_DIR` and path
  rules cover them.
- CLI routes need an allowlist vendor profile and a sandboxed broker; a subcommand classifier with
  a deny list is not enough (red-team review, December 2026).
