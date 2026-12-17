---
name: implement
description: "Implement a piece of work based on a spec or set of tickets."
disable-model-invocation: true
hardened:
  version: "0.1.0"
  source:
    repo: "https://github.com/mattpocock/skills"
    path: "skills/engineering/implement"
    commit: "49dd158d1076134a641b33efb035946536778336"
    version: "1.3.1"
    license: "MIT"
  capabilities:
    write: ["$REPO_ROOT/**"]
    git: ["read", "local"]
    run: ["project-code"]
    services:
      forge: { access: ["read"] }
  rationale:
    git: "Commits to the current branch only; never rewrites history."
  skills: ["tdd", "code-review"]
  files:
    SKILL.md: "sha256:483bdc4ccf4ac31d86ac7beeaa0d0db80313e71e120bb8c59b3196ae5decd53d"
    LICENSE: "sha256:0e7ac423bf2c6e223b7c5b156f8cf72da49d748e56a1641402c31f22ad07dbb5"
    agents/openai.yaml: "sha256:8970a8596ade0c28ab427f41a4ea242d6bdf6186c59ebf55e1238dbecaab79dc"
  hardened-by: { tool: "amboss@0.1.0", by: "claude" }
---

Implement the work described by the user in the spec or tickets.

If the user passes a ticket reference, fetch it from the issue tracker and state its title before starting. If the reference is ambiguous, ask.

Call the Skill tool with "tdd" where possible, at pre-agreed seams.

Run typechecking regularly, single test files regularly, and the full test suite once at the end.

Once done, call the Skill tool with "code-review" to review the work.

Commit your work to the current branch.
