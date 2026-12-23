# T13 closure-review reconciliation — live act pack (issue #3479)

Superseding closure-review output for project T13 (`01a1d039-0d37-730f-8f8a-2f50e5a0933d`),
reconciled 2026-12-23 against main@2389a9f0e0. Inputs beside this file mirror the T12/T20
closure-review act shapes. **No live call was executed in this slice**; placeholders
(`<document id from compose.out>`, `<approval id from gate-request.out>`) are substituted after
each upstream act is read back.

| # | Act | Action | Input | Actor | Read-back |
|---|---|---|---|---|---|
| 1 | Compose draft | `documents.compose` | `compose-input.json` (title, project_id, category `closure-review`, unit `T13`, body = `closure-review.md`, `publishable` target true) | requester `georgiedekker` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` | document id from the compose answer |
| 2 | Request publish | `documents.request_publish` | `request-publish-input.json` (substitute the document id) | requester | `publish_requested_at` set |
| 3 | Publish gate | `approvals.request`, gate `documents.publish`, target `document/<document id>` | `gate-request-input.json` (substitute both id fields) | requester | approval id from the gate-request answer |
| 4 | Gate decision | `approvals.decide` | `gate-decide-input.json` (substitute the approval id), delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` via the distinct approver user token (never the requester) | approval status `approved`, `decided_by_kind: rule` |
| 5 | Publish | `documents.publish` | `{"id": "<document id>", "publish": true}` | requester (or admin CLI operator) | `status: active`, `publishable: true`, `published_at` set, `meta.gate` = approval id |
| 6 | Read back | `documents.get` | `{"id": "<document id>"}` | operator read | stored body, category `closure-review`, unit `T13`, gate id, publication fields |

## Notes

- **`publishable: true` on compose.** `compose-input.json` records `publishable: true` as the
  requested final state. `documents.compose` refuses `publishable: true` with 409
  `publish_requires_gate` (#2083 — creation is never publication). On the live run compose the
  draft without the `publishable` key (as the T12/T20 closure packs did); the approved
  `documents.publish` act in step 5 sets `publishable: true`.
- **Approver identity.** Step 4 must be taken as `conveyor-approver`
  (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), distinct from the requester, under the published
  standing delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`. The approver identity is carried
  by the token used, not by `gate-decide-input.json`; the note records it.
- **Superseded output.** The review supersedes published closure-review output
  `01a27588-da9c-7408-9b5b-875e6cea6ccd`; the evidence is in `evidence.md` and
  `closure-review.md` beside this file.


## Executed results (2026-12-23, issue #3479)

The six acts above were executed on the live record through `scripts/programme-record.py` (pod
operator transport) and the `conveyor-approver` user token over HTTP under the published standing
delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`:

- composed document id `01a2a33e-bd23-75c0-9583-402d3c249a88` (version 1; the compose payload omitted `publishable`, which
  `documents.compose` refuses);
- publish gate approval `01a2a33e-d97c-7891-980f-c4130f9e803a` — approved (`decided_by_kind: rule`, approver
  `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`);
- published `2026-12-23T14:12:22.186454Z`; read-backs in `documents-get.json`, `gate-readback.json`, and the act
  outputs `compose.out`, `request-publish.out`, `gate-request.out`, `gate-decide.out`,
  `publish.out` beside this file.

The superseding closure-review page is now the latest published closure review for T13 in the
refreshed snapshot.
