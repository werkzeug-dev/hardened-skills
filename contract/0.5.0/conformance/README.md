# Conformance suite for contract 0.5.0 (draft)

Language-neutral test data for harnesses and validators. Every file is JSON; manifests are embedded
as YAML text so parsing rules can be tested too.

| File | Layer | What it checks |
|---|---|---|
| [manifests.json](manifests.json) | manifest | whole manifests: valid or not, and which rule rejects them |
| [values.json](values.json) | manifest | single paths, commands, hosts, MCP tools and skill references against the schema |
| [paths.json](paths.json) | manifest | glob matching, placeholder resolution, forbidden targets |
| [commands.json](commands.json) | manifest | command pattern matching and wrapper unwrapping |
| [risk-classes.json](risk-classes.json) | manifest | the risk class of a set of capabilities |
| [consent.json](consent.json) | manifest | whether a change since consent needs nothing, a notice, or new consent |
| [decisions.json](decisions.json) | isolated | a grant plus an action: allow, deny, confirm, or drop at review |
| [lists/](lists/) | both | forbidden targets, review highlights, code extensions, the command-to-capability mapping |

## Rules named in `manifests.json`

| Rule | Checked by |
|---|---|
| `schema` | [hardened-skill.schema.json](../hardened-skill.schema.json) alone |
| `strict-yaml` | the YAML parser: no anchors, aliases, tags or duplicate keys |
| `forbidden-target` | [lists/forbidden.json](lists/forbidden.json), case-insensitive |
| `command-capability` | [lists/command-capabilities.json](lists/command-capabilities.json): named commands must be capabilities; `never` entries are invalid everywhere |
| `skills-self` | a skill listing itself; in these cases the skill under test is named `self` |

A valid manifest passes every rule. An invalid one is rejected by at least the rule named.

## Claiming conformance

- **manifest**: a harness passes `manifests.json`, `values.json`, `paths.json`, `commands.json`,
  `risk-classes.json` and `consent.json`.
- **manifest + isolated**: additionally passes `decisions.json` in its isolated runs.

The reference implementation checks the schema-level cases in
`crates/amboss-core/tests/contract_050.rs`. The suite is a draft and grows with every finding;
a case added here is a requirement, not an example.
