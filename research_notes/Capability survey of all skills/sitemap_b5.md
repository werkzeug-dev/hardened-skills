# Off-leaderboard skills (sitemap bucket 5): do they change the 0.6.0 capability vocabulary?

Scope: 1,718 `owner/repo/skillId` entries from the skills.sh sitemap that are not on the all-time leaderboard. They have no rank or install count. Data: [sitemap_b5.tsv](sitemap_b5.tsv), one row per entry, 26 columns as specified. Method and tooling: scanners reused from the earlier 1001–2400 slice (`all_p05/scan.py`, `classify2.py`), adapted in `/private/tmp/claude-501/s/638271843482/scratchpad/sm_b5/` (94 MB total, nothing from a skill was run or installed). State as of 8–9 December 2026. Leaderboard comparison figures come from [Capability survey of all skills](../../reports/Capability%20survey%20of%20all%20skills.md) (Tables 1, 2, 4, 7, 8).

Fetch and labelling summary (own work, reproducible from the TSV):
- 262 repos. Skill folders were fetched by sparse partial clone (`--filter=blob:limit=256k`, deleted after extraction). 1,596 of 1,718 entries were located at first. 32 single-skill repos with a root-level `SKILL.md` were missed by the sparse pattern and re-fetched (31 resolved). Final: **1,595 live, 123 dead.**
- Labels: scanner, then a 67-row seeded stratified random sample read by hand (seed 20261208), then an audit of every flagged row for browser (about 75), refused needs (about 130) and services (all ids), then a fresh 34-row seeded holdout, then 32 root-level rows read by hand. `label_source`: 207 hand, 1,025 family (repo with a hand-read row and at least 8 rows), 486 auto.
- Duplicate check against the leaderboard: sha1 of the whitespace-normalised, lower-cased body compared with the `body_hash` columns of the six leaderboard TSVs (prefix match, 10 hex digits). For names shared with ranks 1–1000, which have no hash column, I hashed those skills' bodies from existing clones. Ranks 1–100 were not hashed.

## How many rows and distinct bodies need each grant, and what share fits 0.5.0 versus the revised 0.6.0?

### Takeaway
In the 1,595 live rows, 0.5.0 fits cleanly for 58.7% and the revised 0.6.0 fits cleanly for 90.4% (97.5% clean or partial). Distinct bodies equal rows almost exactly (1,594 distinct bodies for 1,595 live rows), so per-body and per-row shares are the same. Because 36.7% of rows sit in eight templated repos, the per-family view is the fairer one and it says the same (0.6.0 clean for 93% of 256 families).

### Cited Findings
Counts are rows (and share of 1,595 live rows), then distinct bodies, then repo-families (a repo with at least 3 rows is one family, otherwise each row is one; 256 families in all). Source: [sitemap_b5.tsv](sitemap_b5.tsv).

| Need | Rows | Share | Distinct bodies | Families | Family share |
|---|---|---|---|---|---|
| Instruction-only (category) | 439 | 27.5% | 439 | 73 | 28.5% |
| Vendor account (`services`, any) | 319 | 20.0% | 319 | 74 | 28.9% |
| ... writes to it | 249 | 15.6% | 249 | 64 | 25.0% |
| ... spends | 105 | 6.6% | 105 | 34 | 13.3% |
| ... via HTTP | 166 | 10.4% | 166 | 56 | 21.9% |
| ... via MCP | 98 | 6.1% | 98 | 12 | 4.7% |
| ... via CLI (needs CLI brokering) | 41 | 2.6% | 41 | 21 | 8.2% |
| ... local app (no credentials) | 14 | 0.9% | 14 | 1 | — |
| `browser` (any) | 36 | 2.3% | 36 | 26 | 10.2% |
| ... `session` | 4 | 0.3% | 4 | — | — |
| `git: push` | 34 | 2.1% | 34 | 24 | 9.4% |
| `git: local` (branch, commit and so on) | 42 | 2.6% | 42 | 25 | 9.8% |
| `forge` write / any | 12 / 26 | 0.8% / 1.6% | — | — | — |
| `run: project-code` | 118 | 7.4% | 118 | 33 | 12.9% |
| `run: install` | 282 | 17.7% | 281 | 97 | 37.9% |
| `run: scripts` | 245 | 15.4% | 245 | 107 | 41.8% |
| `run: agents` | 23 | 1.4% | 23 | 16 | 6.2% |
| `tools` (named bins) | 117 | 7.3% | 117 | — | — |
| `network: hosts` / `suffix` | 264 / 31 | 16.6% / 1.9% | — | — | — |
| `network: public` | 98 | 6.1% | 98 | 46 | 18.0% |
| `network: localhost` | 48 | 3.0% | 47 | 22 | 8.6% |
| `network: user-host` (typed target) | 79 | 5.0% | 79 | 1 | — |
| `activation: session` | 3 | 0.2% | 3 | — | — |
| `$OUTPUT_DIR` (proxy) | 195 | 12.2% | 195 | — | — |

