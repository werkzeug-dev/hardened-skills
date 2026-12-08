# Capability needs of the skills.sh skills that are off the all-time leaderboard: bucket_2 (1,718 sitemap entries)

Scope: `/private/tmp/claude-501/s/638271843482/scratchpad/sitemap/bucket_2.txt` (1,718 `owner/repo/skillId` lines, 261 repos). Per-skill labels: [sitemap_b2.tsv](sitemap_b2.tsv). Scripts and corpus: `/private/tmp/claude-501/s/638271843482/scratchpad/sm_b2/` (adapted from `all_p05/`: fetch.py, scan.py, classify2.py, plus hand.py, final.py, stats2.py). Method: `git clone --depth 1 --filter=blob:none --no-checkout` plus sparse checkout of the matched skill folders, each clone deleted after text extraction (peak footprint 102 MB, free disk stayed at 32 GB); static scan only, nothing executed or installed; Python run with `-I`.

Vocabulary tested: draft [contract 0.5.0 README](../../contract/0.5.0/README.md) and the "Revised vocabulary, as a diff" in [Capability survey of all skills](../../reports/Capability%20survey%20of%20all%20skills.md). The report is dated Dec 2026. I did not fetch any skills.sh page (no `skills.sh` page was needed to match skills), so all upstream facts below are from the repos' own HEAD as cloned on 2026-12-08/09.

Method notes that bound every number below:
- Matching: folder name, then frontmatter `name:`, then case-insensitive. 1,515 of 1,718 entries matched; 34 of those had no readable SKILL.md, giving 1,481 live rows.
- The fit columns are derived from the other columns by fixed rules (as in the 6601-8000 and 8001-9907 slices), not hand-judged per row.
- 150 rows are hand-read: a stratified seeded sample of 65 (seed 20261209), a hold-out of 53 (seed 20261210) and a second hold-out of 32 (seed 20261211). Hand-read rows were corrected in place. About 331 further rows are labelled `family` (a family-level rule or hand-checked group was applied), and 1,237 are `auto`.
- Leaderboard comparison: the earlier report's Tables 2, 4, 7 and 8. Where cells are defined differently the comparison is flagged.

## How many rows and bodies need each grant, and what share fits 0.5.0 versus the revised 0.6.0?

### Takeaway
Of 1,481 live rows, 65.6% fit 0.5.0 cleanly and 95.9% fit the revised 0.6.0 cleanly (strict, with no CLI brokering: 91.8%); the 0.6.0 figure is flattered because refused-need flags here were hand-verified, whereas the leaderboard's 87% carried regex false positives. All 1,481 bodies are distinct, so row counts equal body counts. Weighted by repo family (204 live repos, each counted once) the clean shares are 44.7% on 0.5.0 and 94.4% on 0.6.0, which is the better summary because three template repos dominate the row counts.

