# Sitemap bucket 3: 1,718 skills.sh skills that are not on the all-time leaderboard, tested against the revised 0.6.0 vocabulary

Data: [sitemap_b3.tsv](sitemap_b3.tsv), one row per skill, 1,718 rows. All counts below are computed from it. Scanner and scripts are in `/private/tmp/claude-501/s/638271843482/scratchpad/sm_b3/` (`fetch.py`, `scan.py`, `classify2.py` adapted from `all_p05/`; `final.py` applies the hand-found fixes; `stats.py` produces the numbers).

Method in one paragraph. Each `owner/repo/skillId` line was mapped to a `SKILL.md` folder using the earlier fetcher (treeless `git clone --no-checkout --filter=blob:limit=256k`, sparse checkout of matched skill folders, clone deleted at once; existing `clones/` read only). Text-only corpus: 137 MB, free disk stayed at about 32 GB. The scanner is the all_p05 static regex scanner, and nothing from any skill was executed. I then hand-read two seeded samples (50 tuning rows, seed 20261209, then 32 hold-out rows, seed 99, stratified by category with at most 2 rows per source) and fixed the systematic errors in `final.py`. Dead rows are rows where no `SKILL.md` matched in the repo's HEAD. Duplicate detection compared the 10-character body hash against the leaderboard TSVs (the 12-character hashes of other slices cannot be compared), then name plus repo-name.

## Q1. How many rows and distinct bodies need each grant, and what share fits 0.5.0 versus revised 0.6.0?

### Takeaway
Of 1,366 live rows (1,355 distinct bodies), about 50% fit 0.5.0 cleanly and about 88% fit the revised 0.6.0 cleanly (98.6% clean or partial; 83% if a CLI broker is unavailable). That matches the leaderboard (52.5% and 86.7% for ranks 1001–9907), so the revised vocabulary generalizes to off-leaderboard skills. Row and distinct-body shares differ by under 1 point everywhere, because exact duplication is rare here.

### Cited Findings
- 1,718 lines, 261 repos. 1,366 rows are live (79.5%); 1,355 distinct bodies; 11 extra rows are exact copies; 212 repos still hold at least one live skill. — [sitemap_b3.tsv](sitemap_b3.tsv), computed by `stats.py`.
- Grant counts, live rows (distinct bodies in brackets; shares of 1,366 and of 1,355). Scanner proxies, ±5 points for services and write, ±2 for git and browser; see Q-error below.
  - `read` anything: 969 rows (71%); `read` including `$USER_HOME`: 16 (1.2%).
  - `write` project: 792 (58%) [792]; output only: 77 (5.6%); `$OUTPUT_DIR` flag: 159 (11.6%). These are proxies and not comparable across slices.
  - `git`: read 30 (2.2%), local 125 (9.2%), push 26 (1.9%); `forge`: read 16, write 4 (1.5% any).
  - `run`: install 329 (24%), scripts 285 (21%), project-code 167 (12%), agents 10 (0.7%). `tools` (bins outside the common runtimes): 228 (16.7%) [217].
  - `network`: public 146 (10.7%) [144], hosts 121 (8.9%), `*.domain` 32 (2.3%), localhost 64 (4.7%). Public mostly means "uses web search or fetch".
  - `browser`: isolated 84 (6.1%), session 12 (0.9%). `activation: session`: 2 rows.
  - `services`: any 284 (20.8%) [273 distinct]; via cli 118 (8.6%) [107]; via http 148 (10.8%); via mcp 18 (1.3%); with write 260 (19%) [249]; with spend 124 (9.1%) [113].
- Fit: 0.5.0 clean 684 (50.1%), partial 155 (11.3%), n 527 (38.6%). Revised 0.6.0 clean 1,196 (87.6%), partial 151 (11.1%), n 19 (1.4%). With CLI-only service rows counted as uncovered, 0.6.0 clean is 83.0%. Distinct-body shares are 50.5%, 88.3% and 1.4%. — [sitemap_b3.tsv](sitemap_b3.tsv)
- Leaderboard comparison, ranks 1001–9907, from the synthesis report: 0.5.0 clean 52.5%, 0.6.0 clean 86.7%, clean or partial 96.8%, strict 77.7%. — [Capability survey of all skills](../../reports/Capability%20survey%20of%20all%20skills.md) (Table 4)
- Refused needs after hand verification: any 170 rows (12.4%). By type: Docker 92 (6.7%, 62 from nvidia/skills), self-install 39 (2.9%; 22 belt mirrors and 17 k2f), bundled or registered MCP 14, unscoped offensive-security targets 12, agent-config writes 10, transcripts 6, daemon/tunnel 2, runtime-fetched instructions 2, hooks 1, bot evasion 1. Refused need is the core purpose in 19 rows (1.4%, the `n` rows). The leaderboard shows 9.4% any and 3.2% core. — [sitemap_b3.tsv](sitemap_b3.tsv); [report Table 7](../../reports/Capability%20survey%20of%20all%20skills.md)
- Fit is driven by a few publishers: nvidia/skills has 177 live rows (13%) and is only 64% clean under 0.6.0 (Docker, 62 rows); without it 0.6.0 clean is 88.6% and 0.5.0 clean 50.5%. zhaoxuya520/reverse-skill (41 rows, pentest and reverse-engineering playbooks) is 68% clean. — computed from the TSV.
- Per-source 0.5.0 clean share varies widely: aws/agent-toolkit-for-aws 7%, sumsub 12%, reason-machines 14%, versus unreal-engine 97%. — computed from the TSV.

