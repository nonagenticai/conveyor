---
document_id: "01a275ae-8a97-7414-9896-3759bd7622c0"
version: 1
title: "Delivery Contract — Agent direct interface — the conveyor's own MCP surface"
project: "S06b"
unit: "artefact:S06b:delivery-contract:7fc91f5cb15c7864"
category: "delivery-contract"
published_at: "2026-12-14T17:57:04.711298+00:00"
---

# Delivery Contract — Agent direct interface — the conveyor's own MCP surface

## Commitments

The contract_field record for `commitments`, made against contract `01a22863-daff-7ed1-a59b-4be788536d23` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the commitments in full. The delivery contract is `01a22863-daff-7ed1-a59b-4be788536d23` — titled "Delivery Contract — S06b Agent Direct Interface (retrospective, 2026-11-27)", status `live`, phase `f`, version 2 — and it carries the approved commitment record.

> S06b delivers the conveyor's own `/mcp` as the agent interface: every tool carries `_meta.operation`; a licence bearer resolves a machine principal under the fail-closed introspection rule; `approvals.request` opens a standalone approval with a NULL run_id; and the three `actor_kind` sites read the principal so a decision is attributable. The project also records the one thing it does not deliver — the deployed agent-app task — as S14's gate.

Its manifest of record is acceptance/programme/S06b.toml — 17 checks over the project row, the baseline, the charter, the closure outputs, the contract, the Phase-G review, the closure gate, the waivers, the PI cadence/plan/objectives, the WSJF, the demo credits, the lessons, the product findings, the artefact standard and the rework resolution.. The contract records its acceptance at: 2026-11-27. The contract's retrospective note reads: This delivery contract is authored retrospectively for the tranche-6 rework. The 2026-11-09 build carried no contemporaneous contract, so the commitments are read from the tree and the suites at the 2026-11-27 snapshot and are not presented as a 2026-11-09 agreement.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22863-daff-7ed1-a59b-4be788536d23",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: S06b delivers the conveyor's own `/mcp` as the agent interface: every tool carries `_meta.operation`; a licence bearer resolves a machine principal under the fail-closed introspection rule; `approvals.request` opens a standalone approval with a NULL run_id; and the three `actor_kind` sites read the principal so a decision is attributable. The project also records the one thing it does not deliver \u2014 the deployed agent-app task \u2014 as S14's gate.",
      "value": "S06b delivers the conveyor's own `/mcp` as the agent interface: every tool carries `_meta.operation`; a licence bearer resolves a machine principal under the fail-closed introspection rule; `approvals.request` opens a standalone approval with a NULL run_id; and the three `actor_kind` sites read the principal so a decision is attributable. The project also records the one thing it does not deliver \u2014 the deployed agent-app task \u2014 as S14's gate."
    }
  ],
  "source": "computed:contract_field"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a22863-e1be-7b47-b817-714b539030e0",
      "approved_at": "2026-11-29T17:39:25.919032+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-27",
        "approval": "The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3; the Phase-G review is compliant for the record set at the 2026-11-27 snapshot, and the closure decision is taken by an approver other than the requester.",
        "commitments": "S06b delivers the conveyor's own `/mcp` as the agent interface: every tool carries `_meta.operation`; a licence bearer resolves a machine principal under the fail-closed introspection rule; `approvals.request` opens a standalone approval with a NULL run_id; and the three `actor_kind` sites read the principal so a decision is attributable. The project also records the one thing it does not deliver \u2014 the deployed agent-app task \u2014 as S14's gate.",
        "compliance": "Compliance is evidenced by `crates/api/tests/mcp_agent.rs` (the whole task over the real HTTP surface as a licence principal), `crates/actions/tests/mcp_meta.rs` (every tool names its operation) and the S06B-RECEIPT in `docs/evidence/S06b-agent-task.md`. The retrospective Phase-G review reads the same evidence and records the level compliant for the record set, with the deferred live step carried as an open item rather than a pass.",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3",
        "manifest": "acceptance/programme/S06b.toml \u2014 17 checks over the project row, the baseline, the charter, the closure outputs, the contract, the Phase-G review, the closure gate, the waivers, the PI cadence/plan/objectives, the WSJF, the demo credits, the lessons, the product findings, the artefact standard and the rework resolution.",
        "retrospective": "This delivery contract is authored retrospectively for the tranche-6 rework. The 2026-11-09 build carried no contemporaneous contract, so the commitments are read from the tree and the suites at the 2026-11-27 snapshot and are not presented as a 2026-11-09 agreement."
      },
      "created_at": "2026-11-29T17:39:22.485597+00:00",
      "id": "01a22863-daff-7ed1-a59b-4be788536d23",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S06b Agent Direct Interface (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T17:39:25.919032+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

The contract_field record for `compliance`, made against contract `01a22863-daff-7ed1-a59b-4be788536d23` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the compliance method in full. The delivery contract is `01a22863-daff-7ed1-a59b-4be788536d23` — titled "Delivery Contract — S06b Agent Direct Interface (retrospective, 2026-11-27)", status `live`, version 2.

> Compliance is evidenced by `crates/api/tests/mcp_agent.rs` (the whole task over the real HTTP surface as a licence principal), `crates/actions/tests/mcp_meta.rs` (every tool names its operation) and the S06B-RECEIPT in `docs/evidence/S06b-agent-task.md`. The retrospective Phase-G review reads the same evidence and records the level compliant for the record set, with the deferred live step carried as an open item rather than a pass.

Its manifest of record is acceptance/programme/S06b.toml — 17 checks over the project row, the baseline, the charter, the closure outputs, the contract, the Phase-G review, the closure gate, the waivers, the PI cadence/plan/objectives, the WSJF, the demo credits, the lessons, the product findings, the artefact standard and the rework resolution.. The contract records its acceptance at: 2026-11-27. The contract's retrospective note reads: This delivery contract is authored retrospectively for the tranche-6 rework. The 2026-11-09 build carried no contemporaneous contract, so the commitments are read from the tree and the suites at the 2026-11-27 snapshot and are not presented as a 2026-11-09 agreement.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22863-daff-7ed1-a59b-4be788536d23",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: Compliance is evidenced by `crates/api/tests/mcp_agent.rs` (the whole task over the real HTTP surface as a licence principal), `crates/actions/tests/mcp_meta.rs` (every tool names its operation) and the S06B-RECEIPT in `docs/evidence/S06b-agent-task.md`. The retrospective Phase-G review reads the same evidence and records the level compliant for the record set, with the deferred live step carried as an open item rather than a pass.",
      "value": "Compliance is evidenced by `crates/api/tests/mcp_agent.rs` (the whole task over the real HTTP surface as a licence principal), `crates/actions/tests/mcp_meta.rs` (every tool names its operation) and the S06B-RECEIPT in `docs/evidence/S06b-agent-task.md`. The retrospective Phase-G review reads the same evidence and records the level compliant for the record set, with the deferred live step carried as an open item rather than a pass."
    }
  ],
  "source": "computed:contract_field"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a22863-e1be-7b47-b817-714b539030e0",
      "approved_at": "2026-11-29T17:39:25.919032+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-27",
        "approval": "The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3; the Phase-G review is compliant for the record set at the 2026-11-27 snapshot, and the closure decision is taken by an approver other than the requester.",
        "commitments": "S06b delivers the conveyor's own `/mcp` as the agent interface: every tool carries `_meta.operation`; a licence bearer resolves a machine principal under the fail-closed introspection rule; `approvals.request` opens a standalone approval with a NULL run_id; and the three `actor_kind` sites read the principal so a decision is attributable. The project also records the one thing it does not deliver \u2014 the deployed agent-app task \u2014 as S14's gate.",
        "compliance": "Compliance is evidenced by `crates/api/tests/mcp_agent.rs` (the whole task over the real HTTP surface as a licence principal), `crates/actions/tests/mcp_meta.rs` (every tool names its operation) and the S06B-RECEIPT in `docs/evidence/S06b-agent-task.md`. The retrospective Phase-G review reads the same evidence and records the level compliant for the record set, with the deferred live step carried as an open item rather than a pass.",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3",
        "manifest": "acceptance/programme/S06b.toml \u2014 17 checks over the project row, the baseline, the charter, the closure outputs, the contract, the Phase-G review, the closure gate, the waivers, the PI cadence/plan/objectives, the WSJF, the demo credits, the lessons, the product findings, the artefact standard and the rework resolution.",
        "retrospective": "This delivery contract is authored retrospectively for the tranche-6 rework. The 2026-11-09 build carried no contemporaneous contract, so the commitments are read from the tree and the suites at the 2026-11-27 snapshot and are not presented as a 2026-11-09 agreement."
      },
      "created_at": "2026-11-29T17:39:22.485597+00:00",
      "id": "01a22863-daff-7ed1-a59b-4be788536d23",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S06b Agent Direct Interface (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T17:39:25.919032+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval is recorded on row `01a22863-e1be-7b47-b817-714b539030e0` with status `approved`. The approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` approved it at `2026-11-29T17:39:25.919032+00:00`, and the request was raised by `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`, and the two identifiers are distinct, so the record shows the decision taken by an approver other than the requester.

The approved delivery contract is `01a22863-daff-7ed1-a59b-4be788536d23` — titled "Delivery Contract — S06b Agent Direct Interface (retrospective, 2026-11-27)", status `live`, version 2, phase `f`, project `01a1d039-0d2a-7ea9-b809-929452f221fd` — carrying approval `01a22863-e1be-7b47-b817-714b539030e0` at `2026-11-29T17:39:25.919032+00:00`.

Its body records the approval statement:

> The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3; the Phase-G review is compliant for the record set at the 2026-11-27 snapshot, and the closure decision is taken by an approver other than the requester.

The delegation it cites is `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`. The acceptance date it records is 2026-11-27. Its retrospective note reads: This delivery contract is authored retrospectively for the tranche-6 rework. The 2026-11-09 build carried no contemporaneous contract, so the commitments are read from the tree and the suites at the 2026-11-27 snapshot and are not presented as a 2026-11-09 agreement.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-29T17:39:25.919032+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a22863-e1be-7b47-b817-714b539030e0",
      "kind": "contract_approval",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "approved",
      "title": "approval 01a22863-e1be-7b47-b817-714b539030e0 \u2014 approved"
    }
  ],
  "source": "computed:contract_approval"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a22863-e1be-7b47-b817-714b539030e0",
      "approved_at": "2026-11-29T17:39:25.919032+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-27",
        "approval": "The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3; the Phase-G review is compliant for the record set at the 2026-11-27 snapshot, and the closure decision is taken by an approver other than the requester.",
        "commitments": "S06b delivers the conveyor's own `/mcp` as the agent interface: every tool carries `_meta.operation`; a licence bearer resolves a machine principal under the fail-closed introspection rule; `approvals.request` opens a standalone approval with a NULL run_id; and the three `actor_kind` sites read the principal so a decision is attributable. The project also records the one thing it does not deliver \u2014 the deployed agent-app task \u2014 as S14's gate.",
        "compliance": "Compliance is evidenced by `crates/api/tests/mcp_agent.rs` (the whole task over the real HTTP surface as a licence principal), `crates/actions/tests/mcp_meta.rs` (every tool names its operation) and the S06B-RECEIPT in `docs/evidence/S06b-agent-task.md`. The retrospective Phase-G review reads the same evidence and records the level compliant for the record set, with the deferred live step carried as an open item rather than a pass.",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3",
        "manifest": "acceptance/programme/S06b.toml \u2014 17 checks over the project row, the baseline, the charter, the closure outputs, the contract, the Phase-G review, the closure gate, the waivers, the PI cadence/plan/objectives, the WSJF, the demo credits, the lessons, the product findings, the artefact standard and the rework resolution.",
        "retrospective": "This delivery contract is authored retrospectively for the tranche-6 rework. The 2026-11-09 build carried no contemporaneous contract, so the commitments are read from the tree and the suites at the 2026-11-27 snapshot and are not presented as a 2026-11-09 agreement."
      },
      "created_at": "2026-11-29T17:39:22.485597+00:00",
      "id": "01a22863-daff-7ed1-a59b-4be788536d23",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2a-7ea9-b809-929452f221fd",
      "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S06b Agent Direct Interface (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T17:39:25.919032+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
