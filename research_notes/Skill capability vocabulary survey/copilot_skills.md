# GitHub Copilot ecosystem (VS Code agent, Copilot CLI, cloud/coding agent): capability needs

Scope: Copilot's own customization mechanisms as of 2026-12-08, plus 54 items in `copilot_skills.tsv` in this folder:
- 21 MCP servers from the GitHub MCP Registry;
- 10 Copilot-related VS Code extensions;
- 12 repos or artifact sets found by `gh` code search on Copilot paths;
- 11 awesome-copilot items and populations.

About 20 items were deep-read:
- github-mcp-server README;
- the manifests of Copilot Chat, Pull Requests, Copilot for Azure, modernization, mssql, Foundry Toolkit and Cosmos DB;
- skills, agents and setup steps in vscode, dotnet/runtime, github/docs, dotnet/sdk and gh-aw;
- awesome-copilot agents and hooks.

The rest were scanned.

Scratch files are in `/private/tmp/claude-501/s/638271843482/scratchpad/scan_copilot/`:

| File | Contents |
|---|---|
| `fetch_reg.py` + `registry.json` | full registry dump |
| `market.py`, `manif.py` + `manifests/` | marketplace installs and `contributes` |
| `codesearch.sh` + `codesearch.tsv` + `stars.json` | 4,500 code-search hits over 2,880 repos |
| `scan.py` + `repos_scan.json` | per-artifact heuristic scan of 15 sparse clones |
| `fm.py` / `ac_agents.json` / `ac_scan.json` | `tools:` field analysis of awesome-copilot |
| `rows.py` | generates the TSV |

The awesome-copilot *skills* (493 rows) are already in `top_starred.tsv`. I did not redo them; the main cross-reference is below.

## How Copilot does skills, instructions, prompts, agents, extensions and permissions (Dec 2026)

### Takeaway
Copilot now runs every customization type across four surfaces: VS Code, Copilot CLI, the Copilot app, and the cloud agent (formerly the "coding agent"). All four read Agent Skills (`SKILL.md`) from `.github/skills`, `.claude/skills` or `.agents/skills`, and `~/.copilot/skills`.

VS Code has become a multi-harness host, with Copilot, Claude, Codex and a deprecated "Local" harness that is removed in Feb 2027. Prompt files, handoffs and user-defined tool sets live only in the Local harness, so they are being retired.

No Copilot file format declares effects. The only per-artifact restriction is a `tools:` list in agent and prompt files, plus server-side MCP `tools` allowlists in the cloud agent. Enforcement sits in per-surface approval settings, the CLI's allow/deny patterns and the cloud agent's firewall.

