# T19F Phase-G compliance review — delegation reference repair (2026-12-16, issue #2900)

The live delivery contract `01a23d08-1fa2-72a2-86f5-71d99474aa9a` carries Phase-G review `01a23fc8-4359-779c-9b65-e352b911e71f`
(level `compliant`) whose `evidence.delegation_ref` is
`01a2021d-cca2-757c-bfc2-21bd4e4b6d85` — a standing-delegation decision document that is no
longer published after the 2026-12 re-authoring. `verify-project.py` `T19F-review` fails because
`check_review` requires the cited delegation to be a published output.

The current published re-authored replacement for "Owner decision - the assistant provides the
conveyor build's approvals (2026-11-22)" is decision document
`01a2757e-5905-778d-bf46-25155d50a106` (active, publishable, published, owned by PLATFORM).

This file records the direct `architecture.reviews_record` attempt against the same live
contract, through `scripts/programme-record.py`, acting as `conveyor-approver`
(`01a1e8a7-8b23-76a9-9114-aafb95f7a545`, distinct from the contract requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`).

Result (exit 1):

```
error: architecture.reviews_record refused (409): the compliance review: this delivery contract already records its one level
command terminated with exit code 1
FAILED: architecture.reviews_record: transport exited 1
```
