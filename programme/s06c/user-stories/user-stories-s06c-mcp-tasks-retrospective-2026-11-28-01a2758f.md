---
document_id: "01a2758f-c59d-75b3-bd77-68d05226e438"
version: 1
title: "User stories — S06c MCP Tasks (retrospective, 2026-11-28)"
project: "S06c"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:37:09.093541+00:00"
---

# User stories — S06c MCP Tasks (retrospective, Phase G)

## Personas

An MCP client author who declares the `io.modelcontextprotocol/tasks` extension and expects a long-running project to behave as a protocol task rather than as a bespoke polling endpoint; and a conveyor operator who reads the run record to explain what a client observed. Both consume the same rows the run state machine already writes.

## Stories

- As an MCP client author, I want `projects.execute` to return `resultType: "task"` with the run id as the task id, so that I can poll `tasks/get` without a second endpoint or a second store.
- As a client that must answer an input request, I want `tasks/update` to carry my answer into `approvals.decide`, so that the run continues through the gate it was already waiting on.
- As an operator, I want a terminal run to expose one canonical result with `isError` on failure, so that the wire never reports `failed` because of a check-order artefact.

## Scenarios

S1 start → poll → answer → terminal result over `/mcp`; S2 an ownership failure returns one code regardless of which check caught it; S3 the surface is exactly one task-capable action and adds no table. The gate is the round trip, not a unit of the transport.

## Verify

`python3 scripts/rework-content-check.py --project S06c --content docs/evidence/rework/tranche-7/rework-content-S06c.json --snapshot /tmp/snap-7/data --wsjf 8,6,6,8 --closes true`, then the factory run and the receipt assertion in `docs/evidence/rework/S06c.json`; the product check reads the compiled registry for the single task-capable action `projects.execute`.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - no unit is recorded for this project in the registry.
- This document's published page: `docs/design/docs/output-01a2290b-cecb-73e0-a326-c84334bb0c1e.html`.

## Notes

- Scope: the stories of S06c — MCP tasks — a long-running project asks for input; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
