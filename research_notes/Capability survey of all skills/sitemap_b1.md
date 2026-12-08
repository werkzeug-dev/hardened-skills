# Off-leaderboard skills.sh skills (sitemap bucket 1): capability needs tested against 0.5.0 and the revised 0.6.0

Scope: the 1,718 `owner/repo/skillId` entries in `scratchpad/sitemap/bucket_1.txt`, which are in the skills.sh sitemap but not on its all-time leaderboard. State as of 8–9 December 2026. Per-skill labels: [sitemap_b1.tsv](sitemap_b1.tsv) (1,718 rows, 26 columns). No install counts exist for these rows, so every share below is per row (or per distinct body or repo), never install-weighted. The comparison baseline is leaderboard ranks 1001–9907 from the [synthesis report](../../reports/Capability%20survey%20of%20all%20skills.md), whose per-band TSVs sit beside this file. Ranks 1–1000 were not re-read.

## How many rows and distinct bodies need each grant, and what share fits 0.5.0 versus the revised 0.6.0?

### Takeaway
Of 1,573 live rows, **35.6% fit 0.5.0 cleanly and 70.4% fit 0.6.0 cleanly** (28.3% partial, 1.3% do not fit). The leaderboard figures for ranks 1001–9907 are 52.5% and 86.7% clean. Three publishers explain almost all of the gap: remove ruvnet/ruflo, anthropics/claude-for-legal and donchitos/claude-code-game-studios (420 rows) and 0.6.0 clean is **87.9%**, the same as the leaderboard. Rows and distinct bodies are nearly identical here (1,573 rows, 1,572 distinct bodies), so mirrors do not inflate any grant count.

