# T4 Phase-G compliance review — delegation re-point (issue #2904)

The prior live delivery contract `01a23ac8-acc3-794f-b18a-bc34fc57e874` carried Phase-G compliance
review `01a23ac8-bfa2-7559-9f5e-b264e9629cc3` (level `consistent`, reviewer `conveyor-approver`),
whose evidence named `delegation_ref` `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. The 2026-12 output
re-authoring superseded and unpublished that document; the current published re-authored
replacement is decision output `01a2757d-d272-74c5-ba5e-0c063c799f5b` ("Standing delegation
extension — the U5 programme rework (2026-11-21)", project P0, category decision, status active,
published).

A direct `architecture.reviews_record` against the same contract was refused by the engine:
`409 the compliance review: this delivery contract already records its one level` — one review is
recorded per `(tenant, project, contract)` and the action does not update in place. The governed
repair therefore re-issued the live delivery contract as
`01a27f93-aea3-7463-805f-035177b2359d` (superseding `01a23ac8-acc3-794f-b18a-bc34fc57e874`,
board decision `01a27f93-f35a-7dde-8e4f-812adb4e10e2`, approved at v2) and records this Phase-G
compliance review on the live contract as `conveyor-approver`
(`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), distinct from the contract requester `georgiedekker`
(`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`). The same project_id, level, findings and outcome are
kept; `evidence.delegation_ref` is replaced by the published replacement and the prior reference
is retained under `evidence.repoint`.
