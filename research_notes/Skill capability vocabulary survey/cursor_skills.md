# Cursor (now "Grok Build") skills, rules and plugins: capability needs

Scope: Cursor's own extension mechanisms as of 2026-12-08, plus 51 items from the Cursor ecosystem (the TSV is `cursor_skills.tsv` in this folder). I deep-read about 25 of them and scanned the rest with a heuristic scanner: `/private/tmp/claude-501/s/638271843482/scratchpad/scan_cursor/scan.py`, `rules_stats.py`, and `parse_market.py` for the marketplace. Clones are under `/private/tmp/claude-501/s/638271843482/scratchpad/clones/`. Items already covered by other researchers are cross-referenced in the TSV `gap_note` instead of being re-analysed: superpowers, impeccable, figma, atlassian, supabase, sentry, stripe, vercel and compound-engineering are in `top_plugins.md`, and context7 and chrome-devtools-mcp are in the ranks files.

## What Cursor is and how it does skills, rules, commands, hooks, MCP and plugins (Dec 2026)

### Takeaway
The docs redirect seen in the prior-art notes is real: Cursor was acquired by SpaceX/xAI and renamed "Grok Build". The `cursor.com/docs/*` paths now 308-redirect, path for path, to `docs.grok.com/build/agents-window/*`. The Agents Window, the old Cursor IDE agent, keeps the `.cursor/` file layout. It supports:
- Agent Skills (`SKILL.md`), with an extra `paths` glob field;
- `.mdc` rules with `globs` and `alwaysApply`;
- markdown commands;
- `hooks.json` with about 20 events;
- `mcp.json`;
- a plugin format (`.cursor-plugin/plugin.json`) and a curated marketplace.

None of these carries a capability declaration. The closest things are plugin `variables`, a JSON Schema of credential names, and the subagent flag `readonly: true`.

