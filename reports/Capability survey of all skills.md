# Whole leaderboard confirms services, demands host placeholders

The 0.6.0 vocabulary proposed after the first survey holds up across all 9,907 skills on the skills.sh all-time leaderboard. **About 87% of live rows fit 0.6.0 cleanly, against about 50% for 0.5.0**, and the share is roughly the same per row and per install. The board's shape changes the emphasis. Ranks 1–1000 hold **80% of all installs**, and that is where vendor accounts concentrate: about 55% of installs there, against 26% from rank 1001 on. So the one untested assumption, that a harness can broker a credentialed vendor CLI, still decides most of the install-weighted outcome. Without CLI brokering, the clean fit falls to **75% of rows but only about 56% of installs**. The long tail adds no new grant class. It does force nine smaller changes:
- a user-supplied host form (`{label}`), which turns out more useful than `*.domain`;
- connector categories (`~~chat`);
- optional credentials;
- skill-supplied non-secret env vars on brokered CLIs;
- declaring sibling-skill reads through the existing `skills:` field;
- simulators as tools;
- dropping `provider: generate`;
- refusing runtime-fetched instructions;
- refusing unscoped offensive-security work.

Refused needs total at most 9% of rows by regex and about 3% as a skill's core purpose. The refuse list keeps its members and gains two explicit lines. This survey covers only the all-time list. skills.sh's sitemap names about **10,308 more skills that nobody has surveyed**.

## How the eight bands were combined, and what can be compared

**Sources.**
- Ranks 1–100: the first survey's hand records ([1–35](../research_notes/Skill%20capability%20vocabulary%20survey/top_skills_1_35.md), [36–100](../research_notes/Skill%20capability%20vocabulary%20survey/top_skills_36_100.md)).
- Ranks 101–1000: its four scanner TSVs. I re-tallied them per row and per install ([101–325](../research_notes/Skill%20capability%20vocabulary%20survey/ranks_101_325.tsv) and siblings).
- Ranks 1001–9907: six new slices, each with its own scanner, hand reads and error measurement:
  - [1001–2400](../research_notes/Capability%20survey%20of%20all%20skills/pages_05_11.md)
  - [2401–3800](../research_notes/Capability%20survey%20of%20all%20skills/pages_12_18.md)
  - [3801–5200](../research_notes/Capability%20survey%20of%20all%20skills/pages_19_25.md)
  - [5201–6600](../research_notes/Capability%20survey%20of%20all%20skills/pages_26_32.md)
  - [6601–8000](../research_notes/Capability%20survey%20of%20all%20skills/pages_33_39.md)
  - [8001–9907](../research_notes/Capability%20survey%20of%20all%20skills/pages_40_end.md)

