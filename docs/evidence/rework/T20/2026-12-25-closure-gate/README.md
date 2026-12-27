# T20 closure gate — live act pack (2026-12-25, executed)

This pack records the live acts that opened T20's closure gate and had it decided by the
distinct human approver `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). The live
project row `01a249bc-6380-7de8-bf09-8367397aa880` remains `active` at version 4: closure
remains carried by tranche rollup #1256 and the owner (latest published closure review
`01a2a33d-e184-71f1-915b-ec870b7b4c62`). No `projects.close` call and no
`acceptance/programme/T20.toml` active→closed change was made.

Requester actor: `georgiedekker` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`. Standing delegation:
`01a2757d-d272-74c5-ba5e-0c063c799f5b` (published decision owned by P0
`01a1dcb8-d24b-76de-b901-56fd56e001bc`). Snapshot at execution: the 2026-12-25 bundle
`d0281e071a0f952bd9614591fa7037cedd72e26e` (`generated_at`
`2026-12-25T18:25:06.822182+00:00`, project version 4).

## Acts and results

| # | Act | Action | Input | Result |
|---|---|---|---|---|
| 0 | Preflight reads | `projects.get`, `approvals.list`, `documents.get` | project/doc ids | `projects-get-before.json`, `documents-get-01a29733-before.json`, `documents-get-01a2a33d.json` |
| 0a | Precondition fix | admin `documents.update` on old active review `01a29733-6fdb-7671-be32-ff6023267143` at If-Match version 2 | `documents-update-open-items-input.json` | version 3, status `active`: discharged items moved under `## Discharged items (2026-12-23 reconciliation, issue #3479)`, `## Open items` = `None.`; `documents-update-open-items.out`, `documents-update-open-items-evidence.md`, `documents-get-01a29733-after.json` |
| 1 | Request closure gate | `projects.close_request` | `close-request-input.json` | HTTP 201 `status: requested`, `approval_id` `01a2ae6c-9196-7151-8a3d-bf0b228c5c8a`, `closure_asset_id` `01a2ae6c-9011-7477-8de1-ab3b07296aa0`; `close-request.out` |
| 2 | Decide closure gate | `approvals.decide` over HTTP with the `conveyor-approver` user token, no `delegation_ref` | `approvals-decide-input.json` | human approve decision (`decided_by_kind: human`); gate `approved`; closure asset auto-approved; `gate-decide.out` |
| 2r | Read back | `approvals.list`, `governed_assets.get`, `projects.get` | project id / asset id | `approvals-list-after-decide.json`, `closure-asset-after-decide.json`, `projects-get-after.json` (row `active`, version 4) |

`approvals-decide-input.json` deliberately has no `delegation_ref`: `approvals_decide` records
`decided_by_kind = "rule"` when the field is present and `human` when absent; the project close
guard requires a human approve decision (`crates/actions/src/control/approvals.rs`,
`crates/actions/src/programme.rs`). The closure asset approval is performed by the same
transaction (`pm::apply_gate_effect_tx`); no separate `governed_assets.approve` was called.

## Files

`closure.md`, `close-request-input.json`, `close-request.out`, `approvals-decide-input.json`,
`gate-decide.out`, `approvals-list-after-decide.json`, `closure-asset-after-decide.json`,
`projects-get-after.json`, `projects-get-before.json`, `documents-get-01a29733-before.json`,
`documents-get-01a29733-after.json`, `documents-get-01a2a33d.json`,
`documents-update-open-items-input.json`, `documents-update-open-items-evidence.md`,
`documents-update-open-items.out`, and the corresponding `.err` logs where present. `T20.toml` stays `status = "active"`
with no closure checks; `docs/evidence/rework/T20.json` is green (12 checks) on the fresh
snapshot.
