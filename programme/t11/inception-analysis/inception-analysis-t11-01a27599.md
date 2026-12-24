---
document_id: "01a27599-f679-760a-b684-ef2aecb1b1a8"
version: 1
title: "Inception Analysis — T11"
project: "T11"
unit: "T11"
category: "inception-analysis"
published_at: "2026-12-14T17:45:11.147486+00:00"
---

# Inception Analysis — T11

## Current state

V1 already records the grain T11 computes from: `inference_call` with prompt identity and usage, `action_invocation`, `event`, `run`, `run_step`, `approval` and the tool-call ledger, with budgets enforced before the next call and cost a read-time derivation. What V1 does not have is the metric layer: no flow, quality, cost or governance read models; no C0–C5 thresholds as configuration; no roll-ups at department, programme, project or job level; and no drill-down to run, step and call. `billing_service` is live and rolls up tenant × day × project × actor × app × provider × model, and `licenses` holds entitlement rather than usage. T11 is continuous in the dependency line — it starts once the ledgers exist and is not a one-off gate.

## Reuse sources

The source rows named in the spec's metric families: `card`, `list`, `event` and `run` for flow (lead time, cycle time, queue time, block time, flow efficiency, WIP, throughput); `run`, `approval`, `eval*` and `benchmark*` for quality; `inference_call` for cost; `approval` and `audit_event` for governance (gate latency, approval rate, override rate, evidence completeness, never-refused gates); and `decision`, `inference_call` and `lesson` for knowledge. The metering levels reuse `inference_call`, `tool_call` and `run` at the base, then `job_binding`, `project`/`project_dependency`, `card`/`wbs_node` and `run_step` for attribution. `billing_service` is reused as the charging system: the conveyor reconciles to it and opens an incident on divergence, never a silent difference. `licenses` is entitlement, never usage. Budgets stay V1's: refused before the next call (`429`), never reported after the fact.

## Build vs reuse

Build computed read models over the rows, never stored opinions: the five metric families, the seven metering levels (tenant, department/industry, programme/portfolio, project, job, run, step/call) and the billing reconciliation. The C0–C5 maturity thresholds are calibrated from real run/approval data in T11 and stored as configuration (D37/D50/D52), so a level changes only when measured evidence crosses its recorded threshold, and a gate that never refused is flagged. The surface is the `metrics.*` family (`metrics.flow`, `metrics.job`, `metrics.usage`, `metrics.programme`, `metrics.maturity`, `metrics.reconcile`, `metrics.threshold_get`, `metrics.threshold_update`) with panels on Portfolio, Organisation and Measure and a drill-down from the run inspector. Do not build a second metering ledger, do not store cost as a column, and do not reimplement billing.

## Risks

- **Stored opinions drift**: a metric that is written diverges from its rows. First check: every metric and every metering level recomputes from rows and matches the read model.
- **Unattributed spend silently dropped**: a call belongs to run → card → project/programme → tenant, with job attribution from `job_binding_id`. First check: `caller_kind='other'` is reported separately, never dropped.
- **Cost rounded or stored**: money is derived at read time from the ledger and a pinned price version, while tokens are stored. First check: a price-version change moves the derived cost without a backfill.
- **Reconciliation tolerated as approximate**: `billing_service` remains the charging system. First check: the reconciliation is exact or opens an incident.
- **Threshold hard-coded**: a hard-coded C0–C5 value is a review finding (P11). First check: the threshold is a configuration row and a level change is refused unless the measured evidence crosses it.
- **Never-refused gates invisible**: governance theatre is a risk (R5). First check: the flag exists and appears in the governance metrics.
- **Budget overrun reported after the fact**: budgets are refused before the next call. First check: a run over budget receives `429` before the next call.

Sources: docs/SPEC_V2.md §12 (T11 row), §7.5, §10.1, §10.4, §14 (R5), §15.1 (D37, D50, D52)
