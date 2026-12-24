---
document_id: "01a2758f-a80e-7086-9135-283295277d99"
version: 1
title: "Technology Standards Catalog — S06c MCP Tasks (Phase D)"
project: "S06c"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:04.321798+00:00"
---

# Technology Standards Catalog — S06c MCP Tasks (Phase D)

## Metadata

Type catalog; phase D; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S06c; tranche 7; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the retrospective rework and does not attest contemporaneous intent.

## Entries

Three standards. The MCP task protocol as the wire contract, so a conforming client needs no bespoke knowledge. The compiled action registry as the single source of task-capable actions, because the serialised action list carries no flags. And the ownership rule that every failure is one error code, because a distinguishable refusal is an oracle.

## Links

Derives from the Data Entity catalog; realizes the technology half of the Solution Concept Diagram; reuses the `/mcp` transport and the rmcp crate the platform already ships rather than adding a client library. Each standard names the failure it prevents, so the catalogue is enforceable in review.

## Document

No new technology is introduced. The registry entry has already cost a session time: the old check grepped for `task_capable: true`, a flag that exists in neither the admin dump nor the committed action list, so it could never match and its zero-match run exited green. The standard records the compiled registry as the source so the mistake is not repeated.
