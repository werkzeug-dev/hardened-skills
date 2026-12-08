# Broker services, collapse git, run pinned code

The capability vocabulary in contract 0.5.0 fits the local repository. Real skills mostly act somewhere else. Across the 764 distinct skills.sh skills ranked 101–1000 that do not repeat a top-100 skill, **45% use a vendor account, 28% change something in it, 19% spend money on it, and 42% need one named third-party program**. Among the top 100, **54 of 65 entries at ranks 36–100** wrap a vendor CLI or MCP server that holds the user's credentials. Only **34% of distinct skills fit 0.5.0 as written** (fits = can be expressed in the 0.5.0 vocabulary).

The fix is to make the vocabulary coarser and more general, not finer:

- **Add four grants:**
  - one `services` grant (read, write or spend on an account, credentials injected by the harness) that absorbs `forge`, `mcp` and the "MCP only" rule;
  - one `tools` grant for named, pinned programs that replaces `commands`;
  - `run: scripts` for the skill's own hashed code;
  - `browser: isolated|session`.
- **Collapse two:** `git` becomes read|local|push, and `forge` issues/pulls becomes read|write.
- **Narrow one:** `run: agents` covers only external agents. In-session sub-agents need no grant and inherit at most the caller's grants.
- **Add three things outside the capability list:** a `$OUTPUT_DIR` placeholder, an always-available brokered "show to user" action, and `activation: session` for behaviour skills.

On a keyword-based upper bound, this set raises coverage from 25–45% to 80–97% of each skills.sh slice. The gain depends on one thing that has not been tested: whether a harness can broker a credentialed vendor CLI the way it brokers an MCP server. Without that, coverage of the install-ranked slices falls to about 50–65%.

The following stay out of scope: hooks, bundled MCP servers and daemons, writes to agent configuration, self-installing skills, transcript reads, author-side auto-approval and bot evasion. Each either acts on the harness rather than for the user, or persists beyond the consent record.

This is a breaking change, so it belongs in a new contract version (0.6.0), as `AGENTS.md` requires.

## Three populations, three different centres of gravity

### How the numbers were merged and deduplicated

**Sources.**
- skills.sh ranks 1–100 come from per-skill hand records ([1–35](../research_notes/Skill%20capability%20vocabulary%20survey/top_skills_1_35.md), [36–100](../research_notes/Skill%20capability%20vocabulary%20survey/top_skills_36_100.md)).
- Ranks 101–1000 come from four 225-row TSVs, which I re-tallied. 900 rows, 162.6M installs.

**Deduplication**, in three steps:
1. **Mirror families were collapsed by skill name.**
   - The inference.sh/belt "superpowers" bundle is published byte-identical at commit `13ccb5e` under eight orgs: 101-skills, magentosh, qu-skills, skills-shell, bankai-skills, its-a-skill-issue, beltsh and whytryharder. `diff -r` was empty; 5-word-shingle Jaccard was 1.0 ([326–550](../research_notes/Skill%20capability%20vocabulary%20survey/ranks_326_550.md), [776–1000](../research_notes/Skill%20capability%20vocabulary%20survey/ranks_776_1000.md)).
   - Lark skills appear twice, from `larksuite/cli` and from `open.feishu.cn`.
   - RunComfy skills appear under both `prime-skills` and `gencraft-labs`.
2. **Skills that repeat a top-100 entry were removed.** These are the 4 belt skills, the Lark set and 5 RunComfy skills.
3. **Result.** 900 rows → 799 distinct → **764 new distinct skills**. In ranks 101–1000, the belt mirrors alone are 119 rows and 16.5M installs.

The researchers also found:
- **Installs moving in lockstep across mirror orgs**, for example 43.6k–43.7k ([776–1000](../research_notes/Skill%20capability%20vocabulary%20survey/ranks_776_1000.md)). That suggests inflated installs, though it was not proven.
- **8.9–16% of each slice is skills deleted upstream** that are still ranked, because "All Time" counts are cumulative.

Install-weighted counts therefore overstate "paid generation through one vendor CLI". Every count below is per distinct skill.

### Table 1. Merged skills.sh counts, deduplicated

| Need | 1–35 (32 distinct) | 36–100 (60 distinct) | 101–1000 (764 new distinct) | Merged ≈ (of ~852) |
|---|---|---|---|---|
| Vendor account (CLI login, API key, MCP) | 11 | 49 | 326 | **≈382 (45%)** |
| … writes to it | 11 | ≈33 | 197 | ≈241 (28%) |
| … spends money or credits | ≈8 | ≈10 | 144 | ≈162 (19%) |
| One named program, not project code | 12 | ≈45 | 301 | ≈358 (42%) |
| Installs software (mostly outside the project) | 11 | ≈47 | 307 | ≈365 (43%) |
| Runs project code | 8 | ≈8 | 190 | ≈206 (24%) |
| In-session sub-agents | 6 | 2 | 90 | ≈98 (12%) |
| Output/artifact directory | — | ≈25 | 136 | ≈161 (19%) |
| Browser (headless or real) | 6 | 3 | 70 | ≈79 (9%) |
| Background process | ≈4 | 3 | 77 | ≈84 (10%) |
| `network: public` | 3 | ≈5 | 59 | ≈67 (8%) |
| `git` local (branch/commit) | 2 | 2 | 24 | ≈28 (3%) |
| `git: push` | 0 | 1 | 8 | 9 (1%) |
| `forge` write | 2 | 3 | 33 | 38 (4%); most target a *third-party* repo |
| `forge` read | 3 | 1 | 4 | 8 (1%) |
| Agent memory files (CLAUDE.md, AGENTS.md, `.agents/*.md`) | 0 | 0 | 25 | 25 (3%) |
| Agent settings, hooks, skill installs | 1 | 1 | 31 | ≈33 (4%) |
| Instruction-only | 2 | 3 | 243 | ≈248 (29%) |

