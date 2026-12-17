# Specification index

The [0.6.0 editor’s draft](0.6.0/README.md) is the current text.
The [schema](0.6.0/hardened-skill.schema.json) checks structure.
The [suite](0.6.0/conformance/README.md) supplies machine-readable examples and minimum lists.
Report any disagreement among these sources through the [change process](../GOVERNANCE.md).

## Module map

Read Core first. Follow the links for the features that your host supports.
This index groups existing requirements. It does not change the two conformance layers of 0.6.0.

| Module | Rules | Evidence |
|---|---|---|
| Core | [Layout](0.6.0/README.md#skill-layout), [parsing](0.6.0/README.md#parsing), [files](0.6.0/README.md#files), [versions](0.6.0/README.md#versioning-and-extensions) | Manifest and directory vectors |
| Capabilities | [Grants](0.6.0/README.md#capabilities), [paths](0.6.0/README.md#paths), [forbidden targets](0.6.0/README.md#forbidden-targets) | Values, paths and command vectors |
| Consent | [Consent](0.6.0/README.md#consent), [risk](0.6.0/README.md#risk-classes-and-policy) | Change decisions and risk classes |
| Composition | [Skills](0.6.0/README.md#skills), [sub-agents](0.6.0/README.md#sub-agents) | Pin checks and effective grants |
| Provenance | [Identity](0.6.0/README.md#identity-integrity-and-signatures), [distribution](0.6.0/README.md#distribution) | Trusted digest or verified signature |
| Services | [Routes](0.6.0/README.md#services), [credentials](0.6.0/README.md#outward-actions-and-credentials) | Service validation and broker decisions |
| Isolation | [I1–I11](0.6.0/README.md#isolated-profile), [conversation](0.6.0/README.md#conversation-mapping), [actions](0.6.0/README.md#abstract-actions) | Host tests for each guarantee |
| Review | [Review](0.6.0/README.md#review) | Approved files and rejected changes |

## Earlier drafts

[0.5.0](0.5.0/README.md) · [0.4.0](0.4.0/README.md) · [0.3.0](0.3.0/README.md) · [0.2.0](0.2.0/README.md) · [0.1.0](0.1.0/README.md)

Use the version in the manifest. Refuse unknown versions. Do not select an older version automatically.

## Licenses

[CC BY 4.0](../LICENSES/CC-BY-4.0.txt) covers the specification text and documentation.
[Apache-2.0](../LICENSES/Apache-2.0.txt) covers schemas, interface definitions, code and test data.
See the [license map](../LICENSE) for attribution.
