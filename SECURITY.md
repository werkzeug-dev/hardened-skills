# Security and threat model

Assume a skill author, repository file, service reply or model output can give hostile instructions.
An honest skill can also ask for too much access. Protect project data, user credentials,
accounts, local configuration, consent records and the integrity of changes.

## Trust boundaries

| Boundary | Failure | Required check or control |
|---|---|---|
| Distribution to host | A package includes changed or extra files | Verify the full inventory against a stable snapshot. Compare identity with a trusted source |
| Reader to agent | Two parsers disagree or author text resembles a prompt from the host | Reject ambiguous headers. Separate author text from host controls. Obtain consent first |
| Agent to host tools | An action exceeds the approved grant | Check the actual action and all child operations. Deny unknown actions |
| Project to network | A permitted request includes confidential data | Show combinations of local reads and external routes. Deny them by policy when necessary |
| Agent to broker | A service uses a different account or performs an external change | Bind account and route to consent. Check the operation and confirm the effect |
| Skill to helper | A helper acquires the caller's authority | Show effective grants. Reject combinations that local policy cannot permit |
| Run to next run | State from another project changes behaviour | Partition state and keep executable configuration outside writable state |
| Review to application | The patch or original files change after approval | Stop writers, verify the approved inputs and require another review on conflict |

## Limits

Trust the host, OS, policy configuration and approval interface only after reviewing their
deployment. A compromised host can misrepresent any result. Content digests alone do not
authenticate a publisher. A host allowlist does not control request contents. A model provider
can receive information that the agent reads. An approved external action may be irreversible.

The [reference runtime](implementations/amboss/README.md#limits-and-upgrades) shares proxy
access between the agent and its children. Git history can expose hidden files. The harness
must stop child processes. Applying a patch across several files is not atomic.
No implementation in this repository has passed an independent security audit.

## Report a problem

Use the repository's private vulnerability reporting option if available. Otherwise open an
issue asking for a private contact channel. Omit sensitive details from the public issue.
Include the affected version, OS, expected boundary and a minimal reproduction with dummy data
in the private report. Never send live credentials, private repositories or customer data.
Maintainers should coordinate a fix, regression test and disclosure with affected implementers.