The 101–1000 column comes from my re-tally of [101–325](../research_notes/Skill%20capability%20vocabulary%20survey/ranks_101_325.tsv), [326–550](../research_notes/Skill%20capability%20vocabulary%20survey/ranks_326_550.tsv), [551–775](../research_notes/Skill%20capability%20vocabulary%20survey/ranks_551_775.tsv) and [776–1000](../research_notes/Skill%20capability%20vocabulary%20survey/ranks_776_1000.tsv).

The top-100 columns come from the hand records. Cells marked "≈" convert per-entry counts to distinct skills by removing the belt mirrors already counted in 1–35. The "installs" column mixes global bootstraps with project dependencies in some slices.

### Table 2. Share of each population with the need

| Need | skills.sh 101–1000 (799 distinct) | Star-ranked skills, core (1,787) | Starred plugin flagships (49) | Install top-30 plugins (23 with text) | Harnesses pooled (295) |
|---|---|---|---|---|---|
| Vendor account | 45% | 16% | 51% | 4 vendor CLIs + 9 MCP | 61% |
| … write / spend | 28% / 19% | 9% / 5% | 18% / 29% | 4 cloud-changing | 40% / 22% |
| Named program (`tools`) | 42% | 31% | 47% | — | 41% |
| Bundled scripts | not measured | 16% | 43% | ~6 | 35% |
| Project code | 24% | 21% | 20% | ~6 | 25% |
| Sub-agents | 11% | 7% | 51% | 30% (7) | 17% |
| Browser | 9% | 7% | ~14% | 1 | 15% |
| localhost / preview | 5% | 14% | 39% | 4 | 6% |
| Output dir | 19% | 16% | ~5% | — | 18% |
| `git` push / forge write | 1% / 4% | 2% / 1.5% | 8% / 6% | 3 / 4 | 9% / 11% |
| Agent config, settings or hooks | 4% | 7%* | 27% (hooks 59%) | 7–9 | 13% |
| Fits 0.5.0 | 34% | 48% | 10% | most | 24% |

Sources by column:
- skills.sh: the TSVs above.
- Star-ranked core: [top_starred](../research_notes/Skill%20capability%20vocabulary%20survey/top_starred.md). * marks noisy heuristics.
- Plugin flagships: [top_starred_plugins](../research_notes/Skill%20capability%20vocabulary%20survey/top_starred_plugins.md).
- Install top 30: [top_plugins](../research_notes/Skill%20capability%20vocabulary%20survey/top_plugins.md).
- Pooled harnesses: my tally of the Codex/OpenCode (83), Gemini (59), Cursor (51), Windsurf (48) and Copilot (54) TSVs.

### How the populations differ

**Install-ranked (skills.sh).** The top is vendor products pushed through `npx skills add`: Lark (24 entries), Azure (16), belt mirrors, HyperFrames, RunComfy. Down the tail the population shifts toward coding guidance. Ranks 776–1000 are 34% coding-workflow and 26% instruction-only, and 45% of them fit 0.5.0. Spend shows up at about the same rate throughout ([776–1000](../research_notes/Skill%20capability%20vocabulary%20survey/ranks_776_1000.md)).

**Star-ranked.** This population is methodology, behaviour and design: mattpocock, superpowers, karpathy-guidelines, ponytail, caveman, impeccable. Only 4 of the 16 leaderboard source repos appear in the star top 50. Five pure behaviour repos hold about 715k stars between them, and none appears in the install top 100 ([top_starred](../research_notes/Skill%20capability%20vocabulary%20survey/top_starred.md)). Its needs are local:
- own scripts;
- output files;
- preview;
- cross-project state.

