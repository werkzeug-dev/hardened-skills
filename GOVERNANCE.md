# Governance

Hardened Skills is an open specification project. This document describes the initial process.
Anyone can file a proposal, submit a test case or implement the specification.
Participation requires no membership or use of amboss.

## Decisions

1. Open a public proposal using the [template](proposals/TEMPLATE.md). Give it the next free number.
2. Submit the proposed text, a compatibility analysis and positive and negative test cases.
   Identify any new authority a host would give a skill.
3. Repository maintainers announce a review period of at least 14 calendar days in the proposal.
   A substantive change restarts the period. Editors record objections and responses in the proposal.
4. Seek consensus. For acceptance, require two named reviews, including an implementer outside
   the author's project. The author cannot approve their own proposal. If that review is unavailable,
   keep the proposal in draft. A maintainer records the decision, reasons, links and date.
5. Keep accepted proposals in the repository. Integrate their text and vectors in the applicable
   draft. Reopen a decision through a new proposal that references the prior decision.

Repository maintainers act as initial editors. They maintain the proposal index, preserve
dissent and publish test results. Disclose conflicts and abstain from affected decisions.
Correct spelling, broken links and implementation defects by ordinary pull request.
A change to required behaviour always uses the proposal process. Follow the
[security process](SECURITY.md#report-a-problem) for sensitive reports.

## Versions

The version in a manifest selects its rules. A published version is immutable. A change that
existing skills or hosts cannot satisfy requires a new version directory, schema identifier,
migration notes and tests for both versions. Old versions stay available. Tag releases as
`hardened-skills-vX.Y.Z`. Version amboss independently. A passing implementation test cannot amend the text.

## Release criteria

Before a stable 1.0 release, record public evidence for every item.

- Two independently maintained validators and two host integrations with reproducible results.
- Complete tests for every mandatory rule, with no skipped mandatory cases in a claimed layer.
- At least 100 distinct skills from multiple publishers. Report successful tasks separately
  from valid manifests. Include permission comprehension tests with users.
- Independent security review, resolution of blocking findings and a published threat model.
- Decisions on the extension format, conformance claims and unresolved security questions.
- A release candidate, a 30-day public comment period, recorded decisions, source revision,
  immutable test bundle and checksums. The release manager verifies the archive from a clean checkout.

The current draft has not met these criteria. An unofficial implementation report carries no certification.