### Cited Findings
**Skills**
- Skill locations by harness ([VS Code skills reference](https://code.visualstudio.com/docs/agents/reference/agent-skills-reference)):
  - Copilot harness: `.github/skills/` (project) and `~/.copilot/skills/` (personal);
  - Claude harness: `.claude/skills/`;
  - Codex harness: `.agents/skills/`;
  - Local harness: reads all of the above.
- Skill frontmatter fields: `name` (must match the directory; "Names with invalid characters cause the skill to silently fail to load"), `description` (≤1024), `argument-hint`, `user-invocable`, `disable-model-invocation`, and experimental `context: fork` ("run the skill in a dedicated subagent context"). **`allowed-tools` is not documented** ([VS Code skills reference](https://code.visualstudio.com/docs/agents/reference/agent-skills-reference)).
- Extensions contribute skills through `contributes.chatSkills: [{path}]` ([VS Code skills reference](https://code.visualstudio.com/docs/agents/reference/agent-skills-reference)).
- MCP servers can also provide skills. This is experimental and behind `chat.agentHost.mcpSkills.enabled`, with a separate "Allow Skills from <server>?" prompt ([VS Code Agent Skills](https://code.visualstudio.com/docs/copilot/customization/agent-skills)).
- github-mcp-server bundles skills behind `--features=skills` ([github-mcp-server README](https://github.com/github/github-mcp-server)).
- GitHub docs say skills work in:
  - the Copilot app;
  - Copilot CLI;
  - the cloud agent and code review;
  - VS Code, Visual Studio and JetBrains agent mode.
  ([About agent skills](https://docs.github.com/en/copilot/concepts/agents/about-agent-skills))
- Skill locations per GitHub docs:
  - project: `.github/skills`, `.claude/skills` or `.agents/skills`;
  - personal: `~/.copilot/skills` or `~/.agents/skills`;
  - cloud sandbox sessions: `.copilot/skills` in the user's dotfiles repo.

  `gh skill` installs skills from GitHub repos ([About agent skills](https://docs.github.com/en/copilot/concepts/agents/about-agent-skills)).
- The CLI's `/add-dir` "Allow[s] file access to a directory and load[s] its skills and agents as trusted configurations". It loads skills from `.github/`, `.agents/` and `.claude/` ([CLI command reference](https://docs.github.com/en/copilot/reference/cli-command-reference)).

**Instructions**
- Instruction files:
  - `.github/copilot-instructions.md` or `AGENTS.md` (project-wide);
  - `.github/instructions/<name>.instructions.md` with `applyTo` (a glob relative to the workspace root, e.g. `tests/**/*.py`);
  - `description` (Local only), which "is not an extra restriction on `applyTo`".

  Claude rules use `paths`; Codex uses directory `AGENTS.md` instead of globs ([VS Code custom instructions](https://code.visualstudio.com/docs/copilot/customization/custom-instructions)).

**Prompt files**
- Prompt files: `.github/prompts/*.prompt.md`, with frontmatter `description`, `name`, `argument-hint`, `agent` (ask/agent/plan/custom), `model` and `tools` ([VS Code prompt files](https://code.visualstudio.com/docs/copilot/customization/prompt-files)).
  - Tool priority is prompt-file tools, then the referenced agent's tools, then the default tools.
  - "If a given tool is not available when running the prompt, it is ignored."
  - "Prompt files run only in Local harness sessions, which are deprecated and scheduled for removal in February 2027."

**Custom agents**
- Locations: `.github/agents` and `~/.copilot/agents` (`.agent.md` or `.md`), plus `.claude/agents` and `~/.claude/agents` in Claude format. Org agents are detected automatically, and `.chatmode.md` should be renamed to `.agent.md` ([VS Code custom agent reference](https://code.visualstudio.com/docs/agents/reference/custom-agent-file-reference)).
- Copilot-schema fields, as listed in that reference:
  - `tools`, `agents`, `model`, `model-policy`, `reasoning-effort` and `skills`;
  - `deferred-tool-loading`, `strict-tools-list` and `include-custom-instructions`;
  - `github: {toolsets, permissions}`;
  - `user-invocable` and `disable-model-invocation`;
  - `target` (`vscode` | `github-copilot`);
  - `mcp-servers`, `handoffs` (Local) and `hooks`.
- The editor recognises some fields but "not forwarded when agents are converted to SDK configuration": `model-policy`, `mcp-servers`, `github`, `deferred-tool-loading`, `strict-tools-list` and `include-custom-instructions` ([VS Code custom agent reference](https://code.visualstudio.com/docs/agents/reference/custom-agent-file-reference)).
- Tool syntax ([VS Code custom agent reference](https://code.visualstudio.com/docs/agents/reference/custom-agent-file-reference)):
  - Copilot aliases `execute`, `read`, `edit`, `search`, `agent`, `web` and `todo`; `*` means all;
  - `browser/<tool>`, `notebook/<tool>`, `vscode/<tool>`, `<extensionId>/<tool>` and `<server>/*`;
  - "User-defined tool sets are deprecated and unsupported in Copilot."
- GitHub's agent reference ([Custom agents configuration](https://docs.github.com/en/copilot/reference/custom-agents-configuration)):
  - `tools` unset means all tools, `["*"]` means all, and `[]` disables all.
  - The aliases have compatible names: `execute`=`shell`/`Bash`/`powershell`, `read`=`Read`, `edit`=`Edit`/`Write`/`MultiEdit`, `search`=`Grep`/`Glob`, `agent`=`Task`/`custom-agent`, `web`=`WebSearch`/`WebFetch` ("Not applicable in cloud"), `todo`=`TodoWrite`.
  - "All unrecognized tool names are ignored."
  - `mcp-servers` takes secrets as `${{ secrets.NAME }}`, which must be Agents secrets named `COPILOT_MCP_*`.
- The VS Code docs warn that instructions such as "do not edit files" are not a permission boundary, and that "Tool restrictions differ by harness" ([VS Code custom agents](https://code.visualstudio.com/docs/copilot/customization/custom-agents)).

**VS Code permissions**
- Permission levels ([VS Code approvals](https://code.visualstudio.com/docs/agents/run/approvals)):
  - Copilot harness: Manual (default), Assisted and Allow all;
  - Local harness: Default, Allow all, Autopilot (preview);
  - Claude: Ask Before Edits, Edit Automatically, Plan, Auto, Bypass;
  - Codex: Default, Auto-Review, Full Access.
- Terminal rules ([VS Code approvals](https://code.visualstudio.com/docs/agents/run/approvals)):
  - `chat.tools.terminal.autoApprove` maps prefix or `/regex/` patterns to `true`/`false`, or to `{approve, matchCommandLine}`;
  - rules match each subcommand by default;
  - "An explicit ask rule wins over a matching allow rule";
  - the Copilot harness reads these rules **from User settings only**, while Local also applies Workspace rules.
- Other approval settings ([VS Code approvals](https://code.visualstudio.com/docs/agents/run/approvals)):
  - `chat.tools.global.autoApprove`;
  - `chat.tools.eligibleForAutoApproval`, which an org policy can use to mark tools ineligible; in the Copilot harness this removes "Allow all";
  - `chat.tools.urls.autoApprove`: the Local harness splits approval into `approveRequest` and `approveResponse`;
  - "Assisted" lets a model auto-approve.
- VS Code security model ([VS Code AI security](https://code.visualstudio.com/docs/agents/run/security)):
  - Workspace `.vscode/mcp.json` and `.mcp.json` inherit Workspace Trust. "Once you trust the project, workspace MCP configurations can start without a separate trust prompt."
  - The terminal sandbox exists, but "Outbound network access is allowed by default in the Copilot sandbox".
  - Sensitive-edit approval "isn't a file-read restriction" and "Auto-approval modes can bypass these checks".

**Copilot CLI permissions**
- Copilot CLI ([CLI allowing tools](https://docs.github.com/en/copilot/how-tos/copilot-cli/use-copilot-cli/allowing-tools)):
  - `--allow-tool` and `--deny-tool` take `shell`, `shell(git commit)`, `shell(git:*)`, `write`, `write(<path>)`, `read` and `SERVER(tool)`;
  - "Deny rules always take precedence over allow rules", including under `--allow-all`;
  - `--available-tools` and `--excluded-tools` filter what the model sees;
  - approvals persist to `~/.copilot/permissions-config.json`;
  - URL approvals persist to `allowedUrls` in `~/.copilot/settings.json`;
  - admins can block allow-all.
- More CLI defaults ([Configure Copilot CLI](https://docs.github.com/en/copilot/how-tos/copilot-cli/set-up-copilot-cli/configure-copilot-cli)):
  - the CLI can reach cwd, subdirectories and the system temp dir by default (`--disallow-temp-dir`);
  - every URL needs approval by default (`--allow-url`, `--deny-url`, `--allow-all-urls`);
  - trusted folders live in `trustedFolders` in `~/.copilot/config.json`.
- Further CLI config ([CLI command reference](https://docs.github.com/en/copilot/reference/cli-command-reference)):
  - repo settings live in `.github/copilot/settings.json` and `.github/copilot/settings.local.json`;
  - credentials go to the system store, or "a plain text file under `~/.copilot/`";
  - there is a sandbox with a proxy CA (`copilot sandbox ca`).
- `/sandbox enable` restricts commands, but "Local sandboxing does not run the CLI itself in a sandbox" ([Use Copilot CLI](https://docs.github.com/en/copilot/how-tos/use-copilot-agents/use-copilot-cli)).

**Cloud agent sandbox**
- The firewall is on by default ([Customize the agent firewall](https://docs.github.com/en/copilot/how-tos/use-copilot-agents/coding-agent/customize-the-agent-firewall)):
  - it applies only to processes started via the agent's Bash tool, plus the built-in Playwright MCP;
  - it "does not apply directly to other MCP servers" or to setup-step processes;
  - domain entries include subdomains, and URL entries are limited to that scheme, host and path;
  - org rules are additive and "cannot be deleted at the repository level".
- The recommended allowlist has about 215 entries ([Copilot allowlist reference](https://docs.github.com/en/copilot/reference/copilot-allowlist-reference)):
  - GitHub content hosts;
  - about 26 OS package repos and 11 container registries;
  - about 130 language-registry hosts across 12 languages;
  - about 23 CA/OCSP hosts and 6 Playwright browser hosts;
  - Terraform and HashiCorp hosts, k8s, and the Azure metadata IP `168.63.129.16`.
- `copilot-setup-steps.yml` ([Customize the agent environment](https://docs.github.com/en/copilot/how-tos/use-copilot-agents/coding-agent/customize-the-agent-environment)):
  - it lives at `.github/workflows/copilot-setup-steps.yml` with a single job named `copilot-setup-steps`;
  - only `steps`, `permissions`, `runs-on`, `services`, `snapshot` and `timeout-minutes` (≤59) are honoured;
  - it runs on Ubuntu x64 or Windows; the firewall is "not compatible with Windows" or self-hosted runners;
  - it does not apply to cloud-sandbox sessions.
- Cloud agent MCP ([Extend cloud agent with MCP](https://docs.github.com/en/copilot/how-tos/use-copilot-agents/coding-agent/extend-coding-agent-with-mcp)):
  - the JSON is entered in repo Settings → Copilot → MCP servers;
  - `tools` is required ("strongly recommend that you allowlist specific read-only tools");
  - secrets must be named `COPILOT_MCP_*`;
  - GitHub and Playwright MCP are on by default, and the GitHub server uses "a specially scoped token that only has read-only access to the current repository";
  - "Copilot will be able to use the tools provided by the server autonomously, and will not ask for your approval".
- MCP admin policy offers "Allow all" or "Registry only" with an MCP registry URL. GitHub's own enforcement page says name/ID matching "can be bypassed by editing configuration files", and suggests a stricter URL allowlist in `managed-settings.json` ([Restrict based on registry](https://docs.github.com/en/copilot/how-tos/administer-copilot/manage-mcp-usage/restrict-based-on-registry); [MCP allowlist enforcement](https://docs.github.com/en/copilot/reference/enterprise-administrators/mcp-allowlist-enforcement)). These two details come from search snippets; I did not read the pages in full.

**GitHub Agentic Workflows (gh-aw)**
- Workflow frontmatter has `permissions:` (Actions scopes), `tools:` (`edit`, `bash: [allowlist]`, `github: {toolsets}`), `network: allowed:` and `safe-outputs:` ([gh-aw frontmatter](https://github.github.com/gh-aw/reference/frontmatter/)).
  - `network.allowed` takes ecosystem identifiers such as `defaults`, `github`, `python`, `node`, `containers` and `playwright`, plus domains (subdomains included).
  - `blocked:` wins over allow.
  - `network: {}` "blocks all network access".
  - The AWF firewall enforces it ([gh-aw network](https://github.github.com/gh-aw/reference/network/)).
- Safe outputs are typed writes: create-issue, add-comment, create-pull-request, push-to-pull-request-branch, add-labels, dispatch-workflow, Jira and Linear connectors, upload-asset and others. Separate jobs perform them "without giving the agentic portion of the workflow any write permissions", with a `max` per operation ([gh-aw safe outputs](https://github.github.com/gh-aw/reference/safe-outputs/)).

### Inferences
- GitHub ships a third, effect-based permission model next to the editor's tool-approval model, and it is closer to the hardened-skill contract than any other in this survey:
  - gh-aw has read-only `permissions` plus brokered `safe-outputs`;
  - network ecosystems are enforced by a firewall;
  - the cloud agent has a read-only repo token and a firewall.
- The cloud agent is effectively the "isolated profile" of the contract, with one difference: MCP tools run without approval, and setup steps run outside the firewall.
- Prompt files and Local-only fields (handoffs, tool sets, `agents:`) are on the way out. A contract mapping should target skills plus `.agent.md` `tools:`.

### Gaps
- I could not confirm whether the Copilot harness treats an agent's `tools:` list as a hard allowlist in VS Code. The VS Code reference does not say so, and `strict-tools-list` implies that required tools are added implicitly. GitHub's reference implies an allowlist on GitHub surfaces.
- The CLI `url(...)` permission pattern syntax and the CLI hook file locations were not in the fetched pages; the CLI reference is ~490k characters and I read only the first 200k.
- The default terminal auto-approve allow and deny lists and the `chat.tools.edits.autoApprove` sensitive-file globs are not on the fetched pages.

## Most-used Copilot skills, agents, prompts, instructions, extensions and MCP servers

### Takeaway
No install or usage counts exist for Copilot skills, agents, prompts or instructions. awesome-copilot has none, and GitHub's code search sorts by relevance, not stars. Ranking signals used:
- **GitHub MCP Registry:** 1,140 servers. The API exposes only `x-github.stargazer_count` and returns servers in star order.
- **VS Code Marketplace:** real install counts.
- **Code search:** repo stars for the 2,880 repos returned.

The heaviest Copilot customization users are large Microsoft and GitHub monorepos: vscode, dotnet/*, Azure SDKs, github/docs and gh-aw. The most-installed extensions bundle many agents, skills and LM tools at once.

### Cited Findings
- `https://api.mcp.github.com/v0/servers` returned 1,140 servers on 2026-12-08 (my dump: `registry.json`). Fields are `server` (name, packages, remotes, repository) and `x-github` (stars, license, topics). There is no install count.
  - 903 of 1,140 (79%) list a `remotes` endpoint.
  - Package hints: uvx 84, npx 82, docker 24.
  - Top by stars: markitdown 200k, netdata 82k, context7 66k, chrome-devtools-mcp 62k, playwright-mcp 41k, github-mcp-server 35k, serena 32k, openseo 30k, skyvern 24k, apify 20k, unity-mcp 17k, desktop-commander 11k, firecrawl 8k, notion 4.7k, dbhub 4.1k, azure 3.9k, supabase 3.0k, figma 2.5k, stripe 2.1k, azure-devops 2.1k, Microsoft Learn 2.0k ([GitHub MCP Registry API](https://api.mcp.github.com/v0/servers)).
- A secondary source counted 771 servers in the GitHub registry on Nov 8, 2026 against 58,585 in the official MCP registry ([jwatte.com](https://jwatte.com/blog/github-mcp-registry-what-microsoft-picked.md)). The count has grown since, so treat that figure as dated.
- VS Code Marketplace installs (extensionquery API, 2026-12-08):
  - GitHub Copilot Chat 79.6M, with 39 LM tools, 6 tool sets, 13 built-in skills, 4 prompt files and a built-in GitHub MCP provider;
  - GitHub Pull Requests 37.8M, with 10 LM tools and 6 skills;
  - mssql 10.1M (23 tools, MCP provider); SonarQube for IDE 4.8M (4 tools); Cosmos DB 3.7M (5 skills, 8 tools);
  - GitHub Copilot for Azure 2.36M (9 agents, 7 prompts, MCP provider); GitHub Copilot modernization 1.96M (65 tools, 45 skills, 15 agents, 4 MCP servers);
  - Azure MCP Server 1.80M; Foundry Toolkit 1.63M (22 tools, 3 skills, 2 agents);
  - ms-python 248M, which contributes 6 LM tools including `installPythonPackage`.

  Source: [VS Code Marketplace](https://marketplace.visualstudio.com/) API, manifests in `scan_copilot/manifests/`.
- Copilot Chat's tool sets, from its `package.json`:
  - `edit` = createDirectory, createFile, createJupyterNotebook, editFiles, editNotebook, rename;
  - `execute` = runNotebookCell, executionSubagent;
  - `read` = getNotebookSummary, problems, readFile, viewImage, readNotebookCellOutput, skill;
  - `search` = changes, codebase, fileSearch, listDirectory, textSearch, searchSubagent, usages;
  - `vscode` = getProjectSetupInfo, installExtension, memory, newWorkspace, resolveMemoryFileUri, runCommand, switchAgent, toolSearch, vscodeAPI;
  - `web` = fetch, githubRepo, githubTextSearch.

  Its built-in skills include `create-agent`, `create-hook`, `create-instructions`, `create-skill`, `init`, `install-vscode-extension` and `troubleshoot` ([GitHub.copilot-chat 0.48.1 manifest via Marketplace](https://marketplace.visualstudio.com/items?itemName=GitHub.copilot-chat)).
- Code search ran 6 queries × ≤1,000 hits: `path:.github/agents`, `.github/skills` SKILL.md, `.github/prompts`, `.github/chatmodes`, `.github/instructions`, and `copilot-setup-steps.yml`. They hit 2,880 repos ([GitHub code search API](https://docs.github.com/en/rest/search/search#search-code)). Repo trees I listed:

  | Repo | Skills | Instructions | Agents | Other |
  |---|---|---|---|---|
  | microsoft/vscode | 54 | 33 | 1 | 2 hook files, setup steps on `vscode-large-runners-ubuntu-8-core` |
  | github/gh-aw | 68 | | 12 | |
  | dotnet/runtime | 24 | 26 | 3 | |
  | Azure/azure-sdk-for-python | 23 | 6 | 1 | 3 prompts, hooks |
  | Azure/azure-sdk-for-net | 19 | | 1 | hooks |
  | dotnet/msbuild | 17 | 12 | 8 | |
  | microsoft/vscode-docs | 17 | | | hooks |
  | dotnet/aspnetcore | 11 | 7 | | `.vscode/mcp.json` |
  | github/docs | | | 6 | |
  | microsoft/playwright | | | | 3 setup-steps files |

  Source: repo trees via `gh api` ([microsoft/vscode](https://github.com/microsoft/vscode/tree/main/.github/skills), [github/gh-aw](https://github.com/github/gh-aw), [dotnet/runtime](https://github.com/dotnet/runtime/tree/main/.github)).
- awesome-copilot clone at 2026-12-08 ([github/awesome-copilot](https://github.com/github/awesome-copilot)):
  - 226 agents, 196 instructions, 474 skill dirs, 116 plugins (`agent-plugins.org` schema);
  - 9 hooks, 8 gh-aw workflows, 43 Copilot-app "canvas" extensions;
  - a root `mcp.json` (gh-aw MCP).

  No featured list or usage metric exists in the repo.

### Inferences
- In Copilot, "most used" artifacts are mostly *bundled*: a single extension install delivers dozens of skills, agents, tools and MCP servers (modernization: 45 skills + 15 agents + 65 tools + 4 MCP servers). A contract has to work for skill packs that arrive inside an extension, whose own code and tools run with the editor's full privileges.
- Repos with the most Copilot artifacts are enterprise monorepos. Their skills are CI-triage and release workflows over GitHub, Azure DevOps and internal services, not general-purpose skills.

### Gaps
- No per-skill or per-agent usage data exists anywhere I found. `gh skill` install telemetry is not public.
- Code search results are a relevance-ranked sample capped at 1,000 per query, not a census. High-star repos missing from the sample, such as microsoft/vscode, were added by hand.
- The registry's star counts are for the *repo*, so markitdown's 200k stars measure the library, not MCP usage.

## How the Copilot population differs from the other ecosystems

### Takeaway
Copilot customizations are GitHub-native and enterprise-heavy:
- forge operations across *many* repos, Actions/CI, and Azure DevOps;
- cloud services, mostly Azure, reached through MCP or extension tools rather than CLIs with the user's credentials;
- environment setup moved into `copilot-setup-steps.yml`, before and outside the agent.

They declare tools per artifact more often than any other ecosystem (66% of agents), but in editor-specific vocabularies.

### Cited Findings
- In my 54-row TSV:
  - 40 rows name at least one service, and 26 write to a service;
  - 11 spend money (Azure, Stripe, Supabase, Mongo Atlas, Cosmos RUs, HCP Terraform, Firecrawl, Foundry evals);
  - forge write 9, forge read 9;
  - mcp_servers: local 22, remote 17;
  - fits_current_vocab: y 17, partial 31, n 6 (`copilot_skills.tsv`).
- awesome-copilot skills ([top_starred.tsv rows](./top_starred.tsv)):
  - categories: 224 of 493 instruction-only, 107 coding-workflow, 35 api-client, 32 browser, 28 infra-cloud;
  - top services: github 25, azure 14, arize 8, aws 5;
  - bins: python 59, npm 43, git 38, pip 33, java 30, gh 25, dotnet 18, az 14.

  Java, .NET and Azure appear more often here than in the Claude-centric populations.
- Heuristic scan of vscode, dotnet/* and Azure SDK skills (`repos_scan.json`):
  - `gh run view/download/rerun` and `gh pr checks` dominate;
  - hosts include `dev.azure.com`, `helix.dot.net`, `devdiv.visualstudio.com`, `apiview.dev` and internal dashboards on `*.azurewebsites.net`.
- vscode `sweeper-implement` reads a separate state repo and then runs `gh pr create`. `migrate-issues` moves issues between repos ([microsoft/vscode .github/skills](https://github.com/microsoft/vscode/tree/main/.github/skills)).
- Setup steps install packages and start services *before* the agent runs ([vscode](https://github.com/microsoft/vscode/blob/main/.github/workflows/copilot-setup-steps.yml); [github/docs](https://github.com/github/docs/blob/main/.github/workflows/copilot-setup-steps.yml); [dotnet/runtime](https://github.com/dotnet/runtime/blob/main/.github/workflows/copilot-setup-steps.yml)):
  - vscode: `apt-get install`, then starts an `xvfb` service;
  - github/docs: starts Elasticsearch on `localhost:9200` with `id-token: write`;
  - dotnet/runtime: downloads libmsquic from packages.microsoft.com and restores the full solution.

### Inferences
- **Forge scope is the biggest gap in the Copilot population.** 0.5.0 limits `forge` to "the repository's own forge project", but Copilot artifacts routinely read other repos: githubRepo appears in 30% of agents with a `tools:` list, GitHub MCP search and sweeper state repos do the same. They write to other repos (issue migration) and touch Actions (logs, artifacts, rerun), which is outside `issues`/`pulls`.
- Installs and background services are pushed into a pre-session environment step that the repo owner reviews, not the skill. A harness could map `run: install` to "the environment was provisioned", and a `background` grant may matter less here than in Claude Code skills.

### Gaps
- My per-item fields for the repo rows are heuristic (regex over skill text). The flags `spend`, `agent` and `make` produced many false positives and were not used for counts.

## Counts for each current and proposed grant (54 Copilot rows, plus awesome-copilot populations)

### Takeaway
`services` (40 rows), `mcp` (39) and network `hosts` (40) dominate. `forge` beyond the own repo and `agent_config: settings` (10) are Copilot-typical. `browser` (9), `background` (9), `subagents` (12), `output` (12) and `bundled_scripts` (9) are moderate.

### Cited Findings
All counts are from `copilot_skills.tsv` unless noted.

**exec**
- none 19, specific-bins 15, project-code 20.
- The proposed `tools/requires: [bins]` would cover the 15 specific-bins rows, for example `gh`, `az`, `npx`, `uvx` and `dotnet`.

**network**
- hosts 40, public 7, localhost 2, none 5.
- Three more rows need `localhost:<port>`: the Playwright agents, github/docs setup steps, and Chrome DevTools.

**git**
- none 35, read 3, local 11, push 5.
- This fits the proposed read|local|push collapse.

**forge**
- read 9, write 9.
- At least 6 rows need cross-repo or Actions/CI operations that 0.5.0 cannot express: github-mcp-server, vscode skills, vscode-docs, Pull Requests `doSearch`, dotnet/runtime and gh-aw.

**services and spend**
- services 40, service_writes 26, spends_money 11.
- installs_software 16.

**agent_config**
- memory 3 (serena, dotnet/sdk, aspnetcore AGENTS.md updates).
- settings 10: Copilot Chat `create-*` skills, gh-aw, playwright `init-agents`, awesome-copilot hooks, github-actions-expert editing `.github/workflows`, SonarLint settings, janitor.

**Other proposed grants**

| Grant | Count | Examples |
|---|---|---|
| browser | 9 | isolated: playwright-mcp, playwright agents, vscode; user-session: chrome-devtools; editor preview: `openSimpleBrowser` |
| background_process | 9 | |
| subagents | 12 | |
| output_dir | 12 | |
| bundled_scripts | 9 | |
| provider-side generation | 1 | Foundry Toolkit evals |

**Sources outside the TSV**
- awesome-copilot agents (`ac_agents.json`):
  - `openSimpleBrowser` appears in 28 of 226 agents (preview need);
  - `vscode/memory` in 11 (memory need);
  - `vscode/installExtension` in 5.
- awesome-copilot skills ([top_starred.tsv](./top_starred.tsv)):
  - git: local 27, read 11, push 10;
  - forge: read 11, write 10;
  - agent_config: memory 9, settings 5;
  - browser 32, subagents 24, bundled_scripts 50, output_dir 58, installs 87;
  - fits: y 277, n 159, partial 57.

### Inferences
- The proposed `services: <name>: read|write|spend` covers most of the "partial" and "n" rows: Azure, Stripe, Supabase, Atlassian, ADO, GitLab and Mongo.
- Copilot already has the credential-injection shape the proposal describes. Cloud-agent MCP `env` and `headers` reference `COPILOT_MCP_*` secrets, and agent YAML uses `${{ secrets.X }}`. This is a direct precedent for "credentials injected by the harness and declared like Cursor plugin `variables`".

### Gaps
- Several counts come from the heuristic scanner. Treat counts within about ±3 as indicative only.

## Copilot `tools:` lists: precedent for an effect-based vocabulary, or a conflict?

### Takeaway
They are a **precedent for per-artifact least privilege**, but they name *tools*, not *effects*. They also conflict with an effect vocabulary in three ways:
1. Names drift between releases and harnesses (`runCommands` became `execute/runInTerminal`; `fetch` became `web/fetch`).
2. Unknown names are silently ignored, so a typo fails open toward fewer tools but also hides intent.
3. They cannot express arguments: which paths, which hosts, which `gh` subcommands, read versus write on an MCP server.

A harness can map a `tools:` list to a *ceiling* of abstract actions mechanically. The reverse also works: a manifest's grants can generate a `tools:` list for Copilot surfaces.

### Cited Findings
- 176 of 268 agent and prompt artifacts declare `tools:`: 167 of 226 awesome-copilot agents plus 9 of 42 repo agents and prompts. My classification of their entries into abstract actions (`fm.py`/inline mapping):

  | Abstract action | Share of artifacts with `tools:` | Example tool names |
  |---|---|---|
  | search/read | 84% | |
  | edit | 75% | |
  | exec | 66% | |
  | read | 64% | |
  | fetch | 40% | |
  | editor-specific (no abstract action) | 33% | installExtension, runCommand, newWorkspace, openSimpleBrowser, vscodeAPI, memory |
  | cross-repo forge read | 30% | githubRepo/githubTextSearch |
  | named MCP tools | 22% | microsoft.docs.mcp 15, azure_* tools, create_issue/update_issue |
  | `server/*` | 15% | |
  | todo | 13% | |
  | web (fetch+search) | 11% | |
  | sub-agent | 10% | |

- Legacy unqualified names are still common: `codebase` 69, `githubRepo` 50, `runCommands` 42, `fetch` 27. Qualified names such as `edit/editFiles` 87 and `execute/runInTerminal` 28 also appear (`ac_agents.json`).
- github/docs agents use `['read','edit/editFiles','search','web','github/*','execute']`, and dotnet/sdk uses `[execute, read, edit, search, agent, todo]`. These alias sets map almost one-to-one to the contract's read, edit, exec, fetch/search, MCP and sub-agent actions ([github/docs agents](https://github.com/github/docs/tree/main/.github/agents); [dotnet/sdk agents](https://github.com/dotnet/sdk/tree/main/.github/agents)).
- GitHub documents the alias table across ecosystems ([Custom agents configuration](https://docs.github.com/en/copilot/reference/custom-agents-configuration)):
  - `execute` = shell/Bash/powershell;
  - `edit` = Edit/Write/MultiEdit;
  - `search` = Grep/Glob;
  - `agent` = Task;
  - `web` = WebSearch/WebFetch.

  "All unrecognized tool names are ignored." The VS Code docs say tool lists differ by harness and that editor completions "don't confirm that a tool is available at runtime" ([VS Code custom agents](https://code.visualstudio.com/docs/copilot/customization/custom-agents)).
- The CLI's `--allow-tool 'shell(git:*)' --deny-tool 'shell(git push)'` and `write(<path>)` add *arguments*, much like the contract's command patterns and paths ([CLI allowing tools](https://docs.github.com/en/copilot/how-tos/copilot-cli/use-copilot-cli/allowing-tools)).
- The `github: {toolsets, permissions}` agent field is listed in the VS Code reference, but it is not forwarded to the SDK ([VS Code custom agent reference](https://code.visualstudio.com/docs/agents/reference/custom-agent-file-reference)). It is the only Copilot artifact field that names forge permissions.

### Inferences
- **Mapping tools to grants (ceiling):**

  | Copilot tool | Contract grant |
  |---|---|
  | `read` / `search` | `read` (paths still come from the manifest) |
  | `edit` | `write` |
  | `execute` | `run: project-code` or `commands` |
  | `web` | `network` + `web: search` |
  | `agent` | `run: agents` |
  | `<server>/*` | `mcp: [server/*]` (0.5.0 forbids wildcards; enumerate them, or add a server-level grant) |
  | `githubRepo` | cross-repo forge read (a new grant) |
  | `vscode/installExtension`, `runCommand` | deny (no abstract action) |
  | `todo` | internal |

- **Mapping grants to tools:**
  - For a hardened skill on Copilot, the harness emits a `tools:` list from the grants.
  - It must still enforce arguments (paths, hosts, commands) itself, since Copilot tool lists cannot. On the CLI it can emit `--available-tools`, `--allow-tool shell(<pattern>)`, `--deny-tool` and `--allow-url` instead.
  - Because unrecognized names are ignored, the harness should fail closed on unknown names rather than inherit that behaviour.
- `tools:` is a capability *ceiling chosen by the author* that the user never confirms. The contract's model adds consent and arguments, so it complements `tools:` rather than conflicting with it. Copilot skills (SKILL.md) have **no** `tools`/`allowed-tools` field in VS Code docs, so for skills there is nothing to conflict with.

### Gaps
- Whether the Copilot harness in VS Code hard-enforces agent `tools:` lists is undocumented (see the first section).

## Copilot config paths for the forbidden-target list

### Takeaway
0.5.0 already lists `.vscode/mcp.json`, `.vscode/settings.json`, `.vscode/tasks.json`, `.github/prompts` and `.github/instructions`. Still missing:
- `.github/copilot-instructions.md`, `.github/agents`, `.github/skills`, `.github/chatmodes` and `.github/hooks`;
- `.github/copilot/` (CLI repo settings);
- `.github/workflows/copilot-setup-steps.yml`, and arguably all of `.github/workflows/` and `.github/aw/`;
- `$USER_HOME/.copilot` (or `$COPILOT_HOME`), which holds trust, approvals, allowed URLs, MCP config and possibly plaintext credentials;
- VS Code user-settings directories outside `Library/Application Support`, such as `~/.config/Code/User` on Linux.

### Cited Findings
- `~/.copilot` holds ([CLI allowing tools](https://docs.github.com/en/copilot/how-tos/copilot-cli/use-copilot-cli/allowing-tools); [Configure Copilot CLI](https://docs.github.com/en/copilot/how-tos/copilot-cli/set-up-copilot-cli/configure-copilot-cli); [CLI command reference](https://docs.github.com/en/copilot/reference/cli-command-reference); [Use Copilot CLI](https://docs.github.com/en/copilot/how-tos/use-copilot-agents/use-copilot-cli)):
  - `config.json` with `trustedFolders`;
  - `permissions-config.json` with saved tool and directory approvals;
  - `settings.json` with `allowedUrls`;
  - `mcp-config.json`, `agents/` and `skills/`;
  - "a plain text file under `~/.copilot/`" for credentials when no system store exists.

  `COPILOT_HOME` relocates it.
- Repo-level CLI settings live in `.github/copilot/settings.json` and `settings.local.json` ([CLI command reference](https://docs.github.com/en/copilot/reference/cli-command-reference)).
- `.github/agents`, `.github/skills` and `.github/copilot-instructions.md` are loaded automatically as instructions and agents. `/add-dir` loads a directory's skills and agents "as trusted configurations" ([VS Code skills reference](https://code.visualstudio.com/docs/agents/reference/agent-skills-reference); [CLI command reference](https://docs.github.com/en/copilot/reference/cli-command-reference)).
- The setup-steps workflow runs on the agent's runner outside the firewall ("does not apply to processes started in configured Copilot setup steps") ([Customize the agent firewall](https://docs.github.com/en/copilot/how-tos/use-copilot-agents/coding-agent/customize-the-agent-firewall)).
- The `.github/hooks/*.json` hooks shipped by awesome-copilot run shell on `sessionEnd`. `session-auto-commit` runs `git add -A`, `git commit --no-verify` and `git push` ([awesome-copilot hooks](https://github.com/github/awesome-copilot/tree/main/hooks)).
- Copilot Chat ships `create-hook`, `create-agent`, `create-instructions` and `create-skill` skills, so the agent writes its own configuration by design ([GitHub.copilot-chat manifest](https://marketplace.visualstudio.com/items?itemName=GitHub.copilot-chat)).
- In VS Code, Workspace Trust lets workspace `.vscode/mcp.json` and `.mcp.json` start servers with no extra prompt ([VS Code AI security](https://code.visualstudio.com/docs/agents/run/security)).

### Inferences
- **Add to "Agent configuration":**
  - `.github/copilot-instructions.md`, `.github/agents`, `.github/skills`, `.github/chatmodes` and `.github/hooks`;
  - `.github/copilot`;
  - `.copilot` (anywhere, which covers `$USER_HOME/.copilot` and dotfiles-repo `.copilot/skills`);
  - `AGENTS.md` writes, through the narrow memory grant only.
- **Add to "Startup and persistence" (repo scope):** `.github/workflows/copilot-setup-steps.yml`, and more generally `.github/workflows/**` and `.github/aw/`, because they execute with repo secrets on push. Also `.devcontainer/`, whose setup runs code at the next container build.
- **Add to "Credentials":** `.copilot` (plaintext token fallback), and `.config/github-copilot` (the older editor-plugin token store). The latter comes from my background knowledge; I did not verify it in this session.
- **Tension:** hiding means the paths are also *unreadable*. Hiding `.github/copilot-instructions.md`, `.github/instructions` and `.github/agents` from reads blocks skills that legitimately read project conventions. Consider a "write-forbidden, read-allowed" class for repo-committed instruction files, while keeping hidden the ones that hold trust or approval state (`~/.copilot`, `.vscode/settings.json`, `.github/copilot/settings.local.json`).

### Gaps
- The VS Code default sensitive-file globs for edit approval were not on the fetched page, so I could not diff them against the contract list.

## Uncovered needs, and proposed grants that may be unnecessary

### Takeaway
**Still uncovered** after the proposed grants:
1. Cross-repo and org-level forge operations, and forge resources beyond issues and PRs (Actions runs, logs, artifacts and rerun; releases; code scanning; projects).
2. Non-GitHub forges (Azure DevOps, GitLab) as `forge`, not just `services`.
3. Hooks: event-triggered scripts with no grant.
4. Editor-control tools (installExtension, runCommand, newWorkspace).
5. Skills or MCP servers that bring their *own* MCP server (agent `mcp-servers:` blocks, MCP-provided skills).
6. Private or on-prem service hosts (SQL Server, internal dashboards) that the 0.5.0 private-address rule blocks.
7. Typed, rate-limited outward writes: gh-aw safe-outputs with `max`.

**Weaker in Copilot** than elsewhere: `background` and `installs` (moved to setup steps), and `preview` (only `openSimpleBrowser`).

### Cited Findings
- `fix-ci-failures` uses `gh run view/download/rerun` ([microsoft/vscode skill](https://github.com/microsoft/vscode/tree/main/.github/skills/fix-ci-failures)).
- github-mcp-server toolsets include `actions`, `code_security`, `dependabot`, `projects`, `gists`, `orgs` and `copilot` (task delegation). Lockdown "is **not** an authorization boundary" ([github-mcp-server README](https://github.com/github/github-mcp-server)).
- gh-aw safe outputs separate the write job from the agent and carry per-operation `max` ([gh-aw safe outputs](https://github.github.com/gh-aw/reference/safe-outputs/)).
- The awesome-copilot `context7` agent declares its own `mcp-servers:` block. Cloud-agent MCP tools run "autonomously" without approval ([awesome-copilot agents/context7](https://github.com/github/awesome-copilot/tree/main/agents); [Extend cloud agent with MCP](https://docs.github.com/en/copilot/how-tos/use-copilot-agents/coding-agent/extend-coding-agent-with-mcp)).
- mssql's 23 LM tools run queries over the user's saved connections ([ms-mssql.mssql manifest](https://marketplace.visualstudio.com/items?itemName=ms-mssql.mssql)).
- Playwright and modernization extensions and the azure-skills plugin write `.vscode/mcp.json` or agent files into the user's repo (playwright `init-agents`; see also [top_starred_plugins.md](./top_starred_plugins.md) for microsoft/azure-skills).

### Inferences
**Extend `forge`**
- Add a target qualifier, e.g. `forge: { repo: self | <owner/repo> | org | any }`.
- Add `actions:read|write` (logs, artifacts, rerun, dispatch), plus `releases`, `security` and `projects` read/write.
- Map ADO and GitLab to the same operations ("For a VCS other than git" already exists for `git`; do the same for forges).
- Alternatively, treat other forges as `services: azure-devops: write`. That is coarser but simpler.

**Model brokered writes on gh-aw safe-outputs**
- Outward forge writes could carry an optional `max:` count and a typed operation, which consent text can show.
- This aligns with GitHub's own design and adds no new concept.

**Hooks**
- Either forbid skills from shipping hooks (`.github/hooks` is forbidden), or add a `hooks: [event]` grant whose scripts run with the skill's grants and are hashed like bundled scripts.
- The awesome-copilot auto-commit hook shows the risk: an unconfirmed push at session end.

**Proposed grants that look unnecessary or low-yield for Copilot**
- `preview`: fold it into `browser: isolated` plus `network: localhost`.
- `background`: Copilot needs it rarely, because setup steps cover services. Keep it for other ecosystems.
- A provider-side generation action: one row only (Foundry evals), which may already be covered by `services: <name>: spend`.

**`mcp` grant changes**
- Allow a server-level form, `mcp: [server/*]` with read/write classification by the harness. 15% of Copilot agents use `server/*`, and listing every tool is impractical for 50+-tool servers (Azure MCP, github-mcp-server).
- Allow a skill to *declare* an MCP server it needs (package or URL plus required variables) for the harness to install or confirm. This is the counterpart of the Cursor plugin `variables` proposal, and of Copilot's `mcp-servers:` and `COPILOT_MCP_*` secrets.

### Gaps
- I did not verify the CLI hook event list or whether CLI hooks can be shipped inside skills.
- I did not check how Visual Studio and JetBrains implement tool approval.
