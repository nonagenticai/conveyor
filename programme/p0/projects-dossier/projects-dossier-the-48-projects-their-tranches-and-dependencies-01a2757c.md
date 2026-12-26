---
document_id: "01a2757c-c3ce-7685-88ac-0bae5e2fae97"
version: 2
title: "Projects dossier — the projects, their tranches and dependencies (reconciled 2026-12-26)"
project: "P0"
unit: "P0"
category: "projects-dossier"
published_at: "2026-12-14T17:03:08.382068+00:00"
---

> **A2 reconciliation (2026-12-26).** Current record (reconciled 2026-12-26): 83 projects, 18 tranches, 13 benefit profiles. The figures below describe the 2026-11-22 retrospective snapshot (48 projects, 14 tranches, 7 benefit profiles) — the superseded historical baseline, not current; the definition seed carries 75 projects, 17 tranches and 12 benefit profiles.


# Projects dossier — P0 (reconciled 2026-12-26)

## Projects

**Current measured record (2026-12-25 snapshot, `docs/design/data/programme.json`,
`generated_at` 2026-12-25T10:10:40.957342+00:00): 83 projects** — the 75 rows of
`seed/programme.json` plus 8 snapshot-only rows (the five `ARCH-*` projects of tranche 17 and
three untranched rows), and **13 benefit profiles** in `msp.json` across **18 tranches**
(0–17). The superseded historical baseline (48-project / 14-tranche / 7-profile) is kept only as
history; the 2026-12-16 record stated 73 projects in 17 tranches with 13 benefit profiles. The
definition-set seed `seed/programme-definition.json` carries 75 projects, 17 tranches and 12
benefit profiles. This dossier states the current measured record and does not claim that a
project is built; status remains the coverage record and `seed/programme.json`.

Each project carries its declared outputs (`meta.expected_outputs` + `meta.closure_outputs`),
initial requirements, contribution to the blueprint and the risks affecting delivery. The A2
architecture truth pass mapped every seed project and the five `ARCH-*` projects to one primary
capability in `docs/plans/architecture/a2-trace-matrix.json`.

## Tranches and dependencies

The projects are grouped into the 18 tranches of the measured record (17 in the definition seed):
tranches 15 and 17 are `authorised`, the other 16 are `closed` in the snapshot (the 2026-12-25
audit records this as the state to be reset by the remediation record reset). The 203 dependency
rows are 175 typed `needs` edges and 28 untyped edges; 0 cycles. The dossier's dependency record
is the input the end-of-tranche review uses to decide whether a slip puts a benefit at risk.

## Resources and budget

The dossier carries each project's resource requirements and high-level budget as plan §3 item 6
requires. The record available on 2026-12-26 does not restate the monetary values, so this
retrospective reports the fields as defined in the dossier and the amounts as not repeated here.
No spend against those budgets is measured by P0.

## Delivery risks

The delivery risks are the dependencies on P0's acceptance, the T9 typed architecture rows (#81),
and the operational change each benefit needs before value appears. P0's own delivery risk was
the twenty-first output: the plan records that its closure gate refused to close while
`tranche-review` was unpublished, and that output was published on 2026-11-17 at 20:00:13.
