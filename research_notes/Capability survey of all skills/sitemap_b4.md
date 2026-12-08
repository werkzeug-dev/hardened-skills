# Off-leaderboard skills.sh skills (sitemap bucket 4): do they differ from the leaderboard, and does revised 0.6.0 still fit?

Scope: the 1,718 `owner/repo/skillId` entries in `sitemap/bucket_4.txt`, which are in the skills.sh sitemap but not on the all-time leaderboard. They come from 261 repos. Data: `sitemap_b4.tsv`, 1,718 rows, 26 columns as briefed. Method: `git clone --depth 1 --filter=blob:limit=256k` into a sparse checkout, text copied out, clone deleted; `scan.py` and `classify2.py` copied from `all_p05/` and adapted; a post-pass `finalize.py` with family rules and hand fixes. Scratch dir: `/private/tmp/claude-501/s/638271843482/scratchpad/sm_b4/`, 96 MB, free disk about 32 GB. Nothing from any skill was run. Counts are as of 2026-12-08/09.

## How many rows and distinct bodies need each grant, and what share fits 0.5.0 versus revised 0.6.0?

### Takeaway
Of 1,566 live rows (1,564 distinct bodies), 82.4% fit revised 0.6.0 cleanly and 98.8% fit cleanly or partially. Against 0.5.0 the clean share is 44.3%. The per-row and per-body figures are almost identical, because this bucket has almost no byte-level duplication. Per family (369 families) the clean 0.6.0 share is 88.9%.

### Cited Findings
Measured on the TSV (live rows N=1,566, distinct bodies 1,564, families 369). Each cell shows rows (% of rows). Distinct-body counts are within 1 or 2 of the row counts, so I give family shares only where they differ.

Fit:
- 0.5.0: y 693 (44.3%), partial 376 (24.0%), n 497 (31.7%). Family-weighted clean: 50.9%.
- Revised 0.6.0: y 1,290 (82.4%), partial 257 (16.4%), n 19 (1.2%). Family-weighted clean: 88.9%.
- Strict 0.6.0 (a clean row whose only service route is a CLI counts as uncovered): 1,219 (77.8%). CLI brokering is worth 4.6 points per row here, against 11 on the leaderboard. Only 141 rows (9.0%) use a vendor CLI, and 51 of those are the inference-sh belt bundle.
- Excluding the 129 ara.so template rows, 0.6.0 is y 86.4%, partial 12.2%, n 1.3%, and 0.5.0 is y 47.7%.
- Averaged equally across the 215 live repos, clean 0.6.0 is 85.4% and clean 0.5.0 is 43.0%.

Grants needed (rows / distinct bodies are equal to within 2):
- No grant at all (category instruction-only): 325 (20.8%).
- `write` to the project: 956 (61.0%). Write to `$OUTPUT_DIR` only: 87 (5.6%). `output_dir` flag: 195 (12.5%), a proxy that is not comparable across slices.
- `read` beyond the project (home files): 24 (1.5%).
- `git`: read 57 (3.6%), local 171 (10.9%), push 42 (2.7%).
- `run`: project-code 161 (10.3%), install 412 (26.3%), scripts 320 (20.4%), agents 28 (1.8%).
- `tools` (named binaries): 188 (12.0%).
- `network`: public 167 (10.7%), hosts 126 (8.0%), suffix 16 (1.0%), localhost 138 (8.8%), user-typed host 7 (0.4%, all pentest playbooks).
- `browser`: isolated 97 (6.2%), session 14 (0.9%).
- `services` (any): 310 (19.8%). By route: mcp 106 (6.8%), cli 141 (9.0%), http 64 (4.1%). Write access 262 (16.7%), spend 42 (2.7%).
- `forge`: read or write 37 (2.4%), write 23 (1.5%).
- `activation: session`: 6 (0.4%, mostly hand-confirmed).

