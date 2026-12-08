# Off-leaderboard skills (skills.sh sitemap bucket 6, 1,718 entries) tested against the revised 0.6.0 capability vocabulary

Data: `sitemap_b6.tsv` (one row per entry, 1,718 rows, the column set the brief asked for, in `research_notes/Capability survey of all skills/`). Method: GitHub partial clones of 262 repos (sparse checkout, deleted at once, about 250 MB kept as text), the earlier `all_p05` scanner and `classify2.py` adapted, then rule fixes and hand labels. Scripts and corpus are in `/private/tmp/claude-501/s/638271843482/scratchpad/sm_b6/`. I did not fetch any skills.sh page, because every entry mapped to a repo folder or was clearly gone. The `provider` column is not in the requested TSV schema. Web search and fetch show up only as `network: public` and in this note's counts.

Basis used below: **1,606 live rows** (found and read), of which **73 are redirect stubs** and **1,533 are real skills ("non-stub")**. Percentages use non-stub live rows unless stated. Bodies are hashed on the lower-cased, whitespace-normalised text after frontmatter, with SHA-1 cut to 10 characters, the same method as `all_p05`.

## How many rows and distinct bodies need each grant, and what share fits 0.5.0 versus the revised 0.6.0?

### Takeaway
Only 22% of these skills need any vendor service, and 60% fit 0.5.0 cleanly. The revised 0.6.0 fits about 85% cleanly and 98.6% clean or partial, and about 96% clean if one publisher's optional runtime-loader line is ignored. Rows and distinct bodies are the same to within one row, because exact duplicates are nearly absent.

