---
document_id: "01a2758b-e20d-7163-864c-716ef1c8e016"
version: 1
title: "Architecture Analysis — T9 TOGAF ADM capability (retrospective, 2026-11-28)"
project: "T9"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:39:28.373810+00:00"
---

# Architecture Analysis — T9 TOGAF ADM capability (retrospective, 2026-11-28)

## Current state

The typed artefact repository, the phase-gated lifecycle, contracts, compliance and waivers, board and governance, maturity and skills, the architecture project type and the retrospective assembly. The data the design owns is catalogued in the Data Entity/Data Component Catalog: artefact, baseline, compliance review, contract, gate, output, project, tranche.

## Options considered

The Driver/Goal/Objective Catalog records the options the slice settled: D1 One typed artefact standard and repository; D2 An executable refusal at the gate; D3 Contracts carry a live or superseded state and an approval; D4 One level per review; D5 Every waiver names an owner and a review date; D6 Exactly one change or kata; D7 One stated precedence for status; D8 Dated assessments with named dimensions. The rejected alternative is consistently a second implementation — a second store, registry or write path — because the gate is read from the single record this slice already owns.

## Risks

- T9-R1: The plan fragment and the measured status are never reconciled — The row records meta.plan_status: draft against meta.measured_status: built, and the plan path docs/SPEC_V2.md#12 is a draft fragment rather than a standalone plan file; the charter, the evidence Gap and the Phase-G review all carry that difference as open rather than resolved. A reader can therefore mistake the draft plan for an accepted one.
- T9-R2: The phase gate's refusal is declared but has no measured runtime run — The gate in the project meta and the seven approved A–D artefacts are exercised in the record, but no runtime run of the /design/adm surface or of adm.spec.ts is in the facts, and the Business Capability Map records that no runtime run of the phase gates is recorded. A production phase could therefore pass a gate that has never refused anything outside this pack's checker.

## Dependency map

T1, T3, P0 → T9. T9 supplies: Sponsoring group; Architecture Board (conveyor-architecture-board); Programme architect (conveyor-e2e); Programme approver (conveyor-approver); Tranche-4 delivery teams. The typed dependency table is in the definition-of-ready document; the live `meta.depends_on` carries ['T1', 'T3', 'P0'].
