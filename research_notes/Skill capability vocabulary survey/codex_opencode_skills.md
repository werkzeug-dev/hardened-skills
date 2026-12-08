# Capability needs of the most-used Codex and OpenCode skills (December 2026)

Scope: 83 skills, one TSV row each, in `codex_opencode_skills.tsv` (61 Codex, 22 OpenCode). About 30 were deep-read: all 7 Codex bundled skills, plugin-creator, gh-address-comments, gh-fix-ci, yeet, playwright, playwright-interactive, screenshot, vercel/netlify/cloudflare/render-deploy, linear, sentry, speech, transcribe, cli-creator, migrate-to-codex, hatch-pet, the OpenCode built-ins (opencode, report, browser, opencode-api) and the oh-my-opencode git, github, browser, init-deep, ulw-execute and review-work skills. I scanned the rest with a heuristic Python scanner run with `python3 -I`. The scanner is in `/private/tmp/claude-501/s/638271843482/scratchpad/scan_codex/` (`scan.py`; its raw outputs are `oa.tsv`, `cx.tsv`, `pl.tsv`, `omo.tsv`, `tp.tsv`, `ocb.tsv`; the row source is `rows.py`). It also scanned all **540 skills in the 62-plugin Codex directory** (openai/plugins) for aggregate counts. The TSV rows for openai/plugins are skill-level and do not repeat the plugin-level material in `top_plugins.md`.

