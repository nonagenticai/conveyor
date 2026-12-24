---
document_id: "01a275ad-5453-716e-a116-bbc72417549f"
version: 1
title: "Project registers — P0 programme definition"
project: "P0"
unit: ""
category: "project-registers"
published_at: "2026-12-14T17:54:22.615018+00:00"
---

# Project Registers

## Risks

The register holds no risk row for P0 today; the programme-level risks are recorded in the programme risk register (`programme-risk-register`, published under P0). Explicit absence is recorded here rather than a fabricated row. The project-scoped risk section therefore stays empty, and the programme risk register at the named reference is the source for the programme-level risks.

## Issues

One row: `schema probe — delete me` — a leftover probe from the schema work, not a programme issue. It is named here so the record is honest about it; the rework should remove it rather than count it. No other issue row is recorded for P0 in this register.

## Assumptions

No assumption rows are recorded for P0. The tranche-0 review records the programme's assumptions at programme level. This register therefore records an explicit absence at project level: the assumptions are held by the tranche-0 review at programme level rather than duplicated here.

## Dependencies

`meta.depends_on` is empty: P0 is the definition root, and later tranches depend on it, not the reverse. P0 therefore has no upstream dependency edge recorded, and the dependency direction runs from later tranches to P0 as the definition root.

## Benefits

The benefit profiles and the benefits map are published under P0 (`benefit-profile` ×6, `benefits-map`, `benefits-registry`, `benefits-strategy`); the measured baselines and transitions are the U6 unit's (#853) scope, not this document's. The published benefit artefacts are therefore recorded here without claiming their measured baselines or transitions.

## Changes

Ten change rows are recorded, each an immutable request on the approved scope baseline: re-baselining tranches 9–13 to management baseline v2; recording the six benefit profile baselines and six field groups; seeding and re-keying the architecture decision register; completing the benefit records; accepting the conformance baseline at output standard v4; re-accepting it after the tranche-3 review; re-basing the evidence ratchet; re-baselining the conformance ledger at the tranche-4 exit; and re-baselining it at B8's benefit closures.
