---
document_id: "01a2758c-c258-770c-99e4-fa76865b158f"
version: 1
title: "Requirements Catalog — T18 The real V2 UI (Phase A)"
project: "T18"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:10.304677+00:00"
---

# Requirements Catalog — T18 The real V2 UI (Phase A)

## Metadata

Type catalog; phase A; plateau psa; owner the T18 lane under the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a20c80-b734-748a-b299-879ea19be681; tranche 4 id 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The requirements are reconstructed from SPEC_V2 §10.5, the plan's scope and acceptance sections, ADR 0013 and the measured starting state; each carries an owner and a verification rather than an assertion.

## Entries

Ten requirements. R1 fixes the shell and nav gate; R2 makes the route table normative; R3 forbids a new backend surface; R4 fixes the four-state spec contract; R5 makes the coverage record honest; R6 bans production fixtures; R7 defines the honest wait; R8 fixes the L1–L4 delivery view and its spend rule; R9 names the T12 loop; R10 binds the whole to the action registry. R9 is explicitly not satisfied at this snapshot, and R2 is satisfied only in part because Tools and Architecture still render gates.

## Links

Derives from SPEC_V2 §10.5, §10.4 and §12 T18; docs/plans/T18-real-v2-ui.md §§3–8; docs/plans/T18/inception-analysis.md; docs/decisions/0013-real-v2-ui.md; and the action registry. Verifiers are apps/web/src/app.rs, apps/web/e2e/*.spec.ts, scripts/build-v2-coverage.py and acceptance/programme/T18.toml. Depends on the tranche-4 authorisation 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce and on the owning slices named in each requirement.

## Document

The document this catalog sits under is the T18 retrospective pack of 2026-11-24, published by scripts/rework-project.py, with acceptance/programme/T18.toml as the manifest that judges the §12 gate. The catalog is the trace from the charter's mandate to the destination contracts: every requirement names the route, screen, spec or instrument that can verify it, and the two open delivery units are recorded as unmet requirements rather than waived ones. Project id 01a20c80-b734-748a-b299-879ea19be681.
