---
document_id: "01a2759a-86aa-77dc-b80d-e5491ae3eb3f"
version: 1
title: "Architecture Design — T11"
project: "T11"
unit: "T11"
category: "architecture-design"
published_at: "2026-12-14T17:45:52.500528+00:00"
---

# Architecture Design — T11

## Context and boundary
T11 is the continuous metrics, metering and maturity slice: flow, quality, cost and governance metrics; C0–C5 thresholds calibrated from real run/approval data and stored as configuration; metering roll-ups at tenant, department, programme, project and job; drill-down to run, step and call; and reconciliation with `billing_service`. It is continuous rather than fixed in §12's order because every other slice produces the rows it reads; T12's acceptance is the first end-to-end proof that its numbers recompute across the loop, and T18's live acceptance waits on it among the owning slices. The boundary is derivation, not fact: T11 never writes a fact, cost is derived at read time from `inference_call`/`tool_call`, and `billing_service` remains the charging system. The gate is that every metric and every metering level recomputes from rows; the reconciliation with `billing_service` is exact or opens an incident; a C0–C5 level changes only when measured evidence crosses its recorded threshold; and a gate that never refused is flagged.

## Aggregates, tables and actions
§12 names no new table for T11; its subject is the computed model over existing rows plus threshold configuration. The metric families and their sources are: flow (lead time, cycle time, queue time, block time, flow efficiency, WIP, throughput) over `card`, `list`, `event`, `run`; quality (first-pass yield, rework rate, defect escapes, eval score, benchmark delta) over `run`, `approval`, `eval*`, `benchmark*`; cost (tokens, cost per work package, cost per accepted artefact) over `inference_call`; governance (gate latency, approval rate, override rate, evidence completeness, never-refused gates) over `approval`, `audit_event`; and knowledge (pack hit rate, citation rate, readiness blocks, lesson promotion rate) over `decision`, `inference_call`, `lesson`. Metering is computed at call grain and presented at tenant, department/industry (via the binding's primary department), programme/portfolio, project, job, run and step/call, with attribution call → run → card → project → programme → tenant and an unattributed call reported separately, never dropped. The actions are `metrics.flow`, `metrics.job`, `metrics.usage`, `metrics.programme`, `metrics.maturity`, `metrics.reconcile`, `metrics.threshold_get` and `metrics.threshold_update`; the UI panels sit on Portfolio, Organisation and Measure, and the run inspector drills to step and tool call.

## Decisions
D37 makes metrics and C0–C5 maturity computed read models over rows, never stored opinions, with thresholds calibrated from real run/approval data in T11 and stored as configuration (D50), not hard-coded; a gate that never refused is flagged. D52 makes metering fine-grained at every organisational level, with cost derived at read time from the ledgers and `billing_service` remaining the charging system the conveyor reconciles to. The failure semantics are exact reconciliation or an incident, not a tolerance, so a divergence is visible rather than rounded away. The UI reads the same derivation the API serves and never recomputes cost from a stale cache. A metric that cannot be recomputed after the fact is rejected, because it would make a maturity level an assertion rather than evidence.

## Acceptance
The four gate properties are executable: every metric and every metering level recomputes from rows; the reconciliation with `billing_service` is exact or opens an incident; a C0–C5 level changes only when the measured evidence crosses its recorded threshold; and a gate that never refused is flagged. The risk register's governance-theatre check (R5) makes a never-refused gate a finding, not a healthy signal, and T12's end-to-end loop is the first proof that the numbers recompute across the whole organisation. The design records no separate local test command in §12; the gate's four checks are the acceptance.

## Architecture artefacts
The artefacts are the computed metric families, the metering roll-up and drill-down views, the C0–C5 threshold configuration and the reconciliation report; there is no new table or diagram in §12. The thresholds are configuration rows with a recorded calibration from run/approval data, and each maturity level is evidence-bound to the threshold it crossed. The design record is the derivation itself: source row → metric or metering level → displayed number, with the UI reading the API's derivation. No typed `architecture_artifact` row is named by §12 for T11.

Sources: docs/SPEC_V2.md §12, §7.5, §10.4, §14–§15.1
