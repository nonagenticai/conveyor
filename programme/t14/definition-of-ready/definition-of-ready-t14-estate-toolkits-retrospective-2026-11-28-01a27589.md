---
document_id: "01a27589-13b8-735f-9000-6e33ea91f0e7"
version: 1
title: "Definition of ready — T14 Estate toolkits (retrospective, 2026-11-28)"
project: "T14"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:32:18.642841+00:00"
---

# Definition of ready — T14 Estate toolkits (retrospective, 2026-11-28)

## Independent

The slice lands on T13's tool platform. Its typed dependencies are T13 (the tool family, the broker, the effect classes and the credential profiles) and P0 (the standing delegation and the accepted close-in-unauthorised-tranche exception `01a1fbad-8c5f-7086-b569-28e8f0cf6fac`); no other unit's files are touched. The 2026-11-28 rework changes only T14's content pack, `acceptance/programme/T14.toml` and T14's record rows on the #854 lane.

## Negotiable

The outcome is fixed by the four gate clauses in the SPEC_V2 §12 T14 row; the import list, the draft intake and the receipt layout were settled at delivery and are recorded in the closure rather than renegotiated here. The pack's prose and the sequence of record acts are settled at delivery.

## Valuable

The slice removes the named gap: 14 live v4 packages on T14 (four delivery documents, project-brief and evidence, the WBS and the scope-baseline/change-control rows, the contract and its Phase-G review, the registers and architecture-artifact partials, and the mandatory artefact set), and it makes the governed-estate claim auditable — every published toolkit has a probe and one live call, and every call leaves one `tool_call` row.

## Estimable

The baseline is `main@e9628d61a`; the acceptance instrument is `acceptance/programme/T14.toml`; the work is the 14 packages the live audit derives; the WSJF inputs are business value 10, time criticality 9, risk reduction 10, job size 8, recorded in the tranche-4 refinement cadence `01a202a2-2705-7392-a2d1-03ca2b3a174e`. Every file the work touches is named in this pack.

## Small

One project, one content pack, one slice of the #854 lane; the other nine tranche-4 members, the two code findings and the tranche review remain outside this slice. The pack is one JSON file plus the authored bodies; the record acts are the one factory run.

## Testable

Every scenario in the user-stories and acceptance-criteria documents carries a verify: `verify-project.py --project T14`, the checked-in receipts, the three Rust tests, and the live closure review. The close gate's own checks are the manifest's fifteen `gate_checks`; each has a named instrument, and none is a prose assertion.

## Dependencies

- blocked-by T13 — the `tool`/`toolkit`/`tool_binding`/`tool_call` family, the broker `tools.call`, effect classes and credential profiles.
- blocked-by P0 — the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` and the accepted exception `01a1fbad-8c5f-7086-b569-28e8f0cf6fac` under which the retrospective runs.
- related T15 — tool authoring and BYO; not a blocker.
- related the retirement loop — the zero-use report is its input (#558's provenance gate).
- Issue 561 (research and Lean wave) is closed per the live closure's unit list.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
