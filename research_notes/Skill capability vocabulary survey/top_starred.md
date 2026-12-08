# Capability needs of the most-starred Agent Skill repositories on GitHub (2026-12-08)

Scope: the ~50 GitHub repositories with the most stars whose main content is Agent Skills (`SKILL.md`),
read against the `capabilities` vocabulary of contract draft 0.5.0 (`contract/0.5.0/README.md`,
§ Capabilities through § Outward actions and credentials, plus § Abstract actions) and the proposed
generalized grants (`services`, `tools`, `output`, `browser`, `preview`, `network: localhost`, host
suffixes, collapsed `git`/`forge`, sub-agents inheriting grants, a memory-file grant, own hashed
scripts). Companion data: `top_starred.tsv` in this folder, one row per distinct skill (8,707 rows).

Method:
- **Repository discovery (2026-12-08).** Eleven GitHub repository searches were sorted by stars:
  `topic:agent-skills`, `topic:claude-skills`, `topic:claude-code-skills`, `topic:agent-skill`,
  `topic:skill-md`, `topic:anthropic-skills`, `topic:codex-skills`, `topic:skills topic:claude-code`, and
  keyword searches. Together they returned 821 unique repositories. For the top 300, `SKILL.md` files
  were counted through the git-trees API; 269 contained at least one. Each repository was then judged by
  hand on whether skills are its main content. A few known names were checked directly
  (`openai/skills`, `anthropics/knowledge-work-plugins`, `anthropics/financial-services`,
  `vercel-labs/agent-skills`).
- **Reading.** Every repository was shallow-cloned (`--depth 1`, hooks disabled, no LFS) into
  `scratchpad/clones/<owner>__<repo>/`. Nothing was installed or executed.
- **Scanning.** A static scanner (`scratchpad/scan_stars/scan.py`, run with `python3 -I`) extracted
  binaries from shell fences and inline code, URL hosts, credential-like environment variables, MCP
  references, install commands, git and gh verbs, agent-config writes, output directories, browser,
  localhost, background-process, sub-agent and web-search mentions, and bundled code files. Mirrored
  copies of a skill inside one repository (`.agents/`, `.cursor/`, `docs/<lang>/`, plugin copies) were
  deduplicated by frontmatter `name`, and test fixtures were dropped. `derive.py` mapped the results to
  the requested columns.
- **Deep reading.** 55 skills from 17 repositories were read in full and override the scanner rows. In
  the TSV, `gap_note` starts with `DEEP:` for these and with `auto-scan` for the rest.
- **Prior coverage.** Skills already analysed in `top_skills_1_35.md` and `top_skills_36_100.md`
  (mattpocock/skills, obra/superpowers mirrors, anthropics/skills, taste-skill, vercel-labs/agent-skills)
  were only scanned here.

Accuracy caveat: auto-scan rows are keyword heuristics. They over-count `network: hosts`,
`installs_software`, `background_process` and `agent_config: settings` (a mention is not a need), and
under-count credentialed services that are named only in prose. Use the per-repository and deep-read
numbers for conclusions and the per-skill totals only for orders of magnitude.

## Q0. Which are the ~50 most-starred skill repositories?

### Takeaway
Stars are concentrated in a few coding-methodology and behaviour repositories. mattpocock/skills,
obra/superpowers, ECC, the Karpathy guidelines, ponytail and anthropics/skills each have more than 200k
stars. The list then splits into small single-skill repositories (30 of 50 have 1–30 skills) and six
mega-collections that hold 80% of all skills (6,920 of 8,707).

### Cited Findings
Ranked by stars (GitHub API, 2026-12-08). "Skills" counts distinct skill names after deduplication.
"Last commit" is the latest commit on the default branch.

