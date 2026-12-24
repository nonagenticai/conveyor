---
document_id: "01a2757d-ff1b-76f2-a5fa-55e234556e0b"
version: 1
title: "PI objectives — tranche 1 (retrospective)"
project: "P0"
unit: "tranche-1"
category: "pi-objectives"
published_at: "2026-12-14T17:04:24.349620+00:00"
---

# PI objectives — tranche 1 (retrospective)

**Period:** `tranche-1` · **Retrospective record written 2026-11-21.**

## Objectives

| # | Objective | Project |
|---|---|---|
| 1 | The workspace runs with forced RLS, auth, a fail-closed licence gate and a fenced job runner | S02 |
| 2 | The plan spine exists as rows and recomputes | T1 |
| 3 | Metrics and metering are computed from rows, never stored opinions | T11 |

## Business value

Planned and actual value are integers on the SAFe 0–10 scale. They are retrospective assessments,
not benefit measurements; measured benefits, including token spend per accepted deliverable, are
U6's unit.

| # | Objective | Planned BV | Actual BV | Why the actual is what it is |
|---|---|---:|---:|---|
| 1 | S02 workspace skeleton | 8 | 6 | the lease and recovery proof is outstanding (issue #2); the tranche carried it forward rather than counting it delivered |
| 2 | T1 plan spine | 8 | 8 | the spine exists as rows and recomputes; issue #72 closed |
| 3 | T11 metrics and metering | 5 | 5 | the read models compute from rows; issues #84 and #458 closed |

## Measurement

| # | Judged by |
|---|---|
| 1 | `acceptance/programme/S02.toml` on a fresh live snapshot; the plan's §5 deliverables present in the tree |
| 2 | `acceptance/programme/T1.toml`; the spine tables and actions in the compiled registry |
| 3 | `acceptance/programme/T11.toml`; the measure read model and the actions that feed it |

## Evidence

| # | Evidence |
|---|---|
| 1 | the 11 platform tables in `migrations/0001_platform.sql`; the compiled actions; issue #2 open |
| 2 | issue #72 closed; the spine tables and actions in `docs/design/data/actions.json`; coverage measured `built` |
| 3 | issues #84 and #458 closed; coverage measured `built`; the measure projection in the published snapshot |

## Risks

| Risk | Effect | Mitigation |
|---|---|---|
| S02's #2 proof never lands | the skeleton's lease safety stays unproven | S02 stays active; the open issue is the record |
| Retrospective business values are judgement | the assessment is not reproducible from measurement | they are stated as assessments; U6 measures the real benefits |