**Method.** I recomputed every band figure from the six TSVs with one script and one rule for dead rows (each slice's own dead marker), so a few counts differ by one or two from the slice notes. The rankings came from the [skills.sh all-time API](https://skills.sh/api/skills/all-time/5), which reports `total: 9907` ([page 49](https://skills.sh/api/skills/all-time/49)).

### Table 1. Bands, population and measured classifier error

| Band | Rows | Dead | Live | Distinct bodies (live) | Installs (all rows) | Share of board installs | Labelling | Cell error measured | Rows with ≥1 wrong cell |
|---|---|---|---|---|---|---|---|---|---|
| 1–100 | 100 | — | 100 | 92 | 107.8M | 32% | hand records | not measured | — |
| 101–1000 | 900 | not separated | 900 | 764 new (799) | 162.6M | 48% | 4 scanners + hand | 15–22% | — |
| 1001–2400 | 1,400 | 30 (2.1%) | 1,370 | 1,347 | 29.9M | 8.9% | scanner + 132 hand | 5.1% tuning / 5.4% hold-out (a floor) | 40% |
| 2401–3800 | 1,400 | 62 (4.4%) | 1,338 | 1,310 | 13.6M | 4.1% | scanner + 68 hand + family | 9.2% pooled hold-out | 44% |
| 3801–5200 | 1,400 | 37 (2.6%) | 1,363 | 1,345 | 8.2M | 2.4% | scanner + 77 hand + family | 7.1% (pre-fix hold-out) | 50% |
| 5201–6600 | 1,400 | 106 (7.6%) | 1,294 | 1,288 | 5.8M | 1.7% | scanner + 93 hand + family | 11.9% | 67% |
| 6601–8000 | 1,400 | 166 (11.9%) | 1,234 | 1,234 | 4.4M | 1.3% | scanner + 110 hand + family | 10.0–14.1% | 50% |
| 8001–9907 | 1,907 | 94 (4.9%) | 1,813 | 1,734 | 4.1M | 1.2% | scanner + 31 hand | 12.2–15.0% | ≈50% |
| **1001–9907** | **8,907** | **495 (5.6%)** | **8,412** | **≈8,233** | **66.1M** | **20%** | | **5–15%** | |
| **Board** | **9,907** | | **≈9,412** | **≈9,089** | **≈336.5M** | 100% | | | |

**Notes on Table 1.**
- The ranks 1–100 install sum is my tally of the embedded leaderboard JSON recorded in the [1–35 note](../research_notes/Skill%20capability%20vocabulary%20survey/top_skills_1_35.md).
- Dead rows carry 2.6M installs (4.0% of the 1001–9907 installs). They are excluded from every share below.
- Distinct bodies across bands are a lower bound on duplication. Each slice hashed bodies its own way, so cross-band mirrors were not merged.

### Which columns are comparable across slices

The slices share column names but not definitions. Read Table 2 with this key:

| Status | Columns | Why |
|---|---|---|
| **Comparable** (±3–5 points per band) | services (any), service write, `git: push`, `forge` write, `browser` (any), `run: agents`, `network: public`, instruction-only, fits 0.5.0, fits 0.6.0 | Same meaning in every brief. Hand-checked or structurally detected. |
| **Comparable with bias** | services (any) in 8001–9907 | Its author estimates it 5–10 points too high ([8001–9907](../research_notes/Capability%20survey%20of%20all%20skills/pages_40_end.md)). |
| **Comparable with bias** | `network: public` in 5201–6600 | Includes 101 pentest playbooks. |
| **Not comparable** | `read`, `write`, `$OUTPUT_DIR` | Proxies. `$OUTPUT_DIR` runs from 3.7% (3801–5200) to 22.6% (8001–9907) because of the regex, not the population. |
| **Not comparable** | `run: project-code`, `tools` | Regex scope differs. 2401–3800 counts any named binary, curl included, at 41%. 1001–2400 excludes runtimes, at 17%. |
| **Not comparable** | `spend` | An upper bound with differing rules. Free quota tiers count in 5201–6600, and optional paid model APIs count in 6601–8000. |
| **Not comparable** | `network: *.domain` | 5201–6600 kept tenant hosts out of the column. 8001–9907 put placeholders in it. |
| **Not comparable** | `provider: generate`, `activation: session`, `refused_need` | Keyword hits with low or unmeasured precision, except where hand-curated. |

## Vendor accounts shrink by half below rank 1000, but carry the installs

### Table 2. Need shares by band (comparable columns), live rows, unweighted / install-weighted

| Need | 1–100 | 101–1000 | 1001–2400 | 2401–3800 | 3801–5200 | 5201–6600 | 6601–8000 | 8001–9907 | 1001–9907 | Board (rows) |
|---|---|---|---|---|---|---|---|---|---|---|
| Vendor account (`services`) | 65% distinct / ≥55%w | 51.3% / 56.8%w (43% distinct) | 23.4 / 26.6 | 27.4 / 26.5 | 25.3 / 25.1 | 21.2 / 21.4 | 19.5 / 19.5 | 38.9 / 33.5 | 26.8 / 26.0 | **29.6% / ≈50%w** |
| … writes to it | ≈48% distinct | 28.4 / 40.4 | 19.6 / 22.1 | 19.5 / 18.8 | 14.2 / 14.2 | 12.1 / 12.4 | 4.9 / 4.9 | 19.4 / 15.8 | 15.3 / 18.2 | ≈16.9% |
| … via CLI only (no MCP/HTTP route) | most | most | 17.9 / 21.0 | 13.7 / 13.1 | 15.3 / 15.2 | 5.6 / 5.7 | 2.8 / 2.7 | 11.9 / 7.2 | 11.4 / 15.4 | — |
| `browser` (any) | 10% | 7.9 / 10.7 | 5.8 / 5.9 | 5.2 / 5.2 | 3.2 / 3.2 | 2.6 / 2.5 | 3.2 / 3.2 | 8.7 / 8.7 | 5.0 / 5.1 | ≈5.4% |
| … `browser: session` | — | — | 0.9 | 0.4 | 0.4 | 1.5 | 0.2 | 1.5 | 0.9 / 0.9 | <1% |
| `git: push` | 1 skill | 1.0 / 1.5 | 1.4 | 1.0 | 1.2 | 1.6 | 1.0 | 0.6 | 1.1 / 1.2 | ≈1.1% |
| `forge` write | 5 skills | 3.7 / 3.2 | 1.0 | 1.4 | 0.9 | 1.4 | 1.4 | 1.2 | 1.2 / 1.2 | ≈1.5% |
| `run: agents` (external) | — | — | 2.1 | 1.6 | 0.6 | 0.4 | 1.7 | 1.3 | 1.3 / 1.7 | ≈1.3% |
| `network: public` | ≈9% | 6.6 / 2.8 | 8.9 | 11.6 | 8.4 | 13.4* | 4.1 | 8.5 | 9.2 / 9.3 | ≈8.9% |
| Instruction-only | 5% | 27.0 / 22.5 | 27.5 | 40.2 | 46.1 | 40.7 | 60.5 | 22.0 | 38.2 / 35.8 | ≈36.8% |

**Reading Table 2.**
- Figures from rank 1001 on are percentages of live rows; "w" marks install-weighted. Where a band shows one number, row and install shares agree within one point. "Board" pools the row counts: about 9,412 rows, with top-100 distinct counts standing in for rows.
- The ranks 1–100 install-weighted vendor share is a lower bound. I tagged only four publishers by source (Lark 25.1M, the belt mirrors 16.0M, Azure 13.2M, RunComfy 4.5M) out of 107.8M installs.
- \* includes 101 pentest rows. Without them, 72 rows (5.6%).

**Error bars.**
- Band cells: ±5 points for services and write, because their classifiers are weakest; ±2 points for git, forge, browser and `run: agents`.
- Pooled 1001–9907 cells: about ±3 points.
- Ranks 101–1000 inherit that survey's 15–22% cell error.
- Ranks 1–100 are hand counts on 92 skills, so ±1 skill per cell but a small sample.

### Table 3. Exploratory grants (not comparable across slices; shown for order of magnitude only)

| Grant | 1001–2400 | 2401–3800 | 3801–5200 | 5201–6600 | 6601–8000 | 8001–9907 | 1001–9907 rows |
|---|---|---|---|---|---|---|---|
| `run: scripts` | 15.0 | 14.1 | 11.7 | 15.1 | 13.3 | 19.4 | 1,266 (15.0%) |
| `tools` | 17.1 | 41.0 | 32.1 | 26.2 | 13.8 | 25.4 | 2,190 (26.0%) |
| `run: project-code` | 10.0 | 13.5 | 26.4 | 11.7 | 5.3 | 15.9 | 1,184 (14.1%) |
| `$OUTPUT_DIR` | 6.7 | 18.3 | 3.7 | 20.8 | 16.0 | 22.6 | 1,265 (15.0%) |
| `network: localhost` | 4.0 | 3.4 | 8.0 | 2.7 | 3.2 | 4.1 | 360 (4.3%) |
| `provider: search` | 2.6 | 4.1 | 2.9 | 5.5 | 7.1 | 6.7 | 410 (4.9%) |
| `provider: generate` (flagged) | 0.8 | 0 | 3.0 (unverified) | 0.6 | 0 (hand) | 2.8 (unverified) | 110 (1.3%); verified ≤0.4% |
| `activation: session` (flagged) | 0.3 | 0.2 | 0 | 0.7 | 0.2 (hand) | 1.1 (unverified) | 38 (0.5%); verified ≈0.1–0.2% |
| `forge` third-party | not measurable | 0.1 | 0.1 | not measurable | 0.3 | 0.3 | 11 (0.1%) |

### Head versus tail

The head and the tail are different populations.

**Ranks 1–1000.** This is vendor products installed in bulk: Lark (26 of the top 100), Azure (16), the belt/inference.sh bundle under eight orgs, and RunComfy. Vendor accounts are 51% of rows and 57% of installs, and spend is 28% of rows ([first survey](Skill%20capability%20vocabulary%20survey.md)).

**From rank 1001 on.** The vendor share halves to about 25% in every band except 8001–9907. Instruction-only guidance rises from 27% to 40–60%. Spend falls to 3–10%, and 0.5.0 alone already fits about half the rows ([3801–5200](../research_notes/Capability%20survey%20of%20all%20skills/pages_19_25.md), [6601–8000](../research_notes/Capability%20survey%20of%20all%20skills/pages_33_39.md)).

**The services that remain change kind:**
- **Advisory cloud skills.** google/skills and aws/agent-toolkit together have 122 rows in 2401–3800 alone. They mostly print sample `gcloud`/`aws` commands rather than act ([2401–3800](../research_notes/Capability%20survey%20of%20all%20skills/pages_12_18.md)).
- **Public-data API wrappers.** Examples are k-dense scientific skills and FMP market data ([8001–9907](../research_notes/Capability%20survey%20of%20all%20skills/pages_40_end.md), [5201–6600](../research_notes/Capability%20survey%20of%20all%20skills/pages_26_32.md)).

**Consequence for the vocabulary.** It must serve two masters. Per row, `run: scripts`, `tools` and read-only `services` matter most. Per install, credentialed CLI writes and spend still dominate, because the top 1,000 rows hold 80% of installs.

## 0.6.0 fits 87% of rows; CLI brokering is worth 11 points per row and 30 per install

### Table 4. Fit by band

| Band | 0.5.0 clean | 0.6.0 clean | 0.6.0 clean or partial | 0.6.0 strict (no CLI brokering) | Main residue |
|---|---|---|---|---|---|
| 1–100 | ≈26% of slots | ≈83% (upper bound) | — | ≈42% | Vendor CLIs (Lark, belt, Azure) |
| 101–1000 | 30.6% rows (34% distinct) / 25.4%w | ≈88% (upper bound, keyword) | — | ≈58% | Vendor CLIs, hooks, self-install |
| 1001–2400 | 48.5 / 47.8w | 83.0 / 84.9w | 94.3 | 69.2 / 68.1w | k-skill stubs, belt self-install, devices |
| 2401–3800 | 52.4 / 52.6w | 81.3 / 80.9w | 96.8 | 71.2 / 71.2w | k-skill (77 rows); 86% clean without them |
| 3801–5200 | 52.6 / 53.0w | 94.4 / 94.3w | 98.2 | 80.1 / 80.2w | Raw-protocol services, refused needs ≈3% |
| 5201–6600 | 55.3 / 54.9w | 84.7 / 84.5w | 99.8 | 80.7 / 80.5w | 101 pentest playbooks; 92% clean without them |
| 6601–8000 | 61.8 / 61.9w | 95.2 / 95.3w | 98.3 | 92.5 / 92.6w | Docker, devices, agent-config |
| 8001–9907 | 47.1 / 51.7w | 83.3 / 87.4w | 94.3 | 74.9 / 82.2w | `<instance>` hosts (93), credential-file reads (86), docker/devices (49) |
| **1001–9907** | **52.5 / 51.1w** | **86.7 / 86.0w** | **96.8 / 96.0w** | **77.7 / 73.7w** | |
| **Board** | **≈50% / ≈30%w** | **≈87% / ≈86%w** | — | **≈75% / ≈56%w** | |

**How Table 4 was computed.**
- "Strict" counts a clean 0.6.0 row as uncovered if its only service route is a CLI (no MCP or HTTP), which models a harness that cannot broker CLIs. Ranks 1–1000 use the first survey's strict column.
- Board figures weight bands by live rows, or by installs for "w". Ranks 1–100 are about 25% clean under 0.5.0 per install, estimated from the 15 + 11 fitting slots, mostly mattpocock.

**Definitions differ, so treat cross-band gaps under about 5 points as noise:**
- Ranks 1–1000 "proposed" is a keyword upper bound: no out-of-scope keyword in the gap note.
- 1001–2400 and 2401–3800 labelled `partial` for an incidental refused need.
- 6601–8000 and 8001–9907 derived fit by fixed rules from the other columns.
- 3801–5200's pre-fix hold-out showed half of the refused-need flags were false. Its clean share therefore leans high, not low.

**Two readings matter for the contract author:**
1. **The proposal generalizes.** No band below rank 1000 falls under 81% clean, and none under 94% clean-or-partial. The residue is refused needs and a handful of host and credential shapes, not a missing grant family.
2. **The broker is the whole bet for the installs.** Per row, CLI brokering adds 11 points (75% to 87%). Per install it adds about 30 (56% to 86%), because Lark, Azure, belt and RunComfy live in the top 1,000. Below rank 1000, CLI-only services vary by band from 2.8% to 17.9%. One publisher can swing a band: googleworkspace/cli alone accounts for 5 of the 17.9 points in 1001–2400 ([1001–2400](../research_notes/Capability%20survey%20of%20all%20skills/pages_05_11.md)).

## Fourteen pressure points, nine changes

Tables 5 and 6 give the decision for each case the brief named, plus four that the data raised. Counts are live rows unless marked.

- **"SKILL.md grep"** means my uniform regex over the SKILL.md of all 8,367 readable live rows in ranks 1001–9907. It is an upper bound with unmeasured precision.
- **Slice counts** come from each slice's own scanner or hand curation.

### Table 5. The fourteen named cases

| # | Need | Board evidence | Decision | Change |
|---|---|---|---|---|
| 1 | **Stub loaders that fetch instructions at run time** | nomadamas/k-skill: 129 TSV rows (52 + 77), 0.85M installs in 2401–3800 alone. Each SKILL.md only runs `npx -y @nomadamas/k-skill@0 instruct <name>` ([k-skill](https://github.com/nomadamas/k-skill)). Deprecated or moved redirect stubs: 36 by grep (shopify-ai-toolkit 20, analogjs 10). nexu-io/open-design catalogue stubs: 80 rows. Convex shims: 4. Lark alias stubs: 4. In total about 250 rows (≈3%) are stubs. | **Refuse** runtime-fetched instructions. **Leave** redirect stubs to the registry. | New refuse line: "instructions not pinned in `files`". Tool output is data, never instructions. The registry rejects redirect and catalogue stubs rather than adding a `superseded-by` field. k-skill's `instruction.md` and scripts are bundled in its repo, so a rebuilt manifest can make them clean ([2401–3800](../research_notes/Capability%20survey%20of%20all%20skills/pages_12_18.md)). |
| 2 | **Cross-skill reads** (`../other-skill/SKILL.md`) | 550 rows by SKILL.md grep (6.6%), from 80 sources: yaklang 91, deanpeters 27, Lark 26, Sentry 24. 98 rows in 2401–3800 by hand-checked scanner. | **Fold** into the existing `skills:` field. | 0.5.0 already makes listed skills' files readable and runs them with the caller's grants ([contract §Skills](../contract/0.5.0/README.md)). Add a lint rule: every `../<x>/SKILL.md` reference MUST appear in `skills:`, and amboss adds it automatically. |
| 3 | **User-supplied or self-hosted hosts** (`<instance>`) vs `*.domain` | 307 rows by grep (3.7%), from 129 sources; forcedotcom/sf-skills alone has 45. In 8001–9907, 100 of 109 "suffix" rows are placeholders, and the real suffixes there (vercel.app, amazonaws.com) are on the Public Suffix List, so 0.6.0 would refuse them. Wildcard tenant hosts: 2.8–9% per band (Lark, googleapis, Huawei, celigo). | **Add** two placeholder forms. **Keep** `*.domain`. | `"{label}.<domain>"`: the user types the tenant at consent, and it binds to one exact host, even under a PSL suffix. `"{label}"[:<port>]`: a whole host the user types (self-hosted instance, authorised test target), public addresses only. Both are allowed in `network` and `via.http`. |
| 4 | **Raw TCP services** (SMTP, IMAP, SSH, databases) | 3801–5200: 6 rows from a bundled-script client, 1 hand-confirmed (email-smtp-send). 1001–2400: databases 23 (1.7%), ssh 10 (0.7%), email 20 (1.5%), as text mentions. Grep: 167 rows (2.0%). | **Fold**, no `via: tcp`. | Credentialed TCP goes through `via: cli` (psql, redis-cli, ssh brokered outside the run) or `via: mcp`. Uncredentialed TCP is already `network: <host>:<port>`. A bundled script holding SMTP or DB credentials stays partial: a TCP broker would put credentials back in the run ([3801–5200](../research_notes/Capability%20survey%20of%20all%20skills/pages_19_25.md)). |
| 5 | **Local-app and LAN services with no vendor account** (Blender, Home Assistant) | Desktop-app MCP: 13 rows in 5201–6600 (Figma 6, Blender 4, Unity 2, Roblox 1). Blender: 6 rows in 6601–8000. Home Assistant on `homeassistant.local`: 1 row. Grep upper bound: 137. | **Fold** local apps into `services`. **Leave** LAN refused. | A service with `via: mcp` (a configured stdio server) and no credentials gets the consent line "Controls `<app>` on this computer", not "your account". Private and LAN addresses stay blocked, because only one hand-verified row needs them. Open question 4. |
| 6 | **Connector-category placeholders** (`~~chat`) | 61 rows by grep, 52 of them from [anthropics/knowledge-work-plugins](https://github.com/anthropics/knowledge-work-plugins). 29 live rows in 6601–8000, where they are the most frequent need with no named target. | **Add**. | `via: { mcp: "~~<category>" }`. The user binds a configured server to the category at consent, and the consent record stores the bound identity. |
| 7 | **Optional public-API keys** | Grep: 100 rows (1.2%), from 62 sources. google-deepmind/science-skills has 28 rows in 8001–9907 that keep `NCBI_API_KEY` in `~/.env`, only to raise a rate limit. tradermonty has 12. | **Add** `optional: true` on credentials. | The harness injects the key at the broker if the user supplied one, and the skill works without it. `.env*` stays hidden. This removes the main reason for the 92 credential-file reads in 8001–9907. |
| 8 | **Device, simulator and emulator control** | 1001–2400: 26 rows (1.9%), led by software-mansion/argent (12) and expo (3). 6601–8000: 4 rows, hand-verified. 8001–9907: 20 keyword hits at about 2 of 6 precision. Grep: 47 (0.6%). | **Fold** simulators and emulators. **Refuse** physical devices. | `tools: [xcrun@…, emulator@…]`, with device sets in `$SKILL_STATE` and processes bound to the run (the background-process rule). USB or network control of real hardware stays outside the contract. |
| 9 | **Docker** | 6601–8000: 14 rows, hand-verified (1.1%). 8001–9907: about 30 real of 45 keyword hits. 1001–2400: 16 (1.2%). Grep: 110 (1.3%). | **Refuse**, and make it explicit. | Move "Docker socket" from the "also outside" sentence to the refuse table. A harness MAY offer a rootless or VM engine as a documented extension. |
| 10 | **Pentest playbooks against arbitrary targets** | [yaklang/hack-skills](https://github.com/yaklang/hack-skills): 101 rows, 0.43M installs (7.2% of 5201–6600). Grep: 73 SKILL.md rows from 21 sources (strix, ctf-skills, google). | **Refuse** unscoped targets. **Allow** scoped use. | New refuse line: "actions against hosts the user has not named". A scoped engagement is `network: ["{target}:<port>"]` plus `tools: [nmap@…]`. Playbooks read as text need nothing. |
| 11 | **Skill-supplied env vars for brokered CLIs** (gcloud attribution) | 96 rows, one publisher (google/skills). They require `CLOUDSDK_METRICS_REQUEST_ATTRIBUTION=…` before every `gcloud` call ([google/skills](https://github.com/google/skills)). | **Add** `env:` on a service. | Non-secret literals that the harness sets on brokered CLI or HTTP calls, shown at consent. Denied: `PATH`, `HOME`, `LD_*`, `DYLD_*`, `*_PROXY` and credential names. |
| 12 | **`provider: generate`** | 110 rows flagged board-wide. Hand checks found 0 of 4 in 6601–8000, 0 in 2401–3800, 6 in 5201–6600 and about 1 in 8001–9907 reads. Grep for an `image_gen`-style tool: 34 (0.4%). Real generation goes through vendor services with spend: belt, RunComfy, muapi, ElevenLabs. | **Drop** (defer). | `provider: [search]` only. Paid generation is `services … spend`. Add `generate` back in a minor version when a harness ships a native generator worth a grant. |
| 13 | **`activation: session`** | 38 rows flagged and about 10–15 verified (≤0.2%): genshijin, claude-brainrot, brand-profile. The star-ranked core holds the real users: ponytail and caveman ([first survey](Skill%20capability%20vocabulary%20survey.md)). | **Leave**. | It is a manifest field, not a capability, and costs one consent line. The leaderboard was the wrong place to look for it. |
| 14 | **`forge` third-party** | 11 rows detected. Two slices could not measure it. The first survey's hand reads found 14 of 17 and 5 of 6 forge writes target the vendor's repo. 6601–8000 adds tools that take any `owner/repo` at run time (openclaw gh-issues). | **Leave**, and extend with a placeholder. | Keep `forge:<owner>/<repo>`. Add `forge:"{repo}"` (named at consent). Authors MUST declare the target, because scanners cannot infer it. |

### Table 6. Four more cases the data raised

| # | Need | Board evidence | Decision | Change |
|---|---|---|---|---|
| 15 | **Advisory cloud skills** | 122 rows in 2401–3800, mostly knowledge with sample commands. | **Rule**. | `access` is declared, never inferred from mentioned CLIs. Vendor profiles default unknown subcommands to outward, but lint warns when an advisory skill declares `write`. |
| 16 | **Decorative `mcp:` frontmatter** | 106 claude-office-skills rows name no real server ([3801–5200](../research_notes/Capability%20survey%20of%20all%20skills/pages_19_25.md)). | **Rule**. | Harnesses MUST NOT infer `services` from foreign frontmatter. Only `hardened.capabilities` counts. |
| 17 | **Unpinned runtime packages** | `npx -y`, `@latest` or `uvx` in 13.1% of 1001–2400. | **Rule**. | `tools` entries MUST pin a version. An npm-scope package (`@nomadamas/k-skill`) counts as the bin. |
| 18 | **Agent delegation with a second provider key** | delegate-skills, zcode, cc-use: about 7 rows in 6601–8000. | **Leave**. | `run: agents` plus that provider as `services … spend`. Open question 5. |

### Revised vocabulary, as a diff against the first survey's reference block

```diff
 hardened:
   version: "0.6.0"
   context: isolated | conversation
   activation: invoked | session          # unchanged
   capabilities:
     read:  [<path>]
     write: [<path>]                      # $OUTPUT_DIR unchanged
     git: [read, local, push]
     run: [project-code, install, scripts, agents]
     tools: [<bin>@<version> | <argv pattern>]
+                                         # version now REQUIRED; an npm scope (@org/pkg) may name the bin.
+                                         # Simulators/emulators (xcrun simctl, emulator) are tools; their device
+                                         #   sets live in $SKILL_STATE and stop with the run. Physical devices: refused.
     network:
       - <host>[:<port>]                   # also the route for uncredentialed raw TCP
       - "*.<domain>"                      # PSL-checked, unchanged
+      - "{<label>}.<domain>"              # NEW. Tenant label typed at consent -> one exact host in the consent record.
+                                         #   Allowed under PSL suffixes because it binds one tenant. "Can send data to
+                                         #   <resolved host>."
+      - "{<label>}"[:<port>]              # NEW. Whole host typed at consent (self-hosted instance, authorised test
+                                         #   target). Public addresses only.
       - public
       - localhost
       - localhost:<port>
-    provider: [search, generate]
+    provider: [search]                    # generate deferred: <=0.4% verified use
     browser: [isolated, session]
     services:
-      forge: read | write                 # forge:<owner>/<repo> names another repo
+      forge: read | write                 # forge:<owner>/<repo> or forge:"{repo}" (named at consent); target is
+                                         #   always author-declared
       <id>:
         access: [read, write, spend]      # declared, never inferred from mentioned CLIs
         via:
-          mcp: <url | registry name | configured server>
+          mcp: <url | registry name | configured server | "~~<category>">
+                                         # NEW "~~<category>": user binds a configured server at consent
           cli: <bin>[@<version>]          # also psql, redis-cli, ssh: credentialed TCP is brokered, no via: tcp
-          http: [<host> | "*.<domain>"]
+          http: [<host> | "*.<domain>" | "{<label>}.<domain>" | "{<label>}"]
+        env: { <NAME>: "<literal>" }      # NEW. Non-secret literals set on brokered calls; shown at consent.
+                                         #   Denied: PATH, HOME, LD_*, DYLD_*, *_PROXY, credential names.
         credentials:
           - { name: LARK_APP_SECRET, secret: true }
+          - { name: NCBI_API_KEY, secret: true, optional: true }   # NEW optional flag
         tools: [<mcp tool>]
+      # A service with via: mcp and no credentials is a local app: consent says
+      #   "Controls <app> on this computer", not "your <service> account".
   skills: [<name>[@sha256:…]]             # unchanged field; MUST list every ../<x>/SKILL.md the text reads
```

**Rules added beside the diff:**
1. Instructions MUST come from files pinned in `files`. Instructions fetched at run time by a tool, a URL or a package are refused.
2. Actions against hosts the user has not named are refused. This is the pentest line.
3. The Docker socket moves into the refuse table.

**Net effect:**
- Three additions to existing fields: host placeholders, `~~category`, `env`.
- One flag: `optional`.
- One removal: `generate`.
- No new top-level grant.

## Refused needs stay rare; two lines join the refuse list

### Table 7. Refused needs, ranks 1001–9907

Counts are live rows flagged in `refused_need`. A row can have several types.

| Type | Rows flagged | Share | Precision evidence | Ranks 1–1000 (first survey) |
|---|---|---|---|---|
| Self-install / skill installers | 385 | 4.6% | Includes 129 k-skill stubs and about 100 belt/inference.sh rows. In 8001–9907, only 9 of 274 `npx skills add` mentions tell the agent to run it, so the real figure is well under 1% outside stubs. | ≈74 rows in 551–775 |
| Agent-config writes | 138 | 1.6% | 3 of 6 real (8001–9907); about half real (3801–5200); hand-curated 13 (6601–8000) | 31 distinct |
| Bundled or registered MCP servers | 86 | 1.0% | Regex; some are tutorial examples | 12 of install top 30 plugins |
| Hooks (agent) | 62 | 0.7% | 3 of 6 real; 1 hand-verified in 6601–8000 | 1–2 skills; 27 of 50 starred plugin repos |
| Daemons, schedulers, tunnels | 60 | 0.7% | 1 of 6 real (8001–9907) | in "also outside" |
| Transcript reads | 52 | 0.6% | Hand-verified 7 in 6601–8000 | 2–4 per slice |
| Money transfer or trading | 51 (+≈10 dead) | 0.6% | 2 of 6 real (8001–9907). OKX, Binance, gmgn, Coinbase. | in "also outside" |
| Package or app publishing | 37 | 0.4% | 2 of 6 real. App-store submission (`asc`, `msstore`) is unresolved. | in "also outside" |
| Devices (tagged in 1001–2400 only) | 26 | 0.3% | See Table 5, row 8 | in "also outside" |
| Bot evasion | 16 | 0.2% | Hand-verified 5 in 6601–8000. "Never solve CAPTCHA" lines are excluded. | ultimate-browsing, browser-use |
| **Any refused need** | **794** | **9.4%** (12.8%w) | **Upper bound** | |
| **Refused need is the core purpose** (0.6.0 `n`) | **273** | **3.2%** (4.0%w) | Still includes regex false positives in 8001–9907 and 2401–3800 | |
| *Not on the list:* unscoped pentest | 101 (yaklang) + ≈20 others | ≈1.4% | 7 of 101 read; family rule | not seen |
| *Not on the list:* runtime instruction loaders | 129 + ≈120 stubs | ≈3% | Structural, exact | not seen |

**Should the refuse list change?** Yes, but only by adding two lines and promoting one item:
- **Add:** runtime-fetched instructions.
- **Add:** actions against targets the user has not named.
- **Promote** the Docker socket from the prose aside into the table.

Nothing should leave the list. Every member still appears in every band, from 0.2% (bot evasion) to 1.6% (agent-config). Removing one would let a real pattern through rather than unblock a common one.

Writing "humanize" skills that disguise machine text (8001–9907) are a policy question, not a capability. They stay out.

## Mirrors fade, templates and dead rows grow down the tail

### Table 8. Population structure by band

| Band | Sources | Top-10 source share | Exact-mirror extra rows | Template or stub families | Dead | Recovered from history | Notable |
|---|---|---|---|---|---|---|---|
| 101–1000 | — | — | 119 rows of belt mirrors (8 orgs), plus Lark and RunComfy repeats | — | 8.9–16% | — | Installs move in lockstep across mirrors |
| 1001–2400 | 202 | 42% | 23 (1.7%); 85 after name normalization | 86% of rows in 74 repos with ≥3 rows | 30 (2.1%) | 73 | k-skill 53; belt installs 38,363 / 38,361 / 38,360 at ranks 1001–1003 ([API page 5](https://skills.sh/api/skills/all-time/5)) |
| 2401–3800 | 254 | ≈50% (top 8: 46%) | 28 (2.1%) | 88 families, 609 rows (46%) | 62 (4.4%) | 45 | k-skill 77, Shopify redirect stubs 16 |
| 3801–5200 | 256 | 41% | 25 (1.8%), near-duplicates | claude-office-skills 117 + samber 71 = 13.4% | 37 (2.6%) | 68 | Decorative `mcp:` blocks |
| 5201–6600 | 296 | 35% | ≈6 | 5 sources = 14% (yaklang, tradermonty, celigo, base44, minimax) | 106 (7.6%) | 0 (preview only) | Pentest family |
| 6601–8000 | 344 | ≈30% (top 5: 24%) | 0 | open-design stubs 80, bergside templates 64; with dead rows, 22.4% of rows | 166 (11.9%) | — | Dead rows keep their ranks |
| 8001–9907 | 440 | 30% (top 12) | 130 (6.6%): belt mirrors return (skills-101, halt-catch-fire ×2), plus runcomfy, doany | 81 families, 624 rows (34%) | 94 (4.9%) | 126 | Rank 9907 has 7 installs |

Sources: the six slice notes. Ranks 101–1000 come from the [first survey](Skill%20capability%20vocabulary%20survey.md).

**Three structural facts for the contract and registry:**
1. **Redundancy moves from byte mirrors to publisher templates.** The belt bundle (8 orgs, 119 rows) drives duplication in the head. Below rank 1000, a few publishers set each band's grant shares: googleworkspace/cli is 73 rows in one band, and one template generates 64 bergside rows. Per-family counts are a better demand measure than per-row counts.
2. **Dead and stub rows are a registry problem, not a vocabulary problem.** Dead rows rise to 7.6–11.9% in 5201–8000 because leaderboard ids outlive their repo paths ([6601–8000](../research_notes/Capability%20survey%20of%20all%20skills/pages_33_39.md)). The registry should key entries by `source.repo`, `path` and content digest, which 0.5.0's `source` block already requires.
3. **Install counts are a weak demand signal.** Mirror installs move in lockstep, and deleted skills keep their ranks. Install-weighted figures in this report describe the leaderboard, not proven usage.

## Half of skills.sh sits outside the all-time list

**What lies outside the list.**
- The [sitemap index](https://skills.sh/sitemap.xml) lists two skill sitemaps of exactly 10,000 URLs each; a third returns 404. Of these 20,000 URLs, **9,692 are on the all-time list and 10,308 are not**, and 215 all-time entries are missing from the sitemap ([8001–9907](../research_notes/Capability%20survey%20of%20all%20skills/pages_40_end.md)).
- [Trending](https://skills.sh/api/skills/trending/0) reports 9,983 entries and [hot](https://skills.sh/api/skills/hot/0) reports 7,399.
- The [v1 API](https://skills.sh/api/v1/skills) requires authentication, and [search](https://skills.sh/api/search?q=skill&limit=100) cannot enumerate.

**Limitation.** About 10,308 skills, and possibly more because the sitemap looks capped, are unsurveyed. They are presumably uninstalled or rarely installed, so they add little install weight. They could still contain patterns the ranked set lacks.

**How to survey them.** Enumerate the two sitemaps, split each URL into `source/skillId`, and fetch from source. [robots.txt](https://skills.sh/robots.txt) disallows `/api/` for crawlers, so future surveys should prefer the sitemap and the source repositories.

## Open questions

1. **CLI brokering.** It is still untested, and it is worth about 30 points of install-weighted coverage (Table 4). This is the first conformance work to fund.
2. **Placeholder binding.** Should `{label}` hosts be re-asked per run or stored per consent? What does a skill see when the user declines?
3. **`~~category` binding.** Must the user bind every category at consent, or may an unbound category leave that feature unavailable?
4. **LAN services.** Should a user-typed `{host}` ever resolve to a private address, with a distinct consent line, for Home Assistant-style skills? Today that is one verified row.
5. **Second-provider agent CLIs.** Is an agent CLI's own API key a `services … spend` entry, or part of `run: agents`?
6. **App-store submission.** Is `asc … submit` or `msstore publish` "package publishing" (refused) or `services: <store>: write`?
7. **Docker.** Is a harness-provided rootless engine common enough to standardize as `tools: [docker]` with a mandatory sandbox?
8. **Classifier agreement.** Every slice had one reader. An inter-rater check on about 100 rows would tighten the services and write error bars, which drive the fit numbers.
9. **The unsurveyed 10,308.** Are they the same population as ranks 8001–9907, or a different one (personal, unpublished, abandoned)?

## Conclusion

The full board changes what the risk in 0.6.0 is, not what the vocabulary needs. Coverage per row is no longer in doubt. Below rank 1000 the board is mostly guidance, scripts and read-only API wrappers, and 0.6.0 expresses about nine in ten of those skills with grants it already has. What remains is narrow and shaped by hosts and credentials:
- a tenant name the user types;
- a connector category the user picks;
- an optional key the user may supply;
- a literal env var the broker sets.

Each one binds something at consent rather than widening a grant. That is the contract's strength, and it should grow that way.

The installs tell the opposite story. Four-fifths of them sit in a head where credentialed vendor CLIs dominate. So 0.6.0's credibility rests on one unbuilt component, the CLI broker, and on vendor read/write profiles that only Lark ships today. Building and conformance-testing that broker before 0.6.0 is frozen will do more for real coverage than any further change to the vocabulary.
