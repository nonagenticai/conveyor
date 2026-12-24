---
document_id: "01a2758f-9690-7674-b37b-b4558f874407"
version: 1
title: "Requirements Catalog — S06c MCP Tasks (Phase A)"
project: "S06c"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:36:59.458360+00:00"
---

# Requirements Catalog — S06c MCP Tasks (Phase A)

## Metadata

Type catalog; phase A; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S06c; tranche 7; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the retrospective rework and does not attest contemporaneous intent.

## Entries

Five requirements. R1 exactly one task-capable action, `projects.execute`, read from the compiled registry. R2 `tasks/get` returns the pending approvals as `inputRequests` for the project, not for the run. R3 `tasks/update` answers an approval through `approvals.decide`. R4 a terminal run returns a terminal result with `isError` for failure, never a `failed` state on the wire. R5 every ownership failure returns the same `-32602`, so the endpoint is not an oracle.

## Links

Derives from the Driver/Goal/Objective Catalog; realized by the Solution Concept Diagram; sourced from `docs/plans/slices/S06c-mcp-tasks.md` §7, which names the exact test target behind each requirement. R1's check reads the compiled registry rather than a flag on a serialised action list, because that list carries no flags — a filter for one would match nothing and exit 0.

## Document

Each requirement carries one owning check in `acceptance/programme/S06c.toml`. R2's project-scoped listing is the subtle one: filtering `inputRequests` by run id hides every card-level gate, which is most of them, and the surface would look correct while answering nothing.
