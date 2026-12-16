# T0 Phase-G compliance review — delegation re-authoring repair (2026-12-16)

Unit #2888 (audit acceptance, batch D). The declared gate of T0 includes `T0-review`;
it failed on the 2026-12-16 snapshot because the live delivery contract's Phase-G compliance
review cited an unpublished delegation.

## Measured gap

Live reads (`reissue-live-project.json`, `reissue-live-contracts-before.json`,
`reissue-live-contract-before.json`, `reissue-live-review-before.json`):

- project `01a1d039-0d32-7734-98da-fb7f1e2386c7` is `active` at version
  17; `meta.reopen_decision_ref` is `01a2757d-d272-74c5-ba5e-0c063c799f5b`.
- live delivery contract `01a23d06-3046-70df-8be3-371709edc644` (version 2, requester
  `01a1cf1e-09dd-7580-99cc-de395f3e86cc`, title "Delivery contract — T0 Model and contracts (retrospective, U5a)") carried Phase-G
  review `01a2420e-5b15-799e-89c3-8112e16c127d` (level `compliant`), whose `evidence.delegation_ref` is `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`.
- `documents.get` (`reissue-delegation-superseded.json`) shows `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` is `status: active`,
  `publishable: false`, `published_at: null` — superseded and unpublished in the 2026-12
  re-authoring.
- The published re-authored replacement is decision `01a2757d-b30b-7256-990c-b6bed029befa`
  ("Standing delegation — retrospective MSP/TOGAF rework", `category: decision`, `status: active`,
  `publishable: true`, published `2026-12-14T17:04:04.458937Z`), whose
  `meta.reauthor_of.document_id` is `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` (`reissue-delegation.json`).
  The project's live `meta.reopen_decision_ref` is `01a2757d-d272-74c5-ba5e-0c063c799f5b` (the published standing-delegation extension that authorised the reopen action); the review's own cited delegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` is re-authored by `01a2757d-b30b-7256-990c-b6bed029befa` (`meta.reauthor_of.document_id`), so the review and its re-issued contract cite `01a2757d-b30b-7256-990c-b6bed029befa` as the matching published decision. Both are published, active, publishable decision outputs accepted by `assert_delegation_ref` (`01a2757d-b30b-7256-990c-b6bed029befa` is owned by the P0 project 01a1dcb8-d24b-76de-b901-56fd56e001bc).
- The live contract body's `delegation_ref` field previously named `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` while the live review cited `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; the review's cited ref controls the repair, so the body's `delegation_ref` was updated to `01a2757d-b30b-7256-990c-b6bed029befa`.

`python3 scripts/verify-project.py --project T0` failed `T0-review`: "the live contract's
review's delegation_ref is missing or unpublished, or its level is non-conformant/irrelevant
without an active waiver".

## Attempted in-place repair — refused by the store's one-review rule

`architecture.reviews_record` on the same live contract is refused **409** ("the compliance
review: this delivery contract already records its one level"; one review per
`(tenant, project, contract)`, `record_review_tx` uses `ON CONFLICT DO NOTHING`, and the registry
exposes no review-update action), as measured on the sibling repairs. It was not re-attempted
here; the review cannot be rewritten in place.

## Governed repair — delivery contract re-issued under the published delegation

Following S00/S02/S06c, the T0 delivery contract was re-issued under the published delegation
and the unchanged Phase-G verdict (`compliant`) recorded on the new live contract. Every write used
`scripts/programme-record.py` with `review-repair.md` as its existing `--evidence` and a
read-back. All four steps exited 0; no refusal occurred.

| Act | Action | Actor | Input / output | Result / read-back |
|---|---|---|---|---|
| Re-issue contract | `architecture.contracts_request` (supersedes `01a23d06-3046-70df-8be3-371709edc644`, body preserved + `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa` + `revision_note` + `enacting_actions: [architecture.reviews_record]`, title reissued) | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | `reissue-contract-request-input.json` / `reissue-contract-request.json` (exit 0) | contract `01a28012-3ef3-7d95-a663-588323e082ce` created draft v1; read back |
| Board decision | `architecture.board_decide` (`approved`, subject contract `01a28012-3ef3-7d95-a663-588323e082ce`, board `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa`) | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | `reissue-board-decide-input.json` / `reissue-board-decide.json` (exit 0) | approval `01a28012-4e83-77fe-846e-ab4b2a8c8fc4`, status approved; board read back with `{"key":"conveyor-architecture-board"}` |
| Approve contract | `architecture.contracts_approve` (`If-Match 1`, approval `01a28012-4e83-77fe-846e-ab4b2a8c8fc4`, delegation `01a2757d-b30b-7256-990c-b6bed029befa`) | `conveyor-approver` (distinct from requester) | `reissue-contract-approve-input.json` / `reissue-contract-approve.json` (exit 0) | contract `01a28012-3ef3-7d95-a663-588323e082ce` live v2; read back |
| Phase-G review | `architecture.reviews_record` on live contract `01a28012-3ef3-7d95-a663-588323e082ce`, level `compliant`, findings/evidence preserved + `repoint`, `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa` | `conveyor-approver` | `reissue-review-record-input.json` / `reissue-review-record.json` (exit 0) | review `01a28012-6ec9-7b35-afcf-2e0b177a0ae8`; read back by `architecture.reviews_get` |