Refused needs. Any 214 (13.7%), but only 19 rows (1.2%) have a refused need as the core purpose (`n`):
- self-install 80 (5.1%): 58 are the belt `npx skills add belt-sh/cli` banner in inference-sh/skills.
- docker 55 (3.5%): flagged when `docker` or `docker-compose` is a named tool.
- daemon 30 (1.9%), transcripts 16 (1.0%), bundled-mcp 14 (0.9%).
- agent-config 7 (0.4%), hooks 6 (0.4%), devices 9 (0.6%), publish 7 (0.4%), bot-evasion 7 (0.4%), unscoped-targets 7 (0.4%).
- money-transfer 0. The 12 binance-skills-hub rows are dead.

Where the clean 0.6.0 rate drops. Partial rows by category:
- coding-workflow 126, cli-wrapper 63, api-client 25.
- Partial with no refused need: 64 rows, of which 51 are ara.so docs that tell the user to install a tool globally (`curl | sh`, `-g`, `brew install`).

Gaps from raw 0.5.0 are structural: browser, service-via-cli, service-via-http, suffix and localhost (`gap_note` column).

Source of the rule: the revised 0.6.0 vocabulary, Tables 5 to 7 of the earlier report (`reports/Capability survey of all skills.md`). The scanners are the earlier `all_p05` ones, with `classify2.py`.

### Inferences
- The leaderboard's 0.6.0 clean share per band is 81 to 94% (86.7% pooled for ranks 1001 to 9907). This bucket's 82.4% sits inside that range, at the low end. It does not extend the vocabulary's reach: the share is a little lower mainly because docker (55 rows) and global installs (51 ara.so rows) are counted as partial here. Counting `n` only, the residue is 1.2%, against about 3.2% on the leaderboard.
- Because 0.5.0 clean is 44.3% against 52.5% for the leaderboard tail, the revised vocabulary's gain here (+38 points) is larger than on the tail (+34) but of the same kind.

### Gaps
- CLI-brokering-dependent skills are few here, so this bucket cannot say more about the untested broker bet.
- Install weights do not exist for these rows, so there is no install-weighted view.

## How do these skills differ from the leaderboard (age, quality, dead, duplicate share, categories)?

### Takeaway
They are not obscure. They sit in big, young, well-starred repos: the row-weighted median repo has 1,746 stars and was created 2026-01-31, and 822 of 1,566 live rows (52%) are in repos with at least 1,000 stars. What they lack is individual installs, because they are siblings in bulk catalogues. Dead share (8.8%) is higher than the leaderboard's 5.6%, but much of that is skills removed from live repos, not repos deleted. Duplication is low.

