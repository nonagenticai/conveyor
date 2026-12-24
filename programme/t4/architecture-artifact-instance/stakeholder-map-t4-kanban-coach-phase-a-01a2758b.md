---
document_id: "01a2758b-4e8e-77e4-a210-f7d0923aa038"
version: 1
title: "Stakeholder Map — T4 Kanban coach (Phase A)"
project: "T4"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:38:51.485455+00:00"
---

# Stakeholder Map — T4 Kanban coach (Phase A)

## Metadata

Type matrix; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-33a0-76d6-acd6-57365a79dd10; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Entries

Nine stakeholders on the influence/interest/engagement axes. The sponsoring group decides the tranche and the exit criteria; the SRO is accountable; the programme architect is responsible for the slice and the pack; the Architecture Board approves the set and the contract. conveyor-approver supplies the live non_conformant review that this retrospective carries forward rather than overwrites. Board users and runtime operators consume the one-card rule and the coach.window policy; the T5 kata owners receive systemic-class katas; the coach agent is told, by its allowed_actions, that it diagnoses but never chooses the remedy.

## Links

Derives from SPEC_V2 §12's T4 row and the delivery plan's dependency line (T4 after T3), the coach policy in `crates/actions/src/coach.rs` and the kata hand-off in `crates/actions/src/kata.rs`. Realizes the Phase A stakeholder view for the tranche-4 retrospective; reuses the programme roles already recorded in the conveyor buildout.

## Document

The map records who is engaged for the rework and what each receives. It does not claim that any stakeholder accepted the gate at the snapshot: `docs/evidence/rework/T4.json` is red, with the charter check failing on the `CONVEYOR_SSH_KEY` transport and four P0/P1 governance checks outstanding.
