# Conformance suite for contract 0.6.0 (draft)

Language-neutral test data for harnesses and validators. Every file is JSON; manifests are embedded
as YAML text so parsing rules can be tested too.

| File | Layer | What it checks |
|---|---|---|
| [manifests.json](manifests.json) | manifest | whole manifests: valid or not, and which rule rejects them |
| [values.json](values.json) | manifest | single paths, tools, hosts, provider and browser values and skill references |
| [paths.json](paths.json) | manifest | glob matching, placeholder resolution, forbidden targets (`hidden`, `read-only`) |
| [commands.json](commands.json) | manifest | tool pattern matching and wrapper unwrapping |
| [risk-classes.json](risk-classes.json) | manifest | the risk class of a manifest |
| [consent.json](consent.json) | manifest | whether a change since consent needs nothing, a notice, or new consent |
| [decisions.json](decisions.json) | isolated | a grant plus an action: allow, deny, confirm, or drop at review |
| [lists/](lists/) | both | forbidden targets, review highlights, code extensions, the command-to-capability mapping, programs that are never patterns, local ports a local app may never reach |

## Rules named in `manifests.json`

| Rule | Checked by |
|---|---|
| `schema` | [hardened-skill.schema.json](../hardened-skill.schema.json) alone |
| `strict-yaml` | [Parsing](../README.md#parsing): no anchors, aliases, tags or duplicate keys; every scalar that is not a key, boolean or integer is quoted |
| `forbidden-target` | [lists/forbidden.json](lists/forbidden.json), case-insensitive: hidden targets in `read` or `write`, read-only targets in `write` |
| `command-capability` | [lists/command-capabilities.json](lists/command-capabilities.json): commands a capability covers must be that capability; `never` entries are invalid everywhere |
| `vendor-profile` | [Vendor profiles](../README.md#vendor-profiles): `via.cli` and `env` need a profile; this suite carries none yet, so both are refused |
| `local-ports` | [Local apps](../README.md): `localhost:<port>` routes may not reach the ports in [lists/local-ports.json](lists/local-ports.json) |
| `service-credentials` | [Service credentials](../README.md#service-credentials): an HTTP credential's `host` is one entry of the route |
| `skills-self` | a skill listing itself; in these cases the skill under test is named `self` |

A valid manifest passes every rule. An invalid one is rejected by at least the rule named.

## Not here yet

- Vendor profiles (Lark, Salesforce `sf`, `gcloud`, the forge APIs). Until they exist every `cli`
  route is refused.
- The Public Suffix List: `values.json` cases marked `needs: public-suffix-list` require it.
- Layout cases (executable code with and without `run: scripts`, paths outside the skill directory).

## Claiming conformance

- **manifest**: a harness passes `manifests.json`, `values.json`, `paths.json`, `commands.json`,
  `risk-classes.json` and `consent.json`.
- **manifest + isolated**: additionally passes `decisions.json` in its isolated runs.

The reference implementation checks the manifest layer in
`crates/amboss-core/tests/contract_060.rs`, except the `resolution` cases of `paths.json` and
all of `decisions.json`, which it does not check by machine yet, and the `values.json` cases
marked `needs: public-suffix-list`, which it skips. The suite is a draft and grows with every
finding; a case added here is a requirement, not an example.
