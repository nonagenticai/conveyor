# T15 — Phase-G review delegation repair (2026-12-16)

Unit #2895, P1. The declared gate of T15 is proved by the acceptance manifest
`acceptance/programme/T15.toml`. `T15-review` failed on the installed 2026-12-16 snapshot
(`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 14:38:59Z).

## Measured gap

The live delivery contract `01a23ac6-0a9a-70a0-87fb-77c7e341e0b3` (version 2, requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`) carried Phase-G review
`01a23ac6-1c3c-761e-8699-6be9a59c6961` (level `compliant`, recorded 2026-12-03). Its
`evidence.delegation_ref` named `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`, the standing-delegation
extension unpublished in the 2026-12 re-authoring (`documents.get` shows `publishable=false`,
`published_at=null`). The published re-authored replacement with the same title and content
hash (`f0ed9dc4251af07eda0a0f5a8361b8f312a4aa3d9ce774b506fabf5e9e77e9e0`) is decision
`01a2757d-d272-74c5-ba5e-0c063c799f5b` ("Standing delegation extension — the U5 programme
rework (2026-11-21)", active, publishable, published 2026-12-14).

`architecture.reviews_record` refuses a second review on the same (project, contract)
(`review_one UNIQUE (tenant_id, project_id, contract_id)`; no review-update action), so the
delivery contract was re-issued under the published delegation following the S00 precedent.

## Governed repair — delivery contract re-issued under the published delegation

Every write used `scripts/programme-record.py` against the deployed engine with its evidence
file present, and was read back.

| Act | Action | Actor | Result / read-back |
|---|---|---|---|
| Re-issue contract | `architecture.contracts_request` (input `reissue-contract-request-input.json`; supersedes `01a23ac6-0a9a-70a0-87fb-77c7e341e0b3`, body preserved + `delegation_ref` updated + `revision_note` + `enacting_actions: [architecture.reviews_record]`) | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | contract `01a27ff8-0a4a-701d-83a9-f336f713abbf` created draft, read back — `reissue-contract-request.json` |
| Board decision | `architecture.board_decide` (input `reissue-board-decide-input.json`; `approved`, subject contract `01a27ff8-0a4a-701d-83a9-f336f713abbf`, body `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b`) | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | approval `01a27ff8-9e44-734e-8474-3b9664706f2a`, status approved; board read back — `reissue-board-decide.json` |
| Approve contract | `architecture.contracts_approve` (input `reissue-contract-approve-input.json`; If-Match 1, approval `01a27ff8-9e44-734e-8474-3b9664706f2a`, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`) | `conveyor-approver` (distinct from requester) | contract `01a27ff8-0a4a-701d-83a9-f336f713abbf` live v2, read back — `reissue-contract-approve.json` |
| Phase-G review | `architecture.reviews_record` on the live contract `01a27ff8-0a4a-701d-83a9-f336f713abbf`, level `compliant`, same findings and evidence object + `repoint` note, `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b` | `conveyor-approver` | review `01a27ff9-512e-7e19-9133-fc8df3449af2`, read back by `architecture.reviews_get` — `reissue-review-record.json` |

The superseded contract `01a23ac6-0a9a-70a0-87fb-77c7e341e0b3` remains in the record as
`superseded` with its historical review; the live contract carries the same compliant verdict,
findings and evidence, now citing the published delegation id.

## Read-back

The refreshed live data snapshot (taken through the deployed pod binary at
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T17:09:45Z) shows the
live delivery contract `01a27ff8-0a4a-701d-83a9-f336f713abbf` and review
`01a27ff9-512e-7e19-9133-fc8df3449af2` citing the published delegation. `T15-contract` and
`T15-review` pass in the refreshed receipt `docs/evidence/rework/T15.json`; the manifest is red
only on `T15-rework` (`seed_live_drift:T15`, derived after the P3 reopen — see
`2026-12-16-status-reopen.md`) and its aggregated `gate`.
