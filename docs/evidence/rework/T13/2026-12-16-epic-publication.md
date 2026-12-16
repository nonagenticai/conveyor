# T13 SAFe epic — publication evidence (2026-12-16, issue #2893)

An active project owes a published SAFe `epic` artefact (SPEC_V2 §8.2). After the 2026-12-16
reopen to `active`, the fresh rework register carried the P1 package `std-safe-epic-t13:T13`
("SAFe artefact absent: epic"). The governed path composed the epic draft from the live T13
record, requested the `documents.publish` gate, decided it as `conveyor-approver` under the
published standing delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`, and published the document
as the admin operator. The body is `2026-12-16-epic-body.md`, with all nine epic-template
headings (Epic, Features, Enablers, WSJF, Dependencies, PI objectives, Demo evidence, Inspect &
adapt, Links).

| # | Act | Action | Actor | Result |
|---|---|---|---|---|
| 1 | Compose draft | `documents.compose` category `epic`, unit `T13` (`2026-12-16-epic-compose-input.json`) | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` (`FR Test`) | document `01a28004-fcfb-744b-88eb-d0afcc8662e1` v1, `publishable: false`, read back by `documents.get` — `2026-12-16-epic-compose.out` |
| 2 | Request publish | `documents.request_publish` If-Match 1 (`2026-12-16-epic-request-publish-input.json`) | `FR Test` | `publish_requested_at=2026-12-16T18:02:29.448760Z`, read back — `2026-12-16-epic-request-publish.out` |
| 3 | Publish gate request | `approvals.request` gate `documents.publish`, target `document/01a28004-fcfb-744b-88eb-d0afcc8662e1` (`2026-12-16-epic-publish-gate-request-input.json`) | `FR Test` | approval `01a28005-4377-763e-9e6a-4215610aeb92` pending, read back by `approvals.list` — `2026-12-16-epic-publish-gate-request.out` |
| 4 | Publish gate decision | `approvals.decide` approve, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` (`2026-12-16-epic-publish-gate-decide-input.json`) | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (distinct from requester) | approval approved, decision `rule` via the published delegation, read back by `approvals.list` — `2026-12-16-epic-publish-gate-decide.out` |
| 5 | Publish | `documents.publish` If-Match 1 (`2026-12-16-epic-publish-input.json`) | `FR Test` (admin operator) | `publishable: true`, `published_at=2026-12-16T18:02:57.221761Z`; page `docs/output-01a28004-fcfb-744b-88eb-d0afcc8662e1.html` carries the required headings, read back by `documents.get` — `2026-12-16-epic-publish.out` |

A fresh live snapshot taken after publication (read-only, `--git-sha
5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T18:02:57Z, 2,170 published
output pages) carries the epic document `01a28004-fcfb-744b-88eb-d0afcc8662e1` and its output
record with gate `01a28005-4377-763e-9e6a-4215610aeb92` and owner `FR Test`. The fresh register
carries no `std-safe-epic-t13:T13` package, and the manifest's pinned `status = "active"`
suppresses `seed_live_drift:T13` by decision without editing the frozen seed row.
