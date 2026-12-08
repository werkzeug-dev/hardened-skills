# Capability needs of skills.sh "All Time" ranks 1001–2400 (API pages 5–11), tested against the proposed 0.6.0 vocabulary

Scope and method. Source ranking: `https://skills.sh/api/skills/all-time/{5..11}` (200 rows per page, 1,400 rows, 29.9M installs, fetched 2026-12-08; the API rate-limits at 30 requests per minute). Skill folders came from sparse, blob-filtered shallow clones (existing clones were read, never deleted). History clones recovered 73 skills that were removed or renamed upstream but are still ranked. 15 hosted skills came from `/.well-known/skills/<id>/SKILL.md` (deepline, stripe, volces). Corpus (text only, 200 MB) and scripts are in `/private/tmp/claude-501/s/638271843482/scratchpad/all_p05/` (`classify2.py`, `fetch.py`, `recover2.py`, `stats.py`, `corpus/`). Free disk stayed above 27 GB. Nothing from any skill was executed. The TSV is [pages_05_11.tsv](pages_05_11.tsv): 1,400 rows, the 27 requested columns. Values beyond the brief's lists: `network=suffix`, `write=output`, `fits=-` for the 30 dead rows, and `refused_need=devices`.

Definitions used for "fits". 0.5.0 `y` means every need maps to a 0.5.0 field. `n` means a need has no 0.5.0 field at all (browser, services through CLI or HTTP, global installs, any refused need). `partial` means only a workaround exists (suffix or localhost hosts, `tools` without `project-code`, bundled scripts, generation, `activation`). 0.6.0 `n` means the skill's core purpose is a refused need (money-transfer, devices, bot-evasion, or an agent-config/hooks installer). 0.6.0 `partial` means an incidental refused need, mostly an install-this-skill step. `refused_need` is regex-detected on positive, non-negated lines, and install prose under "Install" headings is skipped.

## 1. How many rows and distinct bodies need each grant, and how much fits 0.5.0 versus 0.6.0?

### Takeaway
Of 1,370 live rows (1,347 distinct bodies, 1,285 after normalizing the skill name inside the body), 48.5% fit 0.5.0 and 83% fit 0.6.0 outright; a further 11% fit with one incidental refused need and 5.7% depend on a refused need as their core purpose. The largest 0.5.0 failures are services reached through a vendor CLI (17.9% of rows) and bundled scripts, global tool installs and hosts under one domain. These are the three things 0.6.0 adds.