### Inferences
- The leaderboard conclusion holds: about nine in ten skills fit 0.6.0 with grants it already has, and the residue is Docker, self-install and a few agent-config and MCP-setup skills, not a missing grant family.
- Install-weighting cannot be done here. The only installs figure available is the skills.sh page value (see Q2), which looks unreliable.

### Gaps
- No ground-truth labels. Cell error was measured by one reader on 82 rows; no inter-rater check.
- Scanner proxies (`read`, `write`, `$OUTPUT_DIR`, `run`, `tools`) are not comparable to other slices, as the report already warns.

### Measured classifier error (supports all figures above)
- Tuning sample, 50 rows hand-read before fixes: 25 rows (50%) had at least one wrong key cell. Typical errors: guidance-only skills labelled `coding-workflow` with `write: project`, self-install false positives from "Installation" sections, agent-config and bundled-MCP false positives, invented service ids from example code, and `network: none` where a script calls an API.
- Hold-out, 32 rows hand-read after the fixes: 8 rows (25%) had at least one wrong cell. Errors: missing vendor CLI services (meitu kaipai, anycap, gitbook), a pentest family flagged too narrowly, and category label drift. I fixed these in `final.py` after seeing them, so the 25% is an upper estimate of the residual rate for the fixed families and a fair estimate for the rest. Per-cell error is roughly 5–8%; error on `fits_0_6_0_revised` was 7 of 50 before the fixes and 2 of 32 after.
- Label source: 82 rows hand-read, 1,142 rows labelled by family or duplicate body (templates), 142 rows auto only.
- Refused-need flags were the least reliable: of about 150 regex flags, I checked the evidence line of every one and kept only the hand-verified ones in the final column (transcript reads 6, bot evasion 1, hooks 1, and so on). The raw regex counts were 72 self-install, 52 agent-config, 29 bundled-mcp, 17 daemon, 15 devices, 10 transcripts, 7 bot-evasion, 3 hooks, 2 money-transfer, 1 publish. Most of these were false positives: "Installation" sections, mentions of `.claude/skills/` paths, text that says "never add crontab entries", and the word "simulator" in a product name.

## Q2. How do these off-leaderboard skills differ from the leaderboard (age, quality, dead and duplicate share, categories)?

### Takeaway
They are not an older or lower-demand tail. They are newer (first seen January–November 2026), more often dead (20.5% against 5.6% for ranks 1001–9907), and structurally the same: template-driven, with 88% of rows in repos that contribute three or more rows. The need mix is close to the leaderboard's lower bands, with fewer instruction-only skills (27.7% against 38%) and more infrastructure, security and browser skills.