### Cited Findings
- Population: 1,718 entries, 261 repos; 1,481 live (86.2%), 237 dead (13.8%). Distinct exact bodies: 1,481. No two live bodies in the bucket share their first 1,500 normalised characters — [sitemap_b2.tsv](sitemap_b2.tsv)
- Fit, rows (= distinct bodies): 0.5.0 clean 971 (65.6%), partial 213 (14.4%), n 297 (20.1%). Revised 0.6.0 clean 1,420 (95.9%), partial 47 (3.2%), n 14 (0.9%) — [sitemap_b2.tsv](sitemap_b2.tsv)
- Strict 0.6.0 (a clean row counts as uncovered if its only service route is a vendor CLI): 1,359 rows, 91.8%. Leaderboard 1001-9907 was 77.7% strict, 86.7% clean, 52.5% on 0.5.0 — [Table 4](../../reports/Capability%20survey%20of%20all%20skills.md)
- Weighting by repo family (each of the 204 live repos counts once): 0.5.0 clean 44.7%, 0.6.0 clean 94.4%. Excluding the six largest repos (556 live rows): 56.6% and 94.3% — [sitemap_b2.tsv](sitemap_b2.tsv)
- The six largest repos are 37.5% of live rows: [mindrally/skills](https://github.com/mindrally/skills) 226 ("You are an expert in X" coding rules; 94% clean on 0.5.0), [aaron-he-zhu/aaron-marketing-skills](https://github.com/aaron-he-zhu/aaron-marketing-skills) 117 (99%), [arjun988/blender-skills](https://github.com/arjun988/blender-skills) 93 (57%: 40 drive Blender over MCP), [reason-machines/data-skills](https://github.com/reason-machines/data-skills) 58 (62%), [jezweb/claude-skills](https://github.com/jezweb/claude-skills) 52 (38%), [refoundai/lenny-skills](https://github.com/refoundai/lenny-skills) 10 live (100%).
- Grant demand, live rows (n=1,481) and number of live repos (of 204) needing it:

| Grant | Rows | Share | Repos | Repo share |
|---|---|---|---|---|
| read project | 939 | 63.4% | 179 | 87.7% |
| write project | 833 | 56.2% | 156 | 76.5% |
| write output only | 36 | 2.4% | 28 | 13.7% |
| `$OUTPUT_DIR` (output_dir y) | 76 | 5.1% | 40 | 19.6% |
| git read / local / push | 71 / 88 / 42 | 4.8 / 5.9 / 2.8% | 27 / 25 / 19 | 13 / 12 / 9% |
| run project-code | 130 | 8.8% | 37 | 18.1% |
| run install | 220 | 14.9% | 79 | 38.7% |
| run scripts | 151 | 10.2% | 71 | 34.8% |
| run agents | 9 | 0.6% | 9 | 4.4% |
| tools (bins, scanner list) | 150 | 10.1% | 59 | 28.9% |
| network hosts / suffix | 98 / 13 | 6.6 / 0.9% | 44 / 11 | 22 / 5% |
| network public | 151 | 10.2% | 37 | 18.1% |
| network localhost | 67 | 4.5% | 24 | 11.8% |
| browser isolated / session | 43 / 4 | 2.9 / 0.3% | 22 (any) | 10.8% |
| services (any) | 245 | 16.5% | 75 | 36.8% |
| ... via mcp / cli / http | 91 / 74 / 80 | 6.1 / 5.0 / 5.4% | 23 / 33 / 38 | |
| ... of which local app, no account (Blender, Basic Memory, code-graph tools, Godot, dbhub) | 70 | 4.7% | 7 | |
| ... access write / spend | 221 / 62 | 14.9 / 4.2% | 68 / 27 | |
| forge read / write / third-party | 12 / 22 / 0 | 0.8 / 1.5 / 0% | 15 (any) | |
| activation: session | 1 | 0.1% | 1 | |
| any refused need (hand-verified) | 61 | 4.1% | 21 | 10.3% |

- 0.5.0 gap reasons among live rows (a row can have several): global-install 157, scripts 142, tools-as-commands 132, service-via-http 80, service-via-cli 74, localhost 67, refused 61, mcp-only service 50 (41 of them local apps with no account), browser 47, suffix host 13 — [sitemap_b2.tsv](sitemap_b2.tsv). "Global-install" is the classifier's `npx -y`/`brew install`/`-g` rule inherited from `all_p05`; it is the single largest 0.5.0 failure and I did not re-verify it by hand beyond the sample.
- Refused needs after hand verification (rows): self-install 26 (17 are one publisher, [plugin87/ux-ui-agent-skills](https://github.com/plugin87/ux-ui-agent-skills)), agent-config 15, bundled-mcp 10, transcripts 9, docker 6, hooks 4, publish 2, bot-evasion 2, devices 1, daemon 1. Raw regex flags were about 3x higher: of 101 flagged (type, repo) pairs I read, roughly 60% were false (README or `references/` paths, `~/.claude/skills` path mentions, "Standalone installs" matching `install`) — [flagged_ev.txt](/private/tmp/claude-501/s/638271843482/scratchpad/sm_b2/flagged_ev.txt)
- 0.6.0 `n` rows (14): android-adb (physical devices), nemoclaw-setup (daemon plus docker), two data-skills Docker pipelines, project-health (rewrites CLAUDE.md and settings), two AGENTS.md writers (intent-layer, om-create-agents-md), graphify, codegraph, vault-skill-factory, two camp-1 course steps, puppeteer stealth, archive-is (paywall bypass).

### Inferences
- The grant set is not the problem for this population: 0.6.0 clean is higher than anything seen on the board, and the residue is the same refused-need list. Of the 47 partial and 14 n rows, 17 are one publisher's thin front for an npm kit.
- Do not compare 95.9% with the leaderboard's 86.7% directly. The leaderboard slices counted regex-flagged refused needs as partial; this slice cleared about 60% of those flags by hand. Applying the same precision to the board's 9.4% any-refused rate would put it near 5%, close to the 4.1% here. The remaining gap is composition (more instruction-only and coding-guideline rows, fewer vendor CLIs).
- Per-row counts overweight three template repos. By repo, 0.5.0 clean is only 44.7%, because small repos are mostly services, scripts and tools.

### Gaps
- Services and category cells are the weakest (see error rates below); the fit columns inherit that. Tool counts are scanner-defined and not comparable with the board's 26% (Table 3).
- Only 10 of 261 repos had a prior clone; the rest were fetched fresh. The 8 cloned-fail repos carry 8 rows.

## How do these off-leaderboard skills differ from the leaderboard (age, quality, dead, duplicate, categories)?

### Takeaway
They are mostly young, live, original and template-heavy, not abandoned: median repo last commit 20 days before 2026-12-09, 13.8% of entries dead, 3.1% duplicates of leaderboard bodies, and 90% of rows from repos with three or more bucket rows. The category mix is more instruction-only and coding-guideline than the board, with fewer vendor-account and CLI-brokered skills.

### Cited Findings
- Age: 196 of the 204 live repos have a last-commit date; median 20 days; 112 repos committed within 30 days, 25 in the last 180 days or earlier, only 4 older than 365 days. Row-weighted median 26 days, 0.4% of rows in repos older than a year. The 10 repos that came from existing clones have no date — `meta.json` in the scratch dir
- Dead: 237 of 1,718 (13.8%), versus 2.1-11.9% per band on the leaderboard ([Table 8](../../reports/Capability%20survey%20of%20all%20skills.md)). Only 8 rows are repo-gone or private (7 repos, e.g. `gitlab-org/ai`, `cygnusfear/agent-skills`). The other 229 are ids absent at repo HEAD: [refoundai/lenny-skills](https://github.com/refoundai/lenny-skills) 63 of 73 (repo has 76 skills; only 10 sitemap ids still match, the rest were renamed), [boshu2/agentops](https://github.com/boshu2/agentops) 38, jezweb 10, giuseppe-trisciuoglio 9, rivet-dev 9, dodopayments 8, nilbuild/diffity 7. I did not recover history, so some of the 229 are renames rather than deletions.
- Duplicates: 46 live rows (3.1%) copy a leaderboard skill: 5 by exact body hash against the six leaderboard TSVs, the rest by matching a normalised 1,500-character prefix against leaderboard-slice corpora and clones of leaderboard repos, or by `(name, source)`. Leaders: useosint/skills 21, gitnexus 5, taste-skill-classics 4, vercel/ai 4, stablyai/orca 3. 151 rows share only a generic name with a board skill (not duplicates). Ranks 1-1000 have no per-skill TSV, so this is a lower bound — [sitemap_b2.tsv](sitemap_b2.tsv)
- Within the bucket: zero exact-body duplicates and zero prefix-key duplicates, against 1.3-6.6% byte mirrors per leaderboard band ([Table 8](../../reports/Capability%20survey%20of%20all%20skills.md)). Redundancy here is template, not copy.
- Concentration: 261 sources, top 10 hold 47.2% of rows and top 5 hold 33.2% (board bands: 30-50%). 90.4% of live rows (1,339) sit in 84 repos with three or more rows; 147 repos have a single row — [sitemap_b2.tsv](sitemap_b2.tsv)
- Categories, live rows: coding-workflow 44.7%, instruction-only 30.4%, api-client 10.0%, cli-wrapper 4.9%, doc-generation 4.7%, browser 2.8%, infra-cloud 2.1%, agent-config 0.5%. Board: instruction-only 38.2%, services 26.8% (this bucket 16.5%), via-CLI-only 11.4% (here 5.0%), browser 5.0% (3.2%), `git: push` 1.1% (2.8%), `network: public` 9.2% (10.2%), `localhost` 4.3% (4.5%), `run: scripts` 15.0% (10.2%), `run: project-code` 14.1% (8.8%), `$OUTPUT_DIR` 15.0% (5.1%), run agents 1.3% (0.6%) ([Tables 2-3](../../reports/Capability%20survey%20of%20all%20skills.md)). Scanner definitions differ across slices, so gaps under about 5 points are noise.
- Quality signals seen in hand reads: several publishers ship uniform persona prompts ("You are an expert in ...", [mindrally/skills](https://github.com/mindrally/skills) 226), keyword-stuffed trigger lists, a 117-row marketing suite with one memory-file convention, 93 Blender art-direction cards of 100-2,000 characters, and a Korean course repo ([ai-native-camp/camp-1](https://github.com/ai-native-camp/camp-1)).

### Inferences
- This bucket looks like newly published, bulk-generated or template-driven skills that skills.sh indexes before they accumulate installs, not like delisted ones. The 229 stale ids are renames, concentrated in two repos.
- It is closest to the leaderboard's 6601-8000 and 3801-5200 bands (instruction-heavy, few vendor CLIs), with a larger share of local-app and coding-rule skills.

### Gaps
- Install counts are absent by construction, so no install weighting. No stars or fork data collected.
- 229 not-found ids not checked against git history; the lenny-skills rename was confirmed only by comparing repo HEAD names with the sitemap ids.

## Do needs appear that revised 0.6.0 does not cover and the earlier report did not list?

### Takeaway
No new grant class. Four small items are new or newly weighted: local apps driven over MCP with no account (4.7% of rows, against about 1% on the board), a thin-front-for-an-npm-kit pattern (17 rows), local-GUI-app scripting through `osascript` or ExtendScript (2-3 hand-verified rows), and link-index skills whose substance lives on a vendor site (4 rows). The first is already covered by the report's "local app" rule; the others fit the existing refuse rules.

### Cited Findings
- Local app / knowledge service over MCP without credentials: 70 rows. Blender 41 ([arjun988/blender-skills](https://github.com/arjun988/blender-skills) 40, one in el4cteo), Basic Memory 14 ([basicmachines-co/basic-memory](https://github.com/basicmachines-co/basic-memory)), code-review-graph 7, GitNexus 5, codegraph, Godot 2, dbhub. The report's Table 5 row 5 counted 13 desktop-app MCP rows in 5201-6600 and 6 Blender rows in 6601-8000. On 0.5.0 these are partial (no account), on 0.6.0 they are clean through the "Controls `<app>` on this computer" consent line — [sitemap_b2.tsv](sitemap_b2.tsv)
- Other Blender route: [el4cteo/blender-skills](https://github.com/el4cteo/blender-skills) runs bundled Python through a `blender` binary headless (`tools: [blender@version]`, `run: scripts`), which 0.6.0's pinned `tools` already expresses.
- Thin front for a package-installed kit: all 17 live [plugin87/ux-ui-agent-skills](https://github.com/plugin87/ux-ui-agent-skills) rows open with "This skill needs the full kit ... Install it with `npx ux-ui-agent-skills@3.1.1 init`". The gates, references and design-system library are outside the pinned files. This is the kit-install variant of the report's "runtime-fetched instructions" refuse line (Table 5 row 1), not a new line; but `skills:` cannot express an npm kit, so these rows are partial. These 17 are 17 of the 26 hand-verified `self-install` rows in the bucket; the other nine are one-off installers (camp-1 course, graphify, gws-install and similar).
- Local-GUI scripting: the Apple Mail skill in [rbouschery/marketplace](https://github.com/rbouschery/marketplace) (14 scripts via `osascript`, can send mail) and [aedev-tools/adobe-agent-skills](https://github.com/aedev-tools/adobe-agent-skills) after-effects (ExtendScript through `osascript`). Grep upper bound: 7 rows (0.5%). `tools: [osascript]` would amount to ambient control of every Mac app and the user's accounts inside them. 0.6.0 has no grant for this; neither refuse list nor `tools` models it. Hand-verified rows: 2. Noted in `gap_note`.
- Link-index stubs: 4 live [rivet-dev/skills](https://github.com/rivet-dev/skills) rows have SKILL.md bodies that are 15-57 documentation links and about 60-180 words. Their substance is on a vendor docs site (`rivet.dev`). With the pinned-instructions rule they would be refused or need a bundled copy.
- Memory-file convention: aaron-marketing-skills' auditors write only under `memory/` (for example `memory/launch/...`, `memory/hot-cache.md`); 117 rows labelled `write: project` could be `write: [memory/**]`. The contract already supports path lists, so this is a lint hint, not a gap.
- `.env` and credential mentions: 134 rows (9.0%, grep) mention an API key beside `.env`, mostly SDK-using project guidance (open-mercato 32, mindrally 14). Tenant-style placeholder hosts: 33 rows (2.2%). Tunnel or webhook receivers: 17 (1.1%). Agent-spawning CLIs (`claude -p`, `codex exec`): 4 (0.3%). `curl | sh` installers: 18 (1.2%). All are upper bounds and all map to needs the report already lists (credential-file reads, `{label}` hosts, daemons, `run: agents`, self-install) — [needscan.json](/private/tmp/claude-501/s/638271843482/scratchpad/sm_b2/needscan.json)
- Two refused needs hold up in this slice and none can be dropped: transcripts (9 rows, e.g. `ljg-blind` and `gpt-image-2` read `~/.codex/sessions`, [entireio/skills](https://github.com/entireio/skills) reads session checkpoints) and agent-config as the skill's purpose (AGENTS.md writers, `project-health`).

### Inferences
- Simulators were folded into `tools` by 0.6.0, so my raw "devices" flags (5 rows) all cleared by hand except `android-adb` (physical devices). The 0.6.0 simulator and physical-device split worked as designed.
- Docker appears as the core purpose in 4 rows and as sample commands in 2; its promotion to the refuse table costs about 0.3% of this bucket.
- The `osascript` case is the one candidate for the open-questions list: either a refuse line ("scripting other desktop applications") or a `via: local-app` service form.

### Gaps
- No cross-rater check; one reader per row. I measured only my own error rates (next section).
- I did not test `{label}` hosts, optional credentials or `env:` against these rows beyond the grep counts above.

## What share is dead, duplicate or template, and how reliable are the labels?

### Takeaway
237 entries (13.8%) are dead, 46 (3.1% of live) duplicate a leaderboard skill, and 90% of live rows come from template-like repos. Cell error is about 6-15% per column on hand-read rows before fixes; fixed families are lower, unmeasured ones are not.

### Cited Findings
- Template families: 84 repos with three or more bucket rows hold 1,339 of 1,481 live rows (90.4%). The 11 biggest are mindrally 226, aaron-he-zhu 117, arjun988 93, reason-machines 58, jezweb 52, remotion-dev 48 live, openmontageinc 47, dembrandt 41, open-mercato 32, playableintelligence 30, tjboudreaux 28 — [sitemap_b2.tsv](sitemap_b2.tsv). Board comparison: 86% of rows in 74 repos in 1001-2400, 34-46% in other bands ([Table 8](../../reports/Capability%20survey%20of%20all%20skills.md)). This bucket is the most template-concentrated of any slice.
- Measured cell error, sample of 65 (before fixes): category 14%, services 15%, refused 11% (of flagged rows, precision about 40%), fits_0_5_0 and fits_0_6_0 about 11-14%, tools 8%, network 3%, write 3%. Hold-out of 53 (after first-round fixes, errors then fixed): category 28%, services 15%, write 11%, refused 8%, network 6%, browser 6%, tools 6%. Hold-out 2 of 32 (after all fixes): category 9%, write 9%, network 9%, refused 6%, services 3%. The last pass is the only fully clean estimate and has wide error bars at n=32.
- Systematic errors found and fixed: refused flags from README or `references/` paths; false services from sample-code env vars (reason-machines "ara.so" template: Harvard API ETL, 27 rows, reclassified as project code with no service); XML-namespace and docs hosts counted as network; missing local-app MCP services; `agent-config` category assigned from path mentions (easy-cheese, 16 rows); `browser: isolated` from one mention (30 rows reset); mindrally rules mislabelled as `browser` or instruction-only. Fixes live in `hand.py`.
- Unfixed known weaknesses: the 245 service rows were not each verified (about 75 repos; hand-read subset about 35); vendor-CLI counts are likely 10-15% noisy; "global-install" is unverified. `tools` lacks several binaries (blender, adb added by hand; `osascript` only for two rows).

### Inferences
- Treat the 0.5.0 figure as accurate to roughly 3-5 points and the 0.6.0 figure as accurate to about 2-3 points, driven by the hand-verified refused list.
- Because families dominate, a fit figure per family (44.7% / 94.4%) is the better summary for registry planning than the row figure.

### Gaps
- Dup detection against ranks 1-1000 is missing because no per-skill TSV exists for them.
- Dead rows are not classified (`fits` shown as `-`, hash `none`); one family (lenny-skills) is almost entirely dead at HEAD, so its real needs (instruction-only) are unmeasured.
