---
document_id: "01a27594-6f67-7756-8b33-a1eb6865428f"
version: 1
title: "Project Context Diagram — SPEC-V2 (retrospective, 2026-11-26)"
project: "SPEC-V2"
unit: ""
category: "project-context-diagram"
published_at: "2026-12-14T17:44:21.641684+00:00"
---

# Project Context Diagram — SPEC-V2 (retrospective, 2026-11-26)

## Context

The work package is the SPEC-V2 definition set: the plan `docs/SPEC_V2.md`, its decisions and the architecture artefacts it governs. Its boundary is the model the conveyor owns — organisation, work, decisions, programme cadence, architecture, tools and measurement — together with the rows, contracts and gates that make each one executable. The context is the first tenant `nonagentic`, industry `software`, with AHTAPol and w2v as separate tenants and industries (D60), and with the delivery slices T0 to T19F as the work that carries the model into the estate.

## Affected organisation

The programme owner and sponsor decides and chairs the Architecture Board; the programme architect authors under the #526 delegation; the Board approves contracts and artefacts. The first departments are delivery, verification, operations, project office and improvement, and their jobs are the first positions the model must staff — conveyor maintenance first, then feature delivery, then operations (§4.6). Development projects act as the system's own capacity to change its substrate, and the agent platform is a front end whose users reach the same work over MCP. Independent reviewers and the public read the published design.

## Affected systems

The conveyor application is one binary on port 8930 with no new port (V2 adds tables and actions), live on 3 pods with `/health` and `/health/ready` 200 on the 2026-11-10 deploy record. laya answers on :9210 behind a Jev-compatible bridge. strata_ingest and strata_rag hold knowledge packs and one cold digest per card. MinIO holds bytes directly under tenant prefixes, with no artifact_service or storage-api dependency. The agent platform reaches the conveyor over `/mcp`; billing_service remains the charging system the metering reconciles to.
