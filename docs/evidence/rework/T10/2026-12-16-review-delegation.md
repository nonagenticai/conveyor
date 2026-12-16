# T10 — Phase-G review delegation reference (2026-12-16)

Unit #2890. The live delivery contract `01a23ac9-731b-775b-932a-5722af121630` carried Phase-G review `01a23ac9-842c-7d91-8a16-cea18920d865` (level
`consistent`), whose `evidence.delegation_ref` was `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` — a standing-delegation document
unpublished after the 2026-12 re-authoring (`published_at: null`, `publishable: false`).
`verify-project.py` `T10-review` failed because `check_review` requires the cited delegation to
be a published output.

The published re-authored replacement is `01a2757d-d272-74c5-ba5e-0c063c799f5b` ("Standing delegation extension — the U5 programme rework (2026-11-21)",
decision, active, published 2026-12-14T17:04:11.630730Z); its
`meta.reauthor_of.document_id` is `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. The project's live `meta.reopen_decision_ref` is
`01a2757d-d272-74c5-ba5e-0c063c799f5b`.

## Repaired — governed contract re-issue under the published delegation (2026-12-16)

The in-place one-review rule refuses a second `architecture.reviews_record` on the same contract
(409), so the governed contract-reissue route was taken: the delivery contract was re-issued under the matching published
delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` (`meta.reauthor_of.document_id = 01a1ff1f-e4ba-72dc-9c1a-13049933cf14`), approved by the Architecture
Board under that delegation, and the unchanged `consistent` Phase-G review was recorded on the new
live contract. All four governed steps through `scripts/programme-record.py` exited 0.

- Contract: `01a23ac9-731b-775b-932a-5722af121630` (`superseded`) -> `01a28012-e26f-7e32-a2f9-c41bf4fa2df1` (`live` v2)
- Board approval: `01a28012-f2de-7fcb-922a-b55be7e2e31a` (requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc`, approver
  `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`)
- Review: `01a23ac9-842c-7d91-8a16-cea18920d865` -> `01a28013-1360-7410-8210-ad3ce8517c2b` (level `consistent`; `evidence.delegation_ref = 01a2757d-d272-74c5-ba5e-0c063c799f5b`)
- Published delegation: `01a2757d-d272-74c5-ba5e-0c063c799f5b` ("Standing delegation extension — the U5 programme rework (2026-11-21)", active, published
  2026-12-14T17:04:11.630730Z)
- Evidence: `review-repair.md`, `reissue-*.json`, `reissue-verify-fresh-snapshot.txt`; receipt
  `docs/evidence/rework/T10.json` refreshed from the fresh live snapshot (`T10-review` PASS).

The note above recorded the gap as measured before the repair; the contract has since been
re-issued and the gap is closed on the live record.