Fit, live rows (same rules as the leaderboard survey: 0.5.0 `n` = browser, credentialed CLI/HTTP service, or any refused need; `partial` = scripts, named tools, MCP write/spend, suffix, localhost, activation; 0.6.0 `n` = a refused need that is the skill's purpose, `partial` = any other refused need):

| Measure | 0.5.0 | 0.6.0 revised |
|---|---|---|
| clean (`y`) | 937 (58.7%) | 1,442 (90.4%) |
| partial | 292 (18.3%) | 113 (7.1%) |
| not fit (`n`) | 366 (22.9%) | 40 (2.5%) |
| clean, one vote per family (majority rule) | 145 of 256 (56.6%) | 239 of 256 (93.4%) |
| clean, rows outside the 8 biggest templated repos | 55.3% | 92.3% |
| clean, rows not duplicating a leaderboard body (1,484 rows) | 57.7% | 90.2% |
| clean, no CLI brokering (strict) | — | 1,421 (89.1%) |
| clean if the 79 `{target}` pentest playbooks are treated as covered | — | about 95% (1,516 non-pentest rows: 95.1%) |

- 0.5.0 failures are dominated by scripts without `project-code` (226 rows), HTTP-credentialed services (166, mostly 100 apify and 45 muapi rows), named tools without `project-code` (99), MCP write/spend (95) and typed targets (79) — [sitemap_b5.tsv](sitemap_b5.tsv).
- Of the 153 rows with a refused need, 78 are the pentest `unscoped-targets` line, so only 75 rows (4.7%, 37 families) have another refused need.
- The 40 rows that fit 0.6.0 `n`: embedded debug probes and serial/CAN (7), agent-config or hook writers (13), runtime-fetched instructions (6), physical Android devices (4), trading (3), docker (5), plus a few overlaps — [sitemap_b5.tsv](sitemap_b5.tsv).

### Inferences
- The leaderboard conclusion carries over: the revised vocabulary covers about nine in ten rows. The off-leaderboard bucket is slightly better on 0.5.0 (58.7% against 52.5% for ranks 1001–9907) and slightly better on 0.6.0 (90.4% against 86.7%) because its refused-need share is lower and it has fewer credentialed CLI skills (2.6% against 11.4%).
- Distinct-body counts add no information here: only 1 row repeats another row's body inside the bucket.

### Gaps
- Single reader. The 5201–9907 slices flagged the same weakness (Open question 8 in the report).
- `read`, `write`, `output_dir`, `run: project-code` and `tools` are proxies from keywords and are not comparable across slices (the report makes the same point). Treat them as order of magnitude.
- Install-weighted shares do not exist for this bucket.

## How do these skills differ from the leaderboard (age, quality, dead or duplicate share, categories)?

### Takeaway
They are very new, many are templated, and they carry less vendor-account weight. Nearly all of the bucket's 238 live repos began in late 2025 or 2026, and 7.0% of live rows are byte-identical re-publications of leaderboard bodies. The notable difference is the absence of exact mirrors inside the bucket and the presence of a large block of API-wrapper and pentest templates.

### Cited Findings
- **Age.** Of 255 repos with readable history, the first commit has median 2026-02-17 (quartiles 2026-01-08 and 2026-04-10). 1,237 of 1,595 live rows (77.6%) are in repos created in 2026, and 1,565 (98.1%) in repos created from October 2025. Only 6 repos began before 2020 (git history, via `git clone --filter=tree:0` of each repo from [GitHub](https://github.com/)). The leaderboard survey did not measure age, so I have no baseline.
- **Staleness.** Median last commit is 2026-11-10; 946 live rows (59%) are in repos pushed within 60 days of 8 December 2026, and 381 (24%) in repos with no commit since before July 2026. 138 of 238 repos have a single live skill row.
- **Category mix** (live rows, 1,595): coding-workflow 611 (38.3%), instruction-only 439 (27.5%), api-client 307 (19.2%), security 89 (5.6%), doc-generation 55, cli-wrapper 36, browser 23, infra-cloud 22, agent-config 13, behaviour 0 (the `behaviour` category fired no row after review). The leaderboard slices reported instruction-only 22–60% by band and 38.2% pooled (Table 2).
- **Need shares against the pooled leaderboard 1001–9907** (Table 2 of the [report](../../reports/Capability%20survey%20of%20all%20skills.md)): vendor accounts 20.0% against 26.8%; writes to them 15.6% against 15.3%; `browser` 2.3% against 5.0%; `git: push` 2.1% against 1.1%; `forge` write 0.8% against 1.2%; `run: agents` 1.4% against 1.3%; `network: public` 6.1% against 9.2%; instruction-only 27.5% against 38.2%; `run: scripts` 15.4% against 15.0%.
- **Credentialed CLI services** are 2.6% of rows and 8.2% of families, against 11.4% of rows pooled on the leaderboard. There are no belt-style bundles: 7 `halt-catch-fire` belt rows in the bucket against 119 mirrored rows in ranks 101–1000.
- **Concentration.** 238 sources; top 5 sources 34.7% of rows, top 10 49.7%. The leaderboard bands show 30–50% for the top 10 (Table 8). The largest repos here: sickn33/agentic-awesome-skills (171 live rows), dylantarre/animation-principles (130), apidojo-io/apidojo-skills (100), elementalsouls/claude-bughunter (82), open-gsd/gsd-core (70), michael-denyer/pstack-claude (60), full-stack-skills/tauri-skills (52), hkuds/cli-anything (46), samuraigpt/generative-media-skills (45).
- **Duplicates of leaderboard bodies.** 111 live rows (7.0%) have the same normalised body as a leaderboard skill: sickn33/agentic-awesome-skills 46, michael-denyer/pstack-claude 29, ibelick/skills 8, composio-community/awesome-codex-skills 6, halt-catch-fire/mutiny 6, nexu-io/open-design 4, am-will/codex-skills 3, genkit-ai/skills 3, tfriedel/claude-office-skills 3 (and a few singles) — [sitemap_b5.tsv](sitemap_b5.tsv). Only ranks 101+ and 1001+ could be hashed with full coverage, so this is a lower bound for ranks 1–100.

### Inferences
- The bucket is not a pile of abandoned old skills. It is a younger, still-active tail (about 60% of rows pushed in the last 60 days), and its main distortion is a handful of generated families.
- Age is plausibly why `browser` is lower and `git: push` is higher: new publishers write more workflow skills and fewer scraping skills. That is an inference; I have no controlled comparison.

### Gaps
- No skills.sh page was fetched. The sitemap gives names only, so I cannot say why an entry is off the leaderboard (never installed, delisted or unranked). I did not test the `https://www.skills.sh/<owner>/<repo>/<skillId>` pages because all but 1 of the non-obvious cases resolved from the repo trees.
- No install counts exist for these rows. No leaderboard age baseline exists.
- Repo creation date is approximated by the oldest reachable commit. Repos imported with full history show earlier dates.

## Do any needs appear that the revised 0.6.0 does not cover and the earlier report did not list?

### Takeaway
Nothing structurally new, but four patterns deserve a sentence in the vocabulary notes: embedded debug probes and serial/CAN adapters, publisher cross-promotion through runtime-fetched `SKILL.md` links, "recommend an MCP server" boilerplate in an entire vendor family, and real-world actuation through a cloud API (one skill). All are small (under 1.5% of rows each).

### Cited Findings
- **Embedded hardware probes and serial ports.** The zhinkgit/embeddedskills family has J-Link, OpenOCD, probe-rs, a serial port tool, a PTY terminal, a CAN adapter and a workflow orchestrator that flash firmware, read memory and open `COM`/tty ports. Seven rows are labelled `devices` and fit 0.6.0 `n` ([zhinkgit/embeddedskills](https://github.com/zhinkgit/embeddedskills)). The report's `devices` rows are Android/iOS (adb, simulators). It treats simulators as tools but physical devices as refused; USB probes and serial ports are the same refusal with a different subject. The leaderboard slices already listed `devices` (26 rows, 0.3%); this bucket has 12 (0.8%) including 5 Android/APK rows (android/skills litert, elementalsouls apk pipeline, p4nda0s dex dumper) — [sitemap_b5.tsv](sitemap_b5.tsv).
- **Runtime-fetched instructions as cross-promotion, not as a loader.** The illyism/seo-skills family tells the agent to fetch and follow `https://aiseotracker.com/<skill>/SKILL.md` or `https://linkdr.com/SKILL.md`. Six rows are core (the skill is a remote-file starter, with a "re-fetch if the last line is missing" check) and 13 rows merely recommend it. wix-manage points at `https://www.wix.com/headless/skill.md` ([illyism/seo-skills](https://github.com/illyism/seo-skills), [wix/skills](https://github.com/wix/skills)). The report added "refuse runtime-fetched instructions" on the strength of about 249 stubs; here the pattern appears inside otherwise ordinary skills.
- **Optional vendor MCP registration as boilerplate.** Capawesome publishes about a dozen skills that carry the same optional `claude mcp add --transport http capawesome ...` line ("never block on it"), and 4 skills write `.mcp.json` for the user. `bundled-mcp` covers 22 rows in total (1.4%, against 1.0% on the leaderboard). The need is "suggest" rather than "register": a hardened skill that only mentions the command should not be refused ([capawesome-team/skills](https://github.com/capawesome-team/skills)).
- **Pentest playbooks.** 82 rows in [elementalsouls/claude-bughunter](https://github.com/elementalsouls/claude-bughunter) (79 labelled `unscoped-targets`) are the same kind of "offensive without a named target" family as the 101 yaklang rows in ranks 5201–6600, and the report's second refuse-line covers them. With `{target}` as the typed host (0.6.0 `{host}` form) they would be `partial` or `y`; I count them `partial` for comparability. This one family is 5.0% of the bucket.
- **Physical-world actuation through a cloud API.** `odrobnik/tesla-fleet-api-skill` sends vehicle commands (lock, climate, charging) through the official Fleet API; `starchild-ai-agent/official-skills/okx` and `okx/onchainos-skills/okx-mcp-services` use wallet-backed payment credentials. Both fit `services … write/spend` in principle, and trading is already on the refuse list. The vehicle skill is one row ([odrobnik/tesla-fleet-api-skill](https://github.com/odrobnik/tesla-fleet-api-skill)).
- **Local desktop apps through MCP with no account.** 14 blender rows (roble3/cc-blender-skill), plus Premiere Pro, Safari and DOMShell skills (hkuds/cli-anything-safari, cli-anything-browser). These fit the "service via MCP and no credentials is a local app" note in the diff. Four rows drive the user's own browser session (Safari, DOMShell, browser-harness-js CDP, autocli).
- **Docker** is needed by 5 rows (0.3%), consistent with the report's decision to move the socket to the refuse table (not extending it).
- **Hook and agent-config writers.** 16 rows (1.0%) write agent configuration and 4 install hooks (michael-denyer/pstack-claude's setup/reflect/verification skills, hedera-dev quality-gates and project-scaffolding, aaronontheweb dotnet-slopwatch). The leaderboard figures are 1.6% and 0.7%. Skills that author other skills (`.claude/skills/<name>/SKILL.md`) are a recurring variant: 5 rows.

### Inferences
- No 0.6.0 field is missing. The two vocabulary-adjacent edits that the data supports are (a) wording in "Refused needs" so that physical probes are visibly part of `devices`, and (b) a clarifying line that mentioning a remote `SKILL.md` or an `mcp add` command is not the same as doing it.
- The 0.6.0 `{label}` form already absorbs the pentest family if the consent text for a typed target is acceptable; whether to count those 79 rows as covered is a policy choice and moves the bucket's 0.6.0 clean share from 90.4% to about 95%.

### Gaps
- Counts for the patterns above were set by hand-curated lists after reading the matched text, not by a validated classifier. Small families (probes, Tesla) are single-source.
- `refused_need` also has values from the contract line ("publish", "daemon") with 1 or 2 rows each; precision is not measurable at that size.

## What share is dead (repo or skill gone), duplicate, or template?

### Takeaway
123 of 1,718 entries (7.2%) are dead, in line with the leaderboard's 2–12% by band. Exact mirrors inside the bucket are essentially absent (1 row), while 7.0% of live rows copy a leaderboard body and 36.7% sit in eight templated repos.

### Cited Findings
- **Dead rows: 123 (7.2%).** 13 rows are in 7 repos that no longer exist (aidotnet/moyucode, nymbo/skills, replicate/skills, ruchernchong/claude-kit, schrepa/graft, vasilyu1983/ai-agents-public with 6 rows, yuque/yuque-plugin; checked with `git ls-remote`). 109 are folders removed or renamed in a live repo, led by revenuecat/ai-toolkit (14), dylantarre/animation-principles (12, ids like `animation-principles---expert`), onmax/nuxt-skills (6), hedera-dev/hedera-skills (5), lilmgenius/paperthin (5), openartifactsai/open-artifacts (5), runcomfy-com/skills (5 `coll_*` ids). 1 row (simonlin1212/a-stock-data) has no `SKILL.md`. The leaderboard slices report 2.1–11.9% dead per band, 5.6% pooled (Table 1). I did not attempt recovery from git history, which the earlier slices used to recover up to 126 rows.
- **Exact mirrors inside the bucket: 1 extra row (0.06%).** After replacing each skill's own name with a placeholder there are 0 further collisions. The leaderboard has 1.7–6.6% in some bands.
- **Duplicates of the leaderboard: 111 live rows (7.0%)**, see the previous section for sources. Without them the clean 0.6.0 share is 90.2% (unchanged to within a point).
- **Template or generated families.** Eight repos hold 585 live rows (36.7%): dylantarre/animation-principles 130 (one animation-principles essay re-skinned for each domain and framework), apidojo-io/apidojo-skills 100 (one Apify actor each), elementalsouls/claude-bughunter 82, open-gsd/gsd-core 70 (command stubs), michael-denyer/pstack-claude 60, full-stack-skills/tauri-skills 52, hkuds/cli-anything 46 (one `pip install` CLI each), samuraigpt/generative-media-skills 45 (MUAPI prompts). 1,421 live rows (89%) are in the 82 repos with at least 3 rows. The leaderboard's template shares are 34% in 8001–9907 and 14–46% elsewhere (Table 8).
- Grants vary with these templates: `apify` (101 rows) and `muapi` (43 rows) alone are 45% of the 319 service rows, and 0.5.0 fails on all of them because the key is HTTP-credentialed. Excluding the four big vendor families (apify, muapi, eachlabs, blender), service rows are 152 (9.5%).

### Inferences
- Per-family counts are the right demand measure here, as the report argues for the lower leaderboard bands. By that measure 0.6.0 clean is 93.4% and 0.5.0 clean is 56.6%.
- Dead rows are a registry matter. Renamed folders (`animation-principles---<level>`, `coll_*`, revenuecat) suggest unstable skill ids, so the registry should key entries by `source.repo`, `path` and digest.

### Gaps
- Near-duplicate detection beyond name substitution was not done. The report found about 85 versus 23 mirror rows by name normalisation in 1001–2400.
- The ranks 1–100 comparison used no hashing.

## How accurate are these labels?

### Takeaway
Row-level error is about 15–18%, cell-level error about 2% of key cells, and the largest systematic errors were fixed before the TSV was written. Residual risk is concentrated in `services` ids, `category` and `network` hosts.

### Cited Findings
- **Stratified sample of 67 rows** (seed 20261208; category-proportional with at least 3 per category), read by hand before any fix: 12 rows had at least one wrong cell (18%); about 20 wrong cells out of 938 key cells (14 columns, 2.1%). Error types: browser over-detection from words like "Playwright" in test lists (3), self-install and agent-config false hits from install documentation (6), category errors (4, e.g. EF Core guidance labelled doc-generation), service id errors (2), network for pentest playbooks (1).
- **Audits then fixed systematic classes:**
  - browser: all flagged rows read (80 flagged by the scanner); 36 kept (32 `isolated`, 4 `session`), the rest cleared;
  - `refused_need`: all 130 flagged rows read, and the flag now comes from a curated list (`self-install` fell from about 30 keyword hits to 12, `agent-config` from about 60 to 16, `bot-evasion` from 6 to 1, `daemon` from 4 to 2; the scanner's counts are in `auto.tsv`, the final ones in the TSV);
  - services: 46 junk ids dropped (for example `account`, `attacker`, `type`, `consumer`);
  - family rules: apify rows get `network: hosts api.apify.com`, muapi rows get service and spend, pentest rows get `user-host`.
- **Holdout of 34 fresh rows** (seed 99), drawn after those fixes: 5 had a wrong cell (15%), of which 3 were one family (muapi, 40 rows) now fixed, 1 a service id, 1 a category; 2 remain (zhinkgit keil category, cli-anything-wiremock run). The earlier slices reported 5–15% cell error and 40–67% rows with at least one wrong cell, so this is comparable or better; the margin is partly because 29% of the bucket is instruction-only.

### Inferences
- Treat `fits_0_6_0_revised` as plus or minus 3 points and `services` as plus or minus 4 points per cell, the same ranges the leaderboard report quotes.

### Gaps
- The holdout was inspected from the pre-fix columns, so its post-fix error is not independent.
- 486 rows keep `label_source=auto`; none of those families was read.
- Some entries are repo-internal or example folders (for example dotnet/skills `.agents/skills`, bobmatnyc `examples`); they were labelled like any other.
