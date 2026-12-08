# Ten thousand unranked skills confirm 0.6.0

The revised 0.6.0 vocabulary holds across every skill skills.sh lists. That is about **20,215 sitemap and leaderboard entries, of which about 18,600 are live**. The 10,308 sitemap-only skills fit it almost exactly as the leaderboard tail does: **85.3% of live rows fit cleanly against 86.7% for leaderboard ranks 1001–9907**, **98.5% fit cleanly or partially**, and only **1.5% cannot be expressed at all**. 0.5.0 fits 52.6% of them, the same as the tail (52.5%). Pooled over all of skills.sh, about **86% of live rows fit 0.6.0 cleanly, against about 51% for 0.5.0**. Without a CLI broker the clean share falls to about 78%. Install weighting exists only for the leaderboard (≈86% clean per install, ≈56% without the broker), because sitemap skills have no install counts. The sitemap adds no new grant family. Its pressure lands on the edges of the vocabulary: paths, packaging, how a service is reached, and what counts as "optional". Fifteen named cases resolve to these decisions:
- **two vocabulary additions**: `optional: true` on a whole service, and `account: "{label}"` for per-org CLI profiles;
- **one widened route**: `via.http` accepts `localhost:<port>`, so local apps reached by CLI or HTTP get the same consent line as MCP ones;
- **two amboss lints**: files outside the skill folder are vendored into it, and hard-coded install paths are rewritten to `$SKILL_DIR`;
- **sharper refuse lines**: mandatory runtime-fetched instructions, unpinned third-party code, root and host drivers, desktop scripting, physical probes, and home writes outside `$OUTPUT_DIR`;
- **one fold**: global tool installs become pinned `tools` entries.

Together these raise the sitemap's clean share to an estimated **88%**, or about **90%** once two template publishers rewrite their paths. The sitemap-only population is younger, more template-driven and more often dead (10.9% against 5.6%). It holds less vendor-account weight: 22% of rows use a vendor account, against 51% in the leaderboard's top 1,000. That is why it cannot move the install-weighted verdict. The untested CLI broker still decides that verdict.

## 20,215 entries, about 18,600 live, roughly 18,000 distinct bodies

