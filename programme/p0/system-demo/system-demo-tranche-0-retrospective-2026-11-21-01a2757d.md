---
document_id: "01a2757d-eab8-7555-ac5e-06c2ae9b8532"
version: 1
title: "System demo — tranche 0 (retrospective, 2026-11-21)"
project: "P0"
unit: "tranche-0"
category: "system-demo"
published_at: "2026-12-14T17:04:23.079775+00:00"
---

# System demo — tranche 0 (retrospective, 2026-11-21)

## Demonstrated
The seven tranche-0 deliverables, each with its acceptance manifest run: P0's programme definition set, PLATFORM's standing record, DESIGN-PUBLISH's pack, SPEC-V2's specification, S00's usage inventory, S01's UI-stack decision record and T0's model and contracts.

## Evidence
`acceptance/programme/<KEY>.toml` run by `scripts/verify-project.py` at the branch SHA: all seven green (P0 15/15, PLATFORM 6/6, DESIGN-PUBLISH 11/11, SPEC-V2 11/11, S00 11/11, S01 12/12, T0 11/11). The per-project runs are in `docs/evidence/rework/<KEY>.json`.

## Credits
One demo credit per accepted deliverable: P0's programme definition set, PLATFORM's standing record, and the five batch deliverables. Every credit carries the deliverable's evidence refs; no demo, no credit.

## Findings
The demo exposed that the frozen public pack understated the live record by five P0s; the pack is republished from a fresh snapshot at U7, not from the frozen one.
