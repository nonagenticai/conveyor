---
document_id: "01a2758d-5a50-724c-aaa7-b2293a60accb"
version: 1
title: "Requirements Catalog — S10 Copilot / AG-UI (Phase A)"
project: "S10"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:35:38.559506+00:00"
---

# Requirements Catalog — S10 Copilot / AG-UI (Phase A)

## Metadata

Type catalog; phase A; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-27; project S10; tranche 6; retrospective under the standing delegation. Each requirement maps to a named suite in the tree; the plan's section 7 property table is the source for the gate properties, and the extra rows record suites that the build order does not name.

## Entries

Sixteen requirements: the scripted session, surface equality and omission, the one-pending-proposal rule, approval-gated execution, the destructive target binding, crash and reconnect replay, the reaper, router outage, bounded retry, the round cap, truncation, malformed arguments, the coverage gate, recipe identity and ledger, and AG-UI wire parity. Each row names a file that exists at the snapshot; the identity rows belong to S16 W7 work carried under the copilot prefix and are recorded as they are, not re-scoped to S10.

## Links

Derives from the Driver/Goal/Objective Catalog and is realized by the Solution Concept Diagram. The plan's section 7 properties supply R-1 to R-9 and R-14; the seven extra suites were added after the plan and are recorded from the tree. The migration `migrations/0018_copilot.sql` supplies the table and index names the requirements exercise.

## Document

The catalog is published as an architecture-artifact-instance by the rework factory. It bridges the drivers and the tests: a reader can move from a driver to its requirement to the suite that proves it without relying on the plan's prose alone, and can see which suites grew beyond the plan's eight named files.
