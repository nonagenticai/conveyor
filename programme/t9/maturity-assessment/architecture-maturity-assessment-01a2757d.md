---
document_id: "01a2757d-9d55-7587-9ca7-7be7054a5fa9"
version: 1
title: "Architecture maturity assessment"
project: "T9"
unit: "#387"
category: "maturity-assessment"
published_at: "2026-12-14T17:04:00.536796+00:00"
---

# Architecture maturity assessment — T9 TOGAF ADM capability (retrospective, 2026-11-24)

## Dimensions

The assessment covers the nine dimensions: architecture process, architecture development, business linkage, senior-management involvement, operating-unit participation, architecture communication, IT security, architecture governance, and IT investment and acquisition strategy. Each dimension is scored from 0 (none) to 5 (measured) with a stage, a date and evidence, and the schema refuses a missing dimension, proved by `crates/api/tests/architecture_capability.rs::a_maturity_assessment_needs_every_dimension`. The instrument is live in the architecture record; the question this document answers is what the record actually measures.

## Scores

The record holds two nine-dimension assessment groups dated 2026-11-19, both staged "under development (baseline 2026-11-19)": architecture process 3, IT security 3, senior management 3, architecture communication 2, architecture development 2, architecture governance 2, business linkage 2, investment strategy 2 and operating-unit participation 1. This rework does not run `architecture.maturity_assess` and claims no new score; the published page 01a1f2dd-74a7-739d-96e9-edc665a7b847 records that no score is claimed by the retrospective, and reporting nine fresh 0–5 numbers without a dated assessment would invent a receipt. The 2026-11-19 rows are the dated evidence an auditor can compare against.

## Baseline

The baseline for the next comparison is the dated 2026-11-19 state recorded above, and the published assessment page 01a1f2dd-74a7-739d-96e9-edc665a7b847 keeps P0's proposed MA-1 content — delivered by #122's A7 and marked proposed for P0 acceptance — as the programme-level proposal rather than converting it into an adopted measurement. The plan's starting-state table records that no maturity row existed when T9 was built, so the first Board-adopted assessment becomes the baseline the next review holds the capability to. No Board adoption of a maturity baseline is in the facts.

## Milestones

The milestones are the development plan the Board approves with a baseline: one dated target per dimension, held by a tranche review, with the `architecture.maturity_plan` action as the mechanism. No milestone row is claimed here because no baseline has been adopted and no target has a date. The open findings v1-p81-4 (a draft Board can govern and be approved with an empty charter) and v1-w2a-3 (profile adoption accepts any UUID as its board decision) bear on the body that must adopt the baseline, so resolving them precedes any milestone commitment.
