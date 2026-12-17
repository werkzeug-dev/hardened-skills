# Python interoperability checker

This small second implementation checks declarations, a directory inventory, SHA-256 pins
and risk classes. It uses Python 3.11 or later, PyYAML and jsonschema. No Rust build is required.

```sh
uv run --locked python implementations/python/hardened_skills.py examples/outline registry/research/1.3.1
uv run --locked python implementations/python/check.py
```

The first command prints a JSON array. It returns a nonzero status if any directory fails.
The second command runs the shared test vectors. Use [the comparison procedure](../../CONTRIBUTING.md#verification)
to check a Rust report against Python.

Wildcard checks use the [offline suffix index](../public_suffix_list.dat).
Use a stable local directory. This checker reads whole files into memory. It does not isolate
untrusted input, enforce runtime policy, verify signatures, detect all executable content,
or implement the full command grammar. It refuses reserved programs
in tool patterns. Do not use a successful check to authorize a run.
