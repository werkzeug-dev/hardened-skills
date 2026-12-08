# Capability needs of skills.sh "All Time" ranks 6601–8000 (API pages 33–39) tested against the 0.6.0 vocabulary

Scope: 1,400 rows (200 per page, pages 33–39), fetched on 2026-12-08 from `https://skills.sh/api/skills/all-time/{page}`. The row-level data is in `pages_33_39.tsv` next to this file (1,400 rows, 27 columns). Scripts and corpus are in `/private/tmp/claude-501/s/638271843482/scratchpad/all_p33/` (corpus 64 MB of text, no clones kept; free space on /private/tmp stayed above 27 GB).

How to read the numbers. "Rows" is every leaderboard row. "Live" is the 1,234 rows whose SKILL.md could be fetched. "Dead" is the 166 rows that could not be fetched. The 0.6.0 grants are counted from the TSV columns, so each count is only as good as the scanner (see Question 1). The `fits_*` columns are computed by a fixed rule, not judged skill by skill: 0.5.0 is `y` only when the skill needs nothing beyond read/write/git/run project-code and install/forge/network hosts/public/`web: search`/MCP-free work. `partial` means scripts, tools, localhost, `$OUTPUT_DIR`, or MCP-only services. `n` means credentialed services (CLI/HTTP), a browser, `provider: generate`, a wildcard host, a third-party forge, session activation, or a refused need. 0.6.0 is `y` unless the skill has a refused need (`n` if core, `partial` if optional or documented only) or a hand-found uncovered need (Docker, simulators/devices, private LAN host, home-state writes).

## 1. Method and measured accuracy of the labels

### Takeaway
The slice was classified by a static, read-only scanner (improved from scan_551 and scan_776), then corrected with family rules and hand reads. Raw cell error is about 10–14% on non-hand rows, which is similar to or slightly better than the 15–22% of the earlier scanners. About half of the rows still have at least one wrong cell, mostly in the subjective `category` column, so the headline counts carry roughly ±3 points of noise.

