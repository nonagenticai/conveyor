# T14 closure-review reconciliation — live act pack (issue #3479, 2026-12-23)

Supersedes the published T14 closure review `01a27589-416b-77e3-9804-95e8ea3dd433`
(2026-12-14) with the body in `closure-review.md`. Project row
`01a1d039-0d37-7896-adfb-fa7bd2279dfd` (T14 Estate toolkits). Verdicts and evidence:
`evidence.md`.

No live call has been executed from this pack. The placeholders in
`request-publish-input.json`, `gate-request-input.json`, `gate-decide-input.json` and
`publish-input.json` are replaced from the preceding act's output:
`<compose-document-id>` from `compose.out` (`id`), and `<gate-request-approval-id>` from
`gate-request.out` (`id`).

## Act order

| # | Act | Action | Input | Actor | Result |
|---|---|---|---|---|---|
| 1 | Compose draft | `documents.compose` | `compose-input.json` | `georgiedekker` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` | document id `<compose-document-id>` (`compose.out`) |
| 2 | Request publish | `documents.request_publish` If-Match 1 | `request-publish-input.json` (substitute id) | `georgiedekker` | `publish_requested_at` (`request-publish.out`) |
| 3 | Publish gate | `approvals.request`, gate `documents.publish`, target `document/<compose-document-id>` | `gate-request-input.json` (substitute id) | `georgiedekker` | pending approval `<gate-request-approval-id>` (`gate-request.out`) |
| 4 | Gate decision | `approvals.decide` approve, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` | `gate-decide-input.json` (substitute approval id) via the `conveyor-approver` user token over HTTP | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (distinct from requester) | approved, `decided_by_kind: rule` (`gate-decide.out`) |
| 5 | Publish | `documents.publish` If-Match 1, `publish: true` | `publish-input.json` (substitute id) | `georgiedekker` | `active`, `publishable: true` (`publish.out`) |
| 6 | Read back | `documents.get` | `{"id":"<compose-document-id>"}` | operator read | body/title/category/unit/gate and `published_at` (`documents-get.json`) |

## Notes

- `compose-input.json` carries `publishable: true` as the target state. Under the current
  `documents.compose` contract a compose that asks for `publishable: true` is refused with
  `409 publish_requires_gate` (`crates/actions/src/documents/actions.rs:628`): compose the
  draft without the field (as the T12 and T20 packs did), then let `documents.publish` move the
  row public under the approved gate; the read-back then shows `publishable: true`.
- The body in `compose-input.json` is the final body: no `documents.update` step is required.
- The gate decision is recorded under the published standing delegation
  `01a2757d-d272-74c5-ba5e-0c063c799f5b` (rule decision by `conveyor-approver`, distinct from
  the requester).


## Executed results (2026-12-23, issue #3479)

The six acts above were executed on the live record through `scripts/programme-record.py` (pod
operator transport) and the `conveyor-approver` user token over HTTP under the published standing
delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`:

- composed document id `01a2a33e-6e40-7522-9d21-00a70d3f9b07` (version 1; the compose payload omitted `publishable`, which
  `documents.compose` refuses);
- publish gate approval `01a2a33e-8ee3-767f-b90c-90bb6104cb51` — approved (`decided_by_kind: rule`, approver
  `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`);
- published `2026-12-23T14:12:00.639485Z`; read-backs in `documents-get.json`, `gate-readback.json`, and the act
  outputs `compose.out`, `request-publish.out`, `gate-request.out`, `gate-decide.out`,
  `publish.out` beside this file.

The superseding closure-review page is now the latest published closure review for T14 in the
refreshed snapshot.

## Post-publication note (2026-12-24, issue #3479)

The published superseding review (`01a2a33e-6e40-7522-9d21-00a70d3f9b07`, composed and published
2026-12-23T14:12Z) states the toolkit set as it stood at composition: 14 published toolkits,
three drafts (`youtube`, `jeveration`, `erp`), and the 278-row / 165 zero-use report. `erp` was
published by #3461 (merged 2026-12-24T02:21Z, `fbab627ead`), so the current record is 15 published
/ 2 draft (`jeveration`, `youtube`) and the 2026-12-21 zero-use report is 408 rows / 295 zero-use
(`docs/evidence/t14/toolkit-catalogue.json`, `docs/evidence/t14/live/2026-12-21/02b-zero-use-after.json`,
and `evidence.md` above). The published document is immutable; a superseding T14 closure review
restating the 15/2 toolkit set and the 408/295 zero-use measurement is the follow-up, and it is
not claimed as executed here.

Post-publication (2026-12-24): superseded by 01a2a75e-eb9d-761e-8c4f-fb848202a177 in 2026-12-24-reconcile/
