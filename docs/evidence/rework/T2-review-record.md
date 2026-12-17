# T2 Phase-G compliance review — delegation reference repair (2026-12-16)

The live delivery contract `01a23ac8-20de-7bcd-b542-097a0bc12072` carried its Phase-G
compliance review `01a23ac8-3257-707e-bea1-82c6817a95bf` (level `compliant`) whose
`evidence.delegation_ref` was `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. That standing-delegation
document was superseded in the 2026-12 re-authoring and is no longer published, so the T2
acceptance manifest check `T2-review` was red.

The current published replacement, "Standing delegation extension — the U5 programme rework
(2026-11-21)", is decision document `01a2757d-d272-74c5-ba5e-0c063c799f5b` (active, publishable,
published, owned by P0).

A same-contract `architecture.reviews_record` call was attempted first (input
`docs/evidence/rework/T2-review-input.json`) and the deployed engine refused it:
`409 the compliance review: this delivery contract already records its one level`. The
refusal is captured at `docs/evidence/rework/T2-contract-revision/00-same-contract-refusal.err`.
The store holds one review per `(tenant, project, contract)` and exposes no review-update
action, so the unchanged verdict was recorded on a new live revision of the same delivery
contract through the governed chain documented in `docs/evidence/rework/T2-contract-revision.md`
and captured under `docs/evidence/rework/T2-contract-revision/`.

The new live delivery contract is `01a27f92-dd32-7827-9e2b-fd56f4cc884f` (requested by the
existing requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc`, board-approved by
`conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` under the published delegation).
Its Phase-G compliance review is `01a27f93-cea3-7c16-89f0-f0898e2db366`, level `compliant`,
same findings, outcome and evidence, with `evidence.delegation_ref` =
`01a2757d-d272-74c5-ba5e-0c063c799f5b`.
