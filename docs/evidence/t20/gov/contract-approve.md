# T20 architecture contract — approval

This file records the full approval sequence: the first attempt against the stale draft contract 01a25035-037d (superseded — the engine refused it for declaring no `architecture.*` enacting action), then the live approval of contract 01a25037-4b8c-7bbf-894f-a9a2f92bd3e3, If-Match 1, approval 01a25037-58f9-7000-9aab-3c25967bc344, delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The approver is `conveyor-approver`, distinct from the requester.


```
== write: architecture.contracts_approve ==
{
  "approval_id": "01a25037-58f9-7000-9aab-3c25967bc344",
  "approved_at": "2026-12-07T11:15:38.767620Z",
  "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
  "body": {
    "acceptance_criteria": "The plan \u00a71 gate's nine clauses, the unit gates U1\u2013U7 in the Statement of Architecture Work's Acceptance section, and the evidence record in docs/plans/T20/evidence.md.",
    "assignment": "Build T20 \u2014 org charts, the chain of command and RACI \u2014 to the plan \u00a71 gate: a seat with a parent, an authority set and a holder; four org charts that are projections of one position graph; a RACI surface over capability, department, programme, project and work package; and an escalation computed from the chain instead of quoted in a charter.",
    "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3",
    "enacting_actions": [
      "architecture.artifacts_create",
      "architecture.artifacts_approve",
      "architecture.contracts_request",
      "architecture.contracts_approve",
      "architecture.contracts_supersede",
      "architecture.reviews_record"
    ],
    "responsibilities": "The programme architect owns the artefact set; the Architecture Board reviews and approves; the SRO accepts the benefit and the acceptance evidence; the programme manager owns the WBS, the evidence and the closure review.",
    "scope": "The six new tables and the message seat-addressing columns; the chain_of_command recursive view; the authority resolver at precheck; the four chart projections; the RACI surface with exactly one A; structured collaboration, the three computed queues and recorded messaging; the apps/web /organisation destinations and the walk's Organisation routes."
  },
  "enacting_actions": [
    "architecture.artifacts_create",
    "architecture.artifacts_approve",
    "architecture.contracts_request",
    "architecture.contracts_approve",
    "architecture.contracts_supersede",
    "architecture.reviews_record"
  ],
  "id": "01a25037-4b8c-7bbf-894f-a9a2f92bd3e3",
  "kind": "statement_of_architecture_work",
  "phase_code": "a",
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requester_unknown": false,
  "status": "live",
  "superseded_by_id": null,
  "supersedes_id": null,
  "title": "Statement of Architecture Work \u2014 T20 org charts and the chain of command (2026-12-07)",
  "version": 2
}
== read-back: architecture.contracts_get ==
{
  "approval_id": "01a25037-58f9-7000-9aab-3c25967bc344",
  "approved_at": "2026-12-07T11:15:38.767620Z",
  "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
  "body": {
    "acceptance_criteria": "The plan \u00a71 gate's nine clauses, the unit gates U1\u2013U7 in the Statement of Architecture Work's Acceptance section, and the evidence record in docs/plans/T20/evidence.md.",
    "assignment": "Build T20 \u2014 org charts, the chain of command and RACI \u2014 to the plan \u00a71 gate: a seat with a parent, an authority set and a holder; four org charts that are projections of one position graph; a RACI surface over capability, department, programme, project and work package; and an escalation computed from the chain instead of quoted in a charter.",
    "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3",
    "enacting_actions": [
      "architecture.artifacts_create",
      "architecture.artifacts_approve",
      "architecture.contracts_request",
      "architecture.contracts_approve",
      "architecture.contracts_supersede",
      "architecture.reviews_record"
    ],
    "responsibilities": "The programme architect owns the artefact set; the Architecture Board reviews and approves; the SRO accepts the benefit and the acceptance evidence; the programme manager owns the WBS, the evidence and the closure review.",
    "scope": "The six new tables and the message seat-addressing columns; the chain_of_command recursive view; the authority resolver at precheck; the four chart projections; the RACI surface with exactly one A; structured collaboration, the three computed queues and recorded messaging; the apps/web /organisation destinations and the walk's Organisation routes."
  },
  "enacting_actions": [
    "architecture.artifacts_create",
    "architecture.artifacts_approve",
    "architecture.contracts_request",
    "architecture.contracts_approve",
    "architecture.contracts_supersede",
    "architecture.reviews_record"
  ],
  "id": "01a25037-4b8c-7bbf-894f-a9a2f92bd3e3",
  "kind": "statement_of_architecture_work",
  "phase_code": "a",
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requester_unknown": false,
  "status": "live",
  "superseded_by_id": null,
  "supersedes_id": null,
  "title": "Statement of Architecture Work \u2014 T20 org charts and the chain of command (2026-12-07)",
  "version": 2
}
```
