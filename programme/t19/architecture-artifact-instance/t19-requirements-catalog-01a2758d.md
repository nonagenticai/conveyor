---
document_id: "01a2758d-36c2-72a3-80be-2faed4bae083"
version: 1
title: "T19 — Requirements catalog"
project: "T19"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:45.198822+00:00"
---

# T19 — Requirements catalog

## Metadata

Type catalog; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1; artefact 01a20cde-371c-7d85-ae2d-780453958bef, status approved; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Entries

Twelve requirements carry the slice. R-01 to R-06 fix policy, convening, agenda, attendance, positions and the decision arithmetic; R-07 and R-08 dispose of outcomes and minutes; R-09 and R-10 carry the human seat and the metering; R-11 is the console destination; R-12 states the refusals that keep the design honest. Each functional requirement names the suite that verifies it in the plan, from meetings_policy through meetings_console, and the console adds the Playwright spec meetings.spec.ts.

## Links

Derives from SPEC_V2 §6.8, the T19 row at §12, the D66 decision, and docs/plans/T19-decision-forums.md §3–§7. The acceptance gate is acceptance/programme/T19.toml, and the requirements are consistent with the live delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e.

## Document

The catalog is the requirement baseline for the slice, not a design. It states what must be true and leaves the schema, the SQL and the HTTP shapes to the solution concept and the data entity catalog. The non-functional row is a set of refusals: any implementation that adds a chat table, a transcript store, a calendar write path, a second decision store or an LLM that invents a position fails R-12 regardless of its other behaviour.
