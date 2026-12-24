---
document_id: "01a275a9-f2f7-739b-818d-eb83523d15da"
version: 1
title: "Evidence — PLATFORM (retrospective, 2026-11-21)"
project: "PLATFORM"
unit: "PLATFORM"
category: "evidence"
published_at: "2026-12-14T17:50:16.767104+00:00"
---

# Evidence — PLATFORM

## Claim

The four platform capabilities the programme depends on are recorded, and its work packages carry the four WSJF inputs. This evidence row covers the PLATFORM unit: the platform capabilities named in the standing charter and the project baseline, with each work package carrying its business value, time criticality, risk reduction and job size.

## Evidence

The project baseline's four work packages (CI and runners; registry and ingress; Postgres primary, backups and restore; shared workflows and archetypes) and the standing charter. Those four work packages name the platform capabilities the programme depends on, and the baseline records the four WSJF inputs on each of them.

## Verification

`acceptance/programme/PLATFORM.toml`: 6 checks, 0 failures at the branch SHA (project, baseline, charter, PI cadence, WSJF, demo credit). The six checks cover the project row, the baseline, the charter, the PI cadence, WSJF and demo credit, and they pass with zero failures at the branch SHA.

## Links

Issue #526 records the unit; the estate tables in the parent `CLAUDE.md` describe the platform context behind the four work packages (CI and runners; registry and ingress; Postgres primary, backups and restore; shared workflows and archetypes) and the standing charter.

## Gap

The CI archetype rebuild is #17 and is not part of this row. Otherwise no gap is recorded for the PLATFORM evidence row: the acceptance manifest reports 6 checks and 0 failures at the branch SHA, and #17 is tracked separately as the CI archetype rebuild.
