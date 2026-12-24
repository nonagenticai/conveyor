---
document_id: "01a275ad-5c10-70df-a46d-ce1eeb3114f5"
version: 1
title: "Project registers — P0"
project: "P0"
unit: ""
category: "project-registers"
published_at: "2026-12-14T17:54:24.743334+00:00"
---

# Project Registers — P0

## Risks

No risk row is recorded for P0 at project level. Explicit absence: the project's risks are recorded in the programme risk register, not at project level. The project-scoped register therefore holds no risk entries of its own, and the risk position for P0 is read from the programme risk register instead.

## Issues

The Issues register for P0 records one entry:

- schema probe — delete me

That single row is preserved here exactly as the live record carries it; no other issue row is listed against P0 in this section.

## Assumptions

No assumption row is recorded for P0. Explicit absence: the project's assumptions are carried by its plan (`docs/plans/P0-programme-definition.md`) and its tranche review. The project-scoped register therefore lists no assumption entries for P0; the assumptions are read from the named plan and the tranche review rather than duplicated here.

## Dependencies

None: `meta.depends_on` is empty and this project is a dependency root. P0 therefore has no upstream dependency edges recorded in the live register; it stands as a dependency root in the record. No upstream dependency edge is recorded for P0.

## Benefits

No benefit-link row is recorded against this project in `msp.benefit_links`. Explicit absence: the programme's benefits are recorded at programme level and measured by the benefits manager. The P0 register therefore holds no benefit-link entries of its own, and benefit measurement is held at programme level.

## Changes

The Changes register for P0 records ten entries:

- Re-baseline tranches 9–13 to the accepted management baseline v2
- Record the six benefit profile baselines and six field groups
- Seed the architecture decision register
- Re-key the architecture decision register to its grammar
- Complete the benefit records: B7 link, B7 conditions, and the baseline measurement fields
- Accept the conformance baseline at the output standard v4
- Re-accept the conformance baseline after the tranche-3 review
- Re-base the evidence ratchet to the live record's first truthful reading
- Re-baseline the conformance ledger at the tranche-4 exit
- Re-baseline the conformance ledger at B8's benefit closures

Each of the ten change rows is listed exactly as the live register carries it, and no other change rows are recorded in this section.
