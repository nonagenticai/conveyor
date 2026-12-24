---
document_id: "01a27594-6735-732f-911d-263304086939"
version: 1
title: "Architecture Requirement Catalogue — SPEC-V2 (retrospective, 2026-11-26)"
project: "SPEC-V2"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:44:14.534375+00:00"
---

## Metadata

Retrospective catalogue artefact for SPEC-V2, authored 2026-11-26 from the facts brief, the plan and the rework note. Phase h, plateau hld, kind catalog. Owner: the programme architect under delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer: the Architecture Board.

## Entries

The catalogue carries seven architecture requirements. AR1 to AR4 and AR6 to AR7 are constraints: one record per fact, no LLM transition path, tenant configuration over code, no speculative aggregate, gates that the system cannot change, and every artefact a typed row with entries and typed links. AR5 is a condition: the system fails closed on missing configuration. Each row names the principle and the enforcement the plan states.

## Links

The artefact carries two typed edges: Requirements catalog — SPEC-V2 (retrospective, 2026-11-21) as derivation and Architecture Change Request Catalogue — SPEC-V2 (retrospective, 2026-11-26) as dependency. Every edge names another artefact of this pack, so the set has no orphan.

## Document

Purpose: state the requirements that constrain the architecture itself, and their types. Scope: P1, P2, P8, P10, P11, D34, D40, D50 and D63 as §3, §7.1, §8.1, §9.3 and §10.1 state them. Authored retrospectively on 2026-11-26; the requirements are typed with the four standard types, and each names the refusal or the review rule that would make it fail, so none is a statement of intent.