**Sources.**
- **Leaderboard.** The [first survey](Skill%20capability%20vocabulary%20survey.md) supplies ranks 1–1000. Six slice notes supply ranks 1001–9907, summarised in the [whole-leaderboard report](Capability%20survey%20of%20all%20skills.md).
- **Sitemap.** Six new buckets of 1,718 sitemap-only entries each: [b1](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b1.md), [b2](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b2.md), [b3](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b3.md), [b4](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b4.md), [b5](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b5.md), [b6](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b6.md).
- **Population.** The [sitemap index](https://skills.sh/sitemap.xml) lists 20,000 skill URLs: 9,692 are on the all-time list and 10,308 are not. 215 all-time entries are missing from the sitemap, which gives 20,215 entries in all.

**Recomputation.** I recomputed every sitemap figure from the six TSVs with one script, using each bucket's own dead marker. Bucket figures match the notes to within one row. Bucket 6 counts its 73 redirect stubs as live and clean, so its shares sit 0.6 points above the note's non-stub basis.

### Table 1. Population, dead share, duplication and measured classifier error

| Slice | Rows | Dead | Live | Distinct bodies (live) | Duplicates a leaderboard body | Installs | Labelling | Measured classifier error |
|---|---|---|---|---|---|---|---|---|
| LB 1–100 | 100 | — | 100 | 92 | — | 107.8M | hand records | not measured |
| LB 101–1000 | 900 | not separated (8.9–16% deleted upstream, estimated) | 900 | 799 (764 new) | — | 162.6M | 4 scanners + hand | 15–22% of cells |
| LB 1001–9907 | 8,907 | 495 (5.6%) | 8,412 | ≈8,233 | — | 66.1M | 6 scanners + 511 hand | 5–15% of cells; 40–67% of rows with ≥1 wrong cell |
| **Leaderboard** | **9,907** | **≥495** | **≈9,412** | **≈9,089** | — | **≈336.5M** | | |
| Sitemap b1 | 1,718 | 145 (8.4%) | 1,573 | 1,572 | 3 (0.2%) | none | 102 hand, 177 family | 14.0% of cells before fixes → 10.4% on a 36-row hold-out; 65% of hand-read rows had ≥1 error |
| Sitemap b2 | 1,718 | 237 (13.8%) | 1,481 | 1,481 | 46 (3.1%) | none | 150 hand, 331 family | 6–15% per column before fixes; 3–9% on a 32-row second hold-out |
| Sitemap b3 | 1,718 | 352 (20.5%) | 1,366 | 1,355 | 33 (2.4%) | none | 82 hand, 1,142 family | 5–8% of cells; rows with ≥1 error 50% → 25% after fixes |
| Sitemap b4 | 1,718 | 152 (8.8%) | 1,566 | 1,564 | 20 (1.3%) | none | 99 hand, 122 family | 8.7% raw → ≈5.7% (4–8%) on a 45-row hold-out; 39–44% of rows |
| Sitemap b5 | 1,718 | 123 (7.2%) | 1,595 | 1,594 | 111 (7.0%) | none | 207 hand, 1,025 family | 2.1% of key cells before fixes; 15% of rows on a 34-row hold-out (not independent) |
| Sitemap b6 | 1,718 | 112 (6.5%) | 1,606 (73 stubs) | 1,605 | 13 (0.8%) | none | 104 hand, 73 family | ≈7% of cells on a 53-row hold-out before fixes; residual unmeasured |
| **Sitemap** | **10,308** | **1,121 (10.9%)** | **9,187** | **9,171** (within buckets) | **226 (2.5%)**, lower bound | none | 744 hand | 2–14% of cells |
| **All skills.sh** | **20,215** | **≥1,616** (8.4% of the 19,215 rows where measured) | **≈18,599** | **≈18,034** (upper bound) | | ≈336.5M (leaderboard only) | | |

Sources: the six sitemap notes and the [whole-leaderboard report](Capability%20survey%20of%20all%20skills.md) (Table 1).

**Notes on Table 1.**
- **Distinct bodies** across all of skills.sh are an upper bound. Cross-band and cross-bucket mirrors were not merged, ranks 1–100 were not hashed, and slices used hash prefixes of different lengths. The duplicate check is therefore a lower bound ([b3](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b3.md), [b6](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b6.md)).
- **Error rates use different definitions in each slice:** cells or rows, before or after fixes, and different column sets. Read them as "5–15% of cells, worst in `services`, `category`, `network` and `refused_need`". Do not compare them to the decimal.

### Table 2. Comparable need shares, live rows (%)

| Need | LB 1–1000 | LB 1001–9907 | LB board | b1 | b2 | b3 | b4 | b5 | b6 | Sitemap | All skills.sh |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Vendor account (`services`, any) | 51.3 (101–1000) | 26.8 | 29.6 | 33.4 | 16.5 | 20.8 | 19.8 | 20.0 | 21.0 | **22.0** | **≈25.8** |
| … writes to it ‡ | 28.4 | 15.3 | ≈16.9 | 23.6 | 14.9 | 19.0 | 16.7 | 15.6 | 16.7 | **17.8** | **≈17.3** |
| CLI brokering's worth (clean minus strict, points) | ≈30 (per install) | 9.0 | ≈12 | 5.6 | 4.1 | 4.7 | 4.6 | 1.3 | 6.5 | **4.5** | ≈8 |
| `browser` (any) | 7.9 | 5.0 | ≈5.4 | 2.7 | 3.2 | 7.0 | 7.1 | 2.3 | 4.4 | **4.4** | ≈4.9 |
| … `session` | — | 0.9 | <1 | 0.6 | 0.3 | 0.9 | 0.9 | 0.3 | 0.4 | 0.5 | <1 |
| `git: push` | 1.0 | 1.1 | ≈1.1 | 2.4 | 2.8 | 1.9 | 2.7 | 2.1 | 1.6 | **2.3** | ≈1.7 |
| `forge` write | 3.7 | 1.2 | ≈1.5 | 2.0 | 1.5 | 0.3 | 1.5 | 0.8 | 0.9 | 1.2 | ≈1.3 |
| `run: agents` (external) | — | 1.3 | ≈1.3 | 1.7 | 0.6 | 0.7 | 1.8 | 1.4 | 0.9 | 1.2 | ≈1.2 |
| `network: public` ‡ | 6.6 | 9.2 | ≈8.9 | 7.9 | 10.2 | 10.7 | 10.7 | 6.1 | 5.4 | 8.4 | ≈8.7 |
| Instruction-only ‡ | 27.0 | 38.2 | ≈36.8 | 35.7 | 30.4 | 27.7 | 20.8 | 27.5 | 37.9 | **30.1** | ≈33.5 |

**Reading Table 2.**
- ‡ marks a column that is comparable with bias:
  - services-write in b1 is an upper bound, because any create or update verb near a service call counts;
  - category definitions drift between slices: b4 split coding-assistant guides out of instruction-only ([b4](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b4.md));
  - b6 found about 1 in 5 hand-read network cells wrong ([b6](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b6.md)).
- **Error bars:** ±5 points per cell for services and write, ±2 for git, forge, browser and `run: agents`.
- **"All skills.sh"** weights the leaderboard board figure and the sitemap pool by live rows (9,412 and 9,187).

### Table 3. Proxy columns (not comparable across slices; order of magnitude only)

| Grant | LB 1001–9907 | b1 | b2 | b3 | b4 | b5 | b6 |
|---|---|---|---|---|---|---|---|
| `tools` (named bins) | 26.0 | 12.8 | 10.1 | 16.7 | 12.0 | 7.3 | 15.5 |
| `run: scripts` | 15.0 | 20.2 | 10.2 | 20.9 | 20.4 | 15.4 | 21.2 |
| `run: install` | — | 17.2 | 14.9 | 24.1 | 26.3 | 17.7 | 17.9 |
| `run: project-code` | 14.1 | 11.8 | 8.8 | 12.2 | 10.3 | 7.4 | 17.8 |
| `$OUTPUT_DIR` | 15.0 | 3.9 (output only) | 5.1 | 11.6 | 12.5 | 12.2 | 7.8 |
| `network: localhost` | 4.3 | 3.8 | 4.5 | 4.7 | 8.8 | 3.0 | 2.9 |
| `services` spend | 3–10 by band | 4.0 | 4.2 | 9.1 | 2.7 | 6.6 | 8.8 |

The leaderboard `tools` figure counts runtimes and curl in some bands. `run: install` and `tools` are inflated wherever the classifier counted global installs.

## The sitemap fits like the leaderboard tail: 85% clean, 1.5% unfit

### Table 4. Fit by slice, live rows (%)

| Slice | 0.5.0 clean | 0.6.0 clean | 0.6.0 partial | 0.6.0 none | Clean or partial | Strict (no CLI brokering) | Source-weighted 0.6.0 (0.5.0) | Main residue |
|---|---|---|---|---|---|---|---|---|
| LB 1–100 | ≈26 (slots) | ≈83 (upper bound) | — | — | — | ≈42 | — | Vendor CLIs (Lark, belt, Azure) |
| LB 101–1000 | 30.6 (25.4w) | ≈88 (upper bound) | — | — | — | ≈58 | — | Vendor CLIs, hooks, self-install |
| LB 1001–2400 | 48.5 | 83.0 | 11.3 | 5.7 | 94.3 | 69.2 | 75.9 (35.9) | k-skill stubs, belt |
| LB 2401–3800 | 52.4 | 81.3 | 15.5 | 3.3 | 96.8 | 71.2 | 82.4 (45.7) | k-skill |
| LB 3801–5200 | 52.6 | 94.4 | 3.7 | 1.8 | 98.2 | 80.1 | 89.2 (41.6) | Raw-protocol services |
| LB 5201–6600 | 55.3 | 84.7 | 15.0 | 0.2 | 99.8 | 80.7 | 89.3 (54.2) | yaklang pentest |
| LB 6601–8000 | 61.8 | 95.2 | 3.1 | 1.7 | 98.3 | 92.5 | 90.0 (43.9) | Docker, devices |
| LB 8001–9907 | 47.1 | 83.3 | 11.0 | 5.7 | 94.3 | 74.9 | 81.8 (42.6) | `<instance>` hosts, credential files |
| **LB 1001–9907** | **52.5** | **86.7** | **10.0** | **3.3** | **96.8** | **77.7** | **83.2 (40.6)** | |
| **LB board** | **≈50 (≈30w)** | **≈87 (≈86w)** | | | | **≈75 (≈56w)** | | |
| Sitemap b1 | 35.6 | 70.4 | 28.3 | 1.3 | 98.7 | 64.8 | 79.2 (36.5) | ruflo, claude-for-legal, game-studios: 87.9% clean without them |
| Sitemap b2 | 65.6 | 95.9 | 3.2 | 0.9 | 99.1 | 91.8 | 94.4 (44.7) | ux-ui npm kit (17) |
| Sitemap b3 | 50.1 | 87.6 | 11.1 | 1.4 | 98.6 | 82.9 | 90.6 (49.9) | nvidia Docker (62) |
| Sitemap b4 | 44.3 | 82.4 | 16.4 | 1.2 | 98.8 | 77.8 | 85.4 (43.0) | belt self-install, Docker, ara.so global installs |
| Sitemap b5 | 58.7 | 90.4 | 7.1 | 2.5 | 97.5 | 89.1 | 92.0 (46.8) | 79 bughunter pentest rows: ≈95% clean if covered |
| Sitemap b6 | 61.5 | 85.7 | 13.0 | 1.3 | 98.7 | 79.2 | 94.4 (51.0) | scenario-labs `skill_get` (168): ≈96% clean without it |
| **Sitemap** | **52.6** | **85.3** | **13.3** | **1.5** | **98.5** | **80.8** | **89.3 (45.3)** | |
| **All skills.sh (rows)** | **≈51** | **≈86** | | | | **≈78** | | |
| Sitemap after this report's changes (estimate) | — | **≈88.0**; ≈89.8 after two publishers rewrite paths | | | | | | |

**How Table 4 was computed.**
- **Strict** counts a clean row as uncovered if its only service route is a vendor CLI. The same rule is applied in every slice.
- **Source-weighted** is my computation from the TSVs: the mean, over source repositories, of each repository's clean share. Each of 1,347 sitemap sources and 1,031 leaderboard sources counts once. The bucket notes' own family figures differ by a few points because their rules differ: b4 family-weighted 88.9%, b5 majority vote 93.4%.
- **Leaderboard rows 1–1000** remain keyword upper bounds from the first survey.
- **The "after changes" estimate** reclassifies three groups as clean:
  - scenario-labs' optional `skill_get` rows (+168);
  - rows that were partial only for a global tool install (+64, mostly ara.so);
  - about 18 optional `mcp add` and `hooks:` frontmatter rows.

  That totals about 250 rows, a rise of 2.7 points. The second figure also assumes that claude-for-legal (112 rows) and claude-code-game-studios (60 rows) move their files as the lints direct.

**What Table 4 says.**
1. **The vocabulary generalizes to unranked skills.** No sitemap bucket falls under 97.5% clean-or-partial, and none has more than 2.5% unfit rows. The leaderboard's worst bands reach 5.7%.
2. **Per-row clean shares swing with single publishers, not with grants.** b1's 70.4% becomes 87.9% without three publishers, and b6's 85.7% becomes 96% without one optional fallback line. Per source, the sitemap is cleaner than the leaderboard tail (89.3% against 83.2%).
3. **The CLI broker matters less here.** It is worth 4.5 points per sitemap row, against 9 on the tail and about 30 per install on the whole board. The large CLI-only sitemap families are forcedotcom/sf-skills and google/skills, 95 rows between them ([b6](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b6.md)).

## Sitemap-only skills are young catalogue siblings, not abandoned ones

### Table 5. How the sitemap population differs

| Dimension | Sitemap evidence | Leaderboard comparison | Consequence |
|---|---|---|---|
| **Age** | b5: median first commit 2026-02-17, and 77.6% of rows sit in repos created in 2026. b6: 208 of 255 repos created in 2026, 69% pushed within 90 days. b3: every sampled page was first seen in 2026, with a median of April 10. b1: median last commit 20 days ago. | b1's 90-repo leaderboard sample: median last commit 11 days ago, 67% of repos within 30 days (sitemap: 55%). No first-seen data exists for the leaderboard. | Not older and not abandoned. About as active as the leaderboard, and newer. |
| **Popularity of host repo** | b4: row-weighted median 1,746 stars, and 52% of rows in repos with ≥1,000 stars. b6: median 210 stars. b3: median 326. | — | The popularity of a repository does not carry over to each skill in it. |
| **Shared publishers** | 297 of 1,347 sitemap sources also have ranked skills in leaderboard ranks 1001–9907. Those sources hold 4,001 live sitemap rows (44%). b1 alone: 56 repos, 47% of rows. | Ranks 1–1000 were not compared, so this is a lower bound. | Many sitemap skills are unranked siblings in catalogues whose other members rank. |
| **Publisher concentration** | Top-10 sources hold 47–50% of live rows in every bucket. 79–90% of rows sit in repos with ≥3 rows. | Top-10 share 30–50% by band. | Use per-source shares as the demand measure (Table 4). |
| **Templates** | b1: ruflo 230 plus 17 template repos with 503 rows (47%). b3: 84% of rows family-labelled. b4: ara.so 129 and omniroute 46. b5: eight repos hold 36.7%, including animation-principles 130 and apidojo 100. b6: 79% in families, plus 73 redirect stubs. "Skill by ara.so" (reason-machines) spans four buckets with about 320 rows. | 14–46% by band. | Byte mirrors are absent within buckets (≤11 extra rows per bucket). Redundancy comes from generated, differently worded templates. |
| **Dead** | 1,121 of 10,308 (10.9%). 244 rows have the repo gone (127 of them serpdownloaders); 877 (78%) are skills missing from live repos, mostly renames (lenny-skills 63, agentops 38, flutter 22). | 5.6% for ranks 1001–9907, 2.1–11.9% by band. | Dead pages persist: b3 found 70 of 72 dead rows still served a page with an install figure ([b3](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b3.md)). The registry must key on `source.repo` + `path` + digest. |
| **Duplicates of the leaderboard** | 226 live rows (2.5%). Leaders: sickn33 46 and pstack 29 (b5), useosint 21 (b2), ilteoood copies of awesome-copilot 13 (b4), belt mirrors 12 (b6). | 1.7–6.6% byte mirrors within bands. | Small, and a lower bound. |
| **Service mix** | Vendor accounts 22.0% of rows. MCP routes are heavier: b1 17.9% (ruflo), b6 8.1%, against 4.2% on the tail. CLI-only routes are lighter (2.6–9.0%). New vendors appear (`sf`, gcloud via google/skills, Scenario, Circle, apify 101 rows, muapi 43) but no new route. Local apps with no account: 70 rows in b2 (4.7%), 63 omniroute/ae-cli rows in b4, 14 Roblox Studio rows. | Vendor accounts 26.8% on the tail and 51% in the top 1,000. | More local-app and MCP pressure, less broker pressure. |
| **Refused needs** | Any 12.0% of rows; core purpose 1.5%. Mostly single-publisher (Table 8). | Any 9.4% (regex), core 3.2%. | Lower core share, partly because the sitemap flags were hand-verified. |

**Why these skills are off the leaderboard.** This is not directly known. The evidence points to three causes:
- **unranked siblings in large catalogues**, since 44% of rows come from sources that also have ranked skills;
- **new publishers**, since repos created in 2026 dominate;
- **stale identifiers**, since renamed skills keep sitemap URLs and pages.

skills.sh does not document what puts a skill on the all-time list, so the share due to low installs cannot be separated from the share due to delisting or staleness.

**The page "Installs" value is a different metric.** All 397 sitemap pages that b3 fetched show between 700 and 2,000 installs (median 941). Rank 9,907 on the all-time list has 7 installs ([b3](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b3.md); [API page 49](https://skills.sh/api/skills/all-time/49)). If the page figure were the leaderboard figure, these skills would rank. It must therefore measure something else, so no install weight is assigned to sitemap skills.

## Fifteen sitemap pressures: two additions, two lints, the rest refused or folded

Counts are live rows. "Grep" marks an upper bound with unmeasured precision. Every decision keeps the same principle as the leaderboard changes: bind a value at consent rather than widen a grant.

### Table 6. Decisions on the named cases

| # | Need | Evidence | Decision | Change |
|---|---|---|---|---|
| 1 | **Runtime-fetched instructions: mandatory vs optional** | **Optional:** [scenario-labs/skills](https://github.com/scenario-labs/skills), 169 rows (10.5% of b6). Every skill says to load a missing sibling with `skill_get` from the Scenario MCP "or ask the user to install it". **Mandatory:** [plugin87/ux-ui-agent-skills](https://github.com/plugin87/ux-ui-agent-skills), 17 rows, needs `npx ux-ui-agent-skills@3.1.1 init`, with its gates and references outside the pinned files ([b2](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b2.md)). [illyism/seo-skills](https://github.com/illyism/seo-skills): 6 rows fetch and follow a remote `SKILL.md`, 13 more only recommend it ([b5](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b5.md)). Also metabase `mb skills get`, univer-cli, wren, orca-cli, bibi (2–4 rows per bucket) and rivet link-index stubs (4). On the leaderboard: k-skill 129 plus about 120 stubs. | **Refuse mandatory. Fold optional.** | The refuse line becomes "instructions the skill needs that are not pinned in `files`". A pinned npm version is not a content pin: the kit must be vendored into `files`. An optional sibling fallback is declared in `skills:`, so the harness supplies the sibling and the fallback never runs. Text that only recommends a URL is allowed, and fetched content stays data. amboss lints `skill_get`, remote `SKILL.md` URLs and `npx <kit> init`. Effect: +168 clean rows in b6. |
| 2 | **Files outside the skill folder** (`../_shared`, repo-root scripts, `../../hooks`) | b3: 127 rows reference `../_shared/`, `../<x>/` or repo-root `scripts/` (nvidia 47, zhaoxuya520 25, claude-ads 10). Example: feishu_skills runs `./scripts/get_feishu_token.sh` from the repo root ([b3](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b3.md)). b1: 60 game-studios rows run `../../hooks/yaml-helper.sh`. 33 better-web-ui wrappers point at `../../../skills/<id>/SKILL.md`, and 91 rows read `../<x>/SKILL.md` ([b1](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b1.md)). b6: digitalsamba runs repo-root `tools/`. Leaderboard: 550 cross-skill reads. | **Add a lint** that generalizes the cross-skill-read rule. **No "pack" concept.** | Lint: every relative path the text or a bundled script reads or runs MUST resolve inside the skill directory or inside a skill listed in `skills:`. amboss fixes it in one of three ways: a `../<x>/SKILL.md` read adds `<x>` to `skills:`; another shared file (`_shared/`, `hooks/`, repo `scripts/`, `tools/`) is copied into the skill folder, rewritten and pinned in `files`; a wrapper whose whole body points elsewhere is a stub, which the registry rejects. A pack field would be a second mechanism for what copying already does. |
| 3 | **Hard-coded install paths** (`~/.claude/skills/<self>`, `${CLAUDE_PLUGIN_ROOT}`) | b6: 62 rows (3.9%) read their own scripts at `~/.claude/skills/<self>/` or `~/.agents/skills/` (lingzhi227 21, daymade 5, secondsky 4), and 12 use `${CLAUDE_PLUGIN_ROOT}` or `$CLAUDE_SKILL_DIR` ([b6](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b6.md)). In b2, about 60% of false refused-need flags came from `~/.claude/skills` path mentions. | **Add a `$SKILL_DIR` mapping and a rewrite lint.** No harness aliases. | 0.5.0 already defines `$SKILL_DIR` as a manifest placeholder. 0.6.0 adds that the harness MUST also export `SKILL_DIR` to every process in the run. amboss rewrites `~/.claude/skills/<self>/`, `~/.agents/skills/<self>/` and `$CLAUDE_SKILL_DIR` to `$SKILL_DIR`. It rewrites `${CLAUDE_PLUGIN_ROOT}/…` only if the target lies inside the skill folder; otherwise case 2 applies. Real `.claude` paths stay forbidden, so the contract carries no harness-specific aliases. |
| 4 | **Local apps driven via CLI or HTTP**, not only MCP | b4: [cheaper-inference/omniroute](https://github.com/cheaper-inference/omniroute) has 46 rows using the CLI or REST API of a local server; ae-cli has 17 rows using a gateway CLI with an app-issued `cli-token` ([b4](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b4.md)). b2: 70 local-app rows over MCP (Blender 41, Basic Memory 14, code graphs). el4cteo runs `blender` headless with bundled Python. b5: Blender MCP 14. b6: Roblox Studio 14. | **Fold.** Widen the consent rule and `via.http`. | A service with no account credentials whose route is a stdio MCP server, a CLI, or `via: http: [localhost:<port>]` is a local app. Its consent line is "Controls `<app>` on this computer". `via.http` accepts `localhost:<port>`. An app-issued token is an ordinary `credentials` entry, injected at the broker. A headless binary running bundled scripts is `tools` plus `run: scripts`, with no service. LAN addresses stay blocked. |
| 5 | **Desktop scripting** (`osascript`, ExtendScript) | b2: 2 hand-verified rows, the Apple Mail skill in rbouschery/marketplace (14 `osascript` scripts that can send mail) and [aedev-tools/adobe-agent-skills](https://github.com/aedev-tools/adobe-agent-skills) driving After Effects through `osascript`. 7 rows by grep (0.5%). | **Refuse**, as an explicit line. | `tools: [osascript]` would give ambient control of every Mac app and every account signed in there. 0.5.0 already calls Apple Events "an escape, not a command" that the isolated profile MUST prevent ([contract §Outward actions](../contract/0.5.0/README.md)). New refuse line: "scripting other desktop applications (Apple Events, ExtendScript, COM, `open -a`)". The supported route is a local-app MCP server the user configured (case 4). |
| 6 | **Per-org CLI profiles** (sf `--target-org`); gcloud `env` and attribution | [forcedotcom/sf-skills](https://github.com/forcedotcom/sf-skills): 24 of 52 b6 rows pass `--target-org <alias>` and 15 mention `sf org login`. They mix `sf data query` reads with `sf project deploy` writes. The leaderboard adds 45 forcedotcom `<instance>` rows. [google/skills](https://github.com/google/skills): 39 of 43 b6 rows set `CLOUDSDK_METRICS_REQUEST_ATTRIBUTION`, against 96 at leaderboard rank. Their text is advisory, and b6's auto label over-claimed write ([b6](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b6.md)). | **Add `account: "{<label>}"`.** **Keep `env:`.** **Add vendor profiles.** | `account` names the CLI profile, org, project or context the user binds at consent. The broker pins it (`--target-org`, `--project`, `--profile`, `--context`) and rejects calls that select another, so the consent record names one account. The general form works for sf, gcloud, aws and kubectl. `env:` is confirmed by 39 more rows. google/skills declares `access: [read]`, under the advisory-skill rule. The conformance suite adds sf and gcloud read/write subcommand profiles beside Lark's, which together cover 95 sitemap rows. |
| 7 | **Plugin profile files** under `~/.claude/plugins/config` | [anthropics/claude-for-legal](https://github.com/anthropics/claude-for-legal): 112 of 117 rows load a per-practice profile from `~/.claude/plugins/config/<plugin>/CLAUDE.md` at the first workflow step, and some update it ([b1](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b1.md)). One publisher. | **Refuse the path. Fold the need into `$SKILL_STATE`.** | `.claude` stays agent configuration. The profile moves to `$SKILL_STATE/profile.md`, which persists without review and which the harness MUST let the user open and edit. amboss lint: "`~/.claude/plugins/config` is agent configuration; use `$SKILL_STATE`". Sharing one profile across a publisher's 117 skills is left open (open question 3). The rows stay partial until rewritten. |
| 8 | **`.claude/docs` as a data directory** | [donchitos/claude-code-game-studios](https://github.com/donchitos/claude-code-game-studios): 60 of 73 rows keep design docs, config and templates under project `.claude/docs/`. Only 2 other rows in b1 do the same. | **Leave `.claude` forbidden.** **Add a lint.** | A carve-out would set a precedent inside a directory that also holds settings and hooks. The only carve-out stays project `.agents/*.md` at depth 1. Lint: "`.claude/<x>` is agent configuration; use a project path (`docs/`, `design/`) or `$SKILL_STATE`". |
| 9 | **Clone-and-run third-party repos** | b1: 31 rows `git clone` another repo, then `pip install -r` and `docker compose up`; 28 of them are reason-machines/security-skills. b3: 65 of 74 reason-machines/marketing-skills rows clone or install third-party code ([b3](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b3.md)). The "Skill by ara.so" template spans about 320 rows across four buckets. Many put the install lines in a section addressed to the user. | **Refuse when the agent runs it.** | New refuse line: "running third-party code that is neither pinned in `files` nor a pinned `tools` entry". A published program is declared as `tools: [<pkg>@<version>]`. Install text addressed to the human is documentation, not a need, and the classifier should not flag it. |
| 10 | **Global tool installs** | b2: "global-install" (`npx -y`, `brew install`, `-g`) is the largest single 0.5.0 failure, on 157 rows (unverified). b4: 171 rows by grep (10.9%); 51 ara.so rows are partial only for this. b6: 99 rows with unpinned `npx -y`/`@latest`/`uvx` (42 syncfusion) and 16 with `curl \| sh`. Leaderboard 1001–2400: 13.1%. | **Fold under `tools`.** **Refuse `curl \| sh`.** | A pinned `tools` entry is the declaration. At consent the harness installs the named package version from its registry (npm, PyPI, Homebrew, crates, Go), outside the run, so the skill's own install step becomes a no-op. `curl \| sh` and unpinned specs are refused, and amboss pins the version it resolved at hardening time. `run: install` stays limited to project dependencies. Effect: +64 clean rows. |
| 11 | **`sudo`, GPU and host-level needs** | b3: `sudo` in 63 rows (4.6%; nvidia 24, low-level-dev 11); GPUs in 78 rows (76 nvidia, through `nvidia-smi`, `--gpus` and `CUDA_VISIBLE_DEVICES`); host driver and container-toolkit installs. b4: model-weight downloads in 72 rows (orchestra-research). Grep only, not hand-verified. | **Refuse root and host installs.** **Leave GPU out of the vocabulary.** | Refuse line: "root (`sudo`), kernel modules, host drivers and system packages", placed beside the Docker socket. A GPU is a resource, not a permission: a harness MAY expose one and documents it, and no manifest field asks for it (open question 4). |
| 12 | **Embedded probes, serial ports and CAN** | b5: [zhinkgit/embeddedskills](https://github.com/zhinkgit/embeddedskills) uses J-Link, OpenOCD, probe-rs, serial and PTY terminals, and a CAN adapter. These 7 rows are unfit, and b5 has 12 device rows in all ([b5](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b5.md)). b4: esptool and arduino-cli, 6 by grep. b3: firmware flashing and USB recovery, 19 by grep. b1: 4 of 22 device flags are physical; the other 18 are simulators. | **Refuse, under one widened `devices` line.** | The line becomes "physical devices: phones, USB, serial, CAN, JTAG/SWD probes, firmware flashing, raw disks". Simulators and emulators stay `tools`. b1 confirms the split: 18 of 22 flags were simulators. |
| 13 | **Optional `claude mcp add` lines vs registering** | b5: [capawesome-team/skills](https://github.com/capawesome-team/skills) carries an optional `claude mcp add --transport http capawesome …` ("never block on it") in about a dozen skills; 4 skills write `.mcp.json`. b1: 18 legal rows say "if an MCP connector is available". b2 and b4: install sections caused many false bundled-MCP flags. | **Add `optional: true` on a service.** **Refuse registering.** | `services.<id>.optional: true` means the skill works without the service. At consent the user binds it or skips it, and an unbound service is absent from the run. This also settles whether an unbound `~~category` blocks the skill: it does not if it is optional. The agent running `claude mcp add` or writing `.mcp.json` stays an agent-config write. A command shown to the user is not a need. |
| 14 | **Skill-carried `hooks:` frontmatter** | ruflo: 57 rows with `hooks:` blocks (pre/post `echo` and `npx … hooks`), b1. [astronomer/agents](https://github.com/astronomer/agents) 2 and zxkane 4, b6. | **Refuse.** Strip at hardening. | Frontmatter MUST NOT contain `allowed-tools` or `hooks`. amboss refuses to harden a skill with either until the key is removed. A harness MUST NOT honour `hooks:` from any foreign frontmatter, the same rule as decorative `mcp:`. Most such skills work without their hooks and become clean once the key is stripped. |
| 15 | **System-cleanup and home writes** | b6: [daymade/claude-code-skills](https://github.com/daymade/claude-code-skills) macos-cleaner deletes user caches and Docker or OrbStack data after approval (1 row). b3: about 23 rows mention `~/Documents`, `~/Desktop`, `~/Downloads` or a notes vault. 917dhj/deeppapernote writes into an Obsidian vault (1 row). | **Refuse home writes. Fold new-file output into `$OUTPUT_DIR`.** | `$USER_HOME` stays read-only. Deleting or changing files outside the project cannot be undone at review, so it is refused. A skill that saves new notes or exports into a folder the user picks uses `$OUTPUT_DIR`, which the user may point outside the repo at consent (new files only). |

### Table 7. Smaller cases the sitemap raised

| Need | Evidence | Decision |
|---|---|---|
| Redirect and link-index stubs | kostja94 69 `status: moved` stubs (b6); rivet-dev 4 link-only bodies (b2) | **Leave** to the registry, which rejects them (the leaderboard decision). |
| Second-model bridge MCP servers | wanshuiyin `claude-review`, `grok`, `antigravity`: 19 rows (b4) | **Fold**: `services … spend` with `via: mcp`. Closes the earlier question about second-provider agent CLIs the same way. |
| Browser profile and cookie-store reads | 5 rows, including linkedin-reader and a Hindsight forensics skill (b4) | **Refuse**, already covered: browser profiles are forbidden private data. Not `browser`. |
| Home credential stores (`~/.aws`, `~/.ssh`) | 41 rows by grep (b4); 176 text mentions in b6, mostly warnings | **Leave**: forbidden. The credentialed CLI goes through the broker. |
| Physical actuation through a cloud API | Tesla Fleet API (1 row, b5) | **Fold**: `services: tesla: write`, confirmed per call. |
| Scoped pentest playbooks | [elementalsouls/claude-bughunter](https://github.com/elementalsouls/claude-bughunter) 79 rows (b5); zhaoxuya520 41 (b3); mukul975 7 (b4) | **Leave** the leaderboard rule: `network: ["{target}:<port>"]` plus pinned `tools` is allowed. An unnamed target is refused. |
| Narrow memory paths | aaron-marketing-skills 117 rows write only under `memory/` (b2) | **Lint hint**: narrow `write: [$REPO_ROOT/**]` to the paths actually written. |
| App-bundled documentation | axiom reads Apple's documentation inside Xcode.app (1 row, b3) | **Leave**. No placeholder for it; open question 5. |

### Final 0.6.0 vocabulary reference

This block integrates three sources: the first survey's reference block, the leaderboard report's changes, and the sitemap decisions above. `# S:` marks a change made in this report. Risk classes keep the 0.5.0 order: `outward` > `exec` > `network` > `local-write` > `read-only`.

```yaml
hardened:
  version: "0.6.0"
  context: isolated | conversation
  activation: invoked | session     # session: SKILL.md re-injected every turn, after compaction and into sub-agents
                                    #   (instructions only, no grants). "Stays active for the whole session."
  capabilities:
    read:  [<path>]                 # read-only. "Reads <resolved paths>."
    write: [<path>]                 # local-write. Reviewed before apply. Implies read.
                                    #   $OUTPUT_DIR: directory the user picks at consent (default <repo>/output/<skill>/);
                                    #   S: may lie outside the repo (notes vault, ~/Documents/<x>). New files only.
                                    #   $USER_HOME stays read-only; .claude/** and other agent config stay hidden.
    git: [read, local, push]        # read: history, remotes (URLs), bisect. local: branches and commits in the private
                                    #   copy (hooks off unless run: project-code). push: outward, confirmed each time.
    run:
      - project-code                # exec. Any code in this project, within these grants.
      - install                     # exec. Project dependencies only, from the project's registries.
      - scripts                     # exec. The skill's own scripts, pinned in `files`, via a declared interpreter.
      - agents                      # outward. Agents outside this session. In-session sub-agents need no grant.
    tools: [<bin>@<version> | <argv pattern>]
                                    # exec. Version REQUIRED; an npm scope (@org/pkg) may name the bin.
                                    #   S: the harness installs the pinned package from its registry outside the run at
                                    #   consent; this is where global installs go. curl|sh and unpinned specs refused.
                                    #   Simulators/emulators (xcrun simctl, emulator) are tools; device sets in $SKILL_STATE.
                                    #   S: never osascript/open -a/AppleScript/COM, sudo, docker.
    network:
      - <host>[:<port>]             # "Can send data to <host>." Also the route for uncredentialed raw TCP.
      - "*.<domain>"                # Refused on Public Suffix List entries.
      - "{<label>}.<domain>"        # Tenant label typed at consent -> one exact host, allowed under PSL suffixes.
      - "{<label>}"[:<port>]        # Whole host typed at consent (self-hosted instance, authorised test target).
                                    #   Public addresses only.
      - public                      # Any public host on 443.
      - localhost                   # Servers this run starts; they stop with the run.
      - localhost:<port>            # A local service already running on <port>.
    provider: [search]              # generate deferred (<=0.4% verified use).
    browser: [isolated, session]    # isolated: own profile, sites limited by network. session: the user's signed-in
                                    #   browser, each new site and each submitting action confirmed.
    services:
      forge: read | write           # own project; forge:<owner>/<repo> or forge:"{repo}" (named at consent). Author-declared.
      <id>:
        access: [read, write, spend]   # declared, never inferred from mentioned CLIs. write/spend: outward, confirmed.
        optional: true              # S: NEW. Works without it; user binds or skips at consent. Unbound = absent.
        account: "{<label>}"        # S: NEW. CLI profile/org/project/context bound at consent; the broker pins it
                                    #   (--target-org, --project, --profile, --context) and rejects others.
        via:                        # exactly one
          mcp: <url | registry name | configured server | "~~<category>">
          cli: <bin>@<version>      # brokered outside the run with its own credential store (psql, ssh included)
          http: [<host> | "*.<domain>" | "{<label>}.<domain>" | "{<label>}" | "localhost:<port>"]   # S: localhost:<port>
        env: { <NAME>: "<literal>" }   # non-secret literals set on brokered calls; shown at consent.
                                    #   Denied: PATH, HOME, LD_*, DYLD_*, *_PROXY, credential names.
        credentials:
          - { name: <NAME>, secret: true, optional: true }   # injected at the broker only; .env* stays hidden
        tools: [<mcp tool>]         # optional narrowing
      # Local app (S: widened): no account credentials and route = stdio MCP, cli, or http localhost:<port>.
      #   Consent: "Controls <app> on this computer", not "your <service> account". LAN addresses stay blocked.
  skills: [<name>[@sha256:…]]       # MUST list every sibling skill the text reads, runs or loads at run time
                                    #   (../<x>/SKILL.md, S: skill_get-style fallbacks).
```

**Path placeholders:** `$REPO_ROOT`, `$WORK_DIR`, `$USER_HOME` (read-only), `$TEMP_DIR`, `$SKILL_STATE`, `$OUTPUT_DIR`, and `$SKILL_DIR`. S: the harness MUST export `SKILL_DIR` to every process in the run.

**Rules beside the block:**

| Rule | Source |
|---|---|
| Instructions the skill needs MUST come from files pinned in `files` or from skills in `skills:`. Fetched content is data. | Leaderboard; S: narrowed to mandatory |
| S: Every relative path the text or a bundled script reads or runs MUST resolve inside the skill directory or a listed skill. amboss vendors shared files, rewrites install paths to `$SKILL_DIR`, and refuses `.claude/**` and `~/.claude/plugins/config/**` targets with a `$SKILL_STATE` hint. | Sitemap cases 2, 3, 7, 8 |
| S: `SKILL.md` frontmatter MUST NOT contain `allowed-tools` or `hooks`. Harnesses ignore foreign `hooks:` and `mcp:` keys. | Sitemap case 14; leaderboard rule 16 |
| `tools` entries MUST pin a version. | Leaderboard rule 17 |
| `access` is declared, never inferred. Vendor profiles (Lark; S: sf, gcloud) default unknown subcommands to outward. | Leaderboard rule 15; sitemap case 6 |
| In-session sub-agents run with at most the caller's grants. Background processes stop with the run. `show` is always available. User credentials are never readable. | First survey |
| Actions against hosts the user has not named are refused. | Leaderboard |

**Net change against 0.5.0:**
- **New fields and grants:** `services` (absorbing `forge`, `mcp` and the MCP-only rule), `tools` (replacing `commands`), `run: scripts`, `browser`, and the `activation` field.
- **Collapsed:** `git` becomes read, local and push.
- **Renamed:** `web` becomes `provider`.
- **New placeholders:** host placeholders and `$OUTPUT_DIR`.
- **Added inside `services`:** `optional`, `account` and `env`.
- **Lints:** the four sitemap lints above.
- **No new top-level grant came from the sitemap.**

## Refused needs: 1.5% of sitemap rows exist for them, and two lines are new

### Table 8. Refused needs across skills.sh (live rows flagged)

| Type | LB 1001–9907 (regex flags) | Sitemap (final labels) | Sitemap concentration | Precision evidence | Pooled share of 17,599 live rows (upper bound) |
|---|---|---|---|---|---|
| Self-install, skill installers | 385 | 208 | belt banner 80, ux-ui 17, k2f 17 | Raw-to-kept: 72→39 (b3), ~30→12 (b5). Leaderboard 8001–9907: 9 of 274 `npx skills add` mentions were real. | 3.4% |
| Bundled or registered MCP | 86 | 205 | ruflo 94 | 29→14 (b3); many hits are install sections (b2, b4) | 1.7% |
| Runtime-fetched instructions | ≈249 (k-skill + stubs, structural) | 178 | scenario-labs 168 (optional) | Structural, exact | 2.4%; **mandatory only ≈1.5%** |
| Docker | 110 (grep), 14 hand-verified in one band | 169 | nvidia 62 | Flagged as a named tool; core purpose in 0–5 rows per bucket | 1.6% |
| Unscoped offensive targets | ≈121 (yaklang 101) | 98 | bughunter 79 | Family rule plus hand reads | 1.2% |
| Agent-config writes | 138 | 94 | — | 52→10 (b3), ~60→16 (b5); 3 of 6 real (8001–9907) | 1.3% |
| Hooks | 62 | 82 | ruflo 57 (frontmatter) | Structural for frontmatter; 3 of 6 real elsewhere | 0.8% |
| Daemons, schedulers, tunnels | 60 | 57 | b4 30 | 17→2 (b3), 4→2 (b5); 1 of 6 real (8001–9907) | 0.7% |
| Transcript reads | 52 | 50 | — | 10→6 (b3); `~/.codex/sessions` confirmed (b2) | 0.6% |
| Physical devices | 26 | 27 | embeddedskills 7 | 22→4 (b1), 15→0 (b3); most flags were simulators | 0.3% |
| Package or app publishing | 37 | 18 | — | 2 of 6 real (8001–9907) | 0.3% |
| Bot evasion | 16 | 13 | — | 12→2 (b1), 7→1 (b3), 6→1 (b5) | 0.2% |
| Money transfer, trading | 51 | 9 | dhanhq, Circle wallet | 4→1 (b1); 2 of 6 real (8001–9907) | 0.3% |
| `sudo`, host drivers (new) | not measured | 63 by grep | nvidia 24 | Not hand-verified | ≤0.4% |
| Desktop scripting (new) | not measured | 2 verified, 7 by grep | — | Hand-verified | <0.1% |
| **Any refused need** | **794 (9.4%)** | **1,104 (12.0%)** | | Raw regex precision about 40% (b2: 101 flagged pairs; b6: about 25 of 40 false) | **10.8%** |
| **Refused need is the core purpose (0.6.0 `n`)** | **273 (3.2%)** | **134 (1.5%)** | | Sitemap flags mostly hand-adjudicated | **2.3%** |

Sources: [whole-leaderboard report](Capability%20survey%20of%20all%20skills.md) Table 7, and the six sitemap notes. The pooled base excludes ranks 1–1000, whose counts are not comparable.

**Reading Table 8.**
- **Leaderboard counts** are regex flags, so many are false. Applying the sitemap's measured precision of about 40% puts the leaderboard's "any" share near 4–5%, as b2 estimated ([b2](../research_notes/Capability%20survey%20of%20all%20skills/sitemap_b2.md)).
- **Sitemap counts** are mostly verified, but they cluster in a handful of publishers. Seven families (ruflo, scenario-labs, belt, bughunter, nvidia, ux-ui, k2f) supply about 570 of the 1,104 flagged rows.
- **Per source, refused needs are rare.** b6's source-weighted share is 5.6%.

### Table 9. Final refuse list for 0.6.0

| # | Refused | Status | Why |
|---|---|---|---|
| 1 | Hooks, including `hooks:` frontmatter | Kept; S: frontmatter rule | Hooks act on the agent and see every command |
| 2 | Bundled or registered MCP servers; daemons, schedulers, inbound tunnels | Kept | Long-running, unpinned code outside tool checks |
| 3 | Agent-config writes: settings, MCP config, `claude mcp add`, `.mcp.json`, `~/.claude/plugins/config`, project `.claude/**`, user memory files | Kept; S: examples added | Persistence and self-escalation |
| 4 | Self-installing or self-updating skills; S: unpinned third-party code (clone-and-run, `curl \| sh`) | Kept and widened | Code not covered by `files` or a pinned `tools` entry |
| 5 | Instructions the skill needs that are not pinned (runtime loaders, kits, remote `SKILL.md`) | Leaderboard; S: mandatory only | Consent digest would not cover the instructions |
| 6 | Transcript reads | Kept | Private data of every session |
| 7 | Author auto-approval (`// turbo`) | Kept | Confirmation belongs to the user |
| 8 | Bot evasion | Kept | The harness would help circumvent access controls |
| 9 | Actions against hosts the user has not named | Leaderboard | Unscoped offensive work |
| 10 | Docker socket; S: root (`sudo`), kernel modules, host drivers, system packages | Promoted and widened | Each is equivalent to host control |
| 11 | Physical devices: phones, S: USB/serial/CAN/JTAG/SWD probes, firmware flashing, raw disks | Kept and widened | Irreversible and outside the sandbox |
| 12 | S: Scripting other desktop applications (Apple Events, ExtendScript, COM, `open -a`) and launching programs outside the run | New line; escape rule already in 0.5.0 | Ambient control of every app and its accounts |
| 13 | S: Writing or deleting under `$USER_HOME` outside `$OUTPUT_DIR` and `$SKILL_STATE` (cleanup, caches, Library) | New line | Cannot be undone at review |
| 14 | Package and app publishing; money transfers and trading | Kept | Supply-chain risk and irreversible |
| 15 | Rerouting model traffic (`ANTHROPIC_BASE_URL`) | Kept | Captures every prompt |

Nothing leaves the list. Every member recurs in the sitemap at 0.1–2% of rows. Removing any one would admit a real pattern rather than unblock a common one.

## Open questions and limitations

| # | Question or limitation | Why it matters | Suggested next step |
|---|---|---|---|
| 1 | **CLI brokering is still untested.** | It is worth about 30 points of install-weighted coverage on the leaderboard and 4.5 points per sitemap row. sf and gcloud now need profiles beside Lark's. | Build the broker and the three vendor profiles before freezing 0.6.0. |
| 2 | **The sitemap may hide more skills.** Two sitemaps hold exactly 10,000 URLs each and a third returns 404. 215 ranked skills are missing from it. | The surveyed 10,308 are a sample of the unranked set, not the whole. | Re-enumerate when skills.sh publishes a third sitemap, or sample by source repository. robots.txt disallows `/api/` for crawlers. |
| 3 | **Shared state across a publisher's skills.** `$SKILL_STATE` is per skill. claude-for-legal wants one profile for 117 skills. | Without sharing, 112 rows need the profile duplicated or held in one profile skill. | Decide whether skills with the same `source.repo` and digest-pinned `skills:` links may share one state directory. |
| 4 | **Resource needs** (GPU, large downloads) have no field. | 78 rows (nvidia) and 72 model-weight rows fail at run time rather than at consent. | Consider a non-grant `requires:` hint after one harness ships GPU passthrough. |
| 5 | **App-bundled read paths** (Xcode.app documentation) have no placeholder. | 1 row, from a family of 27. | Leave until it recurs. |
| 6 | **Scoped pentest consent.** Whether a `{target}` playbook counts as covered moves b5 from 90.4% to about 95%. | About 220 rows board-wide (yaklang, bughunter, zhaoxuya520). | Write the consent text for a typed target, then count these rows as clean. |
| 7 | **No install counts for sitemap skills.** The page "Installs" figure (700–2,000 on every page sampled) is not the leaderboard metric. | Sitemap rows add no install weight, and no install-weighted pooled figure is possible. | Ask skills.sh what the page figure measures. |
| 8 | **Classifiers differ by slice.** Each slice adapted the `all_p05` scanner and used its own rules and fixes. Proxy columns (Table 3) are not comparable, and the hash length differed (10 against 12 characters), which weakens duplicate detection. | Cross-slice gaps under about 5 points are noise. | Freeze one scanner and one hash before the next survey. |
| 9 | **A single reader per slice**, with no inter-rater check. Hold-outs were 32–53 rows. Some were drawn before final fixes (b4, b5, b6), so residual error is partly unmeasured. | Services and refused-need cells decide the fit columns. | Run a 100-row second-reader check across all fourteen slices. |
| 10 | **Grep-only counts** (`sudo`, GPU, hard-coded paths, global installs, home-directory mentions) have unmeasured precision. | Several decisions rest on upper bounds. The decisions hold even at 10% precision, because each is a refuse line or a lint. | Hand-verify a 50-row sample per pattern if a decision is revisited. |
| 11 | **Dead rows are unlabelled** (1,121 sitemap, 495 leaderboard). Bucket notes did not recover renames from history. | Some "dead" rows are renamed live skills, which the survey never saw. | The registry keys on `source.repo` + `path` + digest and drops unresolvable ids. |

## Conclusion

The sitemap answers the earlier report's last open question. The 10,308 unranked skills are not a different population. They are the same long tail, published more recently, in bigger catalogues and more often renamed. Every new pressure they add sits where a skill meets its packaging and its host: where its files live, where its tools come from, which local app or org it drives, and whether a dependency is mandatory. None of it concerns what the skill may do. The vocabulary therefore stays closed at the top level, and most of the work moves into amboss: vendoring shared files, rewriting install paths to `$SKILL_DIR`, pinning tools, and stripping `hooks:`. A linter can fix these mechanically, so the remaining partial rows are largely an authoring backlog rather than a contract gap.

Two of the new fields, `optional` on services and `account` on CLIs, do more than their row counts suggest. Each lets the user bind a concrete thing at consent, as the host placeholders and `~~category` already do. Together they turn "MCP if available" and "pass your org alias" from refused or partial into one consent line. The leaderboard showed the contract growing by binding at consent. The sitemap shows it can keep growing that way without adding a grant. What still decides real-world coverage is the CLI broker, which neither population can test for you.
