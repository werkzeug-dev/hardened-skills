# Registry

Hardened skills, one directory per skill and upstream version:

```
registry/<skill>/<version>/SKILL.md   original instructions; the `hardened:` frontmatter key holds
                                     capabilities, source, and every bundled file pinned by SHA-256
```

Every entry must validate against [contract/0.6.0](../contract/0.6.0/README.md) and match its
digests (`cargo test --test registry`).

## Migration notes (0.5.0 to 0.6.0)

The instructions did not change. The manifests did:

- **Frontmatter.** `argument-hint` was dropped (cosmetic, not allowed by the contract), so
  `SKILL.md` digests changed. `disable-model-invocation: true` is kept.
- **Forge widened.** 0.6.0 has no `issues:*`/`pulls:*` split, so `issues:write` became
  `forge: { access: [read, write] }`, which also covers pull requests: setup-matt-pocock-skills,
  to-spec, to-tickets, wayfinder, triage. Each manifest's `rationale` says what the skill
  actually does.
- **Git widened.** `branch` and `commit` collapsed into `local`, which also covers reset, rebase
  and amend: triage, scaffold-exercises, implement, setup-pre-commit, prototype, wayfinder.
  `rationale` says what the skill actually does.
- **New write grant.** improve-codebase-architecture gained
  `$TEMP_DIR/architecture-review-*.html`: its instructions write that report, but the 0.5.0
  manifest lacked a grant for it.
- **Dropped commands.** `open`/`xdg-open` (improve-codebase-architecture, teach), `echo $TMPDIR`
  (handoff) and `cat` (claude-handoff) are gone: starting programs outside the run is not a
  command in 0.6.0 (use `show`), the harness provides `$TEMP_DIR`, and reading files needs no
  command.

Skills keep their upstream license; each entry carries the upstream `LICENSE`, and `source` in
the `hardened:` frontmatter records where it came from (repository, path, commit). The repository's AGPL-3.0-or-later covers the tooling and contract, not these files.

| Skill | Version | Upstream | License | Hardened by |
|---|---|---|---|---|
| ask-matt | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| chief-of-staff | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| claude-handoff | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| code-review | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| codebase-design | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| domain-modeling | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | manual |
| grill-me | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| grill-with-docs | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| grilling | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| handoff | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| implement | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| implement-spec | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| improve-codebase-architecture | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| loop-me | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| migrate-to-shoehorn | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| prototype | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | manual |
| research | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| retro | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| scaffold-exercises | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| setup-matt-pocock-skills | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| setup-pre-commit | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| tdd | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | manual |
| teach | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| to-questionnaire | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| to-spec | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| to-tickets | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| triage | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | manual |
| wait-what | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| wayfinder | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| writing-beats | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| writing-for-agents | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| writing-fragments | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
| writing-shape | 1.3.1 | [mattpocock/skills](https://github.com/mattpocock/skills) | MIT | amboss + claude |
