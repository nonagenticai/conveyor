# S15 Phase-G compliance review — delegation re-authoring repair (2026-12-16)

Unit #2880 (audit acceptance, batch C, P1). This repairs the live Phase-G compliance review's delegation reference for `S15`.

## Measured gap

The live delivery contract `01a23d01-5a7d-7d80-bba0-3cccb31968bc` (version 2, requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc`) carried Phase-G review `01a23fc5-d252-7e89-8361-6601d7248db4` (level `consistent`, reviewed `2026-12-04T06:37:38.745561Z`). Its `evidence.delegation_ref` named `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`, the standing-delegation document superseded and unpublished in the 2026-12 re-authoring (`publishable=false`, `published_at=null`). `verify-project.py` `S15-review` failed because `check_review` requires the cited delegation to be a published output. The contract body named `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.

## Published delegation verified live

Live `documents.get` (`published-delegation.json`) confirms `01a2021d-cca2-757c-bfc2-21bd4e4b6d85` is "Owner decision - the assistant provides the conveyor build's approvals (2026-11-22)" (category `decision`, status `active`, publishable `False`, published_at `None`). Its published replacement is `01a2757e-5905-778d-bf46-25155d50a106` ("Owner decision - the assistant provides the conveyor build's approvals (2026-11-22)", category `decision`, status `active`, publishable `True`, published `2026-12-14T17:04:44.057570Z`, owned by project `01a1d039-0d39-79ce-84b6-1173b94bc67f`), whose `meta.reauthor_of.document_id` is `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`. Live `projects.get` (`reissue-projects-get.json`) shows the project's `meta.reopen_decision_ref` is `01a2757d-d272-74c5-ba5e-0c063c799f5b` (the live `meta.reopen_decision_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b` is the published re-authoring of `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.) The repair cites `01a2757e-5905-778d-bf46-25155d50a106`, the published re-authored replacement of the review's cited ref, following the corrected mapping from the batch A/B repairs.

## Attempted in-place repair — refused by the store's one-review rule

`architecture.reviews_record` on the same live contract is refused 409 by the store's one-review rule (one review per `(tenant, project, contract)`; `record_review_tx` uses `ON CONFLICT DO NOTHING`), as measured in the S00 repair and the sibling units' `2026-12-16-review-delegation.md` notes. It was not re-attempted here. The review cannot be rewritten in place.

## Governed repair — delivery contract re-issued under the published delegation

Following the S00/S02/S06c precedent, the delivery contract was re-issued under the published delegation and the unchanged Phase-G verdict was recorded on the new live contract. Every write used `scripts/programme-record.py` with an existing `--evidence` file and a read-back.

| Act | Action | Actor | Input / output | Result / read-back |
|---|---|---|---|---|
| Re-issue contract | `architecture.contracts_request` (supersedes `01a23d01-5a7d-7d80-bba0-3cccb31968bc`, body preserved + `delegation_ref` `01a2757e-5905-778d-bf46-25155d50a106` + `revision_note` + `enacting_actions: [architecture.reviews_record]`) | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | `reissue-contract-request-input.json` / `reissue-contract-request.json` | contract `01a28011-388b-7aa9-9b60-7d4f67c94e35` created draft v1, read back |
| Board decision | `architecture.board_decide` (approved, subject contract `01a28011-388b-7aa9-9b60-7d4f67c94e35`, body `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, `delegation_ref` `01a2757e-5905-778d-bf46-25155d50a106`) | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | `reissue-board-decide-input.json` / `reissue-board-decide.json` | approval `01a28011-49c1-77ae-9cb3-f0f28118c724`, status approved; board read back with `{"key":"conveyor-architecture-board"}` (`reissue-board-decide-readback.json`) |
| Approve contract | `architecture.contracts_approve` (If-Match 1, approval `01a28011-49c1-77ae-9cb3-f0f28118c724`, delegation `01a2757e-5905-778d-bf46-25155d50a106`) | `conveyor-approver` (distinct from requester) | `reissue-contract-approve-input.json` / `reissue-contract-approve.json` | contract `01a28011-388b-7aa9-9b60-7d4f67c94e35` live v2, read back |
| Phase-G review | `architecture.reviews_record` on live contract `01a28011-388b-7aa9-9b60-7d4f67c94e35`, level `consistent`, same findings and evidence object + `repoint`, `delegation_ref` `01a2757e-5905-778d-bf46-25155d50a106` | `conveyor-approver` | `reissue-review-record-input.json` / `reissue-review-record.json` | review `01a28011-738c-7acf-a5e1-29e4c3342c8f`, read back by `architecture.reviews_get` (`reissue-verify-review.json`) |

All four writes exited 0. The superseded contract `01a23d01-5a7d-7d80-bba0-3cccb31968bc` reads `superseded` with `superseded_by_id = 01a28011-388b-7aa9-9b60-7d4f67c94e35` (`reissue-verify-superseded.json`); its historical review `01a23fc5-d252-7e89-8361-6601d7248db4` remains on the superseded row. The new live contract reads `live` v2 approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` under approval `01a28011-49c1-77ae-9cb3-f0f28118c724` (`reissue-verify-contract.json`); its review reads level `consistent` citing the published delegation `01a2757e-5905-778d-bf46-25155d50a106` (`reissue-verify-review.json`).

## Verification

A fresh read-only live snapshot was taken after the writes through the deployed worker pod binary (`conveyor snapshot --tenant nonagentic --database-url "$DATABASE_URL"`, read-only; `git_sha` `579427eac60a7eb868461076feea5de905400071`, `generated_at` `2026-12-16T18:02:57.221761+00:00`; 19 data files and the outputs index). `python3 scripts/verify-project.py --project S15 --snapshot /tmp/batch-c-snap/data --evidence-dir docs/evidence/rework` (with the live `CONVEYOR_SSH_KEY`/`CONVEYOR_HOST` env for the command checks) wrote `docs/evidence/rework/S15.json` and reported:

- `S15: red — 17 checks, 3 failures, 0 warnings`
  - `PASS  S15-contract  contract 01a28011-388b-7aa9-9b60-7d4f67c94e35 approved by board decision 01a28011-49c1-77ae-9cb3-f0f28118c724 about this contract; approver 01a1e8a7-8b23-76a9-9114-aafb95f7a545 distinct from requester 01a1cf1e-09dd-7580-99cc-de395f3e86cc`
  - `PASS  S15-review  review 01a28011-738c-7acf-a5e1-29e4c3342c8f (consistent) of the live contract cites the published delegation 01a2757e-5905-778d-bf46-25155d50a106`
  - `FAIL  S15-artefact-standard  4 mandatory artefact package(s) open: std-safe-epic-s15:S15, std-pmp-closure-review-s15:S15, std-pmp-project-brief-s15:S15, std-togaf-architecture-artifact-s15:S15`
  - `FAIL  S15-rework  1 unresolved P0/P1 package(s): std-safe-epic-s15:S15 (P1)`
  - `FAIL  gate  the gate check 'S15-artefact-standard' did not pass; the gate check 'S15-rework' did not pass`

The remaining failures are shared open standards/rework packages (`std-*`, `seed_live_drift`) present on the live record and outside this repair; no register, claim, shared script or other project's file was touched. The full verification output is `reissue-verify-fresh-snapshot.txt`.

The installed snapshot at `docs/design/data` (bundle `e399b0e9...`, `generated_at` `2026-12-16T14:38:59Z`) predates these live writes and still carries the predecessor contract and review; verification therefore used the fresh read-only live snapshot above. The published design pack will carry the repaired rows at its next publish.
