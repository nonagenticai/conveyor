# S04 Phase-G compliance review — delegation re-authoring repair (2026-12-16)

Unit #2862 batch A. The declared gate of S04 includes `S04-review`; it failed on the
2026-12-16 snapshot because the live delivery contract's Phase-G review cited an
unpublished delegation.

## Measured gap

The live delivery contract `01a23cf7-fc4b-7846-a361-2438759994b8` (version 2, requester
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`) carried Phase-G review `01a2420e-15f6-75d4-a200-d81cbefe8885` (level `compliant`, recorded
`2026-12-04T17:15:48.908659Z`). Its `evidence.delegation_ref` named `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, the decision
"Standing delegation — retrospective MSP/TOGAF rework" superseded and unpublished in the 2026-12 re-authoring
(`publishable=False`, `published_at=None`).
The published replacement is decision `01a2757d-b30b-7256-990c-b6bed029befa` ("Standing delegation — retrospective MSP/TOGAF rework", active, publishable,
published `2026-12-14T17:04:04.458937Z`) — the re-authored decision of the same title.

`python3 scripts/verify-project.py --project S04` failed `S04-review`: "the live contract's
review's delegation_ref is missing or unpublished, or its level is non-conformant/irrelevant
without an active waiver".

## Attempted in-place repair — refused by the store's one-review rule

`architecture.reviews_record` on the same live contract is refused 409 by the store's one-review
rule (one review per `(tenant, project, contract)`; `record_review_tx` uses `ON CONFLICT DO
NOTHING`), as measured in the S00 repair and the sibling units' `2026-12-16-review-delegation.md`
notes. It was not re-attempted here. The review cannot be rewritten in place.

## Governed repair — delivery contract re-issued under the published delegation

Following the S00 precedent, the S04 delivery contract is re-issued under the published
delegation and the unchanged Phase-G verdict is recorded on the new live contract. Every write
uses `scripts/programme-record.py` with an existing `--evidence` file and a read-back.

| Act | Action | Actor | Result / read-back |
|---|---|---|---|
| Re-issue contract | `architecture.contracts_request` (`reissue-contract-request-input.json`; supersedes `01a23cf7-fc4b-7846-a361-2438759994b8`, body preserved + `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa` + `revision_note` + `enacting_actions: [architecture.reviews_record]`) | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | contract `01a27ffe-d487-75b9-af5a-285e781ad0b0` created draft v1, read back — `reissue-contract-request.json` |
| Board decision | `architecture.board_decide` (`reissue-board-decide-input.json`; `approved`, subject contract `01a27ffe-d487-75b9-af5a-285e781ad0b0`, body `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa`) | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | approval `01a27ffe-e517-7f0c-8eea-5a0a9349cab0`, status approved; board read back — `reissue-board-decide.json` |
| Approve contract | `architecture.contracts_approve` (`reissue-contract-approve-input.json`; If-Match 1, approval `01a27ffe-e517-7f0c-8eea-5a0a9349cab0`, delegation `01a2757d-b30b-7256-990c-b6bed029befa`) | `conveyor-approver` (distinct from requester) | contract `01a27ffe-d487-75b9-af5a-285e781ad0b0` live v2, read back — `reissue-contract-approve.json` |
| Phase-G review | `architecture.reviews_record` on the live contract `01a27ffe-d487-75b9-af5a-285e781ad0b0`, level `compliant`, same findings and evidence object + `repoint` note, `delegation_ref` `01a2757d-b30b-7256-990c-b6bed029befa` (`reissue-review-record-input.json`) | `conveyor-approver` | review `01a27fff-0611-706b-95fd-738d492ceae4`, read back by `architecture.reviews_get` — `reissue-review-record.json` |

## Read-back

All four writes exited 0 through `scripts/programme-record.py` with this file as `--evidence`
and a read-back recorded in the matching `reissue-*.json`. Post-repair live reads are in
`post-live-readback.json`: the live delivery contract is `01a27ffe-d487-75b9-af5a-285e781ad0b0` (v2, approved by board
decision `01a27ffe-e517-7f0c-8eea-5a0a9349cab0`, approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` distinct from the
requester), the superseded contract `01a23cf7-fc4b-7846-a361-2438759994b8` remains as `superseded`, and its successor
review `01a27fff-0611-706b-95fd-738d492ceae4` cites the published delegation `01a2757d-b30b-7256-990c-b6bed029befa`.

The contract body cited `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the review evidence cited `01a1fb9f-...`, whose title-matched published replacement is `01a2757d-b30b-7256-990c-b6bed029befa`.

A fresh live read-only snapshot was taken after the writes with the deployed pod binary
(`CONVEYOR_GIT_SHA` / `--git-sha` `4c00efab90a74b82b7033bcf51c8eb0f53b849b0`, binary sha256
`be115af77b5a2d70a29152864ca311ddf20a653476f3fbf6c4c041254d77484a`) against the primary
(`generated_at` `2026-12-16T17:09:45.863929+00:00`, 2169 output pages). It shows the re-issued
contract live, the predecessor superseded, and the new review citing the published delegation.
`python3 scripts/verify-project.py --project S04 --snapshot /tmp/snap-2862/data
--evidence-dir docs/evidence/rework` then passed `S04-review` and refreshed
`docs/evidence/rework/S04.json` (19 checks, 0 failures, 0 warnings).
Remaining failures are outside this repair: none.

The installed snapshot at `docs/design/data` (bundle `e399b0e9...`, `generated_at`
2026-12-16T14:38:59Z) predates these live writes and still carries the predecessor contract and
review; verification therefore used the fresh read-only snapshot above. The published design
pack will carry the repaired rows at its next publish.
