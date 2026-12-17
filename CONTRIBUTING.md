# Contribute to Hardened Skills

Use [governance](GOVERNANCE.md) for specification changes. For an implementation fix,
add a regression test in the affected implementation. Keep shared vectors independent
of a language, a product and the local filesystem. Use fictitious accounts and test data.

## Verification

Run the following commands at the repository root. The full runtime suite needs macOS.
Install Rust through rustup and Python dependencies through uv. The repository pins the
Rust toolchain and the Python dependency graph.

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo test -p amboss-core --test contract_060
mkdir -p target
cargo run --locked --quiet -p amboss -- inspect --json registry/*/* examples/* > target/amboss.json
uv run --locked python implementations/python/check.py --compare target/amboss.json
uv run --locked python tools/check_reader.py -- .venv/bin/python implementations/python/hardened_skills.py
python3 tools/bundle.py
```

The build writes a standalone test archive and
`SHA256SUMS` in `dist/`. The archive contains the draft, schema, suite, example, test driver,
license map and both license texts. A local build does not publish a release.

## Submit results

Identify the implementation version, operating system, specification version and exact suite
revision. List each group with its passed, failed and skipped cases. Include the reasons for
skips. State whether you tested a parser, policy decisions or real operations. Include commands
and expected results. Report unsupported features even if the remaining cases pass.

Use [Conventional Commits](AGENTS.md). Keep generated reports, local environments and release
archives out of source control. Follow the [security policy](SECURITY.md) for private findings.

## Contribution licenses

By submitting a contribution, you agree to license it under the [terms for that material](LICENSE).
Use Apache-2.0 for software, schemas, test data and original examples. Use CC BY 4.0 for
the specification text and documentation. Keep upstream licenses and notices with registry
skills. Submit only material that you have permission to contribute under those terms.
