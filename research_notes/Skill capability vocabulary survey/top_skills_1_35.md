# Capability needs of the most-installed Agent Skills, ranks 1–35 (skills.sh, 2026-12-08)

Scope: the skills.sh leaderboard ("All Time" view, ranked by installs), ranks 1–35 analysed in depth, read
against the `capabilities` vocabulary of contract draft 0.5.0 (`contract/0.5.0/README.md`: Capabilities,
Command patterns, Hosts, MCP tools, Paths, Outward actions and credentials, Abstract actions) and the
command mapping in `contract/0.5.0/conformance/lists/command-capabilities.json`. Nothing was installed
or run. Repos were shallow-cloned read-only into
`/private/tmp/claude-501/s/638271843482/scratchpad/clones/`; two hosted (non-GitHub) sources were read
through their `/.well-known/skills/index.json` endpoints.

Source commits read: mattpocock/skills `9169c92` (2026-12-08); anthropics/skills `c82f95b` (2026-12-04);
heygen-com/hyperframes `9598ef6`; 101-skills/superpowers `13ccb5e` (2026-11-21); plus HEAD of
vercel-labs/skills, vercel-labs/agent-browser, designed-by-ai/skills, flowkit-labs/skills,
remotion-dev/skills, magentosh/superpowers on 2026-12-08.

## Ranked list: skills.sh top 100 (all-time installs, fetched 2026-12-08)