### Cited Findings
- Population: 261 repos, 172 of them with only 1 or 2 rows. The top 10 repos hold 47.0% of rows and the top 12 hold 50.6%. The largest are alirezarezvani/claude-skills 197, reason-machines/trending-skills 130, orchestra-research/ai-research-skills 97, github/awesome-copilot 79, neolabhq/context-engineering-kit 65, inference-sh/skills 58 and anthropics/financial-services 53. (GitHub repo metadata via `gh api repos/...` for 215 live repos; `repoinfo.tsv`.)
- Age, row-weighted over live repos: 999 of 1,566 live rows (64%) are in repos created in 2026. Only 109 are in repos created since 2026-06. 132 rows (8%) are in repos last pushed before 2026-06. The median last push is 2026-11-30. The 29 archived-repo rows and 21 fork rows are small.
- Stars, row-weighted: median 1,746. Under 10 stars: 89 rows (5.7%). Under 100 stars: 429 rows (27%). At least 1,000 stars: 822 rows (52%).
- Dead: 152 of 1,718 (8.8%). Of these, 141 are skills no longer at HEAD in a repo that exists. Examples: codestable/codestable 21 (its sub-skills were folded into 5 plugin skills), anthropics/knowledge-work-plugins 12, binance/binance-skills-hub 12, alirezarezvani/claude-skills 8, yonatangross/orchestkit 7. 11 rows are in 5 repos that return 404 (camacho/ai-skills, continuedev/skills, iamzhihuix/happy-claude-skills, jk-0001/skills, styleof/superpowers). I did not try history recovery, so a few skill-gone rows may be renamed rather than deleted.
- Duplicates of leaderboard bodies (exact body hash against the corpora of all six earlier slices and the hash columns of their TSVs): 20 rows (1.3%). 13 are ilteoood/harness copies of github/awesome-copilot skills, 4 are timschoch/mattpocock-skills (a fork of mattpocock/skills, which keeps 16 more edited forks), 3 are singles. No row has the same source and name as a leaderboard row. 214 live rows (13.7%) share a skill name with some leaderboard skill, which is mostly generic names (`review`, `init`, `loop`) and is a weak signal.
- Duplicates inside this bucket: 4 rows (1,564 distinct bodies of 1,566).
- Template or catalogue families (publisher templates, so grant shares depend on a few publishers):
  - reason-machines/trending-skills: 129 live rows. All carry the same "Skill by ara.so, Daily 2026 Skills collection" template: library or tool docs written for an agent, with an installation section and code samples.
  - cheaper-inference/omniroute: 46 rows generated from `src/lib/agentSkills/generator.ts` (REST and CLI docs for a local OmniRoute server).
  - patternsdev/skills 45 (design-pattern guidance), inference-sh/skills 58 (belt CLI bundle), alirezarezvani/claude-skills 189 live (scripts-plus-guidance playbooks), anthropics/financial-services 50 (MCP-tool workflows), thinkingaiagenticengine/ae-cli 17 (one gateway CLI).
  - By the same rule as Table 8, the top-10 source share is 47% (leaderboard bands: 30 to 50%).
- Categories (live rows, auto plus hand): coding-workflow 727 (46.4%), instruction-only 325 (20.8%), api-client 160 (10.2%), cli-wrapper 142 (9.1%), doc-generation 120 (7.7%), browser 52 (3.3%), infra-cloud 17, security 17, agent-config 5, behaviour 1. The leaderboard slices defined categories differently, so only the order of magnitude compares: the tail there is "40 to 60% instruction-only", while here a coding-assistant guide that tells the agent to edit project code is its own large group.
- Vendor accounts: 19.8% of rows (leaderboard from rank 1001: about 25%, ranks 1 to 1000: 51%). Spend 2.7% (3 to 10%). That is the same direction as the tail, one step further.

### Inferences
- This bucket looks like the leaderboard's 3,801 to 8,000 bands in structure, not like the head: large template families, few vendors, little spend. Its dead share is above every band but 6,601 to 8,000.
- "Newer, less popular or delisted" is only partly true. They are recent (2026 repos), but popularity is a property of the individual skill: a 5,000-star repository can hold 100 skills nobody installed individually.

### Gaps
- No install counts exist for this bucket; `skills.sh` pages were not fetched (the repo-first match found 92.6% of entries, so the page was not needed for ambiguous cases).
- Per-skill creation dates were not measured; repo dates are used. A repo created in 2026 can hold older copied skills.

## Do any needs appear that revised 0.6.0 does not cover and the earlier report did not list?

### Takeaway
No new grant class. The extra evidence is for four existing open questions plus three small shapes the earlier report does not name: gateway or local-app services that are the skill's whole target (omniroute, ae-cli), delegation to local "bridge" MCP servers for a second model, and skills whose service is a self-hosted tool the user already runs. None needs a new top-level grant.

