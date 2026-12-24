---
document_id: "01a275b0-5710-74ca-8d85-f220e31cb6a9"
version: 1
title: "Delivery Contract — Development project"
project: "T6"
unit: "artefact:T6:delivery-contract:12bb13efa7efd9ba"
category: "delivery-contract"
published_at: "2026-12-14T17:59:03.460333+00:00"
---

# Delivery Contract — Development project

## Commitments

The contract_field record for `commitments`, made against contract `01a22ba5-a65f-76c4-bf54-d426679334c6` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the commitments in full. The delivery contract is `01a22ba5-a65f-76c4-bf54-d426679334c6` — titled "Delivery Contract — T6 Development project (retrospective, 2026-11-28)", status `live`, phase `f`, version 2 — and it carries the approved commitment record.

> The delivery commits to the six requirements the Requirements Catalog states — the one-row step record, the red-CI merge refusal, a distinct approver for every gate, a tested and recorded rollback, auto-merge off by default, and a live verification — and to the boundary the Statement of Architecture Work draws: no second CI, no second approval store.

Its manifest of record is acceptance/programme/T6.toml. The contract records its acceptance at: The acceptance is the six-scenario suite at the delivered merge, the coverage agreement at 7d5ef094, and this rework's receipt at the pinned snapshot; the closure gate then reads the published documents and the green receipt. The contract's retrospective note reads: Authored at tranche 11. The live rollback was exercised through the deployment repository rather than conveyor's own applier; that gap is recorded here and in the closure review rather than being claimed as delivered.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22ba5-a65f-76c4-bf54-d426679334c6",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: The delivery commits to the six requirements the Requirements Catalog states \u2014 the one-row step record, the red-CI merge refusal, a distinct approver for every gate, a tested and recorded rollback, auto-merge off by default, and a live verification \u2014 and to the boundary the Statement of Architecture Work draws: no second CI, no second approval store.",
      "value": "The delivery commits to the six requirements the Requirements Catalog states \u2014 the one-row step record, the red-CI merge refusal, a distinct approver for every gate, a tested and recorded rollback, auto-merge off by default, and a live verification \u2014 and to the boundary the Statement of Architecture Work draws: no second CI, no second approval store."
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
      "approval_id": "01a22ba5-b1ad-7835-9b8d-12e465910580",
      "approved_at": "2026-11-30T08:50:11.536326+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "The acceptance is the six-scenario suite at the delivered merge, the coverage agreement at 7d5ef094, and this rework's receipt at the pinned snapshot; the closure gate then reads the published documents and the green receipt.",
        "approval": "The contract is approved by the programme architect as the delegated architecture authority under the standing rule decision; the closure decision is taken by the distinct approver the factory's gate requires, and the closure review records it.",
        "commitments": "The delivery commits to the six requirements the Requirements Catalog states \u2014 the one-row step record, the red-CI merge refusal, a distinct approver for every gate, a tested and recorded rollback, auto-merge off by default, and a live verification \u2014 and to the boundary the Statement of Architecture Work draws: no second CI, no second approval store.",
        "compliance": "Compliance is measured by `crates/actions/tests/development_project.rs` for the refusals and the record, by the coverage check for the programmatic agreement, and by the 2026-11-27 live rollback for the deploy and rollback columns. The Phase-G review records the level and names the applier gap as other scope.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T6.toml",
        "retrospective": "Authored at tranche 11. The live rollback was exercised through the deployment repository rather than conveyor's own applier; that gap is recorded here and in the closure review rather than being claimed as delivered."
      },
      "created_at": "2026-11-30T08:50:05.835387+00:00",
      "id": "01a22ba5-a65f-76c4-bf54-d426679334c6",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 T6 Development project (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T08:50:11.536326+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

The contract_field record for `compliance`, made against contract `01a22ba5-a65f-76c4-bf54-d426679334c6` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the compliance method in full. The delivery contract is `01a22ba5-a65f-76c4-bf54-d426679334c6` — titled "Delivery Contract — T6 Development project (retrospective, 2026-11-28)", status `live`, version 2.

> Compliance is measured by `crates/actions/tests/development_project.rs` for the refusals and the record, by the coverage check for the programmatic agreement, and by the 2026-11-27 live rollback for the deploy and rollback columns. The Phase-G review records the level and names the applier gap as other scope.

Its manifest of record is acceptance/programme/T6.toml. The contract records its acceptance at: The acceptance is the six-scenario suite at the delivered merge, the coverage agreement at 7d5ef094, and this rework's receipt at the pinned snapshot; the closure gate then reads the published documents and the green receipt. The contract's retrospective note reads: Authored at tranche 11. The live rollback was exercised through the deployment repository rather than conveyor's own applier; that gap is recorded here and in the closure review rather than being claimed as delivered.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22ba5-a65f-76c4-bf54-d426679334c6",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: Compliance is measured by `crates/actions/tests/development_project.rs` for the refusals and the record, by the coverage check for the programmatic agreement, and by the 2026-11-27 live rollback for the deploy and rollback columns. The Phase-G review records the level and names the applier gap as other scope.",
      "value": "Compliance is measured by `crates/actions/tests/development_project.rs` for the refusals and the record, by the coverage check for the programmatic agreement, and by the 2026-11-27 live rollback for the deploy and rollback columns. The Phase-G review records the level and names the applier gap as other scope."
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
      "approval_id": "01a22ba5-b1ad-7835-9b8d-12e465910580",
      "approved_at": "2026-11-30T08:50:11.536326+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "The acceptance is the six-scenario suite at the delivered merge, the coverage agreement at 7d5ef094, and this rework's receipt at the pinned snapshot; the closure gate then reads the published documents and the green receipt.",
        "approval": "The contract is approved by the programme architect as the delegated architecture authority under the standing rule decision; the closure decision is taken by the distinct approver the factory's gate requires, and the closure review records it.",
        "commitments": "The delivery commits to the six requirements the Requirements Catalog states \u2014 the one-row step record, the red-CI merge refusal, a distinct approver for every gate, a tested and recorded rollback, auto-merge off by default, and a live verification \u2014 and to the boundary the Statement of Architecture Work draws: no second CI, no second approval store.",
        "compliance": "Compliance is measured by `crates/actions/tests/development_project.rs` for the refusals and the record, by the coverage check for the programmatic agreement, and by the 2026-11-27 live rollback for the deploy and rollback columns. The Phase-G review records the level and names the applier gap as other scope.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T6.toml",
        "retrospective": "Authored at tranche 11. The live rollback was exercised through the deployment repository rather than conveyor's own applier; that gap is recorded here and in the closure review rather than being claimed as delivered."
      },
      "created_at": "2026-11-30T08:50:05.835387+00:00",
      "id": "01a22ba5-a65f-76c4-bf54-d426679334c6",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 T6 Development project (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T08:50:11.536326+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval is recorded on row `01a22ba5-b1ad-7835-9b8d-12e465910580` with status `approved`. The approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` approved it at `2026-11-30T08:50:11.536326+00:00`, and the request was raised by `01a1e607-17d9-77d3-98d3-a43a87c4633d`, and the two identifiers are distinct, so the record shows the decision taken by an approver other than the requester.

The approved delivery contract is `01a22ba5-a65f-76c4-bf54-d426679334c6` — titled "Delivery Contract — T6 Development project (retrospective, 2026-11-28)", status `live`, version 2, phase `f`, project `01a1d039-0d34-7973-8989-0b83246fc888` — carrying approval `01a22ba5-b1ad-7835-9b8d-12e465910580` at `2026-11-30T08:50:11.536326+00:00`.

Its body records the approval statement:

> The contract is approved by the programme architect as the delegated architecture authority under the standing rule decision; the closure decision is taken by the distinct approver the factory's gate requires, and the closure review records it.

The delegation it cites is `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. The acceptance date it records is The acceptance is the six-scenario suite at the delivered merge, the coverage agreement at 7d5ef094, and this rework's receipt at the pinned snapshot; the closure gate then reads the published documents and the green receipt. Its retrospective note reads: Authored at tranche 11. The live rollback was exercised through the deployment repository rather than conveyor's own applier; that gap is recorded here and in the closure review rather than being claimed as delivered.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-30T08:50:11.536326+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a22ba5-b1ad-7835-9b8d-12e465910580",
      "kind": "contract_approval",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "approved",
      "title": "approval 01a22ba5-b1ad-7835-9b8d-12e465910580 \u2014 approved"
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
      "approval_id": "01a22ba5-b1ad-7835-9b8d-12e465910580",
      "approved_at": "2026-11-30T08:50:11.536326+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "The acceptance is the six-scenario suite at the delivered merge, the coverage agreement at 7d5ef094, and this rework's receipt at the pinned snapshot; the closure gate then reads the published documents and the green receipt.",
        "approval": "The contract is approved by the programme architect as the delegated architecture authority under the standing rule decision; the closure decision is taken by the distinct approver the factory's gate requires, and the closure review records it.",
        "commitments": "The delivery commits to the six requirements the Requirements Catalog states \u2014 the one-row step record, the red-CI merge refusal, a distinct approver for every gate, a tested and recorded rollback, auto-merge off by default, and a live verification \u2014 and to the boundary the Statement of Architecture Work draws: no second CI, no second approval store.",
        "compliance": "Compliance is measured by `crates/actions/tests/development_project.rs` for the refusals and the record, by the coverage check for the programmatic agreement, and by the 2026-11-27 live rollback for the deploy and rollback columns. The Phase-G review records the level and names the applier gap as other scope.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T6.toml",
        "retrospective": "Authored at tranche 11. The live rollback was exercised through the deployment repository rather than conveyor's own applier; that gap is recorded here and in the closure review rather than being claimed as delivered."
      },
      "created_at": "2026-11-30T08:50:05.835387+00:00",
      "id": "01a22ba5-a65f-76c4-bf54-d426679334c6",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d34-7973-8989-0b83246fc888",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 T6 Development project (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T08:50:11.536326+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
