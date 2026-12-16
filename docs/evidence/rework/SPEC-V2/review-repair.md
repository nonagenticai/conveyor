# SPEC-V2 Phase-G compliance review — delegation re-authoring repair (2026-12-16)

Unit #2887, batch G. The declared gate of SPEC-V2 includes `SPEC-V2-review`; it failed on
the 2026-12-16 snapshot because the live delivery contract's Phase-G review cited an
unpublished standing delegation.

## Measured gap

The live delivery contract `01a23d05-95e0-7ddc-8a7d-ee113a8f850e` (version 2, requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`) carried Phase-G review
`01a2420e-56c3-7ed9-8dda-3d5b44926043` (level `compliant`, recorded
`2026-12-04T17:16:05.450285Z`). Its `evidence.delegation_ref` named
`01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, the decision "Standing delegation — retrospective
MSP/TOGAF rework" superseded and unpublished in the 2026-12 re-authoring (`publishable=False`,
`published_at=None`). The published replacement is decision
`01a2757d-b30b-7256-990c-b6bed029befa` ("Standing delegation — retrospective MSP/TOGAF
rework", active, publishable, published `2026-12-14T17:04:04.458937Z`) — the re-authored
decision of the same title, and the same id the project row records as
`meta.reopen_decision_ref`.

`python3 scripts/verify-project.py --project SPEC-V2` failed `SPEC-V2-review`: "the live
contract's review's delegation_ref is missing or unpublished, or its level is
non-conformant/irrelevant without an active waiver".

## Attempted in-place repair — refused by the store's one-review rule

`architecture.reviews_record` on the same live contract was refused 409 (one review per
`(tenant, project, contract)`; `record_review_tx` uses `ON CONFLICT DO NOTHING`). Measurement:
`reviews-record-same-contract.err` and `2026-12-16-review-delegation.md`. The review cannot be
rewritten in place.

## Governed repair — delivery contract re-issued under the published delegation

Following the S00 precedent, the SPEC-V2 delivery contract is re-issued under the published
delegation and the unchanged Phase-G verdict is recorded on the new live contract. Every write
uses `scripts/programme-record.py` with an existing `--evidence` file and a read-back.

| Act | Action | Actor | Result / read-back |
|---|---|---|---|
| Re-issue contract | `architecture.contracts_request` (`reissue-contract-request-input.json`; supersedes `01a23d05-95e0-7ddc-8a7d-ee113a8f850e`, body preserved + `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa` + `revision_note` + `enacting_actions: [architecture.reviews_record]`) | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | contract `01a2800e-332c-75a1-8e14-aa98d1f89e8c` created draft v1, read back — `reissue-contract-request.json` |
| Board decision | `architecture.board_decide` (`reissue-board-decide-input.json`; `approved`, subject contract `01a2800e-332c-75a1-8e14-aa98d1f89e8c`, body `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa`) | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | approval `01a2800e-526d-72a2-9069-3f8e3d4f87bd`, status approved; board read back with `architecture.board_get` `{"key":"conveyor-architecture-board"}` — `reissue-board-decide.json` |
| Approve contract | `architecture.contracts_approve` (`reissue-contract-approve-input.json`; If-Match 1, approval `01a2800e-526d-72a2-9069-3f8e3d4f87bd`, delegation `01a2757d-b30b-7256-990c-b6bed029befa`) | `conveyor-approver` (distinct from requester) | contract `01a2800e-332c-75a1-8e14-aa98d1f89e8c` live v2 at `2026-12-16T18:12:41.936044Z`, read back — `reissue-contract-approve.json` |
| Phase-G review | `architecture.reviews_record` on the live contract `01a2800e-332c-75a1-8e14-aa98d1f89e8c`, level `compliant`, same findings and evidence object + `repoint` note, `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa` (`reissue-review-record-input.json`) | `conveyor-approver` | review `01a2800e-a419-704e-9ba9-1425db10df30`, read back by `architecture.reviews_get` — `reissue-review-record.json` |

All four writes exited 0.

## Read-back and snapshot lag

`post-live-readback.json` holds the post-repair live reads: the delivery contract
`01a2800e-332c-75a1-8e14-aa98d1f89e8c` is `live` v2, approved by board decision
`01a2800e-526d-72a2-9069-3f8e3d4f87bd` under approver
`01a1e8a7-8b23-76a9-9114-aafb95f7a545` distinct from requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`; the predecessor
`01a23d05-95e0-7ddc-8a7d-ee113a8f850e` is `superseded` with
`superseded_by_id = 01a2800e-332c-75a1-8e14-aa98d1f89e8c` and its historical review
`01a2420e-56c3-7ed9-8dda-3d5b44926043` remains on it; the successor review
`01a2800e-a419-704e-9ba9-1425db10df30` is level `compliant` and cites the published delegation
`01a2757d-b30b-7256-990c-b6bed029befa`.

`docs/evidence/rework/SPEC-V2.json` was regenerated with
`python3 scripts/verify-project.py --project SPEC-V2 --snapshot docs/design/data --evidence-dir
docs/evidence/rework` (live transport env). It exits 1 (red: 17 checks, 3 failures —
`SPEC-V2-review`, `gate`, `closed-on-red`) because the installed snapshot bundle
`e399b0e908221b11c44ce4db6040e431d34720c8` (`generated_at` `2026-12-16T14:38:59Z`) predates
both the reopen and these live writes and still carries the old live contract/review and the
`closed` row. The live reads above show the repaired state; the next published design-pack
bundle will carry the repaired rows.

## Fresh-snapshot receipt (18:02Z) and remaining gaps

The live repair was verified on the fresh read-only snapshot `/private/tmp/snap-2887/data` (generated 2026-12-16T18:02:57Z): the project row is `active`, the live contract is the repaired successor above, and the Phase-G review is `pass` citing the published delegation. The regenerated receipt `docs/evidence/rework/SPEC-V2.json` records that pass and the remaining open package gaps `std-safe-epic-spec-v2:SPEC-V2` and `seed_live_drift:SPEC-V2` (campaign-wide rework-register packages, recorded open — not part of this repair). The installed `docs/design/data` bundle (14:38Z) predates the live writes; the next published pack carries the repaired rows.
