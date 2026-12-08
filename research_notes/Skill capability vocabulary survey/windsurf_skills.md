# Windsurf (Codeium / Cognition → Devin Desktop) skills, rules, workflows and MCP: capability needs (December 2026)

Data: current docs from docs.devin.ai (Windsurf docs now redirect there), fetched as Markdown on 2026-12-08. Legacy Cascade docs come from Wayback snapshots of docs.windsurf.com (Feb 2026). Counts are from GitHub code search, ranked by stars (`scratchpad/scan_windsurf/collect.py` collected 1,373 repos with `.windsurf/`, `.devin/`, `.windsurfrules` or `mcp_config.json` content). `scratchpad/scan_windsurf/fetch_scan.py` fetched the Windsurf/Devin config files of 23 top repos read-only via the GitHub API into `scratchpad/scan_windsurf/files/`. 10 more repos were shallow-cloned into `scratchpad/clones/`. Per-row data: `windsurf_skills.tsv` (48 rows: 7 rules, 10 workflows, 7 skills, 7 plugins/hooks/installers, 17 MCP). About 17 were read in depth: Gemini-CLI-Web, open-code-review, talkio, deephaven, sous-chefs kitchen-fix, notion-avatar, dxos, obsidian_ink, react-native-ai, sqz, allium, kuri, spec-kit, OpenSpec, GSD, BMAD, Task Master, BrowserTools. Nothing was installed or run.

## Q1. How does Windsurf do skills, rules, workflows, memories, hooks and MCP as of December 2026?

### Takeaway
"Windsurf" no longer exists as a separate harness. On 2026-06-02 it was renamed **Devin Desktop**. On 2026-09-08 (v3.9.19) the legacy **Cascade** agent was removed, and the only agent is now **Devin Local**, which runs the Devin CLI harness. As of December 2026 the live model is the Devin CLI one:
- Agent Skills (SKILL.md) with Devin-specific `allowed-tools` / `permissions` frontmatter;
- rules with `trigger` frontmatter;
- plugins in Devin, Claude or Agent Plugins format;
- MCP in `mcp_config.json`;
- `hooks.v1.json` with Claude-style events;
- allow/ask/deny permission rules plus an optional OS sandbox.

Cascade-era workflows (`// turbo`), memories, auto-execution levels and `.windsurf/hooks.json` are legacy. Devin Local still reads `.windsurf/rules`, `.windsurf/skills`, `.windsurfrules` and `~/.codeium/...`, and migration wizards convert workflows to skills and move memories and hooks over.

