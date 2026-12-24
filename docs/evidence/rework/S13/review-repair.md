# S13 Phase-G compliance review — delegation re-authoring repair (2026-12-16)

Unit #2878 (audit acceptance, batch C, P1). This repairs the live Phase-G compliance review's delegation reference for `S13`.

## Measured gap

The live delivery contract `01a23cff-9b47-7943-96d3-81d5f0019b16` (version 2, requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc`) carried Phase-G review `01a2420e-43c0-79a7-84c7-1011d81036cf` (level `compliant`, reviewed `2026-12-04T17:16:00.651972Z`). Its `evidence.delegation_ref` named `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, the standing-delegation document superseded and unpublished in the 2026-12 re-authoring (`publishable=false`, `published_at=null`). `verify-project.py` `S13-review` failed because `check_review` requires the cited delegation to be a published output. The contract body named `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.

## Published delegation verified live

Live `documents.get` (`published-delegation.json`) confirms `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` is "Standing delegation — retrospective MSP/TOGAF rework" (category `decision`, status `active`, publishable `False`, published_at `None`). Its published replacement is `01a2757d-b30b-7256-990c-b6bed029befa` ("Standing delegation — retrospective MSP/TOGAF rework", category `decision`, status `active`, publishable `True`, published `2026-12-14T17:04:04.458937Z`, owned by project `01a1dcb8-d24b-76de-b901-56fd56e001bc`), whose `meta.reauthor_of.document_id` is `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`. Live `projects.get` (`reissue-projects-get.json`) shows the project's `meta.reopen_decision_ref` is `01a2757d-d272-74c5-ba5e-0c063c799f5b` (the live `meta.reopen_decision_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b` is the published re-authoring of `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.) The repair cites `01a2757d-b30b-7256-990c-b6bed029befa`, the published re-authored replacement of the review's cited ref, following the corrected mapping from the batch A/B repairs.

## Attempted in-place repair — refused by the store's one-review rule

`architecture.reviews_record` on the same live contract is refused 409 by the store's one-review rule (one review per `(tenant, project, contract)`; `record_review_tx` uses `ON CONFLICT DO NOTHING`), as measured in the S00 repair and the sibling units' `2026-12-16-review-delegation.md` notes. It was not re-attempted here. The review cannot be rewritten in place.

## Governed repair — delivery contract re-issued under the published delegation

Following the S00/S02/S06c precedent, the delivery contract was re-issued under the published delegation and the unchanged Phase-G verdict was recorded on the new live contract. Every write used `scripts/programme-record.py` with an existing `--evidence` file and a read-back.

| Act | Action | Actor | Input / output | Result / read-back |
|---|---|---|---|---|
| Re-issue contract | `architecture.contracts_request` (supersedes `01a23cff-9b47-7943-96d3-81d5f0019b16`, body preserved + `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa` + `revision_note` + `enacting_actions: [architecture.reviews_record]`) | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | `reissue-contract-request-input.json` / `reissue-contract-request.json` | contract `01a28010-a2e0-7d39-8106-d5ec20d5ca7e` created draft v1, read back |
| Board decision | `architecture.board_decide` (approved, subject contract `01a28010-a2e0-7d39-8106-d5ec20d5ca7e`, body `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa`) | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | `reissue-board-decide-input.json` / `reissue-board-decide.json` | approval `01a28010-b53d-7822-a373-9c6eb49a133e`, status approved; board read back with `{"key":"conveyor-architecture-board"}` (`reissue-board-decide-readback.json`) |
| Approve contract | `architecture.contracts_approve` (If-Match 1, approval `01a28010-b53d-7822-a373-9c6eb49a133e`, delegation `01a2757d-b30b-7256-990c-b6bed029befa`) | `conveyor-approver` (distinct from requester) | `reissue-contract-approve-input.json` / `reissue-contract-approve.json` | contract `01a28010-a2e0-7d39-8106-d5ec20d5ca7e` live v2, read back |
| Phase-G review | `architecture.reviews_record` on live contract `01a28010-a2e0-7d39-8106-d5ec20d5ca7e`, level `compliant`, same findings and evidence object + `repoint`, `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa` | `conveyor-approver` | `reissue-review-record-input.json` / `reissue-review-record.json` | review `01a28010-de4f-7b72-b805-cf93cbca2e43`, read back by `architecture.reviews_get` (`reissue-verify-review.json`) |

All four writes exited 0. The superseded contract `01a23cff-9b47-7943-96d3-81d5f0019b16` reads `superseded` with `superseded_by_id = 01a28010-a2e0-7d39-8106-d5ec20d5ca7e` (`reissue-verify-superseded.json`); its historical review `01a2420e-43c0-79a7-84c7-1011d81036cf` remains on the superseded row. The new live contract reads `live` v2 approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` under approval `01a28010-b53d-7822-a373-9c6eb49a133e` (`reissue-verify-contract.json`); its review reads level `compliant` citing the published delegation `01a2757d-b30b-7256-990c-b6bed029befa` (`reissue-verify-review.json`).

## Verification

A fresh read-only live snapshot was taken after the writes through the deployed worker pod binary (`conveyor snapshot --tenant nonagentic --database-url "$DATABASE_URL"`, read-only; `git_sha` `579427eac60a7eb868461076feea5de905400071`, `generated_at` `2026-12-16T18:02:57.221761+00:00`; 19 data files and the outputs index). `python3 scripts/verify-project.py --project S13 --snapshot /tmp/batch-c-snap/data --evidence-dir docs/evidence/rework` (with the live `CONVEYOR_SSH_KEY`/`CONVEYOR_HOST` env for the command checks) wrote `docs/evidence/rework/S13.json` and reported:

- `S13: red — 19 checks, 3 failures, 0 warnings`
  - `PASS  S13-contract  contract 01a28010-a2e0-7d39-8106-d5ec20d5ca7e approved by board decision 01a28010-b53d-7822-a373-9c6eb49a133e about this contract; approver 01a1e8a7-8b23-76a9-9114-aafb95f7a545 distinct from requester 01a1cf1e-09dd-7580-99cc-de395f3e86cc`
  - `PASS  S13-review  review 01a28010-de4f-7b72-b805-cf93cbca2e43 (compliant) of the live contract cites the published delegation 01a2757d-b30b-7256-990c-b6bed029befa`
  - `FAIL  S13-artefact-standard  4 mandatory artefact package(s) open: std-safe-epic-s13:S13, std-pmp-closure-review-s13:S13, std-pmp-project-brief-s13:S13, std-togaf-architecture-artifact-s13:S13`
  - `FAIL  S13-rework  2 unresolved P0/P1 package(s): std-safe-epic-s13:S13 (P1), seed_live_drift:S13 (P1)`
  - `FAIL  gate  the gate check 'S13-artefact-standard' did not pass; the gate check 'S13-rework' did not pass`

The remaining failures are shared open standards/rework packages (`std-*`, `seed_live_drift`) present on the live record and outside this repair; no register, claim, shared script or other project's file was touched. The full verification output is `reissue-verify-fresh-snapshot.txt`.

The installed snapshot at `docs/design/data` (bundle `e399b0e9...`, `generated_at` `2026-12-16T14:38:59Z`) predates these live writes and still carries the predecessor contract and review; verification therefore used the fresh read-only live snapshot above. The published design pack will carry the repaired rows at its next publish.
