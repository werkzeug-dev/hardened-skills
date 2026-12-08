# Permission and capability models: prior art for a general skill capability vocabulary

Scope: how agent harnesses, protocols, runtimes, OS/app platforms and OAuth group permissions, how coarse their units are, how they present them at consent, and what failed. Written to inform the redesign of `capabilities` in `contract/0.5.0/README.md` (current state December 2026). Sources were fetched in December 2026 unless noted; anything not verified this session is listed under Gaps rather than cited.

Reference point (the contract today): fine-grained grants `read`/`write` paths, `git` {read, branch, commit, rewrite, worktree, push}, `forge` {issues:read/write, pulls:read/write}, `run` {project-code, install, agents}, `commands` patterns, `network` hosts or `public`, `web: search`, `mcp: server/tool`. These are already rolled up into five risk classes (`outward` > `exec` > `network` > `local-write` > `read-only`), and outward actions are confirmed every time.

---

## Q1. What units of grant work best: resource-based, action-based, or intent-based?

### Takeaway
Systems that hold up use a **small, fixed set of resource × access-level pairs** (filesystem read/write, network hosts, subprocess exec, plus a per-service read/write scope) and enforce them at an OS/network boundary. Fine-grained *command/argument* units (shell prefixes) are consistently documented as fragile, and the mature systems have moved to coarse modes plus a sandbox. Intent units ("act on GitHub as you") show up only as **per-service scopes with read/write levels** (GitHub Actions, OAuth), never as free-form intents.

### Cited Findings

