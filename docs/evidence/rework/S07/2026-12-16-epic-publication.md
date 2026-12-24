# S07 SAFe compliance document — publication evidence (2026-12-16, issue #2872)

A first draft `01a28055-fe82-707f-91c4-19cc69a5c630` composed by the admin CLI operator identity `FR Test` was unpublished and replaced: a test identity must not own a published output. The replacement document was composed, requested, approved by `conveyor-approver` under the published standing delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`, and published as actor `georgiedekker` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` through `scripts/programme-record.py` with read-back. The title, category `epic`, unit `S07` and body (the standard-required headings derived from the live record) are preserved from the draft.

| # | Act | Action | Actor | Result |
|---|---|---|---|---|
| 0 | Unpublish draft | `documents.publish` publish false on `01a28055-fe82-707f-91c4-19cc69a5c630` | admin operator | unpublished, read back |
| 1 | Compose draft | `documents.compose` category `epic`, unit `S07` | `georgiedekker` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` | document `01a2805d-a156-7537-a50b-f697406c75e0` v1 |
| 2 | Request publish | `documents.request_publish` If-Match 1 | `georgiedekker` | publish_requested_at recorded |
| 3 | Publish gate request | `approvals.request` gate `documents.publish`, target `document/01a2805d-a156-7537-a50b-f697406c75e0` | `georgiedekker` | approval `01a2805d-bea3-7a71-a95d-606f5560a0fa` pending |
| 4 | Publish gate decision | `approvals.decide` approve, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (distinct from requester) | approval `01a2805d-bea3-7a71-a95d-606f5560a0fa` approved |
| 5 | Publish | `documents.publish` If-Match 1 | `georgiedekker` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` | `active`, `publishable: true`, `published_at=2026-12-16T19:39:25.448097Z` |

Final document `01a2805d-a156-7537-a50b-f697406c75e0` authored by `georgiedekker` (owner in the outputs provenance). Inputs and outputs are the sibling `2026-12-16-epic-*` files; the FR Test draft's files are under `fr-test-draft/`.
