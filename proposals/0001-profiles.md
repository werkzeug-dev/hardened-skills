# 0001 · Modular conformance

Draft for a future version. The current [two layers](../contract/0.6.0/conformance/README.md#claiming-conformance)
remain in force.

A registry should be able to check content without claiming execution support.
Use the [module map](../contract/README.md#module-map) as the starting point. Every profile
requires Core. Claims are cumulative.

| Claim | Additional requirements | Negative test |
|---|---|---|
| manifest | Capabilities, composition and provenance declarations, file integrity and risk classification | Reject a modified file and an unknown mandatory field |
| consent | Identity, effective grants, revocation and approval of changes | Revoke consent, then attempt the same run |
| enforced | Tool mediation, service routing and explicit review behaviour | Deny a call outside the approved routes |
| isolated | Isolation and review, with evidence for I1 through I11 | Verify a child process cannot access an unapproved file |

A host must list its supported modules, reject requests it cannot enforce and show the actual
level for the current run. A skipped mandatory test blocks that claim. A publisher signature
requires a separate trust result. A report names the implementation, revision, environment,
test bundle digest, claim and every exception.

Open question for implementers: can two hosts produce the same result for a nested skill
when only one can give it a separate execution context? A shared context cannot promise a
smaller grant to the helper. Require the host to refuse or obtain consent for the effective authority.
