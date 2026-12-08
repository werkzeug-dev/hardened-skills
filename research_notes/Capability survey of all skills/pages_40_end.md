# Capability needs of skills.sh "All Time" ranks 8001–9907 (pages 40–49), tested against the proposed 0.6.0 vocabulary

Data: [pages_40_end.tsv](pages_40_end.tsv), 1,907 rows, 27 columns as specified. Counts below are keyword-classifier counts (about 12–15% cell error, see the last question), not hand counts, except where marked. "Rows" = leaderboard rows; "distinct" = distinct SKILL.md bodies among the 1,813 rows I could read (1,734 distinct bodies). Percentages are of the 1,813 readable rows unless stated. "Distinct %" uses 1,734.

## What is on the leaderboard, and does skills.sh expose more than it?

### Takeaway
The all-time list has 9,907 entries over 50 pages (page 49 holds 107). My slice, ranks 8001–9907, is 1,907 rows from 440 sources, with 4.11M installs in total (2,747 at rank 8001, 7 at rank 9907). skills.sh exposes far more than this list: its sitemap names 20,000 skill URLs, and 10,308 of them are not on the all-time list.

### Cited Findings
- `total: 9907`, `hasMore: false` on page 49 with 107 entries; pages 40–48 have 200 each. Fetched from [skills.sh all-time page 40](https://skills.sh/api/skills/all-time/40) through [page 49](https://skills.sh/api/skills/all-time/49). The API is rate limited to 30 requests a minute and the error message points to an authenticated `/api/v1/` ([page 44 error text during a burst](https://skills.sh/api/skills/all-time/44)). [/api/v1/skills](https://skills.sh/api/v1/skills) answers `authentication_required` and asks for a Vercel OIDC token.
- The slice has 440 distinct sources; 241 of them contribute one skill. The 12 largest hold 571 rows: k-dense-ai/scientific-agent-skills 126, mengto/skills 106, owl-listener/designer-skills 53, anthropics/knowledge-work-plugins 41, openmontageinc/openmontage 40, forcedotcom/sf-skills 39, runcomfy-com/skills 30, doany-ai/skills 29, google-deepmind/science-skills 28, arnabbagxd/brand-building-skills 27, inference-sh/skills 26, skills-101/superpowers 26. Own tally of the API pages.
- 47 rows have a non-GitHub source (skills.torob.dev 19, skills.sh 8, senclaw-cdn.italent.cn 6, uizze.com 4, and 10 single sources). These use `.well-known` skill endpoints; I fetched 6 and the other 41 were unreachable (torob.dev does not resolve from here).
- Other endpoints: [trending page 0](https://skills.sh/api/skills/trending/0) reports `total: 9983`; [hot page 0](https://skills.sh/api/skills/hot/0) reports `total: 7399`. The [sitemap index](https://skills.sh/sitemap.xml) lists `sitemap-skills-1.xml` and `sitemap-skills-2.xml`, each with exactly 10,000 skill URLs (`sitemap-skills-3.xml` returns 404), plus a [misc sitemap](https://www.skills.sh/sitemap-misc.xml) and an [owners sitemap](https://www.skills.sh/sitemap-owners.xml) with 18,139 `<loc>` entries. Of the 20,000 sitemap skill URLs, 9,692 are on the all-time list and 10,308 are not; 215 all-time entries are not in the sitemap.
- The search API returns more: [`/api/search?q=skill&limit=100`](https://skills.sh/api/search?q=skill&limit=100) returned 100 results with `searchType: fuzzy` (Algolia). It needs a query of at least 2 characters, so it cannot enumerate.
- The [robots.txt](https://skills.sh/robots.txt) disallows `/api/` for crawlers. I used the API because the assignment named it; I made about 70 requests in total, with backoff.

### Inferences
- The population is at least about 20,000 skills (the sitemap looks capped at 20,000, so it may be larger). The all-time list is the installed subset of that, about half. To fetch the rest: enumerate the two sitemap files, split each URL into `source/skillId`, then fetch the skill from its source. I did not survey them.
- Leaderboard installs are cumulative, and the first survey found 8.9–16% of upstream-deleted skills still ranked. Here 126 rows (6.6%) were recovered only from git history and 94 (4.9%) could not be read at all.

### Gaps
- I could not tell whether the sitemap cap is 20,000 or the real total. The 215 all-time entries missing from the sitemap suggest the sitemap is also not a superset.
- Install counts for the unlisted skills are unknown. Trending and hot expose installs for part of them only.

## How many rows and distinct bodies need each grant?

### Takeaway
In this tail, a quarter of skills are instruction-only, two thirds read or write the project, and about a third hold a vendor account. Heavy-risk grants are rare: `git: push` 0.6%, `forge: write` 0.9%, `browser: session` 1.5%, `run: agents` 1.3%. The classifier flags 38.9% of rows with a service, which is probably 5–10 points too high (see the last question).

### Cited Findings
Counts are rows (of 1,813) and distinct bodies (of 1,734). Full per-row values are in the TSV.

| Grant | Rows | Distinct | Notes |
|---|---|---|---|
| `read: $WORK_DIR/$REPO` project | 1,268 (69.9%) | 1,225 (70.6%) | Includes every coding-guidance skill, which the classifier now treats as reading and writing the project |
| `read: $USER_HOME/...` | 277 (15.3%) | 239 (13.8%) | 92 rows read credential-like paths (`~/.env`, `.aws`, tokens) |
| `write` project | 1,195 (65.9%) | 1,157 (66.7%) | |
| `write: $SKILL_STATE` | 34 (1.9%) | 34 | Caches, local config |
| `$OUTPUT_DIR` | 410 (22.6%) | 371 (21.4%) | First survey: 19% |
| `git: read / local / push` | 64 / 115 / 11 | 64 / 115 / 11 | 3.5% / 6.3% / 0.6% |
| `run: project-code` | 289 (15.9%) | 289 (16.7%) | First survey: 24% |
| `run: install` | 328 (18.1%) | 328 (18.9%) | Project dependencies only |
| `run: scripts` | 352 (19.4%) | 352 (20.3%) | All bundled scripts are under `scripts/` or beside SKILL.md |
| `run: agents` | 24 (1.3%) | 24 (1.4%) | External agent CLIs (`claude -p`, `codex exec`, ...) |
| `tools` (named bins) | 493 (27.2%) | 448 (25.8%) | Top: belt 93, jq 87, docker 53, ffmpeg 43, sf 33, gcloud 21, aws 21, rg 20 |
| `network: hosts` | 549 (30.3%) | 501 (28.9%) | |
| `network: *.domain` or user-supplied host | 109 (6.0%) | 91 (5.2%) | 100 of 109 are placeholder hosts (`https://<your-instance>`), not real tenant suffixes |
| `network: public` | 155 (8.5%) | 148 (8.5%) | First survey: 8% |
| `network: localhost` | 75 (4.1%) | 75 (4.3%) | |
| `provider: search` / `generate` | 121 / 50 | 106 / 42 | 6.7% / 2.8% |
| `browser: isolated` / `session` | 130 / 28 | 121 / 28 | 7.2% / 1.5% |
| `services` (any) | 705 (38.9%) | 635 (36.6%) | 418 distinct service ids. First survey: 45% |
| ... `write` / `spend` | 351 / 192 | 308 / 175 | 19.4% / 10.6% of rows. First survey: 28% / 19% |
| ... `via: mcp / cli / http` | 215 / 266 / 275 | 215 / 223 / 248 | |
| `forge` read / write / third-party | 19 / 16 / 5 | same | 1.0% / 0.9% / 0.3% |
| `activation: session` | 20 (1.1%) | 20 | Keyword hits on "every response"-style phrases; not hand-verified |

- Category split (rows): api-client 509, coding-workflow 502, instruction-only 398, cli-wrapper 226, infra-cloud 68, browser 48, doc-generation 37, agent-config 14, other 7 (live rows only), behaviour 4. Another 94 rows were unreadable.
- Service access combinations among 705 service rows: read only 291, write without spend 221, write and spend 130, spend without write 62. Write and spend are independent, which matches the first survey's reason for keeping them as separate flags.
- Services concentrate in vendor families: belt/inference.sh 93 rows, RunComfy 57, Salesforce 32+, Zoom 17, huggingface 12, azure 11, elevenlabs 11.

### Inferences
- The tail has fewer vendor-account skills than ranks 101–1000 (37% vs 45% of distinct) and far fewer paid ones (10% vs 19%), and more pure coding guidance. This is consistent with the first survey's note that the tail moves toward coding guidance ([first survey, line 97](../../reports/Skill%20capability%20vocabulary%20survey.md)).
- `run: scripts` is the single most-needed new grant: about 1 in 5 skills ships a script and 0.5.0 has no way to say so other than `run: project-code`.
- `tools` at 26% of distinct bodies is a real need, but a third of it is jq/docker/ffmpeg style generic helpers rather than vendor CLIs.

### Gaps
- Install-weighted counts are in the TSV (`installs`) but not summarised; the slice is only 4.1M installs, so it carries about nothing weight-wise against ranks 1–1000.
- `read` and `write` are the noisiest columns: they depend on judging whether a guidance skill edits project files. Hand reads put this at 15–25% error.

## What share fits 0.5.0 versus the proposed 0.6.0?

### Takeaway
0.5.0 fits 49% of distinct skills as written (47% of rows), 16% partly, 35% not at all. The proposed 0.6.0 raises "fits" to 85% of distinct skills (83% of rows), with 9% partial and 6% not expressible. The 6% is almost all things the proposal chose to refuse.

### Cited Findings
- Rows (1,813): 0.5.0 y 854 (47.1%), partial 282 (15.6%), n 677 (37.3%). 0.6.0 y 1,510 (83.3%), partial 199 (11.0%), n 104 (5.7%).
- Distinct bodies (1,734): 0.5.0 y 853 (49.2%), partial 281 (16.2%), n 600 (34.6%). 0.6.0 y 1,473 (84.9%), partial 157 (9.1%), n 104 (6.0%).
- First survey, ranks 101–1000: 34% of distinct skills fit 0.5.0 ([survey line 3](../../reports/Skill%20capability%20vocabulary%20survey.md)); 776–1000 was 45%. This slice (49%) continues that trend.
- Why 0.5.0 fails (rows can have several reasons): bundled scripts 352, vendor account through an HTTP API 275, vendor CLI 266, credential-looking home reads 246, browser 158, tenant or user-supplied host 109, refused need 104, local servers 75, provider generation 50. Rules in `finalize.py`: services via `cli` or `http` count as `n` because 0.5.0 forbids credentials in the run; scripts count as `partial`.
- By category, 0.6.0 fit (y/partial/n): instruction-only 395/1/2 of 398; coding-workflow 470/17/15 of 502; api-client 354/113/42 of 509; cli-wrapper 167/43/16 of 226; infra-cloud 41/17/10 of 68; browser 40/3/5 of 48; agent-config 0/0/14.
- 657 rows fit 0.6.0 but not 0.5.0; 853 fit both. Instruction-only rows are 95% fits-in-0.5.0 already (379 of 398), so the gain is entirely in the service, script and browser skills.

### Inferences
- The proposal's gain comes from three additions: `services` via cli/http (roughly 500 rows, 28%), `run: scripts` (352) and `browser` (158). Without `services` brokering the 0.6.0 headline would stay near 60%.
- 0.6.0 "partial" is driven by three things: 93 rows with a user-supplied or placeholder host, 86 rows reading credential-like files in home, and 49 using docker or device tooling.

### Gaps
- Fits labels are derived by rule from the other columns, not read per skill. They inherit every upstream error.

## Which needs are uncovered by 0.6.0, how often, and which are new?

### Takeaway
Two needs are new and uncovered at a size worth deciding: user-supplied hosts (about 5%) and direct credential-file reads (about 5%). Refused needs total at most 104 rows (6%) by the classifier; hand spot checks suggest roughly a third to a half of those flags are real.

### Cited Findings
- **User-supplied or self-hosted hosts (new in emphasis).** 109 rows (6.0%) have `network: suffix`; 100 of those use placeholder hosts such as `https://<instance>` or `your-...` and only 35 show a `*.domain` pattern; a handful name real tenant suffixes (vercel.app 3, salesforce 2, supabase.co, cloudfront.net, amazonaws.com 1 each). The proposal's `*.domain` rule refuses suffixes on the Public Suffix List (vercel.app, amazonaws.com, workers.dev), so those would also fail. Examples: Auth0 tenants, Salesforce instances, self-hosted Mem0.
- **Credential file reads (not new, larger).** 92 rows read `~/.env`, `~/.aws`, `~/.npmrc` or token paths. Example: the google-deepmind/science-skills database skills (28 rows, e.g. dbsnp-database, rank 8279) tell the agent to keep an `NCBI_API_KEY` in `~/.env`. 0.5.0 and 0.6.0 both forbid `.env*`. That key is marked optional (it only raises a rate limit), so the real need is "optional API key to raise a rate limit", which `services.credentials` does not model for unauthenticated public APIs.
- **Refused needs (classifier flags, rows):** agent-config 41, hooks 16, daemon 15, publish 13, transcripts 10, money-transfer 10, self-install 9, bundled-mcp 7, bot-evasion 4. Total 104 rows flagged (5.7%). Spot checks of 6 flagged rows per type after tightening the patterns found these precisions: agent-config 3 of 6, hooks 3 of 6, daemon 1 of 6, money-transfer 2 of 6 and publish 2 of 6. So about 5–8 hooks, 3 daemon, 4 money and 4 publish skills are real.
- **Self-install is mostly a mention, not an action.** 274 skills contain `npx skills add`; only 9 pass a test that the agent is told to run it (the rest are related-skill lists or human-facing install lines; they carry a `skill-install-mentioned` note in some rows). Before that test the classifier flagged 157–180 rows, almost all from inference-sh, RunComfy, doany-ai and skills-101 mirror packs. The first survey counted about 74 such rows in 551–775 ([survey, Seven refusals table](../../reports/Skill%20capability%20vocabulary%20survey.md)).
- **Keyword-only candidates for new needs (precision from 6-row spot checks):** docker 45 rows (about 4 of 6 real, so about 30), device or emulator tooling (adb, simctl, boards) 20 rows (about 2 of 6), SSH 17 (about 1 of 6), desktop automation (osascript, xdotool, pbcopy) 31 (about 1 of 6), system administration (`sudo`, `/etc`) 92 (about 1 of 6), messaging stacks (SMTP, Twilio, Slack API) 121 (about 1 of 6), database connections 55 (not checked). Only docker and device tooling are marked `partial` in the TSV.
- **Not found at material size:** bot evasion is 4 flags and two of those are anti-bot scraping tutorials (scrapy); no skill in the slice asks the agent to defeat a captcha.
- **New compared with the first survey's refusal list:** (1) "humanize" writing skills that rewrite text to look less machine-written (for example `humanize-academic-writing`, rank 8714). They are not bot evasion, but a policy-sensitive need, and the 0.6.0 text has no home for it; (2) optional API keys for public APIs; (3) MCP servers that run on the user's machine for an app (Blender, a local Messages.app CLI) with no vendor account at all, which `services` models badly because there is no credential or account.

### Inferences
- `network` needs a user-supplied host form (for example a `$USER_HOST` placeholder resolved at consent) in addition to `*.domain`; otherwise about 5% of skills stay `partial`.
- The refusal list holds up: no refused need exceeds 2.4% in this slice and no common need outside the list appeared. The first survey's top refusals (hooks, agent-config, self-install) are smaller here, which fits a tail of guidance skills rather than plugin packs.
- Local-app services (Blender, iMessage) form a small group that is neither network nor vendor-account. A `services` entry with `via: mcp` and no credentials may suffice, but the document should say so.

### Gaps
- I did not re-verify `bundled-mcp`, `transcripts` and `self-install` flags by reading evidence after tightening them.
- "New" is judged against the first survey's report text only, not its per-row TSVs.

## Which proposed grants or values are never used?

### Takeaway
None is unused, but several are near zero: `forge` third-party (5 rows, 0.3%), `git: push` (11, 0.6%), `activation: session` (20, unverified), `browser: session` (28), `run: agents` (24).

### Cited Findings
- Counts per grant are in the first table. Lowest: forge third-party 5, `git: push` 11, `forge` write 16, `forge` read 19, `activation: session` 20, `run: agents` 24, `browser: session` 28.
- `forge` read 19 + write 16 + third-party 5 = 40 rows (2.2%) against `services` at 38.9%. Forge is a tiny service among many, as the proposal already sets it up (a predefined service id).
- `provider: generate` is 50 rows (2.8%), but it fires on phrases such as "image generation tool". Most image and video generators here go through a vendor service (RunComfy, inference.sh), not the model provider, so the real `generate` need is smaller. Among my hand reads, the only `provider: generate` row that looked right was 8636 (an art-direction skill built on the harness's image generation); another hit, 8639 `provider: search`, was a false positive.
- `activation: session` fired on 20 rows; hand reads of 2 were false positives (21st-design-sync, init-claude), so I treat it as unverified.

### Inferences
- Keep all values for now; none can be dropped on this slice alone. `activation: session` and `provider: generate` need a hand check before they drive design.
- Both `write` and `spend` flags are needed independently (see the services row above).

### Gaps
- The first survey covered where `activation: session` comes from (always-on skills); I did not read enough always-on skills to measure it here.

## How much of the slice is mirrors, templates or dead, and how does the tail differ?

### Takeaway
About 6.6% of rows are mirrors or exact duplicates (130 rows in 51 families), 34% fall in same-publisher template families, and 5.2% are unreadable. Deduplicating by body gives 1,734 distinct readable bodies. The tail is mostly design-system advice, scientific libraries and per-publisher packs rather than vendor products.

### Cited Findings
- Exact mirrors: 128 rows in 50 cross-source families, plus 2 duplicates inside one source. The largest groups: runcomfy-com/skills 28 rows, doany-ai/skills 28, skills-101/superpowers 20, halt-catch-fire/superpowers 20, halt-catch-fire/mutiny 20 (the last three share the belt/inference.sh bodies seen in the first survey), genmedia-labs/skills 5.
- Template families (same source, at least 3 rows, same category, tools, services, network, run and access): 81 families covering 624 rows (34%). Largest: mengto/skills coding-workflow 70, owl-listener/designer-skills instruction-only 42, k-dense-ai scientific API wrappers 35, arnabbagxd brand-building 25, inference-sh 21, google-deepmind science-skills 19. Two skills in the same template family still differ in body.
- Dead rows: 94 of 1,907 (4.9%): 80 not found (41 non-GitHub hosts I could not reach, and 39 GitHub skills deleted with no recoverable history) and 14 from repositories that no longer clone. A further 126 rows (6.6%) were removed from the default branch but I recovered the last version from git history; those rows are in the TSV with their recovered text. Dead rows total 222,643 installs (5.4% of the slice).
- The first survey measured 8.9–16% of each slice as skills deleted upstream; this slice has 11.5% either dead or recovered-from-history, which is the same order.
- Compared with ranks 101–1000 (per distinct skill): vendor account 37% vs 45%; writes to it 18% vs 28%; spends 10% vs 19%; output directory 21% vs 19%; project code 17% vs 24%; `network: public` 8.5% vs 8%; browser 8.6% vs 9%; `git: push` 0.6% vs 1%; `forge` write 0.9% vs 4%; instruction-only 23% vs 29%; fits 0.5.0 49% vs 34%. All first-survey figures are from [the first survey, Table 1](../../reports/Skill%20capability%20vocabulary%20survey.md).

### Inferences
- The tail is less vendor-heavy and less outward-facing than ranks 101–1000; the main risks are scripts (20%) and credentials in home files, not spend or push.
- The belt/inference.sh family is still the biggest single mirror family. Weighting by distinct body removes it as the main driver, which the first survey already did for ranks 101–1000.

### Gaps
- Template-family rows were not hand-verified for identical capability; families are defined by matching classifier output, which can group skills that differ in one hand-read column.

## How reliable are the labels?

### Takeaway
Cell error is 12–15% across four hand-read rounds (104 skill reads, about 98 distinct skills), lower than the 15–22% of the earlier scanners but not low. The weakest cells are `services`, `category`, `read`/`write` and `network`. Only 31 rows in the TSV carry hand-corrected values (`label_source: hand`); the rest are `auto`, with a family label for exact mirrors of a hand-read row.

### Cited Findings
- Method: sparse partial clones of 440 GitHub repositories (`git clone --depth 1 --filter=blob:none --no-checkout`, then sparse checkout of the skill folders; text files under 200 KB, at most 150 per skill), each clone deleted right after extraction. Removed skills came from a full-history blobless clone of the same repository. The text corpus is 134 MB; free space on `/private/tmp` stayed above 30 GB. Nothing from a skill was run; scripts ran with `python3 -I` outside the corpus. Scripts and corpus: `/private/tmp/claude-501/s/638271843482/scratchpad/all_p40/` (`classify_new.py`, `finalize.py`, `hand.json`, `corpus/`).
- Round 1 (26 skills, 14 compared columns): 52 wrong cells of 364 = 14.3%. Round 2 (30 skills, 16 columns): 72 of 480 = 15.0%. Round 3 (24 skills): 48 of 384 = 12.5%. Round 4 (24 skills, a fresh seeded draw after round-3 fixes): 47 of 384 = 12.2%. Samples were seeded and stratified by category (seeds 20261208, 77, 2026, 31337). Fixes between rounds: money-transfer, hooks, daemon, bot-evasion and self-install patterns tightened; library guides no longer get services from example env vars; browser needs real tooling, not "headless"; coding-guidance skills read and write the project; owner-derived service ids for vendor CLIs and MCP tools.
- The last patch after round 4 (design words in the coding test, `persona` word boundary, `hooks.json` content check, service stop words) was not re-measured. The post-fix `finalize.py` also drops ambiguous bins (`say`, `op`) and non-service ids (arxiv, k-dense, skills, claude, json) that hand reads found wrong.
- Main residual errors seen in round 4: library or SDK setup guides labelled as service clients (Sentry SDK, Auth0), public-API skills given a service id, MCP-tool skills without a named service (Layer, Reelary), and skills describing a CLI the bin list does not know.

### Inferences
- Treat counts as ±3 points at the aggregate level (error mostly spreads over many columns, but `services` runs 5–10 points too high). Rare-need flags (refused, docker, ssh) are upper bounds; the spot-checked precision is 1/6 to 4/6.

### Gaps
- No inter-rater check: one reader labelled all samples.
- Round 1 and 2 hand reads were not kept as per-row values (only error counts), so they do not appear as `hand` rows in the TSV.
- The 41 unreachable non-GitHub rows and 53 removed or non-cloneable GitHub rows have no capability labels (`fits` set to `n`, `category: other`, gap note `UNAVAILABLE`).