### Cited Findings
Greps over every file of the live skill folders (upper bounds, precision unmeasured; rows with at least one match, `needs.py`):
- curl-pipe-shell or global install (`npm -g`, `brew install`, `go install`): 171 (10.9%). Consistent with 0.6.0's `run: install` covering project dependencies only. See below.
- Sub-agents (in session): 142 (9.1%). External agent CLIs (`claude -p`, `codex exec`): 12 (0.8%).
- cron, schedulers or watch loops: 118 (7.5%), mostly tutorial CI text. Verified daemon needs: 30 rows.
- docker commands: 97 (6.2%). Docker as a named tool: 55. Matches Table 5 row 9.
- WebSearch/WebFetch: 77 (4.9%). Other-model API keys (OpenAI, Anthropic, Gemini, OpenRouter): 75 (4.8%). Matches Table 6 row 18.
- Model-weight downloads (`from_pretrained`, huggingface.co): 72 (4.6%). The ML families (orchestra-research 97 rows) assume GPUs and multi-gigabyte installs.
- SQL via connection strings (`postgres://`): 64 (4.1%). Raw TCP drivers (smtplib, psql, ssh): 20 (1.3%).
- Reads of home credential stores (`~/.aws`, `~/.ssh`, `~/.config`): 41 (2.6%).
- Physical hardware (esptool, serial, `dd if=`, arduino-cli): 6 (0.4%), for example adamlipecz/esp32-firmware-engineer and the disk-imaging forensics skill. Matches the devices refusal.
- Browser profile or cookie stores read: 5 (0.3%): himself65/finance-skills linkedin-reader and the Hindsight browser forensics skill. This is the one shape where the earlier "browser" model gives the wrong label, because it parses profile files and does not drive a browser.

Hand-read findings (sample and holdout, 99 rows):
- A local-app or gateway service that is the skill's entire subject: cheaper-inference/omniroute (46 rows; the CLI or REST API of a local OmniRoute server) and thinkingaiagenticengine/ae-cli (17 rows; a gateway CLI with a `cli-token`). 0.6.0's "service with `via: mcp`, no credentials = local app" covers MCP only. These two use `via: cli` or `via: http` to localhost, with a token the app issues. I labelled them as services with a cli or http route to localhost. That fits, but the consent line "Controls `<app>` on this computer" is written for MCP and does not name the CLI/HTTP case.
- Bridge MCP servers that call other models (wanshuiyin/auto-claude-code-research-in-sleep, 19 rows via MCP; names such as `claude-review`, `grok`, `antigravity`). That is Table 6 row 18 (second-provider delegation), here concentrated in one publisher.
- Self-hosted broker (Pact Broker, Phoenix, Qdrant, LaunchDarkly): the `{label}` host form already covers it.
- A skill whose sole function is writing the agent's memory (neolabhq `memorize` curates CLAUDE.md): a true agent-config write, correctly in the refuse list, seen 5 times as core purpose.
- Offensive-security playbooks (mukul975/anthropic-cybersecurity-skills, 15 rows live): 7 are pentest or web/API security assessments. I classed these as `unscoped-targets` with `network: user-host` and fits partial, which follows the earlier report's rule that a scoped engagement is `{target}` plus tools. The forensics rows read raw disks or browser profiles (devices refused or home reads).
- Not seen at all: money-transfer (only dead binance rows), runtime-fetched instruction loaders (the 3 nomadamas/k-skill rows are all dead), CAPTCHA tooling beyond 5 hand-verified rows.

### Inferences
- The earlier report's nine changes are enough. One wording gap: the "local app" consent rule should cover a localhost server driven by a bundled CLI, not only MCP.
- 0.6.0's `run: install` (project dependencies) leaves a large partial residue for docs skills whose first step is a global tool install. That is 51 ara.so rows plus about 120 more by grep. The question is whether a global install of a pinned tool belongs under `tools` (pinned version) rather than under the refuse list. This is the same pressure as Table 6 row 17 and should be answered in the contract text.
- Docker is again rare as a core purpose (0 to 5 rows) but frequent as an incidental mention, so Table 5 row 9 stands.

### Gaps
- The grep upper bounds were not hand-checked, except where stated.
- GPU or large-memory resource needs are not a capability, so the contract does not express them. I did not look for a place to record them.

## What share is dead, duplicate or template, and how reliable are the labels?

