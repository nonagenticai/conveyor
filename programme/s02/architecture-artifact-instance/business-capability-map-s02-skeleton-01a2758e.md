---
document_id: "01a2758e-e39c-755b-94e8-2466cd2a0559"
version: 1
title: "Business capability map — S02 Skeleton"
project: "S02"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:41:09.854903+00:00"
---

# Business capability map — S02 Skeleton

## Metadata

Retrospective diagram for S02, authored 2026-11-26. Phase b, plateau hld, kind diagram; owner the programme architect under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; reviewer the Architecture Board; subject project 01a1d039-0d27-7b45-abb5-bf851a4c3d4a.

## Entries

Seven capabilities make the skeleton a platform rather than a crate pile. Tenancy isolation and identity are the entry capabilities; job execution and realtime events are the runtime capabilities the gates exercise; audit, entitlement and operability are the trust capabilities that make the rest safe to expose. Each capability names the outcome it enables, so a later slice can ask which capability it consumes instead of which function it calls.

## Links

The map derives from the solution concept and from the requirements catalog: every capability is carried by named components and every requirement falls under a capability. The data entity catalog derives from this map, because the rows exist to serve the capabilities. This is the chain the Architecture Board reviews: stakeholder → driver → requirement → component → capability → data.

## Document

The document records the capability view as the plan's §3 scope and §5 deliverables imply it. The retrospective states one limit: operability is level 2, not level 1, because S02 ships health and metrics but not the dashboards or alerts that S14 and T11 own. That distinction keeps the map from claiming a monitoring capability the skeleton does not deliver.
