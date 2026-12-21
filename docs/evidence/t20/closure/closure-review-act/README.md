# T20 closure-review output T20-A17 — live publication acts (issue #3142, T20P2.2)

Output `closure-review` for project T20 (`01a249bc-6380-7de8-bf09-8367397aa880`), composed,
gated and published through the sanctioned live actions; each act has its input and output beside
this file.

| # | Act | Action | Actor | Result |
|---|---|---|---|---|
| 1 | Compose draft | `documents.compose` (`compose-input.json`) | `georgiedekker` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` | document `01a29733-6fdb-7671-be32-ff6023267143` v1 (`compose.out`) |
| 2 | Write final body | `documents.update` If-Match 1 (`update-input.json`) | `georgiedekker` | `01a29733-6fdb-7671-be32-ff6023267143` v2; content hash matches `docs/plans/T20/closure-review.md` (`update.out`) |
| 3 | Request publish | `documents.request_publish` If-Match 2 (`request-publish-input.json`) | `georgiedekker` | `publish_requested_at` `2026-12-21T06:04:57.075529Z` (`request-publish.out`) |
| 4 | Publish gate | `approvals.request` gate `documents.publish`, target `document/01a29733-6fdb-7671-be32-ff6023267143` (`gate-request-input.json`) | `georgiedekker` | approval `01a29734-2379-772b-a0f7-9d6adb15e223` pending (`gate-request.out`) |
| 5 | Gate decision | `approvals.decide` approve, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` (`gate-decide-input.json`) via the `conveyor-approver` user token over HTTP | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (distinct from requester) | `01a29734-2379-772b-a0f7-9d6adb15e223` approved, `decided_by_kind: rule` (`gate-decide.out`, `gate-readback.json`) |
| 6 | Publish | `documents.publish` If-Match 2 (`publish-input.json`) | `georgiedekker` | `active`, `publishable: true`, `published_at` `2026-12-21T06:05:24.591049Z`, `meta.gate` `01a29734-2379-772b-a0f7-9d6adb15e223` (`publish.out`) |
| 7 | Read back | `documents.get` (`documents-get.json`) and `documents.list` (`../documents-list.json`) | operator read | id `01a29733-6fdb-7671-be32-ff6023267143`, category `closure-review`, unit `T20`, published |

The live document body is the `docs/plans/T20/closure-review.md` body; its read-back `documents-get.json`
holds the stored body, gate id and publication fields.
