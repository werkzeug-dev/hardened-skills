---
name: handoff
description: Compact the current conversation into a handoff document for another agent to pick up.
argument-hint: "What will the next session be used for?"
disable-model-invocation: true
hardened:
  version: "0.5.0"
  context: conversation
  source: { repo: https://github.com/mattpocock/skills, path: skills/productivity/handoff, commit: 49dd158d1076134a641b33efb035946536778336, version: "1.3.1", license: MIT }
  capabilities:
    write: [$TEMP_DIR/handoff-*.md]
    commands: [echo $TMPDIR]
  files:
    SKILL.md: "sha256:4cbb043950dad2ffd3662ff1a5a0b51ae676004b5cae10e3787e8ee7a4ee69d3"
    LICENSE: "sha256:0e7ac423bf2c6e223b7c5b156f8cf72da49d748e56a1641402c31f22ad07dbb5"
    agents/openai.yaml: "sha256:5c479fd562c691851690e8b18c8501045bef0943c10743d636b2fae26add1d28"
  hardened-by: { tool: amboss@0.1.0, by: claude }
---

Write a handoff document summarising the current conversation so a fresh agent can continue the work. Save to the temporary directory of the user's OS (`$TMPDIR`, else `/tmp`; `%TEMP%` on Windows) - not the current workspace.

Include a "suggested skills" section in the document, naming which skills the next agent should call the Skill tool for.

Do not duplicate content already captured in other artifacts (specs, plans, ADRs, issues, commits, diffs). Reference them by path or URL instead.

Redact any sensitive information, such as API keys, passwords, or personally identifiable information.

If the user passed arguments, treat them as a description of what the next session will focus on and tailor the doc accordingly.
