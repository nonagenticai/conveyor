---
document_id: "01a27598-4e39-7449-a878-d3f4d10526f8"
version: 1
title: "Business Capability Map — S14 Cutover (Phase B)"
project: "S14"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:42:33.941904+00:00"
---

# Business Capability Map — S14 Cutover (Phase B)

## Metadata

Type: capability map. Version 1, retrospective at tranche 11 (2026-11-28). Owner: the programme architect; reviewer: the Architecture Board. Phase B, HLD plateau, project S14.

## Entries

Two capabilities: cutover (replace the legacy surface with one native service, proved by the native harness and the parity map) and rollback (return to the last digest in bounded time, proved by the runbook and its rehearsal). Everything else the cutover touched is a process, not a capability.

## Links

Depends on the Data Entity Catalog: the capability's state lives in the programme's own rows, and the catalogue names which rows a cutover and a rollback must not lose.

## Document

The map is the boundary between what the project delivered and what later projects own. The rollback capability is the one the programme's risk register reads, because an unrehearsed rollback is the largest single failure mode the cutover carried.
