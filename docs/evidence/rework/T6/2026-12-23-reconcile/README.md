# T6 closure-review reconciliation — live act pack (issue #3479, 2026-12-23)

Supersedes the published T6 closure review `01a27598-ca20-7331-a9f5-4a1695756b7d`
(2026-12-14) with the body in `closure-review.md`. Project row
`01a1d039-0d34-7973-8989-0b83246fc888` (T6 Development project). Verdicts and evidence:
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