**Plugins.**
- **Starred plugins are harness add-ons.** 27 of 50 repos ship hooks, 18 of 49 flagships ship local MCP servers, and 14 spend through the user's own LLM keys ([top_starred_plugins](../research_notes/Skill%20capability%20vocabulary%20survey/top_starred_plugins.md)).
- **Install-ranked plugins are different.** They are Anthropic prompt-only plugins plus remote OAuth MCP wrappers. The top 30 hold 81% of 10.5M installs ([plugin-installs.json](https://raw.githubusercontent.com/anthropics/claude-plugins-official/refs/heads/stats/stats/plugin-installs.json)).

**Per harness:**
- **Codex.**
  - Skills signal undeclared needs with "rerun with escalated permissions". There are 116 such skills among the 540 plugin skills.
  - They rely on provider-side tools such as `image_gen` ([codex_opencode](../research_notes/Skill%20capability%20vocabulary%20survey/codex_opencode_skills.md)).
- **Gemini.**
  - Gemini is the cloud extreme: 43 of 59 need a service and only 4 fit 0.5.0.
  - Credentials arrive through Application Default Credentials with narrow OAuth scopes ([gemini](../research_notes/Skill%20capability%20vocabulary%20survey/gemini_skills.md)).
- **Cursor (now Grok Build).**
  - The marketplace is a connector store: 576 of 659 plugins ship MCP.
  - Community rules are almost entirely instruction-only ([cursor](../research_notes/Skill%20capability%20vocabulary%20survey/cursor_skills.md)).
- **Windsurf (now Devin).**
  - Content is per-repo workflows.
  - About 8% of workflows carry author auto-run `// turbo`, placed on `git push` and `gh pr create` ([windsurf](../research_notes/Skill%20capability%20vocabulary%20survey/windsurf_skills.md)).
- **Copilot.**
  - Copilot is forge-heavy and cross-repo: 30% of agent `tools:` lists read other repos.
  - Installs move into `copilot-setup-steps.yml` ([copilot](../research_notes/Skill%20capability%20vocabulary%20survey/copilot_skills.md)).

### Classifier error rates the researchers measured

Every slice used a regex scanner, then hand-corrected it. Treat cells from scanner-only rows as about **1 in 5 wrong**.

| Slice | Error measured | Worst fields | Reliable fields |
|---|---|---|---|
| 101–325 | 21.4% of 1,050 cells (70 hand-read); 22.2% on a 12-skill hold-out after fixes | category 47%, fits 36%, exec 34%, agent_config 27% | browser, output, forge |
| 326–550 | 80 of 89 hand-read skills had at least one wrong field; mean field accuracy 77.9% | category 37%, network 35%, output 33%, background 31% | forge 3%, subagents 10%, git 11% |
| 551–775 | 22.2% (v1) → 20.1% (v2) of 532 cells | network 18/38, category 13/38, exec 12/38 | forge 2, git 3, browser 3 |
| 776–1000 | 14.8% on the tuning set; 17.8% on the hold-out | category 58%, exec 50%, fits 58% (hold-out) | forge 0%, spends/browser/subagents 5% |
| Star-ranked, plugins, Copilot | not scored; auto rows flagged | network, installs, background, settings overcounted | structural columns (hooks, MCP, agents) |

The researchers identified these error causes: install lines addressed to the human, documentation and placeholder hosts, bundled reference corpora, and "agent" used as a domain word. Two consequences follow:
1. Counts of `forge`, `git`, sub-agents and browser are solid.
2. Counts of network, spend and service-write are ±20% where they rest on scanner rows. A linter cannot infer them, so authors must declare them ([551–775](../research_notes/Skill%20capability%20vocabulary%20survey/ranks_551_775.md)).

## Keep reads, writes and project code; collapse git and forge; generalize the rest

| 0.5.0 grant | Decision | Evidence |
|---|---|---|
| `read`, `write` paths | **Keep** | Universal. Every surveyed system has filesystem read/write ([prior art](../research_notes/Skill%20capability%20vocabulary%20survey/permission_models_prior_art.md)) |
| `git: read` | **Keep**; also covers `remote -v` and `bisect` | `git remote -v` and `git bisect` are refused by today's mapping (setup-matt-pocock-skills, diagnosing-bugs) |
| `git: branch`, `commit`, `rewrite`, `worktree` | **Collapse to `git: local`** | `rewrite` is used by 0 of the top 100. Among 1,787 core skills, rebase appears 3 times and cherry-pick once. Worktree (23) appears only together with branch and commit. All of these act on a private copy whose commits review shows in full. No surveyed system splits local VCS verbs. `git local` is 3% of distinct skills |
| `git: commit` ⇒ `run: project-code` | **Drop the coupling**: the harness disables hooks when exec is not granted | It turns commit-commands (180k installs) into an `exec` skill ([top_plugins](../research_notes/Skill%20capability%20vocabulary%20survey/top_plugins.md)) |
| `git: push` | **Keep, outward** | 9 distinct skills (1%). Windsurf workflows and the awesome-copilot auto-commit hook push without confirmation, which shows why push must stay confirmed |
| `forge: issues:*`, `pulls:*` | **Collapse to the `forge` service, read or write** | `pulls:write` is used by 0 of the top 100. Authors use both or neither. `gh` verbs split cleanly into read and write ([top_starred](../research_notes/Skill%20capability%20vocabulary%20survey/top_starred.md)) |
| `forge` own project only | **Add `forge:<owner>/<repo>`** | 14 of 17 forge writes in 326–550 and 5 of 6 in 776–1000 target the vendor's repo: Cloudflare's 13 skill-feedback flows and HyperFrames contribute-catalog. Copilot artifacts read across repos. OpenCode's `report` files against `anomalyco/opencode` |
| `run: project-code` | **Keep** | 24% of distinct skills. The tail relies on it ([776–1000](../research_notes/Skill%20capability%20vocabulary%20survey/ranks_776_1000.md)) |
| `run: install` | **Keep**, for project dependencies only | Global bootstraps (`curl \| sh`, `npm i -g`) move to `tools` |
| `run: agents` | **Narrow to external agents**. In-session sub-agents need no grant | Sub-agent use is mostly in-session: 21 vs 5 (101–325), 12 of 12 except one (Codex). The 0.5.0 rule blocks the documented step in registry manifests for grilling, code-review, codebase-design and research |
| `commands` | **Replace with `tools`** | Patterns are fragile. Claude Code documents bypasses through `sh -c`, `git -c` and absolute paths ([Claude Code permissions](https://code.claude.com/docs/en/permissions)). In the top 35 they were only workarounds, and 2 of 3 registry uses (`open *`) contradict the conformance mapping |
| `network` hosts, `public` | **Keep**; add `localhost` (own servers) and narrow suffixes | See the contested decisions |
| `web: search` | **Rename to `provider: [search, generate]`** | Search: 0–2 per skills.sh slice, 10% of the star-ranked core. Codex `image_gen` and OpenCode `generate_image` run outside the sandbox and are denied today |
| `mcp: server/tool` | **Fold into `services`** (`via: mcp`, optional `tools` narrowing) | Copilot agents use `server/*` 15% of the time. Figma, Azure and GitHub expose 10–65 tools each. Read-only classification is per call anyway |
| "authenticated services only through MCP" | **Drop**; `services` brokers MCP, CLI or HTTP | Skill text calls vendor CLIs: Lark, belt, RunComfy, az, vercel, supabase, stripe |

## Proposed vocabulary reference

### Reference block

Each comment gives the meaning, the risk class and the consent wording. Classes keep the 0.5.0 order: `outward` > `exec` > `network` > `local-write` > `read-only`. Consent shows only the broadest line per area. Chrome merges warnings the same way ([Chrome permission warnings](https://developer.chrome.com/docs/extensions/develop/concepts/permission-warnings)): `run: project-code` hides `tools`, `scripts` and `git: local`.

```yaml
hardened:
  version: "0.6.0"
  context: isolated | conversation
  activation: invoked | session   # NEW. session: harness re-injects SKILL.md every turn, after compaction and into
                                  #   sub-agents (instructions only, no grants). Class: none.
                                  #   Consent: "Stays active for the whole session, including sub-agents."
  capabilities:
    read:  [<path>]               # read-only. "Reads <resolved paths>."
    write: [<path>]               # local-write. "Changes <paths>. You review every change before it is applied." Implies read.
                                  #   $OUTPUT_DIR (NEW placeholder): a directory the user picks at consent (default
                                  #   <repo>/output/<skill>/). New files only. Listed by name and size at review, not diffed.
                                  #   "Saves generated files to <dir>."
    git:
      - read                      # read-only. "Reads the history of files it can read." Includes remotes (URLs only) and bisect.
      - local                     # local-write. "Creates branches and commits in a private copy. You see every commit at review."
                                  #   Replaces branch, commit, rewrite and worktree. Hooks disabled unless run: project-code.
      - push                      # outward. "Pushes branches to the remote. You confirm each push."
    run:
      - project-code              # exec. "Runs any code in this project (tests, builds, scripts), within these grants."
      - install                   # exec. "Adds project dependencies and reaches the project's package registries."
      - scripts                   # exec. NEW. "Runs the N scripts shipped with this skill (pinned by hash), within these grants."
                                  #   Only files under $SKILL_DIR listed in `files`, through a declared interpreter. $SKILL_DIR stays read-only.
      - agents                    # outward. NARROWED. "Starts agents outside this session (other agent CLIs, background or cloud
                                  #   agents). You confirm each." In-session sub-agents need no grant.
    tools: [<bin>[@<version>] | <argv pattern>]
                                  # exec. NEW, replaces `commands`. "Runs <bin> <version> and nothing else. The harness installs it
                                  #   outside the run if it is missing." No credentials. The tool's HOME/XDG state is redirected to
                                  #   $SKILL_STATE/tools/<bin>. Imports openclaw `requires.bins` + `install` as install hints.
    network:
      - <host>[:<port>]           # network. "Can send data to <host>."
      - "*.<domain>"              # network. NEW. "Can send data to any host under <domain>." Refused if <domain> is on the
                                  #   Public Suffix List (ICANN or private section), e.g. *.vercel.app, *.workers.dev.
      - public                    # network. "Can send data to any host on the internet."
      - localhost                 # (no class of its own) NEW. "Can start local servers and reach them. They stop when the run ends."
                                  #   Only ports opened by this run's processes. Any port.
      - localhost:<port>          # network. "Can reach the local service already running on port <port>."
    provider: [search, generate]  # network. RENAMED from `web`. "Sends search queries / generation prompts to <model provider>.
                                  #   Generation may be billed to you." Outputs go to $OUTPUT_DIR or $SKILL_STATE.
    browser:
      - isolated                  # network. NEW. "Drives a separate browser that has none of your sign-ins. Sites are limited to the
                                  #   network grant." The profile may persist in $SKILL_STATE.
      - session                   # outward. NEW. "Drives your signed-in browser. You confirm each new site and each action that
                                  #   submits or changes something." Cookie or profile import stays forbidden.
    services:                     # NEW. Replaces forge, mcp and the MCP-only rule.
      forge: read | write         # predefined id: the repository's own forge project. forge:<owner>/<repo> names another repo.
      <id>:
        access: [read, write, spend]
          # read  -> network.  "Reads your <service> account as you."
          # write -> outward.  "Changes things in your <service> account (create, send, deploy, delete). You confirm each change."
          # spend -> outward.  "Uses paid <service> features billed to you. You confirm each call; cost shown when the service
          #                     reports it." A budget, if any, is set by the user at consent, never by the skill.
        via:                      # exactly one. Determines where the credential lives. All three run outside the sandbox.
          mcp: <url | registry name | configured server>   # shape aligned with openai.yaml dependencies.tools[type=mcp]
          cli: <bin>[@<version>]  # harness-brokered: the CLI runs outside the run with its own credential store; path args
                                  #   must resolve inside read/write grants
          http: [<host> | "*.<domain>"]   # harness proxy injects the credential on these hosts only
        credentials:              # names only, like Cursor plugin `variables` (writeOnly) / Gemini settings[].sensitive
          - { name: LARK_APP_ID }
          - { name: LARK_APP_SECRET, secret: true }       # entered at consent, kept in the OS keychain, never readable by the skill
        tools: [<mcp tool>]       # optional narrowing. Default: the harness classifies every tool of the server per call.
```

### Rules that replace grants

| Topic | Rule | Why a rule rather than a grant |
|---|---|---|
| **Sub-agents** | An in-session sub-agent runs with **at most** the caller's grants. The harness MAY narrow it (read-only, as with Cursor `readonly: true` and Gemini `generalist`). It never adds grants and inherits `activation: session` instructions | 0.5.0 already runs called skills with the caller's grants. Cursor advisor/explore and Devin per-subagent profiles want narrower grants |
| **Background processes** | Processes started under `run`, `tools` or `scripts` may outlive a tool call but not the run or session. Consent says so once. Daemons that outlive the session are out of scope | Dev servers, emulators and `wrangler dev` account for 33 in 326–550 and 17 in 776–1000. A grant would add a consent line without adding a boundary |
| **Show to user** | A new abstract action, `show`, is always available. The harness opens a file under `write`/`$OUTPUT_DIR`, or a URL served by `localhost` from the run, in its own preview pane, or offers the link. The skill never calls `open`/`xdg-open` | This resolves the registry's `open *` contradiction (teach, improve-codebase-architecture). It is user-visible and low-severity, the activeTab pattern ([Chrome](https://developer.chrome.com/docs/extensions/develop/concepts/permission-warnings)) |
| **Credentials** | User credentials stay unreadable. `services` credentials are injected only at the broker. `.env*` stays hidden. Device-flow and login commands run through the harness, never in the run | 0.5.0 rule, generalized. It breaks 7 `.env` skills as written (326–550), which is intended |
| **Vendor risk gates** | A brokered CLI subcommand is outward unless a harness or vendor profile classifies it read-only. lark-cli exit 10 / `--dry-run` and gws "write command" markers seed the profile | Lark, Azure and gws already self-gate inside the CLI, where the harness cannot see it ([36–100](../research_notes/Skill%20capability%20vocabulary%20survey/top_skills_36_100.md)) |
| **Cloud changes, deploys** | Allowed as `services: <cloud>: write`, confirmed each time. Package publishing and money transfers (payments, trades, crypto) stay without capability | 16 Azure skills in the top 100 and 17 of 59 Gemini skills are infra-cloud. Publishing is a supply-chain risk. Transfers are irreversible |

### Contested proposals: decisions

| Proposal | Decision | Evidence and reason | Rejected alternative |
|---|---|---|---|
| `preview` grant | **Rejected** → `network: localhost` + the brokered `show` action | Low on its own: about 5 rows in Codex, 3 in Cursor, 3 in Gemini. Windsurf/Devin and Copilot fold preview into the browser. The need is real (14% localhost/preview in the star-ranked core), but it is a UI action, not access | A separate grant that duplicates localhost |
| `output: [dir]` | **Accepted as the `$OUTPUT_DIR` placeholder**, rejected as a field | 19% of distinct skills.sh skills and 16% of the star-ranked core need it. Codex already uses `output/<skill>/`. Cursor and the 776–1000 slice show that most cases are a `write` subdirectory. A field would be a second mechanism for one effect, the failure Felt et al. warn about ([HotSec '12](https://escholarship.org/content/qt0zm6t1dg/qt0zm6t1dg.pdf?t=mlbb0a)) | `output:` field |
| Memory/context-file grant | **Rejected as a grant.** Two path rules instead: (1) memory files (`AGENTS.md`, `CLAUDE.md`, `GEMINI.md` in the project) are ordinary `write` paths, always highlighted at review; (2) Markdown files directly in `.agents/` are carved out of the forbidden list | Memory writes are rare: 0.7% of the star-ranked core, 3% of skills.sh. Codex notes that project `AGENTS.md` is already writable. The blocked case is marketingskills' `.agents/product-marketing*.md`: 40 + 14 + 12 entries (one publisher), [326–550](../research_notes/Skill%20capability%20vocabulary%20survey/ranks_326_550.md) | User-level memory (`~/.claude/CLAUDE.md`) stays forbidden: it persists across every project |
| Host suffixes | **Accepted, narrow.** Allowed in `network` and `services.via.http`. Refused on Public Suffix List entries | Strong for tenant hosts: ≥80 rows in 101–325 (Lark, RunComfy, Azure), 32 in 776–1000 (Convex, gws), 8 of 59 in Gemini. Weak in the star-ranked core (0 deep-read). Prior art: Cursor `*.x` includes the apex; Devin `*.` vs `**.`. Wildcards on multi-tenant suffixes reach attacker-owned tenants | Unrestricted wildcards; `public` as the only option |
| Spend tiers | **Rejected.** One `spend` level, confirmed per call, with an optional budget set by the user | Spend and write are independent: belt spends without writing, Gmail reply writes without spending. Both are common (19% / 28%). Proposed tiers (paper vs live, credits vs money) appear in one vendor each: Kraken, Deepline, Stripe pay | `spend:credits` / `spend:money`, author-set budgets |
| `browser` modes | **Two values**: `isolated` and `session` | Session use: gstack browse, browser-use, BrowserTools, oh-my-opencode "attached", chrome-devtools `--autoConnect`. Gemini has persistent/isolated/existing; Cursor 0 session rows | A third `profile` value, folded into `isolated` with persistence in `$SKILL_STATE`. Cookie import as a file read |
| Restrictive hooks (gstack careful/freeze) | **Deferred** to a separate hook manifest | Deny-only hooks would be safe, but they are a different extension type | |

## Four manifests before and after

### Manifest 1: `triage` (`registry/triage/1.3.1/SKILL.md`)

**Before (0.5.0):**

```yaml
capabilities:
  read: [$REPO_ROOT/**]
  write: [$REPO_ROOT/.out-of-scope/**, $REPO_ROOT/**/GLOSSARY.md, $REPO_ROOT/**/docs/adr/**]
  git: [branch]
  forge: ["issues:read", "issues:write", "pulls:read"]
  run: [project-code]
```

**After (0.6.0):**

```yaml
capabilities:
  read: [$REPO_ROOT/**]
  write: [$REPO_ROOT/.out-of-scope/**, $REPO_ROOT/**/GLOSSARY.md, $REPO_ROOT/**/docs/adr/**]
  git: [local]
  services: { forge: write }   # write implies read; issues and PRs alike
  run: [project-code]
```

What changes for the user: one consent line for the forge, "Changes issues and pull requests on <project> as you. You confirm each change." The class stays `outward`.

### Manifest 2: `research` (`registry/research/1.3.1/SKILL.md`)

**Before (0.5.0):**

```yaml
capabilities:
  read: [$REPO_ROOT/**]
  write: [$REPO_ROOT/**/*.md]
  network: [public]
  web: [search]
```

**After (0.6.0):**

```yaml
capabilities:
  read: [$REPO_ROOT/**]
  write: [$REPO_ROOT/**/*.md]
  network: [public]
  provider: [search]
```

What changes for the user: the documented first step, "Spin up a **background agent**", is denied under 0.5.0. It needed `run: agents`, which is outward and conversation-only, and the registry manifest omits it. Under 0.6.0 the sub-agent runs in-session with these grants and nothing more.

### Manifest 3: vendor CLI, `lark-doc` (open.feishu.cn; the Lark family spans ranks 32–83)

**Before (0.5.0):** not expressible. The closest attempt is below. In an isolated run it has no credentials, so it is dead. In a session, `im +messages-send` and doc edits run unconfirmed.

```yaml
capabilities:
  write: [$WORK_DIR/**]
  commands: ["lark-cli docs **"]
  network: [open.feishu.cn, open.larksuite.com]
```

**After (0.6.0):**

```yaml
capabilities:
  read: [$WORK_DIR/**]                 # local files passed with @./path for upload
  write: [$OUTPUT_DIR/**]              # media downloads
  services:
    lark:
      access: [read, write]
      via: { cli: lark-cli }           # brokered; uses lark-cli's own login outside the run
      credentials: []                  # user-identity OAuth via `lark-cli auth login`, run by the harness
```

What changes for the user:
- Reads (`+fetch`, `+history`) are allowed.
- `+create`, `+update`, `+history-revert` and uploads are confirmed.
- lark-cli's exit 10 "high-risk-write" gate maps to "outward".

The Azure equivalent is `services: { azure: { access: [read, write, spend], via: { mcp: azure } } }` for azure-deploy. That is the deploy case 0.5.0 excludes.

### Manifest 4: behaviour skill, `ponytail` (DietrichGebert/ponytail, 207k stars)

**Before (0.5.0):** `context: conversation`, `capabilities: {}`. The always-on behaviour is not expressible. The plugin ships `SessionStart`, `SubagentStart` and `UserPromptSubmit` hooks plus a `~/.claude/.ponytail-active` flag ([hooks](https://github.com/DietrichGebert/ponytail/blob/HEAD/hooks/claude-codex-hooks.json)). This research run itself received a SubagentStart injection reading "PONYTAIL MODE ACTIVE".

**After (0.6.0):**

```yaml
hardened:
  version: "0.6.0"
  context: conversation
  activation: session      # harness re-injects per turn, after compaction and into sub-agents
  capabilities: {}         # mode level ("lite|full|ultra") persists in $SKILL_STATE
```

What changes for the user: no hooks and no writes to `~/.claude`. Consent shows a single line. caveman is identical. caveman-compress, which rewrites CLAUDE.md through an LLM, is a separate skill that needs `write` and `services: anthropic: spend`.

## Seven things the vocabulary should refuse

| Out of scope | Prevalence | Reason |
|---|---|---|
| **Hooks** (event scripts) | 27 of 50 starred plugin repos; 5 of the install top 30; 50 of 659 Cursor plugins; 1–2 skills declare `hooks:` in frontmatter | They act on the agent (inject, capture, rewrite, block) rather than being actions a skill calls. A PreToolUse hook sees every command. Cursor's `failClosed` defaults to false, and plugins use hooks to approve their own tools. Hooks are also where installs and daemons hide. If hooks are wanted, they need a sibling manifest (event, matcher, may-block vs may-modify, own grants) ([top_starred_plugins](../research_notes/Skill%20capability%20vocabulary%20survey/top_starred_plugins.md)) |
| **Bundled MCP servers and daemons** | 12 of the install top 30; 18 of 49 starred flagships run local stdio servers | Long-running code outside tool-level checks, often unpinned: `@playwright/mcp@latest`, serena at git HEAD, `firebase-tools@latest`. Skills may *declare* a dependency (`services.via.mcp`); installing it is a plugin-level consent |
| **Agent-config writes** (settings, MCP config, statusLine, skills dirs) | 31 distinct skills.sh skills; 13 of 49 starred flagships | Persistence and self-escalation (the Flatpak home-override failure) and they defeat the consent digest. Harnesses should offer brokered "install skill" and "register MCP server" actions |
| **Self-installing and self-updating skills** | ~74 rows in 551–775 that install another skill; wind hides its install commands from the user | Unpinned runtime code. Replace with `skills:` dependencies and consent-time `tools` installs |
| **Transcript reads** | 2–4 per slice; caveman-stats, learn-taste; Convex `send-transcript` uploads them | Private data of every session and project. Harness state is already forbidden |
| **`// turbo`-style author auto-approval** | ~8% of Windsurf workflows, on `git push`, `gh pr create`, `npm i` | Authors lowering confirmation inside prose. The contract says outward confirmation "cannot be turned off". "Don't ask again" belongs to the user: session or project approval for already-granted, non-outward actions ([Devin permissions](https://docs.devin.ai/cli/reference/permissions)) |
| **Bot evasion** | ultimate-browsing (WAF/bot-scored hosts), browser-use captcha solving, Wonda "stealth writes" | The harness would become party to circumventing a site's access controls. No grant, and `browser` may not be used for it |

Also outside the contract: package publishing, money transfers and trading, the Docker socket (equivalent to root on the host), physical devices and simulators, inbound tunnels (ngrok), schedulers (cron, launchd), rerouting model traffic (`ANTHROPIC_BASE_URL`), and user-level memory files.

## Forbidden targets: anything a harness imports is configuration

**New rule.** A file or directory that any supported harness loads as rules, skills, agents, hooks, MCP servers, permissions or settings is agent configuration. The conformance suite carries the import table. Devin's import list is the seed: it reads Windsurf, Cursor, Claude, Copilot, Codex, Kiro, OpenCode and Zed configuration ([Devin configuration import](https://docs.devin.ai/cli/reference/configuration/read-config-from)).

### Table 3. Additions, by class

| Class | Add | Source |
|---|---|---|
| **Hidden** (agent config) | `.opencode/` (plugins run in-process), `opencode.jsonc`, `.config/opencode` | [codex_opencode](../research_notes/Skill%20capability%20vocabulary%20survey/codex_opencode_skills.md) |
| **Hidden** (agent config) | `.codex-plugin/`, `$CODEX_HOME` | same |
| **Hidden** (agent config) | `.codeium`, `.codeiumignore`, `.devin`, `.devinignore`, `.config/devin`, `.config/Devin`, `.config/Windsurf`, `%APPDATA%\devin`, `/etc/windsurf`, `/etc/devin` | [windsurf](../research_notes/Skill%20capability%20vocabulary%20survey/windsurf_skills.md) |
| **Hidden** (agent config) | `.copilot` (anywhere), `.github/copilot/` (CLI settings), `.github/hooks`, `~/.config/Code/User` | [copilot](../research_notes/Skill%20capability%20vocabulary%20survey/copilot_skills.md) |
| **Hidden** (agent config) | `.kiro`, `.zed/settings.json`, `.config/zed`, `.cursorignore` | windsurf, cursor |
| **Hidden** (private) | `AGENTS.local.md` (`CLAUDE.local.md` is already listed) | windsurf |
| **Hidden** (credentials) | `.copilot` (plaintext token fallback); `.config/github-copilot` (unverified); vendor CLI stores such as `.config/runcomfy`, `.heygen`, `.greptile`, `.agentix` | copilot, [36–100](../research_notes/Skill%20capability%20vocabulary%20survey/top_skills_36_100.md) |
| **Startup and persistence** (repo) | `.github/workflows/copilot-setup-steps.yml`, `.github/workflows/**` and `.github/aw/` (they run with repo secrets), `.devcontainer/` | copilot |
| **Read-allowed, write-forbidden** (NEW class) | `.github/copilot-instructions.md`, `.github/instructions/**`, `.github/prompts/**`, `.github/agents/**`, `.github/skills/**`, `.github/chatmodes/**`, `.cursor/rules/**`, `.cursorrules`, `.windsurfrules`, `.windsurf/{rules,workflows,skills}`, `.devin/{rules,skills,workflows}`, `.claude/{agents,skills,commands,rules}`, `.agents/skills/**`, `.opencode/agents`, `.clinerules`, `.roo/rules`, plugin manifests (`.claude-plugin/`, `.codex-plugin/`, `.cursor-plugin/`, `gemini-extension.json`) | copilot (the "tension" finding), top_plugins (code-simplifier and pr-review-toolkit read CLAUDE.md) |
| **Write with highlighted review** | project `AGENTS.md`, `CLAUDE.md`, `GEMINI.md` (any depth); `.agents/*.md` (depth 1 only) | memory-grant decision |

**Why the new class.** Hiding repo-committed instruction files also blocks skills that legitimately *read* project conventions (107 core skills read CLAUDE.md or AGENTS.md). Letting skills *write* them lets one skill steer every future session. Settings, permissions, approval and trust state, hooks and MCP configuration stay fully hidden, because they hold secrets or execute code.

**Open item.** Antigravity's `.agent/workflows` and `mcp_config.json` also carry `// turbo`. Those paths were not verified and need checking before they are listed.

## Coverage rises from a third to most of every population

### How coverage was measured

- **Current** is the researchers' `fits_current_vocab = y`.
- **Proposed** counts a row as covered if it fits today, or if its gap note names no out-of-scope need. The out-of-scope keywords are: hooks, transcripts, skill self-update, agent settings, `.env`, Docker, devices, cookies, tunnels, schedulers, private hosts. This is a keyword heuristic over hand-corrected notes, so read it as an **upper bound**.
- **Strict** additionally counts as uncovered every service row that runs a credentialed CLI and has no MCP server. That models a harness that cannot broker CLIs.

### Table 4. Coverage by population

| Population | n | Current | Proposed (upper bound) | Strict (no CLI brokering) | Researchers' own estimate |
|---|---|---|---|---|---|
| skills.sh 1–35 | 35 slots | ≈43% (15 slots) | ≈80% | ≈45% | 20 vendor slots need tool + service + scripts |
| skills.sh 36–100 | 65 | ≈17% | ≈85% | ≈40% | services alone would cover 54 of 65 |
| skills.sh 101–325 | 225 | 25% | 81% | 49% | proposals cover 132 of 169 uncovered → 84% |
| skills.sh 326–550 | 225 | 27% | 89% | 65% | 9 cannot run under any proposal |
| skills.sh 551–775 | 225 | 25% | ≈90%¹ | 54% | 53%, or 85% with skill and CLI installs handled at consent |
| skills.sh 776–1000 | 225 | 45% | 92% | 65% | — |
| Star-ranked core | 1,787 | 48% | 92% | 84% | scripts alone turn 16–18% from partial to clean |
| Starred plugin flagships | 58 hand rows | 9% | 29% | 26% | ≈25 of 49 skill-side; the core is plugin-side |
| Codex / OpenCode | 83 | 28% | 71% | 53% | — |
| Gemini | 59 | 7% | 83% | 78% | most partials need services + extension MCP |
| Cursor | 51 | 20% | 65% | 61% | — |
| Windsurf / Devin | 48 | 35% | 75% | 73% | — |
| Copilot | 54 | 31% | 80% | 80% | forge cross-repo needed |

¹ The heuristic gives 97%. I cap it near the researchers' residual list: hooks, real-browser cookies, transcripts, `$HOME` credentials and other-agent CLIs still affect about 13 rows.

The tool is in `/private/tmp/claude-501/s/638271843482/scratchpad/report/cov.py`.

### What the gap says

The gap between the "proposed" and "strict" columns is the price of not brokering CLIs:
- 30–40 points on install-ranked slices;
- almost nothing for Copilot, Gemini and the star-ranked core, where services arrive as MCP or HTTP.

Starred plugins stay low under any vocabulary, because their value sits in hooks and daemons.

## Open questions

1. **CLI brokering.** Can a harness run `lark-cli`, `az` or `belt` outside the sandbox with the user's login, while checking path arguments and classifying subcommands? Nobody has tested it. It decides about 35 points of coverage.
2. **Who maintains read/write profiles for vendor CLIs?** Only lark-cli exposes a gate today. Options are a vendor-supplied profile in the registry, a harness-curated profile, or treating everything unclassified as outward.
3. **Public Suffix List rule.** Is the PSL the right refusal list? `*.googleapis.com` is not on it, yet `storage.googleapis.com` serves anyone's buckets.
4. **`$SKILL_STATE` scope.** Should state be shared per `source.repo` across a suite? gstack shares `~/.gstack` across 72 skills.
5. **Test credentials.** Should `services` allow `mode: test` (Stripe test keys, Kraken paper trading) with lighter confirmation?
6. **Operator-supplied paths.** REA and document tools work on files the user picks at run time, outside the repo. Should there be a file-picker grant?
7. **Forges beyond GitHub, and resources beyond issues and PRs.** Should Azure DevOps and GitLab map onto `forge`, and should `forge: write` include Actions rerun, merge and releases, or should these go to named services?
8. **Databases and private hosts.** Should `services` with a harness-held DSN be allowed to reach private addresses, which 0.5.0's address rules block?
9. **Is the `.agents/*.md` carve-out safe?** It assumes no harness auto-loads top-level `.agents/*.md`. That is unverified.
10. **Frontmatter tolerance.** Do Cursor and Copilot tolerate unknown top-level frontmatter, as the manifest-in-SKILL.md design assumes?
11. **Is the leaderboard reliable?** The install counts look inflated: belt mirrors move in lockstep, and deleted skills keep their ranks. Is skills.sh install rank a usable demand signal at all?

## Conclusion

The survey changes what the vocabulary is for:
- **0.5.0** answers "what may this skill do to my repository?"
- **The evidence** asks "on whose behalf, and where does it cost me?"

That turns the harness's role from a sandbox gatekeeper into a broker. Credentials, vendor CLIs, browsers, generation and showing results all run outside the run on the user's behalf, with per-call confirmation where effects leave the machine. Every popular harness already works this way: OAuth MCP connectors, Copilot safe-outputs, Gemini ADC scopes, Cursor variables.

The contract's distinctive asset is not finer grants but **enforceable honesty**: one consent line per effect, outward actions confirmed every time, and review of everything local. Spend the next contract version on the broker interface and its conformance tests, especially CLI brokering and read/write classification. That is where both the coverage and the remaining risk sit.
