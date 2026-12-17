---
name: wait-what
description: "Stop. That last message did not land: re-pitch it."
disable-model-invocation: true
hardened:
  version: "0.1.0"
  context: "conversation"
  source:
    repo: "https://github.com/mattpocock/skills"
    path: "skills/productivity/wait-what"
    commit: "49dd158d1076134a641b33efb035946536778336"
    version: "1.3.1"
    license: "MIT"
  capabilities:
    read: ["$REPO_ROOT/**/GLOSSARY.md", "$REPO_ROOT/**/GLOSSARY-MAP.md"]
  files:
    SKILL.md: "sha256:d961bb37defd975c539427edb8f450cdbccdcdd552e213c1ece46676a7970905"
    LICENSE: "sha256:0e7ac423bf2c6e223b7c5b156f8cf72da49d748e56a1641402c31f22ad07dbb5"
    agents/openai.yaml: "sha256:b41faadf741d51e4ea184148b2d1854d93f947aaf754c7844f70a00f04194999"
  hardened-by: { tool: "amboss@0.1.0", by: "claude" }
---

Wait, I don't understand where you've got to here. Re-pitch that: give me a little bit of context, talk in ASD-STE100 Simplified Technical English, and use the ubiquitous language from `GLOSSARY.md` (follow `GLOSSARY-MAP.md` to the right one if the repo has more than one).
