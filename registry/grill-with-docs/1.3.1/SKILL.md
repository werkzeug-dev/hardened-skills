---
name: grill-with-docs
description: A relentless interview to sharpen a plan or design, which also creates docs (ADR's and glossary) as we go.
disable-model-invocation: true
hardened:
  version: "0.6.0"
  context: "conversation"
  source:
    repo: "https://github.com/mattpocock/skills"
    path: "skills/engineering/grill-with-docs"
    commit: "49dd158d1076134a641b33efb035946536778336"
    version: "1.3.1"
    license: "MIT"
  capabilities: {}
  skills: ["grilling", "domain-modeling"]
  files:
    SKILL.md: "sha256:7de372c13488f1ee96cc11cd8907b56b6809cc93eef776eeddd37de6b6cbe3fe"
    LICENSE: "sha256:0e7ac423bf2c6e223b7c5b156f8cf72da49d748e56a1641402c31f22ad07dbb5"
    agents/openai.yaml: "sha256:94cd0ab161fb468a836349f5ed482ba58ce8e709a05c57ce533d739dbd35cca9"
  hardened-by: { tool: "amboss@0.1.0", by: "claude" }
---

Call the Skill tool twice, for "grilling" and "domain-modeling".
