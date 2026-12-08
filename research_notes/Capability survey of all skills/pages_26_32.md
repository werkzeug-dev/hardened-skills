# Capability needs of skills.sh "All Time" ranks 5201–6600 (API pages 26–32), tested against the proposed 0.6.0 vocabulary

Data: 1400 rows from `https://skills.sh/api/skills/all-time/{26..32}`, fetched 2026-12-08. Per-row labels: `pages_26_32.tsv` in this directory. Reference documents: [0.5.0 draft](../../contract/0.5.0/README.md) and the [first survey](../../reports/Skill%20capability%20vocabulary%20survey.md). All counts below are of the TSV; "bodies" means distinct `body_hash` values (SKILL.md body, whitespace-normalised).

**Reading guide.** Counts come from a regex scanner plus family rules plus hand corrections, not from reading all 1400 skills. Measured error is in the last section (about 12% of cells, two thirds of rows have at least one wrong cell). Treat every percentage as ±5 points. The least reliable columns are `read`/`write`, `category`, `services` access/via and `tools`. The columns behind the headline answers (fits, refused, network, browser, git, forge) are better.

## 1. How many rows and bodies need each grant, and what share fits 0.5.0 vs 0.6.0?

### Takeaway
Most skills in this band need nothing beyond reading and writing the project: 492 of 1192 live skills (41%) outside the pentest family need no grant but `read`/`write`. 0.6.0 fits 86% of all 1400 rows outright and 99.8% outright or partially, against 58% and 79% for 0.5.0. The two grants that matter most are `services` (20% of rows) and `tools` (24%); the biggest single failure of 0.5.0 is `services` via CLI or HTTP (216 live rows).

