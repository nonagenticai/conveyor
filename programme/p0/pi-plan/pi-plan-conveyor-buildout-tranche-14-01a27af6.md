---
document_id: "01a27af6-caef-705f-b649-3880a9773e9c"
version: 1
title: "PI Plan — conveyor buildout, tranche 14"
project: "P0"
unit: "tranche-14"
category: "pi-plan"
published_at: "2026-12-15T18:30:10.949739+00:00"
---

# PI plan — conveyor buildout, tranche 14

The programme increment carried by tranche 14: programme registration for the merqi consolidation increment (M0) and its dependent full capability design (M2, paused).

## Objectives

- Adopt M0's definition set at the tranche-14 end-of-tranche review; no M1–M7 unit is claimed before it.
- Keep M2 paused in tranche 14 pending M0's gate (M2 depends on M0).
- Record the tranche-14 end-of-tranche review decision `continue` (owner decision 2026-12-15), closing tranche 14 and authorising tranche 15.

## Plan

- M0 `01a249bc-6ac5-7a1d-afc3-1dca46207ebf` (active, tranche 14): Programme registration — merqi consolidation increment; plan `docs/plans/merqi/M0-programme-registration.md`; gate: definition set published and adopted at the tranche-14 review; no M1–M7 unit is claimed before it.
- M2 `01a260f9-567f-7bf9-a803-d62df315f434` (paused, tranche 14): Full capability design — content workspace and fabric orchestration; plan `docs/plans/merqi/M0/briefs/M2-target-architecture.md`; typed dependency on M0.

## WSJF order

- M0 is the first candidate: it gates every M1–M7 unit and carries the programme registration deliverable (definition set).
- M2 follows M0; it is paused and is not selected for delivery until M0's definition set is adopted.

## Capacity and WIP

- WIP at this increment: two tranche-14 projects (M0 active, M2 paused); placement of CODING-DRILL and WEBSITE-PROSPECTS in tranche 14 is recorded by the owner (2026-12-15).

## Evidence

- Live tranche 14 row `01a249bc-72b2-7dbc-9d64-14e3fb7f962e` — state `closed`, review `01a27956-49c7-70ef-96a9-f24b3e79e6a3` (`continue`, 2026-12-15T10:53:46Z), document `01a27955-12d1-739e-a0cb-12ec4b80819b`.
- Approved programme baselines: boundary `01a1fba9-d095-757c-91ed-afd21ecfa960`, governance `01a1fba9-9afd-72e3-b41b-dc4287153c35`, management `01a1fba9-308c-7cde-9d00-edb7f483f3af`.
- Owner decisions 2026-12-15 (#2487): tranche 14 review continue; CODING-DRILL and WEBSITE-PROSPECTS placed in tranche 14; one approved ADR per project.

## Dependencies

- M2 depends on M0 (`needs`).
- Both projects are in the conveyor buildout programme `01a1d039-0d24-7d16-ae52-4841e96ccfac`.

## Backlog refinement

- The tranche-14 refinement record is the item set above; M0's definition set adoption is the gate for the merqi M1–M7 backlog.