| # | Repo | Stars | Skills | Last commit | Kind |
|---|---|---|---|---|---|
| 1 | [morluto/rea](https://github.com/morluto/rea) | 493,579 | 7 (1 shipped) | 2026-12-08 | MCP-backed reverse-engineering skill |
| 2 | [mattpocock/skills](https://github.com/mattpocock/skills) | 342,801 | 40 | 2026-12-08 | coding workflow |
| 3 | [obra/superpowers](https://github.com/obra/superpowers) | 334,971 | 15 | 2026-11-03 | coding methodology |
| 4 | [affaan-m/ECC](https://github.com/affaan-m/ECC) | 319,424 | 331 | 2026-11-20 | harness config pack (skills, hooks, agents) |
| 5 | [multica-ai/andrej-karpathy-skills](https://github.com/multica-ai/andrej-karpathy-skills) | 239,455 | 1 | 2026-04-20 | behaviour |
| 6 | [DietrichGebert/ponytail](https://github.com/DietrichGebert/ponytail) | 207,207 | 6 | 2026-11-22 | behaviour |
| 7 | [anthropics/skills](https://github.com/anthropics/skills) | 205,865 | 20 | 2026-12-04 | documents / examples |
| 8 | [nextlevelbuilder/ui-ux-pro-max-skill](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill) | 161,126 | 7 | 2026-12-08 | design |
| 9 | [garrytan/gstack](https://github.com/garrytan/gstack) | 142,924 | 72 | 2026-12-08 | ship/QA/browser workflow suite |
| 10 | [Leonxlnx/taste-skill](https://github.com/Leonxlnx/taste-skill) | 127,128 | 1 | 2026-11-26 | design + browser |
| 11 | [JuliusBrussee/caveman](https://github.com/JuliusBrussee/caveman) | 125,620 | 22 | 2026-12-08 | behaviour + vendor product |
| 12 | [pbakaus/impeccable](https://github.com/pbakaus/impeccable) | 124,043 | 2 | 2026-12-08 | design + live browser |
| 13 | [addyosmani/agent-skills](https://github.com/addyosmani/agent-skills) | 123,535 | 26 | 2026-12-03 | coding workflow |
| 14 | [tt-a1i/archify](https://github.com/tt-a1i/archify) | 106,264 | 6 | 2026-12-08 | diagrams |
| 15 | [Egonex-AI/Understand-Anything](https://github.com/Egonex-AI/Understand-Anything) | 95,903 | 9 | 2026-12-08 | code knowledge graph |
| 16 | [cloudflare/security-audit-skill](https://github.com/cloudflare/security-audit-skill) | 83,344 | 1 | 2026-09-14 | security audit |
| 17 | [hugohe3/ppt-master](https://github.com/hugohe3/ppt-master) | 83,291 | 1 | 2026-12-07 | PPTX generation |
| 18 | [mvanhorn/last30days-skill](https://github.com/mvanhorn/last30days-skill) | 82,344 | 1 | 2026-12-07 | social research API client |
| 19 | [ComposioHQ/awesome-claude-skills](https://github.com/ComposioHQ/awesome-claude-skills) | 81,260 | 864 | 2026-07-24 | 832 Rube-MCP app automations + list |
| 20 | [cathrynlavery/diagram-design](https://github.com/cathrynlavery/diagram-design) | 80,751 | 1 | 2026-12-08 | diagrams |
| 21 | [blader/humanizer](https://github.com/blader/humanizer) | 78,371 | 1 | 2026-11-19 | prose editing |
| 22 | [Nutlope/hallmark](https://github.com/Nutlope/hallmark) | 68,587 | 1 | 2026-11-11 | web design |
| 23 | [ayghri/i-have-adhd](https://github.com/ayghri/i-have-adhd) | 65,516 | 1 | 2026-12-08 | behaviour |
| 24 | [coreyhaines31/marketingskills](https://github.com/coreyhaines31/marketingskills) | 65,204 | 53 | 2026-12-06 | marketing |
| 25 | [emilkowalski/skills](https://github.com/emilkowalski/skills) | 63,767 | 22 | 2026-12-08 | design/animation |
| 26 | [Imbad0202/academic-research-skills](https://github.com/Imbad0202/academic-research-skills) | 60,076 | 5 | 2026-12-08 | academic writing |
| 27 | [K-Dense-AI/scientific-agent-skills](https://github.com/K-Dense-AI/scientific-agent-skills) | 59,974 | 177 | 2026-12-07 | science APIs/libraries |
| 28 | [obsidianmd/obsidian-skills](https://github.com/obsidianmd/obsidian-skills) | 57,373 | 7 | 2026-11-26 | file formats/CLI |
| 29 | [Yuan1z0825/nature-skills](https://github.com/Yuan1z0825/nature-skills) | 56,608 | 25 | 2026-12-08 | scientific writing/figures |
| 30 | [sickn33/agentic-awesome-skills](https://github.com/sickn33/agentic-awesome-skills) | 51,140 | 3,357 | 2026-12-08 | aggregator |
| 31 | [zhaoxuya520/reverse-skill](https://github.com/zhaoxuya520/reverse-skill) | 45,948 | 89 | 2026-11-14 | RE/pentest |
| 32 | [wshobson/agents](https://github.com/wshobson/agents) | 43,353 | 185 | 2026-12-08 | plugin collection |
| 33 | [Donchitos/Claude-Code-Game-Studios](https://github.com/Donchitos/Claude-Code-Game-Studios) | 42,605 | 78 | 2026-11-09 | `.claude/` project template |
| 34 | [github/awesome-copilot](https://github.com/github/awesome-copilot) | 41,950 | 493 | 2026-12-08 | community collection |
| 35 | [anthropics/financial-services](https://github.com/anthropics/financial-services) | 41,748 | 64 | 2026-11-30 | finance plugins |
| 36 | [alchaincyf/nuwa-skill](https://github.com/alchaincyf/nuwa-skill) | 40,014 | 16 | 2026-12-08 | persona "perspective" skills |
| 37 | [virgiliojr94/book-to-skill](https://github.com/virgiliojr94/book-to-skill) | 40,010 | 1 | 2026-12-08 | skill generator |
| 38 | [anthropics/knowledge-work-plugins](https://github.com/anthropics/knowledge-work-plugins) | 37,744 | 245 | 2026-12-08 | knowledge-work plugins |
| 39 | [mukul975/Anthropic-Cybersecurity-Skills](https://github.com/mukul975/Anthropic-Cybersecurity-Skills) | 37,295 | 818 | 2026-08-31 | security (generated) |
| 40 | [elementalsouls/Claude-BugHunter](https://github.com/elementalsouls/Claude-BugHunter) | 36,692 | 85 | 2026-12-08 | bug bounty |
| 41 | [vercel-labs/agent-skills](https://github.com/vercel-labs/agent-skills) | 35,666 | 9 | 2026-11-20 | Vercel/React |
| 42 | [AgriciDaniel/claude-seo](https://github.com/AgriciDaniel/claude-seo) | 35,164 | 35 | 2026-12-01 | SEO |
| 43 | [davila7/claude-code-templates](https://github.com/davila7/claude-code-templates) | 34,906 | 914 | 2026-12-08 | registry/aggregator |
| 44 | [zarazhangrui/frontend-slides](https://github.com/zarazhangrui/frontend-slides) | 34,101 | 1 | 2026-06-23 | HTML slides |
| 45 | [alchaincyf/huashu-design](https://github.com/alchaincyf/huashu-design) | 31,919 | 1 | 2026-12-08 | HTML design/video |
| 46 | [op7418/guizang-ppt-skill](https://github.com/op7418/guizang-ppt-skill) | 31,080 | 1 | 2026-10-30 | HTML slides |
| 47 | [alirezarezvani/claude-skills](https://github.com/alirezarezvani/claude-skills) | 31,071 | 474 | 2026-12-03 | collection |
| 48 | [wheresryan22/anatomy](https://github.com/wheresryan22/anatomy) | 30,857 | 1 | 2026-10-18 | isometric illustrations |
| 49 | [openai/skills](https://github.com/openai/skills) | 29,391 | 43 | 2026-06-24 | Codex skills catalog |
| 50 | [phuryn/pm-skills](https://github.com/phuryn/pm-skills) | 28,629 | 72 | 2026-11-08 | product management |

- Just below the cut: OthmanAdi/planning-with-files (28,438), JimLiu/baoyu-skills (28,305), heydamir/unslop
  (27,737), EveryInc/compound-engineering-plugin (26,366), google/skills (25,813) — GitHub search,
  2026-12-08.
- Excluded despite high stars and some `SKILL.md`, because skills are not the main content:
  - harnesses: openclaw (395,864; 137 SKILL.md), NousResearch/hermes-agent (269,284), paperclip;
  - products with a skill: firecrawl, Graphify-Labs/graphify, browser-use, Panniantong/Agent-Reach
    (Python CLI), career-ops, heygen-com/hyperframes (covered in `top_skills_1_35.md`), vercel-labs/skills
    (the `npx skills` CLI);
  - checklists that happen to contain SKILL.md: thedaviddias/Front-End-Checklist (393 SKILL.md);
  - anthropics/claude-plugins-official, covered in `top_plugins.md`.
- One of the top 20 is a template with a "requires" declaration:
  [Composio skills](https://github.com/ComposioHQ/awesome-claude-skills/blob/HEAD/composio-skills/basin-automation/SKILL.md)
  declare `requires: mcp: [rube]` in frontmatter (832 skills).
- Repository mirrors inflate several repos. impeccable ships the same skill under `.agent/`, `.pi/`,
  `.hermes/`, `.github/` and `cursor-plugin/`; caveman under `skills/` and `plugins/`; ECC under
  `docs/<lang>/`, `.kiro/`, `.agents/` and `.cursor/`. sickn33 carries 3,285 and 3,260 SKILL.md in two
  plugin copies. See the clones; counts are after deduplication.

### Inferences
- In the star ranking, the top is single-skill or small "how to work" repositories. The install
  ranking's top is dominated by vendor CLIs and mirror repos.
- 6 of 50 repositories are mega-collections (more than 400 skills each). Most of their skills are
  generated or copied, so they dominate per-skill counts without being what users star. Statistics
  below are therefore reported for three populations: all 8,707 skills; the **core** 1,787 skills from
  the 44 non-mega repositories; and 55 deep-read skills.

### Gaps
- GitHub code search (`filename:SKILL.md`) cannot sort by stars, so repositories without skill topics
  or keywords could be missed. Spot checks (openai/skills, Anthropic plugin repos) found only 3 that the
  topic search had missed.
- The "main content is skills" judgement is manual. ECC, Understand-Anything, caveman and impeccable
  ship skills plus hooks, MCP servers, proxies or native engines.
- morluto/rea's 493k stars rank it first. Whether that number is organic was not investigated.

## Q1. How does the star-ranked population differ from the install-ranked one?

### Takeaway
Yes: more coding workflow and behaviour, far fewer vendor CLIs.
- Install ranks 36–100: 54 of 65 entries are "vendor CLI/MCP with the user's account"
  (`top_skills_36_100.md` Q2).
- Star-ranked core: only 15.7% of skills (280 of 1,787) need a credentialed service. 38% are
  instruction-only and 17% coding workflow.
- The leaderboard's sources barely overlap with the star list: 4 of 16 leaderboard source repos appear
  in the star top 50. The mirrors holding most leaderboard installs have 4–41 stars.

### Cited Findings
- Leaderboard sources (skills.sh top 100, from `top_skills_1_35.md`) and their stars on 2026-12-08:
  - in the star top 50: mattpocock/skills 342,808, anthropics/skills 205,868, leonxlnx/taste-skill
    127,134, vercel-labs/agent-skills 35,668;
  - not in it: heygen-com/hyperframes 97,510 (excluded as a product), vercel-labs/agent-browser 55,875
    (a browser CLI), remotion-dev/skills 9,008, microsoft/azure-skills 1,700, designed-by-ai/skills 56,
    flowkit-labs/skills 54, 101-skills/superpowers 41, skills-shell/superpowers 9,
    magentosh/superpowers 7, gencraft-labs/skills 5, qu-skills/superpowers 4;
  - not on GitHub: open.feishu.cn (Lark, 26 entries) and uizze.sh.

  Sources: GitHub API and [skills.sh](https://skills.sh/).
- Category mix, star-ranked core (1,787 skills, `top_starred.tsv`): instruction-only 38%,
  coding-workflow 17%, other 13%, api-client 9%, doc-generation 8%, browser 6%, agent-config 4%,
  cli-wrapper 3%, infra-cloud 2%.
- Category mix over all 8,707 skills (mega-collections included): instruction-only 30%, api-client 19%
  (776 of them Composio Rube automations), coding-workflow 14%, doc-generation 10%.
- Install ranks 36–100: "Vendor CLI or MCP holding the user's own credentials … 54 [of 65]"; "Pure
  instructions … 3 (+3 stubs)"; run project code ~8 (`top_skills_36_100.md` Q2).
- Five of the top 25 star repos are pure **behaviour** skills: karpathy-guidelines, ponytail, caveman,
  i-have-adhd, humanizer. Together they hold about 715k stars. None appears in the install top 100.
  - [karpathy SKILL.md](https://github.com/multica-ai/andrej-karpathy-skills/blob/HEAD/skills/karpathy-guidelines/SKILL.md)
  - [ponytail](https://github.com/DietrichGebert/ponytail/blob/HEAD/skills/ponytail/SKILL.md)
  - [caveman](https://github.com/JuliusBrussee/caveman/blob/HEAD/skills/caveman/SKILL.md)
  - [i-have-adhd](https://github.com/ayghri/i-have-adhd/blob/HEAD/skills/i-have-adhd/SKILL.md)
  - [humanizer](https://github.com/blader/humanizer/blob/HEAD/SKILL.md)
- Design/visual-output skills are a large star cluster without an install-ranked equivalent outside
  taste: ui-ux-pro-max, impeccable, archify, diagram-design, hallmark, frontend-slides, huashu-design,
  guizang-ppt, anatomy, ppt-master, emilkowalski. They need **bundled scripts + an output directory +
  often a headless browser for screenshots**.
- Star-ranked core still has a long tail of credentialed services. Single repositories with many API
  keys:
  - [last30days](https://github.com/mvanhorn/last30days-skill/blob/HEAD/skills/last30days/SKILL.md):
    ScrapeCreators, X, xAI, Perplexity, Exa, Brave, Serper, Reddit;
  - K-Dense scientific skills: 48 skills with credential env vars (OPENROUTER, OPENAI, HF_TOKEN, NCBI…).
- Frontmatter actually used in the core: `allowed-tools` in 292 of 1,787 skills; `hooks` in 6 core
  skills (9 in all); `requires.mcp` in 832 (Composio). sickn33 labels 3,454 skills `risk: critical`,
  2,518 `risk: safe`, 296 `risk: offensive` (frontmatter scan, `fm.py`).

### Inferences
- Stars measure what developers want to show off or adopt as a working style (methodology,
  behaviour, design taste). Installs measure what vendors push through `npx skills add`. A vocabulary
  tuned only to installs would over-index on `services`. One tuned only to stars would over-index on
  repo-local coding grants and miss the vendor long tail.
- The star population needs fewer service grants per skill but more **local** affordances:
  - run my own bundled script: 325 core SKILL.md bodies reference `$SKILL_DIR`, `<skill-dir>`,
    `CLAUDE_PLUGIN_ROOT`, `~/.claude/skills/` or `scripts/` invocations;
  - write an artifact to an output directory;
  - screenshot or preview HTML;
  - keep cross-project state.

### Gaps
- No per-skill install counts exist for most star-ranked skills, so the two populations cannot be
  weighted against each other.

## Q2. Counts for each current grant and each proposed generalized grant

### Takeaway
Heuristic counts over the 1,787 core skills, with the deep-read sample as a check:
- The current vocabulary's repo-centric grants are used sparingly: `git` push 2%, `forge` write 1.5%,
  `run: project-code` 21%.
- The proposed grants with most demand are:
  - `tools: [bin]` (31%);
  - own bundled scripts (16% bundle code; 18% of SKILL.md reference their own script path);
  - `services` (16%);
  - `output` (16%);
  - `network: localhost` / `preview` (14%).
- `browser` is needed by 7% of the core, 22% of the deep-read sample, and 35 of 50 repositories.

### Cited Findings
Counts are skills needing the grant. "Repos" is the number of the 50 repositories with at least one
skill needing it. Source: `top_starred.tsv` + `stats.py`.

| Grant (current or proposed) | Core 1,787 | All 8,707 | Deep 55 | Repos /50 |
|---|---|---|---|---|
| instruction-only (no grant beyond reading) | 679 (38%) | 2,653 (30%) | 11 | 35 |
| `write` repo paths | 456 (26%) | 1,936 (22%) | 12 | 40 |
| `git: read` only | 74 (4%) | 240 | 10 | 20 |
| `git` local history (`branch`/`commit`/`rewrite`/`worktree`) | 100 (6%) | 446 | 1 | 22 |
| `git: push` | 37 (2%) | 112 | 2 | 21 |
| `forge: *:read` | 38 (2%) | 101 | 1 | 17 |
| `forge: *:write` | 26 (1.5%) | 67 | 3 | 17 |
| `run: project-code` | 372 (21%) | 1,523 (17%) | 8 | 35 |
| `commands` / proposed `tools: [bin]` | 553 (31%) | 3,152 (36%) | 32 | 43 |
| `network` hosts (excluding doc links) | 338 (19%) | 3,199 | 15 | 37 |
| `network: public` | 292 (16%) | 745 | 9 | 33 |
| `network: localhost` / `preview` | 253 (14%) | 1,053 | 7 | 33 |
| `web: search` | 171 (10%) | 415 | 10 | 31 |
| `mcp` (any) | 123 (7%) | 1,451 (Composio) | 6 | 30 |
| `run: agents` / sub-agents | 128 (7%) | 431 | 6 | 32 |
| proposed `services` (credentialed CLI/API/MCP) | 280 (16%) | 2,088 (24%) | 25 | 40 |
| — `services` write | 169 (9%) | 1,713 | 5 | 31 |
| — `services` spend | 97 (5%) | 393 | 5 | 22 |
| installs software (outside project deps) | 351 (20%)* | 1,819 | 9 | 38 |
| proposed `output: [dir]` | 278 (16%) | 1,576 | 16 | 40 |
| proposed `browser` | 119 (7%) | 477 | 12 | 35 |
| background process | 134 (7.5%)* | 493 | 8 | 32 |
| agent config: memory files (write) | 12 (0.7%) | 55 | 2 | 12 |
| agent config: settings/hooks | 131 (7%)* | 208 | 5 | 24 |
| bundled scripts (own code in skill dir) | 285 (16%) | 1,865 (21%) | 30 | 40 |
| `$HOME` paths referenced | 236 (13%)* | 814 | — | 34 |

\* = most noisy heuristic. Agent config/settings: 62 of the 131 are
[Claude-Code-Game-Studios](https://github.com/Donchitos/Claude-Code-Game-Studios/blob/HEAD/.claude/skills/gate-check/SKILL.md),
whose skills live in `.claude/skills` and read and run `.claude/docs` and `.claude/scripts`.

- `fits_current_vocab` (core): y 857 (48%), partial 218 (12%), n 712 (40%). Deep-read sample: y 14,
  partial 13, n 28 (51%).
- Pattern counts in SKILL.md bodies (core / all) — `own.py`:
  - own-script reference: 325 / 936;
  - `.claude/` path: 260 / 522;
  - mentions CLAUDE.md or AGENTS.md: 107 / 295;
  - AskUserQuestion or explicit confirm: 159 / 250;
  - `git push`: 23 / 58;
  - `git worktree`: 15 / 38;
  - deploy commands (`vercel deploy`, `fly deploy`, `wrangler deploy`, `terraform apply`…): 15 / 83;
  - package publish: 3 / 11;
  - browser cookies or profile: 21 / 61;
  - `curl | sh`: 9 / 26;
  - cron or scheduled runs: 53 / 164.
- Git verbs in the core (skill mentions): diff 72, rev-parse 71, log 67, clone 56, commit 42, status 39,
  push 38, branch 33, merge 30, add 29, fetch 25, checkout 24, worktree 23, reset 10, stash 8, rebase 3,
  cherry-pick 1.
- gh/glab verbs in the core (top): `gh auth status` 24, `gh pr view` 24, `gh repo view` 19,
  `glab repo view` 14, `glab mr view` 13, `gh api` 12, `gh issue list` 11, `gh issue create` 9,
  `gh issue comment` 8, `gh search code` 6, `gh pr create` 5, `gh pr merge` 4, `gh release create` 3.
- `allowed-tools` already work as a de-facto `tools: [bin]`:
  - impeccable: `Bash(npx impeccable *)` and its own launcher
    ([SKILL.md](https://github.com/pbakaus/impeccable/blob/HEAD/.agent/skills/impeccable/SKILL.md));
  - gstack: `Bash(~/.claude/skills/gstack/bin/gstack-skill-load:*)` on most skills
    ([ship](https://github.com/garrytan/gstack/blob/HEAD/ship/SKILL.md)).

  Over all skills, 389 `allowed-tools` entries are `Bash(pattern)` and 234 are bare `Bash`.

### Inferences
- **Collapsing `git` to read|local|push is supported.**
  - `rebase` appears 3 times in 1,787 core skills and `cherry-pick` once.
  - `worktree` (23) is used by orchestration suites (gstack, superpowers, wshobson) together with
    branch/commit, never alone.
  - Fine-grained `branch` vs `commit` vs `rewrite` is not something authors distinguish.
- **Collapsing `forge` to read|write is supported.** The verbs split cleanly into view/list/search
  (read) and create/comment/edit/merge (write). `gh auth status` (24) is the most common call, because
  authors check for credentials first.
- `glab` shows up 14 times. Forge grants must stay forge-neutral.
- `gh search code` (6) reaches beyond "the repository's own forge project". This also appeared in
  `top_plugins.md`.
- `tools: [bin]` beats `run: project-code` in the star population (31% vs 21%). Most CLI use is a named
  tool, not the project's own build: python3, node, npx package, ffmpeg, playwright, yt-dlp, codex.
- Own bundled scripts are the single most common "partial fit". The current workaround is a pattern
  like `python3 **`, which is effectively any Python. Allowing hashed `$SKILL_DIR` scripts to run under
  the skill's grants would turn ~16–18% of core skills from partial to clean fits.

### Gaps
- Read vs write for `services` and headless vs session for `browser` could not be split automatically.
  They were split only in the deep-read rows.
- Host-suffix need could not be counted. Hosts are extracted literally, and tenant hosts
  (`<x>.supabase.co`, `*.myshopify.com`) appear mostly as placeholders.

## Q3. Which needs remain uncovered, and which proposed grants are unnecessary?

### Takeaway
Most needs map to the proposed grants. Nine needs in the star population have **no** proposed grant
(listed first under Cited Findings). Of the proposals:
- **essential:** `services` (with spend), own hashed scripts, `output`, `browser` (with headless and
  session clearly separated), `preview`/localhost;
- **needed but small:** the memory-file grant (0.7%);
- **adequate as simplifications:** collapsed `git`/`forge`;
- **least needed:** host suffixes.

### Cited Findings
Needs the proposals do not cover:
1. **Frontmatter harness hooks installed by a skill.** gstack `careful`/`freeze`/`guard` declare
   `hooks: PreToolUse` on Bash/Edit/Write that run the skill's own script. Taste and three davila7
   skills do the same.
   - [careful](https://github.com/garrytan/gstack/blob/HEAD/careful/SKILL.md),
     [freeze](https://github.com/garrytan/gstack/blob/HEAD/freeze/SKILL.md)
   - These hooks are *restrictive*: they block destructive commands or edits outside a directory.
2. **Cross-project persistent state shared by a suite.** gstack keeps `~/.gstack/projects/<slug>`
   learnings, retros, context-save, config and a security log, shared by all 72 skills
   ([learn](https://github.com/garrytan/gstack/blob/HEAD/learn/SKILL.md)). huashu-design's `learn.py`
   keeps user preferences across projects. last30days keeps `~/.config/last30days/.env` and a SQLite
   library
   ([SKILL.md](https://github.com/mvanhorn/last30days-skill/blob/HEAD/skills/last30days/SKILL.md)).
   `$SKILL_STATE` is per skill identity, so a 72-skill suite cannot share it.
3. **Nested agent CLIs.**
   - gstack `codex` runs the OpenAI Codex CLI with the user's login as a "second opinion"
     ([codex](https://github.com/garrytan/gstack/blob/HEAD/codex/SKILL.md)).
   - caveman-compress shells out to `claude`/`codex`/`opencode` or a provider API to rewrite a file
     ([caveman-compress](https://github.com/JuliusBrussee/caveman/blob/HEAD/skills/caveman-compress/SKILL.md)).

   This is neither `run: agents` (in-session) nor a plain service.
4. **The user's real browser session, and sharing it.**
   - gstack `browse` prefers driving the user's real logged-in browser (via the Aside app). It asks once
     per run before mutating actions on non-local hosts
     ([browse](https://github.com/garrytan/gstack/blob/HEAD/browse/SKILL.md)).
   - `setup-browser-cookies` imports cookies from the user's Chromium profile into a headless session
     ([setup-browser-cookies](https://github.com/garrytan/gstack/blob/HEAD/setup-browser-cookies/SKILL.md)).
   - `pair-agent` shares the browser with a *remote* agent
     ([pair-agent](https://github.com/garrytan/gstack/blob/HEAD/pair-agent/SKILL.md)).
   - last30days reads reddit and X cookies on opt-in.
5. **Deploy/production actions.** gstack `land-and-deploy` merges and deploys with fly, vercel or heroku
   ([land-and-deploy](https://github.com/garrytan/gstack/blob/HEAD/land-and-deploy/SKILL.md)).
   frontend-slides offers deploying the deck to Vercel
   ([SKILL.md](https://github.com/zarazhangrui/frontend-slides/blob/HEAD/SKILL.md)). 15 core / 83 total
   skills mention deploy commands. The contract says "deploying and changing cloud resources have no
   capability in 0.5.0" (`contract/0.5.0/README.md`).
6. **Dynamic meta-MCP tools.** Composio's 832 skills tell the agent to call `RUBE_SEARCH_TOOLS` and then
   execute whatever toolkit action it returns, through one server added as `https://rube.app/mcp`
   ([basin-automation](https://github.com/ComposioHQ/awesome-claude-skills/blob/HEAD/composio-skills/basin-automation/SKILL.md)).
   `mcp: server/tool` (no wildcards) cannot scope which *app* is touched.
7. **Writing into the skill's own directory.** Understand-Anything's dashboard runs `npm install` and a
   build inside the plugin directory, then `npx vite --host 127.0.0.1`
   ([understand-dashboard](https://github.com/Egonex-AI/Understand-Anything/blob/HEAD/understand-anything-plugin/skills/understand-dashboard/SKILL.md)).
   The contract: `$SKILL_DIR` is "always readable, never writable".
8. **Operator-supplied paths outside the repository.** REA analyses apps, binaries and firmware anywhere
   on disk and may run them for runtime evidence
   ([reverse-engineer-anything](https://github.com/morluto/rea/blob/HEAD/.agents/skills/reverse-engineer-anything/SKILL.md)).
   `$USER_HOME` reads must be named in the manifest.
9. **Reading the harness's own transcripts/state.** caveman-stats and caveman-learn read agent session
   logs to measure token sinks, then propose CLAUDE.md trims
   ([caveman-learn](https://github.com/JuliusBrussee/caveman/blob/HEAD/skills/caveman-learn/SKILL.md)).
   "Harness state" is a forbidden target.

Evidence on the proposed grants:
- `services` is needed by deep-read examples with *user-held keys* (not MCP):
  - last30days (8 providers);
  - hallmark: `TOGETHER_API_KEY`, paid image comps
    ([SKILL.md](https://github.com/Nutlope/hallmark/blob/HEAD/skills/hallmark/SKILL.md));
  - ui-ux-pro-max design: Gemini/Atlas/MuAPI logo generation;
  - ppt-master: image and TTS keys in `.env`, `scripts/image_gen.py`
    ([SKILL.md](https://github.com/hugohe3/ppt-master/blob/HEAD/skills/ppt-master/SKILL.md));
  - Understand-Anything figma: a Figma personal token.

  Spend applies to 5 of the deep-read 55 and 97 core skills.
- Own scripts:
  - archify: "Every command goes through this Skill's wrapper, `bin/archify-pr.mjs`"
    ([archify-pr](https://github.com/tt-a1i/archify/blob/HEAD/archify-pr/SKILL.md));
  - hallmark: `node <skill-dir>/scripts/sloplint.mjs`;
  - ui-ux-pro-max: `python3 scripts/search.py`;
  - ppt-master: `python3 "${SKILL_DIR}/scripts/…"`;
  - Understand-Anything: `python3 "<SKILL_DIR>/merge-knowledge-graph.py"`.
- Output directory: archify and diagram-design write standalone HTML; ppt-master writes
  `projects/<name>/`; Understand-Anything writes `.understand-anything/`; cloudflare security-audit
  writes `scratch/`; last30days writes `~/Documents/Last30Days`, **outside** the repo.
- Preview: frontend-slides "Use `open [filename].html` to launch in browser" (12 core skills use `open`
  for previews). The contract treats desktop opening as "an escape, not a command".
- Sub-agents:
  - cloudflare security-audit requires `research` and `general` delegated agents with
    "write-isolation" boundaries
    ([SKILL.md](https://github.com/cloudflare/security-audit-skill/blob/HEAD/skills/security-audit/SKILL.md));
  - cavecrew routes to three bundled sub-agent presets
    ([cavecrew](https://github.com/JuliusBrussee/caveman/blob/HEAD/skills/cavecrew/SKILL.md));
  - gstack ship/review list `Agent`.
- Cloudflare's skill itself specifies a sandbox for target code that matches the isolated profile: "no
  external network …, an empty environment populated from an explicit allowlist …, a read-only target
  and toolchain …, write only inside its assigned `scratch/` directory, … resource limits"
  ([SKILL.md](https://github.com/cloudflare/security-audit-skill/blob/HEAD/skills/security-audit/SKILL.md)).
- Memory files:
  - caveman-compress overwrites CLAUDE.md (keeping a backup);
  - caveman-learn trims CLAUDE.md with per-edit consent.

  Only 12 core skills write memory files. 107 *read* CLAUDE.md/AGENTS.md (conventions).
- Self-declared risk labels exist: sickn33's `risk: safe|critical|offensive|none|unknown` on 6,600+
  skills.

### Inferences
- **Add** (not yet proposed):
  - **(a)** A **suite state** scope: `$SKILL_STATE` keyed by `source.repo` (or a declared `suite`)
    rather than by skill. gstack, huashu-design and last30days all keep state across projects, and
    gstack shares it across 72 skills.
  - **(b)** **Restrictive hooks** as a grant class. A skill-declared PreToolUse check that can only
    *deny* is safe to allow and is a popular feature (careful/freeze/guard). A permissive hook would be
    `agent_config: settings` and should stay out.
  - **(c)** A **`services` entry for agent CLIs/model providers** (`services: openai-codex:spend`).
    Alternatively, count nested agent CLIs as `run: agents` with spend.
  - **(d)** **Operator-supplied paths**, read-only, chosen at run time by the user (a file picker
    semantics), for RE and document tools that work on files outside the repo.
- **Clarify, not add:**
  - meta-MCP servers like Rube need `services: <app>` scoping enforced by the server's own
    connection model, or a rule that a dynamic "execute any tool" MCP tool is always outward per call;
  - deploy stays out of scope, but frontend-slides and gstack show where `services: vercel:write`
    would land.
- **Unnecessary or low value in this population:**
  - host suffixes: no deep-read skill needed one, and tenant hosts appear only as placeholders;
  - `git: rewrite` as a separate value: rebase 3, cherry-pick 1;
  - forge sub-resource values (`issues:` vs `pulls:`): authors use both or neither.
- **`browser` needs two clearly different values:**
  - `headless`: harness-provided, private profile. Used by hallmark, huashu-design, frontend-slides
    PDF, ppt-master review, gstack's own Chromium.
  - `session`: the user's real logged-in browser, every mutating action confirmed. Used by gstack
    browse/Aside, impeccable live mode, setup-browser-cookies.

  Cookie import into headless is the dangerous middle ground. It should be expressed as `session`, not
  allowed as a file read.

### Gaps
- Whether harnesses can broker a nested agent CLI (codex, claude) the way they broker MCP was not
  investigated.
- The noisy heuristics (installs, background, settings) were not hand-verified beyond the 55 deep
  rows.

## Q4. Behaviour skills (caveman, ponytail, karpathy-guidelines, i-have-adhd, humanizer): what do they need?

### Takeaway
As skills, nothing: they are pure instructions and fit today's vocabulary with zero grants.
- Everything that makes them "always on" lives *outside* the skill, in plugin hooks:
  - SessionStart/UserPromptSubmit inject the mode;
  - SubagentStart propagates it to sub-agents;
  - a flag file in `~/.claude` persists it.
- The vocabulary therefore needs no grant for them. What they need is a **harness feature**: "this
  skill is active for the whole session, including sub-agents", plus a tiny per-skill state bit.

### Cited Findings
- caveman's core skill is text rules only: "Every response, whole session, until user says 'stop
  caveman'"
  ([SKILL.md](https://github.com/JuliusBrussee/caveman/blob/HEAD/skills/caveman/SKILL.md)).
  - Status is relayed from a hook: "Relay the hook's `Caveman mode: <mode>` value when present".
  - Without hooks it reports "(not tracked by this host)".
  - The hook writes `~/.claude/.caveman-active`, `.caveman-sessions/` and `.caveman-history.jsonl`
    ([caveman-mode-tracker.js](https://github.com/JuliusBrussee/caveman/blob/HEAD/src/hooks/caveman-mode-tracker.js)).
- ponytail ships `SessionStart`, `SubagentStart` and `UserPromptSubmit` hooks that load
  `ponytail-activate.js` / `ponytail-subagent.js`, plus a `~/.claude/.ponytail-active` flag and
  statusline scripts
  ([claude-codex-hooks.json](https://github.com/DietrichGebert/ponytail/blob/HEAD/hooks/claude-codex-hooks.json)).
  This very research session received a SubagentStart injection reading "PONYTAIL MODE ACTIVE"
  (observed in this run's context).
- i-have-adhd ships per-harness persistence: Copilot `hooks.json`, an OpenCode plugin, Gemini/Qwen
  extension manifests
  ([repo tree](https://github.com/ayghri/i-have-adhd/tree/HEAD/com.github.copilot/hooks)).
- karpathy-guidelines ships the same text three ways: as a skill, as `CLAUDE.md` and as a Cursor rule
  ([repo](https://github.com/multica-ai/andrej-karpathy-skills)). It is a memory file in disguise.
- humanizer edits text the user supplies
  ([SKILL.md](https://github.com/blader/humanizer/blob/HEAD/SKILL.md)). At most it needs `write` on
  that one file.
- The behaviour repos grow product skills that do need grants:
  - caveman-setup wires an app through the Caveman Cloud gateway and puts `CAVE_API_KEY` in `.env`
    ([caveman-setup](https://github.com/JuliusBrussee/caveman/blob/HEAD/skills/caveman-setup/SKILL.md));
  - caveman-manage and caveman-optimize use the vendor MCP or CLI with a logged-in identity;
  - caveman-compress rewrites CLAUDE.md via an LLM;
  - ponytail-audit/review/debt are read-only (`git grep`, `git blame`).

### Inferences
- Behaviour skills fit `context: conversation` with no capabilities. Two needs remain, both harness
  features rather than permissions:
  - **(1) session-scoped activation that survives compaction and reaches sub-agents.** This is why
    authors write SessionStart/SubagentStart hooks.
  - **(2) a mode bit.** `$SKILL_STATE` covers it, if the harness exposes it to the hook-less
    activation path.
- A contract field like `activation: session` (harness re-injects the skill each turn and into
  sub-agents) would remove the main reason these repos ship hooks and write to `~/.claude`. That is
  cheaper and safer than a hooks grant.
- The inherit-grants rule for sub-agents matters here too. A behaviour skill propagated into a
  sub-agent should add instructions only and no grants.
- "Memory file" behaviour skills (karpathy as CLAUDE.md) suggest the memory-file grant is mostly about
  *installing* guidance. That is a one-time user action, not a run-time capability.

### Gaps
- Whether `activation: session` can be enforced consistently across harnesses (Claude Code, Codex,
  Copilot, OpenCode, Cursor all have different hook events) was not checked beyond the hook manifests
  these repos ship.
