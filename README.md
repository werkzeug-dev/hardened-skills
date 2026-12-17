# Hardened Skills Specification

**Hardened Skills 0.1.0 · Open specification draft**

An [Agent Skill](https://agentskills.io/specification) tells an agent how to do a task.
Hardened Skills adds a declaration of the files, tools and services that the task needs.
A host checks the files, asks for consent and reports which restrictions it can enforce.

[Read the specification](contract/0.1.0/README.md) · [Implement Hardened Skills](IMPLEMENTING.md) · [Run the tests](contract/0.1.0/conformance/README.md)

## A skill with no requested permissions

The [outline example](examples/outline/SKILL.md) works on text supplied by the user.
Its manifest requests no capabilities. The digest covers the skill with the manifest removed.
A change to the instructions invalidates the digest.

```yaml
---
name: outline
description: Write an outline of the supplied text.
hardened:
  version: "0.1.0"
  capabilities: {}
  files:
    SKILL.md: "sha256:eb6b04bb685aac56e260ebaf1a746fc552ccef853a74b50e2be3a0ce61403ed4"
  hardened-by: {tool: "example"}
---
Write a short outline. Use only the text in the request.
```

A digest can detect a change against a trusted copy. It cannot identify the publisher.
A loader that ignores `hardened` does not enforce the Hardened Skills rules. A valid manifest cannot
prove that the instructions are safe.

## Choose a starting point

| Task | Resource |
|---|---|
| Write or review a skill | [Guide](IMPLEMENTING.md) and [registry](registry/README.md) |
| Write a validator | [Module map](contract/README.md), [JSON Schema](contract/0.1.0/hardened-skill.schema.json) and [test data](contract/0.1.0/conformance/README.md) |
| Integrate a host | [Threat model](SECURITY.md), [enforcement levels](contract/0.1.0/README.md#enforcement-levels) and [implementation status](implementations/README.md) |
| Use the reference implementation | [amboss for Rust](implementations/amboss/README.md) |
| Check interoperability | [Python checker](implementations/python/README.md) and [reproduction steps](CONTRIBUTING.md) |
| Comment on the draft | Discussions → [Feedback](https://github.com/werkzeug-dev/hardened-skills/discussions/categories/feedback) |
| Ask a question | Discussions → [Q&A](https://github.com/werkzeug-dev/hardened-skills/discussions/categories/q-a) |
| Propose a change | [Governance](GOVERNANCE.md) and [proposals](proposals/README.md) |

## Status

This project develops an extension to Agent Skills. It has no endorsement from the Agent Skills or MCP projects.
Version 0.1.0 can change. Identify a draft by its Git revision when you report results.
The [release criteria](GOVERNANCE.md#release-criteria) require evidence from independent implementers.

The specification defines behaviour. amboss is the reference implementation. A difference
between the two requires a review. Rust, macOS and amboss are optional for implementers.

## License

- [Apache-2.0](LICENSES/Apache-2.0.txt) covers all project software, schemas, test data and original examples.
- [CC BY 4.0](LICENSES/CC-BY-4.0.txt) covers the specification text and documentation.
- Registry skills retain their upstream licenses.

See the [license map](LICENSE) for details and suggested attribution.
