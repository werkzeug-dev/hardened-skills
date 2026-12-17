# Implementation status

These are project tests of draft 0.1.0. Both implementations live in this repository.
They use separate parsing code and the same public schema and test data.
Neither has independent certification.

| Check | [amboss](amboss/README.md) | [Python](python/README.md) |
|---|---|---|
| Manifest and directory cases | Tested | Tested |
| Single values | Tested, including public suffixes | Tested, including public suffixes |
| Forbidden targets and risk classes | Tested | Tested |
| Glob and path resolution | Tested | Outside scope |
| Command matching and consent | Tested | Outside scope |
| Registry digest, risk and context | Compared | Compared |
| Isolated decisions | Partial macOS tests | No runtime |
| Publisher signatures | Unverified | Unverified |

No complete `manifest` or `manifest + isolated` claim is made. Neither the registry
nor the test suite measures task completion. The registry contains 33 versions from
one upstream project. A second language does not establish independent adoption.

[Reproduce the comparison](../CONTRIBUTING.md#verification) or submit a report with
your implementation version, OS, suite revision, results, skips and known deviations.
