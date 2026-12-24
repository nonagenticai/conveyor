# T20 closure-review reconciliation — live act pack (issue #3479, Phase 2)

Superseding `closure-review` output for project T20 (`01a249bc-6380-7de8-bf09-8367397aa880`),
reconciling the published 2026-12-21 closure review `01a29733-6fdb-7671-be32-ff6023267143` with
the discharged open items #3191, #3192 and #3193 (all three carrier issues closed 2026-12-21).

**Not executed by the reconciliation slice.** The acts below are prepared for the lead to execute
in Phase 2, each output/read-back written beside this file. `compose-input.json` carries the full
final body; `request-publish-input.json`, `gate-request-input.json` and `publish-input.json`
carry the placeholder `<compose-id>` and `gate-decide-input.json` the placeholder `<approval-id>`
for the ids the live acts return.

| # | Act | Action | Input | Actor | Result to record |
|---|---|---|---|---|---|
| 1 | Compose draft | `documents.compose` | `compose-input.json` | `georgiedekker` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` | document id (`<compose-id>`), version 1, `compose.out` |
| 2 | Request publish | `documents.request_publish` (If-Match 1) | `request-publish-input.json` | `georgiedekker` | `publish_requested_at`, `request-publish.out` |
| 3 | Publish gate request | `approvals.request` gate `documents.publish`, target `document/<compose-id>` | `gate-request-input.json` | `georgiedekker` | approval id (`<approval-id>`), `gate-request.out` |
| 4 | Gate decision | `approvals.decide` approve under the published standing delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` | `gate-decide-input.json` — invoked with the `conveyor-approver` user token over HTTP (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`, distinct from the requester) | `conveyor-approver` | approval approved (`decided_by_kind: rule`), `gate-decide.out`, `gate-readback.json` |
| 5 | Publish | `documents.publish` (If-Match 1) | `publish-input.json` | `georgiedekker` | `active`, `publishable: true`, `published_at`, `meta.gate` = approval id, `publish.out` |
| 6 | Read back | `documents.get` + `documents.list` | document id | operator read | id, category `closure-review`, unit `T20`, `published_at`, `publishable: true`, `meta.gate`, body equals `closure-review.md`, `documents-get.json` |

Notes for the executor:

- `documents.compose` refuses `publishable: true` with `409 publish_requires_gate`
  (`crates/actions/src/documents/actions.rs:628`): creation is never publication. The draft is
  composed unpublished (mirroring `../closure-review-act/compose-input.json`), and
  `documents.publish` (`publish-input.json`, `"publish": true`) sets `publishable: true` under
  the approved `documents.publish` decision. The expected final row is `publishable: true`.
- The approver acts under the published standing delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`;
  no owner or SRO approval is manufactured, and the live project row stays `active`.
- The published document's `## Open items` section is exactly `None.`; the discharged items and
  their evidence are recorded in `## Outcome vs acceptance` and `## Evidence` of `closure-review.md`.
- After the publish, record `documents-get.json` here and refresh the generated records in a
  separate step (not hand-edited by this slice): the design-pack snapshot/outputs index,
  `docs/evidence/claims.json`, `docs/evidence/closure-open-items.json`,
  `docs/evidence/rework/T20.json` and `docs/plans/PROGRAMME-PROGRESS.md`.


## Executed results (2026-12-23, issue #3479)

The six acts above were executed on the live record through `scripts/programme-record.py` (pod
operator transport) and the `conveyor-approver` user token over HTTP under the published standing
delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`:

- composed document id `01a2a33d-e184-71f1-915b-ec870b7b4c62` (version 1; the compose payload omitted `publishable`, which
  `documents.compose` refuses);
- publish gate approval `01a2a33e-096c-7f1a-a8be-b6c336093eaf` — approved (`decided_by_kind: rule`, approver
  `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`);
- published `2026-12-23T14:11:33.552964Z`; read-backs in `documents-get.json`, `gate-readback.json`, and the act
  outputs `compose.out`, `request-publish.out`, `gate-request.out`, `gate-decide.out`,
  `publish.out` beside this file.

The superseding closure-review page is now the latest published closure review for T20 in the
refreshed snapshot.
