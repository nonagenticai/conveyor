# S08 Phase-G compliance review — delegation re-authoring repair (2026-12-16)

Unit #2870 (audit acceptance, batch B, P1). This repairs the live Phase-G compliance
review's delegation reference for `S08`.

## Measured gap

The live delivery contract `01a23cfc-8ef4-78b0-a063-6e56451c0703` (version 2, requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`) carried Phase-G review `01a2420e-2d71-7b28-8482-88493970de49` (level
`compliant`, reviewed 2026-12-04T17:15:54.922151Z). Its `evidence.delegation_ref`
named `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, the standing-delegation document superseded and unpublished in the
2026-12 re-authoring. `verify-project.py` `S08-review` failed because `check_review`
requires the cited delegation to be a published output. The contract body named
`01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.

## Published delegation verified live

The project's live governed reopen decision (`meta.reopen_decision_ref`, read fresh with
`projects.get`; `reissue-projects-get.json`) cites `01a2757d-d272-74c5-ba5e-0c063c799f5b`. Live `documents.get`
(`reissue-delegation.json`) confirms it is "Standing delegation extension — the U5 programme rework (2026-11-21)": category
`decision`, status `active`, publishable `True`,
published at `2026-12-14T17:04:11.630730Z`, owned by P0 project `01a1dcb8-d24b-76de-b901-56fd56e001bc`, and
its `meta.reauthor_of.document_id` is `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. Both re-authored standing delegations are
published, active P0 decisions: `01a2757d-b30b-7256-990c-b6bed029befa` re-authors
`01a1fb9f-ac2d-732d-b274-1079be3dd2b3` and `01a2757d-d272-74c5-ba5e-0c063c799f5b` re-authors
`01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; this project cites the one named in its live reopen
decision (`01a2757d-d272-74c5-ba5e-0c063c799f5b`).

## Governed repair — delivery contract re-issued under the published delegation

The store holds one review per `(tenant, project, contract)` and exposes no review-update
action, so `architecture.reviews_record` cannot rewrite a review in place (409, measured on the
same-contract attempt in S00 and, where attempted, recorded in this project's
`2026-12-16-review-delegation.md`). Following the S00 precedent, the delivery contract was
re-issued and the unchanged Phase-G verdict recorded on the new live contract. Every write used
`scripts/programme-record.py` with its evidence file and read-back.

| Act | Action | Actor | Input / output | Result / read-back |
|---|---|---|---|---|
| Re-issue contract | `architecture.contracts_request` (supersedes `01a23cfc-8ef4-78b0-a063-6e56451c0703`, body preserved with `delegation_ref` updated, `revision_note`, `enacting_actions: [architecture.reviews_record]`) | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | `reissue-contract-request-input.json` / `reissue-contract-request.json` | contract `01a27fff-5bf2-7ce6-b28e-536645aac19a` created draft v1; read back |
| Board decision | `architecture.board_decide` (approved, subject contract `01a27fff-5bf2-7ce6-b28e-536645aac19a`, board `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`) | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | `reissue-board-decide-input.json` / `reissue-board-decide.json` | approval `01a27fff-6add-7970-bfb1-63af758b261b`; board read back |
| Approve contract | `architecture.contracts_approve` (If-Match 1, approval `01a27fff-6add-7970-bfb1-63af758b261b`, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`) | `conveyor-approver` (distinct from requester) | `reissue-contract-approve-input.json` / `reissue-contract-approve.json` | contract `01a27fff-5bf2-7ce6-b28e-536645aac19a` live v2, read back |
| Phase-G review | `architecture.reviews_record` on live contract `01a27fff-5bf2-7ce6-b28e-536645aac19a`, level `compliant`, findings and evidence preserved + `repoint`, `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b` | `conveyor-approver` | `reissue-review-record-input.json` / `reissue-review-record.json` | review `01a27fff-96f0-75f1-bc50-cb6de547745e`, read back by `architecture.reviews_get` (`reissue-verify-review.json`) |

The superseded contract `01a23cfc-8ef4-78b0-a063-6e56451c0703` reads `superseded` with `superseded_by_id =
01a27fff-5bf2-7ce6-b28e-536645aac19a` (`reissue-verify-superseded.json`); its historical review `01a2420e-2d71-7b28-8482-88493970de49` remains
on the superseded row. The new live contract reads `live` v2 approved by
`01a1e8a7-8b23-76a9-9114-aafb95f7a545` under approval `01a27fff-6add-7970-bfb1-63af758b261b`; its review reads level
`compliant` citing the published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`
(`reissue-verify-contract.json`, `reissue-verify-review.json`).

## Verification

A fresh read-only live snapshot was taken after the writes through the deployed pod binary
(`conveyor-worker`, `conveyor snapshot ... --database-url "$DATABASE_URL"`); its manifest is
`reissue-snapshot-manifest.json` (git_sha `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, generated_at
`2026-12-16T17:09:45.863929+00:00`) and it contains the new contract and review above. The
installed snapshot (`docs/design/data`, generated_at 2026-12-16T14:38:59Z) predates the live
writes and still carries the old contract/review; the fresh data snapshot was used for the
receipt. Because this repair published no documents, the outputs index beside the fresh data is
the installed pack's `docs/outputs.js`.

`python3 scripts/verify-project.py --project S08 --snapshot <fresh data> --evidence-dir
docs/evidence/rework` wrote `docs/evidence/rework/S08.json` and reported: S08: red — 19 checks, 3 failures, 0 warnings

- `PASS  S08-contract  contract 01a27fff-5bf2-7ce6-b28e-536645aac19a approved by board decision 01a27fff-6add-7970-bfb1-63af758b261b about this contract; approver 01a1e8a7-8b23-76a9-9114-aafb95f7a545 distinct from requester 01a1cf1e-09dd-7580-99cc-de395f3e86cc`
- `PASS  S08-review  review 01a27fff-96f0-75f1-bc50-cb6de547745e (compliant) of the live contract cites the published delegation 01a2757d-d272-74c5-ba5e-0c063c799f5b`

Remaining failures on the fresh snapshot:
- FAIL  S08-artefact-standard  4 mandatory artefact package(s) open: std-safe-epic-s08:S08, std-pmp-closure-review-s08:S08, std-pmp-project-brief-s08:S08, std-togaf-architecture-artifact-s08:S08
- FAIL  S08-rework  2 unresolved P0/P1 package(s): std-safe-epic-s08:S08 (P1), seed_live_drift:S08 (P1)
- FAIL  gate  the gate check 'S08-artefact-standard' did not pass; the gate check 'S08-rework' did not pass

These are shared open standards packages (`std-*`, `seed_live_drift`) present on the live
record and outside this repair; no register, claim, shared script or other project's file was
touched. The verification output is `reissue-verify-fresh-snapshot.txt`.

