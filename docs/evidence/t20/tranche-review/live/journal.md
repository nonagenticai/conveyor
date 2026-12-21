# T20 U6 tranche-review copy — live act journal (conveyor#3193)

Transport: `scripts/programme-record.py` (ssh + `conveyor admin action invoke --tenant nonagentic`)
to the deployed pod `CONVEYOR_GIT_SHA ae6c9ae6f5c7578a2adb97c3ff9ebd357b03ff42`; the gate decision
went through the human-actor route (`scripts/decide-gates.py`, the designated approver
`conveyor-approver`) and no credential is recorded. No `tranches.review` call was made.

| Step | Action | Target / id | Result | Evidence |
|---|---|---|---|---|
| 1 | `documents.compose` | P0 `01a1dcb8-d24b-76de-b901-56fd56e001bc`, `tranche-review`, unit `tranche-10` | draft document `01a29783-8ccc-722c-acdf-0780c3a02efe` (version 1, publishable false) | `01-document-compose.txt`, `01-document-compose.json` |
| 2 | `documents.publish` | `document/01a29783-8ccc-722c-acdf-0780c3a02efe`, If-Match 1 | refused 409 `approval_required` — no approving decision yet | `02-document-publish-before-approval.txt` |
| 3 | `approvals.request` | gate `documents.publish`, target `document/01a29783-8ccc-722c-acdf-0780c3a02efe` | approval `01a29783-daca-7f58-8443-c2f6a30c669a` requested by the service actor | `03-approval-request.txt`, `03-approval-request.json` |
| 4 | `approvals.decide` (HTTP, human-actor route) | approval `01a29783-daca-7f58-8443-c2f6a30c669a` | approved by `conveyor-approver` | `04-approval-decision.json`, `04-approval-decision.txt` |
| 5 | `documents.publish` | `document/01a29783-8ccc-722c-acdf-0780c3a02efe`, If-Match 1 | published `2026-12-21T07:33:40.948556Z`, status active, publishable true, meta.gate `01a29783-daca-7f58-8443-c2f6a30c669a` | `05-document-publish.txt`, `05-document-publish.json` |
| 6 | `documents.get` | `01a29783-8ccc-722c-acdf-0780c3a02efe` | read-back: active + published, category `tranche-review`, T20 membership, B-LOOP/B-LOOP-SOLE table | `document-get.json` |
| 7 | `tranches.list` / `tranches.review_list` | programme `01a1d039-0d24-7d16-ae52-4841e96ccfac` | tranche 10 unchanged (`closed`, v5) and the 17 reviews unchanged (the 2026-11-30 row included) | `tranches-list.json`, `tranches-review-list.json`, before/after files |
