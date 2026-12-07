# T20 delivery contract — approval

Action `architecture.contracts_approve` for contract 01a25037-799b-7738-b75e-5edf39723a09, If-Match 1, approval 01a25037-8777-773d-b932-125570701595, delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The approver is `conveyor-approver`, distinct from the requester.


```
== write: architecture.contracts_approve ==
{
  "approval_id": "01a25037-8777-773d-b932-125570701595",
  "approved_at": "2026-12-07T11:15:49.442203Z",
  "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
  "body": {
    "approval": "The Architecture Board approves this contract under the standing delegation; the board decision is cited in the approval field of the contract row.",
    "commitments": [
      "Migrations 0119, 0121 and 0122 are applied forward-only on real Postgres: the position graph, the RACI surface, and collaboration with the message seat-addressing columns.",
      "The precheck resolver reads position grant or live delegation \u2192 meta-role default \u2192 compiled scope \u2192 refuse; a grant withholds and never adds.",
      "The four charts render from one graph; a second A is 409 accountable_exists and R alone is 422 responsible_required; the sole-holder exception is tenant-scoped and visible in raci.matrix.",
      "The three queues are computed over card, run and lease; a note never decides, and a note to a vacant seat is 409 position_vacant.",
      "A benefit resolves to its accountable seat through the RACI A or the change chain's approve class; the per-clause acceptance is the evidence record in docs/plans/T20/evidence.md."
    ],
    "compliance_method": "The Architecture Board's Phase-G compliance review reads the delivered rows against this delivery contract, not the Statement of Architecture Work (T9 \u00a74.3\u2013\u00a74.4, #395); each deviation is a change request or a recorded waiver.",
    "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3",
    "enacting_actions": [
      "architecture.artifacts_create",
      "architecture.artifacts_approve",
      "architecture.contracts_request",
      "architecture.contracts_approve",
      "architecture.contracts_supersede",
      "architecture.reviews_record"
    ]
  },
  "enacting_actions": [
    "architecture.artifacts_create",
    "architecture.artifacts_approve",
    "architecture.contracts_request",
    "architecture.contracts_approve",
    "architecture.contracts_supersede",
    "architecture.reviews_record"
  ],
  "id": "01a25037-799b-7738-b75e-5edf39723a09",
  "kind": "delivery_contract",
  "phase_code": "f",
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requester_unknown": false,
  "status": "live",
  "superseded_by_id": null,
  "supersedes_id": null,
  "title": "Delivery contract \u2014 T20 org charts and the chain of command (2026-12-07)",
  "version": 2
}
== read-back: architecture.contracts_get ==
{
  "approval_id": "01a25037-8777-773d-b932-125570701595",
  "approved_at": "2026-12-07T11:15:49.442203Z",
  "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
  "body": {
    "approval": "The Architecture Board approves this contract under the standing delegation; the board decision is cited in the approval field of the contract row.",
    "commitments": [
      "Migrations 0119, 0121 and 0122 are applied forward-only on real Postgres: the position graph, the RACI surface, and collaboration with the message seat-addressing columns.",
      "The precheck resolver reads position grant or live delegation \u2192 meta-role default \u2192 compiled scope \u2192 refuse; a grant withholds and never adds.",
      "The four charts render from one graph; a second A is 409 accountable_exists and R alone is 422 responsible_required; the sole-holder exception is tenant-scoped and visible in raci.matrix.",
      "The three queues are computed over card, run and lease; a note never decides, and a note to a vacant seat is 409 position_vacant.",
      "A benefit resolves to its accountable seat through the RACI A or the change chain's approve class; the per-clause acceptance is the evidence record in docs/plans/T20/evidence.md."
    ],
    "compliance_method": "The Architecture Board's Phase-G compliance review reads the delivered rows against this delivery contract, not the Statement of Architecture Work (T9 \u00a74.3\u2013\u00a74.4, #395); each deviation is a change request or a recorded waiver.",
    "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3",
    "enacting_actions": [
      "architecture.artifacts_create",
      "architecture.artifacts_approve",
      "architecture.contracts_request",
      "architecture.contracts_approve",
      "architecture.contracts_supersede",
      "architecture.reviews_record"
    ]
  },
  "enacting_actions": [
    "architecture.artifacts_create",
    "architecture.artifacts_approve",
    "architecture.contracts_request",
    "architecture.contracts_approve",
    "architecture.contracts_supersede",
    "architecture.reviews_record"
  ],
  "id": "01a25037-799b-7738-b75e-5edf39723a09",
  "kind": "delivery_contract",
  "phase_code": "f",
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requester_unknown": false,
  "status": "live",
  "superseded_by_id": null,
  "supersedes_id": null,
  "title": "Delivery contract \u2014 T20 org charts and the chain of command (2026-12-07)",
  "version": 2
}
```
