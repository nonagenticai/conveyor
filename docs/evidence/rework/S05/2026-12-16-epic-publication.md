# S05 SAFe compliance document — publication evidence (2026-12-16, issue #2867)

A first draft `01a28055-af8d-70e9-a74e-6ef70347cb57` composed by the admin CLI operator identity `FR Test` was unpublished and replaced: a test identity must not own a published output. The replacement document was composed, requested, approved by `conveyor-approver` under the published standing delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`, and published as actor `georgiedekker` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` through `scripts/programme-record.py` with read-back. The title, category `epic`, unit `S05` and body (the standard-required headings derived from the live record) are preserved from the draft.

| # | Act | Action | Actor | Result |
|---|---|---|---|---|
| 0 | Unpublish draft | `documents.publish` publish false on `01a28055-af8d-70e9-a74e-6ef70347cb57` | admin operator | unpublished, read back |
| 1 | Compose draft | `documents.compose` category `epic`, unit `S05` | `georgiedekker` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` | document `01a2805c-caac-71c1-aecd-fb392fe1c02e` v1 |
| 2 | Request publish | `documents.request_publish` If-Match 1 | `georgiedekker` | publish_requested_at recorded |
| 3 | Publish gate request | `approvals.request` gate `documents.publish`, target `document/01a2805c-caac-71c1-aecd-fb392fe1c02e` | `georgiedekker` | approval `01a2805c-e75a-796d-b986-08e32e494585` pending |
| 4 | Publish gate decision | `approvals.decide` approve, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (distinct from requester) | approval `01a2805c-e75a-796d-b986-08e32e494585` approved |
| 5 | Publish | `documents.publish` If-Match 1 | `georgiedekker` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` | `active`, `publishable: true`, `published_at=2026-12-16T19:38:30.392596Z` |

Final document `01a2805c-caac-71c1-aecd-fb392fe1c02e` authored by `georgiedekker` (owner in the outputs provenance). Inputs and outputs are the sibling `2026-12-16-epic-*` files; the FR Test draft's files are under `fr-test-draft/`.