### Cited Findings
**Rebrand and Cascade removal (post-Cognition changes)**
- "On June 2, 2026, Windsurf is becoming Devin Desktop … the same IDE, same editor … unified under the Devin brand". Cognition is "unifying all of our products under the Devin brand: Devin Cloud, Devin Desktop, Devin CLI, and Devin Review" — [Devin Desktop FAQ](https://docs.devin.ai/desktop/devin-desktop-faq)
- Changelog v3.9.19 (2026-09-08): "**Cascade** has been removed. Devin Local is now the only agent available in Devin Desktop" — [Devin Desktop changelog](https://docs.devin.ai/desktop/changelog)
- v3.10.23 (2026-09-10): legacy Cascade entry points removed, including "Vibe & Replace, Deploy, and workflow commands" — [changelog](https://docs.devin.ai/desktop/changelog)
- Devin Local "is our next-generation agent harness shared with Devin CLI … the primary local agent". It supports subagents (foreground or background) and OS-level sandboxing — [Devin Local](https://docs.devin.ai/desktop/devin-local/overview)
- "Devin for Terminal" (Devin CLI) was made available to all Windsurf users in late April 2026, and "Windsurf 2.0" (Devin in Windsurf, Agent Command Center) shipped on 2026-04-15 — [changelog](https://docs.devin.ai/desktop/changelog)

**Skills**
- SKILL.md with progressive disclosure. Scopes:
  - workspace: `.devin/skills/<name>/` (also `.agents/skills/` and legacy `.windsurf/skills/`);
  - global: `~/.config/devin/skills/` (also `~/.agents/skills/`);
  - plugin.

  The model invokes a skill automatically, or the user types `/skill-name` — [Devin Local customizations](https://docs.devin.ai/desktop/devin-local/customizations)
- Skill locations also include `.kiro/skills/` and `~/.codeium/<channel>/skills/` (`windsurf`, `windsurf-next`, `windsurf-insiders`). Devin also reads `.claude/skills/`, `.github/skills/` and `.codex/skills/`. "Third-party skills can execute arbitrary code, so install them at your own risk" — [Devin CLI skills](https://docs.devin.ai/cli/extensibility/skills/overview)
- **Skill frontmatter declares permissions.** Fields: `name`, `description`, `argument-hint`, `model`, `subagent`, `agent`, `allowed-tools` (auto-approved, "Does **not** restrict tool availability"), `permissions: {allow, deny, ask}` and `triggers: [user, model]`. "Skill permissions are additive to (not replacing) the session's base permissions. A skill cannot grant permissions that are denied at a higher level". Skill permissions do not apply when the skill runs as a subagent; a custom subagent profile's `allowed-tools` "is a true restriction" — [Creating Skills](https://docs.devin.ai/cli/extensibility/skills/creating-skills)
- "Skill `permissions:` frontmatter now applies to auto-approvals" (v3.4.22, 2026-07-04) — [changelog](https://docs.devin.ai/desktop/changelog)

**Rules**
- `AGENTS.md`, `AGENTS.local.md` and `AGENT.md` are always on. `.devin/rules/*.md` take `trigger:` `always_on | glob (globs:) | model_decision | manual`. `.devin/global_rules.md` and `~/.devin/rules/*.md` also exist. "The legacy `.windsurf/rules/*.md`, `.windsurf/global_rules.md`, and `.windsurfrules` files are imported by default" — [customizations](https://docs.devin.ai/desktop/devin-local/customizations)
- Legacy Cascade rules had four activation modes: Manual (@mention), Always On, Model Decision (natural-language description), Glob. Rule files were limited to 12,000 characters. Rules were discovered in `.windsurf/rules` in subdirectories and up to the git root. The `global_rules.md` was global — [archived Memories & Rules](https://web.archive.org/web/20260215/https://docs.windsurf.com/windsurf/cascade/memories)

**Memories**
- Legacy Cascade "can automatically generate and store memories if it encounters context that it believes is useful to remember". They are workspace-scoped, retrieved when "relevant", and cost no credits — [archived Memories & Rules](https://web.archive.org/web/20260215/https://docs.windsurf.com/windsurf/cascade/memories)
- Devin Local "replaces memories and workflows with rules and skills". A Cascade Migration Wizard migrates "hooks, workflows, and memories" (v3.6.22, 2026-07-29) — [FAQ](https://docs.devin.ai/desktop/devin-desktop-faq), [changelog](https://docs.devin.ai/desktop/changelog)

**Workflows**
- Markdown in `.devin/workflows/` or legacy `.windsurf/workflows/`, invoked as `/name`. "Workflows are **manual-only** — Cascade will never invoke a workflow automatically". Workflows may call other workflows. 12,000-character limit. Global ones live in `~/.codeium/windsurf/global_workflows/`; system-level ones in `/etc/devin/workflows/` etc. "Devin Local does not support them. Migrate your workflows to skills" — [Cascade (legacy)](https://docs.devin.ai/desktop/cascade)

**Hooks**
- Legacy `.windsurf/hooks.json` events: `pre_read_code`, `post_read_code`, `pre_write_code`, `post_write_code`, `pre_run_command`, `post_run_command`, `pre_mcp_tool_use`, `post_mcp_tool_use`, `pre_user_prompt`, `post_cascade_response(_with_transcript)`, `post_setup_worktree`. Pre-hooks block with exit code 2. Locations:
  - system: `/Library/Application Support/Windsurf/hooks.json`, `/etc/windsurf/hooks.json`;
  - user: `~/.codeium/windsurf/hooks.json`;
  - workspace: `.windsurf/hooks.json`

  — [archived Cascade Hooks](https://web.archive.org/web/20260215/https://docs.windsurf.com/windsurf/cascade/hooks)
- Devin Local hooks live in `.devin/hooks.v1.json` (`PreToolUse` with matcher `exec` …). "Hooks neither load nor run while a workspace is open in Restricted Mode" — [customizations](https://docs.devin.ai/desktop/devin-local/customizations)
- Plugin hooks are "best effort and fail open" — [Devin CLI plugins](https://docs.devin.ai/cli/extensibility/plugins/overview)

**Plugins**
- A plugin is a bundle of skills, `AGENTS.md`, `rules/`, `agents/`, `hooks.json` and `.mcp.json`, installed from GitHub, git or a local folder. Devin also loads `.claude-plugin/plugin.json`, Agent Plugins 1.0.0 and bare `skills/` repos. "Before installing, Devin shows what the plugin adds — the skills it provides, any required plugins … and any policy it introduces". `-y` skips it. A plugin MCP config "may set an OAuth client ID and scopes, but never a client secret". `${PLUGIN_DATA}` is a persistent per-plugin data dir — [Devin CLI plugins](https://docs.devin.ai/cli/extensibility/plugins/overview)

**MCP**
- Legacy config: `~/.codeium/windsurf/mcp_config.json`, with an in-app MCP Marketplace ("Official MCPs will show up with a blue checkmark"), a 100-tool limit, stdio/HTTP/SSE plus OAuth, and an admin whitelist by regex on command/args ("once you whitelist even a single MCP server, all non-whitelisted servers will be blocked") — [archived MCP](https://web.archive.org/web/20260215/https://docs.windsurf.com/windsurf/cascade/mcp)
- Devin Local config: `.devin/mcp_config.json` (project), `.devin/mcp_config.local.json`, `~/.config/devin/mcp_config.json`. "Available" servers come from MCP registries (enterprise-configurable, union of registries). "By default the agent prompts for approval before calling any MCP tool" — [customizations](https://docs.devin.ai/desktop/devin-local/customizations)

**Per-user paths**
- `~/.codeium/user_settings.pb`, `~/.codeium/mcp_config.json`, `~/.codeium/windsurf/global_workflows/`, `~/.codeium/windsurf/skills/`, `~/.codeium/windsurf/bin/`. Also `~/.windsurf/extensions/` → `~/.devin/extensions/`, and `~/Library/Application Support/Windsurf|Devin/`. System dirs `/etc/windsurf|devin/{rules,workflows,skills}`. Workspace: `.windsurfrules`, `.windsurf/{rules,workflows,skills,plans}`, `.devin/…`, `.codeiumignore`, `.windsurfignore`, `.devinignore` — [FAQ, local file paths](https://docs.devin.ai/desktop/devin-desktop-faq)

### Inferences
- The Windsurf-specific mechanisms the brief asks about (auto-execution levels, `// turbo`, memories, `.windsurf/hooks.json`) are now legacy inputs that the current harness imports or migrates. For alignment, the relevant Cognition model is the Devin CLI permission model (see Q4). The Windsurf file formats matter mostly as forbidden targets and as import sources.
- Devin's `permissions:` in SKILL.md is the closest existing precedent to a hardened-skill capability block in any harness surveyed. It is still a *tool-allowlist widening* mechanism ("additive", auto-approve) rather than a ceiling, except through `deny`.

### Gaps
- The legacy docs never explained the `auto_execution_mode` workflow frontmatter field (values 1, 2, 3 appear in ~1,100 GitHub files). Its meaning is inferred from the four auto-execution levels and is not confirmed.
- I found no official text for the `// turbo` / `// turbo-all` workflow annotation on docs.windsurf.com snapshots or docs.devin.ai. Its behaviour is documented only by third parties (e.g. [windsurf-pack skill](https://raw.githubusercontent.com/jeremylongshore/claude-code-plugins-plus-skills/HEAD/plugins/saas-packs/windsurf-pack/skills/windsurf-core-workflow-b/SKILL.md)) and by usage in repos. Those sources say that the deny list still applies.

## Q2. Which Windsurf skills, rules, workflows and MCP integrations are most used, and by what signal?

### Takeaway
No install counts exist anywhere:
- The in-app MCP Marketplace now draws from MCP registries.
- windsurf.com/editor/directory now redirects to the docs.
- windsurf.run is a cursor.directory clone with a featured order only.

The usable signals are GitHub code-search counts and the stars of repos carrying `.windsurf/`/`.devin/` content. Repos dedicated to Windsurf are tiny (the top "windsurf rules" repo has 239★). Windsurf content reaches the most users through cross-tool generators that emit `.windsurf/` or `.devin/` files: spec-kit 154,578★, OpenSpec 76,703★, GSD 64,068★, BMAD 56,375★, Task Master 28,608★. Large repos only ship a rules file or a few workflows.

### Cited Findings
- GitHub code search counts, 2026-12-08 (approximate; code search totals are estimates — [GitHub code search](https://github.com/search?q=path%3A.windsurf%2Fworkflows&type=code)):

  | Query | Files |
  |---|---|
  | `path:.windsurf/workflows` | 6,216 |
  | `path:.windsurf/rules` | 7,392 |
  | `.windsurf/skills/**/SKILL.md` | 8,352 |
  | `.windsurfrules` | 4,776 |
  | `mcp_config.json` | 10,688 (also used by Antigravity, so not Windsurf-only) |
  | `.devin/skills/**/SKILL.md` | 6,288 |
  | `.devin/workflows` | 1,592 |
  | `.devin/rules` | 862 |
  | `.windsurf/hooks.json` | 98 |
- Rule trigger frequency in `.windsurf/rules` (search hits): `always_on` 2,836; `glob` 2,226; `model_decision` 1,348; `manual` 1,130 — [code search](https://github.com/search?q=%22trigger%3A+model_decision%22+path%3A.windsurf%2Frules&type=code)
- Workflow auto-run markers: `"// turbo"` in 525 of 6,216 workflow files (≈8%); `// turbo-all` in 36; `auto_execution_mode` frontmatter in 1,106 (`: 3` 689, `: 1` 954 — overlapping estimates) — [code search](https://github.com/search?q=%22%2F%2F+turbo%22+path%3A.windsurf%2Fworkflows&type=code)
- Star-ranked repos with Windsurf content (from 1,373 collected):
  - tui-cs/Terminal.Gui 11,338 (.windsurfrules)
  - grapeot/devin.cursorrules 5,942
  - microsoft/apm 4,540 (mcp_config fixtures)
  - Mayandev/notion-avatar 3,232 (workflows)
  - daledesilva/obsidian_ink 1,397 (.devin/skills)
  - moinulmoin/chadnext 1,318
  - dabit3/react-native-ai 1,306 (.devin/skills + agents)
  - ojuschugh1/sqz 682 (.windsurf/hooks.json)
  - juxt/allium 554 (hooks)
  - dxos/dxos 532 (rules + workflows)

  — repo pages, e.g. [dxos/.windsurf](https://github.com/dxos/dxos/tree/main/.windsurf)
- `gh search repos "windsurf rules"` top results: iannuttall/task-magic 239★, blencorp/rules-gen 16★. "windsurfrules": stevermeister/windsurfrules-templates 27★. The #1 "windsurfrules" result (324★, "Windsurf Editor 2026 for Windows") looks like a fake-installer lure and was excluded — [GitHub search](https://github.com/search?q=windsurfrules&type=repositories&s=stars)
- spec-kit writes `.windsurf/rules/specify-rules.md`, `.devin/skills/speckit-*` and `.devin/hooks.v1.json` ([spec-kit agent-context defaults](https://github.com/github/spec-kit/blob/main/extensions/agent-context/agent-context-defaults.json), [Devin integration](https://github.com/github/spec-kit/blob/main/docs/integrations/devin.md)). OpenSpec emits `.windsurf/workflows/openspec-*` and `.devin/workflows/opsx-*`. GSD's installer has `--windsurf` and writes `~/.codeium/windsurf` ([install.js](https://github.com/gsd-build/get-shit-done/blob/main/bin/install.js)). Task Master documents `~/.codeium/windsurf/mcp_config.json` and `task-master rules add windsurf` ([README](https://github.com/eyaltoledano/claude-task-master/blob/main/README.md))
- MCP popularity signals:
  - Windsurf's own "Popular MCP Server Examples": GitHub, Slack, PostgreSQL, Filesystem, Brave Search, Memory — [archived MCP docs](https://web.archive.org/web/20260215/https://docs.windsurf.com/windsurf/cascade/mcp)
  - windsurf.run featured order: Upstash (Context7), GitHub, Resend, PostgreSQL, Supabase, Prisma, Vercel, Convex, Figma, Sentry, Neon, Tinybird, Stripe, Axiom, Slack, Browserbase, Cloudflare, E2B, … BrowserTools MCP, Firecrawl — [windsurf.run](https://windsurf.run)
- windsurf.com/editor/directory (the old curated rules directory) now redirects to docs.devin.ai/desktop/cascade. windsurf.com/mcp returns "This page does not exist" (fetched 2026-12-08).

### Inferences
- The Windsurf population is a long tail of per-repo files, not shared packages. The most-starred "items" are the projects' own `.windsurfrules`/workflows. Shared, installable Windsurf content comes almost entirely from cross-harness generators.

### Gaps
- No install or invocation telemetry exists for Windsurf/Devin Desktop MCP marketplace entries, skills or plugins. The Analytics API reports per-tool call counts for an enterprise's own users only ([Devin Local analytics](https://docs.devin.ai/desktop/devin-local/overview)).

## Q3. How does the Windsurf population differ from the others, and what are the counts per grant?

### Takeaway
Four differences from the other populations:
1. Windsurf content is dominated by **workflows and rules written by individual repos**, not by distributed skills.
2. It has an unusually high share of **author-declared auto-run** (≈8% of workflows carry `// turbo`, ~18% carry `auto_execution_mode`).
3. **Hooks and installers write agent config** (sqz, allium, spec-kit, GSD, apm).
4. The MCP side is the generic MCP top list.

Across the 48 TSV rows:
- 17 fit the current vocabulary, 21 partially, 10 not at all.
- The `n` rows are hook/config writers, Filesystem/Memory/Docker MCP, cloud-infra MCPs and Netlify deploy.

### Cited Findings
- TSV counts (n=48; own count from `windsurf_skills.tsv`):

  | Column | Counts |
  |---|---|
  | kind | rule 7, workflow 10, skill 7, plugin/hook/installer 7, mcp 17 |
  | exec | none 22, specific-bins 14, project-code 12 |
  | network | none 20, hosts 20, public 5, localhost 3 |
  | git | none 35, local 5, push 7, read 1 |
  | forge | none 41, write 5, read 2 |
  | agent_config | settings 7, memory 3 |
  | services (any) | 22 |
  | service_writes | 12 |
  | spends_money | 8 |
  | installs_software | 15 |
  | output_dir | 8 |
  | browser | 5 |
  | background_process | 14 (mostly local stdio MCP servers) |
  | subagents | 4 |
  | bundled_scripts | 6 |
  | fits_current_vocab | y 17, partial 21, n 10 |
- Author-declared auto-run on outward actions, verbatim:
  - Gemini-CLI-Web `git-workflows.md` puts `// turbo` before `git commit`, `git push -u origin HEAD` and `gh pr create`, and `run-tests-and-fix.md` puts it before `npm i` — [ssdeanx/Gemini-CLI-Web](https://github.com/ssdeanx/Gemini-CLI-Web/blob/main/.windsurf/workflows/git-workflows.md)
  - open-code-review puts `// turbo` on `git reset HEAD`, `git add` and `git commit` — [atomic-commits.md](https://github.com/spencermarx/open-code-review/blob/main/.windsurf/workflows/atomic-commits.md)
  - talkio puts it on `adb install` to a phone — [android-install.md](https://github.com/llt22/talkio/blob/main/.windsurf/workflows/android-install.md)
  - sous-chefs puts it on `chef exec kitchen test --concurrency=4`, with `auto_execution_mode: 3` — [kitchen-fix.md](https://github.com/sous-chefs/apache2/blob/main/.windsurf/workflows/kitchen-fix.md)
- Devin skill frontmatter in the wild:
  - obsidian_ink skills declare `allowed-tools: [read, exec, write, edit, mcp_call_tool]` (broad pre-approval, including undocumented names) and push branches, open PRs and write ClickUp tasks via MCP — [obsidian_ink .devin/skills](https://github.com/daledesilva/obsidian_ink/tree/main/.devin/skills)
  - react-native-ai's `lightning` skill delegates to a custom subagent with `model: swe-1.7-lightning` and `permissions.allow: [Exec(git status), Exec(git diff), Exec(git log)]` — [react-native-ai .devin](https://github.com/dabit3/react-native-ai/tree/main/.devin)
- Hook installers:
  - sqz writes `.windsurf/hooks.json` with `preToolUse` matcher `terminal` that runs an absolute-path binary on every command — [sqz](https://github.com/ojuschugh1/sqz/blob/main/.windsurf/hooks.json)
  - allium runs `node ./hooks/allium-check.mjs` on `post_write_code` — [allium](https://github.com/juxt/allium/blob/main/.windsurf/hooks.json)
  - microsoft/apm's fixtures write `$HOME/.codeium/windsurf/mcp_config.json` — [apm tests](https://github.com/microsoft/apm/tree/main/tests/fixtures)

### Inferences
- Compared with skills.sh/Claude, more items need: `git: push` + `forge: write` in plain workflows; `run: install`; and **agent-config writes** (7 of 48, versus rare elsewhere).
- Fewer items need browser or generation. Billed API use comes from MCP (Stripe, Supabase, Neon, Firecrawl, Brave) and Task Master's LLM keys, not from skills.
- Windsurf skills proper (`.windsurf/skills`, `.devin/skills`) look like Claude skills: instruction-only or project-code.

### Gaps
- `background_process` is counted per local stdio MCP server. Whether the contract treats an MCP server process as a skill background process is a definitional choice, not an observed fact.
- audio-plugin-coder's `apc-hub` "live dashboard" was not verified to start a local server.

## Q4. What is Cascade's (now Devin Local's) actual permission model, and what should we adopt? Is `// turbo` a precedent to copy or avoid?

### Takeaway
**Legacy Cascade**
- One global auto-execution dial for terminal commands only: Disabled / Allowlist Only / Auto (model judges) / Turbo (everything except deny list).
- Prefix allow/deny lists; the deny list means "ask", not "block".
- An admin-set maximum level.
- Workflows could mark steps `// turbo`.

**Devin Local (current)**
- Typed scopes: `Read(glob)`, `Write(glob)`, `Exec(prefix)`, `Fetch(url pattern|domain:)`, `BrowserTab(*)`, MCP tool/server.
- allow/ask/deny with "deny always wins".
- Levels compose org > user > project > skill/subagent; org ask/deny override even Bypass.
- Modes: Normal, Accept Edits, Smart (model-judged, with categories that always prompt), Bypass, and Autonomous (OS sandbox, which derives writable paths from Write scopes and filters network by domain).
- Skills may add `permissions:` but cannot exceed higher levels.

**What to adopt**
- deny-wins composition;
- skill grants that cannot exceed the org or user ceiling;
- sandbox paths derived from write grants;
- domain wildcards `*.` vs `**.`;
- Smart mode's "never auto-approve" categories as a floor for outward actions.

**What to avoid**
- `// turbo` and `auto_execution_mode`, which are author-declared auto-run markers that real files put on `git push` and `gh pr create`;
- `allowed-tools` as an author-side auto-approval list.

### Cited Findings
**Legacy Cascade**
- "Windsurf provides four levels of command auto-execution": Disabled; Allowlist Only; Auto ("Cascade uses its judgment … Commands deemed potentially risky will still require your approval. … only available for messages sent with premium models"); Turbo ("All commands are auto-executed immediately, except those in your deny list"). Admins can set a maximum level. Team allow/deny lists merge with the user's. "The denylist takes precedence over the allowlist … it will require approval". Allow list example: "if you add git, then Cascade will always accept git add -A". Settings `windsurf.cascadeCommandsAllowList` / `windsurf.cascadeCommandsDenyList` — [archived Terminal](https://web.archive.org/web/20260215025827/https://docs.windsurf.com/windsurf/terminal)
- Legacy enterprise controls "Restrict Tool Calls to Workspace" and "Global tool calling disabled" are not available in Devin Local. Auto Run Terminal Commands and terminal allow/deny lists "will still be enforced as a fallback" — [Devin Local enterprise controls](https://docs.devin.ai/desktop/devin-local/overview)

**Devin Local**
- Rules:
  - "Deny rules block actions entirely (highest priority)", "Ask rules always prompt", "Allow rules auto-approve". Scopes cover file reads, file writes, command execution, HTTP fetches, in-app browser tabs (`BrowserTab(*)`) and MCP tools, at project, user or organization level.
  - "an approval you grant for the session applies to every later request in that session, so the root agent and its subagents don't re-prompt"

  — [Devin Local Permissions](https://docs.devin.ai/desktop/devin-local/permissions)
- Syntax and precedence:
  - `Exec(git)` matches "git status" but "NOT gitk"; `Fetch(domain:npmjs.org)`; WHATWG URL patterns.
  - "A deny rule always wins. An allow rule never overrides a matching deny". A specific allow can carve out an exception from a broader ask "only within the same configuration level".
  - Approvals can be scoped Once / Session / Project / Always.

  — [Devin CLI permissions](https://docs.devin.ai/cli/reference/permissions)
- Smart mode never auto-approves "Package installs", "Mutating `git` operations", "`rm`, `sudo`", "`kubectl delete` and destructive cloud-CLI operations", or "Anything that reads or writes dotenv files, key material, Git config, or the agent's own configuration". "Smart, Bypass, and Autonomous modes do **not** override organization-level permissions" — [Devin CLI permissions](https://docs.devin.ai/cli/reference/permissions)
- Sandbox:
  - "Writable paths are derived from granted `Write(...)` permission scopes plus the workspace directory". `Read(...)` deny rules hide paths "from sandboxed commands entirely".
  - Network filtering uses `allowed_domains`/`denied_domains` with `*.example.com` (subdomains, not apex) vs `**.example.com` (apex and subdomains), and `network_mode: limited` (GET/HEAD/OPTIONS only). It is labelled "currently unstable".
  - `sandbox.excluded` lets specific `Exec(...)` commands run outside the sandbox (e.g. git needing credentials).

  — [Devin CLI sandbox](https://docs.devin.ai/cli/sandbox)
- In Autonomous mode, "Direct file edits via the `edit` and `write` tools still prompt", because those tools "run inside the CLI process rather than inside the sandbox" — [Devin CLI permissions](https://docs.devin.ai/cli/reference/permissions)
- Edit tools "now refuse to write through a symlink". Permission layers (enterprise, mode, user, project, subagent) "compose predictably — an explicit `deny:` always wins … denials say which layer denied them" (v3.7.16, 2026-08-10) — [changelog](https://docs.devin.ai/desktop/changelog)
- In-app browser:
  - persistent cookies ("Sites you sign in to stay signed in");
  - the agent can "click, scroll, type … run JavaScript", gated by `BrowserTab(*)`;
  - enterprise default "Only these sites" with "Devin Previews and localhost" selected;
  - URLs with embedded credentials are blocked.

  — [In-app browser](https://docs.devin.ai/desktop/browser)

**`// turbo` precedent**
- `// turbo` also appears in Google Antigravity's `.agent/workflows/` (for example Prof-Harita/terminaI `.agent/workflows/9-ship.md`), so the annotation spread with the Windsurf-derived workflow format — [GitHub code search](https://github.com/search?q=%22%2F%2F+turbo%22&type=code)

### Inferences
- **`// turbo` is a precedent to avoid.**
  - It lets the *author* lower the confirmation level, per step, inside prose that the model interprets. The harness cannot reliably bind the marker to a concrete argv.
  - In practice it is attached to `git push`, `gh pr create`, `git reset`, `npm i` and device installs.
  - The contract already says outward actions are confirmed "every time; skills cannot turn this off". `// turbo` is the counter-example that justifies that rule.
  - If the contract wants a "don't nag me" affordance, it should be *user-side*: a session or always approval scoped to a grant, as in Devin's Once/Session/Project/Always. It should apply only to non-outward actions that are already granted. Devin's `allowed-tools` has the same flaw in milder form: it auto-approves broad tool names (`exec`, `write`, `mcp_call_tool`), as seen in obsidian_ink.
- **Worth aligning with:**
  1. typed scopes keyed to abstract actions — Devin's `Read/Write/Exec/Fetch/BrowserTab/MCP` map almost 1:1 to the contract's read/edit/exec/fetch/browser/MCP call;
  2. deny-wins, layered composition, where a skill can never exceed org or user policy;
  3. sandbox writable roots derived from `write` grants, and read-denies that hide paths;
  4. `*.` vs `**.` host wildcard semantics, if the contract adds host suffixes;
  5. a non-overridable "always confirm" category list (installs, mutating git, destructive cloud CLIs, credential files, agent config), in line with the contract's outward list;
  6. `network_mode: limited` (read-only HTTP methods) as a possible `network` qualifier;
  7. a per-subagent narrowing profile (react-native-ai), supporting "sub-agents inherit — at most — the caller's grants".
- Rule activation modes (always / glob / model_decision / manual) describe *when instructions load*, not *what they may do*. They need no capability vocabulary. They map to `triggers`/description, which SKILL.md already has.

### Gaps
- Devin's docs do not say whether `allowed-tools`/`permissions` in a third-party skill are shown to the user at install or invocation. Plugin install shows skills and policy, not permission frontmatter.

## Q5. Which needs remain uncovered, and which proposed grants are unnecessary?

### Takeaway
**Uncovered by 0.5.0 + proposals:**
1. installing agent hooks or writing agent config (7 rows), which should be refused, not granted;
2. container runtime / Docker socket;
3. physical devices and simulators (adb, simctl);
4. database connections with credentials on non-443 or private hosts;
5. host-filesystem and memory MCP servers that run outside the run and bypass path grants.

**Proposed grants confirmed by Windsurf data:**
- `services: name: read|write|spend`: 22 rows; spend is needed for Stripe, Supabase, Neon, Firecrawl, Brave and Task Master LLM keys;
- `tools/requires: [bins]`: 14 rows;
- `output: [dir]`: 8;
- `browser: isolated|private-profile|user-session`: all three appear (Playwright; Devin in-app browser; BrowserTools on the real Chrome);
- `network: localhost`: 3;
- running the skill's own hashed scripts: 6;
- sub-agents inheriting grants: 4;
- background processes.

**Weak or unnecessary in this population:**
- a provider-side image-generation action (0 rows);
- `git` finer than read|local|push (no workflow needed rewrite or worktree beyond `git reset HEAD`).

### Cited Findings
- Docker/VM provisioning via `chef exec kitchen test` — [sous-chefs kitchen-fix.md](https://github.com/sous-chefs/apache2/blob/main/.windsurf/workflows/kitchen-fix.md); Docker MCP gateway — [docker/mcp-gateway](https://github.com/docker/mcp-gateway)
- Device control: kuri skills drive Android over the adb wire protocol and iOS Simulators (boot/shutdown, launch apps, screenshots) — [justrach/kuri .devin/skills](https://github.com/justrach/kuri/tree/main/.devin/skills); talkio's `adb install` — [talkio](https://github.com/llt22/talkio/blob/main/.windsurf/workflows/android-install.md)
- PostgreSQL MCP "provides read-only access … Ensure your connection string uses appropriate credentials". The Filesystem MCP is given directory arguments. The Memory MCP "stores data locally and persists across sessions" — [archived MCP docs](https://web.archive.org/web/20260215/https://docs.windsurf.com/windsurf/cascade/mcp)
- BrowserTools MCP reads "console output, network activity, screenshots and Lighthouse audits from **your real Chrome session** — the one already logged into your app", through a Chrome extension and a local server — [AgentDeskAI/browser-tools-mcp](https://github.com/AgentDeskAI/browser-tools-mcp)
- Task Master needs `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `PERPLEXITY_API_KEY` etc. — [README](https://github.com/eyaltoledano/claude-task-master/blob/main/README.md)
- Built-in Netlify App Deploys ("Deploy web applications directly from Windsurf to Netlify with public URLs") was removed in v3.10.23 — [docs llms index (legacy)](https://docs.windsurf.com/llms.txt), [changelog](https://docs.devin.ai/desktop/changelog)

### Inferences
- **Add:**
  - a `containers` (or `services: docker`) decision. Docker socket access is host-root-equivalent, so the honest answer may be "refuse" plus a pointer to `run: project-code` inside a harness-provided container;
  - a `devices` grant (simulator vs physical) or an explicit refusal;
  - for databases, `services: <db>: read|write` with a harness-held DSN covers it, so no raw `network` to private addresses.
- **Clarify for MCP:** the contract's `mcp: server/tool` must say that a server whose tools read or write local files or a persistent store (Filesystem, Memory) is mapped to read/edit actions under the path grants and forbidden targets, or is refused. Otherwise it is a bypass.
- **Hooks:** no skill should be able to grant "install a hook". Hook-shipping plugins (sqz, allium, spec-kit events, GSD) are harness configuration, outside the skill contract.
- `// turbo` and `auto_execution_mode` argue *against* any author-side auto-approval field in the manifest.
- `preview` overlaps with `browser: isolated` + `network: localhost:<port>`. The Devin in-app browser treats "Devin Previews" and "localhost" as site categories inside one browser policy, which suggests folding `preview` into `browser` rather than keeping a separate grant.

### Gaps
- Too few Windsurf items use image generation or other billed generation to judge that grant; its evidence must come from other tracks.

## Q6. Which Windsurf/Devin config paths must be added to the contract's forbidden-target list?

### Takeaway
`.windsurf*` already covers `.windsurf/`, `.windsurfrules` and `.windsurfignore`. Missing:
- `.codeium` (user settings, `mcp_config.json`, global workflows, skills, hooks, `bin/`, and project-level `.codeium/skills`);
- `.codeiumignore`;
- `.devin` (rules, skills, workflows, `hooks.v1.json`, `mcp_config.json`, `config.json`, `config.local.json`, plans; `~/.devin/extensions`, `~/.devin/plans`);
- `.devinignore`;
- `AGENTS.local.md`;
- `~/.config/devin` (user config, skills, `mcp_config.json`);
- `~/Library/Application Support/Devin|Windsurf` (already covered by the `Library/Application Support` rule), `~/.config/Devin`, `~/.config/Windsurf`, `%APPDATA%\devin`;
- `.kiro`, `.zed/settings.json`, `.github/skills`, `~/.copilot`, `.cursor/mcp.json` (covered by `.cursor`), because Devin imports them;
- system dirs `/etc/windsurf`, `/etc/devin`, `/Library/Application Support/Windsurf|Devin`, `C:\ProgramData\Windsurf|Devin` (outside `$USER_HOME` and normally not writable).

### Cited Findings
- User config paths `~/.codeium/user_settings.pb`, `~/.codeium/mcp_config.json`, `~/.codeium/windsurf/global_workflows/`, `~/.codeium/windsurf/skills/`, `~/.codeium/windsurf/bin/`. Extensions `~/.windsurf/extensions/` → `~/.devin/extensions/`. IDE data `~/Library/Application Support/Windsurf/` → `Devin/`, `~/.config/Windsurf/` → `~/.config/Devin/`. Workspace `.devin/{rules,workflows,skills,plans}`, `.devinignore` (`.codeiumignore`/`.windsurfignore` still read). System `/etc/devin/`, `/etc/windsurf/` — [FAQ, local file paths](https://docs.devin.ai/desktop/devin-desktop-faq)
- Hooks: `~/.codeium/windsurf/hooks.json`, `~/.codeium/hooks.json` (JetBrains), `.windsurf/hooks.json`, system `hooks.json` — [archived Cascade Hooks](https://web.archive.org/web/20260215/https://docs.windsurf.com/windsurf/cascade/hooks). Devin: `.devin/hooks.v1.json` — [customizations](https://docs.devin.ai/desktop/devin-local/customizations)
- Devin config: `.devin/config.json`, `~/.config/devin/config.json`, `.devin/config.local.json` (permissions live here); `%APPDATA%\devin\config.json` on Windows — [Devin CLI permissions](https://docs.devin.ai/cli/reference/permissions)
- MCP: `.devin/mcp_config.json`, `.devin/mcp_config.local.json`, `~/.config/devin/mcp_config.json` — [customizations](https://docs.devin.ai/desktop/devin-local/customizations)
- Configuration import:
  - Windsurf: `.windsurf/skills/`, `.codeium/skills/` (project) and `~/.codeium/<channel>/mcp_config.json`;
  - Cursor: `.cursor/mcp.json`;
  - Claude: `.mcp.json`, `.claude/settings*.json`, `~/.claude.json`, `~/.claude/mcp_servers.json`;
  - Copilot: `.github/skills`, `~/.copilot/skills`;
  - Codex: `.codex/skills`;
  - Kiro: `.kiro/skills`;
  - OpenCode: `opencode.json`, `~/.config/opencode/opencode.json`;
  - Zed: `.zed/settings.json`, `~/.config/zed/settings.json`

  — [Configuration Import](https://docs.devin.ai/cli/reference/configuration/read-config-from)
- Rules: `AGENTS.local.md` ("personal rules you keep out of version control"), `.devin/global_rules.md`, `~/.devin/rules/*.md` — [customizations](https://docs.devin.ai/desktop/devin-local/customizations)
- Plans live in `~/.devin/plans/` and are @-mentionable, so they are loaded as context — [Devin Local modes](https://docs.devin.ai/desktop/devin-local/modes)
- `${PLUGIN_DATA}` is a persistent per-plugin data directory — [Devin CLI plugins](https://docs.devin.ai/cli/extensibility/plugins/overview)

### Inferences
- Proposed additions to the Agent-configuration row:
  - `.codeium`, `.codeiumignore`, `.devin`, `.devinignore`, `.kiro`, `.zed/settings.json`, `.github/skills`, `.github/hooks`, `AGENTS.local.md`;
  - for `$USER_HOME`: `.config/devin`, `.config/Devin`, `.config/Windsurf`, `.copilot`, `.config/opencode`, `.config/zed`.
- `.claude.json` and `.mcp.json` are already listed.
- Because Devin imports *other* harnesses' config, every harness's MCP/skills/hooks file is effectively a Devin config file. The list should treat "any file a supported harness imports as rules, skills, hooks, MCP or permissions" as agent configuration, and the conformance suite should carry the import table.
- Ignore files (`.codeiumignore`, `.devinignore`, `.windsurfignore`) control what the harness indexes. A skill that edits them can hide or expose files to future sessions, so they belong in the list.
- `AGENTS.md` itself is project content that skills legitimately edit. It is also an always-on rule loaded by Devin, Codex and others. Writes to it should go to review (as all `write` does), not be forbidden. `AGENTS.local.md` is the user's private file and should be hidden.

### Gaps
- Antigravity (Windsurf-derived) also uses `mcp_config.json` and `.agent/workflows`. Its paths are outside this track and were not verified here.
