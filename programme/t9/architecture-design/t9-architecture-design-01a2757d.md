---
document_id: "01a2757d-7af3-74d6-9325-73b61fe543cf"
version: 1
title: "T9 — Architecture design"
project: "T9"
unit: "#387"
category: "architecture-design"
published_at: "2026-12-14T17:03:50.427005+00:00"
---

# Architecture design — T9 TOGAF ADM capability (retrospective, 2026-11-24)

## Context and boundary

This design owns the ADM capability inside conveyor: typed artefacts selected by phase and plateau, the phase contract lifecycle, compliance reviews and waivers, the Architecture Board and governance, and dated maturity and skills baselines, with the surface declared at `/design/adm` in the SPEC_V2 capability table and expected `adm.spec.ts`. It must not duplicate the artefact standard into a second repository, must not invent a parallel status source (the precedence is GitHub issue state, then measured coverage, then plan frontmatter), and must not revive the superseded SoAW 01a1f2c2-0e1a-787f-9011-46b424d1ec71. It fits the blueprint as the architecture row over the `architecture_artifact`, contract, review and baseline tables, with the seven approved A–D artefacts as its Phase A–D evidence and the live SoAW 01a2023e-4e59-75ad-b2ab-fd7d014511d2 and delivery contract 01a20280-25ea-759d-8f96-51980017b97e as its live phase contracts.

## Aggregates, tables and actions

The aggregates are `architecture_artifact`, the typed parent whose `artifact_kind` is catalog, matrix or diagram, whose phase is a–h, whose plateau is psa or hld, and whose entries are `architecture_artifact_entry` rows carrying axis_a, axis_b, value and position; an approved artefact is immutable and a supersede writes version 2. The contract aggregate carries kind statement_of_architecture_work (Phase A) or delivery_contract (Phase F) with a live or superseded state, keeping supersession as an edge. The review aggregate records exactly one level, the baseline aggregate holds the scope baseline 01a20280-71de-7b06-9086-ae0158bfd36f, and the register aggregate holds risk, issue, assumption, dependency and benefit rows. The actions are `architecture.artifacts_list`, `architecture.artifacts_create`, `architecture.artifacts_entries` and `architecture.artifacts_link`, plus the contract, review and publication actions; every table is tenant-scoped on PostgreSQL 18 with ENABLE and FORCE ROW LEVEL SECURITY, and the invariants are proven by `a_catalog_is_queryable_rows`, `an_approved_artefact_is_immutable` and `reuse_is_searchable_across_plateaus` in `crates/api/tests/architecture_artifacts.rs`.

## Decisions

The first decision is typed artefact rows over a document library: a library cannot be queried, gated or reused across plateaus, so every artefact names kind, phase, plateau, owner, reviewer, version and the document or contract it sits under. The profile row 01a1f2c1-14c1-74c5-a078-eef117c4f82c records the board decision that adopted the profile and the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa, and the principles catalogue 01a1f2dc-db53-7729-b0f1-686bcf81a1e4 records the adopted principles. The second is a gate that closes only on the approved mandatory set plus a live contract: a draft artefact therefore refuses the advance and names the artefact, and a contract change re-opens the gate. The third is one compliance level per review and a waiver that names its owner and review date, with the waiver 01a1f2e0-d72c-776e-b137-a48ad1560663 carrying both. The fourth is that a Phase H review produces exactly one change or kata, giving the review a stopping point. The retrospective re-close itself is decided in the closure review .

## Acceptance

The acceptance is the gate in the project meta, judged against the record: the seven A–D artefacts 01a2027e-b3fc-7af8-a4d2-53e0ba2cca67, 01a2027e-e784-7a23-9098-ca96a7610047, 01a2027f-1a9a-78d0-bddb-1f7d1898d3f8, 01a2027f-4e4b-72dc-88de-d3ae876995c3, 01a2027f-835a-7682-922b-a5ed89a1c39e, 01a2027f-b71a-753f-adec-3d7c8185de80 and 01a2027f-e9b2-7af9-9758-acc4947a9122 are approved; the Statement of Architecture Work 01a2023e-4e59-75ad-b2ab-fd7d014511d2 and the delivery contract 01a20280-25ea-759d-8f96-51980017b97e are live; the scope baseline 01a20280-71de-7b06-9086-ae0158bfd36f is taken; and each of the three reviews records one level, compliant. The scenarios are the meta gate's own: a phase missing a mandatory artefact is refused, a delivery project without a live contract is refused at design, a waiver names its owner and review date, and an H review yields one change or kata. The pack's check is `python3 scripts/rework-content-check.py --project T9 --content docs/evidence/rework/tranche-4/rework-content-T9.json --snapshot <snapshot> --wsjf 10,13,10,8 --closes false`. Verify: `adm.spec.ts` on `/design/adm` is named by SPEC_V2 and is not run by this pack, so runtime acceptance is not claimed.

## Architecture artefacts

The seven typed artefacts this design produces cover phases A–D at plateaus psa and hld. The Stakeholder Map 01a2027e-b3fc-7af8-a4d2-53e0ba2cca67 is a matrix at Phase A on psa; the Driver/Goal/Objective Catalog 01a2027e-e784-7a23-9098-ca96a7610047, the Requirements Catalog 01a2027f-1a9a-78d0-bddb-1f7d1898d3f8 and the Solution Concept Diagram 01a2027f-4e4b-72dc-88de-d3ae876995c3 are the remaining Phase A psa artefacts, the last as a diagram; the Business Capability Map 01a2027f-835a-7682-922b-a5ed89a1c39e is a diagram at Phase B on hld; the Data Entity/Data Component Catalog 01a2027f-b71a-753f-adec-3d7c8185de80 is a catalog at Phase C on hld; and the Technology Standards Catalog 01a2027f-e9b2-7af9-9758-acc4947a9122 is a catalog at Phase D on hld. They sit over the Preliminary publications — the principles 01a1f2dc-db53-7729-b0f1-686bcf81a1e4, the profile 01a1f2dd-0583-73fe-a8b5-7d1166116f4a, the artefact standard 01a1f2dd-1e74-77e9-8b11-1ab87a0db7fa and the principles catalogue 01a1f2dd-3623-701c-b0ba-169d83d7907a — and their entries are queryable rows, with one declared edge: the Stakeholder Map depends on the Business Capability Map.
