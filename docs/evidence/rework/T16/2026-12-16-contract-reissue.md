# T16 delivery contract re-issue — request (2026-12-16, issue #2896)

`T16-review` fails because the live delivery contract `01a23ac6-8abf-7f32-a30c-f43bbeed3f99`
carries one Phase-G compliance review `01a23ac6-9dfe-7ba6-a0d1-0869ebe513c3` (level
`consistent`) whose `evidence.delegation_ref` is
`01a1ff1f-e4ba-72dc-9c1a-13049933cf14`, a standing-delegation document that is no longer
published after the 2026-12 re-authoring. The published replacement is decision document
`01a2757d-d272-74c5-ba5e-0c063c799f5b` ("Standing delegation extension — the U5 programme
rework (2026-11-21)", active, publishable, published, owned by P0).

A same-contract `architecture.reviews_record` was refused `409 the compliance review: this
delivery contract already records its one level` (see `2026-12-16-review-delegation.md`); the
store holds one review per `(tenant, project, contract)` and exposes no review-update action.

The governed repair is the contract-revision pattern used by T2/T4/S01/T19F: re-issue the
delivery contract preserving its body and scope, with `delegation_ref` set to the published
replacement, the declared `enacting_actions`, and a `revision_note`; approve the new revision
by a board decision under the published delegation; and record the unchanged Phase-G verdict on
the new live contract.

This act (`architecture.contracts_request`, input
`2026-12-16-contract-reissue-request-input.json`) supersedes
`01a23ac6-8abf-7f32-a30c-f43bbeed3f99`, requested by the existing requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`.
