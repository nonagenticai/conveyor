# Tranche 17 activation — live act journal (conveyor#3184)

Recorded live on 2026-12-21 UTC through the deployed pod (`scripts/programme-record.py`, ssh to the
strato control plane, `conveyor admin action invoke --tenant nonagentic`). The two gate decisions
were made by the designated approver `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`)
over the human-actor HTTP route (user token minted at run time from `conveyor-secrets`, never
recorded); the requester was the service actor `01a1cf1e-09dd-7580-99cc-de395f3e86cc` — distinct
from the approver. No credential is recorded here.

Owner decision 2026-12-21: authorise tranche 17 — Architecture buildout through the governed
`tranches.review` continue path on tranche 16, then activate the five ARCH projects.

| Step | Action | Target / id | Result | Evidence |
|---|---|---|---|---|
| 1 | `documents.compose` | P0 `01a1dcb8-d24b-76de-b901-56fd56e001bc`, category `tranche-review`, unit `tranche-16` | draft document `01a29a56-7c1e-765f-a5d1-26d1741f3d59` (version 1, unpublished) | `01-compose-tranche16-review-input.json`, `02-documents-compose.json`, `tranche-16-review.md` |
| 2 | `approvals.request` | gate `documents.publish`, target `document/01a29a56-7c1e-765f-a5d1-26d1741f3d59` | approval `01a29a56-a56e-7033-88ea-9ceb77bd9136` opened by the service actor | `03-approval-request-publish-input.json`, `04-approval-request-publish.json` |
| 3 | `approvals.decide` (HTTP, human-actor route) | approval `01a29a56-a56e-7033-88ea-9ceb77bd9136` | approved by `conveyor-approver`, HTTP 200 | `05-approval-decide-publish.json` |
| 4 | `documents.publish` | `document/01a29a56-7c1e-765f-a5d1-26d1741f3d59`, If-Match 1 | published `2026-12-21T20:41:58.858628Z`, active, publishable true | `06-documents-publish-input.json`, `07-documents-publish.json` |
| 5 | `approvals.request` | gate `tranches.review`, action `tranches.review`, target `tranche/01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6/review` | approval `01a29a57-271d-75c8-8639-a1a6319da09e` opened by the service actor | `08-tranches-review-input.json`, `09-approval-request-review-input.json`, `10-approval-request-review.json` |
| 6 | `approvals.decide` (HTTP, human-actor route) | approval `01a29a57-271d-75c8-8639-a1a6319da09e` | approved by `conveyor-approver`, HTTP 200, status `approved` | `11-approval-decide-review.json` |
| 7 | `tranches.review` | tranche 16 `01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6`, decision `continue`, document `01a29a56-7c1e-765f-a5d1-26d1741f3d59`, delegation `01a2757d-b30b-7256-990c-b6bed029befa` | tranche 16 `closed` v3, `review_at 2026-12-21T20:42:25.957917Z`; review `01a29a57-6339-7860-bf80-284235ea0fd9`; tranche 17 `authorised` v2, `authorised_at 2026-12-21T20:42:25.957917Z`, `authorisation_review_id 01a29a57-6339-7860-bf80-284235ea0fd9` | `12-tranches-review.json`, `13-tranches-list-after.json`, `14-tranches-review-list-after.json` |
| 8 | `projects.activate` ×5 | ARCH-PRELIM `01a29281-ea0a-…`, ARCH-PRINCIPLES `01a29282-42d1-…`, ARCH-DATA `01a29282-637c-…`, ARCH-MODEL `01a29282-86e1-…`, ARCH-BIZ `01a29282-a9f9-…` | all five `active` v3, `start_state: started`, no `project_not_active` | `15-activate-*-input.json`, `16-activate-*.json`, `17-wbs-projects-readback.json` |
| 9 | Read-back (read-only SQL) | the five projects and their WBS | 5 active projects in tranche 17; 11 milestones, 28 work packages, 0 unparented | `17-wbs-projects-readback.json` |

Verify: `bash scripts/ci/tests/tranche17_activation.sh T17ACT.1|T17ACT.2|T17ACT.3` (offline over this directory).
