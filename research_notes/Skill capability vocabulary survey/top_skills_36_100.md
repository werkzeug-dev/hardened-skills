# Capability needs of the most-installed Agent Skills, ranks 36–100 (skills.sh, 2026-12-08)

Scope: the skills.sh "All Time" leaderboard, ranks 36–100, read against the `capabilities` vocabulary of
contract draft 0.5.0 (`contract/0.5.0/README.md`, sections Capabilities, Command patterns, Hosts, MCP tools,
Paths, Outward actions and credentials, Conversation mapping, Abstract actions). All 65 entries were
classified; all 60 distinct skill bodies behind them were read (SKILL.md plus bundled scripts where
present). Nothing was installed or run. Clones were shallow and read-only, under
`/private/tmp/claude-501/s/638271843482/scratchpad/clones/`.

Short names used below: P-CLI = "vendor CLI that holds the user's own credentials"; "outward" follows
the contract's meaning (a confirmed-every-time action).

## Q1. Which ranking was used, and what does each skill in ranks 36–100 actually do?

### Takeaway
Ranks 36–100 hold only 8 publishers: Feishu/Lark (24 entries), Microsoft Azure (16), three
byte-identical mirrors of inference.sh's "superpowers" (9), gencraft-labs/RunComfy (5), mattpocock (6),
Vercel (2), HeyGen HyperFrames (2) and taste-skill (1). 54 of 65 entries (83%) wrap a vendor's CLI or
MCP server that holds the user's own credentials for a SaaS or cloud. Only 3 entries are pure
instructions.

### Cited Findings