Usage signals and their sources:
- **Codex bundled:** compiled into the Codex binary. @openai/codex had ~117M npm downloads in the last month ([npm API](https://api.npmjs.org/downloads/point/last-month/@openai/codex)); openai/codex has 137.7k stars.
- **openai/skills curated/system:** the curated status itself; the repo has 29.4k stars.
- **openai/plugins:** directory listing; 8.6k stars.
- **Third-party Codex repos:** GitHub stars (gh search for "codex skills" and topic:codex-skills).
- **OpenCode built-ins:** shipped with opencode-ai, ~15.2M npm downloads/month ([npm API](https://api.npmjs.org/downloads/point/last-month/opencode-ai)).
- **oh-my-opencode:** ~252k + ~192k npm downloads/month (oh-my-opencode plus its new name oh-my-openagent); code-yeongyu/oh-my-openagent has 71.4k stars ([npm API](https://api.npmjs.org/downloads/point/last-month/oh-my-opencode), [npm API](https://api.npmjs.org/downloads/point/last-month/oh-my-openagent)).
- **Other OpenCode packs:** stars, plus npm where one exists.

Skills that other notes already cover (superpowers, Matt Pocock, vercel-labs, etc., including the Codex-directory superpowers port) are not repeated.

## How do Codex and OpenCode skills differ from the Claude-centric population?

### Takeaway
The skill *content* is largely the same. The differences come from the harness:
- Codex skills are written against a sandbox-plus-approval model. They tell the agent to "rerun with escalated permissions" when the sandbox blocks network or the screen, and they lean on harness-native tools that have no counterpart in our abstract actions: built-in `image_gen`, `view_image`, `js_repl`, `request_user_input`, `codex_settings__*`, the goal tool and the in-app Browser.
- OpenCode skills are thinner. OpenCode itself is now Claude- and agentskills-compatible, so most "OpenCode skills" are Claude skills. The biggest pack, oh-my-opencode, is multi-harness and ships explicit Codex translation tables for subagent tools.
- Both ecosystems are heavier than the Claude top lists on paid generation (image, speech, video), vendor deploy CLIs, harness self-configuration and subagent orchestration.

### Cited Findings
- **The canonical Codex catalogue is deprecated.** openai/skills now opens with: "This repository is deprecated. For current Codex skill and plugin examples, use the OpenAI Plugins repository". The last commit is Jun 24, 2026. The `.experimental` folder that README and skill-installer still mention no longer exists at HEAD (the tree has only `.curated` with 39 skills and `.system` with 5) — [openai/skills README](https://github.com/openai/skills/blob/main/README.md)
- **Codex bundles 7 system skills** in its source: review-agent, create-statusline, match-settings-to-the-task, skill-creator, skill-installer, openai-docs and imagegen. The settings skill "is offered only when its tools are enabled" — [codex-rs/skills/src/assets/samples](https://github.com/openai/codex/tree/main/codex-rs/skills/src/assets/samples), [codex-rs/skills/src/lib.rs](https://github.com/openai/codex/blob/main/codex-rs/skills/src/lib.rs)
- **Sandbox-escalation language is common in Codex skill text.** In openai/skills plus the bundled samples, 22 files mention escalation (a few are unrelated, such as 'escalate to user') and 5 use the literal `sandbox_permissions=require_escalated` (netlify-, cloudflare-, render- and vercel-deploy). Examples:
  - netlify-deploy: "When sandboxing blocks the deployment network calls, rerun with `sandbox_permissions=require_escalated`." — [netlify-deploy](https://github.com/openai/skills/blob/main/skills/.curated/netlify-deploy/SKILL.md)
  - skill-installer: "All of these scripts use network, so when running in the sandbox, request escalation when running them." — [skill-installer](https://github.com/openai/codex/blob/main/codex-rs/skills/src/assets/samples/skill-installer/SKILL.md)
  - openai-docs (.system copy): "If it fails due to permissions/sandboxing, immediately retry the same command with escalated permissions and include a 1-sentence justification for approval." — [openai-docs](https://github.com/openai/skills/blob/main/skills/.system/openai-docs/SKILL.md)
  - gh-address-comments: "Run all `gh` commands with elevated network access." — [gh-address-comments](https://github.com/openai/skills/blob/main/skills/.curated/gh-address-comments/SKILL.md)
  - Across the 540 openai/plugins skills, 36 SKILL.md files mention escalation (scanner count over all files: 116 skills), and 29 use `request_user_input`.
- **Some skills tell the user to weaken the sandbox.**
  - playwright-interactive: "run this workflow with sandboxing disabled: start Codex with `--sandbox danger-full-access`", and it requires enabling `js_repl` in `~/.codex/config.toml` — [playwright-interactive](https://github.com/openai/skills/blob/main/skills/.curated/playwright-interactive/SKILL.md)
  - speech: the network note suggests `sandbox_mode = "workspace-write"` with network access, or `codex --sandbox workspace-write --ask-for-approval never` — [speech/references/codex-network.md](https://github.com/openai/skills/blob/main/skills/.curated/speech/references/codex-network.md)
  - boltz (plugin): "request the host sandbox bypass/escalation needed for user-wide CLI install, browser login, credential storage", and for auth "do not ask permission first" — [boltz-protein-design](https://github.com/openai/plugins/blob/main/plugins/boltz-api-cli/skills/boltz-protein-design/SKILL.md)
- **Codex skills depend on harness-native tools:**
  - imagegen defaults to "built-in `image_gen` tool", saves "under `$CODEX_HOME/*` by default", uses built-in `view_image` to load local images, and keeps a CLI fallback that "Requires `OPENAI_API_KEY`" — [imagegen](https://github.com/openai/codex/blob/main/codex-rs/skills/src/assets/samples/imagegen/SKILL.md)
  - match-settings-to-the-task calls `tools.codex_settings__update(changes)` from code mode — [match-settings-to-the-task](https://github.com/openai/codex/blob/main/codex-rs/skills/src/assets/samples/match-settings-to-the-task/SKILL.md)
  - frontend-app-builder: "Verify in the Browser plugin / built-in browser first. Use Playwright Chromium only when Browser/IAB is unavailable", and it requires `view_image` comparison — [frontend-app-builder](https://github.com/openai/plugins/blob/main/plugins/build-web-apps/skills/frontend-app-builder/SKILL.md)
- **Codex skills rarely name the edit or search tools.** `apply_patch` appears in 0 files of openai/skills and in 1 openai/plugins SKILL.md; `web_search` in 0 and 0 (scanner grep). Third-party Codex skills do name `apply_patch` and `spawn_agent`, for example Dimillian's review-swarm and bug-hunt-swarm — [Dimillian/Skills](https://github.com/Dimillian/Skills)
- **Codex curated skills use a repo-relative output convention:** "Write final artifacts under `output/pdf/` ... Use `tmp/pdfs/` for intermediate files". 7 of 44 skills use it: pdf, speech, transcribe, jupyter-notebook, playwright, imagegen, screenshot — [pdf](https://github.com/openai/skills/blob/main/skills/.curated/pdf/SKILL.md), [playwright](https://github.com/openai/skills/blob/main/skills/.curated/playwright/SKILL.md)
- **Codex skills hard-code their install path.** Several resolve their own scripts as `$CODEX_HOME/skills/<name>/scripts/...` (transcribe, jupyter-notebook, hatch-pet) — [transcribe](https://github.com/openai/skills/blob/main/skills/.curated/transcribe/SKILL.md)
- **OpenCode loads Claude and agentskills skills directly.** It searches `~/.config/opencode/skills`, `~/.claude/skills`, `~/.agents/skills`, and project `.opencode/skills`, `.claude/skills`, `.agents/skills`. It also loads HTTP catalogs (`index.json`) and skills served by MCP servers. "V2 accepts portability fields such as `license` and `compatibility` but does not interpret them" — [OpenCode docs: Skills](https://github.com/anomalyco/opencode/blob/dev/services/site/src/docs/content/skills.mdx), [mcp-skill.ts](https://github.com/anomalyco/opencode/blob/dev/packages/core/src/plugin/mcp-skill.ts)
- **OpenCode built-in skills:**
  - `opencode` (docs index; "fetch the linked page at https://opencode.ai/docs/" before answering or editing config)
  - `opencode-api` (`fetch("opencode:///api/...")` reaches the harness's own server "already signed in")
  - `report` (files GitHub issues with `gh issue create` against `anomalyco/opencode`)
  - `browser` (desktop-only, code-mode `tools.browser.*`; `tabs.open({ path })` "shows a workspace file to the user")
  - Sources: [opencode.md](https://github.com/anomalyco/opencode/blob/dev/packages/core/src/plugin/skill/opencode.md), [opencode-api.md](https://github.com/anomalyco/opencode/blob/dev/packages/core/src/plugin/skill/opencode-api.md), [report.md](https://github.com/anomalyco/opencode/blob/dev/packages/core/src/plugin/skill/report.md), [plugin-browser/skill.ts](https://github.com/anomalyco/opencode/blob/dev/packages/plugin-browser/src/skill.ts)
- **oh-my-opencode skills are written for several harnesses.** review-work and ulw-execute carry a table that maps OpenCode `task(...)` / `call_omo_agent(...)` / `background_output(...)` to Codex `multi_agent_v1.spawn_agent` / `wait_agent`. Several also ship `agents/openai.yaml`. ulw-execute: "EVERY unit of implementation, test, QA, and review work MUST be delegated to a spawned subagent." — [review-work](https://github.com/code-yeongyu/oh-my-openagent/blob/main/packages/shared-skills/skills/review-work/SKILL.md), [ulw-execute](https://github.com/code-yeongyu/oh-my-openagent/blob/main/packages/shared-skills/skills/ulw-execute/SKILL.md)
- **Most star-ranked "Codex skill" repos are content generators.** Examples: illustrations (13.5k), social cards (8.5k), zine posters (7.6k), LinkedIn writing (6.5k), explainer videos (4.0k), PPT conversion (3.7k), presenter videos (3.1k). Several rely on Codex's built-in `image_gen` — [gh search results, Dec 8 2026](https://github.com/search?q=codex+skills&type=repositories&s=stars)
- **The OpenCode-specific skill ecosystem is small.** The top "opencode skills" repos have 492 stars or fewer, against 71.4k for oh-my-openagent. opencode-skills-collection (a downloader plugin) has ~18.9k npm downloads/month, opencode-skill-creator ~4.3k and opencode-skills ~0.3k — [npm API](https://api.npmjs.org/downloads/point/last-month/opencode-skills-collection), [npm API](https://api.npmjs.org/downloads/point/last-month/opencode-skill-creator)

### Inferences
- **"Escalate when the sandbox blocks you" is the Codex idiom for an undeclared capability.** Each escalation instruction marks a grant the skill never declared: network to a vendor, screen capture, user-wide install, the user's CLI login. A hardened contract replaces those runtime escalations with declared grants. Escalation text should be a lint signal: a skill that says "escalate" without a matching grant is under-declared.
- **The abstract-action table lacks the provider-side generation tools Codex skills rely on.** Codex `image_gen` and OpenCode `generate_image` run outside the sandbox like `web_search`, are billed, and drop files into harness state. Per the 0.5.0 rule "A tool that runs outside the sandbox and fits none of these actions needs a new `web` value", they are currently denied. imagegen, hatch-pet, frontend-app-builder, ian-xiaohei-illustrations and image-to-editable-ppt (5 rows, 6 with the paid image-service API) all fail on this alone.
- **The two harnesses refer to tools differently.**
  - Claude skills name tools (`Bash(gh pr view:*)`, `WebFetch`).
  - Codex curated skills name almost no tools: they describe shell commands and rely on the sandbox and approvals.
  - Codex third-party and oh-my-opencode skills name *harness* tools (`spawn_agent`, `apply_patch`, `js_repl`, `tools.browser.*`).
  - OpenCode skills increasingly assume code mode (`tools.<ns>.*` inside an `execute` cell). The 0.5.0 contract already says code mode hides inner calls and must be turned off or checked call by call. Several top OpenCode skills (built-in browser, oh-my-opencode browser and github) would then not work.

### Gaps
- No public install counts exist for openai/skills curated skills or individual Codex directory plugins. "Curated" is a status, not a usage count.
- I did not verify which oh-my-opencode skills are enabled by default in a fresh install. The TSV treats shared-skills plus builtin-skills as shipped.
- Stars for third-party repos are as of Dec 8, 2026, from gh search. Some top "codex skills" results (taishi-i/awesome-ChatGPT-repositories) are not skills and were skipped.

## What are the counts for each current and proposed grant?

### Takeaway
Across the 83 rows, only 23 fit 0.5.0 as written, 31 fit partially and 29 do not.

The proposed grants that would move the most rows:
- `tools: [bin]` (45 rows need specific binaries)
- `services` (42 rows touch a named external service; 21 write to it, 13 spend money)
- install (33)
- `browser` (19)
- `output: [dir]` (16)
- `network: localhost` (10)
- in-session `subagents` (12)
- running bundled scripts (38)

git and forge are rare in this population (git 13 rows, forge 9).

### Cited Findings
All counts are from `codex_opencode_skills.tsv` (my classification; sources per row in `source`). Codex has 61 rows, OpenCode 22.

- **category:**
  - coding-workflow 21
  - api-client 12
  - agent-config 11
  - doc-generation 10
  - browser 9
  - instruction-only 7
  - infra-cloud 5
  - cli-wrapper 5
  - other 3
- **exec:** specific-bins 45 (Codex 32, OpenCode 13), none 21, project-code 17.
- **network:** none 33, hosts 29, public 11, localhost 10.
- **services:**
  - Named service in 42 rows (Codex 34, OpenCode 8).
  - service_writes=y in 21.
  - spends_money=y in 13 (12 Codex: image, audio, transcription and video generation, Render, Boltz, AI-detection APIs).
  - A vendor CLI using the user's account in 8 (vercel/netlify/cloudflare/render deploy, sentry, boltz, oh-my-opencode github, OpenCode report).
  - Service reached via MCP in 9.
  - Credentials expected in env or read by the skill's own code in 12 (OPENAI_API_KEY, NETLIFY_AUTH_TOKEN, CLOUDFLARE_API_TOKEN, SENTRY_AUTH_TOKEN, GH_TOKEN, XHS_COOKIE, Feishu app secret, ...).
- **installs_software:** y in 33 (npx/npm/uv/pip/brew/apt, toolchains, global CLIs).
- **git:** none 70, read 7, push 5, local 1.
- **forge:** none 74, read 4, write 4, write to a *different* repo 1 (OpenCode `report`).
- **agent_config:**
  - settings 16 (Codex 10, OpenCode 6)
  - memory 3 (2 read AGENTS.md; init-deep writes hierarchical AGENTS.md)
- **output_dir:** 16 rows (Codex 14).
- **browser:** 19 (Codex 11, OpenCode 8). Of these, 2 need the user's signed-in session: oh-my-opencode browser in "attached" mode, and auto-redbook via a copied cookie. 2 drive a harness in-app browser (OpenCode `browser`, Codex frontend-app-builder). The rest are headless or throwaway.
- **background_process:** 18.
- **subagents:** 12.
- **bundled_scripts:** 38.
- **fits_current_vocab:** y 23, partial 31, n 29. OpenCode is worst: 3 y / 10 partial / 9 n.
- **Aggregate scanner counts** (heuristic, any mention, all files in the skill dir):
  - openai/plugins, 540 skills: bundled scripts 128, install commands 147, credential-like env var names 150, "deploy" 84, MCP mention 91, browser 71, localhost 57, subagent 41, escalation/sandbox 116, AGENTS.md/config 28, image generation 11, `git push` 3, `gh` 5.
  - openai/skills, 44 skills: scripts 21, MCP mention 22, escalation 20, install 13, deploy 12, credential env 11, localhost 10, browser 6, `git push` 3.

### Inferences
Mapping the rows onto the proposed grants:

| Proposed grant | Rows that need it | Comment |
|---|---|---|
| `tools: [bin]` | 45 | gh, git, python/uv, node/npx, ffmpeg, soffice, adb, dotnet, swift/xcrun, vendor CLIs. Most of these run project-independent CLIs, so `tools` is the single most useful grant here |
| `services: <name>: read\|write\|spend` | 42 (21 write, 13 spend) | The paid generation APIs are the distinctive Codex need. `spend` is justified mainly by them, not by commerce |
| `run: install` / installs | 33 | Mostly runtime `npx`/`uv`/`pip` fetches of the skill's own tool. A grant that pins a named package (`tools: [npx:@playwright/cli]`) would cover many without project-wide install |
| bundled hashed scripts | 38 | Nearly half the rows. Codex already recognises "script run" of a skill's scripts dir as an implicit skill invocation (see the next question), so the harness can identify them |
| `browser: headless\|session` | 19 (2 session, 2 harness in-app) | |
| `output: [dir]` | 16 | Codex's `output/<skill>/` + `tmp/<skill>/` convention is a ready-made default |
| subagents inheriting grants | 12 | Every one is in-session (spawn_agent/task) except llm-council and opencode-skill-creator's eval runs, which start other agent CLIs |
| `network: localhost` | 10 | Dev servers on unknown ports, Figma desktop MCP assets, Zotero's fixed 23119, adb, the OpenCode server |
| background process | 18 | |
| `git` read\|local\|push | 13 | |
| `forge` read\|write | 9 | |
| `preview` | ~5 | OpenCode `tabs.open({path})`, the Codex in-app browser, anything2explainer preview.sh, the opencode-skill-creator viewer, playwright --headed |
| memory files | 3 | |

### Gaps
- Classification of the 540-skill aggregate is heuristic (keyword presence, including reference docs), so it overstates needs. Only the 83 TSV rows were judged individually, and only ~30 of those by full reading.
- spends_money was marked y only where the skill text names a paid API or billed generation. Some deploy rows (cloudflare, vercel --prod) may also incur cost depending on the user's plan.

## Does agents/openai.yaml (or any OpenCode metadata) already declare capabilities, dependencies or tools that our vocabulary should align with or import?

### Takeaway
agents/openai.yaml has three blocks:
- `interface`: UI only.
- `dependencies.tools`: in practice and by documentation, **only `type: "mcp"`** with a server name, transport and URL.
- `policy`: `allow_implicit_invocation` and `products`.

Codex uses `dependencies` to offer installing missing MCP servers, not to restrict anything. Plugin manifests add a coarse self-declared `interface.capabilities` (Interactive/Read/Write). OpenCode skill frontmatter declares nothing about capabilities; OpenCode controls skills from the *user's* permission config (`skill` action per ID). The importable pieces are: the MCP dependency shape (`value` + `transport` + `url`) as the identity for our `mcp`/`services` binding, and `allow_implicit_invocation` as prior art for a "manual-only" flag.

### Cited Findings
- **Codex parses only three blocks from agents/openai.yaml:** `interface`, `dependencies` (a list of `tools` with `type`, `value`, `description`, `transport`, `command`, `url`, `oauth.callback_port`) and `policy` (`allow_implicit_invocation`, `products`). "Parses `agents/openai.yaml`, dropping invalid individual dependency declarations." — [codex-rs/skills/src/metadata.rs](https://github.com/openai/codex/blob/main/codex-rs/skills/src/metadata.rs), [model.rs](https://github.com/openai/codex/blob/main/codex-rs/skills/src/model.rs)
- **The bundled skill-creator documents the file:** "`agents/openai.yaml` is an extended, product-specific config intended for the machine/harness to read, not the agent", and "`dependencies.tools[].type`: Dependency category. Only `mcp` is supported for now." — [skill-creator/references/openai_yaml.md](https://github.com/openai/codex/blob/main/codex-rs/skills/src/assets/samples/skill-creator/references/openai_yaml.md)
- **Codex acts only on `mcp` dependencies.** `collect_missing_mcp_dependencies` skips any type that is not `mcp`. When a mentioned skill needs a missing server, Codex prompts "Install" / "Continue anyway" and may run OAuth login (first-party clients only, behind the feature flag `SkillMcpDependencyInstall`). The turn also adds the declared servers to the turn's required servers — [core/src/mcp_skill_dependencies.rs](https://github.com/openai/codex/blob/main/codex-rs/core/src/mcp_skill_dependencies.rs), [core/src/session/turn.rs](https://github.com/openai/codex/blob/main/codex-rs/core/src/session/turn.rs)
- **Real-world usage of openai.yaml:**
  - 562 openai.yaml files across openai/skills and openai/plugins.
  - `interface` 561, `policy` 136 (`allow_implicit_invocation` 135, `products` 1), `dependencies` 19, with 21 `type: "mcp"` entries and no other type.
  - Declared servers: figma (`https://mcp.figma.com/mcp`) ×9, notion ×4, linear, openaiDeveloperDocs (`https://developers.openai.com/mcp`) ×2, render (no URL).
  - Only 2 of 540 plugin skills declare dependencies; plugins put MCP in the plugin's `.mcp.json`/apps instead (scanner).
  - Source: [figma openai.yaml](https://github.com/openai/skills/blob/main/skills/.curated/figma/agents/openai.yaml), [linear openai.yaml](https://github.com/openai/skills/blob/main/skills/.curated/linear/agents/openai.yaml)
- **Codex bundled skills use `policy.allow_implicit_invocation: false`** for review-agent, create-statusline and match-settings-to-the-task: "the skill is not injected into the model context by default, but can still be invoked explicitly via `$skill`" — [review-agent openai.yaml](https://github.com/openai/codex/blob/main/codex-rs/skills/src/assets/samples/review-agent/agents/openai.yaml), [openai_yaml.md](https://github.com/openai/codex/blob/main/codex-rs/skills/src/assets/samples/skill-creator/references/openai_yaml.md)
- **Codex plugin manifests** (`.codex-plugin/plugin.json`, 64 in openai/plugins) always carry `interface.capabilities`. There is no permission or sandbox field. One plugin (codex-security) has a vendor-specific `codexSecurity` block (scanner over plugin.json keys) — [openai/plugins](https://github.com/openai/plugins)
- **Codex recognises a skill from a shell command.** `detect_implicit_skill_invocation_for_command` classifies a command as either "script run" from a skill's scripts directory or a read of its SKILL.md (`ImplicitSkillAccess::Script` / `Document`) — [codex-rs/skills/src/invocation.rs](https://github.com/openai/codex/blob/main/codex-rs/skills/src/invocation.rs)
- **OpenCode frontmatter has no capability fields.** It honours `name`, `description`, `metadata.opencode/autoinvoke` and `disable-model-invocation`. Permissions are user-side rules `{ "action": "skill", "resource": "<id>", "effect": "allow|ask|deny" }` — [OpenCode docs: Skills](https://github.com/anomalyco/opencode/blob/dev/services/site/src/docs/content/skills.mdx)
- **OpenCode V2 permission actions:** `read`, `edit`, `glob`, `grep`, `shell`, `subagent`, `skill`, `question`, `webfetch`, `websearch`, `generate_image`, `external_directory`, `<server>_<tool>`, MCP resource actions, and `execute` (code mode). "V2 action names are strings, so plugins may define more actions." — [OpenCode docs: Permissions](https://github.com/anomalyco/opencode/blob/dev/services/site/src/docs/content/permissions.mdx)
- **oh-my-opencode's internal builtin-skill type** carries `allowedTools`, `agent`, `model`, `subtask` and `mcpConfig`. Its playwright skill embeds `mcpConfig: { command: "npx", args: ["@playwright/mcp@latest"] }`, so the skill brings its own MCP server — [types.ts](https://github.com/code-yeongyu/oh-my-openagent/blob/main/packages/skills-loader-core/src/features/builtin-skills/types.ts), [playwright-mcp-skill.ts](https://github.com/code-yeongyu/oh-my-openagent/blob/main/packages/skills-loader-core/src/features/builtin-skills/skills/playwright-mcp-skill.ts)

### Inferences
- **Align with the openai.yaml MCP dependency shape.** It is already an author-written, harness-read declaration of "this skill needs MCP server X at URL Y". Our `mcp: server/tool` currently binds `server` to the user's configured server at consent. Accepting an optional `{transport, url}` hint, as openai.yaml does, would let a harness bind or offer to install the right server instead of trusting a bare name. A translator could map openai.yaml `dependencies.tools[type=mcp]` one-to-one onto our `mcp` or `services` entries.
- **Don't import `interface.capabilities`** (Interactive/Read/Write). It is too coarse to enforce, as `top_plugins.md` also concludes. OpenCode has nothing to import at the skill level; its `skill` permission action is the user-side control a harness would set from our consent result.
- **`allow_implicit_invocation: false` shows authors want manual-only skills.** It is a trigger policy, not a capability, but it pairs naturally with dangerous grants (deploy, settings).
- **OpenCode's `generate_image` permission action is direct prior art** for the missing "provider-side generation" abstract action.
- **Codex already distinguishes "run this skill's script" from arbitrary exec.** That supports the proposed "run the skill's own hashed scripts" grant: the harness can key on the script path under the skill directory.

### Gaps
- I found no Codex documentation of any `dependencies.tools` type other than `mcp`, and no OpenCode skill metadata for dependencies. The `command` field in the Codex parser suggests stdio MCP dependencies, but no example uses it.
- I did not check whether Codex enforces anything from `products` (1 occurrence).

## Which needs remain uncovered, and which proposed grants are unnecessary?

### Takeaway
Seven needs remain uncovered even with the proposed grants:
1. Provider-side generation tools (`image_gen`/`generate_image`, 6 rows).
2. Harness self-configuration and harness state (16 settings rows: skill installers, MCP registration, settings tools, session-log readers, Codex state cleanup).
3. Desktop/device capture and control (screenshot, adb/emulator, XcodeBuildMCP, Zotero restart).
4. Persistent installs onto PATH or schedulers (cli-creator, lsp-setup, feishu-cron-reminder).
5. Inbound exposure (an ngrok tunnel for a local MCP server).
6. Forge actions outside the project repo (OpenCode `report`) and PR merge.
7. Bot-detection evasion, which should stay unsupported.

Two proposed grants look unnecessary in this population:
- A separate **memory** grant, because AGENTS.md and a root CLAUDE.md are not forbidden targets in 0.5.0; ordinary `write` already covers them.
- A git `local` split beyond what `git` already has (1 row).

### Cited Findings
- **The forbidden-target list lists `.codex`, `.agents` and `opencode.json`, but not `AGENTS.md`, a root `CLAUDE.md`, `.opencode/` or `opencode.jsonc`.**
  - OpenCode loads executable plugins from `.opencode/plugins/` and project config from `./opencode.jsonc` and `./.opencode/opencode.jsonc` — [contract 0.5.0 Forbidden targets](https://github.com/werkzeug-dev/hardened-skills/blob/main/contract/0.5.0/README.md), [OpenCode docs: Plugins](https://github.com/anomalyco/opencode/blob/dev/services/site/src/docs/content/plugins.mdx)
  - OpenCode agents also live in `.opencode/agents/<name>.md` — [OpenCode docs: Agents](https://github.com/anomalyco/opencode/blob/dev/services/site/src/docs/content/agents.mdx)
- **Harness self-configuration examples:**
  - skill-installer installs into "`$CODEX_HOME/skills/<skill-name>` (defaults to `~/.codex/skills`)" — [skill-installer](https://github.com/openai/codex/blob/main/codex-rs/skills/src/assets/samples/skill-installer/SKILL.md)
  - create-statusline: "run `codex mcp add my-statusline -- python3 -u /absolute/path/to/statusline.py`" — [create-statusline](https://github.com/openai/codex/blob/main/codex-rs/skills/src/assets/samples/create-statusline/SKILL.md)
  - migrate-to-codex writes `.codex/config.toml`, `.codex/agents`, `.codex/hooks.json` and `.agents/skills/` — [migrate-to-codex](https://github.com/openai/skills/blob/main/skills/.curated/migrate-to-codex/SKILL.md)
  - keep-codex-fast "archives old sessions, moves stale worktrees, rotates logs, prunes dead config" — [keep-codex-fast](https://github.com/vibeforge1111/keep-codex-fast/blob/main/SKILL.md)
  - coding-agent-sessions reads sessions "across Codex, Claude, OpenCode ... and 20 other local agent logs" — [coding-agent-sessions](https://github.com/code-yeongyu/oh-my-openagent/blob/main/packages/shared-skills/skills/coding-agent-sessions/SKILL.md)
- **A persistent install on PATH:** cli-creator: "easy copy/install into `~/.local/bin`" and "`pnpm link --global`" — [cli-creator](https://github.com/openai/skills/blob/main/skills/.curated/cli-creator/SKILL.md)
- **Inbound exposure:** chatgpt-apps: "Run the MCP server locally on `http://localhost:<port>/mcp`" and "Expose the local server with a public HTTPS tunnel (for example `ngrok http <port>`)" — [chatgpt-apps](https://github.com/openai/skills/blob/main/skills/.curated/chatgpt-apps/SKILL.md)
- **A deploy path with no user credentials:** vercel-deploy's fallback "returns JSON with `previewUrl` and `claimUrl`" from an anonymous upload — [vercel-deploy](https://github.com/openai/skills/blob/main/skills/.curated/vercel-deploy/SKILL.md)
- **Bot-detection evasion:** ultimate-browsing targets "WAF-blocked and bot-scored hosts ... a browser you own for stealth or throwaway profiles" — [ultimate-browsing](https://github.com/code-yeongyu/oh-my-openagent/blob/main/packages/shared-skills/skills/ultimate-browsing/SKILL.md)
- **A signed-in browser session:** oh-my-opencode browser's "attached" engine is "the user's own browser through BrowserSkill" for "A site the user is signed into" — [browser](https://github.com/code-yeongyu/oh-my-openagent/blob/main/packages/shared-skills/skills/browser/SKILL.md)
- **PR merge outside the forge values:** oh-my-opencode github's `pr.merge` "calls the merge endpoint directly, so the token's bypass rights apply". 0.5.0 `forge` write values list "comment, label, open, close, review, mark ready", not merge — [github skill](https://github.com/code-yeongyu/oh-my-openagent/blob/main/packages/shared-skills/skills/github/SKILL.md), [contract 0.5.0](https://github.com/werkzeug-dev/hardened-skills/blob/main/contract/0.5.0/README.md)
- **Credentials read from env:** speech/transcribe/imagegen-CLI require `OPENAI_API_KEY`, and sentry's CLI auto-detects the DSN "from DSNs in `.env` files". The forbidden list covers `.env*`, and 0.5.0 forbids user credentials in the run — [speech](https://github.com/openai/skills/blob/main/skills/.curated/speech/SKILL.md), [sentry](https://github.com/openai/skills/blob/main/skills/.curated/sentry/SKILL.md)

### Inferences
**Uncovered, needs a decision:**
1. **Provider-side generation.** Add an abstract action (for example `generate: image|audio|video`, or `web: image`) mapped from Codex `image_gen` and OpenCode `generate_image`. Disclose it as data leaving to the model provider, and treat it as `spend`. Outputs written to harness state should be redirected into `$SKILL_STATE` or a declared `output` dir.
2. **Harness self-configuration** (skill-installer, plugin-creator, create-statusline, match-settings, migrate-to-codex, keep-codex-fast, lsp-setup, opencode-skill-creator). These are harness features dressed as skills. Recommendation: no grant; let harnesses offer brokered actions such as "install skill", "register MCP server" and "change session settings" with their own confirmation. skill-creator alone could be legalised by a narrow write grant for `$REPO_ROOT/.agents/skills/<new>/**` with review.
3. **Desktop, device and other apps** (screenshot, android-emulator-qa, ios-debugger-agent, zotero `enable --restart`). `tools: [adb]` plus `network: localhost` covers adb. Screen capture and restarting other apps need either a new `device`/`screen` value or an explicit "not supported in hardened runs".
4. **Persistence and inbound exposure** (cli-creator's `~/.local/bin`, lsp-setup's global installs, feishu-cron-reminder's cron jobs, chatgpt-apps' ngrok tunnel). These should stay uncovered, with skill text pointing to a user-run step.
5. **Forge scope.** OpenCode's `report` targets a fixed upstream repo. Allowing a named `forge` repository (`forge: {repo: anomalyco/opencode, issues: write}`) is a small, general extension. `pulls:merge` is missing as a forge value.
6. **Credential-in-env API clients** (12 rows). The proposed `services` grant with harness-injected credentials is the right fix. It must cover plain HTTPS APIs (OpenAI audio/images, AI-detection APIs, Feishu) as well as vendor CLIs and MCP, because these skills ship their own Python/Node clients.

**Proposed grants confirmed by this population:**
- `tools: [bin]`
- `services` (the read/write/spend split is justified: 21 writes, 13 spends)
- `output: [dir]` (Codex's `output/<skill>/` convention)
- `browser: headless|session`
- `network: localhost`
- in-session subagents inheriting grants (12 rows, nearly all in-session; only llm-council needs `run: agents`)
- bundled hashed scripts (38 rows, and Codex already detects skill-script runs)

**Proposed grants that look unnecessary or should be reshaped:**
- **Memory grant: unnecessary for project files.** AGENTS.md and a root CLAUDE.md are not forbidden in 0.5.0, so `write: $REPO_ROOT/**/AGENTS.md` already works (init-deep). It is only needed for user-level memory (`~/.codex/AGENTS.md`, `~/.claude/CLAUDE.md`), which none of these rows writes.
- **Fix the forbidden list instead.** Add `.opencode/`, `opencode.jsonc` and `.codex-plugin/` to the agent-configuration category: `.opencode/plugins/` is in-process executable code.
- **`git: local` as a separate level: weak evidence here** (1 row). read and push dominate.
- **`preview`: low frequency (~5)** but harness-native in both ecosystems (OpenCode `tabs.open({path})`, the Codex in-app browser). It is worth keeping as a brokered action rather than a grant.

### Gaps
- I did not test whether Codex's own sandbox already blocks writes to `~/.local/bin` or `.opencode/`. The conclusions rest on the 0.5.0 text and the skill text.
- Whether OpenCode treats `.opencode/skills` as trusted executable content (scripts in skills) is not documented beyond "Supporting file contents are not loaded automatically".