### Takeaway
Dead 8.8% (152 rows), exact leaderboard duplicates 1.3% (20 rows), template-driven 11% (ara.so 129 plus omniroute 46, 175 rows of 1,566). Cell error is about 8.7% for the raw classifier and about 5.7% after the family rules, with around 40 to 45% of rows having at least one wrong cell.

### Cited Findings
- Dead 152 (8.8%): 141 skill-gone, 11 repo-gone. Dead rows are one row each with `category=other` and an `UNAVAILABLE` gap note.
- Duplicate of a leaderboard body: 20 (1.3%). Duplicate of another bucket-4 body: 4.
- Template families by repo: ara.so 129, omniroute 46, patternsdev 45, belt 58, financial-services 50. Counted separately, the clean share of 0.6.0 without any template row is 86.4%.
- Label provenance: hand 99 rows (6.3% of live), family 122, auto 1,497.
- Measured error (cells compared: category, read, write, output_dir, git, run, tools, network, browser, services, access, via, forge, refused_need, both fit verdicts; 16 cells per row):
  - Seeded stratified sample, 54 rows read by hand (seed 20261209; strata by category): the raw classifier had 75 of 864 cells wrong (8.7%), and 21 of 54 rows (39%) had at least one wrong cell. Systematic errors, now handled by rules: library-docs skills labelled as api-client services (supermemory, dspy, daily-stock); `agent-config` and `bundled-mcp` flagged because the skill's Install section names `.agents/skills` or a plugin MCP; browser-forensics skills labelled browser; MCP-dependent skills with no detected service (launchdarkly, flowstudio, financial-services); advisory cloud skills with services (alirezarezvani aws/azure/gcloud); placeholder hosts (`evil.com`, `billing.internal`).
  - Holdout of 45 fresh rows (seed 777), read after the rules: about 41 of 720 cells wrong (5.7%), and 20 of 45 rows (44%) with at least one error. I counted these by eye while reading, so treat the 5.7% as approximate (range 4 to 8%).
  - After the holdout I added more rules (omniroute and ae-cli families, agent-config and bot-evasion tightening, library-docs rule, offensive-security labelling, docker flagging). Those later rules were not re-measured on a third sample. The reported error is therefore for a slightly earlier version of the classifier.
- Cell-error carried by the headline figures: fit verdict columns are derived from the other cells, so about 5 to 9% of fits could shift; the clean-0.6.0 estimate is 82% with a plausible range of 78 to 86%.

### Inferences
- The residual error is mostly in `services`, `category` and `refused_need`, the same columns the earlier slices found weakest.

### Gaps
- No second reader; no inter-rater check (the earlier report's open question 8 stands).
- `output_dir`, `read`, `write` and `run: project-code` are proxies and not comparable to other slices.

## Further notes for the report writer

### Takeaway
The bucket confirms the leaderboard conclusions with no new grant, and shows that the unlisted tail is dominated by coding-assistant guidance.

### Cited Findings
- Entries missing from the repo: 128 of 1,718 entries (7.5%) could not be matched to a SKILL.md at HEAD, and 24 had no SKILL.md in the located folder, so 152 are dead in total.
- Top publishers by live rows: alirezarezvani/claude-skills 189, reason-machines/trending-skills 129, orchestra-research/ai-research-skills 97, github/awesome-copilot 76, neolabhq/context-engineering-kit 65, inference-sh/skills 58, anthropics/financial-services 50, cheaper-inference/omniroute 46, patternsdev/skills 45 (`family` column).
- Service ids with the most rows: inference.sh 51, omniroute 45, context7 18, ae 17, grok, antigravity and claude-review 16 each, launchdarkly 13, aws 11.
- Sources: skills.sh sitemap (`https://skills.sh/sitemap.xml`, the earlier report's description), GitHub repository metadata from the GitHub REST API, and the 261 repositories themselves.

### Inferences
- Registry design: the registry key `source.repo + path + digest` works for this bucket. 9% of entries point at paths that no longer exist at HEAD.

### Gaps
- None beyond those above.