**Ranking source.** The "All Time" view of skills.sh was fetched on 2026-12-08. Entries were parsed from
the page's embedded JSON (`{"source","skillId","name","installs"}`), which is monotonically sorted by
installs. The page header reads "All Time (1,714,976)" — [skills.sh](https://skills.sh/). Rank 35 for
reference: `ai-avatar-video`, magentosh/superpowers, 978,591.

| Rank | Skill | Source | Installs |
|---|---|---|---|
| 36 | twitter-automation | magentosh/superpowers | 978,452 |
| 37 | lark-drive | open.feishu.cn | 977,862 |
| 38 | lark-base | open.feishu.cn | 976,600 |
| 39 | lark-sheets | open.feishu.cn | 975,865 |
| 40 | lark-im | open.feishu.cn | 975,299 |
| 41 | lark-wiki | open.feishu.cn | 975,218 |
| 42 | lark-calendar | open.feishu.cn | 974,739 |
| 43 | lark-approval | open.feishu.cn | 974,558 |
| 44 | lark-contact | open.feishu.cn | 973,768 |
| 45 | lark-task | open.feishu.cn | 973,620 |
| 46 | lark-slides | open.feishu.cn | 973,372 |
| 47 | lark-mail | open.feishu.cn | 973,353 |
| 48 | lark-whiteboard | open.feishu.cn | 973,285 |
| 49 | lark-event | open.feishu.cn | 973,156 |
| 50 | lark-openapi-explorer | open.feishu.cn | 972,905 |
| 51 | lark-attendance | open.feishu.cn | 972,745 |
| 52 | lark-skill-maker | open.feishu.cn | 972,358 |
| 53 | lark-workflow-meeting-summary | open.feishu.cn | 972,192 |
| 54 | vercel-react-best-practices | vercel-labs/agent-skills | 972,183 |
| 55 | lark-workflow-standup-report | open.feishu.cn | 971,890 |
| 56 | lark-minutes | open.feishu.cn | 968,292 |
| 57 | lark-vc | open.feishu.cn | 967,504 |
| 58 | web-design-guidelines | vercel-labs/agent-skills | 958,656 |
| 59 | lark-okr | open.feishu.cn | 953,688 |
| 60 | implement | mattpocock/skills | 952,341 |
| 61 | lark-markdown | open.feishu.cn | 939,746 |
| 62 | ai-avatar-video | qu-skills/superpowers | 938,707 |
| 63 | twitter-automation | qu-skills/superpowers | 938,182 |
| 64 | ai-video-generation | qu-skills/superpowers | 938,083 |
| 65 | ai-image-generation | qu-skills/superpowers | 938,029 |
| 66 | ai-image-generation | skills-shell/superpowers | 935,369 |
| 67 | ai-video-generation | skills-shell/superpowers | 935,187 |
| 68 | twitter-automation | skills-shell/superpowers | 935,063 |
| 69 | ai-avatar-video | skills-shell/superpowers | 934,773 |
| 70 | hyperframes-core | heygen-com/hyperframes | 931,617 |
| 71 | ask-matt | mattpocock/skills | 929,427 |
| 72 | hyperframes-creative | heygen-com/hyperframes | 917,668 |
| 73 | lark-vc-agent | open.feishu.cn | 912,115 |
| 74 | ai-music | gencraft-labs/skills | 910,812 |
| 75 | video-edit | gencraft-labs/skills | 909,836 |
| 76 | ai-image-generation | gencraft-labs/skills | 909,655 |
| 77 | ai-video-generation | gencraft-labs/skills | 908,384 |
| 78 | image-to-video | gencraft-labs/skills | 908,066 |
| 79 | to-spec | mattpocock/skills | 900,057 |
| 80 | to-tickets | mattpocock/skills | 894,787 |
| 81 | wayfinder | mattpocock/skills | 894,533 |
| 82 | research | mattpocock/skills | 891,581 |
| 83 | lark-apps | open.feishu.cn | 884,889 |
| 84 | design-taste-frontend | leonxlnx/taste-skill | 879,849 |
| 85 | microsoft-foundry | microsoft/azure-skills | 839,290 |
| 86 | azure-diagnostics | microsoft/azure-skills | 829,856 |
| 87 | azure-prepare | microsoft/azure-skills | 828,924 |
| 88 | azure-ai | microsoft/azure-skills | 828,313 |
| 89 | azure-deploy | microsoft/azure-skills | 827,877 |
| 90 | azure-validate | microsoft/azure-skills | 827,578 |
| 91 | azure-storage | microsoft/azure-skills | 826,703 |
| 92 | azure-compliance | microsoft/azure-skills | 826,313 |
| 93 | appinsights-instrumentation | microsoft/azure-skills | 826,059 |
| 94 | azure-resource-lookup | microsoft/azure-skills | 826,029 |
| 95 | entra-app-registration | microsoft/azure-skills | 825,987 |
| 96 | azure-resource-visualizer | microsoft/azure-skills | 825,970 |
| 97 | azure-kusto | microsoft/azure-skills | 825,665 |
| 98 | azure-aigateway | microsoft/azure-skills | 825,261 |
| 99 | azure-messaging | microsoft/azure-skills | 816,922 |
| 100 | azure-compute | microsoft/azure-skills | 781,757 |

**Where the sources live and which versions were read.**
- `open.feishu.cn` is a well-known-URI source. Its index lists the 28 lark skills —
  [open.feishu.cn/.well-known/skills/index.json](https://open.feishu.cn/.well-known/skills/index.json).
  The same skills are in [larksuite/cli @71f8b94](https://github.com/larksuite/cli/tree/71f8b946f483575999994023b31453eddf8110e8/skills).
  `lark-vc`, `lark-minutes` and `lark-vc-agent` are now 15-line stubs: "use only when explicitly
  specified; requests are handed to lark-meeting". `lark-meeting` was therefore analysed in their
  place — [lark-vc stub](https://open.feishu.cn/.well-known/skills/lark-vc/SKILL.md).
- magentosh/superpowers, qu-skills/superpowers and skills-shell/superpowers are all at commit
  `13ccb5ea05deaa3ff9c8ba5c78d1e37756cc14b5` (2026-11-21), and `diff -r` shows no differences between
  the three. Their SKILL.md files point to `inference-sh/skills` and the `belt-sh/cli` skill —
  [magentosh twitter-automation](https://github.com/magentosh/superpowers/blob/13ccb5ea05deaa3ff9c8ba5c78d1e37756cc14b5/tools/social/twitter-automation/SKILL.md).
- hyperframes-core and hyperframes-creative were retired on 2026-10-21 by commit `6882293`, "publish
  seven knowledge skills … and retire the workflow". They were read at their last versions:
  [core @eab6ca1](https://github.com/heygen-com/hyperframes/blob/eab6ca15b1af7ec7bca0bbeb4cd0330e677467a5/skills/hyperframes-core/SKILL.md) and
  [creative @6590d56](https://github.com/heygen-com/hyperframes/tree/6590d5670e976ec65c3f972439a15cbe34067f82/skills/hyperframes-creative).
- design-taste-frontend is now `skills/taste-skill` (name `design-taste-frontend`, "tasteskill 2.5.1")
  — [taste-skill @952435f](https://github.com/leonxlnx/taste-skill/blob/952435f63acece7d2fcb4b4d3c1786c1c43603e0/skills/taste-skill/SKILL.md).
- Azure: [microsoft/azure-skills @196378d](https://github.com/microsoft/azure-skills/tree/196378d7df21574f4ede6c5ad1d7d6dcebc37669/skills).
  gencraft: [gencraft-labs/skills @5d625f5](https://github.com/gencraft-labs/skills/tree/5d625f59c710d7a33316b50b302b7158cdee5971).
  mattpocock: [mattpocock/skills @9169c92](https://github.com/mattpocock/skills/tree/9169c92c5e536f285f006f878095963b4afc675e/skills/engineering).
  Vercel: [vercel-labs/agent-skills @5a37a63](https://github.com/vercel-labs/agent-skills/tree/5a37a6329fbad3666c3207392a6a7c0110e92efb/skills).

#### Per-skill records

**A. inference.sh "superpowers" mirrors (ranks 36, 62–69; 4 distinct skills × 3 mirrors).** API
client via a CLI.
- twitter-automation: `belt app run x/post-create|x/post-like|x/post-retweet|x/dm-send|x/user-follow|x/post-delete|…`.
  This posts, DMs, follows and deletes on the user's X account through inference.sh apps.
  Frontmatter: `allowed-tools: Bash(belt *)` — [SKILL.md](https://github.com/magentosh/superpowers/blob/13ccb5ea05deaa3ff9c8ba5c78d1e37756cc14b5/tools/social/twitter-automation/SKILL.md).
- ai-image-generation, ai-video-generation and ai-avatar-video run paid jobs with `belt app run <vendor>/<model>`
  (falai, google, bytedance, pruna and others). Outputs come back as URLs —
  [ai-image-generation](https://github.com/magentosh/superpowers/blob/13ccb5ea05deaa3ff9c8ba5c78d1e37756cc14b5/tools/image/ai-image-generation/SKILL.md).
- Install and auth, from the shared `infsh-cli` skill: `curl -fsSL https://cli.inference.sh | sh`
  downloads from `dist.inference.sh` into PATH (`~/.local/bin`). `belt login` uses a browser or a
  claim code, and "credentials are stored locally". Alternatively, `INFERENCE_API_KEY` is read on every
  command — [infsh-cli SKILL.md](https://github.com/magentosh/superpowers/blob/13ccb5ea05deaa3ff9c8ba5c78d1e37756cc14b5/tools/infsh-cli/SKILL.md),
  [authentication.md](https://github.com/magentosh/superpowers/blob/13ccb5ea05deaa3ff9c8ba5c78d1e37756cc14b5/tools/infsh-cli/references/authentication.md).
- Local files given as inputs (absolute, relative or `~/Pictures/...`) are uploaded by the CLI, for
  example tweet media `"./screenshot.png"` —
  [running-apps.md](https://github.com/magentosh/superpowers/blob/13ccb5ea05deaa3ff9c8ba5c78d1e37756cc14b5/tools/infsh-cli/references/running-apps.md).
- Minimal grant today: `commands: [belt app run **, belt app sample **, belt app get **, belt app list **]`
  plus a `network` grant for inference.sh hosts. In an isolated run this cannot work, because the user's
  belt credential may not enter the run. In a session the commands are "allowed" without a
  confirmation, so a tweet or DM is not treated as outward.

**B. Feishu/Lark (24 entries; one CLI, `lark-cli`).** CLI wrapper of a SaaS suite.
- Every skill requires the binary (`metadata.requires.bins: ["lark-cli"]`) and the shared skill
  `lark-shared` — [lark-shared](https://github.com/larksuite/cli/blob/71f8b946f483575999994023b31453eddf8110e8/skills/lark-shared/SKILL.md).
- Install: `npx @larksuite/cli@latest install`.
- Auth: `lark-cli auth login --domain …|--scope …` (device flow; the skill must render the
  verification URL as a QR code). The CLI acts `--as user` or `--as bot`. Credentials live in the OS
  keychain plus `config.json` (`internal/credential/default_provider.go`: "resolves account from
  config.json via keychain") — [larksuite/cli](https://github.com/larksuite/cli/blob/71f8b946f483575999994023b31453eddf8110e8/internal/credential/default_provider.go).
- Hosts in the CLI source: `open.feishu.cn`, `accounts.feishu.cn`, `passport.feishu.cn`,
  `open.larksuite.com`, `accounts.larksuite.com`, plus tenant hosts such as `<tenant>.feishu.cn` and
  `calendar.feishu.cn` (grep of `internal/`).
- The CLI has its own risk gating. Exit code 10 means `risk: "high-risk-write"`: the agent must stop,
  confirm with the user, then append the confirm flag. Dangerous requests are previewed with
  `--dry-run`. File arguments (`--file`, `--output`, `--output-dir`, `@file`) accept only paths
  relative to the cwd ("unsafe file path" otherwise) —
  [lark-shared](https://github.com/larksuite/cli/blob/71f8b946f483575999994023b31453eddf8110e8/skills/lark-shared/SKILL.md).
- Per skill, with the most frequent subcommands:
  - Write-capable (remote changes): drive (`+search`, `+import`, `+export`, comments, permissions,
    upload/download, delete), base (`+field-create`, `+form-submit`, …), sheets (`+cells-set`,
    `+workbook-create`, …), im (`+messages-send`, `+messages-reply`, `+chat-create`), wiki
    (`+node-create`, `+member-add`), calendar (`+update`, booking rooms), approval (approve, reject,
    transfer, initiate), task (`+create`, `+upload-attachment`), slides (`+create`, `+replace-slide`,
    `+screenshot`), mail, whiteboard, okr (`+patch`), markdown (`+create`, `+overwrite`, `+patch`).
  - mail: sending creates a draft by default; `--confirm-send` actually sends, and the skill requires
    user confirmation before any send —
    [lark-mail](https://github.com/larksuite/cli/blob/71f8b946f483575999994023b31453eddf8110e8/skills/lark-mail/SKILL.md).
  - meeting-summary: reads vc, minutes and notes, then writes a report with `lark-cli docs +create`.
  - lark-meeting (behind the vc, minutes and vc-agent stubs): searches, uploads and edits minutes, and
    has a bot join meetings.
  - Read-only: contact (`+search-user`), attendance, standup-report (`calendar +agenda`,
    `task +get-my-tasks`).
  - lark-event: a long-running `lark-cli event consume <EventKey>` against an event-bus daemon
    (`event stop`), optionally backgrounded with `&` —
    [lark-event](https://github.com/larksuite/cli/blob/71f8b946f483575999994023b31453eddf8110e8/skills/lark-event/SKILL.md).
  - lark-openapi-explorer: fetches `https://open.feishu.cn/llms.txt` and doc pages, then calls any
    raw API with `lark-cli api` — [lark-openapi-explorer](https://github.com/larksuite/cli/blob/71f8b946f483575999994023b31453eddf8110e8/skills/lark-openapi-explorer/SKILL.md).
  - lark-skill-maker writes new skills to `skills/lark-<name>/SKILL.md`.
  - lark-sheets ships 9 Python helpers that `subprocess.run(["lark-cli","sheets",…])`.
  - lark-whiteboard runs `npx -y @larksuite/whiteboard-cli@^0.2.13` (24 occurrences).
  - lark-apps (Miaoda app hosting): `+create`, `+init`, `+git-credential-init` (installs a vendor git
    credential helper), `git clone/commit/push origin sprint/default`, `npm run`, `+release-create`
    (deploy) — [lark-apps](https://github.com/larksuite/cli/blob/71f8b946f483575999994023b31453eddf8110e8/skills/lark-apps/SKILL.md).
- Minimal grant today: `commands: [lark-cli **]` plus `network` for the Feishu hosts, in conversation
  context only. That turns every send, approve and delete into a silently allowed command. Isolated
  runs are impossible: they forbid the keychain credential. Workspace-scoped hosts would need
  wildcards, which are invalid.

**C. gencraft-labs / RunComfy (ranks 74–78).** Paid generation API through a CLI.
- `runcomfy run <vendor/model> …` (ai-music: ElevenLabs and ACE-Step; video-edit: wan-ai and decart;
  image and video models). Frontmatter: `allowed-tools: Bash(runcomfy *)`.
- Install with `npm i -g @runcomfy/cli` or `npx -y @runcomfy/cli`. The skills tell agents not to pipe
  remote install scripts into a shell.
- `runcomfy login` writes `~/.config/runcomfy/token.json` (mode 0600). `RUNCOMFY_TOKEN` bypasses it.
- Results download to the cwd by default, or to `--output-dir ./out`; there is a 2 GiB cap.
- The skill declares its own allowlist: "only `model-api.runcomfy.net` and `*.runcomfy.net` /
  `*.runcomfy.com`" — [ai-music SKILL.md](https://github.com/gencraft-labs/skills/blob/5d625f59c710d7a33316b50b302b7158cdee5971/ai-music/SKILL.md),
  [runcomfy-cli SKILL.md](https://github.com/gencraft-labs/skills/blob/5d625f59c710d7a33316b50b302b7158cdee5971/runcomfy-cli/SKILL.md).
- Minimal grant today: `commands: [runcomfy run **]`, `write: [$WORK_DIR/out/**]` and
  `network: [model-api.runcomfy.net, …]`. The wildcard hosts cannot be stated. The token in
  `~/.config/runcomfy/` is not on the forbidden-target list, so a `$USER_HOME` read grant could
  expose it.

**D. Microsoft Azure (ranks 85–100).** A cloud CLI and MCP wrapper; deployment.
- The repo ships an MCP server, `{"azure": {"command":"npx","args":["-y","@azure/mcp@4.0.0-beta.12","server","start"]}}` —
  [.mcp.json](https://github.com/microsoft/azure-skills/blob/196378d7df21574f4ede6c5ad1d7d6dcebc37669/.mcp.json).
- 13 of the 16 skills name Azure MCP tools (`mcp_azure_mcp_subscription_list`, `_group_list`,
  `_resourcehealth`, `_monitor`, `_azd`, `_quota`, `_extension_azqr`, `_extension_cli_generate`,
  `mcp_bicep_*`, `azure__storage`, …). The exceptions are appinsights-instrumentation,
  entra-app-registration and azure-aigateway.
- Most skills also drive `az` / `azd` directly. Most frequent commands per skill:
  - microsoft-foundry: `azd ai` 592, `azd env` 159, `az cognitiveservices` 155, `azd deploy` 97,
    `az rest` 53, `azd extension` 43; 40 bundled scripts.
  - azure-diagnostics: `kubectl get/describe/logs`, `az vm`, `az aks`, `az webapp`, `az monitor`;
    12 bash/PowerShell scripts.
  - azure-prepare: `azd init`, `azd up`, `npm install`.
  - azure-deploy: `azd up`, `azd provision`, `az acr`, `az sql`, `terraform output`.
  - azure-validate: `az deployment`, `az bicep`, `azd provision` (preview).
  - azure-compliance: `azqr`, `az keyvault`.
  - azure-resource-lookup and resource-visualizer: `az graph`, `az extension add`.
  - entra-app-registration: `az ad` (65 occurrences).
  - azure-aigateway: `az apim`.
  - azure-compute: `az vm`, `az vmss`, `az quota`, `terraform init`.
  - azure-kusto: `az kusto`, `az rest`.
- Files written: `azure.yaml`, `infra/main.bicep`, `infra/main.parameters.json`,
  `.azure/deployment-plan.md`, `.azure/validate-status.json`.
- Hosts: `management.azure.com`, `login.microsoftonline.com`, `ai.azure.com`,
  `*.cognitiveservices.azure.com`, `<account>.services.ai.azure.com`, `learn.microsoft.com`.
- Env vars in foundry scripts: `AZURE_OPENAI_API_KEY`, `AZURE_OPENAI_ENDPOINT`,
  `AZURE_AI_PROJECT_ENDPOINT`.
- The repo's own global rule says "ALWAYS use `ask_user` before ANY destructive action", including
  cost-impacting provisioning and RBAC changes —
  [global-rules.md](https://github.com/microsoft/azure-skills/blob/196378d7df21574f4ede6c5ad1d7d6dcebc37669/skills/azure-deploy/references/global-rules.md).
- Cloud-mutating (about 9): foundry, prepare (via `azd up`), deploy, compute, entra, aigateway, ai
  (role assignments), storage, appinsights.
- Cloud-read-only (about 7): diagnostics, validate, compliance, resource-lookup, visualizer, kusto,
  messaging. azure-messaging uses MCP only.
- Minimal grant today: read-only skills can be `mcp: [azure/<tool>, …]` with harness-classified
  read-only tools. Skills that shell out to `az`/`azd` need `~/.azure`, which is a forbidden target.
  "Deploying and changing cloud resources have no capability in 0.5.0", so about 9 skills cannot be
  hardened at all, and the rest only via MCP.

**E. HeyGen HyperFrames (ranks 70, 72).** Doc and media generation with a project CLI.
- hyperframes-core writes HTML compositions and runs `npx hyperframes lint|timeline|render|preview`.
  Rendering drives a browser (it reports "`beginframe` vs `screenshot`, GPU mode") —
  [core SKILL.md](https://github.com/heygen-com/hyperframes/blob/eab6ca15b1af7ec7bca0bbeb4cd0330e677467a5/skills/hyperframes-core/SKILL.md).
- hyperframes-creative ships three scripts:
  - `extract-audio-data.py` calls `ffmpeg`.
  - `contrast-report.mjs` writes `contrast-report.json` from rendered frames.
  - `package-loader.mjs` asks for confirmation, then runs `npm install --save-dev --ignore-scripts`
    for pinned packages.
  - [creative scripts](https://github.com/heygen-com/hyperframes/tree/6590d5670e976ec65c3f972439a15cbe34067f82/skills/hyperframes-creative/scripts).
- Minimal grant today: `write: [$WORK_DIR/**]` plus `run: [project-code, install]`. The `npx`
  package fetch counts as `install`, which is a broader grant than "use the hyperframes CLI".

**F. design-taste-frontend (rank 84).** Frontend generation with browser verification.
- 1,631 files; 11 node scripts.
- Frontmatter declares a Claude Code `Stop` hook that runs `node scripts/gate.mjs` (timeout 600).
- gate, shoot, perf, effects and moments start headless Chrome (`--remote-debugging-port=0`, CDP over
  `http://127.0.0.1:<random>`). They use `CHROME_PATH`, Chrome profile directories under
  `os.tmpdir()`/`TASTE_SKILL_TMP`, and detached watchdog processes.
- `ffmpeg` is used too.
- `photos.mjs` and `icons.mjs` fetch from `commons.wikimedia.org`, `upload.wikimedia.org`,
  `picsum.photos`, `github.com`, `cdn.jsdelivr.net` and `fonts.googleapis.com`. Icons are cached in
  `os.tmpdir()/taste-skill-icons-cache`.
- State lives in `.taste-skill/{history,found,build,gate,waivers}.json` in the project. With
  `TASTE_SKILL_RECENT` set, it is shared across projects.
- [SKILL.md](https://github.com/leonxlnx/taste-skill/blob/952435f63acece7d2fcb4b4d3c1786c1c43603e0/skills/taste-skill/SKILL.md),
  [scripts/](https://github.com/leonxlnx/taste-skill/tree/952435f63acece7d2fcb4b4d3c1786c1c43603e0/skills/taste-skill/scripts).
- Minimal grant today: `write: [$WORK_DIR/**]`, `run: [project-code]` and `network:` with the 6 hosts
  plus `localhost:<port>`. CDP's random port cannot be named. Temp *directories* break the
  `$TEMP_DIR` "files directly in it" rule. The hook has no place in the contract.

**G. mattpocock (ranks 60, 71, 79–82).** Coding workflow.
- implement: fetches a ticket from the tracker, typechecks, runs tests, and "commit[s] your work to
  the current branch" — [implement](https://github.com/mattpocock/skills/blob/9169c92c5e536f285f006f878095963b4afc675e/skills/engineering/implement/SKILL.md).
  Grants: `write: [$REPO_ROOT/**]`, `run: [project-code]`, `git: [commit]`, `forge: [issues:read]`.
- to-spec: publishes a spec to the tracker with the `ready-for-agent` label. Grant: `forge: [issues:write]`.
- to-tickets: publishes tickets with native blocking links, or writes local files
  `.scratch/<feature>/issues/NN-slug.md` — [to-tickets](https://github.com/mattpocock/skills/blob/9169c92c5e536f285f006f878095963b4afc675e/skills/engineering/to-tickets/SKILL.md).
  Grants: `forge: [issues:write]` or `write: [$REPO_ROOT/.scratch/**]`. A Linear tracker would need
  `mcp`.
- wayfinder: a map issue with child issues, `wayfinder:*` labels and native dependency links. It
  fires research subagents — [wayfinder](https://github.com/mattpocock/skills/blob/9169c92c5e536f285f006f878095963b4afc675e/skills/engineering/wayfinder/SKILL.md).
  Grants: `forge: [issues:read, issues:write]`, `run: [agents]`.
- research: a background agent reads primary sources and writes one Markdown file "where the repo
  already keeps such notes" — [research](https://github.com/mattpocock/skills/blob/9169c92c5e536f285f006f878095963b4afc675e/skills/engineering/research/SKILL.md).
  Grants: `network: public`, `web: [search]`, `write: [$REPO_ROOT/**/*.md]` (too broad, since the
  location is unknown in advance) and `run: [agents]`.
- ask-matt: instruction-only router; read-only.

**H. Vercel (ranks 54, 58).** Instruction-only.
- react-best-practices: 76 markdown rule files; `read` only.
- web-design-guidelines: reads the user's files plus a bundled `references/command.md`. It says
  "Do not fetch rules from the network" — [web-design-guidelines](https://github.com/vercel-labs/agent-skills/blob/5a37a6329fbad3666c3207392a6a7c0110e92efb/skills/web-design-guidelines/SKILL.md).
  Grant: `read: [$REPO_ROOT/**]`.

### Inferences
- The three superpowers mirrors are byte-identical, share one commit, and each sits at around
  935k–978k installs. Together they fill 9 of 65 slots (plus ranks 31, 33 and 35 just above this slice). That
  pattern suggests duplicated listings rather than independent demand. Weight per-skill patterns
  rather than raw slot counts.
- Lark's 24 entries are near-identical installs (972k–978k), consistent with one bundle installed as a
  set. Treat them as one capability profile with per-subcommand risk.

### Gaps
- skills.sh's meaning of "All Time (1,714,976)" is unclear: it is less than the 4.7M installs shown for
  rank 1. Install counts could not be checked against an independent counter.
- The belt credential file path is not documented in the skill ("stored locally").
- Whether Feishu offers an MCP server equivalent to lark-cli was not checked.

## Q2. Which capability patterns recur most? (counts over 65 entries / 60 distinct skills)

### Takeaway
The dominant pattern, 54 of 65 entries, is "use vendor X's CLI or MCP server with the user's own
account". Most of those entries make remote writes or spend money. Local-repo coding grants (git,
forge, run project-code) appear in fewer than 10 entries.

### Cited Findings (counts are from the records in Q1; sources there)
| # | Pattern | Entries (of 65) | Which |
|---|---|---|---|
| 1 | Vendor CLI or MCP holding the user's own credentials (login, keychain or token file) | **54** | lark 24 (keychain), belt 9, runcomfy 5, az/azd/Azure MCP 16 |
| 2 | Remote writes to a third-party SaaS or cloud (send, post, edit, approve, deploy) | **~42** | lark 19, belt 9, runcomfy 5, Azure ~9 |
| 3 | Spends money / metered paid jobs | **~16** | belt generation 6, runcomfy 5, Azure provisioning ~5 |
| 4 | CLI bootstrap outside the project (`curl \| sh`, `npm i -g`, `npx -y pkg`, `az/azd extension add`) | **~56** | belt 9, runcomfy 5, lark 24 (`npx @larksuite/cli install`, `npx -y @larksuite/whiteboard-cli`), Azure 16 (`npx -y @azure/mcp`, extensions), hyperframes 2 |
| 5 | Produces artifacts in an output location (downloads, exports, generated media, reports, plans) | **~25** | runcomfy 5, lark drive/doc/slides/sheets exports (~6, relative cwd only), azure-prepare/validate/visualizer, hyperframes 2, taste, research, to-tickets (local), lark-skill-maker, lark-apps |
| 6 | Uploads local files to a vendor | **≥13** | belt 9 (any local path, including `~/…`), lark drive/im/task/minutes uploads |
| 7 | Browser-based user login / device flow (QR, claim code) | **54** | belt login, lark auth login (QR required), az login, runcomfy login |
| 8 | Self-gated risk in the vendor tool (dry-run, high-risk exit code, draft-then-confirm, `ask_user` rule) | **40** | lark 24 (exit 10 / `--dry-run`), Azure 16 (global ask_user rule) |
| 9 | Runs project code (tests, builds, dev server, project CLI) | **~8** | implement, taste, hyperframes 2, azure-prepare/deploy/validate, lark-apps |
| 10 | Public web / documentation fetch | **~5** | research (public + search), lark-openapi-explorer (open.feishu.cn docs), taste (6 asset hosts), Azure docs via MCP |
| 11 | Issue tracker (forge or MCP or local files) | **4** | implement (read), to-spec, to-tickets, wayfinder (write, labels, native dependency links) |
| 12 | Headless browser with local CDP port / media tools (ffmpeg) | **3** | taste, hyperframes-core, hyperframes-creative |
| 13 | Long-running or background processes | **3** | lark-event (event bus daemon, `&`), taste (detached watchdog), hyperframes preview |
| 14 | Sub-agents | **2** | research, wayfinder |
| 15 | git commit | **2** | implement (current branch), lark-apps (commit + push to vendor remote via vendor credential helper) |
| 16 | Pure instructions (read only) | **3** (+3 stubs) | vercel ×2, ask-matt; lark vc/minutes/vc-agent are redirect stubs |
| 17 | Agent-harness hooks declared in frontmatter | **1** | taste (`Stop` hook running `gate.mjs`) |

Counted over the 60 distinct skills, pattern 1 is still 49 of 60 (82%).

### Inferences
- The contract's vocabulary is centred on the local repository: git, forge, run and paths. In this
  slice the centre of gravity is "act on a SaaS account through the vendor's tool". The repo-centric
  grants are needed by 6 mattpocock and HyperFrames skills, plus taste.
- Vendors are building their own confirmation layers: lark-cli's exit 10 and `--dry-run`, lark-mail's
  draft-then-`--confirm-send`, Azure's `ask_user` rule. These sit inside the CLI, where the harness
  cannot see or enforce them.

### Gaps
- Counts marked "~" depend on judgement. The read/write split of Azure skills is based on the
  dominant commands, not on every reference file. Some skills mix both.

## Q3. Which needs cannot be expressed cleanly today, and what general grant would cover them?

### Takeaway
Six recurring needs have no clean expression, and each maps to one general grant: a credentialed
service, spending money, an output directory, host suffixes, a local headless browser, and declared
binaries. Cloud changes (16 Azure entries) are explicitly excluded in 0.5.0.

### Cited Findings
- Contract: "Services that need the user's credentials … are reached through MCP servers the user
  configured, never with credentials in the run". Also "The user's own credentials MUST NOT be readable
  by the skill's agent or any process it starts: token files, keychain items, credential helpers,
  credential environment variables" — `contract/0.5.0/README.md` § Outward actions and credentials.
  lark-cli (keychain), belt (local file or `INFERENCE_API_KEY`), runcomfy (`~/.config/runcomfy/token.json`
  or `RUNCOMFY_TOKEN`) and az (`~/.azure`) all need exactly that (Q1 B, A, C, D).
- Contract: "Publishing packages, deploying and changing cloud resources have no capability in 0.5.0".
  This covers azure-deploy, azure-prepare (`azd up`), azure-compute, entra-app-registration,
  azure-aigateway, microsoft-foundry and lark-apps `+release-create` (Q1 D, B).
- Contract: in a session, `commands` patterns are "matching commands allowed". So
  `commands: [lark-cli **]` lets `im +messages-send` or `approval tasks approve` run unconfirmed, and
  outward status depends on the transport (MCP vs CLI), not the effect. The contract's own principle
  is "Outward actions are defined by their effect, not by the command line".
- Hosts: "IP literals, single-label names and wildcards are invalid". Yet RunComfy documents
  `*.runcomfy.net` / `*.runcomfy.com`; Azure uses per-resource hosts (`<account>.services.ai.azure.com`,
  `*.cognitiveservices.azure.com`); Lark uses tenant hosts (`<tenant>.feishu.cn`) (Q1 C, D, B).
- `localhost:<port>` needs a fixed port. taste-skill's Chrome CDP binds `--remote-debugging-port=0`
  (random) on 127.0.0.1 (Q1 F).
- `$TEMP_DIR` paths "MUST name files directly in it". taste-skill and Chrome create profile
  *directories* and an icon cache directory in `os.tmpdir()` (Q1 F).
- `run: install` covers "the project's package registries" and requires `run: project-code`.
  Bootstrapping a vendor CLI (`npm i -g @runcomfy/cli`, `npx -y @larksuite/whiteboard-cli`,
  `curl … | sh`) is not a project dependency. Lark already declares its prerequisite as data:
  `metadata.requires.bins: ["lark-cli"]` (Q1 B).
- research writes "where the repo already keeps such notes" (unknown path). The generation skills
  default to the cwd or `--output-dir` (Q1 G, C).

### Inferences — proposed general grants (fewer, broader values)
1. **`services: [<name>:read | <name>:write]` — "use service Y with the user's own account".**
   - It is satisfied either by an MCP server or by a *brokered credentialed CLI* that the user
     configured (lark-cli, belt, runcomfy, az, and later gh). The harness runs the CLI outside the
     sandbox, as it does an MCP server, so no credential enters the run.
   - `:read` calls are allowed. `:write` calls are outward and confirmed per call.
   - The read/write split per subcommand comes from a vendor- or harness-maintained profile. lark-cli
     already exposes it (risk metadata, exit 10, `--dry-run`).
   - This one grant would cover 54 of 65 entries. It also folds `forge` and `mcp server/tool` lists
     into one concept: forge is just the service of the repository's host.
2. **Spending as an outward class.** Paid generation and cloud provisioning are outward even when
   "read-like" (`belt app run`, `runcomfy run`, `azd up`). Either `services: <name>:spend` or a rule
   that metered calls are writes. Without it, 16 entries' main side effect (billing) is invisible at
   consent.
3. **`output: [<dir>]` / `$OUTPUT_DIR`.** A write-only artifact directory for downloads, renders,
   exports and reports. Generated media (MB–GB) should not go through code-diff review. This is
   simpler than enumerating `write` globs and covers ~25 entries.
4. **Host suffix entries or service-bundled host sets.** For example `network: [.runcomfy.net]`, or
   hosts implied by a `services` grant, are the alternative to `network: public`. Today the only
   option for Azure and Lark tenant hosts is `public`, an overly broad grant.
5. **`browser: headless`.** A harness-provided local Chromium with a private profile and any loopback
   CDP port. Used by taste and hyperframes, and by agent-browser in ranks 1–35. It replaces fixed
   `localhost:<port>` plus temp-dir gymnastics.
6. **`requires: [bins]` (declared, installed by the user or harness outside the run).** Replaces
   runtime bootstraps (`curl | sh`, `npm i -g`, `npx -y`) with a consent-time prerequisite. This keeps
   `run: install` meaning "project dependencies" only.
7. Not covered and arguably out of scope: harness hooks in frontmatter (taste `Stop` hook),
   long-running daemons (lark-event bus), and git push to a vendor remote with a vendor credential
   helper (lark-apps). Under (1), the last could be `services: lark:write`.

### Gaps
- No vendor-published read/write classification of CLI subcommands was found except lark-cli's
  runtime risk gate. Whether vendors would maintain such profiles is unknown.
- It was not verified whether brokered-CLI execution, as opposed to MCP, is implementable in any
  harness today.

## Q4. Which current grants are never or rarely needed in ranks 36–100?

### Takeaway
Most fine-grained repo grants go unused in this slice. `git: rewrite`, `git: worktree`, `git: push` to
origin and `forge: pulls:*` are needed by 0 entries; `git: branch` by 0. `run: agents` and
`web: search` appear 1–2 times, `$USER_HOME` reads have no legitimate use, and `commands` patterns are
the natural fit for CLI wrappers but useless without credentials.

### Cited Findings (from the Q1 records)
| Grant | Entries needing it (of 65) | Notes |
|---|---|---|
| `git: rewrite`, `git: worktree` | 0 | — |
| `git: branch` | 0 | implement commits to the *current* branch |
| `git: commit` | 2 | implement; lark-apps (vendor remote) |
| `git: push` | 1 | lark-apps only, to a Miaoda remote via `+git-credential-init`, not the repository's origin |
| `forge: pulls:read/write` | 0 | — |
| `forge: issues:read` / `issues:write` | 2 / 3 | implement / to-spec, to-tickets, wayfinder (needs labels and native dependency links; tracker may be Linear via MCP or local files instead) |
| `run: agents` | 2 | research, wayfinder |
| `web: search` | 1 | research |
| `run: install` (project deps) | ~3 | hyperframes-creative (pinned devDeps), azure-prepare (`npm install`), lark-apps (`npm`) |
| `run: project-code` | ~8 | see Q2 #9 |
| `mcp` | 13–16 | Azure (the repo's own `azure` MCP server) |
| `commands` | ~38 would *want* it | `lark-cli **`, `belt app run **`, `runcomfy run **`; but the commands cannot run without the user's credential (isolated) or run unconfirmed (session) |
| `$USER_HOME` read | 0 legitimate | Only credential stores (`~/.config/runcomfy`, `~/.azure`) or user media (`~/Pictures` for belt uploads) |
| `$SKILL_STATE` | 0 declared, ~2 would fit | taste's cross-project history (`TASTE_SKILL_RECENT`), icon cache |
| `$TEMP_DIR` files | 0 fit the rule | taste needs temp *directories* |

### Inferences
- In this slice, `git`'s six values and `forge`'s four values could collapse to "git: local history"
  plus a `services` grant (Q3-1), with no loss for any skill observed.
- `~/.config/runcomfy/token.json` (and probably belt's stored credential) is not on the
  forbidden-target list. The list is name-based and cannot keep up with every vendor CLI. That is
  another argument for brokering credentialed CLIs rather than enumerating token paths.

### Gaps
- The other researcher's data for ranks 1–35 was not checked. Counts here cover ranks 36–100 only and
  should be merged before final totals.
