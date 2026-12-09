---
name: grill-me
description: A relentless interview to sharpen a plan or design.
disable-model-invocation: true
hardened:
  version: "0.6.0"
  context: "conversation"
  source:
    repo: "https://github.com/mattpocock/skills"
    path: "skills/productivity/grill-me"
    commit: "49dd158d1076134a641b33efb035946536778336"
    version: "1.3.1"
    license: "MIT"
  capabilities: {}
  skills: ["grilling"]
  files:
    SKILL.md: "sha256:caaf8b8de1684f96e26b28f3c29189db5c89cce4b73e1c93d86164f66ef88637"
    LICENSE: "sha256:0e7ac423bf2c6e223b7c5b156f8cf72da49d748e56a1641402c31f22ad07dbb5"
    agents/openai.yaml: "sha256:c061e39c3e0f9d865fb1b97556d485704af2a8a58f4b8221a8917a5c2074a32b"
  hardened-by: { tool: "amboss@0.1.0", by: "claude" }
---

Call the Skill tool with "grilling".
