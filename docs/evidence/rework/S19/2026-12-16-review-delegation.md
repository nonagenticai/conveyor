# S19 — Phase-G review delegation reference (2026-12-16)

Unit #2884. The live delivery contract `01a23d03-c6d7-7372-a5ee-64676e492011` carried Phase-G review `01a23fc6-8e3c-7e76-9cc5-449b8de01a3c` (level
`compliant`), whose `evidence.delegation_ref` was `01a2021d-cca2-757c-bfc2-21bd4e4b6d85` — a standing-delegation document
unpublished after the 2026-12 re-authoring (`published_at: null`, `publishable: false`).
`verify-project.py` `S19-review` failed because `check_review` requires the cited delegation to
be a published output.

The published re-authored replacement is `01a2757e-5905-778d-bf46-25155d50a106` ("Owner decision - the assistant provides the conveyor build's approvals (2026-11-22)",
decision, active, published 2026-12-14T17:04:44.057570Z); its
`meta.reauthor_of.document_id` is `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`. The project's live `meta.reopen_decision_ref` is
`01a2757d-d272-74c5-ba5e-0c063c799f5b`.

## Repaired — governed contract re-issue under the published delegation (2026-12-16)

The in-place one-review rule refuses a second `architecture.reviews_record` on the same contract
(409), so the governed contract-reissue route was taken: the delivery contract was re-issued under the matching published
delegation `01a2757e-5905-778d-bf46-25155d50a106` (`meta.reauthor_of.document_id = 01a2021d-cca2-757c-bfc2-21bd4e4b6d85`), approved by the Architecture
Board under that delegation, and the unchanged `compliant` Phase-G review was recorded on the new
live contract. All four governed steps through `scripts/programme-record.py` exited 0.

- Contract: `01a23d03-c6d7-7372-a5ee-64676e492011` (`superseded`) -> `01a28011-24d4-76cd-a4cc-8065b0339435` (`live` v2)
- Board approval: `01a28011-341d-7923-b8b1-c959e00ad7d5` (requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc`, approver
  `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`)
- Review: `01a23fc6-8e3c-7e76-9cc5-449b8de01a3c` -> `01a28011-55c9-71a6-8c01-ad254058f119` (level `compliant`; `evidence.delegation_ref = 01a2757e-5905-778d-bf46-25155d50a106`)
- Published delegation: `01a2757e-5905-778d-bf46-25155d50a106` ("Owner decision - the assistant provides the conveyor build's approvals (2026-11-22)", active, published
  2026-12-14T17:04:44.057570Z)
- Evidence: `review-repair.md`, `reissue-*.json`, `reissue-verify-fresh-snapshot.txt`; receipt
  `docs/evidence/rework/S19.json` refreshed from the fresh live snapshot (`S19-review` PASS).

The note above recorded the gap as measured before the repair; the contract has since been
re-issued and the gap is closed on the live record.

