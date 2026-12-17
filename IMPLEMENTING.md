# Implement Hardened Skills in five minutes

Start with the [outline skill](examples/outline/SKILL.md). Its only input is the request.
The commands below run from the repository root. They do not execute the skill.

```sh
uv run --locked python implementations/python/hardened_skills.py examples/outline
uv run --locked python implementations/python/check.py
```

For the Rust reference implementation, run the following command.

```sh
cargo run --locked -p amboss -- inspect examples/outline
```

Both outputs must give the same manifest digest, requested context and risk class.
The expected values for the outline are `sha256:8679debdaf12f4863a7f8952776b406ca5881cf4024e571620aae7b806988a79`, `isolated` and `read-only`.
The context describes a request. Neither command starts an isolated run.

## Implement a reader

1. Read a stable snapshot. Start with the [directory vectors](contract/0.6.0/conformance/directories.json).
   Reject links, special files, duplicate names and invalid UTF-8 before interpreting content.
2. Locate the exact frontmatter delimiters. Parse the entire header and the final `hardened:` block
   independently. Reject duplicate keys, aliases and disagreement. Preserve the original bytes.
3. Check the version and [schema](contract/0.6.0/hardened-skill.schema.json). Apply the
   [additional rules](contract/0.6.0/conformance/README.md#rules-named-in-manifestsjson).
4. Hash the bytes from the start of `hardened:` to the start of the closing delimiter.
   Hash `SKILL.md` again with only those bytes removed. Hash the other files as stored.
   Compare the complete inventory and each digest. Never hash a YAML reserialization.
5. Report validity separately from publisher identity and enforcement. Stop here for static inspection.

## Implement a host

Resolve placeholders for this project. Check the [forbidden targets](contract/0.6.0/README.md#forbidden-targets).
Apply local policy. Refuse requirements that the host cannot provide. Show the effective
grants and any external routes before the model sees the skill. Save consent against the
verified identity, version, grants and environment. Repeat verification before launch.

Map native tools to [abstract actions](contract/0.6.0/README.md#abstract-actions).
Test each decision against real host operations. Never infer isolation from a passing schema check.
For example, a write to a file outside an approved path can succeed in a private copy.
The host must exclude that change from the patch.

## Interoperate with other formats

An ordinary Agent Skills loader can ignore or reject the extra key. Never remove the key and
retain an enforcement claim. The [MCP Skills extension](https://github.com/modelcontextprotocol/ext-skills)
can transport a complete file. Its raw file digest includes the manifest. Verify the transport
bytes first. Then apply the two Hardened Skills hashes above. Keep both identities distinct.

See the [implementation matrix](implementations/README.md) before making a conformance claim.
