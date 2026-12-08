# Capability needs of skills.sh "All Time" ranks 3801–5200 (API pages 19–25), tested against the proposed 0.6.0 vocabulary

Data: [pages_19_25.tsv](pages_19_25.tsv), 1400 rows, one per ranked skill, 27 columns as specified. Scanner, corpus and logs: `/private/tmp/claude-501/s/638271843482/scratchpad/all_p19/` (`classify2.py`, `finalize2.py`, `hand.tsv`, `stats.txt`, `clusters.json`). Ranking fetched 2026-12-08 from [skills.sh API page 19](https://skills.sh/api/skills/all-time/19) through [page 25](https://skills.sh/api/skills/all-time/25). All counts below are computed from the TSV unless marked as a hand count. Percentages use 1362 live rows (1400 minus 38 dead) unless stated.

Value conventions in the TSV, because the brief left them open: `read` = none | project | project+home (mentions a `~/` path); `write` = none | project | output_dir; `network` and `refused_need` may hold comma lists; `service_via` may be `tcp` (my addition, see Q3); `services` holds vendor ids; `service_access` is `id=read|write` plus `+spend`. `label_source`: hand 77, family 126, auto 1197.

## 1. How many rows and distinct bodies need each grant, and what share fits 0.5.0 vs the proposed 0.6.0?

### Takeaway
The band is dominated by knowledge skills (46% instruction-only) and project-code skills (26%). Under the proposal, 94.4% of live rows fit 0.6.0 outright, against 52.6% for 0.5.0. The gain comes mainly from `services` (25% of rows), then `tools`, `run: scripts` and `localhost`.

### Cited Findings
Counts are rows, then distinct bodies (exact normalized body hash, merged with 5-word-shingle Jaccard ≥ 0.7 clusters), then share of 1362 live rows. Source: [pages_19_25.tsv](pages_19_25.tsv), [stats.txt](file:///private/tmp/claude-501/s/638271843482/scratchpad/all_p19/stats.txt).

- Corpus: 1400 rows from 256 sources. 1362 have a skill folder (1294 found at upstream HEAD, 68 recovered from the last upstream version through the GitHub API). 38 are dead. Exact bodies 1344, 1337 after merging near-duplicates. — [skills.sh API](https://skills.sh/api/skills/all-time/19)
- Categories (rows): instruction-only 629 (46.2%), coding-workflow 358 (26.3%), cli-wrapper 158 (11.6%), api-client 74 (5.4%), infra-cloud 69 (5.1%), doc-generation 54 (4.0%), agent-config 15 (1.1%), browser 5 (0.4%). `behaviour` 0. Install-weighted, instruction-only is 45% of the 8.24M installs. — TSV
- Grant table (rows / distinct / share):

| Grant (0.6.0 term) | Rows | Distinct | Share |
|---|---|---|---|
| read: project | 647 | 647 | 47.5% |
| read: none | 553 | 530 | 40.6% |
| write: project | 695 | 695 | 51.0% |
| write: `$OUTPUT_DIR` only | 40 | 40 | 2.9% |
| `$OUTPUT_DIR` used at all (output_dir=y) | 51 | 51 | 3.7% |
| git read / local / push | 67 / 46 / 17 | 67 / 46 / 17 | 4.9% / 3.4% / 1.2% |
| run: project-code | 360 | 360 | 26.4% |
| run: install | 185 | 185 | 13.6% |
| run: scripts (bundled, executed) | 160 | 160 | 11.7% |
| run: agents (external agent CLIs) | 8 | 8 | 0.6% |
| tools (any named program) | 438 | 438 | 32.2% |
| network: hosts | 104 | 103 | 7.6% |
| network: `*.domain` (aws, gcp, salesforce, lark tenants) | 122 | 122 | 9.0% |
| network: public | 115 | 114 | 8.4% |
| network: localhost | 109 | 109 | 8.0% |
| network: none | 989 | 967 | 72.6% |
| provider: search / generate | 39 / 41 | 39 / 41 | 2.9% / 3.0% |
| browser: isolated / session | 39 / 5 | 39 / 5 | 2.9% / 0.4% |
| services (any) | 345 | 345 | 25.3% |
| …via cli / http / mcp / tcp | 228 / 83 / 57 / 6 | same | 16.7% / 6.1% / 4.2% / 0.4% |
| …write / spend / read-only | 193 / 102 / 152 | same | 14.2% / 7.5% / 11.2% |
| forge read / write / third-party | 20 / 11 / 1 | same | 1.5% / 0.8% / 0.1% |
| activation: session | 0 | 0 | 0% |

  The distinct column equals the row column almost everywhere because mirrors are rare in this band (Q4).
- Fit: 0.5.0 y 716 (52.6%), partial 381 (28.0%), n 265 (19.5%). 0.6.0 y 1286 (94.4%), partial 51 (3.7%), n 25 (1.8%). Distinct bodies: 0.5.0 y 693, 0.6.0 y 1261. Install-weighted: 0.5.0 y 51%, 0.6.0 y 92%. — TSV
- Why rows miss 0.5.0 (rows can have several; from `gap_note`): credentialed vendor service 279, named tool 275, bundled script 158, global tool install 135, `*.domain` hosts 122, localhost 108, spend 86, output dir 51, browser 43, provider generate 41. — TSV
- Services by publisher: 188 of the 345 service rows come from seven publishers (aws/agent-toolkit 44, forcedotcom/sf-skills 43, claude-office-skills 30 (SaaS ids kept by the family rule), google/skills 27, firecrawl 15, goldsky 15, coralogix 14). The largest ids are aws 48, salesforce 42, gcp 29, firecrawl 15, goldsky 15, coralogix 14, kubernetes 13. — TSV
- Access mix among the 345 service rows: write only 127, read only 105, spend+write 50, read+spend 47, read+write 11, read+spend+write 5. — TSV
- Frontmatter fields seen (rows): `allowed-tools` 124, `mcp` 106, `compatibility` 72, `disable-model-invocation` 49, `context` 2, `requires` 1. `alwaysApply: true` appears once (cursor/plugins `setup-pstack`, which writes such a rule). — TSV scan

### Inferences
- `services` is the largest single reason a row misses 0.5.0 (279 of the 646 rows that are partial or n). Because it concentrates in a few cloud and SaaS publishers, the 0.6.0 gain depends on brokering `aws`, `gcloud`, `sf`, `cx`, `goldsky` and `firecrawl` CLIs. If a harness cannot broker credentialed CLIs, about a quarter of the rows stay at 0.5.0 level.
- `tools` or `run: scripts` touch 505 of 1362 rows (37%), so they are not edge grants here.
- Install-weighted and row-weighted fits agree within about 2 points.

### Gaps
- Grant detection is regex-based with the error rates in Q5. Rows with `label_source=auto` (1197) are unverified individually.
- `run: install` mixes project dependency adds with global tool installs in prose. Treat 13.6% as an upper bound for the narrowed 0.6.0 meaning.
- `spend` is heuristic: vendor in a paid list, or the text mentions credits, billing, per-call price or x402. Treat 7.5% as an upper bound.

## 2. Which needs are still uncovered by 0.6.0, how frequent, and what is new compared with the first survey?

### Takeaway
Only 5.6% of live rows (76) are not a clean 0.6.0 fit, and almost all of those are the "seven things to refuse". About half of those flags are false positives on hand check, so the real figure is nearer 3%. One need is new and not covered: skills that reach a vendor over a raw protocol (SMTP, IMAP, SSH, database wires) from a bundled script, which fits none of `via: mcp|cli|http`.

### Cited Findings
Flags are regex-derived; counts are rows (TSV `refused_need`). Source: [pages_19_25.tsv](pages_19_25.tsv).
- Any refused need: 68 rows (5.0%). agent-config 20 (1.5%), daemon 11 (0.8%), self-install 11 (0.8%), transcripts 9 (0.7%), publish 9 (0.7%), hooks 6 (0.4%), money-transfer 6 (0.4%), bundled-mcp 4 (0.3%), bot-evasion 3 (0.2%). — TSV
- Precision check on 13 auto-flagged rows whose trigger line sat in SKILL.md (hand count): 7 genuine, 6 false positives. False positives were a malware-analysis rule skill listing LaunchAgents paths (daemon), a skill-install-directory path (agent-config), a "do not install" instruction, a nuget publish-workflow audit, and a persona-prompt note about "transcript". Genuine ones included writing MCP config for Cursor and Claude Code, `msstore publish`, and reading `~/.claude/projects` subagent folders. — hand reading of corpus
- Raw-protocol service: [email-smtp-send](https://skills.sh/api/skills/all-time/20) (rank 4010, tiangong-ai) runs a bundled script that sends mail over SMTP and appends to IMAP with env credentials. The proposed `via` values (`mcp`, `cli`, `http`) have no route for it. The scanner finds 6 such rows with a bundled-script SMTP, IMAP, SSH, database or Redis client; 1 was hand-confirmed. I rated it 0.5.0 n, 0.6.0 partial. — TSV, hand reading
- Decorative service declarations: 106 of the 117 claude-office-skills rows (and no other skill in the band) carry an `mcp:` frontmatter block such as `mcp: server: project-mcp` with tool lists like `asana_create_task`. No real server is named, so `via: mcp: <url|registry name|configured server>` cannot be filled in. Hand reading of 3 of them (Jira, email-marketing, deep-research) found instruction-only content. I set them to instruction-only through a family rule. — TSV (`gap_note`), hand reading
- Redirect stubs: `eval-engineering` (rank 4229, langchain-ai) is a 1-paragraph "moved to langchain-eval-engineering" pointer with `npx skills add`. It needs nothing and is counted `other`. — hand reading
- Memory-file writes are a non-issue here. `CLAUDE.md`, `AGENTS.md` or `GEMINI.md` writes were not counted as refused, matching the proposed rule. The refused agent-config rows target `.cursor/`, `.claude/settings`, `.mcp.json`, `~/.claude/...` or `.agents/`. — TSV
- `network: localhost` is common (8.0%) and `localhost:<port>` for an already-running service is not needed. Dev servers and docs servers account for the 109 rows. — TSV
- New vs first survey: raw-protocol services and decorative MCP declarations (above). Everything else in the refused list matches [Seven things the vocabulary should refuse](../../reports/Skill%20capability%20vocabulary%20survey.md).

### Inferences
- The refused list does not need a new member. A refused need is rare in this band: about 3% after correcting for false positives, against 5% flagged.
- A fourth `via` value (raw TCP: `smtp`, `imap`, `ssh`, `postgres`) is wanted by a handful of rows. In this slice it is cheaper to leave these at "partial" than to add a grant, because a TCP broker would reintroduce the credential-in-run problem `services` was meant to solve.
- Decorative `mcp:` blocks mean a harness reading frontmatter must not infer a service need from a bare `mcp: server:` key without a resolvable server identity.

### Gaps
- I did not read the 12 `agent-config` and `publish` rows that only matched in references files. The `in refs` rows are unverified.
- A `publish` need such as `asc ... submit` or `msstore publish` conflicts with the 0.6.0 rule "package publishing stays without capability" only if app-store submission counts as publishing. 9 rows; unresolved whether they are `services: write`.

## 3. Which proposed grants or values are never used, or used by almost nothing?

### Takeaway
`activation: session` is used by 0 rows beyond a skill that writes an always-applied rule. `run: agents` (0.6%), `forge: write` (0.8%), `forge: third-party` (0.1%) and `browser: session` (0.4%) are near zero. `provider` is used by about 3% each way.

### Cited Findings
- `activation: session`: 0 of 1362 rows. The only `alwaysApply: true` is rank 4308 `setup-pstack`, a Cursor skill that writes an always-applied rule (refused agent-config). The cursor/plugins "principle-*" skills are conditional ("Apply when ...") and `disable-model-invocation: true`. — [pages_19_25.tsv](pages_19_25.tsv), hand reading
- `run: agents`: 8 rows (0.6%), all external agent CLIs (`claude -p`, `codex exec`). In-session sub-agents (Task or Agent tool) are named in 117 rows (8.6%), so the proposal that in-session sub-agents need no grant matches the band. — TSV, text scan
- `forge: write` 11 rows, `third-party` 1 row, `read` 20 rows. — TSV
- `browser: session` 5 rows (sentry-cli, playwright-skill, browser-automation, printing-press-amend, presentation); regex-matched and not hand-verified, so some are probably isolated or false. `isolated` 39. — TSV
- `provider: search` 39 rows; `generate` 41 rows. `WebFetch` or `WebSearch` named in 45 rows (3.3%). — TSV, text scan
- `git: push` 17 rows (1.2%), matching the first survey's 1%. — TSV
- The always-available `show` action: `open <file/url>` appears in 10 rows (0.7%). — text scan

### Inferences
- Candidates for deletion or deferral from 0.6.0 in this band: `activation: session` and `forge: third-party`. Whether the first survey's higher counts justify keeping them is outside this slice.
- A `show` action is nearly unused here, so its cost is low but so is the demand.

### Gaps
- `provider: generate` (41 rows) is regex-matched on image, video and speech model names and is not hand-verified. It may be inflated by skills that only mention such models.

## 4. How much of this band is mirrors, templates or dead skills, and how does it differ from ranks 1–1000?

### Takeaway
Exact mirrors are rare here (1.8% of rows sit in near-duplicate clusters), but series templates are large: claude-office-skills (117) and samber dev-event-organizer (71) are 13.4% of the band. Removed-upstream skills are 7.5% (37 unrecoverable, 68 recovered), below the 8.9–16% range of the first survey. The band has fewer vendor accounts, much less spend and less install-heavy tooling than ranks 101–1000.

### Cited Findings
- Near-duplicate clusters: 9 clusters covering 34 rows (25 extra rows, 1.8%): analogjs Angular skills (6), langchain-ai quickstarts (6), SEO skills by aaron-he-zhu (4+4+2), nomadamas Korean services (4+2), stablyai (3), langsmith (3). No cross-publisher mirror was found in this band. — [clusters.json](file:///private/tmp/claude-501/s/638271843482/scratchpad/all_p19/clusters.json)
- Series and templates: claude-office-skills/skills 117 rows (8.4%, one frontmatter template, no scripts, 18 with `pip install` snippets); samber/dev-event-organizer-skills 71 rows (5.1%, 68 instruction-only). Sources with 10+ rows: 30 sources, 897 rows (64%). Top 5 sources: 27.9% of rows; top 10: 41.3%. — TSV
- Dead and recovered: 90 rows were not at the repository HEAD. History recovery through the GitHub API found 68 of them (pixijs: 23 skills consolidated into 2, affaan-m/ecc and others). 22 stay missing. 14 more rows failed to clone (api/git 4, qianwen-ai 9, brianlovin/agent-config 1) and 1 `smithery.ai` row had no fetchable index. Of the 38 `other` rows, 37 are dead (2.6%: 32 not found upstream incl. the 10 failed clones, 5 non-GitHub sources) and 1 is a redirect stub. Dead by source: qianwen-ai 9, affaan-m/ecc 6, okx/onchainos 5, api/git 4, fetcher-sh 3. — TSV, `recover.log`
- First survey for comparison (ranks 101–1000, 764 distinct skills): vendor account 45%, writes to it 28%, spends 19%, one named program 42%, installs software 43%, project code 24%, output dir 19%, browser 9%, background process 10%, `public` 8%, git local 3%, push 1%, deleted upstream 8.9–16%. — [first survey](../../reports/Skill%20capability%20vocabulary%20survey.md)
- This band (ranks 3801–5200, 1362 live): services 25%, writes 14%, spend 7.5%, tools 32%, global install 9% (`curl|sh` 2%), project code 26%, output dir 3.7%, browser 3.3%, background-style localhost 8%, `public` 8.4%, git local 3.4%, push 1.2%. — TSV, text scan
- Median installs in this band: about 5.8k per skill; the band holds 8.24M installs in total. — TSV

### Inferences
- The tail is knowledge-heavy and local-code-heavy. Vendor-account share is about half of the 101–1000 level because the vendor CLI families that dominated there (Lark, RunComfy, gws) are absent and the belt mirrors shrink to 10 rows. The cloud publishers (aws, google, salesforce) take their place.
- Output-dir needs are 5 times rarer than in 101–1000; `$OUTPUT_DIR` will serve few skills here.
- Browser and spend shares fall by a factor of 2–3.
- Note the comparisons mix hand counts (first survey) with a regex scanner (this one), so differences under about 5 points are inside the noise.

### Gaps
- I did not recompute 101–1000 with this scanner, so the comparison is between methods.
- `smithery.ai` row 4234 (`frontend-design`) is marked dead for this survey only because no raw skill file is fetchable.

## 5. Method and measured scanner error

### Takeaway
The scanner shows about 7% wrong cells on a held-out sample of 32 skills, but half of the skills have at least one wrong cell. Errors concentrate in category, services, refused needs and tools. Residual false positives in `refused_need` are the largest risk to the 94% headline.

### Cited Findings
- Pipeline: sparse blob-filtered `git clone --depth 1` per repo, extraction of skill folders under 400 KB per file into a text corpus, clone deletion (peak disk use 141 MB, corpus 136 MB). 4 vendor skills fetched from `/.well-known/skills`. 90 rows recovered or searched through the GitHub history API. Scanner started from `scan_776/` and rewritten into `classify2.py` (commands from fenced shell blocks and inline code, not prose; hosts only from fetch-like lines; token-level write verbs; vendor CLI needs two uses in SKILL.md). Run with `python3 -I`; no skill code executed. — scratchpad `all_p19/`
- Seeded stratified hand sample 1 (seed 20261208): 45 skills read, used to find systematic errors (prose-matched commands and money/daemon false positives, generic-word tools like `try`/`scroll_id`, doc-generation inferred from "report", `--output json`, hosts from reference links, `curl | sh` hosts, decorative MCP, `infra-cloud` on skills that only mention gcloud). All were fixed in the scanner; these 45 are tuned on, so their error is not an independent estimate.
- Held-out sample 3 (seed 99, 32 skills; 29 auto-labelled plus 3 family-rule rows): 32 wrong cells out of 448 compared cells (14 columns: category, git, run, tools, network, provider, browser, services, forge, activation, refused, fits 0.5, fits 0.6, output_dir) = 7.1%; 16 of 32 skills (50%) had at least one wrong cell. Counted before the fixes listed below. — hand count
- Fixes applied after the held-out read: decorative-MCP service ids restricted to a SaaS list, `windows.net` removed from the azure host rule, tcp services only from bundled scripts, bot-evasion needs an evasion verb, money needs trading context, agent-config excludes memory-file writes, agent CLIs dropped from `tools` unless `run: agents`. Residual error after the fixes is not re-measured. — scratchpad
- Earlier scanners in `scan_776/` and `scan_551/` measured 15–22% cell error per the brief; this scanner's definition differs (14 comparable columns, hand count), so the numbers are not strictly comparable.
- The 77 hand-labelled rows (45 + 32) are `label_source=hand`. Rank 3893 (awesome-copilot `update-oo-component-documentation`) was mislabelled dead in the first scan because recovery had not finished; fixed by a rescan.
- Family rules (126 rows): claude-office-skills (decorative MCP, instruction-only), firecrawl/skills (firecrawl CLI, spend, public), google/skills `google-cloud-solution-*` (instruction-only guidance). — `finalize2.py`

### Inferences
- Use shares with an error bar of about ±5 points for each grant and larger for `refused_need` and `services`.
- The scanner rarely misses a vendor service when a CLI is named in SKILL.md, but it over-reads skills whose references name many cloud CLIs (auth0 listed aws, azure and gcp before hand correction).

### Gaps
- Held-out sample is 32 rows; per-grant error rates are not available. Per-family accuracy for the 12 largest families was checked on 2–4 rows each.
- `read` and `write` labels were not scored: whether a "create a PRD" skill writes a file is a judgement call.
- No skill code was executed, so network behaviour of bundled scripts is read from source only.