### Cited Findings
**Rebrand and docs location**
- `curl` of `https://cursor.com/docs` returns 308 to `https://docs.grok.com/build`. `cursor.com/docs/agent/terminal` returns 308 to `docs.grok.com/build/agents-window/agent/tools/terminal`, and `docs.cursor.com` returns 308 to `cursor.com/docs` (checked 2026-12-08). The redirect is a path-preserving docs migration, not a hijack. Corroborating sources:
  - [cursor.com/changelog](https://cursor.com/changelog) carries a banner "Cursor is now Grok Build".
  - The Cursor-owned community directory repo states in its scanner prompt that "Grok Build is the new name of Cursor" ([cursor/community-plugins `apps/cursor/src/lib/plugins/scan.ts`](https://github.com/cursor/community-plugins)).
- SpaceX (merged with xAI) agreed to acquire Cursor for $60B in stock in June 2026 ([TechCrunch](https://techcrunch.com/2026/06/16/spacex-to-acquire-cursor-for-60b-in-stock-days-after-blockbuster-ipo/); [Engadget](https://www.engadget.com/2237655/spacex-officially-acquired-ai-coding-startup-cursor/)). Sources disagree on the exact close date.
- The docs index lists separate surfaces: the "Agents Window" (editor), a separate "Terminal UI" (`grok`, configured with `config.toml`), the legacy `cursor-agent` CLI, Cloud Agents, an SDK and an "Origin" git forge ([llms.txt](https://docs.grok.com/build/agents-window/llms.txt)).

**Skills**
- Skills are loaded from these directories ([Agent skills](https://docs.grok.com/build/agents-window/skills.md)):
  - project: `.agents/skills/` and `.cursor/skills/`;
  - user: `~/.agents/skills/` and `~/.cursor/skills/`;
  - "for compatibility" also `.claude/skills/`, `.codex/skills/`, `~/.claude/skills/` and `~/.codex/skills/`.
- Skill roots are walked recursively. A `.cursor/skills/` folder nested in a subdirectory is scoped automatically to files under that directory ([Agent skills](https://docs.grok.com/build/agents-window/skills.md)).
- Frontmatter fields are `name`, `description`, `paths` (globs that "scope the skill to matching files"; legacy `globs` is accepted), `disable-model-invocation`, `icon`, `color` and `metadata`. There are no permission or tool fields ([Agent skills](https://docs.grok.com/build/agents-window/skills.md)).
- Skills may ship `scripts/`: "The agent reads these instructions and executes the referenced scripts". There is no hashing or integrity check ([Agent skills](https://docs.grok.com/build/agents-window/skills.md)).
- There are 17 built-in skills, including:
  - `/shell`, which "runs the provided text as a literal shell command";
  - `/loop`, `/automate` and `/autopilot`, which monitor a PR and fix feedback and CI;
  - `/create-hook`, `/create-rule`, `/create-skill` and `/update-cursor-settings`, so the agent writes its own configuration;
  - `/migrate-to-skills` ([Agent skills](https://docs.grok.com/build/agents-window/skills.md)).
- "Sync Skills for Cloud Agents" uploads `~/.cursor/skills/` to cloud agents. Team admins can turn it off ([Agent skills](https://docs.grok.com/build/agents-window/skills.md)).

**Rules**
- There are four kinds: Project Rules (`.cursor/rules/*.mdc`), User Rules, Team Rules (dashboard) and `AGENTS.md`. A plain `.md` file in `.cursor/rules` is ignored.
- `alwaysApply: true` means always included. `globs` auto-attaches the rule when a matching file is in context. `description` alone means the agent decides. With none of these, the rule is included only on @-mention ([Rules](https://docs.grok.com/build/agents-window/rules.md)).

**Commands**
- Commands are markdown files invoked with `/` (`.cursor/commands/`, `~/.cursor/commands/`). They are reusable prompts with only `name` and `description` frontmatter ([Customize](https://docs.grok.com/build/agents-window/customize-cursor.md); [Plugins reference](https://docs.grok.com/build/agents-window/reference/plugins.md)).
- `/migrate-to-skills` converts commands and dynamic rules into skills, so commands are converging on skills ([Agent skills](https://docs.grok.com/build/agents-window/skills.md)).

**Hooks**
- Agent hooks ([Hooks](https://docs.grok.com/build/agents-window/hooks.md)):
  - `sessionStart` and `sessionEnd`;
  - `preToolUse`, `postToolUse` and `postToolUseFailure`;
  - `subagentStart` and `subagentStop`;
  - `beforeShellExecution` and `afterShellExecution`;
  - `beforeMCPExecution` and `afterMCPExecution`;
  - `beforeReadFile` and `afterFileEdit`;
  - `beforeSubmitPrompt`;
  - `preCompact`;
  - `stop`;
  - `afterAgentResponse` and `afterAgentThought`.
- Tab hooks are `beforeTabFileRead` and `afterTabFileEdit`. The app hook is `workspaceOpen`, which "can return additional plugin paths to load".
- Per-hook options are `command`, `type` (`command` or `prompt`, where a prompt hook is LLM-evaluated), `timeout`, `matcher` (regex), `loop_limit` (default 5 for stop and subagentStop hooks, `null` = unlimited) and `failClosed` (default false: a crashed hook lets the action through) ([Hooks](https://docs.grok.com/build/agents-window/hooks.md)).
- Hook input includes `user_email`, `transcript_path` and `workspace_roots`. Sources are project (`.cursor/hooks.json`), user (`~/.cursor/hooks.json`), team, MDM and enterprise ([Hooks](https://docs.grok.com/build/agents-window/hooks.md)).

**MCP**
- MCP is configured in `.cursor/mcp.json` and `~/.cursor/mcp.json`, with `${env:NAME}` interpolation, `envFile` for stdio servers, and static OAuth client credentials with optional `scopes` ([MCP](https://docs.grok.com/build/agents-window/mcp.md)).
- "All MCP connections need your approval… each tool call still needs individual approval", unless the tool is on the MCP allowlist ([Agent security](https://docs.grok.com/build/agents-window/agent/security.md)).

**Plugins and marketplace**
- Plugins bundle rules, skills, agents, commands, MCP servers and hooks. Cursor also accepts the "Agent Plugins" open standard (root `plugin.json`, skills and MCP only) ([Plugins](https://docs.grok.com/build/agents-window/plugins.md)).
- The manifest field `variables` is "JSON Schema that declares variable names (tokens, connection strings). The plugin does not store secret values; users set them in the dashboard", substituted into `${VAR}` ([Plugins reference](https://docs.grok.com/build/agents-window/reference/plugins.md)).
- The official marketplace is at cursor.com/marketplace. Every plugin is "manually reviewed before it's listed". Team marketplaces are available on Teams and Enterprise plans ([Plugins](https://docs.grok.com/build/agents-window/plugins.md)).

**Subagents**
- Subagent frontmatter has `model` (`inherit` by default), `readonly` ("no file edits, no state-changing shell commands") and `is_background`. Subagents "start with a clean context". A built-in `explore` subagent is read-only ([Subagents](https://docs.grok.com/build/agents-window/subagents.md)).

### Inferences
- Cursor reads Claude's and Codex's skill directories, and many marketplace plugins ship one repo with `.cursor-plugin`, `.claude-plugin`, `.codex-plugin`, `.grok-plugin` and `.antigravity-plugin` folders (MetaMask/agent-skills). A hardened-skill contract that targets Agent Skills reaches Cursor users for free. The manifest-in-`SKILL.md`-frontmatter decision (commit 63bf7c6) is compatible, because Cursor ignores unknown frontmatter under `metadata`, and probably ignores it at the top level too. That last part is unverified.
- Cursor's skill `paths` and rule `globs` decide when guidance loads (relevance). They do not decide what the skill may touch. They are a context-scoping concept, not an access grant.

### Gaps
- The Terminal UI (`grok`) has its own skills, plugins and permission system (`config.toml [permission]`, `[sandbox]`). I did not read those pages.
- I did not verify whether unknown top-level `SKILL.md` frontmatter keys produce a warning in Cursor.

## How the Cursor population differs from the other surveys

### Takeaway
Cursor's ecosystem has two layers.
- **Community rules.** The community still lives in glob-scoped `.mdc` rule packs: pure instruction, frontend-heavy, almost never `alwaysApply`.
- **Official marketplace.** The marketplace is overwhelmingly a remote-MCP connector catalogue for SaaS accounts: 576 of 659 plugins ship MCP servers, and in Cursor's own `third_party/` directory 242 of 252 are remote-MCP only. Plugin `variables` and remote MCP OAuth carry the credentials.

Cursor-authored plugins lean heavily on hooks (stop loops, memory capture) and subagents, which the other surveys saw less often.

### Cited Findings
**Marketplace composition**
- The marketplace page embeds 659 listed plugins. The data includes no install counts or popularity field. The only curation signals are 9 `FEATURED` entries (google-drive, datadog, atlassian, slack, figma, supabase, sentry, linear, notion-workspace) and `isVerified` publishers (380) ([cursor.com/marketplace](https://cursor.com/marketplace), parsed 2026-12-08).
- Components across the 659 plugins:

  | Component | Plugins |
  |---|---|
  | MCP servers | 576 |
  | skills | 356 |
  | rules | 85 |
  | commands | 62 |
  | hooks | 50 |
  | subagents | 48 |

  278 are MCP-only and only 83 have no MCP server. Publisher `cursor` lists 246 of them ([cursor.com/marketplace](https://cursor.com/marketplace)).
- Top marketplace categories: PRODUCTIVITY 73, FINANCE_AND_LEGAL 57, DESIGN 51, MARKETING 40, DEVELOPER_TOOLS 38, DATA_ANALYTICS 34, SALES 33, INFRASTRUCTURE 33, SECURITY 29 ([cursor.com/marketplace](https://cursor.com/marketplace)).
- In [cursor/plugins](https://github.com/cursor/plugins) (22,535 stars, HEAD 2026-12-08), `third_party/` holds 252 plugins:
  - 242 have a remote (URL) MCP server, 1 has a local one;
  - 9 have skills, 2 have rules, 0 have hooks;
  - 22 declare `variables`, most commonly `CLIENT_ID` and `CLIENT_SECRET` for static OAuth, plus vendor tokens and hosts such as `SERVICENOW_HOST` and `SAP_S4HANA_PASSWORD`.

  Scanner output: `scan_cursor/third_party.json`.
- Of 659 marketplace plugins, 49 declare `variables` and 15 mark at least one as `writeOnly` (a secret). For example, datadog declares `DD_API_KEY` (writeOnly) and `DD_MCP_DOMAIN` as an enum of 7 regional MCP hosts ([cursor.com/marketplace](https://cursor.com/marketplace) data; [datadog-labs/cursor-plugin](https://github.com/datadog-labs/cursor-plugin)).

**Rule packs**
- awesome-cursorrules (41,223 stars, the top repo by stars for "cursorrules"): 257 `.mdc` rules. All have `globs` and `description` and only 1 has `alwaysApply: true`. 15 show shell commands and 1 mentions git commit or push. By filename about 30% are frontend/mobile and 16% backend languages ([PatrickJS/awesome-cursorrules](https://github.com/PatrickJS/awesome-cursorrules); `rules_stats.py`).
- awesome-cursor-rules-mdc (3,589 stars): 1,121 generated rules, all with `globs`, 1 `alwaysApply`, about 44% frontend/mobile by filename ([sanjeed5/awesome-cursor-rules-mdc](https://github.com/sanjeed5/awesome-cursor-rules-mdc)). The filename heuristic is rough: about 30% of rules fall into "other".
- GitHub repo search for "cursor rules" and "cursorrules" (sorted by stars): devin.cursorrules 5,942; awesome-cursor-rules-mdc 3,589; RIPER-5 2,618; flyeric0212/cursor-rules 1,884; kinopeee/cursorrules 1,109; instructa/ai-prompts 1,106; llm-cursor-rules 891; agentic-cursorrules 645; cursor-security-rules 384 (`gh search repos`, 2026-12-08). For "cursor skills" the top results are ui-design-brain (918) and awesome-cursor-skills (908). Cursor-specific skill repos are small, because skills are shared with Claude and Codex.

**Cursor's first-party plugins**
- There are 17 first-party plugins in [cursor/plugins](https://github.com/cursor/plugins). Three of them are hook-driven:
  - continual-learning has a `stop` hook that mines transcripts and updates AGENTS.md;
  - ralph-loop has a `stop` hook with `loop_limit: null`, which re-runs the prompt indefinitely;
  - advisor has hooks for `afterFileEdit`, `afterAgentResponse`, `subagentStop` (with a matcher) and `stop` (`loop_limit` 3).
- Others are subagent-driven: thermos, pstack swarm, advisor (whose subagent is `readonly: true` with `model: grok-4.6[effort=xhigh]`), and orchestrate, which spawns trees of cloud agents with `CURSOR_API_KEY` ([cursor/plugins](https://github.com/cursor/plugins)).
- Hook events used across the 50 marketplace plugins with hooks: sessionStart 24, postToolUse 17, stop 13, preToolUse 12, beforeSubmitPrompt 11, beforeShellExecution 9, afterFileEdit 8, sessionEnd 6, beforeMCPExecution 4 ([cursor.com/marketplace](https://cursor.com/marketplace) data).

### Inferences
- The population matches the hypothesis on rules: more frontend and more pure guidance. Of 51 TSV rows, 8 are instruction-only, and the 1,378 rules in the two big rule packs are effectively all instruction-only. Rules already fit the contract with zero grants beyond `read` and `write`.
- It does not match on plugins. The Cursor marketplace is closer to a SaaS connector store (finance, sales, marketing, productivity) than the skills.sh leaderboard. `services` and `mcp` needs dominate there.
- Cursor-authored workflow plugins use a hook plus subagent architecture: loop until done, consult before stopping, mine transcripts into memory. The contract has no concept for any of the three.

### Gaps
- There are no install counts. The marketplace exposes none. The community directory (cursor.directory, now grok-build.directory) stores `install_count` and `star_count` in its database (repo schema), but its site and `/api/plugins/listing` returned HTTP 429 on every attempt, so I could not rank by installs. Rankings here use GitHub stars plus the marketplace FEATURED flag.
- Topic shares come from filenames only. I did not read the content of 1,378 rules.

## Counts for each current and proposed grant (51 TSV rows)

### Takeaway
Typical needs are:
- reading and writing project files (all rows);
- named hosts or MCP services (32 rows name a service, 27 write to one, 11 spend money);
- named binaries (16), or arbitrary project code (14).

Agent-config writes (11), subagents (13), and hooks/bundled hook scripts (16) are much more common than in the skills.sh population. Browser (7), background (6), `localhost` (1) and output_dir (8) are minority needs.

### Cited Findings
Counts are from `cursor_skills.tsv` (this folder). Per-row evidence is in each row's `source` and `gap_note`.

| Dimension | Count |
|---|---|
| kind | plugin 36, rule 9, mcp-pack 3, skill 2, command 1 |
| exec | none 21, specific-bins 16, project-code 14 |
| network | hosts 29, none 19, public 3; localhost named explicitly in 1 (cursor-team-kit control-ui, `127.0.0.1:<port>` CDP) |
| services (non-empty) | 32; `service_writes` y 27; `spends_money` y 11 |
| installs_software | 11 |
| git | none 38, read 5, local 2, push 6 |
| forge | none 43, read 2, write 6 |
| agent_config | none 40, memory 8, settings 3 |
| mcp_servers | none 30, remote 16, local 5 |
| output_dir | 8 |
| browser | 7 |
| background_process | 6 |
| subagents | 13 |
| bundled_scripts | 16 (most are hook scripts, not skill scripts) |
| fits_current_vocab | y 10, partial 30, n 11 |

The 11 spends_money rows are: devin.cursorrules (LLM APIs), orchestrate (cloud agents), cursor-sdk, grok-voice, supabase, kraken-cli, metamask-agent-wallet, stripe, revyl, vercel and railway.

Mapped onto the proposed vocabulary:
- `services: <name>: read|write|spend` would cover 32 rows.
- `tools`/`requires` bins would cover 16, plus 11 that install their tool themselves.
- `browser` would cover 7, `preview` 3 (the canvases), `network: localhost` 1, `output` 8 and background 6.
- Sub-agents would cover 13. Of those, 3 need narrower-than-caller grants (advisor readonly, thermos, the built-in explore) and 1 needs remote cloud agents (orchestrate).
- A memory/context grant would cover 8 memory and 3 settings rows.
- Running the skill's own hashed scripts would cover 16, but most are hook scripts.

The marketplace-wide data says the same thing more strongly: 576 of 659 plugins ship MCP servers, and 242 of 252 Cursor `third_party` plugins are remote-MCP connectors with the user's account ([cursor.com/marketplace](https://cursor.com/marketplace); [cursor/plugins](https://github.com/cursor/plugins)).

### Inferences
- In the Cursor population `services` is the single most valuable proposed grant. The current `mcp: server/tool` already covers MCP-only plugins such as linear and google-drive. A service-level grant is still needed, because the same vendor is reached via MCP and via its CLI: slack-cli, stripe CLI, kraken-cli, `mm`, revyl, railway.
- `git` collapsed to read/local/push matches what rules and commands actually do: kinopeee's commit-push-pr, RIPER-5's branch and commit, cursor-team-kit's review-and-ship. No row needed `rewrite` or `worktree` explicitly.

### Gaps
- Counts are over 51 hand-classified rows, not the full 659 marketplace plugins. For the long tail I have only marketplace-level aggregates (component types, hook events, variables), not per-plugin capability reads.

## Cursor's permission and sandbox model, and what to adopt

### Takeaway
Cursor separates two things:
- **Approval policy.** `permissions.json` holds MCP and terminal allowlists plus natural-language guidance for an LLM "Auto-review" classifier. It is explicitly "not a security boundary".
- **OS sandbox for shell commands.** `sandbox.json` sets workspace read/write, a read boundary, a network allow/deny policy with a default domain list, and protected paths. It is enforced with Seatbelt on macOS and Landlock plus seccomp on Linux.

There is no per-skill or per-plugin grant at all. Everything is per user, per repo or per team.

Worth adopting:
- the network policy shape: deny beats allow, wildcards, SSRF blocks;
- the default package-registry list as a named bundle;
- protected-path lists that include agent config;
- the `readonly` subagent flag;
- `failClosed` and `matcher` semantics if hooks ever enter the contract;
- plugin `variables` as the credential-declaration format for `services`.

Not worth adopting:
- prefix-matched command allowlists;
- classifier steering text as enforcement.

### Cited Findings
**Run modes and the Auto-review classifier**
- There are three run modes ([Run modes](https://docs.grok.com/build/agents-window/agent/security/run-modes.md)):
  - **Auto-review:** allowlisted calls run immediately; other shell commands run in the sandbox "when possible"; anything else goes to an LLM classifier.
  - **Allowlist:** deterministic, with optional sandbox.
  - **Run Everything:** no sandbox, no classifier. This is the old "YOLO" mode.
- "Ask Every Time" is deprecated ([permissions.json reference](https://docs.grok.com/build/agents-window/reference/permissions.md)).
- The classifier runs on the vendor backend and uses Gemini 3.5 Flash Lite, falling back to Claude Haiku. It may make read-only ReadFile, Grep, Glob and ListDir calls on the user's machine. "Auto-review is not a security boundary" ([Run modes](https://docs.grok.com/build/agents-window/agent/security/run-modes.md)).
- A sandboxed command that fails on a sandbox restriction "can rerun it outside the sandbox. The classifier reviews that rerun" ([Run modes](https://docs.grok.com/build/agents-window/agent/security/run-modes.md)).

**permissions.json**
- `permissions.json` lives at `~/.cursor/permissions.json` and `<workspace>/.cursor/permissions.json`; the two are concatenated ([permissions.json reference](https://docs.grok.com/build/agents-window/reference/permissions.md)). Fields:
  - `mcpAllowlist`: `server:tool` entries, case-insensitive, with `*` wildcards in either part;
  - `terminalAllowlist`: prefix match, so `git` matches `git status`, with an `npm:install*` args-glob form;
  - `autoRun.allow_instructions` and `autoRun.block_instructions`: free-text steering.
- Precedence is team admin, then `permissions.json`, then IDE settings. A file key replaces the IDE list. "Allowlists and autoRun instructions are best-effort convenience. They are not a security guarantee" ([permissions.json reference](https://docs.grok.com/build/agents-window/reference/permissions.md)).

**sandbox.json**
- `sandbox.json` lives at `~/.cursor/sandbox.json` and `<workspace>/.cursor/sandbox.json`; the repo file wins, and team-admin and hardcoded rules cannot be weakened ([sandbox.json reference](https://docs.grok.com/build/agents-window/reference/sandbox.md)). Fields:
  - `type`: `workspace_readwrite`, `workspace_readonly` or `insecure_none`;
  - `additionalReadwritePaths`, `additionalReadonlyPaths`;
  - `readBoundary`: `system` (the default) or `workspace`, with `additionalReadPaths`;
  - `disableTmpWrite` and `privateTmp`;
  - `enableSharedBuildCache`;
  - `networkPolicy`: `default` allow/deny, an `allow` list and a `deny` list.
- Network patterns are exact domains, `*.example.com` (which includes the apex) and CIDR. "Deny always beats allow". RFC 1918, loopback, `169.254.169.254` and IPv6 private ranges are blocked by default. URL paths are ignored ([sandbox.json reference](https://docs.grok.com/build/agents-window/reference/sandbox.md)).
- There are three network modes: "sandbox.json Only", "sandbox.json + Defaults" (the default) and "Allow All". The default list has about 90 package-registry and toolchain domains, among them registry.npmjs.org, pypi.org, crates.io, github.com, `*.githubusercontent.com`, `*.docker.io`, ghcr.io, `*.googleapis.com` and `playwright.azureedge.net` ([Run modes](https://docs.grok.com/build/agents-window/agent/security/run-modes.md)).
- Paths that are always write-protected: `.cursor/*.json`, `.claude/*.json`, `.vscode/**`, `.code-workspace`, `.git/hooks/**`, `.git/config` and `.cursorignore`. The `.cursor` subdirectories `rules/`, `commands/`, `worktrees/`, `skills/` and `agents/` are writable. With `readBoundary: system`, `~/.ssh` is always readable ([sandbox.json reference](https://docs.grok.com/build/agents-window/reference/sandbox.md)).
- Enforcement is Seatbelt (`sandbox-exec`) on macOS and Landlock v3 plus seccomp on Linux (kernel 6.2+). Where neither is available, Cursor falls back to asking. Sandboxed children get `CURSOR_SANDBOX`, `CURSOR_ORIG_UID` and `CURSOR_ORIG_GID` ([Run modes](https://docs.grok.com/build/agents-window/agent/security/run-modes.md)).

**Defaults and other controls**
- File reads and searches need no approval. Workspace edits need no approval "except for configuration files". Terminal commands need approval by default. First-party tools reach only GitHub, direct link retrieval and web-search providers. Workspace trust is off by default ([Agent security](https://docs.grok.com/build/agents-window/agent/security.md)).
- The browser tool has three approval modes: manual, allow-listed actions or auto-run. Its context is "isolated per workspace" with persistent cookies. An enterprise origin allowlist exists, but links, redirects and JavaScript navigation can escape it ([Browser](https://docs.grok.com/build/agents-window/agent/tools/browser.md)).
- Hooks are the extensibility point for policy. `beforeShellExecution`, `beforeMCPExecution` and `beforeReadFile` can block; `failClosed: false` is the default. Partner integrations sell hook-based "MCP governance", "secrets management" and "agent security" ([Hooks](https://docs.grok.com/build/agents-window/hooks.md)).

**Plugins observed using these mechanisms**
- 1Password uses a `beforeShellExecution` hook to validate mounted `.env` files.
- cursor-supermemory uses `preToolUse` and `beforeMCPExecution` hooks to approve its own memory-read tools, and `beforeSubmitPrompt` and `stop` hooks to send conversation content to api.supermemory.ai.
- revyl's `sessionStart` hook installs and authenticates its CLI.

Sources: [1Password hooks.json](https://raw.githubusercontent.com/1Password/cursor-plugin/619f7f320bed6b9377865e053ad1a7b4db79c33c/hooks/hooks.json); [supermemory hooks.json](https://raw.githubusercontent.com/supermemoryai/cursor-supermemory/3eacdb9ef460813b6be0ef2cb3109be016c8f611/hooks/hooks.json); [revyl hooks.json](https://raw.githubusercontent.com/RevylAI/revyl-cli/cd658476678e1f8bfbf23379455b57d3bbb6c383/cursor-plugin/hooks/hooks.json).

### Inferences: what to adopt or align with
1. **Network.** Adopt the shape of Cursor's `networkPolicy`: deny beats allow, `*.suffix` including the apex, SSRF and private ranges blocked by default. This validates the proposed "host suffixes". Cursor's default registry list is also a ready-made definition for `run: install`'s "package registries", or for a named bundle such as `network: registries`. Keep the contract's rule that ports and `localhost:<port>` are explicit; Cursor has no localhost grant at all.
2. **Paths.** Cursor's read boundary (`system` vs `workspace` plus a read allowlist) is the same split as the contract's `read: $REPO_ROOT/**` vs `$USER_HOME/...`. Its default is `system`, so it reads everything. Cursor's protected-path list confirms that agent config should be write-protected. Cursor nonetheless leaves `.cursor/rules`, `skills`, `commands` and `agents` writable, which is exactly what continual-learning, create-plugin and workflow-from-chats rely on. This supports a narrow grant for writing context and memory files, rather than lifting the agent-config ban.
3. **MCP.** Cursor's `server:tool` allowlist matches the contract's `mcp: server/tool`. Cursor additionally allows `server:*` and `list_*` globs. The contract forbids wildcards. Given 576 MCP plugins, consider allowing `server/*read-only*`. A harness-classified "all read-only tools of server X" would cover most connector plugins.
4. **Commands.** Do not import Cursor's prefix-match terminal allowlist: `git` matches every git subcommand, and matching is done on the string. The contract's argv patterns with `*`/`**` are stricter and should stay.
5. **Sub-agents.** Adopt `readonly` sub-agents. Sub-agents in the Cursor population often want fewer grants than the caller (advisor, explore, the thermos reviewers). "Sub-agents inherit the caller's grants" should be "inherit at most".
6. **Credentials.** Adopt plugin `variables` (JSON Schema, `writeOnly` for secrets, enum for regional hosts) as the precedent for how `services` declares credentials and tenant hosts. Datadog's `DD_MCP_DOMAIN` enum is a clean case of "the user picks one of these hosts at install".
7. **Hooks.** Do not treat hooks as an enforcement layer: `failClosed` defaults to false, and plugins use hooks to auto-approve their own tools. If the contract ever covers hooks, require `failClosed: true` semantics for gating hooks and forbid skills from shipping hooks that approve tool calls.
8. **Classifier.** The Auto-review classifier and `autoRun` steering text are useful UX but explicitly non-binding. The contract should not rely on them.

### Gaps
- I did not read the Terminal UI `config.toml [permission]` reference, the legacy `cursor-agent` `cli-config.json` permissions, or the Cloud Agents secrets and network pages (all listed in [llms.txt](https://docs.grok.com/build/agents-window/llms.txt)).
- The full list of default sandbox network domains was truncated in my read at about 90 entries, around `ruby-lang.org`.

## Uncovered needs, and proposed grants that are unnecessary

### Takeaway
Still uncovered after the proposed grants:
- **Hooks and lifecycle automation** (stop-loops, session-start installers, prompt-injection of memory);
- **transcript and chat-history reads**;
- **remote memory services** that receive conversation content;
- **cloud or remote sub-agents** billed to the user;
- **trading and payment** at a granularity finer than "spend";
- **secrets managers** that mount `.env`.

The Cursor data gives little support for `preview` beyond canvases, `background` beyond dev servers, and `output: [dir]`. Those could be folded into existing grants.

### Cited Findings
**Uncovered needs**
- **Hooks as a skill component.** 50 of 659 marketplace plugins ship hooks. continual-learning, ralph-loop and advisor only work through `stop` hooks with `loop_limit`. revyl installs software from a `sessionStart` hook ([cursor.com/marketplace](https://cursor.com/marketplace); [cursor/plugins](https://github.com/cursor/plugins)).
- **Transcript reads.** Hook input carries `transcript_path` ([Hooks](https://docs.grok.com/build/agents-window/hooks.md)). These plugins read the user's own conversation history:
  - continual-learning;
  - cursor-team-kit `workflow-from-chats` ("Read parent transcripts and relevant subagent transcripts");
  - pstack `recall` ("from your own chat history");
  - advisor, whose subagent reads the transcript.

  See [cursor/plugins](https://github.com/cursor/plugins).
- **Remote memory.** cursor-supermemory and mem0 send prompts and turns to remote memory APIs through `beforeSubmitPrompt`, `stop` and `preCompact` hooks ([supermemory hooks.json](https://raw.githubusercontent.com/supermemoryai/cursor-supermemory/3eacdb9ef460813b6be0ef2cb3109be016c8f611/hooks/hooks.json); [cursor.com/marketplace](https://cursor.com/marketplace) data for mem0).
- **Cloud sub-agents.** orchestrate spawns "a tree of parallel cloud-agent workers" with a personal `CURSOR_API_KEY`. Cursor also has a `/in-cloud` subagent and `/autopilot` ([orchestrate SKILL.md](https://github.com/cursor/plugins/tree/main/orchestrate); [Subagents](https://docs.grok.com/build/agents-window/subagents.md)).
- **Trading and payments.**
  - kraken-cli launches `kraken-mcp -s market,paper,feedback`, with live trading as an explicit opt-in ("Paper trading by default; live trading is an explicit opt-in via expanded MCP service flags") ([kraken-cli plugin.json](https://github.com/krakenfx/kraken-cli)).
  - stripe-pay sends money with `stripe pay` and declares `allowed-tools: Bash(stripe pay *)` ([stripe/ai stripe-pay SKILL.md](https://raw.githubusercontent.com/stripe/ai/2815b93e2c54a87bd9b146df62704a0e84930929/providers/cursor/plugin/skills/stripe-pay/SKILL.md)).
  - MetaMask's skill covers `mm wallet send-transaction`, swaps, perps and `mm plugins install` ([MetaMask/agent-skills](https://github.com/MetaMask/agent-skills)).
- **Secrets managers.** The 1Password plugin creates environments, appends secrets and mounts `.env` files, which is a forbidden target in the contract ([1password-environments SKILL.md](https://raw.githubusercontent.com/1Password/cursor-plugin/619f7f320bed6b9377865e053ad1a7b4db79c33c/skills/1password-environments/SKILL.md)).
- **Agent writes its own rules file as memory.** devin.cursorrules tells the agent to keep a Lessons and Scratchpad section in `.cursorrules`. It also calls a private-LAN LLM host (`192.168.180.137`) and reads API keys from `.env` ([grapeot/devin.cursorrules](https://github.com/grapeot/devin.cursorrules)).
- **User-space write scoping.** agentic-cursorrules generates per-domain boundary files so each agent stays "inside a clearly defined slice of the tree": per-agent path scoping done by convention ([s-smits/agentic-cursorrules](https://github.com/s-smits/agentic-cursorrules)).

**Weakly supported proposed grants**
- `preview`: needed only by docs-canvas and pr-review-canvas (the harness's own canvas pane) and cursor-team-kit control-ui (a local port).
- `output: [dir]`: 8 rows, all satisfiable with `write` paths.
- background processes: 6 rows, mostly dev servers or CDP targets for UI verification.

These rows are in `cursor_skills.tsv`.

### Inferences
**Needed beyond the proposals**
1. A `services` grant whose levels are vendor-defined and declared. Kraken's `market`/`paper`/live split and Datadog's toolsets show that read/write/spend is a good default, and that "spend" needs a sandbox level (paper or test mode) below live. Spending must stay confirm-every-time.
2. A transcript-read grant, distinct from file read. It could be folded into the proposed memory/context grant as "read own session history; write AGENTS.md and the `.cursor/rules` equivalents".
3. Remote memory services are ordinary `services` plus a mandatory consent line saying that conversation content leaves the machine.
4. Hooks should stay out of the contract. A harness can map a few patterns onto grants instead:
   - "loop until done" is a harness feature with a bound;
   - "install CLI at session start" is `tools`/`requires`;
   - "gate shell commands" is harness policy.

   The contract should explicitly forbid skills from shipping hooks that approve tool calls.

**Probably unnecessary or foldable**
- `output: [dir]` folds into `write`.
- `preview` may fold into `network: localhost:<port>` plus a harness "open" action.
- `browser: user-session` had zero Cursor rows. Cursor's browser is a per-workspace isolated profile, so `isolated` suffices here.
- No row needed `git: rewrite` or `worktree`.

**Strongly supported**
- `services`, sub-agents with narrower grants, the memory/context grant, host suffixes, and `tools`/`requires`. 11 rows install software themselves, and that should move to the harness.

### Gaps
- I classified spend for SaaS connectors (supabase, vercel, railway) as "can create billable resources", based on descriptions, not on reading each MCP server's tool list.
- I did not open MetaMask's or Kraken's MCP tool schemas to check which tools carry `readOnlyHint`.