### Cited Findings
- Slice shape: 1400 rows, 296 sources, 1394 distinct bodies; 160 sources have one row; the top 10 sources hold 35% of rows and the top 25 hold 54% ([API pages](https://skills.sh/api/skills/all-time/26), [TSV](pages_26_32.tsv)). Total installs 5,834,479 (about 4,166 per row).
- Fit: 0.5.0 y/partial/n = 818/285/297 rows (58%/20%/21%); 0.6.0 y/partial/n = 1199/198/3 (86%/14%/0.2%). Excluding the pentest family and dead rows: 0.5.0 714/184/294 of 1192; 0.6.0 1095/95/2 of 1192 (92% y). By bodies: 816 (0.5.0) vs 1197 (0.6.0) of 1394 fit outright ([TSV](pages_26_32.tsv)).
- Why 0.5.0 fails ("n", live rows, a row can have several reasons): `services` via cli/http 216, refused needs 97, bundled scripts 81 (partial for most), global install 72, tenant host suffix 28, localhost 27, browser session 19, provider generate 8 ([TSV](pages_26_32.tsv), `gap_note`). The refused-needs figure double counts rows already in the other reasons.
- Rows and bodies per grant (all 1400 rows; the pentest family adds 101 to `network: public`, and to `tools` where noted):

| Grant | Rows | % | Bodies |
|---|---|---|---|
| read project (coarse) | 829 | 59% | 825 |
| write project | 507 | 36% | 503 |
| `$OUTPUT_DIR` (output dir named) | 272 | 19% | 272 |
| git read / local / push | 52 / 44 / 21 | 3.7 / 3.1 / 1.5% | 52 / 44 / 21 |
| run project-code | 152 | 11% | 148 |
| run install (project deps) | 166 | 12% | 162 |
| run scripts (bundled) | 195 | 14% | 191 |
| run agents (external CLI) | 5 | 0.4% | 5 |
| tools (named program) | 339 | 24% | 335 |
| network hosts | 279 | 20% | 275 |
| network `*.domain` tenant hosts | 35 | 2.5% | 35 |
| network public | 173 (72 without pentest) | 12% | 173 |
| network localhost (own dev servers) | 35 | 2.5% | 35 |
| provider search / generate | 71 / 8 | 5.1 / 0.6% | 71 / 8 |
| browser isolated / session | 14 / 19 | 1.0 / 1.4% | 14 / 16 |
| services (any) | 275 | 20% | 271 |
| ... write / spend | 156 / 35 | 11 / 2.5% | 152 / 35 |
| ... via mcp / cli / http | 117 / 134 / 95 | 8 / 10 / 7% | 117 / 130 / 95 |
| forge read / write | 13 / 18 | 0.9 / 1.3% | 13 / 18 |
| activation: session | 9 | 0.6% | 9 |

- Rows needing anything beyond read/write (run, tools, network, provider, browser, services, forge or git): 802 of 1400 (57%); of live non-pentest rows 700 of 1192 (59%) ([TSV](pages_26_32.tsv)).
- Largest services: celigo 24 (all one family), fmp 23, aws 21, gcp 20, openai 13, longbridge 11, inference.sh/belt 11, salesforce 10, base44 9, gemini-api 8, connectors 7. Largest tools: curl 108, jq 52, docker 23, gcloud 19, aws 16, kubectl 11, openssl 11 ([TSV](pages_26_32.tsv)).
- `spend` is an upper bound: of 35 rows, 15 are FMP, 3 finviz and 2 alpaca keys where the text talks about quotas rather than billing. Clear paid use: inference.sh/belt 11, firecrawl 2, runpod 2, elevenlabs 1, gemini-api 1 ([TSV](pages_26_32.tsv)).

### Inferences
- The 0.6.0 gain in this band is almost entirely `services` via cli/http plus `tools`; `browser`, `provider` and `forge` together touch under 7% of rows.
- 0.6.0's `partial` rows are the pentest family (101) and rows with a refused need (about 96); nothing else is routinely uncovered.
- `network: public` is the least informative grant here: 101 of 173 rows are pentest playbooks that need arbitrary targets, not "any HTTPS host".

### Gaps
- `read`/`write` are heuristic (domain keywords, commands). Their error is the largest of any column, so the table above should not be used to size read/write.
- Install-weighted figures were not computed; mirrors are rare here so install weighting matters little.

## 2. Which needs does 0.6.0 still leave uncovered, how frequent, and are any new compared with the first survey?

### Takeaway
Beyond the seven refused needs (96 rows, 7%), the one large uncovered need is offensive-security work against arbitrary targets (101 rows, 7.2%), which the first survey's report neither grants nor lists as refused. Smaller new or under-served patterns: unnamed optional connectors, desktop-app MCPs (Blender, Unity, Figma desktop, Roblox Studio) and git hooks installed into `.git/hooks`.

### Cited Findings
- **Pentest playbooks** ([yaklang/hack-skills](https://github.com/yaklang/hack-skills), 101 rows, 101 bodies, 7.2% of the slice): text-only playbooks full of `curl`, `nmap`, `hashcat`, `frida`, `adb` and `gdb` commands against `TARGET` hosts, raw TCP services (Redis, Rsync, AJP), Kubernetes API servers and local privilege escalation. 0.6.0's `network: public` is port 443 only and `tools` must be named and installed; neither expresses "authorised target host and port list". The report's out-of-scope list and the contract do not name this class (a `grep` for pentest in the report returned nothing; the term appears only in the starred-repo notes) ([report](../../reports/Skill%20capability%20vocabulary%20survey.md), [TSV](pages_26_32.tsv)). Labelled by family rule after reading 7 of them; the other 94 are not individually read.
- **Refused needs in the TSV** (rows/bodies): self-install 56/52, bundled-mcp 16/16, agent-config 12/12, transcripts 6/6, daemon 5/5, money-transfer 5/5, hooks 4/4, publish 2/2, bot-evasion 1/1; any refused 100/96 (7%). These counts come from regexes with hand review of all 82 flagged items in the first pass; 30 were removed as false positives, so the final numbers are checked but not exhaustive ([TSV](pages_26_32.tsv)).
- Self-install is dominated by instructions telling the user to run `npx skills add` for a companion skill: beltsh/superpowers 11, bmad-test-architecture 9, aaron-he-zhu 6, zsxq 5 ([TSV](pages_26_32.tsv)).
- **Git hooks** (not agent hooks): sentimony/skills `dashfix` and `negafix` install a `commit-msg` hook through `git rev-parse --git-path hooks`; 0.6.0 disables git hooks unless `run: project-code` ([sentimony/skills](https://github.com/sentimony/skills), [report](../../reports/Skill%20capability%20vocabulary%20survey.md)). The first survey's hook refusal is about agent hooks.
- **Unnamed optional connectors**: 7 Anthropic knowledge-work skills use `~~category` placeholders ("if connected to email via MCP") with no vendor ([anthropics/knowledge-work-plugins](https://github.com/anthropics/knowledge-work-plugins)); the other 14 in that repo mention connectors in prose. 0.6.0's `services.<id>` needs a vendor id at manifest time.
- **Desktop-app MCP**: 13 rows control a local app through its MCP (figma 6, blender 4, unity 2, roblox 1). This fits `services` via mcp but the "service" is a local process, not an account; the consent text ("your account") is wrong for it ([TSV](pages_26_32.tsv)).
- **Tenant hosts**: 35 rows (celigo 24, grafana 8, others 3) need `*.domain`-style hosts. `*.integrator.io` is not on the Public Suffix List, so 0.6.0's rule accepts it ([report](../../reports/Skill%20capability%20vocabulary%20survey.md)); a cloud-regional set (`api.au.integrator.io`) is also needed.
- **Schedulers and tunnels** (cron, launchd, ngrok): 5 rows, already listed as outside the contract ([report](../../reports/Skill%20capability%20vocabulary%20survey.md)).
- 134 live rows mention paths under `~/.<tool>/` or `~/.config/...` (home state, read or write not separated), which `$SKILL_STATE` covers if the harness maps it ([TSV](pages_26_32.tsv)).

### Inferences
- New relative to the first survey: pentest (large), git hooks, unnamed connectors and desktop-app MCPs (small). Everything else in the refused list reappears at the first survey's scale or lower: hooks 0.3%, agent-config 0.9%, transcripts 0.4%, bot-evasion 0.1%.
- Bot evasion is nearly absent (1 row, Actionbook's `--no-stealth` option); one more row (starchild web-crawler) describes anti-bot fallbacks without a script that evades.
- Money transfer and trading is rare (5 rows: Binance, Longbridge order commands, OKX earn-hunter live trading); read-only market analysis dominates (FMP 23, longbridge 11, alpaca 4).

### Gaps
- I did not read the other 94 pentest skills; if any state "never touches live targets", the 7% is an upper bound for the arbitrary-target need.
- Only 6 of the 9 `activation: session` hits are plausible (the regex also matches "every response" in prose rules); I did not hand-verify them.

## 3. Which proposed grants or values are never used in this slice?

### Takeaway
No value is completely absent except `forge:<owner>/<repo>` for a third-party repo (0 rows detected). `provider: generate`, `run: agents` and `activation: session` are used by 8, 5 and 9 rows. `spend` has about 17 clear cases.

### Cited Findings
- `forge` third-party (0 rows): my scanner cannot see the target repo; the 18 forge-write rows are all `gh` commands on the user's own repo ([TSV](pages_26_32.tsv)). This is "not measurable", not "not needed".
- `run: agents`: 5 rows (cursor-delegate, ruflo, skill-designer, gemini, codex); all call external agent CLIs, which supports narrowing to external agents ([TSV](pages_26_32.tsv)).
- `provider: generate`: 8 rows, 6 after tightening to explicit `$imagegen`/`image_gen` tool use. Image/video skills in this band (minimax-h3, awesome-gpt-image-2) mostly write prompts for a person to paste; those need nothing ([TSV](pages_26_32.tsv), [minimax-ai/minimax-h3](https://github.com/minimax-ai/minimax-h3)).
- `browser: session` 19 rows vs `isolated` 14. Session rows are real-Chrome control (playwriter, chrome-automation, browser-use, zsxq login); several `isolated` rows come from loose keyword hits. Both values are used ([TSV](pages_26_32.tsv)).
- `git: push` 21 rows and `forge: write` 18 rows: both used, always for the user's own repo ([TSV](pages_26_32.tsv)).
- `localhost:<port>` (fixed port): not measured separately; 35 rows need only `localhost` (own dev server or local app), none were distinguishable as "already running service on a port".

### Inferences
- `provider: generate` and `activation: session` are rarer than 1% each. They are cheap to keep but this band gives them no support.
- The `read`/`write` pair, `run`, `tools`, `network`, `services` and `git` carry the weight.

### Gaps
- `localhost:<port>` and `forge:<owner>/<repo>` need a text-level read of ports and `gh -R` flags that the scanner does not do.

## 4. What share is mirrors, templates or dead, and how does this band differ from ranks 1–1000?

### Takeaway
Exact mirrors are almost absent (2 duplicated bodies, 8 rows). The band's distinguishing features are dead upstream skills (7.6% of rows), template families that produce most of the vendor needs (celigo, base44, yaklang, tradermonty), and far fewer vendor-account and spend needs than ranks 1–1000.

### Cited Findings
- Mirrors: 2 bodies shared by more than one row (5 rows and 3 rows); 12 skill names recur across sources but are different skills (for example `testing`, `code-review`) ([TSV](pages_26_32.tsv)). The belt/inference.sh mirror family seen in ranks 101–1000 appears once, as `beltsh/superpowers` (11 rows).
- Dead or unreadable: 97 rows were not found upstream and were classified from the skills.sh page preview only (sf-skills 32, dotnet-agent-kit 18, awesome-llm-apps 8, others); 9 rows are hosted off GitHub and unreadable; 1 is a deprecated stub; 3 more off-GitHub rows were read through `/.well-known/skills/` ([skills.sh example page](https://skills.sh/forcedotcom/sf-skills/platform-agentsetup-categories-fetch)). Total dead or unreadable 107 rows (7.6%), 431,713 installs (7.4%). The first survey found 8.9–16% of each slice deleted upstream ([report](../../reports/Skill%20capability%20vocabulary%20survey.md)). 25 more rows matched a renamed folder by fuzzy name; they are flagged in `gap_note`.
- Template families: [celigo/ai](https://github.com/celigo/ai) 24 rows (one vendor, one service), [base44/skills](https://github.com/base44/skills) 9, [yaklang/hack-skills](https://github.com/yaklang/hack-skills) 101, [tradermonty/claude-trading-skills](https://github.com/tradermonty/claude-trading-skills) 54 (23 FMP-key clients, scripts for all), [minimax-h3](https://github.com/minimax-ai/minimax-h3) 8. These five sources account for 196 rows (14%) and almost all `services` rows that share a single vendor.
- Comparison with the first survey's ranks 1–1000 merged table ([report](../../reports/Skill%20capability%20vocabulary%20survey.md)) against this band (live, without pentest):

| Need | Ranks 1–1000 | This band |
|---|---|---|
| Vendor account | 45% | 23% |
| ... writes to it | 28% | 13% |
| ... spends | 19% | 3% (upper bound) |
| Named program, not project code | 42% | 24% |
| Runs project code | 24% | 13% |
| Output/artifact dir | 19% | 23% |
| Browser | 9% | 2.8% |
| `network: public` | 8% | 6% |
| `git` local / push | 3% / 1% | 3.7% / 1.8% |
| Fits 0.5.0 as written | 34% | 60% (714 of 1192) |

- Category mix (live, no pentest, 1192 rows): instruction-only 527 (44%), coding-workflow 330, api-client 187, infra-cloud 62, cli-wrapper 56, doc-generation 14, browser 14, agent-config 2 ([TSV](pages_26_32.tsv)).

### Inferences
- The long tail is dominated by guidance (frameworks, personas, methodology). That is why vendor-account and spend shares fall while `$OUTPUT_DIR` and git stay level.
- Because the first survey sized 0.5.0 coverage at 34% and this band at 60% by the same definition, the "34% fit" figure should not be extrapolated beyond ranks 1–1000.
- The comparison is approximate: the earlier table counts hand-read records and a keyword upper bound, mine a scanner with measured error; the definitions of "vendor account" differ slightly (I count MCP connectors and CLI use; the earlier table also counts API-key skills).

### Gaps
- "Browser 9%" in the first survey includes headless test tooling; I counted only skills that drive a browser.
- Skills.sh counts are cumulative, so the 97 dead rows still rank; I could not recover their last version from git history in the time available.

## 5. How reliable are these counts?

### Takeaway
About 12% of classified cells were wrong in a held-out hand check, which is better than the 15–22% of the earlier scanners but still large.

### Cited Findings
- Method: pages fetched from the API ([page 26](https://skills.sh/api/skills/all-time/26)); each source cloned with `git clone --depth 1 --filter=blob:none --no-checkout`, sparse-checked out to SKILL.md plus skill-folder text files, copied to a 110 MB corpus and the clone deleted; 296 sources, 1291 skill folders read directly, 97 by skills.sh page preview, 3 by well-known URL, 9 unreadable. Scanner started from `scan_551/scan.py` and `classify.py`, then rewritten (shell-fence extraction, bundled-script detection, service evidence by CLI/MCP/host-plus-credential, family rules) ([scan_551](file:///private/tmp/claude-501/s/638271843482/scratchpad/scan_551), working dir `/private/tmp/claude-501/s/638271843482/scratchpad/all_p26/`, scripts `classify.py`, `final.py`). Nothing from a skill was executed.
- Hand reading: about 140 skill reads in total (37 + 47 + 12 tuning reads; 42 held-out reads, 4 of them chosen from refused-flagged rows), plus review of all 82 refused-need evidence lines. 93 rows carry `label_source=hand` (corrections I entered), 191 `family`, 1116 `auto`.
- Held-out sample (seeded random, stratified by category, 42 skills, 11 cells each): 55 wrong of 462 cells (11.9%); 28 of 42 rows (67%) had at least one wrong cell. Errors by column, approximately: services/access/via 12, category 9, network 8, `read`/`write` 7, `tools` 7, `browser` 3, `git` 3, `run` 3, `refused` 3, `provider` 2. This sample was measured before three last fixes (tighter connector rule, stub-skill rule, `allowed-tools: Bash(x:*)` bins) and before the `provider: generate`/activation tightening, so the figure is for the earlier classifier. Corrections for the wrong rows in the sample were entered by hand, which makes those rows slightly better than the rest.
- Systematic errors found and fixed: README files in skill folders produced false self-install and hook hits; skills.sh previews inserted an install line; `python scripts/x.py` was counted as project code; vendor hosts mentioned in docs created false `services`; "connector" prose created fake connectors; browser keywords in routing tables.
- Remaining known biases: instruction skills that mention a CLI in prose are missed (`tools` under-counted; 5415, 5457, 5252 in the sample); skills that call an API through a bundled script with an env key but no literal host are partly missed; `read`/`write` over-assign `project` to coding-guidance skills; `spend` over-counts quota-limited free tiers.

### Inferences
- Treat the shares as ±5 points. The qualitative ranking (guidance ≫ vendor accounts ≈ tools ≫ browser, provider, forge) is stable across the three sampling rounds.
- The share of rows labelled by hand or family is 20%; the largest family-labelled blocks (pentest 101, celigo 24, base44 9, swift-ios 47, finance-skills 10) inherit their error from 2–6 hand reads each.

### Gaps
- No second reader; the hand labels are one person's judgement.
- Dead rows (97) carry label_source `auto` from a short preview; their fits are guesses.
