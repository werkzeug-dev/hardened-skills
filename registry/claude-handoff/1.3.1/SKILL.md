---
name: claude-handoff
description: Hand the current conversation off to a fresh background agent that picks up the work immediately.
argument-hint: "What will the next session be used for?"
disable-model-invocation: true
hardened:
  version: "0.5.0"
  context: conversation
  source: { repo: https://github.com/mattpocock/skills, path: skills/in-progress/claude-handoff, commit: 49dd158d1076134a641b33efb035946536778336, version: "1.3.1", license: MIT }
  capabilities:
    write: [$TEMP_DIR/handoff-*.md, $TEMP_DIR/tmp.*]
    run: [agents]
    commands: [cat **, mktemp **]
    network: [api.anthropic.com]
  files:
    SKILL.md: "sha256:79357a18425d66d4c24048bedf83dceb79d3bba356f38014950f764a7fab4026"
    LICENSE: "sha256:0e7ac423bf2c6e223b7c5b156f8cf72da49d748e56a1641402c31f22ad07dbb5"
    agents/openai.yaml: "sha256:2308a672978864633286fb9f0792b08657e501426b3f7883fc418d5d2eac5eb0"
  hardened-by: { tool: amboss@0.1.0, by: claude }
---

Write a handoff summary of the current conversation so a fresh agent can continue the work. Save it to the temporary directory of the user's OS, then launch a background agent seeded with it as its prompt: `claude --bg --name "<descriptive name>" -- "$(cat <summary file>)"`. Passing the file keeps the shell from running backticks or expanding `$` in the summary. It starts in the current working directory and returns immediately; the user manages it with `claude agents`.

Always pass `-n`/`--name` with a descriptive name (e.g. `--name "Fix login bug"`); it sets the display name shown in the job list, session picker, and terminal title.

Include a "suggested skills" section in the summary, naming which skills the next agent should call the Skill tool for.

Do not duplicate content already captured in other artifacts (specs, plans, ADRs, issues, commits, diffs). Reference them by path or URL instead.

Redact any sensitive information, such as API keys, passwords, or personally identifiable information, since the summary becomes the agent's prompt.

If the user passed arguments, treat them as a description of what the next session will focus on and tailor the summary accordingly.
