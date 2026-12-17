# S11 SAFe compliance document — publication evidence (2026-12-16, issue #2876)

A first draft `01a28056-4bd1-72fb-a2a7-1f20efe94639` composed by the admin CLI operator identity `FR Test` was unpublished and replaced: a test identity must not own a published output. The replacement document was composed, requested, approved by `conveyor-approver` under the published standing delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`, and published as actor `georgiedekker` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` through `scripts/programme-record.py` with read-back. The title, category `epic`, unit `S11` and body (the standard-required headings derived from the live record) are preserved from the draft.

| # | Act | Action | Actor | Result |
|---|---|---|---|---|
| 0 | Unpublish draft | `documents.publish` publish false on `01a28056-4bd1-72fb-a2a7-1f20efe94639` | admin operator | unpublished, read back |
| 1 | Compose draft | `documents.compose` category `epic`, unit `S11` | `georgiedekker` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` | document `01a2805e-0882-7686-80cb-6cfee3416f95` v1 |
| 2 | Request publish | `documents.request_publish` If-Match 1 | `georgiedekker` | publish_requested_at recorded |
| 3 | Publish gate request | `approvals.request` gate `documents.publish`, target `document/01a2805e-0882-7686-80cb-6cfee3416f95` | `georgiedekker` | approval `01a2805e-2637-73d1-8edd-6bc46f4f46c9` pending |
| 4 | Publish gate decision | `approvals.decide` approve, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (distinct from requester) | approval `01a2805e-2637-73d1-8edd-6bc46f4f46c9` approved |
| 5 | Publish | `documents.publish` If-Match 1 | `georgiedekker` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` | `active`, `publishable: true`, `published_at=2026-12-16T19:39:51.312087Z` |

Final document `01a2805e-0882-7686-80cb-6cfee3416f95` authored by `georgiedekker` (owner in the outputs provenance). Inputs and outputs are the sibling `2026-12-16-epic-*` files; the FR Test draft's files are under `fr-test-draft/`.
