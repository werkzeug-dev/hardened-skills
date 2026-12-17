# Contribute to Hardened Skills

Comment on the draft in [Discussions](https://github.com/werkzeug-dev/hardened-skills/discussions)
first; each category has a form. Use [governance](GOVERNANCE.md) for specification changes. For an implementation fix,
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
cargo test -p amboss-core --test contract_010
mkdir -p target
cargo run --locked --quiet -p amboss -- inspect --json registry/*/* examples/* > target/amboss.json
uv run --locked python implementations/python/check.py --compare target/amboss.json
uv run --locked python tools/check_reader.py -- .venv/bin/python implementations/python/hardened_skills.py
python3 tools/bundle.py
```

The build writes a standalone test archive and
`SHA256SUMS` in `dist/`. The archive contains the draft, schema, suite, example, test driver,
license map and both license texts. A local build does not publish a release.

## Refresh the Public Suffix List

Both readers use [one offline index](implementations/public_suffix_list.dat).
The header records the upstream version and commit. To rebuild the index, run
`uv run --locked python tools/update_psl.py`. Supply a local copy of the
[official list](https://publicsuffix.org/list/public_suffix_list.dat) as the
last argument to reproduce a specific revision.

The generator converts both sections to ASCII with IDNA. It adds each ancestor
because a wildcard must not cover a suffix. The readers apply one-label wildcard
rules and exceptions to the base name after removing the port. Validation
requires no network access. Rebuild amboss to embed a changed index.

[Update Public Suffix List](.github/workflows/update-psl.yml) runs each Monday
and on manual request from `main`. It tests changes with both readers and
pushes only to `codex/update-psl`. Use the link in the job summary to open a
pull request. Review removed suffixes and new exceptions because they can
permit more hosts. Delete the branch after review so the next update can run.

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
