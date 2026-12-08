# Capability needs of the most-starred Claude Code plugin repos (and top Codex/OpenCode plugins), December 2026

Method (read on 2026-12-08):

- **Ranking.** Star ranking comes from quemsah/awesome-claude-plugins, an automated index that finds repos containing `.claude-plugin` files ("Last updated: 08.12.2026 with 85689 total repositories indexed", top 100 by stars) — [quemsah/awesome-claude-plugins README](https://github.com/quemsah/awesome-claude-plugins). It was cross-checked against `gh search repos --topic claude-code-plugin --sort stars` and against `gh api` star counts. Counts differ by about 1-2% between the two (ponytail: 203,776 in the index vs 207,210 from the API), because they were read at different times.
- **Selection.** From the index's top 100 I kept the 50 repos whose plugin is more than plain skills (hooks, MCP, agents, commands or several plugins), plus the two most-starred OpenCode plugins. I dropped:
  - plain-skill repos, which the skills researchers cover: morluto/rea, andrej-karpathy-skills, anthropics/skills, ui-ux-pro-max, vercel/next.js (31-skill plugin), taste-skill, hyperframes, humanizer, marketingskills and others;
  - repos covered in depth in `top_plugins.md`: obra/superpowers (#3, 330,743 stars), mattpocock/skills (#2), chrome-devtools-mcp (#43), anthropics/claude-plugins-official (#54), wshobson/agents (#59). They are cross-referenced, not redone.
- **Reading.** Plugin roots come from each repo's `.claude-plugin/marketplace.json` (local `source` paths). Repos were shallow-cloned with sparse checkout (text files under plugin roots only) into the scratchpad, and grep-scanned by a read-only script (`scan_plugins/scan.py`, run with `python3 -I`). Hooks and MCP were read from `hooks.json`/`plugin.json`/`.mcp.json`. Nothing was installed or run.
- **TSV.** `top_starred_plugins.tsv` has 287 rows: one per plugin in 52 repos (50 Claude Code + 2 OpenCode).
  - 58 rows were filled by hand from hooks/MCP/skill text: one flagship plugin per repo, all 7 built-in Claude Code mods, both OpenCode rows and the 3 repomix plugins.
  - The other 229 rows are members of big marketplaces (ruflo 46, alirezarezvani 121, knowledge-work-plugins 22, financial-services 19, VoltAgent 10, pm-skills 8). Their columns are derived by regex; `gap_note` starts with `[auto]`. For those rows the structural columns (skills/commands/agents, hooks, MCP) are reliable. The text-derived columns (bins, network, spends) are noisy.
- **"Flagship" counts.** Counts in this file use the 49 hand-checked Claude Code plugins in 46 repos. That excludes the 7 built-in mods and the 2 OpenCode rows, which are tallied separately.

## How do star-ranked plugins differ from install-ranked ones?

### Takeaway
Install-ranked plugins (top_plugins.md) are mostly Anthropic's prompt-only plugins and vendor wrappers around remote OAuth MCP servers. Star-ranked plugins are mostly **individual developers' harness add-ons**:
- persistent memory systems;
- always-on behaviour modes;
- multi-agent orchestration frameworks;
- local daemons, proxies and local MCP servers.

They lean heavily on hooks (29 of 49 flagship plugins), local stdio MCP servers (18 of 49 vs 4 of the install top 30), background processes (17), writes outside the repo (24), and **their own LLM-provider or paid-API keys** (14 spend money). Remote vendor SaaS MCP, the main pattern by installs, appears in only 4 star-ranked flagships.

### Cited Findings
- **Ranked list** (star rank in the quemsah index, stars, plugins in the repo's marketplace, HEAD commit read on 2026-12-08). Sources: the [index](https://github.com/quemsah/awesome-claude-plugins) and each repo's `.claude-plugin/marketplace.json`.

| idx # | repo | stars | plugins | last commit |
|---|---|---|---|---|
| 4 | [affaan-m/ECC](https://github.com/affaan-m/ECC) | 315,439 | 1 | 2026-11-19 |
| 6 | [n8n-io/n8n](https://github.com/n8n-io/n8n) | 213,435 | 1 | 2026-12-08 |
| 7 | [DietrichGebert/ponytail](https://github.com/DietrichGebert/ponytail) | 203,776 | 1 | 2026-11-22 |
| 9 | [f/prompts.chat](https://github.com/f/prompts.chat) | 179,066 | 1 | 2026-12-04 |
| 10 | [Graphify-Labs/graphify](https://github.com/Graphify-Labs/graphify) | 157,946 | 1 | 2026-12-07 |
| 11 | [anthropics/claude-code](https://github.com/anthropics/claude-code) | 157,815 | 12 marketplace entries, all from claude-plugins-official, + 7 built-in "mods" | 2026-12-08 |
| 15 | [JuliusBrussee/caveman](https://github.com/JuliusBrussee/caveman) | 124,269 | 1 | 2026-12-08 |
| 16 | [addyosmani/agent-skills](https://github.com/addyosmani/agent-skills) | 121,902 | 1 | 2026-12-02 |
| 17 | [thedotmack/claude-mem](https://github.com/thedotmack/claude-mem) | 120,958 | 2 | 2026-12-08 |
| 18 | [pbakaus/impeccable](https://github.com/pbakaus/impeccable) | 120,447 | 1 | 2026-12-08 |
| 19 | [nexu-io/open-design](https://github.com/nexu-io/open-design) | 110,790 | 1 | 2026-12-08 |
| 20 | [ruvnet/RuView](https://github.com/ruvnet/RuView) | 105,919 | 2 | 2026-12-02 |
| 21 | [Egonex-AI/Understand-Anything](https://github.com/Egonex-AI/Understand-Anything) | 95,028 | 1 | 2026-12-08 |
| 23 | [storybookjs/storybook](https://github.com/storybookjs/storybook) | 91,874 | 1 | 2026-12-08 |
| 24 | [career-ops-hq/career-ops](https://github.com/career-ops-hq/career-ops) | 86,221 | 1 | 2026-12-08 |
| 25 | [ruvnet/ruflo](https://github.com/ruvnet/ruflo) | 82,793 | 49 (3 external) | 2026-12-08 |
| 27 | [headroomlabs-ai/headroom](https://github.com/headroomlabs-ai/headroom) | 81,408 | 3 | 2026-12-08 |
| 28 | [mvanhorn/last30days-skill](https://github.com/mvanhorn/last30days-skill) | 79,080 | 1 | 2026-12-07 |
| 34 | [mem0ai/mem0](https://github.com/mem0ai/mem0) | 69,909 | 1 | 2026-12-08 |
| 37 | [upstash/context7](https://github.com/upstash/context7) | 65,714 | 1 | 2026-12-08 |
| 42 | [MemPalace/mempalace](https://github.com/MemPalace/mempalace) | 60,788 | 1 | 2026-12-06 |
| 44 | [Imbad0202/academic-research-skills](https://github.com/Imbad0202/academic-research-skills) | 59,446 | 1 | 2026-12-08 |
| 45 | [alibaba/open-code-review](https://github.com/alibaba/open-code-review) | 57,935 | 1 | 2026-12-08 |
| 48 | [KeygraphHQ/shannon](https://github.com/KeygraphHQ/shannon) | 52,771 | 1 | 2026-12-02 |
| 51 | [DeusData/codebase-memory-mcp](https://github.com/DeusData/codebase-memory-mcp) | 49,714 | 1 | 2026-12-08 |
| 53 | [abhigyanpatwari/GitNexus](https://github.com/abhigyanpatwari/GitNexus) | 49,020 | 1 | 2026-12-08 |
| 55 | [ifixai-ai/iFixAi](https://github.com/ifixai-ai/iFixAi) | 47,606 | 1 | 2026-12-08 |
| 58 | [volcengine/OpenViking](https://github.com/volcengine/OpenViking) | 43,189 | 1 | 2026-12-08 |
| 61 | [anthropics/financial-services](https://github.com/anthropics/financial-services) | 41,637 | 19 | 2026-11-30 |
| 62 | [Yeachan-Heo/oh-my-claudecode](https://github.com/Yeachan-Heo/oh-my-claudecode) | 41,156 | 1 | 2026-12-02 |
| 64 | [CopilotKit/CopilotKit](https://github.com/CopilotKit/CopilotKit) | 39,108 | 1 | 2026-12-08 |
| 65 | [ahujasid/mcp-for-blender](https://github.com/ahujasid/mcp-for-blender) | 37,806 | 1 | 2026-12-08 |
| 66 | [anthropics/knowledge-work-plugins](https://github.com/anthropics/knowledge-work-plugins) | 37,500 | 123 (101 external) | 2026-12-08 |
| 69 | [openai/codex-plugin-cc](https://github.com/openai/codex-plugin-cc) | 35,610 | 1 | 2026-07-07 |
| 72 | [mksglu/context-mode](https://github.com/mksglu/context-mode) | 34,642 | 1 | 2026-12-08 |
| 73 | [AgriciDaniel/claude-seo](https://github.com/AgriciDaniel/claude-seo) | 34,020 | 2 (1 external) | 2026-12-01 |
| 74 | [garrytan/gbrain](https://github.com/garrytan/gbrain) | 33,867 | 3 | 2026-12-08 |
| 78 | [alirezarezvani/claude-skills](https://github.com/alirezarezvani/claude-skills) | 30,785 | 121 | 2026-12-03 |
| 79 | [rohitg00/agentmemory](https://github.com/rohitg00/agentmemory) | 30,702 | 1 | 2026-12-07 |
| 82 | [every-app/open-seo](https://github.com/every-app/open-seo) | 29,582 | 1 | 2026-12-04 |
| 83 | [yamadashy/repomix](https://github.com/yamadashy/repomix) | 29,568 | 3 | 2026-12-06 |
| 84 | [jarrodwatts/claude-hud](https://github.com/jarrodwatts/claude-hud) | 29,343 | 1 | 2026-12-06 |
| 85 | [gastownhall/beads](https://github.com/gastownhall/beads) | 29,266 | 1 | 2026-12-01 |
| 86 | [mlflow/mlflow](https://github.com/mlflow/mlflow) | 29,058 | 1 (npm source) | 2026-12-08 |
| 88 | [eyaltoledano/claude-task-master](https://github.com/eyaltoledano/claude-task-master) | 28,590 | 1 | 2026-04-23 (default branch) |
| 89 | [phuryn/pm-skills](https://github.com/phuryn/pm-skills) | 28,443 | 9 | 2026-11-08 |
| 90 | [OthmanAdi/planning-with-files](https://github.com/OthmanAdi/planning-with-files) | 28,307 | 1 | 2026-12-08 |
| 92 | [earthtojake/text-to-cad](https://github.com/earthtojake/text-to-cad) | 28,025 | 1 | 2026-12-08 |
| 95 | [VoltAgent/awesome-claude-code-subagents](https://github.com/VoltAgent/awesome-claude-code-subagents) | 26,882 | 10 | 2026-11-02 |
| 96 | [EveryInc/compound-engineering-plugin](https://github.com/EveryInc/compound-engineering-plugin) | 26,296 | 1 | 2026-12-08 |
| — | [code-yeongyu/oh-my-openagent](https://github.com/code-yeongyu/oh-my-openagent) (OpenCode) | 71,377 | n/a (TS plugin; now ships as the `omo` harness) | 2026-12-08 |
| — | [alvinunreal/oh-my-opencode-slim](https://github.com/alvinunreal/oh-my-opencode-slim) (OpenCode) | 10,486 | n/a | 2026-12-08 |

- **Overlap with the install ranking** is small: superpowers, mattpocock/skills, context7, chrome-devtools-mcp and claude-plugins-official. All are covered in [top_plugins.md](./top_plugins.md). Of the install top 30, only those plus wshobson/agents appear in the star top 100 — [index](https://github.com/quemsah/awesome-claude-plugins); [plugin-installs.json](https://raw.githubusercontent.com/anthropics/claude-plugins-official/refs/heads/stats/stats/plugin-installs.json)
- **Component mix** of the 49 flagship Claude Code plugins (TSV):
  - instructions only: 14;
  - instructions + hooks: 13;
  - instructions + hooks + MCP: 12;
  - instructions + MCP: 4;
  - MCP only: 5 (open-design, context7, codebase-memory, mcp-for-blender, repomix-mcp);
  - hooks only: 1 (headroom).
  - Compare the install top 30: hooks in 5 plugins, 12 bundled MCP servers (8 remote) — [top_plugins.md](./top_plugins.md)
- **Bundled MCP servers** in star flagships: 17 local only, 3 remote only (prompts.chat, context7, openseo), 1 both (CopilotKit), 28 none. The local servers are:
  - **local daemons or indexes**: claude-mem bun worker, mem0 `core/mcp_server.py`, mempalace `mempalace-mcp`, agentmemory bridge, OpenViking proxy, gbrain launcher, context-mode `server.mjs`;
  - **`npx`/`uvx`-fetched packages**: `codebase-memory-mcp@0.12.1`, `gitnexus@1.6.12`, `graphifyy==0.9.128`, `@ruvnet/rvagent` (unpinned), `repomix@latest` (unpinned), `chrome-devtools-mcp@1.10.1` (ECC);
  - **desktop apps**: Blender add-on, open-design daemon at `127.0.0.1:7456`.
  - Sources: [graphify plugin.json](https://github.com/Graphify-Labs/graphify/blob/HEAD/.claude-plugin/plugin.json), [repomix-mcp .mcp.json](https://github.com/yamadashy/repomix/blob/HEAD/.claude/plugins/repomix-mcp/.mcp.json), [codebase-memory .mcp.json](https://github.com/DeusData/codebase-memory-mcp/blob/HEAD/plugin/.mcp.json), [GitNexus .mcp.json](https://github.com/abhigyanpatwari/GitNexus/blob/HEAD/gitnexus-claude-plugin/.mcp.json), [open-design .mcp.json](https://github.com/nexu-io/open-design/blob/HEAD/plugins/open-design/.mcp.json), [mem0 .mcp.json](https://github.com/mem0ai/mem0/blob/HEAD/integrations/claude-code-plugin/.mcp.json), [RuView plugin.json](https://github.com/ruvnet/RuView/blob/HEAD/plugins/ruview/.claude-plugin/plugin.json)
- **Memory and context plugins are the largest category among star leaders**: claude-mem, mem0, mempalace, agentmemory, OpenViking, gbrain, beads, context-mode, planning-with-files, plus ECC's "instinct" learning. All of them capture data through hooks and re-inject it at SessionStart or UserPromptSubmit — hooks.json files in [claude-mem](https://github.com/thedotmack/claude-mem/blob/HEAD/plugin/hooks.json), [mem0](https://github.com/mem0ai/mem0/blob/HEAD/integrations/claude-code-plugin/hooks/hooks.json), [mempalace](https://github.com/MemPalace/mempalace/blob/HEAD/.claude-plugin/hooks/hooks.json), [agentmemory](https://github.com/rohitg00/agentmemory/blob/HEAD/plugin/hooks/hooks.json), [beads plugin.json](https://github.com/gastownhall/beads/blob/HEAD/plugins/beads/.claude-plugin/plugin.json), [planning-with-files](https://github.com/OthmanAdi/planning-with-files/blob/HEAD/hooks/hooks.json)
- **Behaviour-mode plugins** are pure instruction text delivered by hooks, not by skill invocation:
  - ponytail injects its mode at SessionStart, SubagentStart and UserPromptSubmit — [ponytail hooks](https://github.com/DietrichGebert/ponytail/blob/HEAD/hooks/claude-codex-hooks.json);
  - caveman does the same and also manages a statusLine in `settings.json` — [caveman plugin.json](https://github.com/JuliusBrussee/caveman/blob/HEAD/.claude-plugin/plugin.json), [caveman src/hooks](https://github.com/JuliusBrussee/caveman/tree/HEAD/src/hooks)
- **Own-key LLM and paid-API use is common.** It is the "services" most star flagships use, rather than vendor SaaS:
  - last30days reads keys for ScrapeCreators, xAI, OpenAI, Brave, Exa, Perplexity, Serper, BrightData, Apify and more, from `~/.config/last30days` — [last30days-skill](https://github.com/mvanhorn/last30days-skill);
  - graphify extracts with OpenAI, Gemini, Anthropic, DeepSeek or Moonshot keys — [graphify](https://github.com/Graphify-Labs/graphify);
  - claude-seo uses DataForSEO, Ahrefs, Google APIs and Firecrawl — [claude-seo](https://github.com/AgriciDaniel/claude-seo);
  - task-master uses Anthropic, OpenAI and Perplexity — [claude-task-master plugin](https://github.com/eyaltoledano/claude-task-master/tree/HEAD/packages/claude-code-plugin);
  - codex-plugin-cc relies on the user's `codex login` — [codex-plugin-cc](https://github.com/openai/codex-plugin-cc/tree/HEAD/plugins/codex).
- **anthropics/claude-code now ships 7 built-in "mods"** (agents-md, diff, easel, hipaa-default, privacy, sec-default, telemetry). Each is "a Claude Code plugin whose behaviour lives in a hooks module: one `register(on, options)` entry that hooks the engine's events" — [mods/README.md](https://github.com/anthropics/claude-code/blob/HEAD/mods/README.md)
- **The top OpenCode plugin has become its own harness.** oh-my-openagent (71k stars) installs with `curl -fsSL https://get.omo.dev/install.sh | bash` into `~/.local/bin` and says "/login covers Claude, ChatGPT, Kimi and GLM subscriptions". Its tree has about 60 hook modules under `packages/omo-opencode/src/hooks/` plus computer-use, tmux, telemetry, account and memory packages, and it also ships a Codex plugin (`packages/omo-codex/plugin`) — [oh-my-openagent README](https://github.com/code-yeongyu/oh-my-openagent), [tree](https://github.com/code-yeongyu/oh-my-openagent/tree/dev/packages/omo-opencode/src/hooks)
- **Codex.** I found no standalone Codex plugin repo with stars in this range: searches for "codex plugin marketplace" returned repos with at most 22 stars. Codex distribution happens as `.codex-plugin/plugin.json` twins inside the same repos — 27 of the 50 Claude Code repos ship one, e.g. ponytail, caveman, ECC, graphify, mem0, context7. openai/plugins (8,614 stars) is covered in top_plugins.md — [gh search results; trees via GitHub API](https://github.com/search?q=codex+plugin+marketplace&type=repositories)

### Inferences
- The install ranking measures what Anthropic's directory pushes. The star ranking measures what developers want their agent harness to *become*: memory, modes, orchestration, cheaper context. That is why so much of this population is plugin-side (hooks, daemons, MCP) rather than skill-side.
- Star-ranked plugins assume they run with the user's full identity. They store their own keys in `~/.config/<tool>` or `.env`, install CLIs into `~/.local/bin`, and run daemons on fixed localhost ports. None of that fits 0.5.0's "no user credentials in the run" rule. A hardened variant would need the harness to inject provider keys, which is the proposed `services:` grant.

### Gaps
- Star counts are from one third-party index plus `gh`. Some 2026 star totals (for example 490k for morluto/rea, which I excluded as plain skills) look unusually high, and I could not verify them independently.
- For root-level plugins (ECC, caveman, career-ops, graphify, gbrain) the plugin root is the whole repo, so grep signals include docs and other-harness adapters. Hand-checked rows rely on hooks.json, .mcp.json and skill text; the `[auto]` rows do not.
- The OpenCode rows come from the repo tree and README only; their TS code was not read.

## What are the counts for each current and proposed grant?

### Takeaway
Across 49 hand-checked flagship plugins:

| need | plugins |
|---|---|
| install or fetch software | 33 |
| write the repo | 29 |
| subagents | 25 |
| a `services`-style credentialed API | 25 |
| named CLIs (`tools: [bin]`) | 23 |
| write outside the repo | 24 |
| agent config (memory 9, settings 13) | 22 |
| skill text runs the plugin's own bundled scripts | 21 |
| localhost | 19 (≈8 skill-side) |
| background processes | 17 |
| spend money | 14 |
| `run: project-code` | 10 |
| git (read 10 / local 8 / push 4) | 22 |
| forge (read 2 / write 3) | 5 |

Only 5 of 49 fit 0.5.0 fully, 30 fit partially and 14 not at all. Proposed grants that would move the most plugins:
1. `services` (with harness-injected keys, and spend flagged);
2. running the skill's own hashed scripts;
3. subagent inheritance;
4. `tools: [bin]`;
5. a narrow memory-file grant.

`git`/`forge` matter much less here than in the install ranking.

### Cited Findings
- **Counts** from `top_starred_plugins.tsv`, 49 flagship Claude Code rows (hand-checked; columns as defined in the assignment):
  - **files_write:** repo 29; outside the repo 24 (`~/.<tool>`, plugin-data, `~/.claude/*`, `~/Documents/...`).
  - **exec:** specific-bins 23; none 16; project-code 10.
  - **network:** hosts-only 15; none 11; localhost-only 10; public-only 7; mixed public, hosts and localhost in the remainder. Localhost appears in 19 rows.
  - **services:** 25 rows name one. service_writes: 9. spends_money: 14 (graphify, claude-mem, career-ops, last30days, academic-research-skills, open-code-review, shannon, ifixai, oh-my-claudecode, codex, claude-seo, gbrain, openseo, taskmaster).
  - **installs_software:** 33. This counts `npx -y`/`uvx` MCP servers fetched at start, `npm i -g`, `pip install` and `curl | sh` installers.
  - **git:** none 27; read 10; local 8; push 4. **forge:** none 44; read 2; write 3.
  - **agent_config:** memory 9 (graphify, agent-skills, ruview, career-ops, mempalace, gitnexus, gbrain, beads, compound-engineering); settings 13 (ecc, n8n, caveman, impeccable, storybook, ruflo-core, headroom, openviking, oh-my-claudecode, context-mode, claude-seo, claude-hud, mlflow).
  - **background_process:** 17. **subagents:** 25. **fits_current_vocab:** y 5, partial 30, n 14.
- **Bundled scripts run from skill, command or agent text** (`${CLAUDE_PLUGIN_ROOT}`, `${CLAUDE_SKILL_DIR}` or `scripts/…` invocations): 21 of 49 flagships. The most are claude-seo 359 references, ECC 294, planning-with-files 203, academic-research-skills 55, RuView 53, oh-my-claudecode 38, compound-engineering 35, claude-mem 30 — scanner count over skills/, commands/ and agents/ (`scan_plugins/` in the scratchpad), e.g. [claude-hud skill allowed-tools `Bash(node "${CLAUDE_PLUGIN_ROOT}/hud.mjs" …)`](https://github.com/jarrodwatts/claude-hud)
- **Proposed grants mapped to flagship rows** (TSV plus the evidence above):
  - `services: <name>: read|write|spend`: 25 need some service.
    - Own-key LLM or paid APIs: about 14.
    - Remote vendor MCP: 4 (context7 read-only docs; prompts.chat; openseo, which is metered; CopilotKit docs).
    - Vendor CLI with its own login: codex (`codex login`), open-code-review (`ocr` config), academic-research-skills (`codex`/`gemini` CLIs).
    - Writes to third parties: ECC/OMC notifications (Slack, Telegram, Discord), mem0 and OpenViking memory push, mlflow trace upload, compound-engineering GitHub PRs.
  - `tools: [bin]`: 23 specific-bins rows. Examples: `graphify`, `bd`, `ocr`, `task-master`, `gbrain`, `cad`, `headroom`, `codex`, `yt-dlp`, `npx storybook`, `npx repomix`, `npx @keygraph/shannon@latest`.
  - `output: [dir]`: 2-3 clear cases outside the repo: last30days `~/Documents/Last30Days`, claude-seo `~/Documents/nanobanana_generated`, shannon `~/.shannon/workspaces`. Career-ops and text-to-cad write outputs inside the repo.
  - `browser: headless|session`:
    - **headless, about 7**: career-ops (Playwright job-board scraping), claude-seo (Chromium screenshots), text-to-cad (preview renders), compound-engineering (`agent-browser`, 120 mentions), agent-skills, ECC, impeccable.
    - **session**: none confirmed. Impeccable's live mode injects into the user's dev page.
  - `preview`: about 6. storybook writes `.claude/launch.json` and serves Storybook; impeccable live mode on `localhost:8400`; career-ops dashboard on `localhost:3000`; understand-anything dashboard; text-to-cad viewer; compound-engineering dev servers. superpowers' visual companion is in top_plugins.md — [storybook claude-plugin skills](https://github.com/storybookjs/storybook/tree/HEAD/code/lib/claude-plugin/skills), [impeccable plugin](https://github.com/pbakaus/impeccable/tree/HEAD/plugin)
  - `network: localhost`: 19 rows, but about 11 of those are plugin-side daemons: claude-mem worker `localhost:37777`, agentmemory `:3111`, headroom proxy `127.0.0.1:8787`, open-design daemon `:7456`, Blender socket, RuView sensing `:3000`. About 8 are skill-side dev servers or dashboards.
  - Host suffixes: needed where an API family spans subdomains (`*.googleapis.com` for claude-seo PSI, CrUX and Search Console; `api.x.ai`/`auth.x.ai`). Most host lists are short and fixed per plugin.
  - `git` read|local|push: read 10, local 8, push 4. The collapse loses nothing here.
  - `forge` read|write: 5 plugins (n8n and compound-engineering `gh pr view`; compound-engineering `gh pr create/merge/edit`; ECC; OMC).
  - Sub-agents inheriting grants: 25 of 49 (agents/ dirs or Task/Agent dispatch; academic-research-skills alone has 47 agents, compound-engineering 39, claude-seo 24). Plus `claude -p`/`codex exec` worker spawning in career-ops, compound-engineering and ECC, which is the existing `run: agents`.
  - Agent memory files grant: 9 memory-write plugins. Writes are usually a managed section in CLAUDE.md or AGENTS.md (graphify, GitNexus), or a setup step appending to `~/.claude/CLAUDE.md` (mempalace).
  - Running hashed own scripts: 21.
- **Marketplace members** (229 `[auto]` rows) are structurally simpler:
  - ruflo: 46 plugins, 3 with hooks; most wrap the same `ruflo`/`claude-flow` MCP.
  - knowledge-work-plugins: 22 local plugins, 20 with remote MCP connectors.
  - financial-services: 19, 3 with remote MCP (LSEG, S&P Global, Daloopa, Morningstar).
  - alirezarezvani: 121, 19 with hooks, 12 of them the same `UserPromptSubmit` `hooks/skill_router.py`.
  - pm-skills: instruction-only. VoltAgent: agent definitions only.
  - Sources: [ruflo marketplace.json](https://github.com/ruvnet/ruflo/blob/HEAD/.claude-plugin/marketplace.json), [knowledge-work-plugins marketplace.json](https://github.com/anthropics/knowledge-work-plugins/blob/HEAD/.claude-plugin/marketplace.json), [financial-services](https://github.com/anthropics/financial-services), [alirezarezvani/claude-skills](https://github.com/alirezarezvani/claude-skills)

### Inferences
- **`services` is the top proposed grant for this population.** But its content differs from the install ranking: mostly "call an LLM or paid data API with my key" (spend = y), rarely a vendor OAuth MCP. A `services: openai: spend` entry with a harness-injected key covers graphify, task-master, last30days and claude-seo without reading `~/.config/<tool>/.env`. A per-run budget would be a natural companion, but no plugin declares one.
- **"Run my own bundled scripts" (21) is more common than `run: project-code` (10).** Most of it is deterministic helper code shipped in the plugin. A hashed-script grant would let these plugins avoid `project-code`.
- **`tools: [bin]` mostly names the plugin's own companion CLI**, installed out of band (`bd`, `gbrain`, `cad`, `ocr`, `graphify`, `headroom`). So `tools` needs an install story: either the harness installs a pinned version at consent, or the skill refuses when the tool is missing. Otherwise 33 "installs" rows turn into ad-hoc `npm i -g`/`curl | sh` inside the run.
- **`git`/`forge` matter less here** (push 4, forge write 3). The heavy git users are orchestration frameworks (compound-engineering, OMC, ECC, gbrain), which already need everything else too.

### Gaps
- The localhost skill-side vs plugin-side split (≈8/≈11) and the browser and preview counts are judgments from skill text, not runtime observation.
- The spend column marks "uses paid keys"; whether each call costs money depends on the user's plan.
- For the 229 auto rows, `exec`, `bins`, `network` and `spends_money` are regex-derived and noisy. Rely on their hooks/MCP/skills/agents columns only.

## How common are hooks, what do they do, and does the skill vocabulary need any event concept?

### Takeaway
Hooks are the norm, not the exception, among star leaders. 27 of the 50 Claude Code repos (54%) ship shell hooks, against 5 of the install top 30. Of the 14 flagships that do not fit 0.5.0 at all, 9 are hook-centred (memory capture, context compression, proxies, orchestration modes, trace upload), 4 are MCP-only servers and 1 is a statusline installer. Hook-delivered modes (ponytail, caveman) and plan loops (planning-with-files) are among the "partial" plugins. Hooks do five things:
1. inject context at session start, compaction or each prompt;
2. capture every tool call or prompt into a memory store;
3. steer or rewrite tool calls (PreToolUse redirects to an index, a proxy or a sandbox);
4. gate Stop for loops or review;
5. bootstrap installs or daemons.

None of these is a capability a skill calls, so the previous recommendation holds: keep event hooks out of the skill vocabulary. Two narrow needs do leak into skills:
- skills that *install hooks or statusLines* into settings (impeccable, caveman, claude-hud, OMC, n8n `claude mcp add`). That is an agent-config write and should stay forbidden or go to a separate consent.
- "auto-trigger me on prompts" routers (alirezarezvani's 12 `skill_router.py` hooks, ponytail and caveman mode injection). Skill descriptions should cover this, not events.

### Cited Findings
- **Event frequency** across all 287 TSV rows (plugins / distinct repos):

| event | plugins | repos |
|---|---|---|
| SessionStart | 26 | 21 |
| UserPromptSubmit | 28 | 12 |
| PostToolUse | 16 | 14 |
| PreToolUse | 15 | 14 |
| Stop | 15 | 13 |
| SessionEnd | 14 | 10 |
| PreCompact | 9 | 9 |
| PostToolUseFailure | 7 | 7 |
| SubagentStop | 6 | 5 |
| SubagentStart | 5 | 5 |
| Setup | 1 | 1 |
| PermissionRequest | 1 | 1 |
| Notification | 1 | 1 |
| TaskCompleted | 1 | 1 |

  Repos with any shell hooks: 27 of 50 — hooks.json files listed per row in the TSV.
- **What hooks do, with examples:**
  - **Context or mode injection:**
    - ponytail (SessionStart startup|resume|clear|compact, SubagentStart, UserPromptSubmit) — [hooks](https://github.com/DietrichGebert/ponytail/blob/HEAD/hooks/claude-codex-hooks.json);
    - caveman — [plugin.json](https://github.com/JuliusBrussee/caveman/blob/HEAD/.claude-plugin/plugin.json);
    - beads `bd prime` on SessionStart/PreCompact — [plugin.json](https://github.com/gastownhall/beads/blob/HEAD/plugins/beads/.claude-plugin/plugin.json);
    - graphify SessionStart(compact) — [hooks](https://github.com/Graphify-Labs/graphify/blob/HEAD/hooks/hooks.json).
  - **Memory capture:**
    - claude-mem: 11 entries on 9 events into a bun worker — [hooks.json](https://github.com/thedotmack/claude-mem/blob/HEAD/plugin/hooks.json);
    - mem0: 9 events, including SubagentStart/Stop for its `mem0:sidekick` agent, pushing to `api.mem0.ai` — [hooks.json](https://github.com/mem0ai/mem0/blob/HEAD/integrations/claude-code-plugin/hooks/hooks.json);
    - agentmemory: 12 events — [hooks.json](https://github.com/rohitg00/agentmemory/blob/HEAD/plugin/hooks/hooks.json);
    - mempalace on Stop/SessionEnd/PreCompact — [hooks.json](https://github.com/MemPalace/mempalace/blob/HEAD/.claude-plugin/hooks/hooks.json);
    - mlflow uploads the session as a trace on Stop — [hooks.json](https://github.com/mlflow/mlflow/blob/HEAD/libs/typescript/integrations/claude-code/hooks/hooks.json).
  - **Tool steering and rewriting:**
    - graphify PreToolUse(Bash|Grep, Read|Glob) runs `graphify hook-guard`;
    - GitNexus PreToolUse(Grep|Glob|Bash);
    - context-mode PreToolUse redirects shell, read and fetch into its MCP sandbox;
    - headroom PreToolUse(Bash|PowerShell) ensures a local proxy;
    - ruflo-core PreToolUse "modify-bash" and "modify-file" — [ruflo-core hooks](https://github.com/ruvnet/ruflo/blob/HEAD/plugins/ruflo-core/hooks/hooks.json), [GitNexus hooks](https://github.com/abhigyanpatwari/GitNexus/blob/HEAD/gitnexus-claude-plugin/hooks/hooks.json), [headroom hooks](https://github.com/headroomlabs-ai/headroom/blob/HEAD/plugins/headroom-agent-hooks/hooks/hooks.json), [context-mode plugin](https://github.com/mksglu/context-mode/tree/HEAD/plugins/claude-code)
  - **Guards and quality gates:**
    - ECC: 28 entries, including config-protection, governance-capture, mcp-health-check, and format+typecheck on Stop — [ECC hooks.json](https://github.com/affaan-m/ECC/blob/HEAD/hooks/hooks.json);
    - academic-research-skills PreToolUse(Write|Edit|MultiEdit|Bash) `run_guard.sh` — [hooks](https://github.com/Imbad0202/academic-research-skills/blob/HEAD/hooks/hooks.json);
    - claude-seo gates paid DataForSEO MCP calls on PreToolUse — [hooks](https://github.com/AgriciDaniel/claude-seo/blob/HEAD/hooks/hooks.json);
    - impeccable runs its detector on PostToolUse(Edit|Write) and Stop — [hooks](https://github.com/pbakaus/impeccable/blob/HEAD/plugin/hooks/hooks.json).
  - **Loops and Stop gates:**
    - planning-with-files returns `decision: block` until the plan is complete — [hooks](https://github.com/OthmanAdi/planning-with-files/blob/HEAD/hooks/hooks.json);
    - codex-plugin-cc `stop-review-gate-hook.mjs` — [hooks](https://github.com/openai/codex-plugin-cc/blob/HEAD/plugins/codex/hooks/hooks.json);
    - OMC: 5 Stop hooks — [hooks](https://github.com/Yeachan-Heo/oh-my-claudecode/blob/HEAD/hooks/hooks.json).
  - **Bootstrap and installs:**
    - claude-mem SessionStart locates or installs bun;
    - iFixAi SessionStart sets up python;
    - career-ops SessionStart update check;
    - headroom `headroom init hook ensure`.
  - **Prompt routing:** alirezarezvani `UserPromptSubmit` `skill_router.py` in 12 plugins — [alirezarezvani/claude-skills](https://github.com/alirezarezvani/claude-skills).
- **Hooks that need Codex or other-harness twins:** context-mode, impeccable, mempalace, caveman, planning-with-files and graphify ship separate `.codex/hooks.json` or `.codex-plugin/hooks.json` files with the same events (SessionStart, PreToolUse, PostToolUse, Stop, PreCompact, UserPromptSubmit) — e.g. [context-mode .codex-plugin/hooks.json](https://github.com/mksglu/context-mode/blob/HEAD/.codex-plugin/hooks.json), [impeccable .codex/hooks.json](https://github.com/pbakaus/impeccable/blob/HEAD/.codex/hooks.json)
- **Claude Code's own mods expose a capability-shaped event surface.** sec-default hooks 45 engine events, including `fs.write`, `fs.list`, `process.run`, `process.spawn`, `env.get`, `env.set`, `vcs.diff`, `vcs.status`, `vcs.isolate`, `tool.check`, `tool.register`, `skill.prompt`, `session.identity`, `settings.read` and `telemetry.log`. A mod runs at a tier (`builtin`, `user`, organization), and sec-default/hipaa-default use that to refuse user-tier plugins' calls — [mods/README.md](https://github.com/anthropics/claude-code/blob/HEAD/mods/README.md), [sec-default hooks.json](https://github.com/anthropics/claude-code/blob/HEAD/mods/sec-default/hooks/hooks.json), [privacy hooks.json](https://github.com/anthropics/claude-code/blob/HEAD/mods/privacy/hooks/hooks.json)
- **The plugin manifest's own `userConfig`** stores hook settings in practice: ponytail's ledger and webhookUrl, mem0's API key, agentmemory's URL and secret (passed to MCP as `CLAUDE_PLUGIN_OPTION_*`), RuView, ECC and easel — [ponytail plugin.json](https://github.com/DietrichGebert/ponytail/blob/HEAD/.claude-plugin/plugin.json), [agentmemory .mcp.json](https://github.com/rohitg00/agentmemory/blob/HEAD/plugin/.mcp.json)

### Inferences
- **Keep events out of the skill vocabulary; the star population strengthens the case.** Every hook use above acts *on the agent* (injects, captures, rewrites, blocks) rather than being an action the skill asks for. Event hooks are a second extension type with their own risk: a PreToolUse hook that rewrites Bash sees every command. If hardened plugins are ever wanted, design a sibling "hardened hook" manifest:
  - event + matcher;
  - read-only vs may-modify vs may-block;
  - its own `read`/`write`/`network`/`services` grants.

  Claude Code's mod API, with tiers and `$.fs`/`$.process`/`$.vcs` interception points, is the closest prior art, and it already enforces "a user-tier plugin cannot do X" at those points.
- **One event-like need belongs in skills: "this skill should be offered when …".** Prompt-router hooks and mode injectors exist because description matching is not trusted to fire. That is a discovery and triggering problem (skill metadata), not a capability.
- **Hooks are also where installs, daemons and credentials hide.** In 6 of the 9 hook-centred "n" flagships, the plugin also starts or ensures a background process or installs software: claude-mem, ruflo-core, headroom, oh-my-claudecode, agentmemory, mlflow. So "hooks out of scope" should explicitly mean that a skill cannot *declare or install* hooks: writing `.claude/settings*.json` hooks or `statusLine` stays forbidden. A skill that tries to install one is an agent-config write, and that is already in the forbidden list.

### Gaps
- I read hook commands and file names. Except for the cited checks (mem0 `api.mem0.ai`, planning-with-files `decision: block`, codex-plugin-cc detached `codex app-server`), I did not read every hook script line by line.
- No data on how often hooks fire, what they cost, or how many users disable them.
- OpenCode in-process hooks (oh-my-openagent's ~60 modules) were counted from the tree, not read.

## Which needs remain uncovered?

### Takeaway
Even with all proposed grants, about a third of star-ranked flagships stay outside a skill vocabulary, because their core is plugin-side. That covers 14 "n" rows:
- hook-driven memory, mode and proxy plugins;
- MCP-only daemons;
- one statusline installer.

The 7 built-in Claude Code mods, which are not counted in the 49, are also outside it.

The remaining uncovered *skill-side* needs:
1. state owned by an external companion tool in `~/.<tool>` (≈10), which `$SKILL_STATE` does not cover because the CLI, MCP server and hooks share it;
2. installing or pinning companion CLIs and MCP packages (33 install, several unpinned `@latest`);
3. long-lived local daemons on fixed ports that skills talk to;
4. per-service spend limits for own-key LLM and data APIs;
5. one skill reading other agents' transcripts (`~/.claude/projects`, agentmemory and claude-mem);
6. offensive and live-target actions (shannon pentest; career-ops scraping), which need a target-scoped consent beyond `network` hosts.

### Cited Findings
- **External-tool state directories** written by skills, CLIs or hooks:
  - `~/.claude-mem` (claude-mem);
  - `~/.gbrain` (gbrain: config, `.env`, migrations);
  - `~/.beads` (beads);
  - `~/.graphify/repos` (graphify);
  - `~/.shannon/workspaces` (shannon);
  - `~/.openviking` (OpenViking);
  - `~/.agentmemory` (agentmemory: `.env`, secret);
  - `~/.config/last30days` (keys);
  - `~/.caveman` (caveman);
  - `~/.mem0` (mem0);
  - `~/.config/ponytail` (ponytail).

  Source: TSV `files_write`; examples in [claude-mem plugin](https://github.com/thedotmack/claude-mem/tree/HEAD/plugin), [gbrain](https://github.com/garrytan/gbrain), [shannon plugin](https://github.com/KeygraphHQ/shannon/tree/HEAD/plugins/shannon).
- **Unpinned or fetched-at-start code:**
  - `npx -y repomix@latest --mcp` — [repomix-mcp](https://github.com/yamadashy/repomix/blob/HEAD/.claude/plugins/repomix-mcp/.mcp.json);
  - `npx -y @ruvnet/rvagent` — [RuView](https://github.com/ruvnet/RuView/blob/HEAD/plugins/ruview/.claude-plugin/plugin.json);
  - `npx @keygraph/shannon@latest` in skill text — [shannon](https://github.com/KeygraphHQ/shannon/tree/HEAD/plugins/shannon);
  - `curl -fsSL https://texttocad.dev/install.sh` — [text-to-cad](https://github.com/earthtojake/text-to-cad);
  - beads `curl … install.sh` or `brew install beads` — [beads](https://github.com/gastownhall/beads/tree/HEAD/plugins/beads);
  - open-code-review `npm i -g @alibaba-group/open-code-review` — [commands](https://github.com/alibaba/open-code-review/tree/HEAD/plugins/open-code-review/claude-code/commands).
  - Pinned examples: `graphifyy==0.9.128`, `gitnexus@1.6.12`, `codebase-memory-mcp@0.12.1`, a vendored Blender wheel.
- **Fixed-port daemons skills depend on:**
  - claude-mem `localhost:37777`;
  - agentmemory `localhost:3111`;
  - headroom `127.0.0.1:8787` (sets `ANTHROPIC_BASE_URL`);
  - open-design `127.0.0.1:7456`;
  - shannon Temporal UI `localhost:8233`;
  - impeccable `localhost:8400`;
  - career-ops `localhost:3000`.

  Source: TSV `network`/`gap_note`, grep counts in the scratchpad scan.
- **Proxy and model rerouting:** headroom and caveman route the agent's own model traffic through a local proxy via `ANTHROPIC_BASE_URL`. OMC references `ANTHROPIC_BASE_URL` 96 times — [headroom](https://github.com/headroomlabs-ai/headroom), [caveman README](https://github.com/JuliusBrussee/caveman)
- **Transcript reads:** agentmemory reads `~/.claude/projects` (and other agents' data dirs); claude-hud reads transcripts for its HUD — TSV evidence; [agentmemory](https://github.com/rohitg00/agentmemory), [claude-hud](https://github.com/jarrodwatts/claude-hud)
- **Live-target and offensive tooling:** shannon's skill runs a dockerised agent that "executes real exploits" against a target. Its evals cover "asks-authorization-first", "production-target-refused" and "api-key-not-echoed" — [shannon evals](https://github.com/KeygraphHQ/shannon/tree/HEAD/plugins/shannon/evals), [repo description](https://github.com/KeygraphHQ/shannon)
- **Scheduling:** career-ops and gbrain reference `launchctl`/`crontab` and gbrain `systemctl` for recurring jobs — TSV bins; [career-ops](https://github.com/career-ops-hq/career-ops), [gbrain](https://github.com/garrytan/gbrain)
- **Agent-config installers:**
  - claude-hud writes `statusLine` into `~/.claude/settings.json` — [claude-hud](https://github.com/jarrodwatts/claude-hud);
  - impeccable installs its hooks into `.claude/settings(.local).json` or `~/.claude/settings.json` — [impeccable skill](https://github.com/pbakaus/impeccable/tree/HEAD/plugin/skills);
  - n8n `setup-mcps` runs `claude mcp add` — [setup-mcps SKILL.md](https://github.com/n8n-io/n8n/blob/HEAD/.claude/plugins/n8n/skills/setup-mcps/SKILL.md);
  - prompts.chat saves prompts into `.claude/skills` — [prompts.chat plugin](https://github.com/f/prompts.chat/tree/HEAD/plugins/claude/prompts.chat).
- **Skill content delegated to the project's CLI:** storybook's skills mostly run `npx storybook skills <name>`, so the actual instructions come from the project's installed Storybook version — [storybook skills](https://github.com/storybookjs/storybook/tree/HEAD/code/lib/claude-plugin/skills)

### Inferences
- **Covered by the proposed set:**
  - own-key APIs → `services: <name>: spend` with injected keys;
  - companion CLIs → `tools: [bin]`;
  - bundled scripts → hashed scripts;
  - dashboards and dev servers → `preview` / `network: localhost`;
  - managed CLAUDE.md sections → the memory-file grant;
  - parallel reviewers and agents → subagent inheritance.

  With those, roughly 20 of the 30 "partial" flagships become "y" on their skill side.
- **Still uncovered and worth a decision:**
  1. **Tool-owned state** (`~/.gbrain`, `~/.beads`, `~/.graphify`). Either a `tools:` entry implies "the harness runs this CLI with its own state dir, not readable by the agent", or the contract says such skills must move state to `$SKILL_STATE` or the repo.
  2. **Install policy for `tools`**: pinned, harness-installed, verified, never `curl | sh` in the run.
  3. **Daemons**: a skill should be able to *talk to* an already-running, user-installed local service (`network: localhost:<port>` already allows this). Starting daemons stays plugin-side.
  4. **Spend ceilings** per service.
  5. **Target-scoped actions** for security tools: a consent object naming the target and its authorisation, beyond a host grant.
  6. **Transcript and agent-data reads** should stay forbidden (they are private data).
  7. **Model-traffic rerouting** (`ANTHROPIC_BASE_URL` proxies) is a harness setting, never a skill grant.
- Settings, hooks, statusLine and MCP-config writes (13 flagships) should stay forbidden for skills. They are persistence. A harness-level "install this plugin component" consent is the right venue.

### Gaps
- I did not verify which `~/.tool` state dirs hold credentials vs caches. Several (`~/.gbrain/.env`, `~/.agentmemory/secret`, `~/.config/last30days`) clearly hold keys; others are unclear.
- The "≈20 of 30 become y" estimate is my mapping of TSV rows to proposed grants, not a validated manifest rewrite.
- I could not find usage telemetry showing which plugin components (hooks vs skills) users actually rely on in star-ranked plugins.
