---
document_id: "01a2757b-e8ed-7680-9282-e7ee41c5309d"
version: 1
title: "Project brief template"
project: "P0"
unit: "P0"
category: "brief-template"
published_at: "2026-12-14T17:02:14.115569+00:00"
---

# Project brief template — P0 (retrospective, 2026-11-26)

## Mandatory fields
The template published on 2026-11-18 at 08:18:22 (`01a1e007-01fc-769b-a625-e1bcf0230257`) makes eight fields mandatory: Outcome, Boundary, Reuse sources, Inception units, Dependencies, Acceptance, Capabilities and Plan. Plan §4 defines each. The outcome is one sentence about what is true after the project; the boundary states what is out of scope and which existing surfaces must not be forked; dependencies are typed as blocked-by, acceptance-blocked-by, blocks or related.

## Inception units
Every delivery project's first two claims are `analysis` and `architecture`. Analysis inventories the code that already exists inside the repository, in the wider estate and upstream, with contract and licence constraints and the build-versus-reuse decision. Architecture is produced to the artefact standard of SPEC_V2 §8.1 and carries the typed artefacts its phase and plateau require. Both are published when accepted, and a project without both is an inception gap whose build units are not claimed.

## Plan
The final mandatory field links the slice or `S##` plan path, or the `T##` SPEC_V2 section, that the brief governs. P0's own plan is `docs/plans/P0-programme-definition.md`, and the template itself was issued by P0 under the tranche 0 definition set. What is measurable now is the published template. Whether tranche 1's briefs comply with it is tested by that tranche's acceptance, not by P0.
