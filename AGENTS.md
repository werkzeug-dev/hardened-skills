# AGENTS.md

## Commits

Use [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/):

```
<type>(<scope>): <summary>

<body: why, not what>
```

- **type:** `feat`, `fix`, `docs`, `refactor`, `test`, `build`, `ci`, `chore`, `perf`
- **scope** (optional): the crate (`amboss`, `amboss-core`, `amboss-run`), `contract` or `registry`
- **summary:** imperative, lower case, no trailing period, at most 72 characters
- Breaking changes: add `!` after the type or scope and a `BREAKING CHANGE:` footer. Any change to
  `contract/<version>/` that existing skills cannot satisfy is breaking and needs a new contract version.

Examples:

```
feat(amboss): add lint --json
fix(amboss-core): reject .env files in nested grant paths
feat(contract)!: require hardened.source

BREAKING CHANGE: skills without a source no longer validate.
```

## Before committing

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets
cargo test --workspace
```

After changing `contract/<version>/conformance/`, run `cargo test -p amboss-core --test contract_050`.
