# T18 — Phase-G compliance review delegation repair (evidence)

Issue #2898, part P1. Measured 2026-12-16 against the live nonagentic tenant and the materialised
design pack (`origin/main@5a1b6912f2`).

## Measured gap

The manifest check `T18-review` fails because the live delivery contract
`01a23d06-cafb-746b-be63-93a037f8aeaf` carries compliance review
`01a23fc7-8728-738e-8f56-c4993ebcdd26` whose `evidence.delegation_ref` is
`01a2021d-cca2-757c-bfc2-21bd4e4b6d85`. That owner-decision document is unpublished
(`status=active`, `publishable=false`, `published_at=null`). The published re-authored replacement
of the same decision, "Owner decision - the assistant provides the conveyor build's approvals
(2026-11-22)", is document `01a2757e-5905-778d-bf46-25155d50a106` (`category=decision`,
`status=active`, `publishable=true`, `published_at=2026-12-14T17:04:44Z`, owned by PLATFORM).

## Governed repair

`architecture.reviews_record` is unique per `(tenant, project, contract)`
(`record_review_tx` uses `ON CONFLICT ... DO NOTHING` then returns 409). The review cannot be
overwritten in place, so the repair follows the by-the-book replacement path:
`architecture.contracts_request` (superseding the live contract, with an `enacting_actions`
declaration) -> `architecture.board_decide` -> `architecture.contracts_approve` ->
`architecture.reviews_record` on the replacement contract, citing the published delegation,
recorded by the `conveyor-approver` actor (distinct from the contract requester).

The first attempt is recorded here: invoking `architecture.reviews_record` on the existing
contract with the corrected delegation, to measure whether the live engine permits an in-place
correction. Its refusal (if any) is saved beside this file and never treated as a pass.

## Evidence files

- `inputs/reviews-record-same-contract.json` — the in-place attempt payload.
- `inputs/contract-request.json`, `inputs/board-decide.json`, `inputs/contract-approve.json`,
  `inputs/reviews-record.json` — the replacement-chain payloads (written before each write).
- `readback/*.json` — the live read-backs captured after each write.