### Cited Findings
- Dead: 352 of 1,718 rows (20.5%). 171 are in 7 repos that no longer exist, led by [serpdownloaders/skills](https://github.com/serpdownloaders/skills) (127 rows, not found), equinor/fusion-skills (23), mosaic/ai (16). 153 are in repos that exist but no longer hold a skill folder of that id, mostly renamed or restructured, for example 22 flutter/agent-plugins ids against 31 differently named skills now in the repo ([flutter/agent-plugins](https://github.com/flutter/agent-plugins)), 39 nvidia/skills, 32 postplusai/postplus-skills, 8 auth0/agent-skills. 28 are folders without a `SKILL.md`. Existence checked with `git ls-remote`. Leaderboard dead share for ranks 1001–9907 is 5.6% (2.1–11.9% by band). — [sitemap_b3.tsv](sitemap_b3.tsv); [report Table 1](../../reports/Capability%20survey%20of%20all%20skills.md)
- Dead rows keep live skills.sh pages: of 72 dead rows in my 401-page sample, 70 still returned a page with an install figure and first-seen date, for example [auth0/agent-skills/auth0-angular](https://www.skills.sh/auth0/agent-skills/auth0-angular) shows 762 installs and first seen Feb 6, 2026 although the repo has one skill, `auth0`. — fetched via curl with a 1.5 s delay, `pages.json`.
- Age: for 401 skills (the first skill of each of 261 repos plus 140 random others) the skills.sh page gives "First Seen" for 396. All are in 2026: January 70, February 63, March 50, April 43, May 44, June 28, July 23, August 14, September 25, October 22, November 14. Median April 10, 2026. Example page: [k2f-invoice](https://www.skills.sh/suzheng/k2f/k2f-invoice) (first seen Oct 1, 2026). Repo star median 326 (263 of 394 at 100 or more), so many are real projects. — `pages.json`
- The page "Installs" value is 700–2,000 for every one of the 397 pages that show it (median 941, none at or below 100; for example [k2f-invoice](https://www.skills.sh/suzheng/k2f/k2f-invoice) shows 710). The report says rank 9907 on the all-time list has 7 installs. These two cannot both be install counts of the same kind, so I did not use the figure. — `pages.json`; [report Table 8](../../reports/Capability%20survey%20of%20all%20skills.md)
- Duplicates: exact duplicate bodies add only 11 rows (0.8%; the leaderboard's 8001–9907 band has 6.6%). 33 live rows (2.4%, 22 distinct bodies) are tagged `dup_of_leaderboard`: 5 by exact body hash (for example beautiful-mermaid and the imagegen-frontend pair) and 28 by same name and same repo name under a different owner, mostly the belt (inference.sh) mirrors 101-skills/superpowers and qu-skills/superpowers (11 rows each). Belt bodies differ in hash from the leaderboard's `beltsh/superpowers` copies (for example 'claude': 3b9da5941c here against 1a5614fe06a1 on the board), so these are variants. The check is lower-bounded by hash-length mismatches between slices. — [sitemap_b3.tsv](sitemap_b3.tsv)
- Templates and concentration: 212 live sources; top 10 sources hold 49% of live rows (nvidia 177, joellewis/finance_skills 84, reason-machines/marketing-skills 74, mengto 65, mohitmishra786/low-level-dev-skills 62, nexscope-ai/amazon-skills 51, aws/agent-toolkit-for-aws 44, adobe/skills 42, zhaoxuya520/reverse-skill 41, quodsoler/unreal-engine-skills 30). 77 repos with three or more live rows hold 88% of rows. Distinct bodies are not lower, because each template instance is differently worded. The structural families are:
  - reason-machines/marketing-skills: 74 rows generated as "Skill by ara.so" install-and-use write-ups of third-party GitHub repos. 65 of 74 tell the agent to `git clone` or `pip`/`npm install` third-party code, and 2 are antidetect-browser or WhatsApp mass-sender tools. Their service ids in the scanner output were mostly invented from example code; I removed those.
  - suzheng/k2f: 17 rows, all start "install the core skill `npx skills add suzheng/k2f --skill k2f`".
  - nexscope-ai/amazon-skills: 51 rows of marketing guidance with an "Installation" section.
  - belt mirrors: 22 rows. yorkeccak/scientific-skills and sumsub/agent-skills are vendor API wrappers.
  — [sitemap_b3.tsv](sitemap_b3.tsv)
- Categories (live rows): coding-workflow 514 (37.6%), instruction-only 378 (27.7%), api-client 160 (11.7%), cli-wrapper 114 (8.3%), doc-generation 62, infra-cloud 60, browser 57, agent-config 21. Leaderboard slices show instruction-only at 27.5–60.5% by band and 38.2% pooled. — [sitemap_b3.tsv](sitemap_b3.tsv); [report Table 2](../../reports/Capability%20survey%20of%20all%20skills.md)
- Need mix against the leaderboard (ranks 1001–9907, row shares): services any 20.8% against 26.8%; service write 19.0% of all rows (91% of rows with services) against 15.3% of all rows (57% of rows with services) on the board; browser any 7.0% against 5.0%; session browser 0.9% against 0.9%; `git: push` 1.9% against 1.1%; `forge` write 0.3% against 1.2%; `run: agents` 0.7% against 1.3%; `network: public` 10.7% against 9.2%; any refused 12.4% against 9.4% (Docker inflates it); core-refused 1.4% against 3.2%. Differences under about 5 points are within scanner noise, as the report states. — [report Tables 2 and 7](../../reports/Capability%20survey%20of%20all%20skills.md)

### Inferences
- The sitemap's non-leaderboard half is not a "newer, less popular" tail in any simple sense: every sampled page was first seen in 2026, and the dead share is four times the board's because the sitemap lists ids that outlived their repos. Dead and renamed rows are a registry staleness problem, which the report already placed in the registry.
- Duplicate pressure is lower than at the bottom of the board (0.8% exact against 6.6%), and the main duplication is publisher templates, which agrees with the report's "mirrors fade, templates grow" finding.
- Compared with the board the extra weight sits on infrastructure and security (nvidia/skills, aws/agent-toolkit, zhaoxuya520), not on vendor accounts.

### Gaps
- The skills.sh "Installs" figure is not credible as a demand signal here (floor of about 700); no explanation found.
- Age for the full 1,718 rows was not measured (401-page sample only); I did not compare ages with the leaderboard, because no first-seen dates exist for it in the report.
- "Quality" was not measured beyond the hand reads.

## Q3. Do any needs appear that revised 0.6.0 does not cover and the earlier report did not list?

### Takeaway
The vocabulary needs no new grant family. Four needs appear that the report's tables do not list, all small except the first two: privileged host operations (`sudo`), GPU and hardware dependence, shared files outside the skill folder, and writing to a user-chosen directory outside the repo. Two refusal lines from the report are confirmed by this bucket: Docker (92 rows) and unscoped offensive security (12 hand-flagged, 41 family rows).

### Cited Findings
- `sudo` commands appear in 63 live rows (4.6%, grep over SKILL.md, references and scripts): nvidia/skills 24, mohitmishra786/low-level-dev-skills 11, zhaoxuya520 5, aws toolkit 4. Example: the host setup skill for NVIDIA GPU hosts (tao-setup-nvidia-gpu-host) installs drivers and container toolkit from nvidia and docker download hosts. 0.6.0 has no grant for root and the isolated profile cannot run it. — [sitemap_b3.tsv](sitemap_b3.tsv) rows plus scan of corpus, `/private/tmp/claude-501/s/638271843482/scratchpad/sm_b3/corpus/`
- GPU or NVIDIA hardware is required by 78 rows (76 in nvidia/skills; `nvidia-smi`, `--gpus`, `CUDA_VISIBLE_DEVICES`). A harness sandbox must expose a GPU device for these. This is a harness requirement and not a manifest field today. — same scan
- Remote hosts over SSH: 41 rows (nvidia 17, aws 5, genjutsu 3, fluxcd 3). 0.6.0 already routes credentialed `ssh` through `via: cli`. Physical device flashing and USB recovery: 19 rows (nvidia 14), which falls under the report's "refuse physical devices". — same scan
- Skill files that live outside the skill folder: 127 live rows reference `../_shared/...`, `../<x>/...` or repo-root `scripts/...` that are not in their own folder (nvidia 47, zhaoxuya520 25, agricidaniel/claude-ads 10, google/elephant-goldfish-model 7, adobe 6). Example: alextangson/feishu_skills calls `./scripts/get_feishu_token.sh` from the repo root and keeps `FEISHU_APP_ID` and `FEISHU_APP_SECRET` in the environment, so the skill cannot run when copied alone. The report's lint rule only covers `../<x>/SKILL.md` references. — scan of corpus; [feishu-calendar page](https://www.skills.sh/alextangson/feishu_skills/feishu-calendar)
- Writes to a user-chosen directory outside the repo: [917dhj/deeppapernote](https://github.com/917dhj/deeppapernote) writes notes into an Obsidian vault and reads public paper APIs (arxiv, crossref, openalex, semanticscholar). `write` accepts only repo paths, `$OUTPUT_DIR`, `$SKILL_STATE`, `$TEMP_DIR` patterns and `$USER_HOME` is read-only, so this is partial. About 23 rows mention `~/Documents`, `~/Desktop`, `~/Downloads` or a vault. — [sitemap_b3.tsv](sitemap_b3.tsv) (row 14); corpus scan
- Reading documentation bundled in an installed app: charleswiltgen/axiom's `axiom-apple-docs` tells the agent to read Apple's LLM documentation inside Xcode.app. Path is outside project and `$USER_HOME`. Seen once, Axiom family 27 rows. — [sitemap_b3.tsv](sitemap_b3.tsv) (row 246)
- Mass outreach and fake-identity tooling: 27 rows mention bulk or cold messaging; two reason-machines rows (an AdsPower antidetect browser manager and a WhatsApp/Instagram/TikTok mass sender with proxy settings) are bot evasion in intent. Covered by the existing bot-evasion refusal; nothing new for the vocabulary. — [sitemap_b3.tsv](sitemap_b3.tsv) (rows 1297, 1368, 1369)
- Dependency on a sibling skill by install instruction: all 17 k2f rows say to install the core skill with `npx skills add` before building. 0.6.0's `skills:` field is the right place; the report's self-install refusal makes these `partial`. — [sitemap_b3.tsv](sitemap_b3.tsv); [suzheng/k2f](https://github.com/suzheng/k2f)
- Runtime-fetched instructions appear twice (metabase-cli, whose README says the agent loads workflow content at runtime via `mb skills get`, and dream-num univer-cli), against 129+ k-skill stubs on the board. — [metabase/agent-skills](https://github.com/metabase/agent-skills); [sitemap_b3.tsv](sitemap_b3.tsv)
- Already listed and confirmed: unscoped offensive security is real here (zhaoxuya520/reverse-skill, 41 rows, with 12 hand-flagged and 3 about attack chains and exploits as core). The report put the leaderboard figure at 101 yaklang rows. — [report Table 5](../../reports/Capability%20survey%20of%20all%20skills.md)
- Local services without an account all fit: Inngest dev server on localhost (4 rows), assistant-ui, local dev servers (64 rows `network: localhost`). — [sitemap_b3.tsv](sitemap_b3.tsv)

### Inferences
- `sudo`/root and GPU access are consequences of one publisher (nvidia/skills: 24 of 63 and 76 of 78), not a trend. I would not add grants, but I would state that root and host-driver installs are refused with Docker, and that GPU passthrough is a harness feature a manifest can only request through `tools`.
- The shared-file gap is a packaging problem, so the lint extension the report proposes (`skills:` must list sibling reads) should also flag `../_shared/` and repo-root script references.
- A `$USER_HOME` write capability for note-taking skills (Obsidian vault) would be new. At about 1 verified row it does not justify one; keep it refused or handled via `$OUTPUT_DIR` copied by the user.

### Gaps
- Counts in this question are regex greps over all text in the skill folders, with unmeasured precision, upper bounds. I did not hand-verify `sudo`, `ssh` and GPU hits.
- Services such as Meitu, AnyCap, GitBook and Feishu (vendor CLIs and APIs) were added by hand for the rows I read; the same families may have missed rows I did not read.

## Q4. What share is dead (repo or skill gone), duplicate, or template?

### Takeaway
About one row in five is dead (20.5%), about one in forty duplicates a leaderboard skill (2.4%), and about nine in ten live rows come from template-like publishers (88% from repos with three or more rows). Exact duplicate bodies inside the bucket are only 0.8%.

### Cited Findings
- Dead 352 (20.5%): repo gone 171 (9.9%), skill gone or renamed with the repo present 153 (8.9%), folder without `SKILL.md` 28 (1.6%). — [sitemap_b3.tsv](sitemap_b3.tsv). Examples of missing repos: [serpdownloaders/skills](https://github.com/serpdownloaders/skills), [equinor/fusion-skills](https://github.com/equinor/fusion-skills), [mosaic/ai](https://github.com/mosaic/ai). Checked with `git ls-remote`, which printed "Repository not found".
- Excluding the 127-row serpdownloaders block, dead is 14.1% (225 of 1,591), slightly above the 11.9% of the board's worst band. — computed from the TSV
- Duplicates of leaderboard skills: 33 live rows (2.4%), 22 distinct bodies. Exact duplicates within the bucket: 11 extra rows. — [sitemap_b3.tsv](sitemap_b3.tsv)
- Templates (family column): 1,142 live rows (84%) are labelled `family` or duplicate in the TSV, that is, they take their labels from a hand-read member of a template or repo family; 142 rows are auto only; 82 are hand-read. Named template families: reason-machines (74), k2f (17), nexscope amazon (51), belt mirrors (22), nvidia/skills (177 rows from one publisher with shared `skill-card.md`/`BENCHMARK.md` structure), aws toolkit (44), sumsub (26). — [sitemap_b3.tsv](sitemap_b3.tsv)

### Inferences
- Per-family counts describe demand better than per-row counts: nvidia/skills alone supplies 13% of live rows and 62 of the 92 Docker rows.
- The dead share confirms that the registry should key on `source.repo` plus path plus content digest and should drop ids whose repo path no longer resolves.

### Gaps
- I did not recover deleted skills from git history, so dead rows have no grant labels and are excluded from every share. Some "skill gone" rows are renames (flutter/agent-plugins), whose successors are in the repo but are different ids.
- The leaderboard's `dup_of_leaderboard` check cannot see bodies hashed with the 12-character scheme in other slices, so it is a lower bound.