**Agent harnesses**
- Claude Code splits tools into a handful of types with different default approval: read-only (file reads, Grep: no approval in the working directory), Bash (asks, except a built-in read-only command set), file modification (asks), WebFetch (asks, except preapproved doc domains) and WebSearch (asks) — [Claude Code: Configure permissions](https://code.claude.com/docs/en/permissions)
- Claude Code's own docs call argument-constraining Bash rules fragile: "Bash permission patterns that try to constrain command arguments are fragile". `Bash(curl *)` doesn't match `/usr/bin/curl …` or `sh -c 'curl …'`, and `Bash(git push *)` doesn't match `git -C . push origin main` or `git -c push.default=current push …`. Their advice for real restrictions is to deny network tools in Bash, use `WebFetch(domain:…)`, and pair that with the sandbox network allowlist — [Claude Code: Configure permissions](https://code.claude.com/docs/en/permissions)
- Claude Code warns that `Bash(git * main)` matches `git -c core.fsmonitor=<script> diff main`, so a `*` before the subcommand lets git run arbitrary programs. The rules also refuse to match on a tool's primary content field (e.g. `Bash(command:rm *)`) because compound commands bypass it — [Claude Code: Configure permissions](https://code.claude.com/docs/en/permissions)
- Codex uses two orthogonal coarse knobs instead of per-command grants. The **sandbox mode** is "What Codex can do technically" (`read-only`, `workspace-write`, `danger-full-access`), and the **approval policy** is "When Codex must ask you before it executes an action" (`on-request`, `never`, `granular`). `untrusted` is now retired: "Codex and ChatGPT Work no longer support `approval_policy = "untrusted"`" — [Codex: Agent approvals & security](https://learn.chatgpt.com/docs/agent-approvals-security)
- Codex network is off by default, even in `workspace-write`, unless `network_access = true`. `.git`, `.agents`, `.codex` and `.aws` stay read-only inside writable roots, and "Protection is recursive" — [Codex: Agent approvals & security](https://learn.chatgpt.com/docs/agent-approvals-security)
- OpenCode V2 rules are `{action, resource, effect}` triples, last match wins, default `ask`. The action set is small: `read`, `edit` (covers edit/write/patch: "there are no separate write or patch actions"), `glob`, `grep`, `shell`, `webfetch`, `websearch`, `subagent`, `skill`, `question`, `external_directory`, plus `<server>_<tool>` for MCP. V2 renamed `bash`→`shell` and `task`→`subagent` — [OpenCode: Permissions](https://opencode.ai/docs/permissions/)
- Gemini CLI's policy engine matches `toolName` (wildcards like `mcp_server_*`), `commandPrefix` for shell, or `argsPattern` (an RE2 regex over JSON-serialized args), with decisions `allow`/`deny`/`ask_user`. Approval modes are `default`, `autoEdit`, `plan` ("A strict, read-only mode for research and design") and `yolo` — [Gemini CLI: Policy engine](https://geminicli.com/docs/reference/policy-engine/)
- agentskills.io `allowed-tools` is "A space-separated string of tools that are pre-approved to run", marked "Experimental. Support for this field may vary between agent implementations". The example `Bash(git:*) Bash(jq:*) Read` uses harness-specific tool names — [Agent Skills specification](https://agentskills.io/specification)
- agentskills Discussion #181 proposes a resource-style `capabilities` array with only four values, `shell`, `filesystem`, `network` and `browser`, with unknown values producing a warning rather than a failure. It criticizes `allowed-tools` as "an allowlist of implementation-specific tool names" and cites iOS/macOS entitlements, Android and browser-extension permissions as prior art. The OpenClaw maintainer said they planned to ship it. One commenter proposed `network: optional` for graceful degradation and to discourage "declare everything", and another asked about `camera`/`microphone`/`gpu` — [agentskills Discussion #181](https://github.com/agentskills/agentskills/discussions/181)

**Runtimes**
- Deno is deny-by-default with one flag per resource: `--allow-read`, `--allow-write`, `--allow-net`, `--allow-env`, `--allow-run`, `--allow-ffi` and `--allow-import`. Each takes an optional scope (paths, hosts, env var names, executable names), and a bare flag grants the whole category. `--deny-*` overrides `--allow-*` — [Deno: Security and permissions](https://docs.deno.com/runtime/fundamentals/security/)
- Deno documents that some units are really "all": subprocesses run outside the sandbox, `--allow-run=deno` is "especially dangerous", FFI code "runs as compiled machine code in the same process", and `--allow-run` with `--allow-write` to that executable's directory lets a program "overwrite that binary". Users should treat `--allow-run` and `--allow-ffi` as equivalent to `--allow-all` — [Deno: Security and permissions](https://docs.deno.com/runtime/fundamentals/security/)

**Platforms**
- GitHub Actions `permissions:` is a fixed list of per-service scopes (`actions`, `contents`, `issues`, `pull-requests`, `checks`, `deployments`, `id-token`, `packages`, `pages`, `security-events`, `statuses`, `discussions`, `attestations`, …), each `read`/`write`/`none`, with "`write` includes `read`". Setting any scope sets all unspecified ones to `none`. There are shorthands `read-all`, `write-all` and `{}` — [GitHub: Workflow syntax, permissions](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax)
- Android permissions protect "Restricted data" and "Restricted actions". They come in types by risk: install-time (`normal`, `signature`), runtime/`dangerous`, and special (`appop`, "particularly powerful actions, such as drawing over other apps") — [Android: Permissions overview](https://developer.android.com/guide/topics/permissions/overview)
- Flatpak static permissions like `--filesystem=home` give access to all personal files. The docs advise limiting static access and using portals, which are dynamic, user-confirmed, per-file grants, wherever possible. A Fedora thread reports that home access lets an app write an override file that gives itself any permission (a "write implies exec/escalate" failure) — [Flatpak: Sandbox permissions](https://docs.flatpak.org/en/latest/sandbox-permissions.html); [Fedora Discussion: home access allows privilege escalation](https://discussion.fedoraproject.org/t/flatpak-home-access-allows-trivial-privilege-escalation-what-to-do-instead/112651)
- Anthropic says effective agent sandboxing "requires *both*" filesystem isolation ("only access or modify specific directories") and network isolation ("only connect to approved servers"). Without network isolation an agent could "exfiltrate sensitive files like SSH keys" — [Anthropic Engineering: Claude Code sandboxing](https://www.anthropic.com/engineering/claude-code-sandboxing)

### Inferences
- The units that are enforceable *and* understandable come in three kinds: (a) **filesystem** read/write over a few anchored roots, (b) **network** destinations, (c) **code execution** as a single, all-or-nothing unit. Every system that tried to sub-divide exec (Deno `--allow-run=x`, Claude Code `Bash(x *)`) ends up documenting that it escalates or is bypassable. The contract's own `commands` patterns repeat this lesson, since its rules about wrappers, `-c`, `env` and `xargs` read like Claude Code's caveat list.
- Action-level splits that hold up are **read vs write** per resource (GitHub, OpenCode `read`/`edit`) and **local vs leaving the machine**. Finer splits inside "write my local copy" (git branch vs commit vs rewrite vs worktree) have no precedent in any surveyed system. They are all reversible operations on a private copy that is reviewed anyway.
- Intent units appear only in a constrained form: **one named service × {read, write}** (GitHub's `issues: write`, OAuth scopes). That form is a good template for "act on the forge as you".

### Gaps
- Cursor's agent permission/sandbox docs could not be read: `cursor.com/docs/agent/terminal` returned a 308 redirect to an unrelated-looking host (`docs.grok.com/...`), which I did not follow. Cursor's current model is unverified.
- Oh My Pi permission configuration was not found or fetched; only the contract's own tool mapping is known.
- WASI (preview 2 / component-model capability handles), Apple App Sandbox entitlements and Manifest V3 host-permission semantics were not re-fetched, so no citable details are given here.

---

## Q2. How do systems handle "use this CLI or service with the user's credentials"?

### Takeaway
The robust pattern is to **keep the real credential outside the sandbox and broker it**: a proxy or server that holds the token, checks the operation, and injects auth (Claude Code on the web's git proxy, MCP servers, GitHub's per-job `GITHUB_TOKEN`, OAuth scoped tokens). Grants are named after the **service and an access level**, not the CLI.

### Cited Findings
- On Claude Code on the web, credentials such as git credentials or signing keys stay outside the sandbox. A proxy "transparently handles all git interactions": the in-sandbox git client uses a scoped credential, and the proxy checks the credential and the git operation (for example, that pushes go only to the configured branch) before adding the real token and forwarding to GitHub — [Anthropic Engineering: Claude Code sandboxing](https://www.anthropic.com/engineering/claude-code-sandboxing)
- The GitHub Actions `GITHUB_TOKEN` is minted per run with exactly the declared scopes, and an action can read it via `github.token` without it being passed. For access beyond that, GitHub suggests a GitHub App installation token or a PAT stored as a secret — [GitHub: Controlling permissions for GITHUB_TOKEN](https://docs.github.com/en/actions/writing-workflows/choosing-what-your-workflow-does/controlling-permissions-for-github_token)
- OAuth practice (Google): request "the smallest set of scopes that are necessary", ask for scopes in context (incremental authorization), and let users grant a subset (granular consent). If a scope is declined, the app must disable that feature. "Sensitive" and "restricted" scopes "can't be used in production apps without review" — [Google: OAuth 2.0 policies](https://developers.google.com/identity/protocols/oauth2/policies)
- The MCP spec says clients "MUST consider tool annotations to be untrusted unless they come from trusted servers", that there "SHOULD always be a human in the loop with the ability to deny tool invocations", and that clients SHOULD "Show tool inputs to the user before calling the server, to avoid malicious or accidental data exfiltration" — [MCP spec 2025-11-25: Tools](https://modelcontextprotocol.io/specification/2025-11-25/server/tools)
- Codex's protected paths include `.aws` alongside `.git`/`.codex`/`.agents`, so the credential directory stays read-only even in a writable workspace — [Codex: Agent approvals & security](https://learn.chatgpt.com/docs/agent-approvals-security)
- Deno's `--allow-env=API_KEY` exposes a single named variable, which makes access to credential environment variables an explicit grant — [Deno: Security and permissions](https://docs.deno.com/runtime/fundamentals/security/)

### Inferences
- The contract already uses the brokered pattern (scoped forge read tokens, brokered outward actions, MCP for authenticated services). Prior art suggests generalizing it: **one capability shape for "a service the user is signed in to"**, `service: <name>` × `read | write`, satisfied by a scoped token (reads) or a broker (writes). That would cover forge, MCP servers and package registries alike, instead of three separate vocabularies (`forge`, `mcp`, `run: install` registries).
- Naming CLIs (`gh`, `glab`) in grants is the wrong level, since every surveyed system grants by service/scope. The contract's rule that "a command the vocabulary names MUST be declared as its capability, not as a pattern" fits this.
- Treating MCP `readOnlyHint` as advisory matches the MCP spec's own MUST.

### Gaps
- GitHub fine-grained PAT permission tables (repository vs account permissions, mandatory `metadata: read`) were not re-fetched.
- I found no published data on how often brokered/proxy credential models are bypassed in agent harnesses.

---

## Q3. How do systems bundle fine permissions for consent, and how do they rate risk?

### Takeaway
Consent screens show a **few human-language groups mapped from many technical permissions**, sorted by severity. Low-risk permissions are granted silently. Only a few kinds of action get an interruptive prompt: severe, irreversible, or leaving the device. Groups are a presentation layer, not part of the enforcement contract.

### Cited Findings
- Chrome maps permissions to fixed warning strings and shows none for many: `tabs` gives "Read your browsing history". `debugger`, `pageCapture`, `proxy`, `tabCapture` and `webAuthenticationProxy` all give "Read and change all your data on all websites". `activeTab`, `alarms`, `storage`, `scripting`, `cookies` and `webRequest` show no warning — [Chrome: Permissions list](https://developer.chrome.com/docs/extensions/reference/permissions-list)
- Chrome merges warnings: the `tabs` warning "won't show if the extension also requests "<all_urls>"". `activeTab` "does *not* display a permission warning" because it grants temporary access to the site the user invoked the extension on. An update that adds a warning-bearing permission disables the extension "until the user accepts the new permission" — [Chrome: Permission warning guidelines](https://developer.chrome.com/docs/extensions/develop/concepts/permission-warnings)
- In Android, permission groups exist "to minimize the number of system dialogs", and permissions in a group appear in one prompt. But "permissions can change groups without notice, so don't assume that a particular permission is grouped with any other permission". Grouping is UI only — [Android: Permissions overview](https://developer.android.com/guide/topics/permissions/overview)
- Android's risk tiers decide the consent mechanism: normal permissions are auto-granted at install, runtime ("dangerous") permissions prompt in context, and special permissions live in a settings page. Its guidance is to "Associate runtime permissions with specific actions" and request "as late into the flow … as possible" — [Android: Permissions overview](https://developer.android.com/guide/topics/permissions/overview)
- Felt et al. (HotSec 2012) give four mechanisms and selection criteria. **Automatic grant** "if it is easily revertible or low severity" (with auditing). **Trusted UI** (choosers) "if its use is typically user initiated". **Runtime consent dialogs** for what is left, but not when the permission must be used later without the user present. **Install-time warnings** "only if no other permission-granting mechanism is appropriate". Principle 1: "Conserve user attention, utilizing it only for permissions that have severe consequences." They also warn against offering multiple mechanisms for one permission, because developers pick the less-preferable one — [Felt, Egelman, Finifter, Akhawe, Wagner: How to Ask for Permission (HotSec '12)](https://escholarship.org/content/qt0zm6t1dg/qt0zm6t1dg.pdf?t=mlbb0a); [USENIX page](https://www.usenix.org/conference/hotsec12/workshop-program/presentation/felt)
- Codex bundles everything into presets: **Auto** = `workspace-write` + `on-request` (read/edit/run in the workspace without asking; ask before writing outside it or using the network). There are also "Safe read-only browsing" and "Dangerous full access" (`--yolo`) — [Codex: Agent approvals & security](https://learn.chatgpt.com/docs/agent-approvals-security)
- Gemini CLI layers policy by tiers (Default < Extension < Workspace < User < Admin), so higher tiers always win. Approvals saved in `plan` mode apply everywhere, while approvals in other modes apply to that mode and more permissive ones. (The tier base numbers in its examples don't match the table.) — [Gemini CLI: Policy engine](https://geminicli.com/docs/reference/policy-engine/)
- OpenCode prompts offer `once`, `always` (saves a project-scoped allow rule) and `reject`. Policies "can hard-deny … but they never grant access" — [OpenCode: Permissions](https://opencode.ai/docs/permissions/)
- MCP tool annotations (`readOnlyHint`, `destructiveHint`, `idempotentHint`, `openWorldHint`) are the protocol's only risk vocabulary, and they are untrusted by spec — [MCP spec 2025-11-25: Tools](https://modelcontextprotocol.io/specification/2025-11-25/server/tools)
- Google OAuth classifies scopes into non-sensitive / sensitive / restricted tiers, with review required for the upper tiers — [Google: OAuth 2.0 policies](https://developers.google.com/identity/protocols/oauth2/policies)

### Inferences
- The contract's single ordered risk class (`outward` > `exec` > `network` > `local-write` > `read-only`) matches Android protection levels and Google's scope tiers, and it is a good organizing axis. The vocabulary can **be** those classes with a few parameters, rather than a fine vocabulary that is then rolled up.
- Chrome's lesson for consent text: show the **broadest effective warning** and suppress what it subsumes. For example, `run: project-code` makes `commands` and the `git` local verbs moot, since "run any code" already covers them, so consent should say only that.
- Felt's criteria map directly. Local, reviewable, reversible writes are automatic (they get *review*, not consent). Leaving the machine needs consent. Outward, severe, user-impersonating actions need per-action confirmation. The contract already uses runtime confirmation for outward actions, and the open question is how much install-time detail to show.
- Felt's "multiple mechanisms" warning bears on the contract having both `commands` and `run: project-code` for execution: authors will pick whichever is easier.

### Gaps
- Felt et al. 2012's "Android permissions: user attention…" paper notes a majority of survey respondents *claimed* permission-based behavior, but I did not read the full behavioral section.
- Current Android one-time permissions and auto-reset of unused permissions were not re-verified this session.

---

## Q4. What failed: permission fatigue, overly broad grants, grants nobody understands?

### Takeaway
Three failures recur. (1) **Fatigue**: repeated prompts and install lists are clicked through. (2) **Fine-grained rules that leak**: command/argument patterns are bypassed by wrappers, paths and flags, and "narrow" exec grants escalate to full access. (3) **Broad static grants** (`--filesystem=home`, bare `--allow-run`, `write-all`) that the user cannot evaluate. What works is a sandbox that removes most prompts, plus a few meaningful prompts.

### Cited Findings
- Felt et al., SOUPS 2012: only **17%** of participants paid attention to permissions during installation, only **3%** of internet survey respondents answered three comprehension questions correctly, and **42%** of lab participants were unaware permissions existed. 24% of lab participants showed competent but imperfect understanding — [Felt et al., Android Permissions: User Attention, Comprehension, and Behavior (EECS-2012-26)](https://www2.eecs.berkeley.edu/Pubs/TechRpts/2012/EECS-2012-26.pdf); [Google Research listing](https://research.google/pubs/android-permissions-user-attention-comprehension-and-behavior/)
- On habituation, Felt et al. write that "once a user clicks through the same warning often enough, he or she will switch from reading the warning … to quickly clicking through it without reading". They cite this effect for Windows UAC, Android install-time warnings and browser warnings, and say it "carries over to other, similar warnings". They describe install-time warnings as resembling EULAs, and say users may wrongly believe an install-time permission will be confirmed again at runtime — [Felt et al., How to Ask for Permission](https://escholarship.org/content/qt0zm6t1dg/qt0zm6t1dg.pdf?t=mlbb0a)
- Anthropic names "approval fatigue" as making development less safe, and reports that "sandboxing safely reduces permission prompts by 84%" in internal usage — [Anthropic Engineering: Claude Code sandboxing](https://www.anthropic.com/engineering/claude-code-sandboxing)
- Claude Code documents its pattern rules bypassed by absolute paths, `sh -c`, `git -C`/`git -c`, and environment runners (`devbox run`, `npx`, `docker exec`), which "execute their arguments as a command" — [Claude Code: Configure permissions](https://code.claude.com/docs/en/permissions)
- Deno: treat `--allow-run` and `--allow-ffi` as `--allow-all` — [Deno: Security and permissions](https://docs.deno.com/runtime/fundamentals/security/)
- Flatpak: static `--filesystem=home` lets an app write its own permission overrides. Portals fix this per file but don't cover every case (KDE bugs about overly broad access needed when portals fall short) — [Fedora Discussion](https://discussion.fedoraproject.org/t/flatpak-home-access-allows-trivial-privilege-escalation-what-to-do-instead/112651); [Flatpak: Sandbox permissions](https://docs.flatpak.org/en/latest/sandbox-permissions.html)
- Codex retired its `untrusted` approval policy (prompt for everything not trusted) and points to `read-only` + `on-request` instead — [Codex: Agent approvals & security](https://learn.chatgpt.com/docs/agent-approvals-security)
- agentskills `allowed-tools` remains "Experimental" with support that "may vary between agent implementations", because tool names are harness-specific. This drove the Discussion #181 proposal for a harness-neutral list — [Agent Skills specification](https://agentskills.io/specification); [agentskills Discussion #181](https://github.com/agentskills/agentskills/discussions/181)
- Android warns that permission-group membership changes without notice, so groups cannot be part of an API contract — [Android: Permissions overview](https://developer.android.com/guide/topics/permissions/overview)

### Inferences
- The contract's `git: branch/commit/rewrite/worktree` and `forge: issues:*/pulls:*` splits produce consent lines users can't tell apart. Felt's data suggests most users won't read them, and the security difference between them is small once the boundary is "private copy + review" or "brokered + confirmed".
- `commands` patterns are the contract's most fragile unit. The contract already requires argv matching and wrapper unwrapping, which is the same arms race Claude Code documents. Prior art points to keeping them only as a tool-level convenience (fewer prompts), never as a security boundary, while the security statement at consent is "runs code: yes/no".
- Write access to places that load code (`.git/hooks`, shell rc files, agent config) is the flatpak/Deno "write ⇒ exec" escalation. The contract handles it through forbidden targets and I3, and should keep doing so instead of adding vocabulary.

### Gaps
- No quantitative study of prompt fatigue specific to coding agents was found beyond Anthropic's 84% figure, which is a vendor's internal measurement and not independently replicated.
- Postmortems of specific agent-permission bypasses (CVE-style) were not gathered in this pass.

---

## Q5. Concrete recommendations for a small, general vocabulary

### Takeaway
Collapse to roughly six resource-shaped capabilities with read/write-style levels, make exec a single unit, and make "services as the user" one parameterized capability with read/write. Keep risk classes and per-action confirmation as the user-facing layer, and treat command patterns and per-tool details as harness-side refinements.

### Cited Findings (basis for the recommendations)
- Resource flags with optional scoping and a bare "whole category" form (Deno). Default deny, deny overrides allow — [Deno](https://docs.deno.com/runtime/fundamentals/security/)
- Per-service read/write/none, write implies read, unspecified means none (GitHub Actions) — [GitHub workflow syntax](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax)
- Two orthogonal axes, "what is technically possible" (sandbox) vs "when to ask" (approval), bundled into named presets (Codex) — [Codex](https://learn.chatgpt.com/docs/agent-approvals-security)
- Show only the broadest warning, and get no-warning grants for user-invoked, temporary access (Chrome `activeTab`) — [Chrome permission warnings](https://developer.chrome.com/docs/extensions/develop/concepts/permission-warnings)
- Auto-grant revertible/low severity, prompt for severe, install-time lists last; avoid two mechanisms for one permission (Felt) — [How to Ask for Permission](https://escholarship.org/content/qt0zm6t1dg/qt0zm6t1dg.pdf?t=mlbb0a)
- Small harness-neutral list (`shell`, `filesystem`, `network`, `browser`) with optional/degradable entries (Discussion #181) — [agentskills #181](https://github.com/agentskills/agentskills/discussions/181)
- Minimal scopes, incremental/in-context consent, partial grants with graceful degradation (OAuth) — [Google OAuth policies](https://developers.google.com/identity/protocols/oauth2/policies)

### Inferences (proposed direction, for the report writer to weigh)
1. **`files`**: `read: [paths]`, `write: [paths]` (keep as is; write implies read). This is the most universal unit (Deno, Codex, OpenCode, Claude Code).
2. **`vcs`**: `local | push`. Merge `git: read/branch/commit/rewrite/worktree` into `local`, since everything happens on a private reviewed copy. `push` stays outward. Reading history could be implied by `files: read` of the repo. No surveyed system splits local VCS verbs, and the review step is the real control.
3. **`exec`**: a single boolean or level, `none | tools | any`. `any` = today's `run: project-code` ("runs any code"). `tools` could be the current `commands` patterns, explicitly labeled at consent as a convenience, not a boundary, because Deno and Claude Code both document that narrow exec escalates. Keep `install` as a modifier of exec (registry reachability + download-only tokens), since install scripts are code (the contract already says so).
4. **`network`**: `[hosts] | public` (keep). Fold `web: search` into network as a pseudo-host or a level (`search`), since it has the same consent statement: "data can leave to X".
5. **`services`**: one shape for everything that acts as the user, `service-name: read | write`, where service-name is `forge` (the repo's own forge) or an MCP server identity. Reads go through a scoped token or harness-classified read-only tools, and writes go through the broker with per-action confirmation. This replaces `forge: issues:read/write, pulls:read/write` and `mcp: server/tool` with GitHub/OAuth-style per-service read/write. Per-tool MCP pinning could remain as an optional narrowing, not the required unit.
6. **`agents`**: keep as its own outward flag, or fold into `services` as `agents: write`.
7. **Consent presentation**: lead with the risk class (already ordered like Android levels / Google scope tiers). Show only the broadest line per area (Chrome subsumption: `exec: any` hides `vcs: local` and `tools`). Put details behind expansion. Per-action confirmation stays the strong control for outward actions (Felt: interrupt only for severe actions).
8. **Optional grants**: consider an `optional`/degradable marker (Discussion #181; OAuth granular consent), so users can decline `network` or a service write and the skill still runs. This works against "declare everything".
9. **Avoid two mechanisms for one effect** (Felt): with `exec: tools` and `exec: any` as levels of one capability instead of two fields (`commands` vs `run`), authors can't mix them, and consent says one thing.

### Gaps
- Whether collapsing `git` local verbs loses something reviewers rely on (e.g. distinguishing history rewrite in review) wasn't tested against the contract's Review section in this pass.
- No surveyed system offers an exact precedent for "repository's own forge" as an implicit service binding. GitHub Actions' `GITHUB_TOKEN` (scoped to the workflow's repo) is the closest analogue.