### Cited Findings
- **Population.** 1,718 entries from 262 repos (259 distinct owners). 1,606 are live: 1,533 real skills, 73 stubs, and 1,605 distinct bodies overall. 112 are dead: 91 where the repo exists but the skill folder is gone (moved, renamed, removed), and 21 in 7 repos that return "not found". Per-repo status is in `repo_status.txt`. Repos with 3 or more rows form 86 families that hold 1,361 rows; 172 rows are singletons. Top-10 sources hold 48.9% of live rows. Largest are [scenario-labs/skills](https://github.com/scenario-labs/skills) 169, [kostja94/marketing-skills](https://github.com/kostja94/marketing-skills) 152, [nexscope-ai/ecommerce-skills](https://github.com/nexscope-ai/ecommerce-skills) 97, [social-media-skills/skills](https://github.com/social-media-skills/skills) 80, [syncfusion/react-ui-components-skills](https://github.com/syncfusion/react-ui-components-skills) 61, [forcedotcom/sf-skills](https://github.com/forcedotcom/sf-skills) 52 live of 68.
- **Grant needs, non-stub live rows (n = 1,533).** Rows / distinct bodies / source-weighted (each of 239 sources counts once):

| Need | Rows | Bodies | Source-weighted |
|---|---|---|---|
| read project (any) | 1,066 (69.5%) | 1,065 | 77.4% |
| read user home | 12 (0.8%) | 12 | 0.9% |
| write project | 763 (49.8%) | 762 | 60.3% |
| write `$OUTPUT_DIR` only | 69 (4.5%) | 69 | 8.1% |
| output dir used at all | 120 (7.8%) | 120 | 12.5% |
| git read or more | 111 (7.2%) | 111 | 9.2% |
| git local or push | 79 (5.2%) | 79 | 6.6% |
| git push | 25 (1.6%) | 25 | 1.6% |
| forge read or more / write | 31 (2.0%) / 15 (1.0%) | 31 / 15 | 3.1% / 1.2% |
| run project-code | 273 (17.8%) | 273 | 18.9% |
| run install | 275 (17.9%) | 275 | 30.0% |
| run scripts | 325 (21.2%) | 325 | 28.7% |
| run agents | 14 (0.9%) | 14 | 2.3% |
| run none | 918 (59.9%) | 917 | 47.3% |
| tools (non-trivial bins) | 237 (15.5%) | 237 | 17.0% |
| network any | 293 (19.1%) | 293 | 33.7% |
| network hosts / suffix / public / localhost / user-host | 122 / 39 / 86 / 45 / 1 | | |
| browser any / session | 70 (4.6%) / 7 (0.5%) | | 9.3% / 1.2% |
| services any | 338 (22.0%) | 338 | 24.4% |
| via mcp / cli / http | 124 / 124 / 90 | | 3.6% / 7.2% / 13.6% |
| service access includes write / spend / read-only | 268 (17.5%) / 141 (9.2%) / 51 (3.3%) | | |
| activation session | 1 (0.1%) | | |
| any refused need (upper bound) | 229 (14.9%) | | 5.6% |

- **Services by id.** Scenario 67, Salesforce 42 (`sf` CLI), gcloud 41 (all of them from [google/skills](https://github.com/google/skills)), Circle 15 ([circlefin/skills](https://github.com/circlefin/skills)), Roblox Studio 14 (MCP, local app), inference.sh/belt 13. Then OpenAI 9, AWS 6, OpenRouter 5, ElevenLabs 5, Render 5.
- **Refused needs, non-stub rows, after hand review of every auto flag.** The auto flags were mostly false positives (see the error figures under question 2), so these counts come from my adjudicated list. Runtime-loaded instructions 168, bundled or registered MCP server 18, self-install 17, agent-config writes 15, hooks 6 (skill-frontmatter `hooks:`, from [astronomer/agents](https://github.com/astronomer/agents) and [zxkane](https://github.com/zxkane)), money transfer or trading 5 (dhanhq, Circle agent-wallet), transcripts 4, daemon 3, publish 3, devices 1. Bot evasion 0 (the one auto hit, CNKI download, only detects a captcha). Docker appears in 25 rows as text, not tagged.
- **Fit, non-stub live rows:**

| | 0.5.0 | 0.6.0 revised |
|---|---|---|
| clean (`y`) | 914 (59.6%) | 1,304 (85.1%) |
| partial | 157 (10.2%) | 208 (13.6%) |
| `n` | 462 (30.1%) | 21 (1.4%) |
| clean or partial | 70% | 98.6% |
| source-weighted clean | 50.8% | 94.4% |
| strict 0.6.0 (CLI-brokered service counts as not clean) | | 1,199 (78.2%) |

  Counting the 73 stubs as clean (they are a registry matter), the bucket-wide live figures are 61.5% under 0.5.0 and 85.7% under 0.6.0. Counting all 1,718 entries with dead rows as non-fits, 0.6.0 is clean for 80.2%.
- **Sensitivity: the 85% is driven by one publisher's line.** 168 of the 208 partial rows are [scenario-labs/skills](https://github.com/scenario-labs/skills). Each tells the agent to load missing sibling skills at run time with `skill_get` from the Scenario MCP, or to ask the user to install them. I tagged this `runtime-instructions` and `partial`, because Table 5 row 1 of the earlier report (`reports/Capability survey of all skills.md`) refuses runtime-fetched instructions. If that optional fallback is ignored, 0.6.0 is clean for 96.0% of non-stub rows and the other refused needs total about 4.7% of rows (72 flags).
- **Where 0.5.0 fails (462 `n` rows, 30%).** The `n` rows come from vendor CLIs and HTTP APIs (sf, gcloud, belt, Circle), from browsers, and from refused needs. Whole families flip: google/skills is 4.7% clean under 0.5.0 and 97.7% under 0.6.0, and sf-skills 15.4% and 100%. The revised vocabulary's additions that matter most for this bucket are the CLI-brokered `services` route (about 124 rows) and `via: mcp` for Scenario and local-app MCPs (124 rows). Host placeholders matter for 1 row here.
- **Pure-guidance families dominate and are trivially clean.** kostja94/marketing-skills (152, 83 of them real after stubs), nexscope-ai (97), social-media-skills (80), deanpeters/product-manager-skills (31), cesartevisual/threejs-skills (24), phaserjs/phaser (28): all 100% clean under both versions. They are the reason 0.5.0 looks better here than on the leaderboard.

### Inferences
- The grant need profile of this bucket is "write project files and run the project's checks" (50% write, 18% project-code), far less "talk to a vendor" than the leaderboard, so the vocabulary change is worth fewer points here per row. The 0.5.0-to-0.6.0 gain is 25 points per row (60% to 85%), about 35 per source. The gain comes almost wholly from three vendor families (sf, gcloud, Scenario) and the refused-need relabelling.
- Because rows equal distinct bodies, deduplicating changes nothing. What changes the counts is publisher concentration: five publishers (scenario-labs, kostja94, nexscope, social-media-skills, syncfusion) hold 559 rows, 33% of the bucket. Per-source weighting is the better demand measure, and it moves clean-0.6.0 from 85% to 94%.
- A harness without a CLI broker would lose 78% to 85% = 7 points per row, a smaller exposure than the earlier report's 11 points per row for ranks 1001–9907. This is because sf-skills and google/skills (95 rows) are the only large CLI-only families.

### Gaps
- Fit verdicts for 0.5.0 are derived by rule from the columns (same rule as `all_p05`), not read against the 0.5.0 manifest grammar one skill at a time.
- Network and `public` are the weakest columns: roughly 1 in 5 hand-read network cells was wrong (see question 2), so network shares are upper bounds.
- 112 dead rows have no labels (family `dead:*`, fits `n`). I did not try to recover moved skills from history.

## How do these off-leaderboard skills differ from the leaderboard (age, quality, dead, duplicate, categories)?

### Takeaway
They are mostly new, actively pushed, mid-popularity repos, not abandoned ones. Median repo stars are 210, 82% of repos were created in 2026 and 69% were pushed in the last 90 days. They are lighter on vendor services and network, heavier on coding-workflow and guidance templates, and dead and stub shares are higher than the leaderboard average. Only 13 rows (0.8%) duplicate a leaderboard body.

### Cited Findings
- **Age and activity.** I queried repo metadata for the 262 repos with 5 GraphQL calls through `gh`. 255 exist; 208 were created in 2026, 34 in 2025, and 13 earlier (a few from 2011–2020). 176 of 255 (69%) were pushed in the last 90 days as of 2026-12-09, and only 3 have not been pushed for over a year. Weighted by rows, 1,283 of 1,606 live rows come from repos created in 2026 and 1,398 from repos pushed in the last 90 days. Median stars are 210; 71 repos have 1,000 stars or more (maximum 86,269); 41 have under 10 and 7 have none. 3 are archived. 171 live rows come from repos with fewer than 10 stars. Source: `repo_meta.json`, from the GitHub GraphQL API.
- **Dead.** 112 of 1,718 (6.5%): 91 skill gone, 21 repo gone. The six leaderboard bands from rank 1001 to 9907 had 2.1% to 11.9% dead rows in Table 8 of the earlier report, so this bucket is inside the range. A moved skill (for example forcedotcom/sf-skills lost 16 of 68 rows to renames) usually means the repo is alive and reorganised. [timschoch/skilly](https://github.com/timschoch/skilly) (15 rows) and six other repos 404.
- **Stubs and templates.** 73 redirect stubs (4.5% of live), 69 of them in kostja94/marketing-skills: `metadata: status: moved`, `successor:` and a line telling people to `npx skills add` the new repo ([example](https://github.com/kostja94/marketing-skills)). The earlier report counted about 36 Shopify and Analog redirect stubs by grep, so this is a bigger single publisher. Template families are the norm: 86 families of 3 or more rows contain 79% of the bucket. nexscope-ai's 97 rows share a "Beta, expert guidance" template, and scenario-labs' 169 share one body skeleton with a runtime loader line.
- **Duplicates of leaderboard bodies.** 13 rows (0.8% of live). 12 are belt/inference.sh mirrors ([halt-catch-fire/superpowers](https://github.com/halt-catch-fire/superpowers), [whytryharder/superpowers](https://github.com/whytryharder/superpowers); gpt-image, happyhorse, p-image, p-video, p-video-avatar, seedance), and 1 is qodex-ai spreadsheet-processor equal to a claude-office-skills xlsx body. Method: SHA-1 prefix match of my body hash against the `body_hash` column of the six `pages_*.tsv` files (the 10-character ones; a few slices store 12 or other lengths and so may under-match). Same-name-plus-same-source matches cannot exist by construction. Exact duplicates within the bucket: 1. The belt mirror family, which was 119 rows at ranks 101–1000 and 130 at ranks 8001–9907, is almost gone here.
- **Categories (non-stub live rows, this bucket versus leaderboard ranks 1001–9907).** Instruction-only 39.7% vs 38.6%; coding-workflow 35.7% vs 23.4%; api-client plus cli-wrapper plus infra-cloud 16.9% vs 28.3%; browser 3.1% vs 1.8%; doc-generation 3.5% vs 2.8%. Services any 22.0% vs 39.2%; network any 19.1% vs 33.3%; via mcp 8.1% vs 4.2%; via cli 8.1% vs 11.1%; via http 5.9% vs 7.6%; run project-code 17.8% vs 13.5%; run scripts 21.2% vs 14.4%; write project 49.8% vs 44.1%; 0.5.0 clean 59.6% vs 52.4%; 0.6.0 clean 85.1% vs 86.0%.
- **Labelling error, measured.** I read 86 rows (stratified by category, plus extra refused-need and `n` rows) to find systematic errors and fix them, then 53 fresh stratified rows as a hold-out, before the rule fixes. Hold-out result: about 54 wrong cells out of about 740 judged (about 7%, a bit above `all_p05`'s 5%), 30 of 53 rows with at least one wrong cell, and 4 of 53 with a wrong 0.6.0 verdict. Worst columns were services and `service_via` (about 14 errors: vendor CLIs such as `sf` and `bd`, MCP-only services, false "openai"), network (7; `public` and `suffix` false positives), category and write (8), refused need (5), run (5), then browser and git (4 each). The auto refused-need flags were very noisy: of roughly 40 hooks, bot-evasion, devices, daemon, transcripts and publish hits that I checked line by line, about 25 were false. I then replaced all refused flags by an adjudicated list and corrected about 80 rows. After the fixes I did not re-measure on a third sample, so the residual error is unknown but probably around 5–7% per cell. Label source: 104 hand, 73 family (stubs), the rest auto.

### Inferences
- The bucket is not "dead or delisted junk". It is a sample of newer repos that reached the sitemap but not the all-time ranking, probably because they have few installs yet. That fits the earlier report's own Open Question 9, which asked whether they are the same population as ranks 8001–9907. The answer here: similar in guidance share, but newer, more template-driven, more coding-workflow and less vendor-service.
- Vendor-service demand is understated in this slice because its big vendor-service publishers (Lark, belt, Azure, the rest of the head) sit on the leaderboard. Sitemap-only repos add `sf`, gcloud, Scenario MCP, Circle and Roblox Studio MCP as new vendors, not new grant types.
- The stub share (4.5%) and dead share (6.5%) together are 10% of entries. That supports the earlier report's view that rejection of stubs and dead rows is a registry job.

### Gaps
- No install counts or ranks exist for this bucket, so nothing here is install-weighted. Source-weighted shares are my substitute and are not a demand measure.
- I could not compare ages with the leaderboard, because the earlier report has no age data for it. The 2026-creation share is therefore descriptive only. GitHub `createdAt` can also reflect a repo migration or a mirror.
- Leaderboard dead share recomputed from the TSVs (1.4% for ranks 1001+) disagrees with Table 8 (2.1% to 11.9%). I could not reconcile it (the slices encode dead rows differently), so I quote Table 8.

## Do any needs appear that the revised 0.6.0 does not cover and the earlier report did not list?

### Takeaway
No new grant family is needed. Six findings are new to the report or sharper than it, and four of them need a lint rule or a clarification rather than vocabulary: optional MCP-delivered skills (10% of the bucket), hard-coded install paths (about 4%), `sf`-style multi-org CLI brokering, and skills whose scripts live outside the skill folder.

### Cited Findings
- **MCP-delivered skills as an optional fallback (169 rows, one publisher, 10.5% of live rows).** Every [scenario-labs/skills](https://github.com/scenario-labs/skills) skill says that if a sibling skill is "missing from your available skills, load it with `skill_get` (Scenario MCP) or ask the user to install it". This is runtime-fetched instructions, but optional and delivered by an MCP tool, not by a stub loader like k-skill. The earlier report's refuse line ("instructions not pinned in `files`") would classify all 169 rows as partial. I labelled them `runtime-instructions` and `partial`. The same skills use the Scenario generation MCP with spend (67 rows labelled `scenario`, `read,write,spend`), and 14 use the Roblox Studio MCP as a local app with no vendor account.
- **Hard-coded install paths (62 rows, 3.9%).** Skills read their own scripts at `~/.claude/skills/<self>/...` or `~/.agents/skills/...` (lingzhi227/agent-research-skills 21, daymade 5, secondsky 4); another 12 use `${CLAUDE_PLUGIN_ROOT}` or `$CLAUDE_SKILL_DIR`. Under the contract, the skill folder is not at that path, so such skills break unless the harness maps a `$SKILL_DIR` variable. Not covered by an earlier table row.
- **Scripts outside the skill folder.** [digitalsamba/agent-video-toolkit](https://github.com/digitalsamba/agent-video-toolkit) `youtube-stats` runs `uv run --extra youtube tools/youtube_stats.py` from the repo's top-level `tools/`, not from the skill folder (hand-checked, 1 row; I did not check the repo's other skills). A manifest built from the skill folder alone would omit the script. A lint rule is needed: every path the text runs must lie under `files`.
- **Per-org CLI selection and arbitrary-code subcommands.** [forcedotcom/sf-skills](https://github.com/forcedotcom/sf-skills): 24 of 52 rows pass `--target-org <alias>`, 15 mention `sf org login` or auth, and the skills mix read subcommands (`sf data query`) with write ones (`sf project deploy`, `sf agent create`). The earlier report names Lark as the only shipped vendor read/write profile. `sf` would need a second profile with per-org account selection at consent. I found 0 `sf apex run` mentions, so I could not confirm an arbitrary-code subcommand there. Remote execution (kubectl exec, ssh, gcloud compute ssh) is mentioned in 33 rows, mostly SAP and daymade troubleshooting text.
- **Same CLI attribution env var in a new family.** 39 of 43 live [google/skills](https://github.com/google/skills) rows require `CLOUDSDK_METRICS_REQUEST_ATTRIBUTION` before `gcloud`. That is Table 5 row 11 (`env:`) from the earlier report, here with 43 live rows instead of the 96 reported at leaderboard rank. Most of their text is advisory troubleshooting, so `access: read` is correct. My auto label for these rows had `read,write,spend`, which over-claimed.
- **Skill-carried hooks as frontmatter.** 6 live rows carry `hooks:` in SKILL.md frontmatter ([astronomer/agents](https://github.com/astronomer/agents) authoring-dags and migrating-airflow-2-to-3, plus 4 zxkane/aws skills). The refuse list already has hooks. The detail is that they are frontmatter in the skill itself, not instructions to install hooks, so a harness could simply ignore the `hooks:` key and run the skill without them.
- **Other needs seen, all already in the report.** Local-app MCP (Roblox Studio 14, Blockbench 1), user-supplied tenant host (Gerrit 1; the placeholder form already exists), trading (dhanhq: places orders, refused), Circle agent wallet (payments in USDC, 4 rows, refused), self-update skills (ctx-upgrade, geo-update), skill-installers (belt 12, gangtise-copilot, ima-copilot), `npx -y`/`@latest`/`uvx` unpinned runtime packages (99 rows, 6.2%, 42 of them syncfusion), `curl | sh` installs (16 rows, 1.0%), credential-file reads such as `~/.aws`, `.env`, `~/.ssh` as text (176 rows by grep, mostly warnings or setup text; only 12 rows read user-home content).
- **Cleanup skills that act outside the project.** [daymade/macos-cleaner](https://github.com/daymade/claude-code-skills) deletes user-level caches and Docker/OrbStack data after approval. It needs write access to home and Library paths, which the 0.6.0 diff does not discuss, and scores `partial` at best. One row; I flag it as a pattern for system-maintenance skills.

### Inferences
- The one expanding need is publisher-level: an optional MCP skill-loading fallback. If the contract keeps "refuse runtime-fetched instructions" literally, 10% of this bucket (and every future Scenario-style skill) becomes partial or refused. The line should say "mandatory" or let skills declare siblings in `skills:` so the fallback is dead code.
- `$SKILL_DIR` substitution and "every run path is in `files`" are cheap lint rules that would fix about 4% of rows with no vocabulary change.
- `sf` and `gcloud` both argue for subcommand-level read/write profiles beyond Lark's, because 95 rows (6% of the bucket) sit in those two families.

### Gaps
- Counts for hard-coded paths, unpinned `npx`, and `curl | sh` are grep upper bounds over all `.md` files in each skill folder, with unmeasured precision (tutorial examples are included).
- I could not verify that every google/skills row requires the attribution variable at run time; 39 rows mention it, and 51 entries exist.

## What share is dead, duplicate, or template, and how reliable is the tagging?

### Takeaway
Of 1,718 entries, 6.5% are dead, 4.2% are redirect stubs, 0.8% duplicate a leaderboard skill, and about three quarters sit in template or publisher families. Real live skills number 1,533, and 104 rows are hand-labelled.

### Cited Findings
- Dead 112 (6.5%): 91 skill missing from a live repo, 21 whole repo not found (7 repos). Stubs 73 (4.2% of entries; 4.5% of live). Live real skills 1,533 (89.2% of entries). Exact duplicates of a leaderboard body: 13 (0.8% of live). Exact duplicates inside the bucket: 1.
- Template or publisher families: 86 repos with 3 or more rows hold 1,361 of 1,718 entries (79%). The five largest (scenario-labs, kostja94, nexscope-ai, social-media-skills, syncfusion) hold 559 entries (33%).
- Distinct families (a repo of 3 or more rows counts once, every other row counts once): 257 among real live rows. Source-weighted shares are therefore the demand figure to use.
- The TSV's `family` column uses `dead:repo`, `dead:skill`, `stub:redirect`, `stub:index`, `repo:<owner/repo>`, or the skill name for singletons.

### Inferences
- A registry that rejects stubs and dead rows and groups by `source.repo` would drop 185 entries (112 dead plus 73 stubs, 10.8%) and reduce the 1,606 live rows to 257 families. The earlier report's rule (per-family counts as the demand measure) holds here.

### Gaps
- The sitemap itself may be capped (the earlier report notes two sitemaps of exactly 10,000 entries each), so this bucket is a sample of the unranked set, not the whole.
- "Dead" depends on my folder matching (skill `name:` or folder name equals `skillId`). Some skills that moved to a different `name:` may be misclassed as dead; I did not check history.
