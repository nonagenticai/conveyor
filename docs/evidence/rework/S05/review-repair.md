# S05 Phase-G compliance review — delegation re-authoring repair (2026-12-16)

Unit #2862 batch A. The declared gate of S05 includes `S05-review`; it failed on the
2026-12-16 snapshot because the live delivery contract's Phase-G review cited an
unpublished delegation.

## Measured gap

The live delivery contract `01a23cf8-9f48-7e30-8852-b2f95201aa8c` (version 2, requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`) carried Phase-G review `01a23fc3-9e7d-7b72-bf0f-b06da6857c86` (level `compliant`, recorded
`2026-12-04T06:35:14.117108Z`). Its `evidence.delegation_ref` named `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`, the decision
"Owner decision - the assistant provides the conveyor build's approvals (2026-11-22)" superseded and unpublished in the 2026-12 re-authoring
(`publishable=False`, `published_at=None`).
The published replacement is decision `01a2757e-5905-778d-bf46-25155d50a106` ("Owner decision - the assistant provides the conveyor build's approvals (2026-11-22)", active, publishable,
published `2026-12-14T17:04:44.057570Z`) — the re-authored decision of the same title.

`python3 scripts/verify-project.py --project S05` failed `S05-review`: "the live contract's
review's delegation_ref is missing or unpublished, or its level is non-conformant/irrelevant
without an active waiver".

## Attempted in-place repair — refused by the store's one-review rule

`architecture.reviews_record` on the existing live contract refuses 409 (one review per
`(tenant, project, contract)`; see the unit's `2026-12-16-review-delegation.md` and the store's
`record_review_tx` `ON CONFLICT DO NOTHING`). The review cannot be rewritten in place.

## Governed repair — delivery contract re-issued under the published delegation

Following the S00 precedent, the S05 delivery contract is re-issued under the published
delegation and the unchanged Phase-G verdict is recorded on the new live contract. Every write
uses `scripts/programme-record.py` with an existing `--evidence` file and a read-back.

| Act | Action | Actor | Result / read-back |
|---|---|---|---|
| Re-issue contract | `architecture.contracts_request` (`reissue-contract-request-input.json`; supersedes `01a23cf8-9f48-7e30-8852-b2f95201aa8c`, body preserved + `delegation_ref` `01a2757e-5905-778d-bf46-25155d50a106` + `revision_note` + `enacting_actions: [architecture.reviews_record]`) | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | contract `01a27fff-1bdc-75c5-8865-c71046326a21` created draft v1, read back — `reissue-contract-request.json` |
| Board decision | `architecture.board_decide` (`reissue-board-decide-input.json`; `approved`, subject contract `01a27fff-1bdc-75c5-8865-c71046326a21`, body `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, `delegation_ref` `01a2757e-5905-778d-bf46-25155d50a106`) | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | approval `01a27fff-2b65-7925-b525-9a3f54d7e9d0`, status approved; board read back — `reissue-board-decide.json` |
| Approve contract | `architecture.contracts_approve` (`reissue-contract-approve-input.json`; If-Match 1, approval `01a27fff-2b65-7925-b525-9a3f54d7e9d0`, delegation `01a2757e-5905-778d-bf46-25155d50a106`) | `conveyor-approver` (distinct from requester) | contract `01a27fff-1bdc-75c5-8865-c71046326a21` live v2, read back — `reissue-contract-approve.json` |
| Phase-G review | `architecture.reviews_record` on the live contract `01a27fff-1bdc-75c5-8865-c71046326a21`, level `compliant`, same findings and evidence object + `repoint` note, `delegation_ref` `01a2757e-5905-778d-bf46-25155d50a106` (`reissue-review-record-input.json`) | `conveyor-approver` | review `01a27fff-4a7e-7bb1-be36-1a961406dfa3`, read back by `architecture.reviews_get` — `reissue-review-record.json` |

## Read-back

All four writes exited 0 through `scripts/programme-record.py` with this file as `--evidence`
and a read-back recorded in the matching `reissue-*.json`. Post-repair live reads are in
`post-live-readback.json`: the live delivery contract is `01a27fff-1bdc-75c5-8865-c71046326a21` (v2, approved by board
decision `01a27fff-2b65-7925-b525-9a3f54d7e9d0`, approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` distinct from the
requester), the superseded contract `01a23cf8-9f48-7e30-8852-b2f95201aa8c` remains as `superseded`, and its successor
review `01a27fff-4a7e-7bb1-be36-1a961406dfa3` cites the published delegation `01a2757e-5905-778d-bf46-25155d50a106`.

The earlier note in `2026-12-16-review-delegation.md` named `01a2757d-d272-74c5-ba5e-0c063c799f5b` as the replacement; live title-match shows that decision is the replacement of `01a1ff1f-...` (the extension), while the review evidence cited `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`, whose title-matched published replacement is `01a2757e-5905-778d-bf46-25155d50a106` ("Owner decision - the assistant provides the conveyor build's approvals (2026-11-22)").

A fresh live read-only snapshot was taken after the writes with the deployed pod binary
(`CONVEYOR_GIT_SHA` / `--git-sha` `4c00efab90a74b82b7033bcf51c8eb0f53b849b0`, binary sha256
`be115af77b5a2d70a29152864ca311ddf20a653476f3fbf6c4c041254d77484a`) against the primary
(`generated_at` `2026-12-16T17:09:45.863929+00:00`, 2169 output pages). It shows the re-issued
contract live, the predecessor superseded, and the new review citing the published delegation.
`python3 scripts/verify-project.py --project S05 --snapshot /tmp/snap-2862/data
--evidence-dir docs/evidence/rework` then passed `S05-review` and refreshed
`docs/evidence/rework/S05.json` (17 checks, 3 failures, 0 warnings).
Remaining failures are outside this repair: S05-artefact-standard (std-safe-epic-s05:S05) and S05-rework (std-safe-epic-s05:S05).

The installed snapshot at `docs/design/data` (bundle `e399b0e9...`, `generated_at`
2026-12-16T14:38:59Z) predates these live writes and still carries the predecessor contract and
review; verification therefore used the fresh read-only snapshot above. The published design
pack will carry the repaired rows at its next publish.
