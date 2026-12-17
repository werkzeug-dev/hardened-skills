# 0002 · Manifest transport

Draft for a future version. The only 0.6.0 representation is the final embedded `hardened:` key.

Some Agent Skills readers reject additional top-level properties. Test a separate
`hardened.yaml` containing the manifest mapping beside `SKILL.md`. Do not silently convert
one representation to another.

- Detect exactly one representation. Refuse both, neither, or an invalid first choice.
- For a separate manifest, hash the full raw `SKILL.md`. Exclude only the manifest itself
  from its own file inventory in addition to the existing exclusions.
- Bind identity to version, representation and exact manifest bytes. Conversion needs a new
  digest, signature and consent. A host that expects Hardened Skills must refuse a missing manifest.
- Test round trips, mismatched pins, both representations and removal of the sidecar.
  Compare effective grants in two readers. Include transport of the entire directory over MCP.

The alternative is to standardize the embedded extension upstream. Seek feedback from
Agent Skills and MCP maintainers about preservation of unknown keys, negotiation and consent
before a decision. A sidecar makes removal easy and cannot force a legacy loader to enforce Hardened Skills.
