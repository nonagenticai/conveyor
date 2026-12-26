---
document_id: "01a2757f-5593-730b-85f9-aba44b735659"
version: 1
title: "Programme Baselines — management, governance and boundary (retrospective, 2026-11-22)"
project: "P0"
unit: ""
category: "programme-baselines"
published_at: "2026-12-14T17:05:56.648259+00:00"
---

> **A2 reconciliation (2026-12-26).** Current record (reconciled 2026-12-26): 83 projects, 18 tranches, 13 benefit profiles. The figures below describe the 2026-11-22 retrospective snapshot (48 projects, 14 tranches, 7 benefit profiles) — the superseded historical baseline, not current; the definition seed carries 75 projects, 17 tranches and 12 benefit profiles.


# Programme Baselines — conveyor buildout

Programme Baselines for the conveyor buildout programme (standard MSP, §8.3). The record holds three baseline records, one per baseline kind, taken on 2026-11-21 by conveyor-e2e and approved by conveyor-approver. All three records capture the same programme snapshot: programme 01a1d039-0d24-7d16-ae52-4841e96ccfac ('conveyor buildout') with 48 projects and 14 tranches.

## Management baseline

The management baseline is record 01a1fba9-308c-7cde-9d00-edb7f483f3af, kind `management`, version 2, taken at 2026-11-21T01:12:11.15688+00:00 by conveyor-e2e (01a1e607-17d9-77d3-98d3-a43a87c4633d) and approved by conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545). The table records the baseline's identity and the composition of the snapshot it captured.

| Field | Value |
|---|---|
| Baseline record id | 01a1fba9-308c-7cde-9d00-edb7f483f3af |
| Kind | management |
| Version | 2 |
| Taken at | 2026-11-21T01:12:11.15688+00:00 |
| Taken by | conveyor-e2e (01a1e607-17d9-77d3-98d3-a43a87c4633d) |
| Approved by | conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545) |
| Programme | conveyor buildout (01a1d039-0d24-7d16-ae52-4841e96ccfac), status active, version 1 |
| Programme owner_user_id | not set (null) |
| Projects in snapshot | 48 — 30 closed, 17 active, 1 archived |
| Project type | it on 48 of 48 projects; phase_code set on 0 of 48 |
| Tranches in snapshot | 14, numbered 0–13 — 1 closed, 1 authorised, 12 planned |
| Tranche criteria | entry and exit criteria present on 14 of 14 tranches |

_Source: msp.json#/programme_baselines_

## Governance baseline

The governance baseline is record 01a1fba9-9afd-72e3-b41b-dc4287153c35, kind `governance`, version 2, taken at 2026-11-21T01:12:38.435315+00:00 by conveyor-e2e (01a1e607-17d9-77d3-98d3-a43a87c4633d) and approved by conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545). Its snapshot carries the same programme, 48 projects and 14 tranches; the tranche state and authorisation fields recorded in that snapshot are listed below.

| Tranche | State | Authorised at | Review at | Authorisation review id |
|---|---|---|---|---|
| 0 | closed | — | 2026-11-17T00:00:00+00:00 | — |
| 1 | authorised | 2026-11-21T01:11:46.972175+00:00 | — | 01a1ed84-e111-7082-9fa8-7fe77ccc9024 |
| 2 | planned | — | — | — |
| 3 | planned | — | — | — |
| 4 | planned | — | — | — |
| 5 | planned | — | — | — |
| 6 | planned | — | — | — |
| 7 | planned | — | — | — |
| 8 | planned | — | — | — |
| 9 | planned | — | — | — |
| 10 | planned | — | — | — |
| 11 | planned | — | — | — |
| 12 | planned | — | — | — |
| 13 | planned | — | — | — |

Every tranche carries an entry-criteria and an exit-criteria statement, and `baseline_ref` is null on all 14 tranches.

_Source: msp.json#/programme_baselines_

## Boundary baseline

The boundary baseline is record 01a1fba9-d095-757c-91ed-afd21ecfa960, kind `boundary`, version 2, taken at 2026-11-21T01:12:52.166054+00:00 by conveyor-e2e (01a1e607-17d9-77d3-98d3-a43a87c4633d) and approved by conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545). Its snapshot records the programme boundary: programme 01a1d039-0d24-7d16-ae52-4841e96ccfac ('conveyor buildout') and the 48 projects listed below as members, with the 14 tranches numbered 0–13 in the same snapshot.

| Project key | Name | Status |
|---|---|---|
| DESIGN-PUBLISH | Publish the SPEC_V2 studio design pack, live | closed |
| P0 | Programme definition — vision, blueprint, plan and project briefs | closed |
| PLATFORM | CI, runners and platform | active |
| S00 | Usage inventory → parity/parity.yaml | closed |
| S01 | UI spike — Leptos CSR vs Leptos SSR | closed |
| S02 | Skeleton — workspace, tenancy, auth, jobs, SSE | active |
| S03 | Domain and schema — aggregates, state machines, baseline domain migration | closed |
| S04 | Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest | active |
| S05 | Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE | closed |
| S06 | Control plane — claims, runs, approvals, andon, comms and notifications | active |
| S06a | mcp_server signed channel — both directions | archived |
| S06b | Agent direct interface — the conveyor's own MCP surface | closed |
| S06c | MCP tasks — a long-running project asks for input | closed |
| S06d | Interaction connector standard — web, Telegram, MCP first | closed |
| S07 | Requirements, catalogues, revisions, quality scoring, search | closed |
| S08 | Governance, modelling, render and export | closed |
| S09 | Documents, repositories, secrets, workers UI, reports/metrics, billing display | closed |
| S10 | Copilot / AG-UI — one action surface, proposals, conversations | closed |
| S11 | Processes, steps and SOPs — executable documentation | closed |
| S12 | UI build-out | closed |
| S13 | Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored | closed |
| S14 | Cutover — deploy, seed, rehearse, decommission fr / RM / Planka | active |
| S15 | Capability, knowledge and memory | active |
| S16 | Inference ledger and prompt audit | closed |
| S17 | Native benchmark harness | active |
| S18 | Kata continuous improvement | active |
| S19 | Eval builder | active |
| S20 | Eval hillclimb | active |
| S21 | S21 | active |
| SPEC-V2 | SPEC V2 — the organisational operating model | closed |
| T0 | Model and contracts | closed |
| T1 | Plan spine | closed |
| T10 | SAFe cadence and MSP tranches | closed |
| T11 | Metrics, metering and maturity | closed |
| T12 | One organisation loop | active |
| T13 | Tool platform | closed |
| T14 | Estate toolkits | closed |
| T15 | Tool authoring and BYO | active |
| T16 | SOP, RDF/OWL and process-document ingestion | closed |
| T17 | Tenant asset authoring | active |
| T2 | Decision ladder | closed |
| T3 | PM job | closed |
| T4 | Kanban coach | closed |
| T5 | Kata | active |
| T6 | Development project | active |
| T7 | Operations | closed |
| T8 | Organisational memory | active |
| T9 | TOGAF ADM capability | closed |

The 48 projects split 30 closed, 17 active and 1 archived; all carry `project_type_code` `it` and a `repo_url`, while every project `owner_user_id` and `phase_code` is null. The programme `owner_user_id` is null and every tranche `baseline_ref` is null.

_Source: msp.json#/programme_baselines_
