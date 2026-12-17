# S03 Phase-G compliance review — delegation re-authoring repair (2026-12-16)

Unit #2862 batch A. The declared gate of S03 includes `S03-review`; it failed on the
2026-12-16 snapshot because the live delivery contract's Phase-G review cited an
unpublished delegation.

## Measured gap

The live delivery contract `01a23cf7-5fa4-7649-8306-211723d37c98` (version 2, requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`) carried Phase-G review `01a2420e-111a-75e6-8b3e-6ae8d90bb92b` (level `compliant`, recorded
`2026-12-04T17:15:47.542654Z`). Its `evidence.delegation_ref` named `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, the decision
"Standing delegation — retrospective MSP/TOGAF rework" superseded and unpublished in the 2026-12 re-authoring
(`publishable=False`, `published_at=None`).
The published replacement is decision `01a2757d-b30b-7256-990c-b6bed029befa` ("Standing delegation — retrospective MSP/TOGAF rework", active, publishable,
published `2026-12-14T17:04:04.458937Z`) — the re-authored decision of the same title.

`python3 scripts/verify-project.py --project S03` failed `S03-review`: "the live contract's
review's delegation_ref is missing or unpublished, or its level is non-conformant/irrelevant
without an active waiver".

## Attempted in-place repair — refused by the store's one-review rule

`architecture.reviews_record` on the existing live contract refuses 409 (one review per
`(tenant, project, contract)`; see the unit's `2026-12-16-review-delegation.md` and the store's
`record_review_tx` `ON CONFLICT DO NOTHING`). The review cannot be rewritten in place.

## Governed repair — delivery contract re-issued under the published delegation

Following the S00 precedent, the S03 delivery contract is re-issued under the published
delegation and the unchanged Phase-G verdict is recorded on the new live contract. Every write
uses `scripts/programme-record.py` with an existing `--evidence` file and a read-back.

| Act | Action | Actor | Result / read-back |
|---|---|---|---|
| Re-issue contract | `architecture.contracts_request` (`reissue-contract-request-input.json`; supersedes `01a23cf7-5fa4-7649-8306-211723d37c98`, body preserved + `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa` + `revision_note` + `enacting_actions: [architecture.reviews_record]`) | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | contract `01a27ffe-44d4-7922-ad95-70f6f276ac00` created draft v1, read back — `reissue-contract-request.json` |
| Board decision | `architecture.board_decide` (`reissue-board-decide-input.json`; `approved`, subject contract `01a27ffe-44d4-7922-ad95-70f6f276ac00`, body `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa`) | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | approval `01a27ffe-785e-77e7-b6ea-219ab6038e36`, status approved; board read back — `reissue-board-decide.json` |
| Approve contract | `architecture.contracts_approve` (`reissue-contract-approve-input.json`; If-Match 1, approval `01a27ffe-785e-77e7-b6ea-219ab6038e36`, delegation `01a2757d-b30b-7256-990c-b6bed029befa`) | `conveyor-approver` (distinct from requester) | contract `01a27ffe-44d4-7922-ad95-70f6f276ac00` live v2, read back — `reissue-contract-approve.json` |
| Phase-G review | `architecture.reviews_record` on the live contract `01a27ffe-44d4-7922-ad95-70f6f276ac00`, level `compliant`, same findings and evidence object + `repoint` note, `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa` (`reissue-review-record-input.json`) | `conveyor-approver` | review `01a27ffe-999c-7e31-8aba-1e812f2d55f2`, read back by `architecture.reviews_get` — `reissue-review-record.json` |

## Read-back

All four writes exited 0 through `scripts/programme-record.py` with this file as `--evidence`
and a read-back recorded in the matching `reissue-*.json`. Post-repair live reads are in
`post-live-readback.json`: the live delivery contract is `01a27ffe-44d4-7922-ad95-70f6f276ac00` (v2, approved by board
decision `01a27ffe-785e-77e7-b6ea-219ab6038e36`, approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` distinct from the
requester), the superseded contract `01a23cf7-5fa4-7649-8306-211723d37c98` remains as `superseded`, and its successor
review `01a27ffe-999c-7e31-8aba-1e812f2d55f2` cites the published delegation `01a2757d-b30b-7256-990c-b6bed029befa`.

The earlier note in `2026-12-16-review-delegation.md` named `01a2757d-d272-74c5-ba5e-0c063c799f5b` as the replacement; live title-match shows that decision is the replacement of `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` (the extension, cited in the contract body), while the review evidence cited `01a1fb9f-...`, whose title-matched published replacement is `01a2757d-b30b-7256-990c-b6bed029befa`.

A fresh live read-only snapshot was taken after the writes with the deployed pod binary
(`CONVEYOR_GIT_SHA` / `--git-sha` `4c00efab90a74b82b7033bcf51c8eb0f53b849b0`, binary sha256
`be115af77b5a2d70a29152864ca311ddf20a653476f3fbf6c4c041254d77484a`) against the primary
(`generated_at` `2026-12-16T17:09:45.863929+00:00`, 2169 output pages). It shows the re-issued
contract live, the predecessor superseded, and the new review citing the published delegation.
`python3 scripts/verify-project.py --project S03 --snapshot /tmp/snap-2862/data
--evidence-dir docs/evidence/rework` then passed `S03-review` and refreshed
`docs/evidence/rework/S03.json` (19 checks, 3 failures, 0 warnings).
Remaining failures are outside this repair: S03-artefact-standard (std-safe-epic-s03:S03 and five TOGAF architecture-artifact-instance packages) and S03-rework (std-safe-epic-s03:S03, seed_live_drift:S03).

The installed snapshot at `docs/design/data` (bundle `e399b0e9...`, `generated_at`
2026-12-16T14:38:59Z) predates these live writes and still carries the predecessor contract and
review; verification therefore used the fresh read-only snapshot above. The published design
pack will carry the repaired rows at its next publish.