### Cited Findings
- Population: 1,718 entries from 261 repos and 235 owners. 1,573 are live, from 239 repos. 145 are dead (see question 4). Distinct body hashes: 1,572. — [sitemap_b1.tsv](sitemap_b1.tsv)
- Grant table (live rows, n = 1,573; "ex-ruflo" drops the 230 ruflo rows, which are one plugin's template set). Distinct bodies equal rows within one — [sitemap_b1.tsv](sitemap_b1.tsv). Counts are from the final TSV after hand fixes and family rules.

| Need | Rows | % live | Distinct repos | % ex-ruflo |
|---|---|---|---|---|
| read project | 1,157 | 73.6% | 210 | 78.0% |
| read plus a `$USER_HOME` path | 127 | 8.1% | 10 | 9.5% |
| write project | 685 | 43.5% | 160 | 43.4% |
| write `$OUTPUT_DIR` only | 61 | 3.9% | 39 | 4.2% |
| write outside project and state | 2 | 0.1% | 2 | 0.1% |
| git read / local / push | 51 / 87 / 38 | 3.2 / 5.5 / 2.4% | 24 / 39 / 25 | 3.5 / 6.2 / 1.9% |
| run `project-code` | 186 | 11.8% | 56 | 11.8% |
| run `install` | 271 | 17.2% | 96 | 18.3% |
| run `scripts` | 317 | 20.2% | 103 | 23.4% |
| run `agents` | 27 | 1.7% | 15 | 2.0% |
| tools (named bins, upper bound) | 202 | 12.8% | 88 | 14.7% |
| network hosts / `*.suffix` / public / localhost | 147 / 16 / 125 / 59 | 9.3 / 1.0 / 7.9 / 3.8% | 64 / 16 / 43 / 36 | 10.9 / 1.2 / 8.1 / 4.3% |
| browser isolated / session | 34 / 9 | 2.2 / 0.6% | 23 / 9 | 2.2 / 0.7% |
| vendor services, any | 525 | 33.4% | 127 | 27.0% |
| services with write / spend | 372 / 63 | 23.6 / 4.0% | 101 / 40 | 21.1 / 4.6% |
| services via MCP / CLI / HTTP | 282 / 125 / 118 | 17.9 / 7.9 / 7.5% | 53 / 58 / 57 | 9.2 / 9.1 / 8.8% |
| forge read / write | 18 / 32 | 1.1 / 2.0% | 11 / 10 | 1.1 / 1.0% |
| `activation: session` | 7 | 0.4% | 7 | 0.5% |
| any refused need | 277 | 17.6% | 72 | 9.2% |

- Refused needs, by type (rows): bundled-mcp 127, hooks 61, self-install 34, agent-config 31, daemon 19, docker 11, transcripts 10, publish 5, devices 4, bot-evasion 2, runtime-instructions 2, money-transfer 1. — [sitemap_b1.tsv](sitemap_b1.tsv)
- Fit (live rows): 0.5.0 clean 560 (35.6%), partial 519 (33.0%), no 494 (31.4%). 0.6.0 clean 1,107 (70.4%), partial 445 (28.3%), no 21 (1.3%). By distinct body the counts are within one row of these. — [sitemap_b1.tsv](sitemap_b1.tsv)
- Fit excluding publishers:

| Slice | Rows | 0.5.0 clean | 0.6.0 clean | 0.6.0 clean, no CLI brokering |
|---|---|---|---|---|
| All live | 1,573 | 35.6% | 70.4% | 64.8% |
| Without ruflo | 1,343 | 38.6% | 76.8% | 70.4% |
| Without ruflo, legal, game-studios | 1,153 | 44.6% | 87.9% | 80.5% |

- Where the 0.6.0 non-clean rows sit (466 rows): ruflo 154, claude-for-legal 112, claude-code-game-studios 60, reason-machines/security-skills 31, oh-my-claudecode 9, davila7/claude-code-templates 8, cap-go/capgo-skills 7. 164 of 239 live repos have every row clean. — [sitemap_b1.tsv](sitemap_b1.tsv)
- Leaderboard comparison, ranks 1001–9907: 0.5.0 clean 52.5%, 0.6.0 clean 86.7%, clean-or-partial 96.8%, strict 77.7% — [synthesis report, Table 4](../../reports/Capability%20survey%20of%20all%20skills.md). Here clean-or-partial is 98.7%.
- Per category, 0.6.0 clean share (rows): coding-workflow 86% of 383, doc-generation 97% of 74, instruction-only 69% of 561, cli-wrapper 73% of 113, api-client 54% of 392, browser 73% of 15, infra-cloud 46% of 24, agent-config 0% of 10. The low api-client and instruction-only shares come from the ruflo and legal rows. — [sitemap_b1.tsv](sitemap_b1.tsv)

### Inferences
- The 0.6.0 vocabulary needs no new grant family for this population. 98.7% of live rows are clean or partial, and only 21 rows (1.3%) are "does not fit", against 5.4% on the leaderboard. Those 21 are skills whose purpose is a refused need (skill installers, MCP or agent-config setup, daemons, a trading persona).
- 0.5.0 fits fewer rows here than on the leaderboard (35.6% against 52.5%) because services reached by CLI or HTTP, `run: scripts`, and ruflo's hooks and bundled MCP are all frequent.
- The "partial" share (28%) is dominated by three publishers and by two path shapes, not by a grant (question 3). Treat 70% as a floor and 88% as the figure for independent skills.
- Strict fit (no CLI brokering) loses 5.6 points of rows, less than on the leaderboard (9 points: 86.7 to 77.7), because the vendor-CLI share is smaller (7.9% against 11.4%).

### Gaps
- No install counts, so install-weighted fit cannot be computed.
- Ranks 1–1000 were not re-read, and the leaderboard fit shares above are copied from the report, not recomputed.
- Network "hosts" rows overstate need for advisory skills (documentation examples with `curl` lines); see the error section.

## How do these off-leaderboard skills differ from the leaderboard?

### Takeaway
They are not older or dead-heavy repos; they differ in mix. Dead rows are about 8.4% against about 5.6% pooled on ranks 1001–9907. They contain far more MCP-driven and plugin-pack skills and more `read` of home paths, and fewer tool-heavy or `$OUTPUT_DIR` skills. A few families (ruflo, legal, game-studios, pm-skills, vtex, security-skills) carry about half the rows.

### Cited Findings
- Concentration: the 10 largest repos hold 50.3% of live rows (ruflo 230, claude-for-legal 117, davila7/claude-code-templates 76, donchitos/claude-code-game-studios 73, product-on-purpose/pm-skills 65, reason-machines/security-skills 58, aj-geddes/useful-ai-prompts 48, cap-go/capgo-skills 47, vtex/skills 45, aladicf/better-web-ui 33). 82 repos have three or more rows and hold 1,394 rows. 135 repos have one row. The leaderboard's top-10 source share is about 30–50% by band — [synthesis report, Table 8](../../reports/Capability%20survey%20of%20all%20skills.md).
- Last-commit age (shallow `git log -1` on each reachable repo, 8 Dec 2026): sitemap repos median 20 days, 55% within 30 days, 73% within 90 days, 19% older than 180 days, 1% older than a year (253 of 253 repos read). A random sample of 90 leaderboard repos outside this bucket: median 11 days, 67% within 30 days, 75% within 90 days, 15% older than 180 days, 1% older than a year (88 of 90 read). — [dates.json](../../../../../private/tmp/claude-501/s/638271843482/scratchpad/sm_b1/dates.json)
- Category mix, live rows (this bucket against leaderboard 1001–9907 TSV rows): instruction-only 35.7 / 38.2%, coding-workflow 24.3 / 23.1%, api-client 24.9 / 13.6%, cli-wrapper 7.2 / 9.2%, doc-generation 4.7 / 2.8%, infra-cloud 1.5 / 5.3%, browser 1.0 / 1.8%. Categories are soft labels; the api-client excess is mostly MCP-driven (282 rows via MCP, 17.9%, against 4.2%), of which about 155 are ruflo and 18 are legal. — [sitemap_b1.tsv](sitemap_b1.tsv), [pages_*.tsv](.)
- Comparable columns, this bucket against ranks 1001–9907 in [Table 2](../../reports/Capability%20survey%20of%20all%20skills.md): vendor services 33.4% (27.0% ex-ruflo) against 26.8%; services write 23.6% against 15.3%; `git: push` 2.4% against 1.1%; `forge` write 2.0% against 1.2%; `run: agents` 1.7% against 1.3%; `network: public` 7.9% against 9.2%; any browser 2.8% against 5.0%; instruction-only 35.7% against 38.2%. Services-write is an upper bound, because the classifier counts any create/update verb near a service call.
- Refused-need totals: any refused 17.6% of rows (9.2% ex-ruflo), against 9.4% on the leaderboard (upper bound). ruflo alone gives bundled-mcp 94, hooks 57. Bundled-mcp is 8.1% of rows against 1.0%; ex-ruflo 2.5%. Hooks are 3.9% against 0.7%; ex-ruflo 0.3%. — [sitemap_b1.tsv](sitemap_b1.tsv), [Table 7](../../reports/Capability%20survey%20of%20all%20skills.md)
- `read` of a home path is 8.1% of rows against 1.8% (not a comparable column in the report, but the gap is driven by one publisher, 112 legal rows).
- Non-comparable columns (tools, `$OUTPUT_DIR`, run scripts and project-code) are left out of the comparison on purpose; the report says regex scope differs by slice.

### Inferences
- Age is not the difference: both sets are actively committed, so "newer or delisted" does not describe them. The 8.4% dead share is mostly removed or renamed skills in live repos (125 of 145), not abandoned repos.
- The extra MCP and hook weight comes from plugin marketplace repos (ruflo, oh-my-claudecode, legal) rather than from standalone skills. Ex-ruflo the mix is close to the leaderboard's tail bands, with a slightly higher share of vendor services and writes.
- Quality is mixed: many rows are persona or template text (ruflo `agent-*` 89, aj-geddes and davila7 pattern sets, reason-machines "Skill by ara.so" repo write-ups of third-party tools).

### Gaps
- No quality or usage measure exists for either set, so "quality" is only a qualitative read of about 100 bodies.
- First-commit or creation dates were not collected (shallow clones return only the latest commit), so skill age is not measured.
- Leaderboard comparison figures use scanners of different vintage (the report lists which columns are comparable).

## Do any needs appear that 0.6.0 does not cover and the earlier report did not list?

### Takeaway
Yes, four small ones, all path or packaging shapes rather than new grants. The first two matter: one publisher's profile file under `~/.claude/plugins/config/` (112 rows) and a template pack that treats the project `.claude/` folder and `../../hooks/` scripts as its data and helper directory (61 rows). The other two are small: third-party clone-and-run write-ups (28 rows) and plugin-bundled MCP as an input to a skill pack (94 rows, already on the refuse list). No new grant class is needed.

### Cited Findings
- **Plugin profile under `~/.claude/plugins/config/<plugin>/CLAUDE.md`**: 112 of 117 claude-for-legal rows load their per-practice profile from there at the first workflow step and some update it (for example `review-proposals`). `.claude` is a forbidden target and `$USER_HOME` paths are read-only in 0.5.0 and 0.6.0, so these rows are "partial". The earlier report lists agent-config writes but not a plugin profile. — [anthropics/claude-for-legal](https://github.com/anthropics/claude-for-legal), [sitemap_b1.tsv](sitemap_b1.tsv)
- **Project `.claude/` as data directory plus sibling helper scripts**: 60 of 73 donchitos/claude-code-game-studios rows keep design docs, config and templates under `.claude/docs/` and run `bash …/../../hooks/yaml-helper.sh`, outside the skill folder. The classifier flagged these as agent-config; they are not edits to agent configuration, so I reclassified them as partial with a gap note. 64 of the 94 `AskUserQuestion` mentions in the bucket are the same pack. — [donchitos/claude-code-game-studios](https://github.com/donchitos/claude-code-game-studios)
- **Skill pack with shared files outside the skill folder**: 91 rows read `../<other>/SKILL.md` (vtex/skills 29, iphone-duo-skills 9, chrisbanes/skills 8, roblox-suite 7), which the report already folds into `skills:`. Another 33 aladicf/better-web-ui rows are `.pi/skills` wrappers that say "follow the canonical instructions in ../../../skills/<id>/SKILL.md". These wrappers are the same family as the redirect stubs the report rejects at the registry. — [aladicf/better-web-ui](https://github.com/aladicf/better-web-ui), [sitemap_b1.tsv](sitemap_b1.tsv)
- **Clone-and-run third-party software**: 28 reason-machines/security-skills rows tell the agent to `git clone https://github.com/<other>/<repo>`, `pip install -r requirements.txt` and `docker compose up` (Kali, AutoPentestX, Zen-AI-Pentest). The repo itself carries a pentest collection with 20 rows of heavy offensive keywords; the skill text names no target of its own, so the "unscoped targets" refuse line applies in principle. Only 31 rows in total clone a third-party repo. Distinct from skill installers (self-install). — [reason-machines/security-skills](https://github.com/reason-machines/security-skills), [sitemap_b1.tsv](sitemap_b1.tsv)
- **Plugin-bundled MCP as the skill's own backend**: 94 ruflo rows name tools `mcp__plugin_ruflo-core_ruflo__*` or `claude-flow` MCP tools shipped by the same plugin. Table 7 of the report lists "bundled or registered MCP servers" at 1.0%; here it is 8.1% of rows, and only one publisher. 57 ruflo rows declare `hooks:` blocks in their frontmatter (pre/post `echo` and `npx … hooks` commands), which is the form behind most of the 61 hook flags. — [ruvnet/ruflo](https://github.com/ruvnet/ruflo), [sitemap_b1.tsv](sitemap_b1.tsv)
- **Runtime-fetched instructions confirmed small**: 3 rows are discovery stubs that tell the agent to get the real guide from the CLI or live docs (canner/wrenai `wren`, cubatica `orca-cli`, jimmylv `bibi`); frames-engineering `wordspace` fetches `.prose` workflows from GitHub. Total 4 hand or rule hits (0.3%). The synthesis report's new refuse line covers them. — [sitemap_b1.tsv](sitemap_b1.tsv)
- **Optional connectors by category without `~~` syntax**: 18 claude-for-legal rows say "if an MCP connector is available (Everlaw, Relativity, DISCO …)" or Slack/email connectors. This is what `via: { mcp: "~~<category>" }` was designed for; no change needed, but authors would have to rewrite the text. — [sitemap_b1.tsv](sitemap_b1.tsv)
- **Simulator-only device mentions**: the earlier device refusal fires on 22 rows by regex, but only 4 mention physical devices; the other 18 are Capacitor, iPhone Duo and iOS performance-profiling skills that need only `xcrun simctl`, `adb` and an emulator as `tools`. This supports the report's decision to fold simulators. — [sitemap_b1.tsv](sitemap_b1.tsv)
- **Writes outside the project**: only 2 rows (`prathamdby/skills/handoff` writing `~/.handoffs/`, and legal `review-proposals` updating its profile); 0.5.0's `$TEMP_DIR/handoff-*.md` or `$SKILL_STATE` already covers them. — [prathamdby/skills](https://github.com/prathamdby/skills)
- **Docker**: 11 rows run `docker run/build/compose` from fenced blocks (davila7 6, reason-machines 3). This matches the report's Docker refuse line and does not change it. — [sitemap_b1.tsv](sitemap_b1.tsv)

### Inferences
- The first two shapes ("tool-owned config under `~/.claude`" and "pack data under `.claude/`") share one remedy: a per-skill place the user can read and edit, which `$SKILL_STATE` is. The remedy has to be in the skill's authoring, since the contract hides the original paths. Consider a lint message that says "move to `$SKILL_STATE`" when a manifest names `.claude`.
- A pack concept (shared files outside the skill folder pinned in `files`) would also clear the game-studios helper scripts, the 91 cross-skill reads and the better-web-ui wrappers. This is already half-served by `skills:`; the data shows `../../hooks/` and `../../docs/` too.
- Plugin-bundled MCP is not a new need, but it is the largest single reason a plugin-derived skill fails 0.6.0. If an off-leaderboard plugin set is ever in scope, a way to allow a server packaged in `files` with a pinned digest would be the cheapest fix; this is speculation and untested.

### Gaps
- The legal and game-studios patterns are one publisher each. Whether they recur needs a check of other plugin families; I did not find them in other repos beyond two `.claude/docs` hits.
- Prevalence of `.claude/` as a project data directory was counted by regex (`.claude/(docs|memory|state|plans|rules|specs|hooks)/` at least 3 times in the body); precision outside game-studios is unverified (2 other rows).
- I did not check whether the clone-and-run reason-machines write-ups fetch malicious code. Several of them are warnings about malware repositories, which the classifier treats as plain instructions.

## What share is dead, duplicate or template?

### Takeaway
8.4% of rows are dead (145 of 1,718): 125 skills removed or renamed in a live repo, 20 in 8 repos that return 404. Exact duplicates are almost absent (2 rows in 1 identical-body group, plus 23 near-duplicate rows in 8 clusters); only 3 live rows duplicate a leaderboard body. Templates are the real redundancy: 17 repos with 503 rows share heading structure, and with ruflo (230) about 733 rows (47%) come from templated sets.

### Cited Findings
- Dead rows: 145 of 1,718 (8.4%). By cause: skill missing in a repo that still exists, 125 rows in 34 repos; repo not found, 20 rows in 8 repos (`404kidwiz/claude-supercode-skills`, `4ier/notion-cli`, `alphaonedev/openclaw-graph`, `api/git`, `buluslan/ecommerce-competitor-analyzer`, `delexw/claude-code-misc`, `janjaszczak/cursor`, `moxa/sw`). 10 of the 125 look renamed (for example `accesslint/skills` `audit` now `accessibility-audit`); the biggest removals are bitjaru/styleseed 21, everyinc/compound-engineering-plugin 15, chrisbanes/skills 14, railwayapp/railway-skills 13 (all of its sitemap ids gone; the repo now holds a single `use-railway` skill). Skills reached through a symlink (6 aspire-skills rows, 1 auto-redbook row) were counted live after a manual fetch from the real folder. — [sitemap_b1.tsv](sitemap_b1.tsv), checked with `git ls-tree` on each repo.
- Leaderboard dead share by band (Table 8): 2.1%, 4.4%, 2.6%, 7.6%, 11.9%, 4.9% for the six bands from 1001 to 9907; pooled about 5.6% (495 of 8,907 rows). — [synthesis report, Table 8](../../reports/Capability%20survey%20of%20all%20skills.md)
- Exact duplicates inside the bucket: one group (agentmail-skills `agent-email-patterns` and `email-for-ai-agents`). Near-duplicates (word 4-gram Jaccard at least 0.6, rows with at least 15 shingles): 23 rows in 8 clusters, including `ailabs-393/ai-labs-claude-skills/xlsx`. Mirror rows are 0.1%, against 1.7–6.6% by band on the leaderboard. — [sitemap_b1.tsv](sitemap_b1.tsv), [Table 8](../../reports/Capability%20survey%20of%20all%20skills.md)
- Duplicates of a leaderboard skill (same normalised body hash against the 8,907 leaderboard rows, or the same name and source): 3 live rows: `ailabs-393/ai-labs-claude-skills/xlsx` (same body as a `claude-office-skills` row), `davila7/claude-code-templates/frontend-design` (same body as `anthropics/claude-plugins-official`), `joeseesun/qiaomu-opencli-skills/qiaomu-smart-search` (same body as `jackwener/opencli`). No name+source overlap, as expected. 56 of this bucket's repos also appear on the leaderboard with other skills (744 live rows, 47%), so sibling skills of ranked repos are common. Ranks 1–1000 were not compared. — [sitemap_b1.tsv](sitemap_b1.tsv)
- Template or stub families: heading-structure test (at least 60% of rows in a repo of 8 or more share two of the repo's three most common headings): 17 repos, 503 rows, led by claude-for-legal 117, pm-skills 65, aj-geddes 48, cap-go 47, vtex 45, elastic/agent-skills 19, grepai-skills 19, pipefy/ai-toolkit 17. Adding ruflo (230 rows, mixed content but 89 `agent-*` personas with identical description pattern) gives 733 rows. Compatibility wrappers or stubs: 35 (33 better-web-ui). — [sitemap_b1.tsv](sitemap_b1.tsv)
- Compare the leaderboard's template shares in Table 8: 14–46% by band (86% of rows sit in repos with 3 or more rows in 1001–2400). This bucket: 1,394 of 1,573 live rows (89%) sit in repos with 3 or more rows. — [synthesis report, Table 8](../../reports/Capability%20survey%20of%20all%20skills.md)

### Inferences
- The two populations differ in structure more than in capability: the bucket has almost no copies of the same text but has a higher share of rows from a few multi-skill plugin and "pack" repos. Per-row percentages therefore mean "per skill in a pack", and the distinct-repo column in the grant table is the safer one to cite for how many authors need a grant.
- Excluding dead rows is necessary: 8.4% of the sitemap list cannot be installed from the repo head. Deleting them does not change any live-row share.

### Gaps
- Whether the skills.sh page still serves the removed skills (cached or archived installs) was not tested; I did not fetch the skills.sh pages because the repo trees answered the question.
- Renamed-versus-removed split is heuristic (10 of 125 flagged by name pattern).
- Leaderboard overlap covers ranks 1001–9907 only.

## How reliable are the labels?

### Takeaway
I hand-read 102 distinct live rows: a 66-row seeded stratified sample (seed 20261208, by category) and a 36-row seeded hold-out (seed 777, drawn after the rule changes). Cell error of the automatic scanner on 16 grant columns was **14.0% before** my rule changes, **12.5% after** them on the tuning sample and **10.4% on the hold-out**. 65% of hand-read rows needed at least one correction. The earlier slices measured about 5%, so this bucket is harder (persona and template text, MCP-only services).

### Cited Findings
- Tuning sample: 66 rows, 1,056 cells, 148 errors before rules (14.0%); 132 after (12.5%); 41 rows with an error. Hold-out: 36 rows, 576 cells, 60 errors (10.4%), 24 rows with an error. Over both sets (192 errors in 1,632 cells, 11.8%), errors by column: category 32, service_access 24, services 22, service_via 20, refused_need 17, network 16, write 15, tools 14, run 8, read 6, browser 6, git 4. — scripts `evalfix.py` and fix files in `sm_b1/` (`hand_fix*.txt`, `hold_fix*.txt`), summarised in [sitemap_b1.tsv](sitemap_b1.tsv)
- Fit columns: 19 of 102 rows (9% of 204 fit cells) needed an explicit override of a fit value; other fit values are derived from the corrected columns by one rule set. — [sitemap_b1.tsv](sitemap_b1.tsv)
- Main systematic errors found and fixed in the scanner: services inferred from documentation hosts or `scripts` alone (fixed: credentials, MCP tool names or a vendor CLI are now required); MCP-only vendors invisible when the text just says "MCP" (fixed: owner-named service inferred); owner-named CLIs missed (fixed for bins used at least three times); browser flagged on one mention (fixed: two or more mentions); agent-config flagged from any file (fixed: SKILL.md lines only); `write: project` flagged for knowledge skills (narrowed). Not fixed: `network: hosts` from `curl` examples in advisory docs (about 13 hand-read cells). — [sitemap_b1.tsv](sitemap_b1.tsv)
- Regex flags checked by reading: of 22 `devices` flags only 4 are physical; of 12 `bot-evasion` flags 2 survive review (`playwright-bot-bypass`, `unbrowse`); `money-transfer` flagged 4 rows, one survives (a ruflo trading persona); 13 flags were removed by hand through `fam_fix1.txt`. — [sitemap_b1.tsv](sitemap_b1.tsv)
- Label source column: hand 102 rows, family 177 rows (legal, ruflo, game-studios rows labelled by a family rule), auto 1,294 rows. Dead rows are labelled auto with "dead:" notes.
- Pipeline: shallow, blob-filtered sparse clone per repo, text files under 200 KB copied, clone deleted at once; scanner and classifier adapted from the earlier `all_p05` code, run under `python3 -I`; nothing from a skill was executed. Total working directory 126 MB; free space never fell below 31 GB. Final label rules are in `post.py` in `scratchpad/sm_b1/`.

### Inferences
- Shares of 1–2% (forge, browser session, activation) have an error bar as large as the share; treat them as order of magnitude. The grant shares for read, write, run, tools and services carry roughly ±5 points.
- The fit columns are more reliable than the grant columns: the refused-need and path rules that decide partial and no-fit come from either structural checks (frontmatter hooks, `~/.claude/plugins/config`, `.claude/` paths) or hand review.

### Gaps
- The hold-out is 36 rows, so its 10.4% has roughly a ±2.5-point sampling error; the family-labelled rows (177) were not individually read beyond the spot checks above.
- A sitemap-bucket-wide recall check for refused needs (for example agent-config writes in `references/` files) was not run; the scanner only reads SKILL.md lines for that flag after the fix.
- The earlier slices' notes say errors there were about 5%; the difference is real, not a measurement artifact, but different definitions mean the numbers are not strictly comparable.
