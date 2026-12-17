# T2 delivery contract revision and Phase-G review repair (2026-12-16)

`T2-review` failed on the fresh 2026-12-15 snapshot because the live delivery contract
`01a23ac8-20de-7bcd-b542-097a0bc12072` carries one Phase-G review
(`01a23ac8-3257-707e-bea1-82c6817a95bf`, level `compliant`) whose `evidence.delegation_ref`
is `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`, a standing-delegation decision document that is
no longer published after the 2026-12 re-authoring. The published replacement is decision
`01a2757d-d272-74c5-ba5e-0c063c799f5b`, "Standing delegation extension — the U5 programme
rework (2026-11-21)" (active, publishable, published, P0-owned).

A same-contract `architecture.reviews_record` call was attempted first through
`scripts/programme-record.py` (input `docs/evidence/rework/T2-review-input.json`, evidence
`docs/evidence/rework/T2-review-record.md`) and the deployed engine refused it:
`409 the compliance review: this delivery contract already records its one level`
(the store holds one review per `(tenant, project, contract)` and exposes no review-update
action).

The governed route is the contract-revision pattern used by the 2026-12-03 review campaign
(`scripts/review-live-contracts.py`): re-issue the delivery contract with the same body and
scope (adding the declared `enacting_actions` and a revision note), approve the new revision
by a board decision under the published delegation, and record the unchanged Phase-G verdict
on the new live contract with the published `delegation_ref`.

Writes, each through `scripts/programme-record.py` with its evidence file and read-back:

1. `architecture.contracts_request` — input `T2-contract-request-input.json`; supersedes
   `01a23ac8-20de-7bcd-b542-097a0bc12072`; requested by the existing requester
   `01a1cf1e-09dd-7580-99cc-de395f3e86cc`.
2. `architecture.board_decide` — the Conveyor Architecture Board
   (`01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`) approves the new contract under the published
   delegation, acting as `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`).
3. `architecture.contracts_approve` — approves the new contract citing that board decision and
   the published delegation, acting as `conveyor-approver`.
4. `architecture.reviews_record` — records the same Phase-G verdict on the new live contract
   with `delegation_ref` = `01a2757d-d272-74c5-ba5e-0c063c799f5b`, acting as
   `conveyor-approver`.

Read-backs are recorded under `docs/evidence/rework/T2-contract-revision/`.
