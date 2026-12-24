---
document_id: "01a27592-07c9-75b6-a9f8-24465b28b0c1"
version: 1
title: "Requirements Catalog — S19 Eval Builder (Phase A)"
project: "S19"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:38:49.163868+00:00"
---

# Requirements Catalog — S19 Eval Builder (Phase A)

## Metadata

Type catalog; phase A; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S19; tranche 8; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the retrospective rework and does not attest contemporaneous intent.

## Entries

Eleven requirements, each the observable behind one numbered step of the plan's §7 gate. R-1 and R-2 are schema facts read from the ledger and the catalogue; R-3 to R-5 are the access rules that keep a held-out trace and an answer key unreachable; R-6 keeps resume honest; R-7 is a negative column count asserted in Rust so it can go red; R-8 and R-9 are the instrument's own controls; R-10 and R-11 are the surface rules. Each row names the suite the plan assigns, and the state records that these are the gate's planned checks at the snapshot.

## Links

Derives from the Driver/Goal/Objective Catalog and is realized by the Solution Concept Diagram. The source is `docs/plans/slices/S19-eval-builder.md` §7, whose twelve commands are the acceptance; the plan's §8 traps are the reason several requirements are phrased as refusals rather than as features. The requirement identifiers are local to this pack and do not claim a live requirement register.

## Document

The catalog is published as an architecture-artifact-instance by the rework factory. It is the bridge from driver to test: a reader can move from a driver through its requirement to the suite that would prove it, without reading the plan's prose first, and can see which requirements are access rules rather than behaviours.
