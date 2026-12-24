---
document_id: "01a2758d-3430-72d7-9c6c-e9cfb299b4a1"
version: 1
title: "T19 — Drivers, goals and objectives"
project: "T19"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:44.718440+00:00"
---

# T19 — Drivers, goals and objectives

## Metadata

Type catalog; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1; artefact 01a20cde-0f97-7f74-afd8-7cd74e0990e3, status approved; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Entries

The catalog states two drivers, two goals and five objectives. D1 and D2 explain why a decision needs its deliberation: the trade-offs between departments, the conditions attached, the dissent and the commitments given. G1 and G2 fix the shape of the answer — a meeting is a card, agenda items resolve approvals, and the outcome is arithmetic over typed positions under the stricter policy. O1 to O5 are the observable objectives: per-seat approval_decision rows with via='meeting', inquorate deferral, immutable meeting_type versions, the owner deciding live and asynchronously, and a forum with no decision being flagged.

## Links

Derives from SPEC_V2 §6.8 and decision D66, with the slice row at §12 and the gate at acceptance/programme/T19.toml. The plan docs/plans/T19-decision-forums.md §1–§4 elaborates the model, and the live SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b is the Phase-A counterpart.

## Document

The catalog is deliberately short: it fixes the chain from driver to observable objective and refuses every adjacent goal the slice does not take. There is no chat objective, no transcript store, no calendar dependency and no LLM that selects, decides or infers. Each objective names the row a reviewer can query, so a future review can test the goal without re-reading the plan.
