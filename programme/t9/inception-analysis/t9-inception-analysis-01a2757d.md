---
document_id: "01a2757d-78c1-733f-bbee-0d2c00e28726"
version: 1
title: "T9 — Inception analysis"
project: "T9"
unit: "#387"
category: "inception-analysis"
published_at: "2026-12-14T17:03:49.197073+00:00"
---

# Inception analysis — T9 TOGAF ADM capability (retrospective, 2026-11-24)

## Current state

At the 2026-11-24 snapshot the TOGAF ADM capability is record, not greenfield. Project 01a1d039-0d35-7bd1-945d-cea12c5dfd6d (T9) is closed at version 15 with `meta.measured_status: built`, `meta.plan_status: draft` and `meta.viability: rework`, and it carries seven approved A–D artefacts, three contract rows, three compliant reviews, the scope baseline 01a20280-71de-7b06-9086-ae0158bfd36f and twenty-four published outputs. The typed repository is already held by `crates/api/tests/architecture_artifacts.rs::a_catalog_is_queryable_rows`, `::an_approved_artefact_is_immutable` and `::reuse_is_searchable_across_plateaus`, and the tailored profile by `crates/api/tests/architecture_capability.rs::the_profile_names_the_mandatory_set`. What the pack lacks is authored prose for five of the twelve declared output categories; this retrospective supplies the inception analysis, architecture design, principles, tailored profile and artefact standard from those rows.

## Reuse sources

Reuse inside the repository comes first: the seven approved artefacts (Stakeholder Map 01a2027e-b3fc-7af8-a4d2-53e0ba2cca67, Driver/Goal/Objective Catalog 01a2027e-e784-7a23-9098-ca96a7610047, Requirements Catalog 01a2027f-1a9a-78d0-bddb-1f7d1898d3f8, Solution Concept Diagram 01a2027f-4e4b-72dc-88de-d3ae876995c3, Business Capability Map 01a2027f-835a-7682-922b-a5ed89a1c39e, Data Entity/Data Component Catalog 01a2027f-b71a-753f-adec-3d7c8185de80 and Technology Standards Catalog 01a2027f-e9b2-7af9-9758-acc4947a9122) answer whether the prose can cite existing rows instead of minting new ones. The Preliminary publications — principles 01a1f2dc-db53-7729-b0f1-686bcf81a1e4, tailored profile 01a1f2dd-0583-73fe-a8b5-7d1166116f4a and artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa — answer which rules are already adopted, so the pack must restate them in substance rather than invent alternatives. The rulebook `seed/output-standard.json` answers which sections each category requires. The live Statement of Architecture Work 01a2023e-4e59-75ad-b2ab-fd7d014511d2, the delivery contract 01a20280-25ea-759d-8f96-51980017b97e, the scope baseline and the three compliant reviews answer what evidence fixes the acceptance.

## Build vs reuse

The decision per candidate is to reuse the record and build only the missing documents. The record's artefact, contract, review, baseline and publication ids are reused verbatim; no artefact row is re-created and no UUID is minted, because the checker refuses an id that appears nowhere in the snapshot. The section structure is reused from `seed/output-standard.json` rather than invented. The proof is reused from the existing `architecture_artifacts.rs` and `architecture_capability.rs` tests rather than re-derived, and runtime acceptance of the `/design/adm` surface through `adm.spec.ts` stays unclaimed. The boundary is explicit: no second artefact repository, no parallel status source (precedence is GitHub issue state, then measured coverage, then plan frontmatter), and no revival of the superseded SoAW 01a1f2c2-0e1a-787f-9011-46b424d1ec71. The constraint is the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 and the tranche-4 authorisation 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce.

## Risks

The risk register carries T9-R1 (medium, review 2026-12-15, owner the programme architect conveyor-e2e): `meta.plan_status: draft` against `meta.measured_status: built` is never reconciled, and `docs/SPEC_V2.md#12` is a draft fragment rather than a standalone plan file. T9-R2 (high, review 2026-12-15, same owner) is that the phase gate's refusal is declared but has no measured runtime run of `/design/adm` or `adm.spec.ts`, so the refusals are proven only by record rows and tests. A third exposure is grounded in the tranche row 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce: its reviews list is empty and its `review_at` is null, so no tranche-level decision on T9 exists, and the Architecture Board's charter is recorded but no minutes are in the facts.
