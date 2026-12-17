# T5 delivery contract re-issue — request (2026-12-16, issue #2905)

`T5-review` fails because the live delivery contract `01a23ac2-b7c2-7183-9fdf-6094fe74eb93`
carries Phase-G compliance review `01a23ac2-c993-7a21-88f7-702bf9cc7c58` (level `compliant`)
whose `evidence.delegation_ref` is `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`, a
standing-delegation document no longer published after the 2026-12 re-authoring. The published
replacement is decision document `01a2757d-d272-74c5-ba5e-0c063c799f5b` ("Standing delegation
extension — the U5 programme rework (2026-11-21)", active, publishable, published).

The same-contract `architecture.reviews_record` was refused 409 (one review per contract), so
the delivery contract is re-issued preserving its body and scope, with `delegation_ref` set to
the published replacement, `enacting_actions: [architecture.reviews_record]` and a
`revision_note`, superseding `01a23ac2-b7c2-7183-9fdf-6094fe74eb93`.
