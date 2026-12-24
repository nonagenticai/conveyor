---
document_id: "01a2759a-2fba-72f4-9319-83f679353fa4"
version: 1
title: "Architecture Analysis — T11"
project: "T11"
unit: "T11"
category: "architecture-analysis"
published_at: "2026-12-14T17:45:26.744376+00:00"
---

# Architecture Analysis — T11

## Current state

Section 12 defines T11 as metrics, metering and maturity: flow, quality, cost and governance metrics; C0–C5 thresholds calibrated from real run/approval data and stored as configuration; metering roll-ups at tenant, department, programme, project and job; drill-down to run, step and call; and billing reconciliation. The slice is continuous rather than a fixed position in the chain, because every other slice produces the rows it reads. The gate has four executable properties: every metric and metering level recomputes from rows; the reconciliation with `billing_service` is exact or opens an incident; a C0–C5 level changes only when measured evidence crosses its recorded threshold; and a gate that never refused is flagged.

## Options considered

Metrics are computed read models over rows, never stored opinions, and C0–C5 thresholds are calibrated from real run/approval data and stored as configuration rather than hard-coded (D37). Metering is fine-grained at every organisational level and drills down to the individual call, with cost derived at read time from the ledgers while `billing_service` remains the charging system the conveyor reconciles to (D52). The alternative — a stored score or a hard-coded threshold — is rejected because it cannot be recomputed after the fact and would make a maturity level an assertion. An exact reconciliation or an incident, rather than a tolerance, is the chosen failure semantics, so a divergence is visible rather than rounded away.

## Risks

An unrecomputable metric is the first risk, so the gate recomputes every metric and every metering level from rows. A divergence between the conveyor's metering and `billing_service` must open an incident rather than drift, and the check is the exact reconciliation at every level. A threshold that changes without new evidence would make maturity an opinion, so a C0–C5 level may move only when measured evidence crosses its recorded threshold. Governance theatre is the fourth risk: a gate that never refuses anything is flagged as broken, not healthy (R5), and the never-refused flag is part of the gate. The four checks are the gate's own properties, so a missing one is a visible failure rather than a reporting choice.

## Dependency map

Section 12 marks T11 continuous, so it has no blocking predecessor and no slice is ordered after it; it reads the rows the spine and the roles produce and back-fills each level as the producing slice lands. T12 (the one organisation loop) is after all slices, so its acceptance is the first end-to-end proof that T11's numbers recompute across the loop. T18's live acceptance waits on T11 among its owning slices, so the real UI cannot claim a metering destination before the derivation exists. The direction is producer → T11 → T12/T18: T11 never writes a fact, and `billing_service` stays external as the charging system.

Sources: docs/SPEC_V2.md (§12, §14, §15.1)