The superseded contract `01a23d06-3046-70df-8be3-371709edc644` reads `superseded` with `superseded_by_id = 01a28012-3ef3-7d95-a663-588323e082ce`
(`reissue-verify-superseded.json`); its historical review `01a2420e-5b15-799e-89c3-8112e16c127d` remains on the superseded
row. The new live contract `01a28012-3ef3-7d95-a663-588323e082ce` reads `live` v2 approved by
`01a1e8a7-8b23-76a9-9114-aafb95f7a545` under approval `01a28012-4e83-77fe-846e-ab4b2a8c8fc4` and its review `01a28012-6ec9-7b35-afcf-2e0b177a0ae8` reads
level `compliant` citing the published delegation `01a2757d-b30b-7256-990c-b6bed029befa`; the list findings were preserved verbatim (only `evidence.repoint` records the re-issue)
(`reissue-verify-contract.json`, `reissue-verify-review.json`).

## Verification

A fresh read-only live snapshot was taken after the writes through the deployed
`conveyor-worker` pod binary (`conveyor snapshot --tenant nonagentic`, image digest
`sha256:548e51f5fa8e4137b3515e8980d9cd7f8aaf2239c9f58cf4f305cb8002f7d382`), manifest sha256
`ba7f04c53f57061287bce18c6af7eb28b7ee30a2f653654cac99d24a567aec81`, `git_sha` `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
`2026-12-16T18:02:57.221761+00:00`; its manifest is `reissue-snapshot-manifest.json`. It contains the
new contract and review above. Because this repair published no documents, the outputs index
beside the fresh data is the installed pack's `docs/design/docs/outputs.js`.

`CONVEYOR_SSH_KEY=$HOME/.ssh/strato-vps CONVEYOR_HOST=admin@100.81.177.99 python3
scripts/verify-project.py --project T0 --snapshot /tmp/batchd-snap/data --evidence-dir
docs/evidence/rework` wrote `docs/evidence/rework/T0.json`:
`T0: red — 16 checks, 3 failures, 0 warnings`
(output `reissue-verify-fresh-snapshot.txt`). `T0-contract` and `T0-review` both pass:

- PASS  T0-contract  contract 01a28012-3ef3-7d95-a663-588323e082ce approved by board decision 01a28012-4e83-77fe-846e-ab4b2a8c8fc4 about this contract; approver 01a1e8a7-8b23-76a9-9114-aafb95f7a545 distinct from requester 01a1cf1e-09dd-7580-99cc-de395f3e86cc
- PASS  T0-review  review 01a28012-6ec9-7b35-afcf-2e0b177a0ae8 (compliant) of the live contract cites the published delegation 01a2757d-b30b-7256-990c-b6bed029befa

Remaining failures on the fresh snapshot (3, outside this repair):

- FAIL  T0-artefact-standard  4 mandatory artefact package(s) open: std-safe-epic-t0:T0, std-pmp-closure-review-t0:T0, std-pmp-project-brief-t0:T0, std-togaf-architecture-artifact-t0:T0
- FAIL  T0-rework  2 unresolved P0/P1 package(s): std-safe-epic-t0:T0 (P1), seed_live_drift:T0 (P1)
- FAIL  gate  the gate check 'T0-artefact-standard' did not pass; the gate check 'T0-rework' did not pass

These are shared open standards packages (`std-*`, `seed_live_drift`) and/or the existing held-open product/status checks present on the live record; no register, claim, shared script or other project's file was touched.

The installed snapshot at `docs/design/data` (manifest sha256
`4f03ce5aed258868d6ccd34385daada77308081e77884ad6ad45d0d5ef5fe34b`, `generated_at` `2026-12-16T14:38:59.448137+00:00`) predates
these live writes and still carries the predecessor contract and review; it lags the live record.
Verification therefore used the fresh read-only snapshot above. The published design pack will
carry the repaired rows at its next publish.