Method: `https://skills.sh/` was fetched on 2026-12-08; its embedded JSON
(`{"source","skillId","name","installs"}`) is already sorted by installs, descending. 600 entries are
embedded; the first 100 are below. Source: [skills.sh](https://skills.sh/). Each row's own page is
`https://skills.sh/<source>/<skill>`.

| # | Skill | Source (repo / host) | Installs (all-time) | skills.sh URL |
|---|---|---|---|---|
| 1 | find-skills | vercel-labs/skills | 4731475 | https://skills.sh/vercel-labs/skills/find-skills |
| 2 | agent-browser | vercel-labs/agent-browser | 1929638 | https://skills.sh/vercel-labs/agent-browser/agent-browser |
| 3 | design-mobile-apps | designed-by-ai/skills | 1895000 | https://skills.sh/designed-by-ai/skills/design-mobile-apps |
| 4 | hyperframes-cli | heygen-com/hyperframes | 1871241 | https://skills.sh/heygen-com/hyperframes/hyperframes-cli |
| 5 | hyperframes | heygen-com/hyperframes | 1842493 | https://skills.sh/heygen-com/hyperframes/hyperframes |
| 6 | media-use | heygen-com/hyperframes | 1745889 | https://skills.sh/heygen-com/hyperframes/media-use |
| 7 | reddit-automation | flowkit-labs/skills | 1732116 | https://skills.sh/flowkit-labs/skills/reddit-automation |
| 8 | grill-me | mattpocock/skills | 1684064 | https://skills.sh/mattpocock/skills/grill-me |
| 9 | hyperframes-registry | heygen-com/hyperframes | 1612081 | https://skills.sh/heygen-com/hyperframes/hyperframes-registry |
| 10 | grill-with-docs | mattpocock/skills | 1431184 | https://skills.sh/mattpocock/skills/grill-with-docs |
| 11 | improve-codebase-architecture | mattpocock/skills | 1360190 | https://skills.sh/mattpocock/skills/improve-codebase-architecture |
| 12 | tdd | mattpocock/skills | 1335567 | https://skills.sh/mattpocock/skills/tdd |
| 13 | grilling | mattpocock/skills | 1245953 | https://skills.sh/mattpocock/skills/grilling |
| 14 | setup-matt-pocock-skills | mattpocock/skills | 1236296 | https://skills.sh/mattpocock/skills/setup-matt-pocock-skills |
| 15 | handoff | mattpocock/skills | 1228450 | https://skills.sh/mattpocock/skills/handoff |
| 16 | frontend-design | anthropics/skills | 1226313 | https://skills.sh/anthropics/skills/frontend-design |
| 17 | prototype | mattpocock/skills | 1169735 | https://skills.sh/mattpocock/skills/prototype |
| 18 | ui-taste | uizze.sh | 1169728 | https://skills.sh/uizze.sh/ui-taste |
| 19 | triage | mattpocock/skills | 1156914 | https://skills.sh/mattpocock/skills/triage |
| 20 | ai-video-generation | 101-skills/superpowers | 1139461 | https://skills.sh/101-skills/superpowers/ai-video-generation |
| 21 | ai-image-generation | 101-skills/superpowers | 1136046 | https://skills.sh/101-skills/superpowers/ai-image-generation |
| 22 | twitter-automation | 101-skills/superpowers | 1135428 | https://skills.sh/101-skills/superpowers/twitter-automation |
| 23 | ai-avatar-video | 101-skills/superpowers | 1135240 | https://skills.sh/101-skills/superpowers/ai-avatar-video |
| 24 | domain-modeling | mattpocock/skills | 1087270 | https://skills.sh/mattpocock/skills/domain-modeling |
| 25 | codebase-design | mattpocock/skills | 1050162 | https://skills.sh/mattpocock/skills/codebase-design |
| 26 | remotion-best-practices | remotion-dev/skills | 1035053 | https://skills.sh/remotion-dev/skills/remotion-best-practices |
| 27 | teach | mattpocock/skills | 1034809 | https://skills.sh/mattpocock/skills/teach |
| 28 | diagnosing-bugs | mattpocock/skills | 1023246 | https://skills.sh/mattpocock/skills/diagnosing-bugs |
| 29 | hyperframes-animation | heygen-com/hyperframes | 1005950 | https://skills.sh/heygen-com/hyperframes/hyperframes-animation |
| 30 | code-review | mattpocock/skills | 988625 | https://skills.sh/mattpocock/skills/code-review |
| 31 | ai-image-generation | magentosh/superpowers | 979618 | https://skills.sh/magentosh/superpowers/ai-image-generation |
| 32 | lark-doc | open.feishu.cn | 979074 | https://skills.sh/open.feishu.cn/lark-doc |
| 33 | ai-video-generation | magentosh/superpowers | 978798 | https://skills.sh/magentosh/superpowers/ai-video-generation |
| 34 | lark-shared | open.feishu.cn | 978731 | https://skills.sh/open.feishu.cn/lark-shared |
| 35 | ai-avatar-video | magentosh/superpowers | 978591 | https://skills.sh/magentosh/superpowers/ai-avatar-video |
| 36 | twitter-automation | magentosh/superpowers | 978452 | https://skills.sh/magentosh/superpowers/twitter-automation |
| 37 | lark-drive | open.feishu.cn | 977862 | https://skills.sh/open.feishu.cn/lark-drive |
| 38 | lark-base | open.feishu.cn | 976600 | https://skills.sh/open.feishu.cn/lark-base |
| 39 | lark-sheets | open.feishu.cn | 975865 | https://skills.sh/open.feishu.cn/lark-sheets |
| 40 | lark-im | open.feishu.cn | 975299 | https://skills.sh/open.feishu.cn/lark-im |
| 41 | lark-wiki | open.feishu.cn | 975218 | https://skills.sh/open.feishu.cn/lark-wiki |
| 42 | lark-calendar | open.feishu.cn | 974739 | https://skills.sh/open.feishu.cn/lark-calendar |
| 43 | lark-approval | open.feishu.cn | 974558 | https://skills.sh/open.feishu.cn/lark-approval |
| 44 | lark-contact | open.feishu.cn | 973768 | https://skills.sh/open.feishu.cn/lark-contact |
| 45 | lark-task | open.feishu.cn | 973620 | https://skills.sh/open.feishu.cn/lark-task |
| 46 | lark-slides | open.feishu.cn | 973372 | https://skills.sh/open.feishu.cn/lark-slides |
| 47 | lark-mail | open.feishu.cn | 973353 | https://skills.sh/open.feishu.cn/lark-mail |
| 48 | lark-whiteboard | open.feishu.cn | 973285 | https://skills.sh/open.feishu.cn/lark-whiteboard |
| 49 | lark-event | open.feishu.cn | 973156 | https://skills.sh/open.feishu.cn/lark-event |
| 50 | lark-openapi-explorer | open.feishu.cn | 972905 | https://skills.sh/open.feishu.cn/lark-openapi-explorer |
| 51 | lark-attendance | open.feishu.cn | 972745 | https://skills.sh/open.feishu.cn/lark-attendance |
| 52 | lark-skill-maker | open.feishu.cn | 972358 | https://skills.sh/open.feishu.cn/lark-skill-maker |
| 53 | lark-workflow-meeting-summary | open.feishu.cn | 972192 | https://skills.sh/open.feishu.cn/lark-workflow-meeting-summary |
| 54 | vercel-react-best-practices | vercel-labs/agent-skills | 972183 | https://skills.sh/vercel-labs/agent-skills/vercel-react-best-practices |
| 55 | lark-workflow-standup-report | open.feishu.cn | 971890 | https://skills.sh/open.feishu.cn/lark-workflow-standup-report |
| 56 | lark-minutes | open.feishu.cn | 968292 | https://skills.sh/open.feishu.cn/lark-minutes |
| 57 | lark-vc | open.feishu.cn | 967504 | https://skills.sh/open.feishu.cn/lark-vc |
| 58 | web-design-guidelines | vercel-labs/agent-skills | 958656 | https://skills.sh/vercel-labs/agent-skills/web-design-guidelines |
| 59 | lark-okr | open.feishu.cn | 953688 | https://skills.sh/open.feishu.cn/lark-okr |
| 60 | implement | mattpocock/skills | 952341 | https://skills.sh/mattpocock/skills/implement |
| 61 | lark-markdown | open.feishu.cn | 939746 | https://skills.sh/open.feishu.cn/lark-markdown |
| 62 | ai-avatar-video | qu-skills/superpowers | 938707 | https://skills.sh/qu-skills/superpowers/ai-avatar-video |
| 63 | twitter-automation | qu-skills/superpowers | 938182 | https://skills.sh/qu-skills/superpowers/twitter-automation |
| 64 | ai-video-generation | qu-skills/superpowers | 938083 | https://skills.sh/qu-skills/superpowers/ai-video-generation |
| 65 | ai-image-generation | qu-skills/superpowers | 938029 | https://skills.sh/qu-skills/superpowers/ai-image-generation |
| 66 | ai-image-generation | skills-shell/superpowers | 935369 | https://skills.sh/skills-shell/superpowers/ai-image-generation |
| 67 | ai-video-generation | skills-shell/superpowers | 935187 | https://skills.sh/skills-shell/superpowers/ai-video-generation |
| 68 | twitter-automation | skills-shell/superpowers | 935063 | https://skills.sh/skills-shell/superpowers/twitter-automation |
| 69 | ai-avatar-video | skills-shell/superpowers | 934773 | https://skills.sh/skills-shell/superpowers/ai-avatar-video |
| 70 | hyperframes-core | heygen-com/hyperframes | 931617 | https://skills.sh/heygen-com/hyperframes/hyperframes-core |
| 71 | ask-matt | mattpocock/skills | 929427 | https://skills.sh/mattpocock/skills/ask-matt |
| 72 | hyperframes-creative | heygen-com/hyperframes | 917668 | https://skills.sh/heygen-com/hyperframes/hyperframes-creative |
| 73 | lark-vc-agent | open.feishu.cn | 912115 | https://skills.sh/open.feishu.cn/lark-vc-agent |
| 74 | ai-music | gencraft-labs/skills | 910812 | https://skills.sh/gencraft-labs/skills/ai-music |
| 75 | video-edit | gencraft-labs/skills | 909836 | https://skills.sh/gencraft-labs/skills/video-edit |
| 76 | ai-image-generation | gencraft-labs/skills | 909655 | https://skills.sh/gencraft-labs/skills/ai-image-generation |
| 77 | ai-video-generation | gencraft-labs/skills | 908384 | https://skills.sh/gencraft-labs/skills/ai-video-generation |
| 78 | image-to-video | gencraft-labs/skills | 908066 | https://skills.sh/gencraft-labs/skills/image-to-video |
| 79 | to-spec | mattpocock/skills | 900057 | https://skills.sh/mattpocock/skills/to-spec |
| 80 | to-tickets | mattpocock/skills | 894787 | https://skills.sh/mattpocock/skills/to-tickets |
| 81 | wayfinder | mattpocock/skills | 894533 | https://skills.sh/mattpocock/skills/wayfinder |
| 82 | research | mattpocock/skills | 891581 | https://skills.sh/mattpocock/skills/research |
| 83 | lark-apps | open.feishu.cn | 884889 | https://skills.sh/open.feishu.cn/lark-apps |
| 84 | design-taste-frontend | leonxlnx/taste-skill | 879849 | https://skills.sh/leonxlnx/taste-skill/design-taste-frontend |
| 85 | microsoft-foundry | microsoft/azure-skills | 839290 | https://skills.sh/microsoft/azure-skills/microsoft-foundry |
| 86 | azure-diagnostics | microsoft/azure-skills | 829856 | https://skills.sh/microsoft/azure-skills/azure-diagnostics |
| 87 | azure-prepare | microsoft/azure-skills | 828924 | https://skills.sh/microsoft/azure-skills/azure-prepare |
| 88 | azure-ai | microsoft/azure-skills | 828313 | https://skills.sh/microsoft/azure-skills/azure-ai |
| 89 | azure-deploy | microsoft/azure-skills | 827877 | https://skills.sh/microsoft/azure-skills/azure-deploy |
| 90 | azure-validate | microsoft/azure-skills | 827578 | https://skills.sh/microsoft/azure-skills/azure-validate |
| 91 | azure-storage | microsoft/azure-skills | 826703 | https://skills.sh/microsoft/azure-skills/azure-storage |
| 92 | azure-compliance | microsoft/azure-skills | 826313 | https://skills.sh/microsoft/azure-skills/azure-compliance |
| 93 | appinsights-instrumentation | microsoft/azure-skills | 826059 | https://skills.sh/microsoft/azure-skills/appinsights-instrumentation |
| 94 | azure-resource-lookup | microsoft/azure-skills | 826029 | https://skills.sh/microsoft/azure-skills/azure-resource-lookup |
| 95 | entra-app-registration | microsoft/azure-skills | 825987 | https://skills.sh/microsoft/azure-skills/entra-app-registration |
| 96 | azure-resource-visualizer | microsoft/azure-skills | 825970 | https://skills.sh/microsoft/azure-skills/azure-resource-visualizer |
| 97 | azure-kusto | microsoft/azure-skills | 825665 | https://skills.sh/microsoft/azure-skills/azure-kusto |
| 98 | azure-aigateway | microsoft/azure-skills | 825261 | https://skills.sh/microsoft/azure-skills/azure-aigateway |
| 99 | azure-messaging | microsoft/azure-skills | 816922 | https://skills.sh/microsoft/azure-skills/azure-messaging |
| 100 | azure-compute | microsoft/azure-skills | 781757 | https://skills.sh/microsoft/azure-skills/azure-compute |

## Q1. Which capability patterns recur most across ranks 1–35? (with per-skill records)

### Takeaway
Ranks 1–35 split into two kinds of skill:
- **Repo-local engineering skills (15 entries, all mattpocock or anthropics).** These fit 0.5.0 well: read and write the repo, plus `run: project-code`.
- **Vendor-tool skills (20 entries).** These run one vendor CLI (hyperframes, belt, lark-cli, agent-browser, `npx skills`) that needs downloading, keeps its own state and credentials, calls paid or authenticated cloud APIs, and often shows the user a live preview.

The most common needs are, in order: "read/write project files", "run one named third-party CLI", "reach a vendor's API hosts", "use the user's account at a SaaS" and "install/download a tool". After those come "sub-agents" and "show the user a preview or file".

### Cited Findings

Cross-check (GitHub stars, `gh api repos/<repo>`, 2026-12-08): mattpocock/skills 342,800; anthropics/skills
205,863; Leonxlnx/taste-skill 127,126; heygen-com/hyperframes 97,503; vercel-labs/agent-browser 55,874;
vercel-labs/skills 42,848; vercel-labs/agent-skills 35,665; larksuite/cli 18,346; remotion-dev/skills
9,008; microsoft/azure-skills 1,700; inference-sh/skills 835; designed-by-ai/skills 56;
flowkit-labs/skills 54; 101-skills/superpowers 41; skills-shell/superpowers 9; magentosh/superpowers 7
(a GitHub fork of skills-101/superpowers); gencraft-labs/skills 5; qu-skills/superpowers 4. Sources:
`https://github.com/<repo>` for each.

Caveat on the ranking: four repos named `*/superpowers` (101-skills, magentosh, qu-skills, skills-shell)
are mirrors of inference-sh/skills. `diff -rq` between 101-skills and magentosh found no differences.
Each has about 0.93–1.14 M installs but 4–41 stars and was created between 2026-08-28 and 2026-09-02.
designed-by-ai (56 stars, 1.9 M installs), flowkit-labs (54 stars, 1.7 M) and gencraft-labs (5 stars,
0.9 M) look the same way. Those counts are probably inflated, so they are weak evidence of real use.
The original inference-sh/skills has only 835 stars.

#### Per-skill records, ranks 1–35

Notation: **Cat** = category. **World** = what the skill actually does. **Min 0.5.0** = the smallest
manifest in today's vocabulary. **Friction** = where the vocabulary is awkward. Repo paths are relative
to `https://github.com/<repo>/blob/HEAD/`.

**1. find-skills** — vercel-labs/skills `skills/find-skills/SKILL.md` — 4,731,475
- Cat: meta / package-manager CLI wrapper.
- World: checks the skills.sh leaderboard. Runs `npx skills find <q>`, `npx skills add <owner/repo@skill> -g -y` (global install with confirmation skipped), `npx skills update` and `npx skills init`. Hosts: skills.sh, registry.npmjs.org (npx fetches the `skills` package), github.com and other skill sources. `-g` writes into user-level agent skill directories. No credentials. — [SKILL.md](https://github.com/vercel-labs/skills/blob/main/skills/find-skills/SKILL.md)
- Min 0.5.0: the search half fits `network: [skills.sh]` with fetch only. Running `npx skills` maps to `run: project-code` (`npx -> run:project-code` in command-capabilities.json), which grants every command just to run one third-party CLI. The install half cannot be granted: the targets are agent configuration (`.agents`, `.claude`), which the contract forbids.
- Friction: no way to run a single pinned third-party tool. Installing a skill should be a harness-brokered, outward action, like `run: agents`.

**2. agent-browser** — vercel-labs/agent-browser `skills/agent-browser/SKILL.md` — 1,929,638
- Cat: browser automation (CLI).
- World: the SKILL.md is a stub. The real instructions are fetched at runtime from the installed binary (`agent-browser skills get core`), so the manifest's file hashes do not pin them.
  - Install: `npm i -g agent-browser && agent-browser install`, which downloads Chrome.
  - Commands: `agent-browser open/snapshot/click/fill/read <url>`, plus screenshots, video and HAR into cwd.
  - State: `~/.agent-browser/{config.json,sessions/,flows/}`.
  - Environment: about 30 `AGENT_BROWSER_*` variables.
  - Auth: `--auto-connect state save` copies cookies and localStorage from the user's running Chrome; `--profile` points at a Chrome user-data directory; an auth vault with credential-provider plugins.
  - Sub-skills drive Electron desktop apps (VS Code, Slack, Discord), send Slack messages, run in Vercel Sandbox or AWS Bedrock AgentCore.
  - Frontmatter has `allowed-tools: Bash(agent-browser:*)`. — [SKILL.md](https://github.com/vercel-labs/agent-browser/blob/main/skills/agent-browser/SKILL.md), [core](https://github.com/vercel-labs/agent-browser/blob/main/skill-data/core/SKILL.md), [authentication.md](https://github.com/vercel-labs/agent-browser/blob/main/skill-data/core/references/authentication.md)
- Min 0.5.0: `commands: [agent-browser **]`, `network: [public, localhost:<port>]`, `write: [$WORK_DIR/<captures>/**]`.
- Friction:
  - The browser's own state lives under `$USER_HOME`, and `$USER_HOME` paths are read-only.
  - Cookie import and browser profiles are forbidden targets.
  - Acting in a browser (submitting forms, posting) is not outward under any grant, so the same `network` grant covers both reading and acting.
  - `allowed-tools` is forbidden in hardened skills.
  - Instructions loaded at runtime defeat `files` integrity.
  - The dev-server port is not known in advance.

**3. design-mobile-apps (Sleek)** — designed-by-ai/skills `skills/design-mobile-apps/SKILL.md` — 1,895,000
- Cat: API client + coding workflow.
- World:
  - Uses `curl` against the `https://sleek.design/api/v1/*` REST API with `Authorization: Bearer $SLEEK_API_KEY` (env `requires-env: SLEEK_API_KEY`).
  - If the key is missing, runs a device flow (`/device/start`, `/device/poll`) and stores the returned key "privately".
  - Creates and deletes projects and posts chat runs, which spend paid credits.
  - Saves screenshots and component HTML into the project directory.
  - Fetches icons from `api.iconify.design`.
  - Implements screens in React Native/Expo: writes code, adds packages such as `expo-linear-gradient` and `react-native-safe-area-context`, runs the app on a simulator or device.
  - Fetches `https://sleek.design/api/v1/spec.json` and `/agents.md` (pricing) at runtime. — [SKILL.md](https://github.com/designed-by-ai/skills/blob/main/skills/design-mobile-apps/SKILL.md), [implementing.md](https://github.com/designed-by-ai/skills/blob/main/skills/design-mobile-apps/implementing.md)
- Min 0.5.0: `write: [$REPO_ROOT/**]`, `run: [project-code, install]`, `network: [sleek.design, api.iconify.design]`.
- Friction:
  - No grant can give the skill the user's Sleek key; the contract sends authenticated services through MCP, and Sleek ships no MCP server here.
  - The device flow mints a user credential inside the run, which slips through the "credentials the skill brings itself" allowance.
  - Spending paid credits and deleting remote projects are not outward actions under any grant.

**4. hyperframes-cli** — heygen-com/hyperframes `skills/hyperframes-cli/SKILL.md` — 1,871,241
- Cat: CLI wrapper (video tool).
- World:
  - Every command runs as `node <SKILLS>/hyperframes/scripts/plugin-cli.mjs <cmd>`. That launcher spawns `npx --yes hyperframes@<ver>` from the npm home folder, so it downloads and runs a package that is not a project dependency.
  - Needs Node 22.19+, Chrome, FFmpeg and ffprobe.
  - Writes project HTML, `.hyperframes/artifacts/snapshots/*.png` and `out.mp4`.
  - `preview --background` is a long-running localhost Studio server; `open` launches the desktop app.
  - Telemetry: `events` and `feedback` go to HeyGen (the env vars `HYPERFRAMES_NO_TELEMETRY` and `HEYGEN_*` exist).
  - `auth login` stores `~/.hyperframes/credentials`.
  - Outward: `cloud render` (paid), `share`/`publish` (public hosting), `lambda deploy` (AWS credentials) and `cloudrun deploy` (authenticated `gcloud`).
  - `history` and `memory` keep state; memory lives in `~/.hyperframes`. — [SKILL.md](https://github.com/heygen-com/hyperframes/blob/main/skills/hyperframes-cli/SKILL.md), [plugin-cli.mjs](https://github.com/heygen-com/hyperframes/blob/main/skills/hyperframes/scripts/plugin-cli.mjs), [lambda.md](https://github.com/heygen-com/hyperframes/blob/main/skills/hyperframes-cli/references/lambda.md)
- Min 0.5.0: none. It depends on bundled `scripts/`, and 0.5.0 MUST refuse skills with executable code. Without that rule it would need `run: project-code` (`npx`), `write: [$REPO_ROOT/**]`, `network` for registry.npmjs.org, HeyGen hosts, fonts.googleapis.com, fonts.gstatic.com and cdn.jsdelivr.net, plus a `localhost:<port>` whose port is unknown.
- Friction: these needs have no grant:
  - running one pinned vendor CLI;
  - the tool's own state directory;
  - a preview server shown to the user;
  - telemetry;
  - paid cloud calls;
  - deploy and publish (correctly absent in 0.5.0).

**5. hyperframes** — same repo, `skills/hyperframes/SKILL.md` — 1,842,493
- Cat: knowledge + coding workflow on the same CLI.
- World:
  - `init`, `capture <url>` (fetches any website), `doctor`, `lint`, `check`, `snapshot`, `preview`, `render`.
  - Writes `index.html`, `compositions/`, `assets/`, `SPEC.md`, `REVIEW.md`.
  - `memory add` persists user preferences.
  - Bundled `scripts/` includes `plugin-cli.mjs`, `bake-basemap.mjs` and `locate.mjs`. — [SKILL.md](https://github.com/heygen-com/hyperframes/blob/main/skills/hyperframes/SKILL.md)
- Min 0.5.0: refused (`scripts/`). Otherwise as #4 plus `network: public` for `capture`.

**6. media-use** — same repo, `skills/media-use/SKILL.md` — 1,745,889
- Cat: API client + local-model tooling.
- World:
  - `media-use resolve` and `generate` call HeyGen's paid music, image, voice, avatar and lipsync models; `heygen` is a separate CLI.
  - Env vars: `HEYGEN_API_KEY`, `GEMINI_API_KEY`, `ELEVENLABS_API_KEY`, `GOOGLE_API_KEY`.
  - Other hosts: Openverse (api.openverse.org), theSVG, GitHub avatars, site favicons.
  - Local models (Kokoro TTS, Parakeet/whisper in `~/.venvs/parakeet`, mflux, MusicGen) are installed into user-level tool environments.
  - Writes `.media/`, `assets/`, `.hyperframes/credit-limit.json` and `~/.media/preferences.json`.
  - Asks the user to type `! npx hyperframes auth login` themselves. — [SKILL.md](https://github.com/heygen-com/hyperframes/blob/main/skills/media-use/SKILL.md)
- Min 0.5.0: refused (`scripts/` via the shared launcher). Otherwise `run: [project-code, install]` and many hosts.
- Friction:
  - The user's API keys cannot be granted.
  - Installs outside the project (user venvs, model caches) cannot be granted.
  - Paid generation is not outward.

**7. reddit-automation** — flowkit-labs/skills `reddit-automation/SKILL.md` — 1,732,116
- Cat: instruction-only research and drafting.
- World:
  - Reads recent posts in user-named subreddits and the user's product site.
  - Drafts replies in chat only. It states "No credentials, no scripts, no auto-posting".
  - Promotes doany.ai with UTM links. — [SKILL.md](https://github.com/flowkit-labs/skills/blob/main/reddit-automation/SKILL.md)
- Min 0.5.0: `network: [www.reddit.com]`, plus `public` for the product site, plus optionally `web: [search]`.
- Friction: none. This fits today's vocabulary cleanly.

**8. grill-me** — mattpocock/skills `skills/productivity/grill-me/SKILL.md` — 1,684,064
- Cat: instruction-only alias. The body is "Call the Skill tool with 'grilling'".
- Min 0.5.0: `capabilities: {}`, `skills: [grilling]`, `context: conversation`. This matches the registry manifest (`registry/grill-me/1.3.1`). — [SKILL.md](https://github.com/mattpocock/skills/blob/main/skills/productivity/grill-me/SKILL.md)

**9. hyperframes-registry** — heygen-com/hyperframes `skills/hyperframes-registry/SKILL.md` — 1,612,081
- Cat: CLI wrapper (component catalogue).
- World:
  - `catalog --query` searches locally; `--on-device` downloads a model of about 33 MB.
  - `add <name>` needs the network and writes `compositions/<name>.html` and `compositions/components/*`.
  - `feedback --search-miss` sends telemetry. — [SKILL.md](https://github.com/heygen-com/hyperframes/blob/main/skills/hyperframes-registry/SKILL.md)
- Min 0.5.0: refused (shared launcher script). Otherwise the same as #4.

**10. grill-with-docs** — mattpocock/skills — 1,431,184
- Cat: alias. It calls `grilling` and `domain-modeling`.
- Min 0.5.0: `{}` plus `skills: [grilling, domain-modeling]`. The writes come from domain-modeling: GLOSSARY.md and `docs/adr/**`. — [SKILL.md](https://github.com/mattpocock/skills/blob/main/skills/engineering/grill-with-docs/SKILL.md)

**11. improve-codebase-architecture** — mattpocock/skills — 1,360,190
- Cat: coding workflow (analysis + docs).
- World:
  - Reads the repo and `git log --oneline`.
  - "Spawn a sub-agent with a fresh context window to walk the codebase".
  - Writes a self-contained HTML report to `$TMPDIR` (falling back to `/tmp`). The report loads cdn.tailwindcss.com and cdn.jsdelivr.net (mermaid) in the user's browser.
  - Edits `GLOSSARY.md` and `docs/adr/**`.
  - Calls codebase-design, grilling and domain-modeling. — [SKILL.md](https://github.com/mattpocock/skills/blob/main/skills/engineering/improve-codebase-architecture/SKILL.md)
- Registry manifest (`registry/improve-codebase-architecture/1.3.1`): `read`, `write` glossary/ADR, `git: [read]`, `commands: [open *, xdg-open *]`, `network: [cdn.tailwindcss.com, cdn.jsdelivr.net]`.
- Friction:
  - command-capabilities.json maps `open` and `xdg-open` to `never`, so the registry manifest contradicts the conformance list.
  - The CDN hosts are reached by the user's browser, not the run, yet they must be granted to the run.
  - The read-only exploration sub-agent needs `run: agents`, which is outward. The registry manifest omits it, so the sub-agent step would be denied.
  - Writing to `$TMPDIR` needs a fixed literal prefix.

**12. tdd** — mattpocock/skills — 1,335,567
- Cat: coding workflow.
- World: reads GLOSSARY.md and ADRs, writes tests and code, runs the test suite. — [SKILL.md](https://github.com/mattpocock/skills/blob/main/skills/engineering/tdd/SKILL.md)
- Min 0.5.0: `write: [$REPO_ROOT/**]`, `run: [project-code]`. This matches the registry manifest.
- Friction: none. Clean fit.

**13. grilling** — mattpocock/skills — 1,245,953
- Cat: instruction-only interview.
- World: "When a frontier question needs a fact from the environment … dispatch a sub-agent with a fresh context window to find it". — [SKILL.md](https://github.com/mattpocock/skills/blob/main/skills/productivity/grilling/SKILL.md)
- Registry: `read: [$REPO_ROOT/**, $WORK_DIR/**]`, conversation.
- Friction: the sub-agent dispatch needs `run: agents`, which is outward and confirmed every time, so read-only fact-finding becomes an outward action. The registry omits it.

**14. setup-matt-pocock-skills** — mattpocock/skills — 1,236,296
- Cat: repo configuration workflow.
- World:
  - Reads `git remote -v`, `.git/config`, `AGENTS.md`/`CLAUDE.md`, `docs/agents/` and `.scratch/`.
  - May `git init` and `git remote add`.
  - May `git mv` the legacy `CONTEXT.md` to `GLOSSARY.md`.
  - Writes `docs/agents/issue-tracker.md` and a section in AGENTS.md or CLAUDE.md.
  - Creates triage labels through `gh`/`glab`. — [SKILL.md](https://github.com/mattpocock/skills/blob/main/skills/engineering/setup-matt-pocock-skills/SKILL.md)
- Registry: `read`, write CLAUDE.md/AGENTS.md/`docs/agents/**`, `git: [read]`, `forge: [issues:read, issues:write]`.
- Friction:
  - `.git/config` is a hidden VCS internal.
  - `git remote` is not in the mapping ("Unlisted subcommands of listed programs are refused"), and `git remote add` maps to `never`.
  - Detecting the forge host is a basic need with no grant.

**15. handoff** — mattpocock/skills — 1,228,450
- Cat: doc generation.
- World: writes a summary to the OS temp directory ("`$TMPDIR`, else `/tmp`"). — [SKILL.md](https://github.com/mattpocock/skills/blob/main/skills/productivity/handoff/SKILL.md)
- Registry: `write: [$TEMP_DIR/handoff-*.md]`, `commands: [echo $TMPDIR]`.
- Friction: the agent has to discover the resolved temp path with a shell command. Patterns match argv after shell parsing, so `echo $TMPDIR` reaches the matcher as `echo /var/…` and the literal pattern does not match.

**16. frontend-design** — anthropics/skills `skills/frontend-design/SKILL.md` — 1,226,313
- Cat: instruction-only design guidance; the agent writes UI code.
- World: no commands, hosts or scripts. The process is "plan, review against the brief, build, critique", and a visual critique implies rendering the page. — [SKILL.md](https://github.com/anthropics/skills/blob/main/skills/frontend-design/SKILL.md)
- Min 0.5.0: `write: [$REPO_ROOT/**]`; `run: [project-code]` only if it previews.
- Friction: none for the core. A preview or screenshot has no grant short of `run: project-code` plus a known `localhost:<port>`.

**17. prototype** — mattpocock/skills — 1,169,735
- Cat: coding workflow.
- World:
  - Writes a throwaway route or script, run as `pnpm <name>`, `python <path>` or `bun <path>`.
  - The user flips between UI variants in the browser.
  - Commits the prototype to a throwaway branch. — [SKILL.md](https://github.com/mattpocock/skills/blob/main/skills/engineering/prototype/SKILL.md), [UI.md](https://github.com/mattpocock/skills/blob/main/skills/engineering/prototype/UI.md)
- Registry: `write: [$REPO_ROOT/**]`, `git: [branch, commit]`, `run: [project-code]`.
- Friction: the dev server is shown to the user, and nothing grants "start a server and show it".

**18. ui-taste** — hosted at uizze.sh (`https://uizze.sh/.well-known/skills/ui-taste/SKILL.md`) — 1,169,728
- Cat: design playbooks, optional paid MCP, visual verification.
- World:
  - Reads PRODUCT.md, DESIGN.md, components and tokens.
  - Optionally calls the paid Uizze MCP tools `find_ui_references` and `find_ui_materials`.
  - Uses an "authorized image-generation tool" if one exists.
  - Renders and inspects the UI at desktop and mobile sizes or in the iOS simulator.
  - Saves captures and `visual-evidence.json` with sha256 hashes.
  - Optionally runs the bundled `node scripts/verify-visual-evidence.mjs` (it only reads files and hashes them). — [SKILL.md](https://uizze.sh/.well-known/skills/ui-taste/SKILL.md), [index](https://uizze.sh/.well-known/skills/index.json)
- Note: the hosted endpoint returned 403 to Python's default user agent and served the files to a browser user agent.
- Min 0.5.0: refused (`scripts/`). Otherwise `write: [$REPO_ROOT/**]`, `run: [project-code]`, `mcp: [uizze/find_ui_references, uizze/find_ui_materials]`.
- Friction:
  - A browser or simulator for screenshots has no grant.
  - A harmless hash-checking script forces refusal of the whole skill.

**19. triage** — mattpocock/skills — 1,156,914
- Cat: forge workflow.
- World: reads and labels issues and PRs, posts comments and agent briefs, writes `.out-of-scope/` and docs, reproduces bugs.
- Registry: `read`, write `.out-of-scope/**`, GLOSSARY and ADRs, `git: [branch]`, `forge: [issues:read, issues:write, pulls:read]`, `run: [project-code]`. — `registry/triage/1.3.1/SKILL.md`
- Friction: none. Clean fit, and the main user of `forge`.

**20–23. ai-video-generation, ai-image-generation, twitter-automation, ai-avatar-video** — 101-skills/superpowers `tools/{video,image,social}/…/SKILL.md` — 1,139,461 / 1,136,046 / 1,135,428 / 1,135,240
- Cat: CLI wrapper / API client for inference.sh's `belt` CLI.
- World:
  - Install: `curl -fsSL cli.inference.sh | sh` (downloads a binary from dist.inference.sh), or brew, or `npx @inferencesh/belt`.
  - `belt login` stores the user's credential in the CLI.
  - `belt app run <vendor/model> --input '{…}'` runs paid cloud inference (GPT-Image, FLUX, Veo, Seedance, OmniHuman…) and takes local files or URLs as input.
  - twitter-automation runs `belt app run x/post-create|post-like|post-retweet|post-delete|dm-send|user-follow`: posts, deletes, sends DMs and follows on the user's X account.
  - Frontmatter has `allowed-tools: Bash(belt *)`. — [ai-image-generation](https://github.com/101-skills/superpowers/blob/main/tools/image/ai-image-generation/SKILL.md), [twitter-automation](https://github.com/101-skills/superpowers/blob/main/tools/social/twitter-automation/SKILL.md), [cli-install.md](https://github.com/101-skills/superpowers/blob/main/cli-install.md)
- Min 0.5.0: `commands: [belt app run **]`, `network` for inference.sh hosts, and `write` for outputs.
- Friction:
  - The CLI's stored login is a user credential, so it cannot be readable in a run. Isolated runs fail.
  - The posts and DMs in twitter-automation are outward in effect, but the vocabulary has no way to mark `belt app run x/post-create` outward. The contract's answer is "use MCP", which does not exist for these tools.
  - Paid inference is not outward.
  - `allowed-tools` is forbidden in hardened skills.

**24. domain-modeling** — mattpocock/skills — 1,087,270
- Cat: doc generation.
- World: reads the repo; writes GLOSSARY.md, GLOSSARY-MAP.md and `docs/adr/**`.
- Registry: same. — [SKILL.md](https://github.com/mattpocock/skills/blob/main/skills/engineering/domain-modeling/SKILL.md)
- Friction: none. Clean fit.

**25. codebase-design** — mattpocock/skills — 1,050,162
- Cat: instruction-only vocabulary.
- World: its "design it twice" pattern says "Spawn sub-agents" in parallel to draft alternative interfaces. — [DESIGN-IT-TWICE.md](https://github.com/mattpocock/skills/blob/main/skills/engineering/codebase-design/DESIGN-IT-TWICE.md)
- Registry: `read: [$REPO_ROOT/**]` only.
- Friction: the parallel sub-agents need `run: agents` (outward, conversation-only), so the pattern is denied.

**26. remotion-best-practices** — remotion-dev/skills `skills/remotion-best-practices/SKILL.md` (router to about 14 sub-references) — 1,035,053
- Cat: coding workflow + framework knowledge.
- World:
  - `npx create-video@latest --yes --blank …` scaffolds the project and installs dependencies.
  - `npx remotion add …` installs packages. `npx remotion studio` is a long-running dev server (for example `http://localhost:3000`) that opens the browser. `npx remotion render … --license-key=…` uses headless Chrome and FFmpeg.
  - Hosts: remotion.media assets, remotion.dev docs (`.md` fetched at runtime), map tiles from api.maptiler.com, tile.googleapis.com and demotiles.maplibre.org (Mapbox and MapTiler need API keys).
  - `pip install OpenTimelineIO otio-fcp-adapter`.
  - The Remotion MCP server is used for `buy_license` (a purchase, after showing the terms), `invite_team_member`, `update_team_member_role` and `remove_team_member`.
  - Studio exposes WebMCP tools. — [SKILL.md](https://github.com/remotion-dev/skills/blob/main/skills/remotion-best-practices/SKILL.md), [remotion-license](https://github.com/remotion-dev/skills/blob/main/skills/remotion-best-practices/remotion-license/REFERENCE.md), [remotion-create](https://github.com/remotion-dev/skills/blob/main/skills/remotion-best-practices/remotion-create/REFERENCE.md)
- Min 0.5.0: `write: [$REPO_ROOT/**]`, `run: [project-code, install]`, `network: [remotion.media, www.remotion.dev, …tile hosts]` or `public`, `localhost:3000`, `mcp: [remotion/list_projects, remotion/buy_license, …]`.
- Friction:
  - `npx create-video` downloads a third-party scaffolder before any project exists.
  - Rendering downloads Chrome into a tool cache.
  - The port is chosen at runtime.
  - Map API keys cannot be granted.
  - The MCP path works well and is the only one of the 35 that uses MCP for a purchase.

**27. teach** — mattpocock/skills — 1,034,809
- Cat: doc/HTML generation.
- World:
  - Writes `./lessons/NNNN-*.html`, `./reference/*.html`, `./learning-records/*.md`, `./assets/`, `MISSION.md` and `RESOURCES.md` in the current directory.
  - "If possible, open the lesson file for the user by running a CLI command".
  - RESOURCES.md is a curated list of "trusted sources" that "drives future search", which implies web research. — [SKILL.md](https://github.com/mattpocock/skills/blob/main/skills/productivity/teach/SKILL.md), [RESOURCES-FORMAT.md](https://github.com/mattpocock/skills/blob/main/skills/productivity/teach/RESOURCES-FORMAT.md)
- Registry: `write: [$WORK_DIR/**]`, `commands: [open *, xdg-open *]`.
- Friction:
  - `open` maps to `never`, the same contradiction as #11.
  - Web research is not granted.

**28. diagnosing-bugs** — mattpocock/skills — 1,023,246
- Cat: coding workflow (debugging).
- World:
  - Builds a red-capable loop: a test, a script, `curl` against a dev server, a headless Playwright or Puppeteer script, or a `git bisect run` harness.
  - Profilers for performance regressions.
  - Instruments code.
  - Bundles `scripts/hitl-loop.template.sh`, a human-in-the-loop bash script that the agent copies and runs while the user answers prompts in a terminal. — [SKILL.md](https://github.com/mattpocock/skills/blob/main/skills/engineering/diagnosing-bugs/SKILL.md), [hitl-loop.template.sh](https://github.com/mattpocock/skills/blob/main/skills/engineering/diagnosing-bugs/scripts/hitl-loop.template.sh)
- Min 0.5.0: refused, because of `scripts/` (even though the script is a template). Otherwise `write: [$REPO_ROOT/**]`, `run: [project-code]` (+`install` for Playwright), `localhost:<port>`.
- Friction:
  - `git bisect` is not in the mapping, so it is refused.
  - The port is unknown.
  - An interactive terminal for the human has no grant.

**29. hyperframes-animation** — heygen-com/hyperframes (retired) — 1,005,950
- Cat: knowledge + local analysis script.
- World: motion rules, blueprints and runtime adapters (GSAP, Lottie, Three.js…), plus `node <SKILL_DIR>/scripts/animation-map.mjs <composition-dir>`.
- History: the skill was removed upstream. Its last commits are 388011b (2026-10-18) and 6882293 (2026-10-21, "feat(skills)!: publish seven knowledge skills aligned with Studio and retire the …"). It still ranks #29 on all-time installs. — [GitHub commits API for skills/hyperframes-animation/SKILL.md](https://api.github.com/repos/heygen-com/hyperframes/commits?path=skills/hyperframes-animation/SKILL.md)
- Min 0.5.0: refused (`scripts/`). Otherwise `write: [$REPO_ROOT/**]` plus a way to run the skill's own Node script.
- Friction: an all-time ranking keeps retired skills, so their installed copies are stale.

**30. code-review** — mattpocock/skills — 988,625
- Cat: coding workflow (review).
- World:
  - `git rev-parse`, `git diff` and `git log` against a fixed point.
  - Fetches issues referenced in commits through the tracker (`gh`/`glab`).
  - Reads spec files in `docs/`, `specs/` and `.scratch/`.
  - Spawns "both sub-agents in parallel" (Standards and Spec). — [SKILL.md](https://github.com/mattpocock/skills/blob/main/skills/engineering/code-review/SKILL.md)
- Registry: `read`, `git: [read]`, `forge: [issues:read]`, `asks: true`.
- Friction:
  - The core design (two parallel read-only sub-agents) needs `run: agents`, which is outward and requires `context: conversation`. The isolated registry manifest therefore cannot run it as written.
  - A PR target needs `pulls:read` as well.

**31, 33, 35. ai-image-generation, ai-video-generation, ai-avatar-video** — magentosh/superpowers — 979,618 / 978,798 / 978,591
- Byte-identical to #20–23: `diff -rq` against 101-skills/superpowers is empty. magentosh is a GitHub fork of skills-101/superpowers. Same `belt` needs and frictions.

**32. lark-doc** — hosted at open.feishu.cn (`/.well-known/skills/lark-doc/`; the CLI is larksuite/cli) — 979,074
- Cat: CLI wrapper of a SaaS (Feishu/Lark Docs) that holds the user's credentials.
- World:
  - `lark-cli docs +fetch/+create/+update/+history-revert/+media-insert/+media-download/+resource-*`, plus `mindnotes`.
  - `--as user` acts as the user with the user's OAuth token, which lark-cli stores.
  - Uploads local files (`@./relative` or `@/absolute`) and downloads media to cwd.
  - Host: open.feishu.cn / open.larksuite.com.
  - The CLI has its own high-risk gate: exit code 10 means "ask the user, then re-run with a confirm flag". It also supports `--dry-run`. — [lark-doc SKILL.md](https://open.feishu.cn/.well-known/skills/lark-doc/SKILL.md), [lark-shared SKILL.md](https://open.feishu.cn/.well-known/skills/lark-shared/SKILL.md)
- Min 0.5.0: not expressible. The contract requires services that need the user's credentials to go through MCP, and this skill is built on a credentialed CLI. `commands: [lark-cli docs **]` would run, but without credentials.
- Friction: needs a "service connection" grant with read and write halves.

**34. lark-shared** — open.feishu.cn — 978,731
- Cat: CLI auth/config base skill.
- World:
  - `lark-cli auth login/status/logout`, `auth qrcode --output <png>`, `config init` (app secret).
  - Choosing user or bot identity, managing scopes.
  - Rules forbid printing secrets and require confirming writes and deletes.
- Min 0.5.0: not expressible. Credential setup is by nature a harness or user job.


#### Counts across the 35 rank slots

Counted from the records above. The three magentosh rows (#31, 33, 35) are byte-identical to
101-skills rows, so in brackets each count is also given over the **32 distinct skill bodies**.

| Need (pattern) | Rank slots (of 35) | Distinct (of 32) | Skills |
|---|---|---|---|
| Read project/repo files | 22 | 22 | 3,4,5,6,8,9,10,11,12,13,14,16,17,18,19,24,25,26,27,28,29,30 |
| Write project files (or cwd outputs) | 20 | 20 | 2,3,4,5,6,9,10,11,12,14,16,17,18,19,24,26,27,28,29,32 |
| Run **one named third-party CLI or binary**, not the project's code | 15 | 12 | 1 (npx skills), 2 (agent-browser), 4,5,6,9 (hyperframes launcher), 20–23 + 31,33,35 (belt), 32,34 (lark-cli) |
| Reach **specific vendor API hosts** | 17 | 14 | 1 skills.sh; 3 sleek.design; 4,5,6,9 HeyGen; 7 reddit; 20–23,31,33,35 inference.sh; 26 remotion/tiles; 32,34 feishu |
| Needs **the user's own account credentials** for a SaaS (API key, CLI login, OAuth) | 14 | 11 | 3 (SLEEK_API_KEY), 4,6 (HeyGen login, HEYGEN/GEMINI/ELEVENLABS keys), 20–23,31,33,35 (belt login), 26 (license and map keys), 32,34 (lark OAuth), 2 (site logins, optional) |
| **Side effects on a remote service** (create, edit, post, spend credits, deploy) | 14 | 11 | 2 (forms, Slack), 3 (projects, credits), 4 (share/publish/cloud render/lambda deploy), 6 (paid generation), 9 (telemetry), 20–23,31,33,35 (paid inference; posts, DMs, follows), 26 (buy_license, invites via MCP), 32 (doc edits) |
| **Install or download tools, runtimes or models** (not project dependencies) | 14 | 11 | 1 (skills into agent config), 2 (npm -g + Chrome), 4,5,6,9 (npx package, Chrome, models, venvs), 20–23,31,33,35 (`curl … \| sh`), 26 (create-video, Chrome) |
| Run the **project's own code** (tests, dev server, build) | 8 | 8 | 3,12,16*,17,18,19,26,28 (*implied by the critique pass) |
| Add **project dependencies** (`run: install`) | 3 | 3 | 3 (expo packages), 26 (`remotion add`, `pip install`), 28 (Playwright, optional) |
| **Start a local server and/or show a file or URL to the user** (preview, Studio, open HTML) | 8 | 8 | 4,5 (preview/Studio/desktop app), 11 (HTML report), 17 (variants in browser), 18 (render), 26 (Studio), 27 (open lesson), 28 (dev server for curl) |
| **Headless or real browser** for rendering or inspection | 6 | 6 | 2,4,5,18,26,28 |
| **Sub-agents** (all read-only fact-finding or parallel drafting) | 6 | 6 | 8,10 (via grilling), 11,13,25,30 |
| **Bundled executable scripts** (0.5.0 MUST refuse) | 7 | 7 | 4,5,6,9 (shared `scripts/plugin-cli.mjs`), 18, 28, 29 |
| Frontmatter `allowed-tools` (forbidden in hardened skills) | 8 | 5 | 2, 20–23, 31,33,35 |
| Instructions **fetched at runtime**, outside `files` hashes | 4 | 4 | 2 (`agent-browser skills get core`), 3 (spec.json, agents.md), 5 (`hyperframes docs`), 26 (remotion.dev `.md` docs) |
| Persistent **tool state in the home directory** | 6 | 6 | 2 (`~/.agent-browser`), 4,5,6 (`~/.hyperframes`, `~/.media`, `~/.venvs`), 32,34 (lark-cli config/tokens) |
| `git: read` | 5 | 5 | 11,14,19,28,30 |
| `git: branch` / `commit` | 2 | 2 | 17 (branch+commit), 19 (branch) |
| `forge` read | 3 | 3 | 14,19,30 |
| `forge` write (issues only) | 2 | 2 | 14 (labels), 19 (comments, labels) |
| `mcp` | 2 | 2 | 18 (Uizze, optional, paid), 26 (Remotion license/team) |
| `network: public` (unknown hosts) | 3 | 3 | 2, 5 (`capture <url>`), 7 (product site) |
| `web: search` | 2 | 2 | 7 (optional), 27 (implied by RESOURCES.md) |
| `$TEMP_DIR` writes | 2 | 2 | 11, 15 |
| `capabilities: {}` (pure instructions or alias) | 2 | 2 | 8, 10 |

Category totals over the 35 slots:
- coding workflow: 9 (11,12,17,19,26,28,30 and partly 3 and 16)
- instruction-only or knowledge: 7 (8,10,13,16,24,25,29)
- doc generation: 3 (15,24,27)
- CLI wrapper of a vendor tool: 15 (1,4,5,6,9,20–23,31,33,35,32,34)
- browser automation: 1 (2)
- API client: 2 (3, 7)

Some skills fit more than one category, so these totals overlap.

### Inferences
- The top-35 needs look nothing like the curated registry. Of 35 slots, 15 are mattpocock or anthropics skills. 0.5.0 expresses 14 of them, though some with friction (sub-agents, `open`); diagnosing-bugs is refused for its `scripts/` template. The registry already holds manifests for 13 of the 15. The other 20 slots are third-party vendor skills. Only one of them, reddit-automation (#7), fits cleanly. Of the rest, 6 are refused for `scripts/` (4,5,6,9,18,29), and 2 have no route at all because they are credentialed CLIs (32,34). The remaining 11 need `run: project-code` (or a `commands` pattern) just to call one CLI, and they lose the user's credentials, which leaves the tool dead in an isolated run (1,2,3,20–23,26,31,33,35).
- The single most common shape outside engineering is **"vendor CLI + the user's account + paid or outward calls + local outputs"**: hyperframes, belt, lark-cli, Sleek over curl. 0.5.0 sends every such service through MCP. Skill authors in the top 35 instead ship CLIs or plain REST calls; only Remotion (license) and Uizze (optional) use MCP.
- Sub-agents appear only as read-only helpers (fact-finding, parallel review or design). Treating `run: agents` as outward and conversation-only blocks 6 popular skills from their documented behaviour, including two in the registry today (code-review, codebase-design).

### Gaps
- Install counts for the "superpowers" mirrors, designed-by-ai, flowkit-labs and gencraft-labs look inflated: high counts against very few stars and recent creation dates. I found no skills.sh statement on how installs are counted or de-duplicated.
- I did not read the full lark-cli source, so where it stores user tokens (keychain or file) is unverified.
- The belt CLI binary was not inspected. Whether it uploads local file paths given as `--input` was not confirmed from source.
- frontend-design's "critique" step may or may not render the page; the SKILL.md does not say how.

## Q2. Which needs can't be expressed cleanly today, and what general grant would cover them?

### Takeaway
Eight recurring needs have no clean grant in 0.5.0. Each one can be covered by a **coarser** grant than what exists today, with the harness doing the brokering. The biggest wins are:
- a **tool** grant: run one named, pinned third-party CLI with its own state;
- a **service** grant: the user's account at a named service, read or write, with the credential injected by the harness;
- **sub-agents that inherit the caller's grants** and are therefore not outward;
- a **preview/show** grant;
- permission to run the **skill's own bundled scripts** under its grants.

### Cited Findings
1. **Running one third-party CLI requires `run: project-code` (every command).** `npx`, `npm`, `pnpm`, `bun` and `cargo` all map to `run:project-code`; `node` and `belt` appear nowhere in the mapping — [command-capabilities.json](contract/0.5.0/conformance/lists/command-capabilities.json) (repo-local). Affected: find-skills (`npx skills find`), the hyperframes family (launcher spawns `npx --yes hyperframes@<ver>`, [plugin-cli.mjs](https://github.com/heygen-com/hyperframes/blob/main/skills/hyperframes/scripts/plugin-cli.mjs)), agent-browser, belt and lark-cli. A `commands` pattern such as `belt app run **` works only for binaries outside the mapping. It cannot express "fetch tool X at version V". It also cannot give the tool its own state directory: `$USER_HOME` is read-only, and `$SKILL_STATE` is per skill, not per tool.
2. **The user's account at a SaaS has no grant except MCP.** The contract: "Services that need the user's credentials … are reached through MCP servers the user configured, never with credentials in the run" — README "Outward actions and credentials". In the top 35, authenticated services arrive as env API keys (`SLEEK_API_KEY`, `HEYGEN_API_KEY`, `GEMINI_API_KEY`, `ELEVENLABS_API_KEY`) or as CLI logins (`belt login`, `lark-cli auth login`, `hyperframes auth login`). Only Remotion's license flow and the optional Uizze tools use MCP. — [design-mobile-apps](https://github.com/designed-by-ai/skills/blob/main/skills/design-mobile-apps/SKILL.md), [ai-image-generation](https://github.com/101-skills/superpowers/blob/main/tools/image/ai-image-generation/SKILL.md), [lark-shared](https://open.feishu.cn/.well-known/skills/lark-shared/SKILL.md), [remotion-license](https://github.com/remotion-dev/skills/blob/main/skills/remotion-best-practices/remotion-license/REFERENCE.md)
3. **Outward effects through a CLI or browser are not classified.** Twitter posts and DMs (`belt app run x/post-create`, `x/dm-send`), Sleek project deletion, hyperframes `share`/`publish`/`cloud render`, Lark doc edits and browser form submission all happen through `commands`/`network`, which the contract never treats as outward. Lark's CLI already has its own risk gate: exit 10 means "high-risk-write", confirm, then re-run with a flag. — [lark-shared](https://open.feishu.cn/.well-known/skills/lark-shared/SKILL.md), [twitter-automation](https://github.com/101-skills/superpowers/blob/main/tools/social/twitter-automation/SKILL.md)
4. **Read-only sub-agents are forced into `run: agents` (outward, conversation-only).** "Spawn a sub-agent with a fresh context window to walk the codebase" ([improve-codebase-architecture](https://github.com/mattpocock/skills/blob/main/skills/engineering/improve-codebase-architecture/SKILL.md)); "dispatch a sub-agent … to find it" ([grilling](https://github.com/mattpocock/skills/blob/main/skills/productivity/grilling/SKILL.md)); "Spawn both sub-agents in parallel" ([code-review](https://github.com/mattpocock/skills/blob/main/skills/engineering/code-review/SKILL.md)); "Spawn sub-agents" ([DESIGN-IT-TWICE](https://github.com/mattpocock/skills/blob/main/skills/engineering/codebase-design/DESIGN-IT-TWICE.md)). The registry manifests for grilling, code-review and codebase-design grant no `run: agents`, so the documented step would be denied. The contract already says a called skill runs "with the caller's grants", which is the same logic that would let a sub-agent inherit its parent's grants.
5. **Showing something to the user is mapped to `never`.** `open`, `xdg-open` and `osascript` map to `never`, and the contract calls desktop launching "an escape, not a command". Yet the registry's [improve-codebase-architecture](registry/improve-codebase-architecture/1.3.1/SKILL.md) and [teach](registry/teach/1.3.1/SKILL.md) manifests declare `commands: [open *, xdg-open *]`, which the conformance mapping refuses: an internal inconsistency. The need is real: an HTML report (#11), lessons (#27), UI variants in a browser (#17), Studio previews (#4, #5, #26).
6. **Local servers on ports unknown in advance.** `localhost:<port>` must name the port, but dev servers pick ports at runtime: Remotion Studio "will print the server URL" ([remotion-best-practices](https://github.com/remotion-dev/skills/blob/main/skills/remotion-best-practices/SKILL.md)), and `hyperframes preview` says "Use the actual port". Affected: #2, #4, #5, #17, #18, #26, #28.
7. **Bundled scripts force refusal.** "0.5.0 covers instruction-only skills. A harness MUST refuse a skill that contains executable code: files under `scripts/` …" — README "Skill layout". This refuses 7 of the top 35 (4, 5, 6, 9, 18, 28, 29). Some of those scripts are harmless: ui-taste's `verify-visual-evidence.mjs` only reads files and computes sha256 ([ui-taste index](https://uizze.sh/.well-known/skills/index.json)), and diagnosing-bugs' `hitl-loop.template.sh` is a template for the user to read.
8. **Browser use is invisible to the vocabulary.** agent-browser drives Chrome and can import cookies from the user's Chrome or use a Chrome profile. Through its sub-skills it can send Slack messages and drive Electron apps ([authentication.md](https://github.com/vercel-labs/agent-browser/blob/main/skill-data/core/references/authentication.md)). In 0.5.0 that is one `commands` pattern plus `network: public`. Nothing distinguishes reading pages from acting on them, and nothing distinguishes a clean browser from one with the user's sessions.
9. **Runtime-fetched instructions.** agent-browser's SKILL.md is a stub: "load the actual workflow content from the CLI: `agent-browser skills get core`" ([SKILL.md](https://github.com/vercel-labs/agent-browser/blob/main/skills/agent-browser/SKILL.md)). Sleek tells the agent to fetch `spec.json` and `agents.md`, and Remotion links `.md` docs on remotion.dev. The `files` hashes do not cover these instructions.
10. **Small mapping gaps.** `git remote -v` (setup-matt-pocock-skills) and `git bisect` (diagnosing-bugs) are unlisted subcommands, so they are refused; `git remote add` is `never`. Reading `.git/config` is a hidden VCS internal. [handoff](https://github.com/mattpocock/skills/blob/main/skills/productivity/handoff/SKILL.md) has to discover the temp path, and its registry pattern `echo $TMPDIR` cannot match the expanded argv.
11. **Installing outside the project.** Tools want user-level installs: `npm i -g agent-browser`, `curl -fsSL cli.inference.sh | sh` ([cli-install.md](https://github.com/101-skills/superpowers/blob/main/cli-install.md)), `~/.venvs/parakeet`, Chrome downloads for rendering, and `npx create-video@latest` before a project exists. `run: install` covers only "dependencies (manifests, lockfiles, dependency directories)" of the project.

#### Proposed general grants

Each proposal is coarser than what it replaces.

| Proposal | Covers | Replaces or simplifies |
|---|---|---|
| `tools: [<name>@<version>]` — the harness fetches or locates a pinned CLI (npm, PyPI, brew, GitHub release) and allows that program and all its subcommands. Each tool gets a private state directory (its `*_CONFIG_DIR`/`HOME` pointed into `$SKILL_STATE/<tool>`) and its own declared hosts. Its downloads (Chrome, models) go into a run-private cache | find-skills (search), agent-browser, hyperframes family, belt, lark-cli, `npx create-video`, `npx remotion` | most `commands` patterns; avoids `run: project-code` for single-CLI skills; absorbs "install outside the project" |
| `services: {<service>: read \| write}` — a user-configured connection (MCP server, *or* an HTTP API with a harness-injected credential bound to the service's hosts, *or* a CLI login brokered by the harness). Reads are free; writes, spending and publishing are outward and confirmed | Sleek, HeyGen, inference.sh, Lark, Remotion, X/Twitter, Uizze; **and the forge itself** | `forge` (becomes `services: {forge: read\|write}`), `mcp: [server/tool]` lists (become per-service read/write, with the harness classifying tools), the "use MCP only" rule |
| `browser: [clean \| session]`, with acting through it being outward or confirmed per submit. `clean` is an isolated profile, governed by `network`. `session` uses the user's signed-in browser and is always confirmed | agent-browser, ui-taste and hyperframes rendering, diagnosing-bugs UI repro, frontend critique | a `commands` + `network: public` combination that hides acting |
| `preview` — start long-running local servers on harness-assigned ports, and let the harness open a file or URL for the user | prototype, teach, improve-codebase-architecture, Remotion Studio, hyperframes preview, diagnosing-bugs dev server | `localhost:<port>` in most cases; the `open`/`xdg-open` contradiction |
| Sub-agents inherit the caller's grants and are **not outward**. Keep `run: agents` only for starting *external* agent CLIs or sessions that outlive the run | grilling, grill-me, grill-with-docs, improve-codebase-architecture, codebase-design, code-review | `run: agents` for read-only sub-agents |
| `run: [skill-scripts]` (or an implicit rule): files in `$SKILL_DIR` that are pinned by `files` hashes may run under the skill's grants | hyperframes launcher, ui-taste verifier, diagnosing-bugs template, hyperframes-animation map script | the "instruction-only" refusal |
| `git: [read, write, push]` — `write` covers branch, commit, rewrite and worktree on the private copy, which all go to review anyway. `read` covers remote URLs and bisect | prototype, triage, setup-matt-pocock-skills, diagnosing-bugs | 4 fine-grained values collapse to 1 |
| `docs: pinned` or a rule that runtime-fetched instructions count as untrusted data | agent-browser, Sleek, Remotion | nothing today |

### Inferences
- Treating forge, MCP servers and credentialed vendor APIs as one **service** concept (read vs write) would cover every top-35 credential need. It would also remove the asymmetry where GitHub gets first-class grants and Lark, Sleek or HeyGen get none. In this slice, forge is used by only 3 skills, while vendor services are used by 14 slots.
- A **tool** grant is the single biggest simplifier. 15 of the 35 slots just want "this CLI and nothing else", and today they must choose between `run: project-code` (every command) and a `commands` pattern that the mapping may refuse (npx, node).
- Paid usage (credits, inference, cloud render, `buy_license`) is a distinct risk users care about. It fits naturally as the write half of a service grant rather than as a new capability.

### Gaps
- I found no public spec for how Claude Code, Codex or Cursor treat `metadata.requires-env` or `metadata.requires.bins` (used by Sleek and Lark). Those fields may already be a de-facto convention for declaring tool and credential needs.
- Whether a harness can reliably classify CLI subcommands of third-party tools as read or write (for example `belt app run x/post-get` vs `x/post-create`) without vendor metadata is untested.

## Q3. Which current grants are never or rarely needed in ranks 1–35?

### Takeaway
`git: push`, `git: rewrite`, `git: worktree` and `forge: pulls:write` are **never** needed in the top 35. `$USER_HOME` reads are never needed by the skills themselves, only by their tools' state. `forge: pulls:read`, `mcp`, `web: search`, `network: public`, `$TEMP_DIR` and `run: install` (for project dependencies) are each needed by at most 3 skills. `commands` patterns appear mostly as workarounds, and two of the three in the registry for top-35 skills are invalid under the conformance mapping.

### Cited Findings

| Grant | Slots needing it (of 35) | Evidence |
|---|---|---|
| `git: push` | 0 | none of the 35 push; prototype commits to a throwaway branch only ([prototype](https://github.com/mattpocock/skills/blob/main/skills/engineering/prototype/SKILL.md)) |
| `git: rewrite` | 0 (or 1 if `git bisect` maps here) | diagnosing-bugs suggests `git bisect run`, which is not in the mapping |
| `git: worktree` | 0 | — |
| `git: branch` / `commit` | 2 (17, 19) | registry manifests for prototype and triage |
| `git: read` | 5 | 11, 14, 19, 28, 30 |
| `forge: pulls:write` | 0 | — |
| `forge: pulls:read` | 1 (19), 2 counting code-review on a PR target | registry triage |
| `forge: issues:write` | 2 (14, 19) | — |
| `run: agents` | 0 for external agents; 6 for read-only sub-agents | see Q2 item 4 |
| `run: install` (project dependencies) | 3 (3, 26, 28) | — |
| `mcp` | 2 (18 optional, 26) | — |
| `web: search` | 1–2 (7 optional, 27 implied) | — |
| `network: public` | 3 (2, 5, 7) | — |
| `$USER_HOME` read | 0 by skills; tools want home-directory *state* (write), which is not allowed | `~/.agent-browser`, `~/.hyperframes`, `~/.media` |
| `$SKILL_STATE` | 0 explicitly; 6 implicitly (tool memory or preferences would fit here) | hyperframes `memory add`, `~/.media/preferences.json`, agent-browser sessions |
| `$TEMP_DIR` | 2 (11, 15) | — |
| `commands` | in the registry, only handoff (`echo $TMPDIR`), improve-codebase-architecture and teach (`open *`, `xdg-open *`, both mapped to `never` in [command-capabilities.json](contract/0.5.0/conformance/lists/command-capabilities.json)) | — |

### Inferences
- The fine-grained `git` values (branch/commit/rewrite/worktree) earn little here: 2 of 35 use any of them, and all act on a private copy that is reviewed anyway. `git: [read, write, push]` would lose nothing for these skills.
- The four `forge` values could become read/write. Only one skill (triage) needs both issues and pulls, and none needs pulls:write.
- `commands` appears to be mostly a workaround for missing tool, preview and temp-path features rather than a real need. In the top 35, no legitimate use needed a narrow argv pattern that a tool grant or a preview grant would not express better.

### Gaps
- The registry manifests are pinned to mattpocock/skills commit `49dd158`, while upstream HEAD on 2026-12-08 is `9169c92`. I did not diff every Matt Pocock skill between the two. The sub-agent and `open` findings were read from current HEAD and match the 1.3.1 manifests' omissions.
- The PR-review half of other popular review skills is outside this slice. pulls:write may matter in ranks 36–100 or among less-installed skills.