### Cited Findings
- The ranking was fetched from `https://skills.sh/api/skills/all-time/33` through `/39`: 1,400 rows, 344 distinct sources, ranks 6601 (aahl/skills crypto-report, 3,580 installs) to 8000 (copilotkit runtime, 2,747 installs). Total installs 4,381,522 — [skills.sh API](https://skills.sh/api/skills/all-time/33)
- Fetching used the GitHub trees API plus raw.githubusercontent.com for SKILL.md and the files in each skill folder (≤60 text files of ≤150 KB), the existing clones under `scratchpad/clones` (read-only) for 32 repos, and `/.well-known/skills/<name>/SKILL.md` for developer.paddle.com (10) and react-aria.adobe.com (1). 1,234 of 1,400 rows were fetched — [GitHub REST trees API](https://docs.github.com/en/rest/git/trees)
- 166 rows (11.9% of rows, 505,504 of 4,381,522 installs = 11.5%) are dead for this survey: 132 have no matching SKILL.md in the current repo tree (renamed or removed upstream; for example elastic/agent-skills 14 of 14, forcedotcom/sf-skills 18 of 34, markdown-viewer/skills 13 of 13, coinbase/agentic-wallet-skills 6 of 7 now live under one `agentic-wallet` skill), 18 repos are gone or private, and 16 are non-GitHub hosts with no public index (senclaw-cdn.italent.cn 8, fframes.studio, open.feishu.cn, likec4.dev, skills.volces.com, clawhub.ai, code.deepline.com and others). The first survey measured 8.9–16% deleted per slice, so this band is typical — `fetch_res.json`, `fetch_res2.json`, `fetch_non.json` in the scratch directory; first survey in `reports/Skill capability vocabulary survey.md` ("8.9–16% of each slice is skills deleted upstream")
- Dead rows were labelled `label_source=family` from the sibling skills of the same publisher plus the skill name (for example coinbase/okx/binance are labelled money-transfer). They are excluded from every "live" share below.
- Accuracy, measured by hand reading: a seeded (33), category-stratified sample of 73 skills had 96 of 730 compared cells wrong (13.2%) with the first scanner version, and 37 of 73 rows had at least one wrong cell. After fixing the systematic errors (see below) the same rows scored 10.3% before the sample was written back as hand labels. A second, separately seeded (7) holdout of 32 skills (24 with any non-trivial signal, 8 plain) scored 45 of 320 wrong (14.1%, 20 of 32 rows) at first read and 32 of 320 (10.0%, 16 of 32 rows) after a second round of fixes tuned on it, so the final figure is slightly optimistic. Compared columns: category, run, network, provider, browser, services, activation, refused needs, fits 0.5.0 and 0.6.0. In the holdout, errors by column were category 8, network 7, fits_0_5_0 6, services 5, run 4, fits_0_6_0 3, provider 1.
- Systematic scanner errors found and fixed: (a) "every response" and similar phrases matched HTTP code and docs, so session activation was 62–75 false positives (now 2, hand-checked); (b) env-var names in prose created invented services (`METRIC_KEY`, `VARIABLE_KEY`, `FOREIGN_KEY`), so only `*_API_KEY`/`*_ACCESS_TOKEN`-style names in code fences or scripts count; (c) `launchd` matched LaunchDarkly; (d) `web search` was set as `network: public` although 0.6.0 models it as `provider: search`; (e) stub, README-style `npx skills add <own repo>` and `claude mcp add` snippets were counted as needs; (f) generic `googleapis.com` produced a `gcp` service; (g) docs-only hosts (reddit, youtube) were hidden by the example-host filter even when a shipped script called them; (h) the refused-need regexes had low precision on first review (most of about 130 tagged hits were documentation mentions, not needs), so the refused-need column is now a hand-curated list from 80 context windows, not a regex output.
- Hand-read in total: 105 skills in the two samples (73 plus 32) plus the context windows of every row the regexes tagged with a refused need, every `git push`/`forge write`, every `browser: session` and `provider: generate` row.
- Mirrors: exact SKILL.md body hashes are all different among live rows (1,234 distinct). 5-word-shingle Jaccard ≥0.8 clusters only three groups: 19 bergside design skills, 4 Convex deprecation shims by waynesutton, and 2 more bergside rows (1,213 clusters). Name collisions across sources are 24 names in 50 rows, mostly nexu-io/open-design copies of upstream skills (figma-*, gsap-*, frontend-dev, shader-dev, agent-browser).

### Inferences
- Because exact-body duplicates are almost absent, "distinct bodies" equals live rows here, and the real redundancy sits in template families (Question 4), not in byte-level mirrors. This differs from ranks 101–1000, where the belt/inference.sh bundle was published byte-identical under eight orgs (119 rows).
- The category column is the weakest label (8 of 34 holdout errors, partly subjective: `other`, `cli-wrapper`, `api-client`). Counts of grants are more reliable than counts of categories.

### Gaps
- No full hand read of all 1,234 live rows; 105 hand-read rows plus context checks of rare values is the verified base. Per-grant counts for common values (read project, write project, hosts, scripts, tools) carry the ±10–14% scanner error.
- `read: project` is a loose proxy ("reads user files or code as its main input") because pure prompt skills almost always say "read the files the user provides". It should not be compared to the first survey's read counts.
- The spend flag over-counts. It is set when the service is on a paid list or the text mentions per-unit pricing, so optional paid APIs (gemini, openai, anthropic) count as spend. 100 live rows carry `spend`; treat it as an upper bound.
- 166 dead rows are label-by-family guesses, not reads. The 12 non-GitHub rows (beisen 8, fframes, likec4, byted-util-ark-cua, lark-whiteboard-cli) could not be fetched at all (the skills.sh detail page returns client-rendered content without the skill text).

## 2. How many rows need each 0.6.0 grant, and what share fits 0.5.0 vs 0.6.0?

### Takeaway
This band is mostly instruction-only: 827 of 1,400 rows (59%) and 603 of the 1,090 live non-stub, non-template rows (55%). 0.5.0 already fits 62% of live rows cleanly, against 25–45% in the first survey's slices, because the slice contains few vendor-CLI skills. 0.6.0 leaves 95% of live rows (1,175 of 1,234) with no refused or uncovered need. The grants that carry the gain are `services` (241 live rows), `run: scripts` (164) and `tools` (170).

### Cited Findings
Counts from `pages_33_39.tsv`. "All" is 1,400 rows, "live" is 1,234 rows, "fams" is the number of distinct `family` values among live rows (a family is one publisher with 3 or more rows, otherwise the skill itself; open-design stubs and bergside templates are their own families). Distinct bodies equal live rows.

| Grant / value | All rows | Live rows | Live share | Fams |
|---|---|---|---|---|
| no capability at all (pure instructions) | 554 | 480 | 38.9% | 80 |
| `read` project (loose) | 587 | 540 | 43.8% | 244 |
| `write` project | 506 | 460 | 37.3% | 214 |
| `$OUTPUT_DIR` (output dir or write-output) | 214 | 198 | 16.0% | 109 |
| `git` read / local / push | 36 / 14 / 12 | 36 / 14 / 12 | 2.9% / 1.1% / 1.0% | 33 / 12 / 9 |
| `run: project-code` | 69 | 66 | 5.3% | 53 |
| `run: install` | 96 | 89 | 7.2% | 59 |
| `run: scripts` | 165 | 164 | 13.3% | 89 |
| `run: agents` | 23 | 21 | 1.7% | 14 |
| `tools` (named binaries) | 195 | 170 | 13.8% | 103 |
| `network` hosts / `*.domain` / public / localhost | 315 / 7 / 56 / 42 | 249 / 7 / 51 / 40 | 20.2% / 0.6% / 4.1% / 3.2% | 120 / 7 / 36 / 32 |
| `provider: search` | 92 | 88 | 7.1% | 59 |
| `provider: generate` | 0 | 0 | 0% | 0 |
| `browser: isolated` / `session` | 37 / 3 | 36 / 3 | 2.9% / 0.2% | 31 / 3 |
| `services` (any) | 304 | 241 | 19.5% | 103 |
| services access read / write / spend | 300 / 118 / 115 | 238 / 61 / 100 | 19.3% / 4.9% / 8.1% | 98 / 34 / 53 |
| services via mcp / cli / http | 78 / 76 / 179 | 65 / 48 / 147 | 5.3% / 3.9% / 11.9% | 21 / 18 / 78 |
| `forge` any / write / third-party | 22 / 15 / 4 | 20 / 13 / 4 | 1.6% / 1.1% / 0.3% | 14 / 9 / 3 |
| `activation: session` | 2 | 2 | 0.2% | 2 |

- Fit with the fixed rule. 0.5.0: y 851 / partial 247 / n 302 of 1,400 rows (60.8% / 17.6% / 21.6%); live rows 763 / 226 / 245 (61.8% / 18.3% / 19.9%). 0.6.0: y 1,331 / partial 38 / n 31 of 1,400 (95.1% / 2.7% / 2.2%); live rows 1,175 / 38 / 21 (95.2% / 3.1% / 1.7%). If the 44 live rows whose service is reachable only through a CLI (no MCP, no HTTP) are counted as uncovered by a harness that cannot broker CLIs, 0.6.0 `y` falls to 1,134 of 1,234 live rows (91.9%). The first survey's "strict" measure was 40–65% for install-ranked slices, so this band depends far less on CLI brokering.
- Why live rows are not `y` under 0.5.0 (1,234 − 763 = 471 rows): services 241, scripts 83, tools 58, browser 23, refused needs 23, localhost 21, output dir 14, wildcard host 2, other 6.
- Services by id (live): gemini-api 14, salesforce 14, aws 12, anthropic-api 10, openai-api 9, revnu 9, fmp 8, paddle 8, gcp 7, github-api 7, huggingface 7, muapi 7, scrapecreators 7, arize 6, blender 6, azure 6, browserbase 6, netlify 5, launchdarkly 5. The long tail is 1–4 rows per vendor (103 vendor families in all). Access combinations for live service rows: read only 103, read+spend 74, read+write 34, read+write+spend 25, unclassified 5. 29 further live rows (anthropics/knowledge-work-plugins) use abstract `~~category` connector placeholders (chat, project tracker, knowledge base, CRM, HRIS, calendar, email) and are counted as `services: connector:<category>` via mcp.
- Binaries by count (live): ffmpeg 22, ffprobe 15, docker 15, sf 14, aws 10, remotion 7, yt-dlp 6, gcloud 6, treg 6, kubectl 6, xcodebuild 5, agent-browser 5, openssl 5, netlify 5, shadcn 4, tmux 4.
- Git is rare in this band: 62 live rows touch git at all (5.0%), 12 push (all hand-verified: mygitplugin commit/pr/sync, fandhe-ai create-pr/contribute-skill, ce-resolve-pr-feedback, greploop, github, azure-pipelines, work-item manage, cass, transcript-fixer).
- Largest publishers (rows): nexu-io/open-design 124, bergside 64, anthropics/knowledge-work-plugins 59, phuryn/pm-skills 49, owl-listener/designer-skills 42. The top 5 of 344 sources hold 338 rows (24.1%).
- First-survey comparison (rows 101–1000, per distinct skill, from `reports/Skill capability vocabulary survey.md` Table 1): vendor account 45% vs 19.5% here; named program 42% vs 13.8% (tools); installs software 43% vs 7.2% (`run: install`, project-level only; global installs are counted under tools); runs project code 24% vs 5.3%; output directory 19% vs 16.0%; browser 9% vs 3.1%; `network: public` 8% vs 4.1%; git local 3% vs 1.1%; git push 1% vs 1.0%. Current-vocabulary fit 25–45% vs 61.8%; "proposed" upper bound 81–92% vs 95.2%.

### Inferences
- The proposed vocabulary scales to the long tail: no new grant is needed for 95% of the band, and the 5% residue is almost entirely refused needs rather than missing grants.
- The unremarkable share (zero grants) is large in this band (39% of live rows; 31% of the 1,090 live non-stub non-template rows when stubs and templates are removed: 336 of 1,090). Consent UI cost for those is nil.
- `run: scripts` and `tools` together touch 28% of live rows and account for most 0.5.0 `partial`. The 0.5.0 `commands` field forced them through patterns; 0.6.0's two grants fit them one-to-one.
- Services are 19.5% of live rows against 45% in 101–1000. Read-only services are 43% of service rows; write is 25%, spend 41% (upper bound). Write and spend are independent, as the first survey argued.

### Gaps
- `network: *.domain` is rarely detected (7 rows) and most tenant-host cases (Salesforce My Domain, Sentry org hosts, Dynatrace environments, Elastic deployments) arrive through `services.via` instead. Only the Salesforce and Google rows were hand-checked; I did not verify the other five.
- Install-weighted shares were not computed per grant, because installs in this band are close to flat (3,580 at rank 6601 down to 2,747 at rank 8000).

## 3. Which needs does 0.6.0 still not cover, how often, and what is new compared with the first survey?

### Takeaway
Only 4.8% of live rows (59 of 1,234) are not `y` under 0.6.0 (43 with a refused need, the rest with Docker, device or LAN gaps), and none of the refused needs exceeds 1.1% of live rows. The two classes that are not in the "refuse" list and are new: abstract connector placeholders for MCP services (29 live rows, 2.3%) and local-device or LAN hosts. Agent-config writes and bundled MCP servers are the most frequent refused needs.

### Cited Findings
Counts are live rows with a hand-curated need (core or optional); a row can carry several. "Core" means the skill cannot do its main job without it, "optional" means a documented optional path or setup instruction.
- agent-config writes (settings, MCP registration, skills dirs, user-level memory): 13 live rows (1.1%), for example melvynx/studio-setup pre-approves tool commands in `.claude/settings.json` (core), nicholasspisak/second-brain writes `.cursor/rules` and `GEMINI.md` into a vault, openai/migrate-to-codex converts Claude config into `~/.codex`, stark-ai/codex-memory-curator audits Codex memory under `$HOME`, several `claude mcp add` set-up steps (valyu, capawesome, asta, exa, minimax, mempalace, treg). Project-level `CLAUDE.md` and `AGENTS.md` writes were deliberately not counted, since 0.6.0 treats them as ordinary `write` paths (rule from the survey's "Contested proposals" table).
- bundled or locally started MCP servers: 8 rows (0.6%): lark-mcp ships an `mcpServers` command manifest, xiaohongshu `docker compose up -d` MCP, pentest-tools `reqable-mcp-server` and a docker MCP, valyu `mcp-remote`, minimax `uvx` coding-plan server, playwright-automation `@playwright/mcp`, aws amazon-workspaces-agent-access `uvx mcp-proxy-for-aws`, mempalace.
- daemons, schedulers, persistent sessions: 9 rows (0.7%): binance copy-trader and prediction runners (`nohup … & disown`, long-running), cc-use (tmux sessions plus external schedulers), xiaohongshu, finance-news cron, and optional cron/launchd in cass, transcript-fixer and autobrowse. Dev servers and headless runs inside one run (cypress-tap, task-workflow) were not counted because 0.6.0 covers background processes within a run.
- self-install / skill installers: 8 rows (0.6%, 6 distinct bodies): prompts.chat/skill-lookup (saves skills into `.claude/skills/`), four waynesutton Convex deprecation shims that tell the agent to `npx skills add convex/agent-skills`, a clickhouse data-analyst fallback, and rea-video's HyperFrames install. About 74 rows in ranks 551–775 did this per the first survey, so this band is much cleaner.
- transcript reads: 7 rows (0.6%): cass (indexes Claude/Codex/Cursor sessions), wiki claude-history-ingest, openclaw model-usage (reads `~/.codex/sessions` and `~/.config/claude/projects`), huggingface-datasets (uploads agent traces), secret-hygiene (scrubs transcripts), wiki-status. The first survey reported 2–4 per slice.
- bot evasion: 5 rows (0.4%): browser-use cloud (stealth browsers, residential proxies), actionbook active-research (`--stealth`, `fingerprint rotate`), shirenchuang web-content-fetcher (`--stealth`), browserbase cookie-sync (residential proxy and cookie import from the real browser), agents365 paper-fetch (CloakBrowser; says "No CAPTCHA solving"). All five are hand-checked, with the two soft cases kept as optional. Mentions that deny solving (google-flights) were removed.
- money transfer or trading: 3 live rows (0.2%) and about 10 more dead rows labelled by name: coinbase agentic-wallet (send, trade, x402), binance onchain copy-trade and prediction runners; dead coinbase (trade, send-usdc, pay-for-service, x402), okx dex-strategy and others, binance spot.
- hooks: 1 row (claude-brainrot, a UserPromptSubmit hook that fires every message). Four other rows describe or convert hooks (plugin-creator, migrate-to-codex, create-cowork-plugin, a Salesforce deploy-gate note) but do not need them. Publishing: 1 row (cass release checklist `cargo publish`). Both match the first survey's "rare" call.
- needs outside the nine refuse-list items, found by hand: Docker (docker run/build/compose in fenced commands) 14 live rows; simulators and physical devices (`xcrun simctl`, `adb`) 4 rows; a private LAN host (`homeassistant.local`, mcp-hass) 1 row; writes to user-home state outside `$SKILL_STATE` (ig-viral writes `~/.claude/instagram/swipe.md`) at least 1 verified row of 11 regex hits; reading `~/.ssh/config` or `.env` (cass, office-automation, qstash, ce-test-browser) 4 verified rows of 35 regex hits. The credential and LAN regexes had about one true hit in eight on spot check, so the 35 and 44 raw counts are noise.
- `provider: search` plus network: 88 live rows say "use web search"; 51 rows need `network: public` (fetch arbitrary user URLs, any website). These are covered.
- `forge` third-party (acts on another repo than the working one): 4 rows (git-get-notification monitors fixed third-party repos, openclaw github and gh-issues take any `owner/repo`, contribute-skill opens PRs upstream). 0.6.0's `forge:<owner>/<repo>` covers these, but not an arbitrary repo supplied at run time.
- New compared with the first survey (first survey's refuse list and rows in `reports/Skill capability vocabulary survey.md`): (1) abstract connector placeholders, 29 live rows in one publisher family: the skill names a category ("~~chat", "~~project tracker"), not a server, so `services.<id>.via.mcp` has nothing to name; (2) local-app MCP and LAN device services (Blender via MCP, 6 rows from one publisher; Home Assistant on a `.local` host) which are neither a cloud service nor `network: localhost`; (3) deprecation shims that instruct installing a replacement skill (self-install by notice, 4 rows); (4) agent-delegation skills (amelnagdy/delegate-skills 5 rows, zcode-delegate, cc-use) that hand work to another agent CLI with a second provider's API key: `run: agents` covers starting it, but the other provider's credential is a service with `spend`, which the vocabulary has no way to broker for an agent CLI. These came up in the live rows I read and are not prominent in the first survey's text.

### Inferences
- The refused list in the proposal is the right size for this band: its nine items together touch 3.5% of live rows (43 of 1,234, counting overlaps once).
- Connector placeholders are the one frequent need with no named target. A consent flow that maps a category to a configured server, or an `any-mcp` service id, would cover 29 live rows (2.3%).
- Docker (14 rows) is the next most common gap, and the first survey already puts the Docker socket outside the contract.

### Gaps
- Dead rows with a refused need (coinbase, okx, binance) are inferred from names, not read.
- Hand curation covered the rows that matched the refused-need regexes; a skill that needs one of these and does not use the exact keywords would be missed, so these counts are lower bounds.

## 4. Which proposed grants or values are never or almost never used here?

### Takeaway
In this band `provider: generate` is never used (0 live rows after hand checks), `browser: session` is used 3 times, `activation: session` twice, and `git: push`, `forge` write and `forge` third-party are used by 12, 13 and 4 rows. Every grant is used at least once except `provider: generate`.

### Cited Findings
- `provider: generate`: the scanner first found 4 rows (modern-web-design, khazix-writer, muapi-social-media-video, rea-video); hand reads show all four mention image or video models only in prose or call a vendor API. All real generation goes through services with spend: muapi (7 rows), gemini-api (14), minimax (4), elevenlabs (4), deer-flow image-generation and similar scripts (key in env, `generate.py`). So the vocabulary's "model provider generation" has no user here.
- `browser: session`: 3 live rows, all hand-verified: jezweb ux-audit ("Chrome MCP uses your real logged-in Chrome session"), alwaysmeticulous meticulous-increase-coverage (`claude-in-chrome` specifics), browserbase cookie-sync (copies the real browser's cookies into a cloud browser, which the contract forbids). `browser: isolated` is 36 rows (2.9%), including agent-browser, Playwright MCP and Cypress users; not individually verified.
- `activation: session`: 2 rows: marks97/claude-brainrot (always-on, "No invocation needed; loads and stays active", also a hook) and social-media-skills/brand-profile (hold a loaded brand profile "for the rest of the session"). The scanner's first pass had 62–75 false positives. The first survey's examples (caveman-style behaviour skills) are mostly outside this band.
- `git: push` 12, `git: local` 14, `git: read` 36 live rows. `forge: write` 13 and `forge` third-party 4. `network: *.domain` 7 (low confidence).
- `run: agents` 21 live rows: delegate-skills (aider, zcode, warp, commandcode, omp), melvynx codex-images and vox, fandhe-ai implement-*, cc-use, autoresearch orchestrate.
- Values nobody needs from the hooks, publish and similar refusal list are at 1 row each (hooks, publish) as above.

### Inferences
- `provider: generate` could be dropped for this band without losing any skill, but a harness-provided image or video tool would be the only way a skill could use it; skills today bring their own vendor key.
- `activation: session` is a very small need here (0.2%), but both hits are the ones where it matters (always-on persona and session context). The first survey's behaviour-skill population lives in the star-ranked and top-install slices, not here.

### Gaps
- The scanner cannot see when a harness already provides generation or search to the model, so `provider: generate` may be under-counted for skills that say "use your image generation tool". I looked for the phrase in the 4 hits only.

## 5. How much of the band is mirrors, templates, stubs or dead skills, and how does it differ from ranks 1–1000?

### Takeaway
22.4% of rows (314 of 1,400) are dead, stubs or generated templates, carrying 22.0% of installs (964,285 of 4,381,522). That is higher than the first survey's 8.9–16% deleted rows because this band adds catalogue stubs and templates, but byte-level mirrors are absent here, unlike the 119-row belt bundle in 101–1000.

### Cited Findings
- Dead: 166 rows (11.9%; 505,504 installs).
- nexu-io/open-design: 124 rows. 80 are one-file catalogue stubs whose body says "This catalogue entry advertises the skill in OpenDesign… To run the full upstream workflow…" and tells the agent to open an upstream GitHub URL. They have no capability of their own; 254,672 installs. The other 44 rows are real templates or copies of upstream skills (figma-*, gsap-*, agent-browser, frontend-dev, shader-dev, design-taste-frontend).
- bergside/awesome-design-skills: 64 rows, all generated from one `TYPEUI_SH_MANAGED` design-system template (one file plus a reference file each); 204,109 installs. Twenty-one of them cluster at Jaccard ≥0.8 (the rest differ in the brand text).
- Template-like publisher sets with real but uniform content: anthropics/knowledge-work-plugins 59 (29 with `~~` connector placeholders), phuryn/pm-skills 49, owl-listener/designer-skills 42, dpearson2699/swift-ios-skills 31, deanpeters/product-manager-skills 28, mengto/skills 22. These are not mirrors but one prompt shape each, instruction-only apart from the connector rows.
- Four waynesutton Convex skills are near-duplicate deprecation shims (Jaccard ≥0.8) that tell the agent to install `convex/agent-skills`.
- 344 distinct sources for 1,400 rows; 206 sources have exactly one row.
- Difference from ranks 1–1000 (first survey): (1) there, the biggest redundancy was the byte-identical inference.sh/belt bundle published under eight orgs and the Lark and RunComfy duplicates (764 new distinct of 900 rows), here it is none; (2) there, vendor-CLI skills (belt, gws, lark, deepline, limrun) dominate; here vendor skills are small families of 5–14 (salesforce, aws, paddle, revnu, browserbase) and 55% of live non-stub rows are instruction-only; (3) there, 45% needed a vendor account, here 19.5%; (4) the hooks, daemon and transcript needs show up in 1–2% of rows here, the same order as the 2–4 per slice there.

### Inferences
- To make a representative "long-tail skill" count, drop the 80 stubs and 64 bergside templates (and treat 29 connector rows as one need): the 1,090 remaining live rows still show 336 with zero grants (31%), 619 y-fit under 0.5.0 (56.8%), 1,031 y-fit under 0.6.0 (94.6%).
- The 12 percent dead rate (11.5% of installs) matters for the registry: ids on the leaderboard outlive the skill paths in their repos, so a registry keyed by `source/skillId` will drift unless it records the skill path and a content digest.

### Gaps
- No install-weighted per-grant shares (installs are almost flat across the band).
- I did not compare this band's skill names against ranks 1–6600, so cross-band mirrors are unknown.

## Files and reproduction

- TSV: `pages_33_39.tsv` in this folder (columns exactly as specified: rank, name, source, installs, body_hash, family, category, read, write, output_dir, git, run, tools, network, hosts, provider, browser, services, service_access, service_via, forge, activation_session, refused_need, fits_0_5_0, fits_0_6_0, label_source, gap_note). `label_source`: 110 `hand`, 331 `family`, 959 `auto`. Dead rows have `body_hash` starting `dead:` and a `DEAD:` gap note.
- Scripts in `/private/tmp/claude-501/s/638271843482/scratchpad/all_p33/`: `fetch.py`, `fetch2.py`, `fetch_non.py` (corpus download), `scan_base.py` and `scan2.py` (signals), `classify2.py` (labels), `final.py` (family rules, curated needs, fit rule), `neardup.py`, `gaps.py`, `cmp.py`, `cmp2.py`, `hand_sample.tsv`, `hand_holdout.tsv`. All were run with `python3 -I` outside the corpus, and nothing from a skill was executed.
- Several leftover monitors on the first fetch run and one denied `pkill` were harmless. The GitHub API quota (shared with other researchers) dropped to about 840 of 5,000 during the second fetch pass; I stopped API use at that point.
