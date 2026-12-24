---
document_id: "01a275af-6ad4-71b2-8e7a-237981dee2ed"
version: 1
title: "Delivery Contract — Eval hillclimb"
project: "S20"
unit: "artefact:S20:delivery-contract:adfebff7c4dd4555"
category: "delivery-contract"
published_at: "2026-12-14T17:58:57.790617+00:00"
---

# Delivery Contract — Eval hillclimb

## Commitments

The contract_field record for `commitments`, made against contract `01a22b2e-a47f-71c3-b45b-f838dcd92240` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the commitments in full. The delivery contract is `01a22b2e-a47f-71c3-b45b-f838dcd92240` — titled "Delivery Contract — S20 Eval Hillclimb (retrospective, 2026-11-28)", status `live`, phase `f`, version 2 — and it carries the approved commitment record.

> S20 delivers the hillclimb loop over one eval: one eval_climb state per climb, the six eval_climbs actions and eval_runs.regrade, the two events, the stall-triage round, the cost-search goal and the final report. Each round proposes one change, runs the full case set and is kept or reverted on S19's held-out number; spend is summed from the usage rows rather than counted; and the winning change is applied only by a person's ordinary procedures.update.

Its manifest of record is acceptance/programme/S20.toml — the close gate's manifest for this project, pinned by the parent session; this pack does not edit it, and its receipt is read against it at the 2026-11-28 snapshot.. The contract records its acceptance at: 2026-11-28. The contract's retrospective note reads: This delivery contract is authored retrospectively for the tranche-9 rework. The build carried no contemporaneous contract, so the commitments are read from the slice plan, the record and the tree at the 2026-11-28 snapshot and are not presented as an earlier agreement.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22b2e-a47f-71c3-b45b-f838dcd92240",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: S20 delivers the hillclimb loop over one eval: one eval_climb state per climb, the six eval_climbs actions and eval_runs.regrade, the two events, the stall-triage round, the cost-search goal and the final report. Each round proposes one change, runs the full case set and is kept or reverted on S19's held-out number; spend is summed from the usage rows rather than counted; and the winning change is applied only by a person's ordinary procedures.update.",
      "value": "S20 delivers the hillclimb loop over one eval: one eval_climb state per climb, the six eval_climbs actions and eval_runs.regrade, the two events, the stall-triage round, the cost-search goal and the final report. Each round proposes one change, runs the full case set and is kept or reverted on S19's held-out number; spend is summed from the usage rows rather than counted; and the winning change is applied only by a person's ordinary procedures.update."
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
      "approval_id": "01a22b2e-b3d9-72aa-ba36-9b7ec03f26ca",
      "approved_at": "2026-11-30T06:40:14.049583+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Phase-G review is compliant for the record set at the 2026-11-28 snapshot, and the closure decision is taken by an approver other than the requester.",
        "commitments": "S20 delivers the hillclimb loop over one eval: one eval_climb state per climb, the six eval_climbs actions and eval_runs.regrade, the two events, the stall-triage round, the cost-search goal and the final report. Each round proposes one change, runs the full case set and is kept or reverted on S19's held-out number; spend is summed from the usage rows rather than counted; and the winning change is applied only by a person's ordinary procedures.update.",
        "compliance": "Compliance is judged at the pinned 2026-11-28 snapshot against the record, which marks the project closed and measured built, and against the slice plan, whose \u00a77 names the suites the tree carries: eval_climb_schema, eval_climb_gate, eval_regrade, eval_compare, eval_climb_rules, eval_stall, eval_cost_walk, eval_final and the served lock check. The plan's \u00a77 commands are rbuild invocations; rbuild was retired by the owner on 2026-11-20, so this contract records the replacement preflight route and claims no run of a retired command.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S20.toml \u2014 the close gate's manifest for this project, pinned by the parent session; this pack does not edit it, and its receipt is read against it at the 2026-11-28 snapshot.",
        "retrospective": "This delivery contract is authored retrospectively for the tranche-9 rework. The build carried no contemporaneous contract, so the commitments are read from the slice plan, the record and the tree at the 2026-11-28 snapshot and are not presented as an earlier agreement."
      },
      "created_at": "2026-11-30T06:40:06.625822+00:00",
      "id": "01a22b2e-a47f-71c3-b45b-f838dcd92240",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S20 Eval Hillclimb (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T06:40:14.049583+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

The contract_field record for `compliance`, made against contract `01a22b2e-a47f-71c3-b45b-f838dcd92240` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the compliance method in full. The delivery contract is `01a22b2e-a47f-71c3-b45b-f838dcd92240` — titled "Delivery Contract — S20 Eval Hillclimb (retrospective, 2026-11-28)", status `live`, version 2.

> Compliance is judged at the pinned 2026-11-28 snapshot against the record, which marks the project closed and measured built, and against the slice plan, whose §7 names the suites the tree carries: eval_climb_schema, eval_climb_gate, eval_regrade, eval_compare, eval_climb_rules, eval_stall, eval_cost_walk, eval_final and the served lock check. The plan's §7 commands are rbuild invocations; rbuild was retired by the owner on 2026-11-20, so this contract records the replacement preflight route and claims no run of a retired command.

Its manifest of record is acceptance/programme/S20.toml — the close gate's manifest for this project, pinned by the parent session; this pack does not edit it, and its receipt is read against it at the 2026-11-28 snapshot.. The contract records its acceptance at: 2026-11-28. The contract's retrospective note reads: This delivery contract is authored retrospectively for the tranche-9 rework. The build carried no contemporaneous contract, so the commitments are read from the slice plan, the record and the tree at the 2026-11-28 snapshot and are not presented as an earlier agreement.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a22b2e-a47f-71c3-b45b-f838dcd92240",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: Compliance is judged at the pinned 2026-11-28 snapshot against the record, which marks the project closed and measured built, and against the slice plan, whose \u00a77 names the suites the tree carries: eval_climb_schema, eval_climb_gate, eval_regrade, eval_compare, eval_climb_rules, eval_stall, eval_cost_walk, eval_final and the served lock check. The plan's \u00a77 commands are rbuild invocations; rbuild was retired by the owner on 2026-11-20, so this contract records the replacement preflight route and claims no run of a retired command.",
      "value": "Compliance is judged at the pinned 2026-11-28 snapshot against the record, which marks the project closed and measured built, and against the slice plan, whose \u00a77 names the suites the tree carries: eval_climb_schema, eval_climb_gate, eval_regrade, eval_compare, eval_climb_rules, eval_stall, eval_cost_walk, eval_final and the served lock check. The plan's \u00a77 commands are rbuild invocations; rbuild was retired by the owner on 2026-11-20, so this contract records the replacement preflight route and claims no run of a retired command."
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
      "approval_id": "01a22b2e-b3d9-72aa-ba36-9b7ec03f26ca",
      "approved_at": "2026-11-30T06:40:14.049583+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Phase-G review is compliant for the record set at the 2026-11-28 snapshot, and the closure decision is taken by an approver other than the requester.",
        "commitments": "S20 delivers the hillclimb loop over one eval: one eval_climb state per climb, the six eval_climbs actions and eval_runs.regrade, the two events, the stall-triage round, the cost-search goal and the final report. Each round proposes one change, runs the full case set and is kept or reverted on S19's held-out number; spend is summed from the usage rows rather than counted; and the winning change is applied only by a person's ordinary procedures.update.",
        "compliance": "Compliance is judged at the pinned 2026-11-28 snapshot against the record, which marks the project closed and measured built, and against the slice plan, whose \u00a77 names the suites the tree carries: eval_climb_schema, eval_climb_gate, eval_regrade, eval_compare, eval_climb_rules, eval_stall, eval_cost_walk, eval_final and the served lock check. The plan's \u00a77 commands are rbuild invocations; rbuild was retired by the owner on 2026-11-20, so this contract records the replacement preflight route and claims no run of a retired command.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S20.toml \u2014 the close gate's manifest for this project, pinned by the parent session; this pack does not edit it, and its receipt is read against it at the 2026-11-28 snapshot.",
        "retrospective": "This delivery contract is authored retrospectively for the tranche-9 rework. The build carried no contemporaneous contract, so the commitments are read from the slice plan, the record and the tree at the 2026-11-28 snapshot and are not presented as an earlier agreement."
      },
      "created_at": "2026-11-30T06:40:06.625822+00:00",
      "id": "01a22b2e-a47f-71c3-b45b-f838dcd92240",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S20 Eval Hillclimb (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T06:40:14.049583+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The approval is recorded on row `01a22b2e-b3d9-72aa-ba36-9b7ec03f26ca` with status `approved`. The approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` approved it at `2026-11-30T06:40:14.049583+00:00`, and the request was raised by `01a1e607-17d9-77d3-98d3-a43a87c4633d`, and the two identifiers are distinct, so the record shows the decision taken by an approver other than the requester.

The approved delivery contract is `01a22b2e-a47f-71c3-b45b-f838dcd92240` — titled "Delivery Contract — S20 Eval Hillclimb (retrospective, 2026-11-28)", status `live`, version 2, phase `f`, project `01a1d039-0d31-7d0f-ab1f-16240952e223` — carrying approval `01a22b2e-b3d9-72aa-ba36-9b7ec03f26ca` at `2026-11-30T06:40:14.049583+00:00`.

Its body records the approval statement:

> The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Phase-G review is compliant for the record set at the 2026-11-28 snapshot, and the closure decision is taken by an approver other than the requester.

The delegation it cites is `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. The acceptance date it records is 2026-11-28. Its retrospective note reads: This delivery contract is authored retrospectively for the tranche-9 rework. The build carried no contemporaneous contract, so the commitments are read from the slice plan, the record and the tree at the 2026-11-28 snapshot and are not presented as an earlier agreement.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-30T06:40:14.049583+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a22b2e-b3d9-72aa-ba36-9b7ec03f26ca",
      "kind": "contract_approval",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "approved",
      "title": "approval 01a22b2e-b3d9-72aa-ba36-9b7ec03f26ca \u2014 approved"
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
      "approval_id": "01a22b2e-b3d9-72aa-ba36-9b7ec03f26ca",
      "approved_at": "2026-11-30T06:40:14.049583+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "2026-11-28",
        "approval": "The contract is approved by the board decision the factory records for this pack, under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Phase-G review is compliant for the record set at the 2026-11-28 snapshot, and the closure decision is taken by an approver other than the requester.",
        "commitments": "S20 delivers the hillclimb loop over one eval: one eval_climb state per climb, the six eval_climbs actions and eval_runs.regrade, the two events, the stall-triage round, the cost-search goal and the final report. Each round proposes one change, runs the full case set and is kept or reverted on S19's held-out number; spend is summed from the usage rows rather than counted; and the winning change is applied only by a person's ordinary procedures.update.",
        "compliance": "Compliance is judged at the pinned 2026-11-28 snapshot against the record, which marks the project closed and measured built, and against the slice plan, whose \u00a77 names the suites the tree carries: eval_climb_schema, eval_climb_gate, eval_regrade, eval_compare, eval_climb_rules, eval_stall, eval_cost_walk, eval_final and the served lock check. The plan's \u00a77 commands are rbuild invocations; rbuild was retired by the owner on 2026-11-20, so this contract records the replacement preflight route and claims no run of a retired command.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S20.toml \u2014 the close gate's manifest for this project, pinned by the parent session; this pack does not edit it, and its receipt is read against it at the 2026-11-28 snapshot.",
        "retrospective": "This delivery contract is authored retrospectively for the tranche-9 rework. The build carried no contemporaneous contract, so the commitments are read from the slice plan, the record and the tree at the 2026-11-28 snapshot and are not presented as an earlier agreement."
      },
      "created_at": "2026-11-30T06:40:06.625822+00:00",
      "id": "01a22b2e-a47f-71c3-b45b-f838dcd92240",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d31-7d0f-ab1f-16240952e223",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery Contract \u2014 S20 Eval Hillclimb (retrospective, 2026-11-28)",
      "updated_at": "2026-11-30T06:40:14.049583+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