### Cited Findings
Counts are rows (distinct bodies in brackets) out of 1,370 live rows. Source: own scan, [pages_05_11.tsv](pages_05_11.tsv), [stats output](file:///private/tmp/claude-501/s/638271843482/scratchpad/all_p05/stats_out.txt); ranking from [skills.sh API](https://skills.sh/api/skills/all-time/5).
- `read` project 910 (894), 66.4%; `read` home paths 2. `write` project 731 (719), 53.4%; `write` output-only 51 (50). `$OUTPUT_DIR` 92 (90), 6.7%. Most rows read and write code or documents in the project, because coding-pattern guides are a large part of this band.
- `git`: read 38 (38), local 51 (46), push 19 (19, 1.4%). Forge: read 9, write 14. Forge and push together: 7 rows.
- `run`: project-code 137 (128), 10.0%; install 233 (228), 17.0%; scripts 206 (205), 15.0%; agents 29 (29), 2.1%. The project-code share is lower than the first survey's 24% because the project-code regex is narrower here, so treat the gap as a definition difference.
- `tools` (named programs other than runtimes and package managers): 234 (228), 17.1%.
- `network`: hosts 102 (102), 7.4%; suffix 38 (38), 2.8%; public 122 (121), 8.9%; localhost 55 (53), 4.0%. 1,053 rows (about 77%) need no network grant.
- `provider`: search 36 (36), 2.6%; generate 11 (11), 0.8%. Generation otherwise appears as a paid vendor service.
- `browser`: isolated 67 (66), 4.9%; session 13 (13), 0.9%. Session rows are Chrome-CDP posting skills (baoyu post-to-x, post-to-wechat, post-to-weibo, url-to-markdown, gemini-web), clerk, gstack and superdesign.
- `services`: any 320 (314), 23.4%; write 268 (262), 19.6%; spend 98 (92), 7.2%. Via CLI 245 (239), 17.9%; via HTTP 68 (68), 5.0%; via MCP 7 (7), 0.5%. Largest ids are gws (73 rows, one publisher), inference.sh, firecrawl, expo, wecom, gcloud, huaweicloud, deepline and elevenlabs.
- `activation: session`: 4 rows, and by name none of the 4 looks like a caveman-style always-on skill (argent-react-native-app-workflow, next-dev-loop, watch, alloydb-basics; their text was not read in full). Treat the real count as near 0.
- Category shares: coding-workflow 38.7%, instruction-only 27.5%, cli-wrapper 15.0%, api-client 5.3%, infra-cloud 4.6%, browser 3.2%, doc-generation 3.1%, agent-config 2.4%, other 0.2%.
- Fit: 0.5.0 `y` 665 (48.5%), `partial` 119 (8.7%), `n` 586 (42.8%). 0.6.0 `y` 1,137 (83.0%), `partial` 155 (11.3%), `n` 78 (5.7%). Distinct-body shares are the same to within 0.2 points.
- Comparison with ranks 101–1000 (first survey, 799 distinct): [Table 1 and 2 of the survey](../../reports/Skill%20capability%20vocabulary%20survey.md). Vendor account 45% there versus 23.4% here. Service write 28% versus 19.6%. Spend 19% versus 7.2%. Browser 9% versus 5.8%. `network: public` 8% versus 8.9%. git push 1% versus 1.4%. Forge write 4% versus 1.0%. Agent config, settings or hooks 4% versus about 5.6% here (agent-config 3.4%, hooks 1.2%, overlapping). Instruction-only about 29% versus 27.5%. Fits 0.5.0 34% (45% in 776–1000) versus 48.5%.

### Inferences
- The band behaves like 776–1000 continued: more coding guidance, fewer vendor-CLI skills, and a long tail of pattern libraries (ECC, wshobson, gamedev, samber, mbfinotti advice libraries). That is why the 0.5.0 fit is higher and spend is lower.
- Services through a vendor CLI is 26 times as common as services through MCP (245 versus 7 rows). The 0.5.0 rule "authenticated services only through MCP" would fail about one in five skills in this band. This supports the 0.6.0 `services.via` design.
- Only about 1 in 4 skills here needs any `services` grant, but only 1 in 3 of those is solely `read`. Write is the norm for CLI wrappers, so consent text for `write` will be shown on roughly 20% of installs.

### Gaps
- `read`/`write` are the weakest columns: many pattern guides say "create or edit code" without a declared path, so 53% `write: project` is an upper bound on declared need. Instruction-only advice skills (27.5%) are the stable lower bound for "no grants".
- Sub-agent use is not a grant in 0.6.0 and is not in the TSV. Counted separately in the scan: in-session sub-agent mentions were not tallied for this report.
- Install-weighted shares were not computed.

## 2. Which needs are still uncovered by 0.6.0, how frequent are they, and are any new?

### Takeaway
About 17% of rows (226 distinct bodies) mention a need that 0.6.0 refuses, but only 5.7% (78) are built around one. The largest by far is self-installation or runtime-fetched instructions (118 distinct bodies, 8.8%, of which 52 rows are one publisher's stubs). The one clearly new need relative to the first survey is **device and simulator control** (26 rows, 1.9%); a second new pattern is the **runtime instruction loader** (k-skill `cli-stub` pages).

### Cited Findings
Refused-need counts, rows with distinct bodies in brackets (own scan, [pages_05_11.tsv](pages_05_11.tsv)):
- self-install 124 (118), 9.1%. 52 of them are the `nomadamas/k-skill` stubs: each SKILL.md only says to run `npx -y @nomadamas/k-skill@0 instruct <name>` and follow its output; the real instructions are fetched from npm at run time and "always up to date". The other 72 are belt/inference.sh bundles (`npx skills add belt-sh/cli`), awesome-copilot, okx/gmgn and others telling the agent to run `npx skills add`.
- agent-config writes 46 (46), 3.4%: warp update-skill, pstack maintain-verification-skill, bmod-* stubs, huawei openviking integration, waza health. Hooks 17 (17), 1.2%, mostly in ECC-style skills and the openviking integration. Transcripts 9 (9). Bundled MCP / MCP registration 26 (26), 1.9%. These match the first survey's "seven things to refuse", at similar rates (3–4% agent config).
- devices 26 (26), 1.9%: 12 software-mansion/argent, 4 gamedev, 3 expo, 2 solana-mobile and others drive simulators, emulators or physical devices. The first survey listed simulators and physical devices only under "also outside the contract"; this band shows them as a recurring need.
- money-transfer 18 (18), 1.3%: okx onchainos, gmgn trading and swap skills, stripe link-cli payment credentials, binance. Daemon/tunnels 11 (11), 0.8% (7 mention ngrok/cloudflared/localtunnel). Publish 5 (5), 0.4%. Bot evasion 1 (1) after excluding "never bypass CAPTCHA" lines.
- Text-mention upper bounds for other needs outside the vocabulary (rows, not verified as real uses): unpinned `npx -y`/`@latest`/`uvx` runs 180 (13.1%), credential-file or `.env` mentions 194 (14.2%), `~/` paths outside `.claude` 171 (12.5%), webhook/watch/cron words 182 (13.3%), wallet or private-key handling 40 (2.9%), `sudo` 38 (2.8%), `curl | sh` bootstraps 31 (2.3%), computer-use/desktop control 25 (1.8%), database connection strings or clients 23 (1.7%), email sending 20 (1.5%), camera/mic/audio 19 (1.4%), docker 16 (1.2%), kubectl/terraform/helm mutations 13 (0.9%), ssh/scp/rsync 10 (0.7%), osascript 9 (0.7%), clipboard 5 (0.4%), `gh auth login` 6 (0.4%).
- Vendor-run proxies: k-skill skills call `k-skill-proxy.nomadamas.org` with the user's data.go.kr key. That is a `network: hosts` need with a skill-author-operated host, so the data goes to a third party that is neither the end service nor the model provider.

### Inferences
- Because 52 of 124 self-install rows are one publisher's template, per-publisher counting halves the apparent size of this refused need. If install-this-skill prose for humans were ignored entirely, 0.6.0 would fit about 92% of this band.
- Unpinned `npx -y` runs (13%) mean that `tools: [<bin>@<version>]` pinning would reject or rewrite a large minority of skills, and that "harness installs the tool outside the run" needs a rule for packages named only by an npm scope (`@pilio/cli`, `@nomadamas/k-skill`).
- Database clients (1.7%), docker (1.2%) and ssh (0.7%) are small, but each needs either a `services` entry with a non-HTTP transport or a statement that they are refused. 0.6.0 `via: http | cli | mcp` has no value for raw TCP databases.
- The runtime-instruction-loader pattern is new in this band and defeats hash pinning of `SKILL.md`: the consented text is a stub and the effective instructions arrive later. It fits the self-install refusal, but it deserves its own line in "things to refuse" because skills can look instruction-only while loading code and text from a registry.

### Gaps
- `forge: third-party` was not detected: the scanner cannot decide the target repository (0 rows). The 14 forge-write rows were not each opened, so own-project versus other-repo is unknown; the first survey found most forge writes target the vendor's repo.
- The publish, money-transfer and bot-evasion regexes were tuned on a few examples; false negatives are likely for skills that name no obvious command.
- Whether `devices` should become a refused need or a grant is a design question this scan cannot answer.

## 3. Which proposed grants or values are barely used or never used?

### Takeaway
Nothing in the grant list is used by zero rows, but five values are near-empty in this band: `activation: session`, `forge: third-party` (not detectable), `services via mcp`, `provider: generate` and `read` outside the project.

### Cited Findings
Source: own scan, [pages_05_11.tsv](pages_05_11.tsv).
- `activation: session` 4 rows, `services via mcp` 7 rows (0.5%), `read` with home paths 2 rows, `provider: generate` 11 rows, forge read 9, forge write 14, `network: localhost` combined with a service via HTTP 5, `git: push` with forge write 7.
- Used heavily: `read`/`write`, `run: install`, `run: scripts`, `tools`, `services via cli`, `network` hosts/suffix/public, `browser: isolated`.
- Suffix hosts are 2.8% of rows (38). They come from Huawei Cloud, Lark/wecom, Google APIs, runpod and jimliu, which are tenant-style domains, so the 0.6.0 PSL-checked `*.domain` form is needed here but narrow.

### Inferences
- `activation: session` is a grant for the star-ranked behaviour skills, not for install-ranked skills: ranks 1001–2400 contain none. A survey of the vocabulary built only on skills.sh would not justify it.
- `provider: generate` is rare because paid image and video generation arrives through vendor services (belt, elevenlabs, pilio, apify, replicate, minimax), not through the harness's own tool. Only 11 rows (baoyu, story-cover, create-game-assets, superdesign) call a built-in image tool.
- `services via mcp` at 0.5% suggests the MCP-first rule of 0.5.0 never matched practice in this band.

### Gaps
- No "unused" claim is final: the classifier under-detects `activation` (regex for explicit session language only) and forge targets.

## 4. How much of the band is mirrors, templates and dead skills, and how does it differ from ranks 1–1000?

### Takeaway
Byte-identical mirrors are rare here (23 extra rows, 1.7%). Template and publisher families dominate instead: 1,185 of 1,370 rows (86%) sit in 74 repos with at least 3 rows, and 52 k-skill stubs collapse to 2 distinct bodies once the skill name is normalized. Dead rows are small: 30 of 1,400 (2.1%, 0.69M of 29.9M installs), plus 73 live rows whose last upstream version was recovered from git history.

### Cited Findings
- Of 1,400 rows, 30 are dead: 20 not found upstream even in git history or the well-known URL, 10 whose upstream folder has no `SKILL.md` or an empty one. Notable dead sources: `nextlevelbuilder/ui-ux-pro-max-skill` (6), `archify.si` (2), `firebase/agent-skills` (2). Source: own scan.
- 73 more rows are removed or renamed upstream and were classified from the last upstream version (for example 16 of 18 `software-mansion/argent` rows, which were merged into 6 skills). Counting these as live makes the dead share about 7.4% (103 of 1,400), inside the first survey's 8.9–16%. Source: own scan, `located.json`.
- Identical bodies: 20 groups, 43 rows, 23 extra (bmad-agent-dev ×5; dart-lang/skills and flutter/agent-plugins duplicate 7 skills). Name-normalized bodies: 24 groups, 109 rows, 85 extra (k-skill ×52 into 2 bodies, langchain-ai deep-agents ×10, bmad-agent-dev ×5, shopify-admin ×4).
- Largest repo families by rows: affaan-m/ecc 96, wshobson/agents 76, gamedev-skills 76, googleworkspace/cli 73, samber/developer-relations 56, backnotprop/pstack 54, nomadamas/k-skill 53, bmad 34, awesome-copilot 33, mbfinotti (4 repos) 108. The top 10 repos hold 582 of 1,370 rows. The band has 202 repos and 177 owners.
- The first survey found belt/inference.sh mirrors (119 rows) under eight orgs in 101–1000. Here belt has only 22 rows (beltsh 9, 101-skills 6, magentosh 6, whytryharder 1) and the body hashes differ from each other within this band. Install counts still move in lockstep: for example ranks 1001–1010 are belt skills at 38,363, 38,361 and 38,360 installs. Source: [skills.sh API page 5](https://skills.sh/api/skills/all-time/5).

### Inferences
- The tail is advice-heavy and publisher-driven. One publisher's library choices (googleworkspace/cli, 73 rows and 2.4M installs, all `services: gws via cli`) set the service-via-CLI share. Removing gws alone drops service-via-CLI from 17.9% to about 12.6% of rows.
- Counting distinct publishers rather than distinct bodies is the safer unit for this band. A per-family count would also lower coding-pattern shares (mbfinotti's 108 advice skills are all instruction-only).
- Compared with ranks 1–1000: fewer vendor accounts (23% versus 45%), much lower spend (7% versus 19%), more coding pattern guides, more refused need from self-install stubs, and many fewer byte-identical mirrors.

### Gaps
- Near-duplicate detection beyond name normalization (shingle similarity) was not done.

## 5. Measurement quality

### Takeaway
Cell error on the 16 grant fields is about 5% on both a tuning sample and a hold-out, but about 40% of hand-read rows still have at least one wrong cell. That is a floor, not an exact rate, because the hand reads used the first 400–500 characters plus command blocks rather than the full skill.

### Cited Findings
- Hand-read: 65 seeded stratified-random rows (seed 20261208, stratified by auto category, then used to tune rules) and 51 rows from a second random draw (seed 77, a hold-out; I fixed rules for 3 systematic issues after seeing it, so it is a mildly optimistic hold-out), plus 16 targeted rows from a services precision check. 132 rows carry `label_source=hand`; 22 duplicates of hand-read bodies carry `family`; the remaining 1,246 are `auto`.
- Raw scanner versus hand labels: tuning set 53 of 1,040 cells wrong (5.1%), 29 of 65 rows with at least one wrong cell. Hold-out 44 of 816 cells wrong (5.4%), 20 of 51 rows. Worst fields: write (17 cells), category (17), service_access (8), network (9), browser (7), read (7). Reliable: git, forge, activation, refused_need (1–4 cells each).
- Services precision: in a 58-row check of rows the scanner marked as having a service, roughly 25–30% were false before the final stoplists (language servers, SDK code samples, UI words like "modal" or "link"); I removed those, corrected 16 rows by hand, and did not re-measure.
- The earlier scanners measured 15–22% error ([survey, classifier error rates](../../reports/Skill%20capability%20vocabulary%20survey.md)); the figures are not comparable because the earlier ones scored a wider field set, including `fits` and `exec`.

### Inferences
- Treat `services`, `service_access`, `write` and `category` shares as ±20% relative; treat `git`, `forge`, `browser`, `run: scripts`, `network: public` and refused-need counts as ±10%.

### Gaps
- No second independent reader labelled the sample. Unlisted cells in hand-read rows are assumed correct.
