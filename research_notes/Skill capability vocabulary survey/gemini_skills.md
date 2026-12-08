# Gemini CLI skills and extensions: real-world capability needs (December 2026)

Data: the official gallery feed [geminicli.com/extensions.json](https://geminicli.com/extensions.json), fetched 2026-12-08 (6,649 entries, newest update 2026-12-08). Docs come from a sparse clone of [google-gemini/gemini-cli `docs/`](https://github.com/google-gemini/gemini-cli/tree/main/docs) at the 2026-12-08 commit; these are the pages published under geminicli.com/docs. The 59 repos in the TSV were shallow-cloned into `scratchpad/clones/<owner>__<repo>/` and scanned with `scratchpad/scan_gemini/scan.py` (manifests, SKILL.md, commands/*.toml, hooks/hooks.json, policies/*.toml, bins, URLs). About 25 were read in depth. Per-row data: `gemini_skills.tsv`. No extension code was run and nothing was installed.

## Q1. How does Gemini CLI do skills, extensions, commands and hooks today?

### Takeaway
An extension is a git repo with a `gemini-extension.json` manifest. It can bundle MCP servers, a context file (GEMINI.md), Agent Skills (`skills/*/SKILL.md`, the agentskills.io standard), TOML commands, hooks, sub-agents, policy TOML and themes. Skills also install standalone (`~/.gemini/skills`, `.gemini/skills`, `.agents/skills`). None of these formats declares what the extension needs. The only declarative fields are negative or configuration fields: `excludeTools`, `settings`, MCP `includeTools`/`excludeTools`, `authProviderType` + `oauth.scopes`, and policy rules that may only tighten.

### Cited Findings
- Manifest fields: `name`, `version`, `description`, `mcpServers`, `contextFileName` (falls back to GEMINI.md), `excludeTools` (e.g. `"run_shell_command(rm -rf)"`), `migratedTo`, `plan.directory`, `settings`, `themes`. All MCP options are supported except `trust`. `${extensionPath}`, `${workspacePath}` and `${/}` are substituted — [Extension reference](https://geminicli.com/docs/extensions/reference/)
- `settings[]` entries have `name`, `description`, `envVar`, `sensitive`. Values are stored in a `.env` in the extension directory; `sensitive: true` stores them in the system keychain and obfuscates them in the UI — [Extension reference](https://geminicli.com/docs/extensions/reference/)
- Environment sanitization: extensions and MCP servers get only "standard safe variables (e.g., HOME, PATH, TMPDIR)" plus variables declared via `settings[].envVar` — [Extension reference](https://geminicli.com/docs/extensions/reference/)
- Commands come from `commands/*.toml` (`commands/gcs/sync.toml` becomes `/gcs:sync`). Hooks come from `hooks/hooks.json`, skills from `skills/`, sub-agents from `agents/*.md` (preview), policies from `policies/*.toml` — [Extension reference](https://geminicli.com/docs/extensions/reference/)
- Extension policies run in tier 2. "Gemini CLI ignores any `allow` decisions or `yolo` mode configurations in extension policies", so extensions can only add `deny`/`ask_user` rules and safety checkers (example: `allowed-path` in-process checker) — [Extension reference](https://geminicli.com/docs/extensions/reference/)
- Reconsent on update covers changes to hooks, context files and their imports, skills, sub-agents, commands, policies, MCP entries, settings, and "any other file in the extension folder", but not a version-only bump — [Extension reference](https://geminicli.com/docs/extensions/reference/)
- `--consent` on install "skips the confirmation prompt and doesn't show the details of what the extension adds" — [Extension reference](https://geminicli.com/docs/extensions/reference/)
- Skills: discovery injects name and description; the model calls `activate_skill`; the user sees a consent prompt "detailing the skill's name, purpose, and the directory path it will gain access to"; once approved, the skill dir is added to allowed file paths. Tiers: built-in < extension < user (`~/.gemini/skills`, `~/.agents/skills`) < workspace (`.gemini/skills`, `.agents/skills`) — [Agent Skills](https://geminicli.com/docs/cli/skills/)
- Example skill: the bundled script runs as `node .gemini/skills/code-reviewer/scripts/review.js` through the ordinary shell tool — [Creating skills](https://geminicli.com/docs/cli/creating-skills/)
- TOML commands support `{{args}}` and `!{...}` shell injection, which runs a shell command at expansion time with escaped args — [Custom commands](https://geminicli.com/docs/cli/custom-commands/)
- Hook events: SessionStart, SessionEnd, BeforeAgent, AfterAgent, BeforeModel, AfterModel, BeforeToolSelection, BeforeTool, AfterTool, PreCompress, Notification. Hooks can block or rewrite tool calls, mock model responses, filter tools and force retries — [Hooks](https://geminicli.com/docs/hooks/)
- GEMINI.md context: the global `~/.gemini/GEMINI.md`, then workspace and ancestor files, then just-in-time files found when a tool touches a directory. They are concatenated and "sent to the model with every prompt" — [GEMINI.md](https://geminicli.com/docs/cli/gemini-md/)
- Memory: the agent stores memories by editing Markdown with `write_file`/`replace`. Shared project facts go to the repo GEMINI.md, private notes to a per-project folder, preferences to `~/.gemini/GEMINI.md` — [Memory files](https://geminicli.com/docs/tools/memory/)
- Sub-agents: `.gemini/agents/*.md` with frontmatter `name`, `kind: local`, `tools: [read_file, grep_search]`, `model`, `max_turns`. Built-ins include `codebase_investigator`, `generalist` (inherits tools) and `browser_agent` — [Sub-agents](https://geminicli.com/docs/core/subagents/)
- The browser agent bundles chrome-devtools-mcp and has `sessionMode` `persistent` (profile at `~/.gemini/cli-browser-profile/`, default), `isolated` (temp profile) or `existing` (attach to the user's running Chrome) — [Sub-agents: Browser Agent](https://geminicli.com/docs/core/subagents/)
- MCP server config has `includeTools`/`excludeTools` (exclude wins), `trust` (bypasses all confirmations), and `authProviderType` = `dynamic_discovery` | `google_credentials` (ADC, with `oauth.scopes`) | `service_account_impersonation` — [Configuration](https://geminicli.com/docs/reference/configuration/), [MCP servers](https://geminicli.com/docs/tools/mcp-server/)
- User-level settings: `tools.core` (built-in allowlist), `tools.allowed` (skip confirmation, e.g. `run_shell_command(git)`), `tools.confirmationRequired`, `tools.exclude`, `mcp.allowed`/`mcp.excluded`, `security.environmentVariableRedaction.*`, `security.folderTrust.enabled` — [Configuration](https://geminicli.com/docs/reference/configuration/)
- Policy engine rules match `toolName` (`mcp_*_tool` wildcards), `mcpName`, `commandPrefix`/`commandRegex` for shell, and `argsPattern`. Decisions are `allow`/`deny`/`ask_user`; modes are `plan` < `default` < `autoEdit` < `yolo`. Already covered in `permission_models_prior_art.md` — [Policy engine](https://geminicli.com/docs/reference/policy-engine/)

### Inferences
- Gemini's consent unit is the extension, approved once at install, and the skill directory, approved at activation. Runtime control lives in the user-owned policy engine. An extension cannot ask for permissions. It can only bring tools (MCP), context, and restrictions. Capability declaration is therefore a gap in Gemini too, not something to copy.
- Skills are the same agentskills.io SKILL.md as in Claude/Codex, so a hardened manifest in SKILL.md frontmatter would carry over unchanged. Extensions are the Gemini-specific wrapper and correspond to Claude plugins.

### Gaps
- No doc says whether skill activation consent also scopes shell commands. It appears to add only a readable path.

## Q2. Which Gemini extensions and skills are most used?

### Takeaway
The gallery ranks only by **GitHub repo stars**; it publishes no install counts. This signal is weak. The top 10 are cross-harness skill repos (superpowers 334,956★, ponytail 207,196★, caveman 111,981★) whose stars mostly reflect Claude Code use. Google-owned extensions rank low by stars (best: chrome-devtools-mcp #11; mcp-toolbox #21; most GCP remote-MCP extensions have 0–200★) but they are the Gemini-specific population. The sample covers the gallery's top ~35 (minus duplicates covered elsewhere) plus 31 Google-owned entries.

### Cited Findings
- The gallery feed fields are `rank`, `stars`, `isGoogleOwned`, `hasMCP`, `hasSkills`, `hasContext`, `hasCustomCommands`, `hasHooks`. There is no install metric — [extensions.json](https://geminicli.com/extensions.json)
- Across all 6,649 gallery entries: hasMCP 69%, hasSkills 57%, hasContext 47%, hasCustomCommands 12%, hasHooks 7%. 34% are MCP-only (MCP plus at most a context file, no skills or commands) — [extensions.json](https://geminicli.com/extensions.json) (own count)
- Top 100 by stars: hasSkills 74%, hasMCP 48%, hasHooks 16%, hasCustomCommands 12%, MCP-only 17% — [extensions.json](https://geminicli.com/extensions.json)
- 79 entries are `isGoogleOwned`. Of these, 91% have MCP, 22% skills, 13% commands, 1% hooks, and 65% are MCP-only — [extensions.json](https://geminicli.com/extensions.json)
- Google's ~20 "gemini-cli-extensions/<gcp-service>" repos (cloud-run, compute-engine, pubsub, firestore, cloud-logging, …) are manifest-only: a single remote `httpUrl` `https://<service>.googleapis.com/mcp` with `authProviderType: google_credentials` and a narrow OAuth scope — [cloud-run manifest](https://github.com/gemini-cli-extensions/cloud-run/blob/HEAD/gemini-extension.json), [compute-engine](https://github.com/gemini-cli-extensions/compute-engine/blob/HEAD/gemini-extension.json), [pubsub](https://github.com/gemini-cli-extensions/pubsub/blob/HEAD/gemini-extension.json)

### Inferences
- Stars measure repo popularity across harnesses, not Gemini installs. For capability frequency, the Google-owned slice is the best guide to what is specific to Gemini.

### Gaps
- No install or activation counts exist for Gemini extensions or skills. The gallery and docs expose none, and I found no third-party telemetry.
- Ranks 12 (wshobson/agents), 18–20 and similar duplicates of Claude-ecosystem repos were left out; see `top_plugins.md` and `top_skills_*.md`.

## Q3. Gemini-specific mechanisms: excludeTools, settings, MCP share, context files, existing capability metadata

### Takeaway
In the 59-repo sample, no extension uses manifest-level `excludeTools`. 8 declare `settings` (28 settings, 12 sensitive), 2 ship policy TOML, 5 hooks, 12 commands, 3 sub-agent sets. 42 of 59 bundle MCP servers (27 local, 14 remote, 1 both). Credentials arrive in four ways: settings/env, ADC through `authProviderType: google_credentials` + scopes, remote OAuth (`oauth.enabled`), and vendor CLI logins (`gws auth`, `firebase login`, `clasp login`, `az login`). Nothing declares capabilities. The nearest things are `oauth.scopes` (a service-and-scope declaration), sensitive settings (a credential declaration), and policy TOML that downgrades the extension's own tools to `ask_user`.

### Cited Findings
- The genkit extension puts `excludeTools: ["run_shell_command(genkit start)", ...]` and `trust: false` on its **MCP server** entry, where `excludeTools` filters that server's tools — [genkit manifest](https://github.com/gemini-cli-extensions/genkit/blob/HEAD/gemini-extension.json); semantics: [Configuration](https://geminicli.com/docs/reference/configuration/)
- clasp sets `trust: true` on its MCP server, which the extension docs say is unsupported in extensions — [clasp manifest](https://github.com/google/clasp/blob/HEAD/gemini-extension.json); [Extension reference](https://geminicli.com/docs/extensions/reference/)
- modern-web-guidance ships a policy that sets `ask_user` for `run_shell_command` matching `commandRegex = "modern-web"` in `plan` mode — [policies/modern-web-guidance.toml](https://github.com/GoogleChrome/modern-web-guidance/tree/HEAD/policies)
- GCP sre-plugin ships `policies/policy.toml` in a non-Gemini schema (`[[policy.rules]] command="kubectl" args=["get","*"] action="allow"`; `apply`/`delete`/`skaffold` → `ask`) — [sre-plugin policy.toml](https://github.com/GoogleCloudPlatform/sre-plugin/blob/HEAD/policies/policy.toml)
- last30days declares 9 sensitive settings, including `AUTH_TOKEN` and `CT0` ("Twitter browser … cookie") — [last30days manifest](https://github.com/mvanhorn/last30days-skill/blob/HEAD/gemini-extension.json)
- The GCP postgres plugin declares `POSTGRES_PASSWORD` without `sensitive` — [postgres-plugin manifest](https://github.com/GoogleCloudPlatform/postgres-plugin/blob/HEAD/gemini-extension.json)
- Stitch hard-codes an `X-Goog-Api-Key: YOUR_API_KEY` header that the user must edit — [stitch manifest](https://github.com/gemini-cli-extensions/stitch/blob/HEAD/gemini-extension.json)
- GitHub's extension sends `Authorization: Bearer $GITHUB_MCP_PAT` to `api.githubcopilot.com/mcp/` — [github-mcp-server manifest](https://github.com/github/github-mcp-server/blob/HEAD/gemini-extension.json)
- Kraken's MCP is started as `kraken-mcp -s market,paper,feedback`, a vendor-side service scope with no live trading by default — [kraken-cli manifest](https://github.com/krakenfx/kraken-cli/blob/HEAD/gemini-extension.json)
- The Workspace extension gets Google OAuth through a Google-hosted proxy (`google-workspace-extension.geminicli.com`) and stores tokens with keytar/keychain. `/calendar:clear-schedule` deletes or declines events — [workspace repo](https://github.com/gemini-cli-extensions/workspace)
- googleworkspace/cli has 95 skills, each wrapping `gws`. Write skills carry "This is a **write** command — confirm with the user before executing", and `--dry-run` exists — [googleworkspace/cli skills](https://github.com/googleworkspace/cli/tree/HEAD/skills)
- Ralph's only mechanism is an `AfterAgent` hook (`stop-hook.sh`) that re-prompts the agent ("The Ralph infinite loop mechanism") — [ralph hooks.json](https://github.com/gemini-cli-extensions/ralph/blob/HEAD/hooks/hooks.json)
- context-mode registers BeforeTool, AfterTool, BeforeAgent and PreCompress hooks — [context-mode](https://github.com/mksglu/context-mode)
- The Flutter commands tell the agent to create or update the project GEMINI.md, branch and commit — [flutter commands](https://github.com/gemini-cli-extensions/flutter/tree/HEAD/commands)
- The security extension's commands write `.gemini_security/` artifacts (TODO, draft report, `vuln_allowlist.txt`), and its GEMINI.md forbids other writes — [security GEMINI.md](https://github.com/gemini-cli-extensions/security/blob/HEAD/GEMINI.md)

### Inferences
- "How much is MCP vs instructions vs commands": by gallery flags, MCP dominates overall (69%) and for Google (91%). The star-weighted top is skill-led (74%). Commands (12%) and hooks (7%) are minor. Context files (47%) mostly hold instructions on how to use the MCP tools.
- The `settings` mechanism shows the problem the contract's credential rule solves. Keys sit in a `.env` or the keychain and are passed as env to the MCP process or script. The harness never brokers the calls.

### Gaps
- Only the 59 cloned repos were checked for `settings`/`excludeTools` usage, not all 6,649.
- Remote Google MCP endpoints' tool lists (read vs write tools) were not fetched; read/write was inferred from descriptions.

## Q4. How does the Gemini population differ from the Claude, Codex and OpenCode ones?

### Takeaway
Yes on both counts: more MCP and more cloud infrastructure. Among Google-owned entries, 15 of 31 sampled are infra-cloud and 25 of 31 bring MCP. Credentials come from ADC or a vendor login, not API keys. Deploying and spending money is the main job, not a side effect. The star-ranked top ten is the same cross-harness skill set seen elsewhere. Only 4 of 59 fit the current vocabulary fully; 36 fit partially and 19 not at all.

### Cited Findings
- Sample categories (59): api-client 17, infra-cloud 17, coding-workflow 10, doc-generation 4, browser 4, instruction-only 3, cli-wrapper 2, agent-config 1, other 1 — `gemini_skills.tsv`
- Claude plugin top 30: "prompt-only skills, commands or agents" or "thin wrappers around a remote OAuth MCP server"; five grants cover about 90% — `top_plugins.md`
- skills.sh ranks 326–550: instruction-only 80/225, infra-cloud 31/225; fits y 61, partial 155, n 9 — `ranks_326_550.tsv`
- Gemini sample fits: y 4, partial 36, n 19 — `gemini_skills.tsv`
- Example from a Google extension: cloud-operator routes "rollouts, incidents, cost" to a remote Cloud Operator agent through ADC with scope `cloud-platform` and a 20-minute timeout — [gemini-cloud-assist-mcp manifest](https://github.com/GoogleCloudPlatform/gemini-cloud-assist-mcp/blob/HEAD/gemini-extension.json)

### Inferences
- The Gemini population is the extreme case of the "vendor CLI or MCP with the user's account" pattern. A vocabulary that gives cloud changes no capability fails most of Google's own extensions.
- Gemini relies on settings and ADC rather than remote OAuth MCP, so the bundled server is usually *local* (27 of 42, often `npx -y pkg@latest`). That adds supply-chain exposure (installs_software y in 28) which the Claude remote-HTTP wrappers lack.

### Gaps
- No usage-weighted comparison is possible, since Gemini has stars only and Claude has installs.

## Q5. Counts for each current and proposed grant (59 rows)

### Takeaway
`services` is needed by 43 of 59, with writes in 31 and spending in 21; it is the dominant need. Next come running one named CLI (`tools:[bin]`, 32), the skill's own hashed scripts or binaries (33), and package fetching via npx (28). `browser`, `preview`, `output` and `network: localhost` are each small (2–9). Git and forge are minor: push 4, local 4, forge write 6.

### Cited Findings
All from `gemini_skills.tsv` (Google-owned subset of 31 in brackets):
- services (vendor account): 43 [25]; service_writes 31 [20]; spends_money 21 [13]
- MCP bundled: 42 [25]; local 27, remote 14, both 1
- exec specific-bins (`tools:[bin]`): 32; project-code: 12; none: 15
- bundled scripts or binaries (hashed scripts): 33 [14]
- installs_software (mostly `npx -y`, also `npm i -g`, SDKs): 28 [15]; MCP or skill launched via npx: 15
- network: hosts 44, public 4, localhost 2, none 9. Host *suffixes* needed (`*.googleapis.com` etc.): 8 (gws, workspace, agents-cli, firebase, data-agent-kit, sre, gcloud, cicd). Host known only from user settings: 4 (mcp-toolbox, grafana, postgres, secops)
- output_dir: 9 [3] (nanobanana-output, .gemini_security, conductor/, renders, reports)
- background_process: 10 [7] (emulators, dev servers, Chrome, launch_app)
- browser: 5 (headless 4: career-ops, web-accessibility, hyperframes, firecrawl's vendor browser; session 1: chrome-devtools-mcp `--autoConnect`)
- preview (open a URL or serve): 3 (hyperframes, next-ai-drawio, drawio)
- subagents: 9 [4], including 2 remote agents (Jules, Cloud Operator)
- git: push 4, local 4, read 4, none 47. forge: write 6, read 1, none 52
- agent_config: memory 2 (caveman, flutter writing GEMINI.md); settings 2 (ralph and context-mode hooks)
- fits_current_vocab: y 4, partial 36, n 19

### Inferences
- Of the 36 partials, most would become a fit with two changes: `services` with harness-injected credentials, and letting an extension's own MCP server count as "configured by the user" after install consent.

### Gaps
- Counts are by hand classification from manifests and grep plus deep reads of about 25. Remote MCP tool sets were not enumerated.

## Q6. Does any Gemini metadata suggest vocabulary to adopt?

### Takeaway
Yes, four things are worth aligning with:
1. **`oauth.scopes` + `authProviderType`.** A service grant should name the vendor scope (`services: gcp: {scopes: [run]}` or `gcp-run: write`), because Google already ships one narrow scope per extension.
2. **Sensitive `settings[].envVar`.** This is the declared-credential slot. Our `services` should list a credential by name for the harness to inject, never as a readable env var.
3. **Browser `sessionMode` persistent|isolated|existing.** Our `browser` should be three-valued: `isolated` (temp profile), `profile` (skill-private persistent profile), and `session` (the user's running browser).
4. **The policy engine's shape.** Tool or `mcpName` + `commandPrefix`/`argsPattern` with an `ask_user` floor, extensions only able to tighten, and approval *modes*. It is a good model for how a harness maps grants, but grants themselves should stay effect-based, not tool-named.

### Cited Findings
- `authProviderType: google_credentials` with `oauth.scopes` such as `https://www.googleapis.com/auth/run`, `/compute`, `/pubsub`, `/bigquery`, `/cloud-platform` — [cloud-run](https://github.com/gemini-cli-extensions/cloud-run/blob/HEAD/gemini-extension.json), [gcp-hardening-toolkit](https://github.com/GoogleCloudPlatform/gcp-hardening-toolkit/blob/HEAD/gemini-extension.json)
- `settings[].sensitive` → keychain; env sanitization lets only declared envVars through — [Extension reference](https://geminicli.com/docs/extensions/reference/)
- Browser session modes `persistent` / `isolated` / `existing` — [Sub-agents](https://geminicli.com/docs/core/subagents/)
- Extension policies cannot `allow`, only `deny`/`ask_user` — [Extension reference](https://geminicli.com/docs/extensions/reference/)
- Sub-agent frontmatter `tools: [...]` is a per-agent tool allowlist; `generalist` "uses the inherited tool" set — [Sub-agents](https://geminicli.com/docs/core/subagents/)
- Vendor-side scopes in args: `kraken-mcp -s market,paper,feedback` — [kraken manifest](https://github.com/krakenfx/kraken-cli/blob/HEAD/gemini-extension.json)
- Read/write split on a vendor CLI: sre-plugin allows `kubectl get/describe/logs` and asks for `apply/delete` — [sre-plugin policy.toml](https://github.com/GoogleCloudPlatform/sre-plugin/blob/HEAD/policies/policy.toml)

### Inferences
- `services: <name>: read|write|spend` matches how Google already partitions access (one scope per service; read-only tools such as observability versus mutating ones such as cloud-run). `spend` deserves its own value because 21 of 59 cost money; BigQuery scans and image generation cost money even when they only read.
- Gemini sub-agents inheriting tools (`generalist`) supports the proposed "sub-agents inherit the caller's grants".
- `excludeTools` is deny-list metadata and appears in no sampled manifest. It is not worth mirroring.

### Gaps
- No Gemini metadata expresses filesystem scope, network hosts or output directories. Nothing to align there.

## Q7. Which needs remain uncovered, and which proposed grants are unnecessary?

### Takeaway
Uncovered even with the proposals:
- (a) **Cloud deploy and resource changes.** `services: write|spend` must explicitly cover deploys, or 15+ Google extensions stay unhardenable.
- (b) **Extension-bundled MCP servers.** The `mcp` grant assumes user-configured servers. Gemini extensions ship them, local (npx/binary/docker) or remote with ADC.
- (c) **Hosts known only at install time** (user DB host, Grafana URL, regional SecOps endpoint), and private or non-443 DB ports.
- (d) **Host suffixes** for `*.googleapis.com`.
- (e) **Hooks and loop control** (ralph AfterAgent loop, context-mode tool rewriting, SessionStart context injection in 5 of 59).
- (f) **Remote agents** (Jules, Cloud Operator), which are outward but are not `run: agents`.
- (g) **Unpinned `npx -y pkg@latest`** launchers, which defeat hashing.
- (h) **Machine-wide maintenance** (Mole) and general-purpose shells (DesktopCommander), which should stay out of scope.

Nothing proposed is unnecessary. `network: localhost` (2) and `preview` (3) are thin, but emulators and dev servers (background_process 10) need them together. The memory-file grant (2) is small but real: the Flutter commands write GEMINI.md.

### Cited Findings
- "Publishing packages, deploying and changing cloud resources have no capability in 0.5.0" — `contract/0.5.0/README.md` (Outward actions and credentials)
- The `mcp` grant names "a tool of an MCP server configured by the user" — `contract/0.5.0/README.md` (MCP tools)
- The host rules refuse private addresses and wildcards; the default port is 443 — `contract/0.5.0/README.md` (Hosts)
- Settings-defined endpoints: `GRAFANA_URL` ([grafana manifest](https://github.com/grafana/mcp-grafana/blob/HEAD/gemini-extension.json)), `POSTGRES_HOST`/`PORT` ([postgres](https://github.com/GoogleCloudPlatform/postgres-plugin/blob/HEAD/gemini-extension.json)), `SERVER_URL` with regional chronicle hosts ([google-secops](https://github.com/gemini-cli-extensions/google-secops/blob/HEAD/gemini-extension.json))
- Unpinned launchers: `npx -y firebase-tools@latest mcp` ([firebase/agent-skills](https://github.com/firebase/agent-skills/blob/HEAD/gemini-extension.json)), `npx -y modern-web-guidance@latest` ([modern-web-guidance skills](https://github.com/GoogleChrome/modern-web-guidance/tree/HEAD/skills))
- Terraform MCP runs via `docker run -i --rm -e TFE_TOKEN ... hashicorp/terraform-mcp-server:1.5.0` with `ENABLE_TF_OPERATIONS` — [terraform-mcp-server manifest](https://github.com/hashicorp/terraform-mcp-server/blob/HEAD/gemini-extension.json)
- Jules hands a task to a remote agent on `username/repo_name` from `git config --get remote.origin.url` — [jules GEMINI.md](https://github.com/gemini-cli-extensions/jules/blob/HEAD/GEMINI.md)
- Mole: `mo clean` / `uninstall` / `purge` act system-wide; the skill says to never `sudo` and to use `--dry-run` first — [tw93/Mole](https://github.com/tw93/Mole)

### Inferences
- Suggested additions:
  - `services` values should allow a vendor scope list (aligned with OAuth scopes) and an explicit `deploy`, or treat deploy as `write` + `spend`.
  - Bundled MCP servers should be hashed like scripts, with versions pinned (refuse `@latest`), and launched by the harness under the skill's grants.
  - A `hosts-from-setting` form should resolve at consent time and be shown to the user.
  - `network` should allow `*.suffix` only under a vendor's registered domain.
- `git` collapsed to read|local|push fits Gemini: no sampled extension needed rewrite or worktree distinctions (worktrunk's sibling worktrees break the private-copy model either way).
- Docker as an MCP runtime (terraform) needs either `tools: [docker]` with an image digest or an explicit refusal.

### Gaps
- Remote Google MCP tool lists were not enumerated, so how many tools are read-only versus write is unverified.
- Whether Gemini env sanitization actually blocks the undeclared `TFE_TOKEN` in the terraform extension was not tested, since no code was run.
