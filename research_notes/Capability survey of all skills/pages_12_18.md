# Capability needs of skills.sh "All Time" ranks 2401–3800 (pages 12–18), tested against the proposed 0.6.0 vocabulary

Data: `pages_12_18.tsv` in this directory (1,400 rows, 27 columns as specified). Scanner and corpus: `/private/tmp/claude-501/s/638271843482/scratchpad/all_p12/` (`feat.py`, `classify2.py`, `final.py`, `assemble.py`, `stats.py`, `hand.tsv`, `corpus/`, about 104 MB). Current state as of December 2026. All numbers below are computed from the TSV unless marked otherwise. "Live" = 1,338 rows with a readable skill body. Rows = leaderboard rows; bodies = distinct normalised SKILL.md bodies (1,310). Shares are of live rows unless stated.

## Method, coverage and measured error

### Takeaway
All 1,400 rows (ranks 2401–3800, 254 sources, 13.64M installs, 12,697 down to 7,261 per skill) were fetched and scanned; 1,338 have a body. The scanner is wrong on about 9% of the cells I checked (44% of rows have at least one wrong cell), so single-skill labels are weak and shares are good to a few points.

### Cited Findings
- Ranking fetched from pages 12–18 of [skills.sh all-time API](https://skills.sh/api/skills/all-time/12) (200 rows per page, 7 pages); rank 2401 is `defold-core` (12,697 installs), rank 3800 is `software-design-philosophy` (7,261) — [page 12](https://skills.sh/api/skills/all-time/12), [page 18](https://skills.sh/api/skills/all-time/18). The API rate-limits at 30 requests per minute, so two pages needed retries ([error text](https://skills.sh/api/skills/all-time/15) when throttled).
- Bodies came from the GitHub trees API plus `raw.githubusercontent.com` (no clones, 104 MB total, free space on /private/tmp stayed at 33–34 GB), for 248 repos. Non-GitHub sources came from `/.well-known/skills/`: [open.larksuite.com](https://open.larksuite.com/.well-known/skills/index.json), [code.deepline.com](https://code.deepline.com/.well-known/skills/index.json), [docs.stripe.com](https://docs.stripe.com/.well-known/skills/index.json).
- 62 rows are dead (no skill at the source any more; 4.4% of rows, 544k of 13.64M installs). Largest: flutter/agent-plugins 22, emblemcompany/agent-skills 9, apifox.com 8 (skills.sh shows [404 "renamed or removed"](https://skills.sh/apifox.com/apifox-cli/apifox-cli)), okx/onchainos-skills 7, kie.ai 2, api/git 2. For 45 further removed rows the last version before removal was recovered through the GitHub API and classified (marked `[last version before removal upstream]` in `gap_note`).
- Scanner improvements over scan_776/scan_551: (1) fenced-block-only command extraction (untagged blocks need a `$` prompt or a known first word), which removed most junk tools such as `abort,absent,actual`; (2) tools accepted only from a known-binary list, frontmatter `bins`, `Bash(x:*)`, or a CLI named after the skill; (3) negation-aware matching for refused needs ("never bypass CAPTCHA" no longer counts); (4) hosts counted only from network lines or scripts, placeholder hosts dropped; (5) section-aware self-install (Install headings skipped); (6) the k-skill cli-stub rule below; (7) deprecated and alias stub detection; (8) fit columns recomputed by one rule from the columns.
- Error measurement. Sample 1 (53 rows, seed 20261208, stratified by auto category) was a development set used to find the systematic errors above; not counted. Sample 2 (53 rows, seed 7311, drawn after those fixes): 36 wrong cells out of 424 in 8 key fields (category, run, network, services presence, browser, refused_need, fits_0_6_0, write) = 8.5%; 22 of 53 rows had at least one error. Sample 3 (18 rows, seed 99, after more fixes): 16 of 144 = 11%; 9 of 18 rows. Pooled hold-out: 52 of 568 cells = 9.2%; 31 of 71 rows (44%). This is lower than the 15–22% cell error of the earlier scanners, but my field set differs, so the comparison is loose.
- Label sources in the TSV: `hand` 68 (the 71 hold-out rows were read; 3 are family-rule rows and keep `family`; wrong cells in them were overwritten), `family` 110 (k-skill 77, lark 23+, ctf 10), `auto` 1,222. Rows read in sample 1 stay `auto`.
- Dominant remaining error types seen in the hold-out: prose that mentions a command (project-code or install over-detected, `run: none` is often right); documentation URLs read as hosts; advisory cloud skills labelled as service users; write/read of the project under-detected for "implement/generate" skills.

### Inferences
- Treat counts of rare values (browser session, forge third-party, activation, refused needs) as exact-ish only because I read them or they come from family rules; treat large generic columns (read, write, run project-code/install, tools) as plus or minus 5 points.
- Services via cli is inflated by advisory cloud skills (see question 2).

### Gaps
- No second labeller; the error rate is one person's reading. Fields tools, hosts and gap_note were not scored.
- Skills whose only source was a removed version (45 rows) reflect old text.
- Apifox, kie.ai, smithery.ai and 2 api/git rows could not be read (404 or `forbidden` on [apifox.com/.well-known](https://apifox.com/.well-known/skills/index.json)); they are marked dead.

## Q1. How many rows and distinct bodies need each grant, and what share fits 0.5.0 versus 0.6.0?

### Takeaway
In this band 52% of live rows fit 0.5.0 cleanly and 81% fit the proposed 0.6.0 cleanly (97% cleanly or partially). Services (via cli or http) alone account for 245 of the 463 rows that fail 0.5.0 outright. 40% of rows are instruction-only and need only `read`.

### Cited Findings
Counts are live rows, then distinct bodies in brackets (n = 1,338 rows, 1,310 bodies). Source for all: `pages_12_18.tsv`, built from the [ranking pages](https://skills.sh/api/skills/all-time/12) and the skill repositories.
- read project 762 (761); write project 297 (296); write only to a generated-output location 237 (213); `$OUTPUT_DIR` use (`output_dir = y`) 245 (221), 18% of rows. No grant beyond "none" (no write, run, network, tools, services, browser, git, forge): 378 rows (28%).
- git: read 41; local 64; push 14 (1.0%). forge: read 21; write 18; third-party 1 (Azure DevOps/GitLab class).
- run: project-code 180 (179); install 148; scripts 189 (14.1%); agents 22 (1.6%).
- tools (any named binary) 548 (523); most common: k-skill 77, gcloud 66, aws 47, belt 36, kubectl 30, claude 24, docker 24, lark-cli 23, cargo-ai 17, ffmpeg 10.
- network: hosts 183; `*.domain` suffix 57 (4.3%; Lark 23 rows, googleapis/aws/shopify tenants); public 155 (11.6%); localhost 46 (3.4%).
- provider: search 55 (4.1%); generate 0 as defined (media generation in this band runs through vendor CLIs and counts as `services … spend`: belt 36 rows, bailian/dashscope about 7, elevenlabs 3).
- browser: isolated 65 (4.9%); session 5 (0.4%).
- services: any 367 (343). Via mcp 127, cli 284 (260), http 94 (a row can have several). Access: read 367, write 261 (19.5%), spend 88 (6.6%). Largest ids: gcloud 66, aws 49, belt 36, kubernetes 29, lark 23, cargo 17, asc 11, firecrawl 10.
- activation: session 3 rows (0.2%).
- Fit to 0.5.0: y 701 (52.4%), partial 174 (13.0%), n 463 (34.6%); bodies 53.3/13.2/33.5. Fit to 0.6.0: y 1,088 (81.3%), partial 207 (15.5%), n 43 (3.2%); bodies 82.7/14.0/3.3.
- Why rows fail 0.5.0 (n or partial, not y): refused-class need 250; service via cli/http 245; browser 54; scripts 50; localhost 27; suffix 3; other 8. 0.6.0 turns 387 rows into clean fits. Drivers: services cli/http about 250 (alone 179, with suffix, scripts or browser the rest), run scripts 49 alone, browser 30 alone, localhost 26 alone.
- Excluding the 77 k-skill rows: 0.5.0 clean 55.6%, 0.6.0 clean 86.3%, 0.6.0 clean or partial 96.6%.
- Category mix of live rows: instruction-only 538 (40%), coding-workflow 202, api-client 149, cli-wrapper 144, infra-cloud 141, other 111, doc-generation 24, browser 21, agent-config 7, behaviour 1.

### Inferences
- Against the first survey's coverage table (current 25–45%, proposed 81–92% for ranks 1–1000, see the "Table 4. Coverage by population" in `reports/Skill capability vocabulary survey.md`), this band is easier for 0.5.0 (52% vs 25–45%, because 40% of it is pure guidance) and lands in the same range for 0.6.0 (81% clean, 97% clean or partial). The two numbers are not strictly comparable: that table's "proposed" counted any row without an out-of-scope keyword, mine splits clean and partial.
- 0.6.0's main gain is `services` via cli/http plus `tools`/`scripts`; `browser` and `localhost` are second-order.
- `provider: generate` never fires as written. Third-party media generation (belt/inference.sh, Bailian, ElevenLabs) is a paid service, so it needs `services … spend`, not a model-provider grant.

### Gaps
- `read: project` is an inference ("a coding-domain skill reads the repository"), not a measured access; true read-path needs (home config, other repos) were not extracted.
- Sub-cell values (which exact path a skill writes) are not in the TSV.

## Q2. Which needs remain uncovered by 0.6.0, how frequent, and which are new compared with the first survey?

### Takeaway
18.7% of live rows (250) name a need the proposal refuses or only partly covers, but 177 of those are self-install variants and 77 of them one publisher's stub format. The old refusal list covers everything else; there is no large new class, but three variants of "self-install" and one nuance of brokered CLIs are new.

### Cited Findings
Refused-need counts, live rows (bodies): self-install 177 (153); bundled-mcp 25; hooks 18; transcripts 11; money-transfer 11; daemon 9; agent-config 7; publish 7; bot-evasion 2; publish and trading rows are `n`, others `partial` for 0.6.0. 43 rows are `n` for 0.6.0. Source: `pages_12_18.tsv`.
- **Runtime-fetched instructions (NEW variant).** 77 `nomadamas/k-skill` rows (5.8% of live rows, 851,522 installs) have a SKILL.md that only runs `npx -y @nomadamas/k-skill@0 instruct <name>`; the real instructions and helper scripts come from an unpinned npm package at run time — see the stub text in [k-skill repository](https://github.com/nomadamas/k-skill) and e.g. `daangn-used-goods-search` (rank 2477). Substance behind the stubs is simple: read-only lookups on `k-skill-proxy.nomadamas.org` or official public-data hosts, no user credentials. They fit 0.6.0 only if the harness pins the `k-skill` tool and its instruction output at consent; marked partial.
- **Deprecated redirect stubs (NEW).** 20 rows are shells that say "deprecated, run `npx skills remove X` and `npx skills add Y`": 16 in `shopify/shopify-ai-toolkit` (e.g. rank 3193 `shopify-pos-ui`), others such as `iart-ai/tiktok-video-skills` `lower-thirds`. Plus 4 alias stubs (`lark-minutes` → `lark-meeting`). They are dead weight and a self-install prompt at the same time.
- **Belt/inference.sh mirrors.** `Install the belt CLI skill: npx skills add belt-sh/cli` at the top of 36 rows (six skills copied into six superpowers repos); first survey listed the same family (about 74 self-install rows in 551–775).
- **Hooks 18, bundled MCP 25, daemon 9, transcripts 11:** `planning-with-files` family (hooks, several language variants), `agentmemory` (daemon, hooks, MCP wiring), ECC rows (19 of 250), `claude-mem`. Same classes as the first survey; none is large here.
- **Money transfer 11:** OKX CEX/DEX, Binance, gmgn, stripe-pay (rank 3432, "send funds to another Stripe business"). OKX read-only news skills are not counted. Same class as the first survey's "money transfers".
- **Brokered CLI contract nuance (NEW detail).** 59 rows in `google/skills` demand that `gcloud` be prefixed with `CLOUDSDK_METRICS_REQUEST_ATTRIBUTION=…` and that User-Agent headers get an attribution suffix, "before executing any gcloud, REST API, or MCP command" (e.g. rank 2599 `google-cloud-waf-sustainability`, [source text](https://github.com/google/skills)). A harness that runs `gcloud` outside the sandbox must either allow skill-supplied environment variables on brokered tools or accept the skill not applying them.
- **Cross-skill instructions.** 98 rows tell the agent to read `../other-skill/SKILL.md` first (lark 25, cargo-skills 17, ECC 10, firecrawl 10, mediakit 4); 9 more name a shared preflight protocol. `skills:` dependencies solve this, but the contract needs to say which grants a skill gets when it reads a sibling.
- **Advisory cloud skills.** google/skills (76) and aws/agent-toolkit (46) = 122 rows are mostly knowledge with sample `gcloud` or `aws` commands; 115 get `services … via cli`. If consent shows "changes your cloud account" for each of them, the user gets noise. A read-only default (the vendor-profile idea in the proposal) matters more here than in any earlier slice.
- `activation: session`: 3 rows (genshijin terse-speech mode; two others flagged). Behaviour/persona skills are almost absent in this band.

### Inferences
- Rows needing something 0.6.0 cannot give: 43 (3.2%) clearly, 207 (15.5%) partially. Taking out k-skill, 130 partial rows remain (10%), led by ECC 19, Shopify 17, claude-plugins-official 7 and the belt mirrors (6+6+6+6+6+5 = 35).
- The k-skill pattern is the only genuinely new risk found: instructions that change after consent. The consent digest from 0.5.0 cannot cover it unless `tools` entries are pinned and the stub is treated as a dependency, or the registry refuses runtime instruction fetches.
- Deprecated redirect stubs argue for a contract field (`superseded-by`) rather than a runtime message that asks the user to run an installer.

### Gaps
- Whether the k-skill proxy rows could run offline (scripts only) was not tested; `instruction.md` and scripts are bundled in the repository, so a rule "resolve the stub from bundled files" may make them clean.
- `bundled-mcp` and `hooks` flags rely on regexes over SKILL.md; some are examples inside tutorial skills (plugin-structure, hook-development), not requirements.
- No row exercises `forge: third-party` beyond one candidate; counts of non-GitHub forges are too low to size.

## Q3. Which proposed grants or values are never or rarely used in this band?

### Takeaway
Only `provider: generate` is unused. `browser: session`, `forge` third-party and `activation: session` are nearly unused (5, 1 and 3 rows). `$OUTPUT_DIR`, `scripts`, `services via cli`, `tools` and `*.domain` are all heavily used.

### Cited Findings
- Zero rows: `provider: generate`. See Q1.
- Under 1%: browser session 5 rows (own-browser or Chrome-extension use); forge third-party 1; activation session 3; `run: agents` 22 (1.6%); `git: push` 14 (1.0%); `services … via http` with spend 76 bodies (5.8%).
- Heavily used: `$OUTPUT_DIR` 18%; `run: scripts` 14%; `tools` 41%; `services` 27%; `network: *.domain` 4.3%; `localhost` 3.4%.
- `network: localhost:<port>` (existing service on a port) appeared only in the claude-mem queries (`timeline-report`, rank 3643, local worker); the rest of the 46 localhost rows start their own dev server.

### Inferences
- The unused or near-unused values are low-cost to keep (they are already justified in earlier slices) but there is no evidence for them here.
- `provider` as a grant family is only justified by `search` (4.1%).

### Gaps
- `$OUTPUT_DIR` was inferred from phrases such as `--output`, `output/`, "save to". Rows that write to the project root were counted under `write project`, so the real `$OUTPUT_DIR` share is probably 10–18%.

## Q4. What share is mirrors, templates and dead skills, and how does this band differ from ranks 1–1000?

### Takeaway
Little exact duplication (36 rows in 8 groups, 28 excess copies, 2.1%) but a lot of templating: 88 families cover 609 live rows (46%), and 62 rows (4.4%) are dead. The band is flatter and less vendor-driven than ranks 1–1000: 40% instruction-only and no single publisher dominates the grants except k-skill (stubs) and google/aws (advisory).

### Cited Findings
- Distinct bodies 1,310 of 1,338 live rows. Exact duplicates: 8 groups, 36 rows; six belt-skill bodies, each present in 5 mirror repos (`qu-skills`, `skills-shell`, `bankai-skills`, `its-a-skill-issue`, `beltsh`), 4 lark alias bodies, 2 mcp-use bodies. `whytryharder/superpowers` (5 rows) is a further belt mirror with different text.
- Template families (name-prefix within a source, 3 or more rows, or the k-skill stub): 88 families; biggest: k-skill stubs 77, google/skills `google-*` 25 and `gke-*` 19 and `agent-*` 13, claude-seo `seo-*` 25, lark 23, cargo-skills 18, aws 18, Shopify 16, asc 15, MSW 12, firecrawl 11. 729 rows (54%) are in no family.
- Top 8 sources hold 46% of rows: ecc 162, awesome-copilot 160, k-skill 77, google/skills 76, wshobson/agents 69, aws/agent-toolkit 46, samber 32, lark 27.
- Dead 62 (4.4%; 544,202 of 13,640,902 installs = 4.0%), deprecated redirect stubs 20, alias stubs 4, recovered-from-history 45. k-skill stubs 77 rows account for 851,522 installs (6.2%).
- Comparison with ranks 1–1000 (first survey, [report](../../reports/Skill%20capability%20vocabulary%20survey.md)): there the coverage "current" was 25–45% and the core was service/vendor driven (lark, RunComfy, Azure, Convex, gws; 33 background-process rows in 326–550 and 17 in 776–1000 for dev servers). Here dev-server/daemon is under 4% (localhost 46, daemon 9). Services are 27% of rows in both bands, but 55% of services here are cloud advisory (gcloud 66 + aws 49 + kubernetes 29 of 367).

### Inferences
- Dead and stub rows (62 + 20 + 4 = 86, 6.1%) can be dropped from demand counts; k-skill should count as one family.
- Excluding k-skill, belt mirrors and dead rows leaves about 1,210 independent rows, and the 0.6.0 clean share rises to about 86%.
- Because a few publishers produce 46% of this band, vocabulary decisions driven by per-row counts here would over-weight Google, AWS and Lark; per-family counts (88 families plus 729 singletons) are a better demand measure.

### Gaps
- Near-duplicate bodies (e.g. google/skills `gke-*` that differ by a few lines) were grouped by name prefix, not by text similarity.
- Install counts on dead rows show leaderboard inflation noted as an open question in the first report ("deleted skills keep their ranks"); not tested further.
