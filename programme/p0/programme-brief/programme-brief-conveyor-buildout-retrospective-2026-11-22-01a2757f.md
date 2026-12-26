---
document_id: "01a2757f-4ba1-7327-8fb8-698ef909b3ba"
version: 1
title: "Programme Brief — conveyor buildout (retrospective, 2026-11-22)"
project: "P0"
unit: ""
category: "programme-brief"
published_at: "2026-12-14T17:05:53.966028+00:00"
---

> **A2 reconciliation (2026-12-26).** Current record (reconciled 2026-12-26): 83 projects, 18 tranches, 13 benefit profiles. The figures below describe the 2026-11-22 retrospective snapshot (48 projects, 14 tranches, 7 benefit profiles) — the superseded historical baseline, not current; the definition seed carries 75 projects, 17 tranches and 12 benefit profiles.


# Programme Brief — conveyor buildout

The programme-level brief for conveyor buildout, derived from the live programme and MSP record. In the tables, an em dash (—) marks a field the record does not carry.

## Vision and outcomes

The programme is **conveyor buildout** (id `01a1d039-0d24-7d16-ae52-4841e96ccfac`), status active, created 2026-11-12T14:46:02.275593+00:00, version 1. The programme's outcomes are stated by seven benefit profiles.

| Ref | Description | Category | Objective | Observable outcome | Target | Status |
|---|---|---|---|---|---|---|
| B1 | Auditable decisions | governance | every choice has a decision row | — | every choice has a decision row | active |
| B2 | Less bespoke tooling | programme benefit | O4 Every tool is governed | Every cluster service a job may call is a versioned, bound, audited toolkit with a ledger. | every service a job uses is a toolkit; a toolkit with no calls in a cycle is retired or justified | draft |
| B3 | Self-development | programme benefit | O5 The conveyor develops and operates itself under its own gates | A development project runs lane -> PR -> CI -> merge -> deploy -> live verify, with rollback, through the conveyor. | one self-development run reaches live verification on evidence; a second is repeatable | draft |
| B4 | Public collaboration | programme benefit | O6 The public can see and challenge the design | An outside reader can read every published output, and an outside issue or PR changes the design. | at least one outside contribution changes a published output; every output is reachable | draft |
| B5 | One model | programme benefit | O1 One model, one store | A concept has one table and one action registry; no concept has two stores. | the T0 gate exists and refuses a second store; the registry has one home | draft |
| B6 | Predictable delivery | delivery | the seed, coverage and published checklist agree | The programme plan's tranches, projects and expected outputs agree with the measured coverage and the published checklist. | the seed, coverage and published checklist agree at every tranche review | active |
| B7 | Tokens per accepted deliverable | efficiency | reduce the token spend per accepted deliverable | fewer inference tokens per demo-credited deliverable without a higher run-failure rate | 20% reduction on the primary denominator (unit: tokens per demo-credited deliverable; value: 504452) | active |

_Source: programme.json#/programme, msp.json#/benefit_profiles_

## Benefit categories

The 2026-11-22 snapshot (historical baseline) held 7 benefit profiles across the categories delivery (1), efficiency (1), governance (1) and programme benefit (4); statuses were 3 active and 4 draft. The current record holds 13 benefit profiles, 83 projects and 18 tranches.

| Ref | Category | Description | Baseline | Target | KPI | Measure | Status |
|---|---|---|---|---|---|---|---|
| B1 | governance | Auditable decisions | 105 approval_decision / 662 run at 2026-11-22 (unit: decisions per run; value: 0.15861) | every choice has a decision row | decisions per run = 0.15861 | Count decision rows per run from the action ledger. | active |
| B2 | programme benefit | Less bespoke tooling | not measured - no instrument exists (recorded as a kata on the kata project) | every service a job uses is a toolkit; a toolkit with no calls in a cycle is retired or justified | zero-use toolkits retired after a programme cycle (P10) | The tool_call ledger's per-toolkit counts, read at the tranche review; retirement is a decision. | draft |
| B3 | programme benefit | Self-development | not measured - no instrument exists (recorded as a kata on the kata project) | one self-development run reaches live verification on evidence; a second is repeatable | a development run reaches live verification with a recorded rollback | The development project's run, CI and deploy records; the lane and PR are the evidence. | draft |
| B4 | programme benefit | Public collaboration | not measured - no instrument exists (recorded as a kata on the kata project) | at least one outside contribution changes a published output; every output is reachable | an outside issue or PR that changes a published output | The GitHub issue registry and merged PR authors; the publications are recorded on the programme issues. | draft |
| B5 | programme benefit | One model | not measured - no instrument exists (recorded as a kata on the kata project) | the T0 gate exists and refuses a second store; the registry has one home | no concept with two stores (the T0 gate) | The T0 gate test and the absorption inventory; a second store is a defect. | draft |
| B6 | delivery | Predictable delivery | check-registers at /tmp/conveyor-526-reg-snap (unit: open register findings; value: 28.0) | the seed, coverage and published checklist agree at every tranche review | open register findings = 28.0 | coverage.json and seed/programme.json regenerated and checked in CI; the P0 checklist counts the published set. | active |
| B7 | efficiency | Tokens per accepted deliverable | 9,458,468 inference tokens / 15 demo-credited deliverables at 2026-11-22 (unit: tokens per demo-credited deliverable; value: 630565) | 20% reduction on the primary denominator (unit: tokens per demo-credited deliverable; value: 504452) | tokens per demo-credited deliverable; baseline 630565; target 504452; run failure rate; ceiling baseline + 0.5pp | inference ledger total tokens / demo-credited deliverables | active |

_Source: msp.json#/benefit_profiles_

## Cost, timescale and effort

The 2026-11-22 snapshot (historical baseline) held 48 project records and one by-project inference measure carrying the cost, timescale and effort evidence; projects spanned tranches 0–13. The current record holds 83 projects and 18 tranches (56 projects were added after that baseline).

| Key | Name | Tranche | Status | Measured status | Cards | Plan |
|---|---|---|---|---|---|---|
| DESIGN-PUBLISH | Publish the SPEC_V2 studio design pack, live | 0 | closed | built | 4 | docs/design/STUDIO-SPEC.md |
| P0 | Programme definition — vision, blueprint, plan and project briefs | 0 | closed | built | 2 | docs/plans/P0-programme-definition.md |
| PLATFORM | CI, runners and platform | 0 | active | standing | 30 | docs/plans/development-process-speed.md |
| S00 | Usage inventory → parity/parity.yaml | 0 | closed | built | 1 | docs/plans/slices/S00-usage-inventory.md |
| S01 | UI spike — Leptos CSR vs Leptos SSR | 0 | closed | built | 1 | docs/plans/slices/S01-ui-spike.md |
| S02 | Skeleton — workspace, tenancy, auth, jobs, SSE | 1 | closed | built | 1 | docs/plans/slices/S02-skeleton.md |
| S03 | Domain and schema — aggregates, state machines, baseline domain migration | 2 | closed | built | 1 | docs/plans/slices/S03-domain-schema.md |
| S04 | Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest | 3 | active | built | 2 | docs/plans/slices/S04-action-registry.md |
| S05 | Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE | 4 | closed | built | 1 | docs/plans/slices/S05-board.md |
| S06 | Control plane — claims, runs, approvals, andon, comms and notifications | 5 | active | built | 2 | docs/plans/slices/S06-control-plane.md |
| S06a | mcp_server signed channel — both directions | 6 | archived | archived | 1 | docs/plans/slices/S06a-mcp-server-channel.md |
| S06b | Agent direct interface — the conveyor's own MCP surface | 6 | closed | built | 1 | docs/plans/slices/S06b-agent-direct-interface.md |
| S06c | MCP tasks — a long-running project asks for input | 7 | closed | built | 1 | docs/plans/slices/S06c-mcp-tasks.md |
| S06d | Interaction connector standard — web, Telegram, MCP first | 8 | closed | built | 1 | docs/plans/slices/S06d-connector-standard.md |
| S07 | Requirements, catalogues, revisions, quality scoring, search | 4 | closed | built | 1 | docs/plans/slices/S07-requirements-search.md |
| S08 | Governance, modelling, render and export | 5 | closed | built | 1 | docs/plans/slices/S08-governance-modelling.md |
| S09 | Documents, repositories, secrets, workers UI, reports/metrics, billing display | 4 | closed | built | 1 | docs/plans/slices/S09-documents-integrations.md |
| S10 | Copilot / AG-UI — one action surface, proposals, conversations | 6 | closed | built | 1 | docs/plans/slices/S10-copilot-ag-ui.md |
| S11 | Processes, steps and SOPs — executable documentation | 6 | closed | built | 1 | docs/plans/slices/S11-procedures.md |
| S12 | UI build-out | 10 | closed | built | 4 | docs/plans/slices/S12-ui-buildout.md |
| S13 | Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored | 8 | closed | built | 1 | docs/plans/slices/S13-n8n-engine.md |
| S14 | Cutover — deploy, seed, rehearse, decommission fr / RM / Planka | 11 | active | partial | 2 | docs/plans/slices/S14-cutover.md |
| S15 | Capability, knowledge and memory | 7 | active | built | 2 | docs/plans/slices/S15-capability-knowledge-memory.md |
| S16 | Inference ledger and prompt audit | 7 | closed | built | 1 | docs/plans/slices/S16-inference-audit.md |
| S17 | Native benchmark harness | 5 | active | built | 1 | docs/plans/slices/S17-benchmark-harness.md |
| S18 | Kata continuous improvement | 9 | active | built | 2 | docs/plans/slices/S18-kata-improvement.md |
| S19 | Eval builder | 8 | active | built | 3 | docs/plans/slices/S19-eval-builder.md |
| S20 | Eval hillclimb | 9 | active | built | 1 | docs/plans/slices/S20-eval-hillclimb.md |
| S21 | S21 | 9 | active | partial | 1 | docs/plans/slices/S21-message-construction.md |
| SPEC-V2 | SPEC V2 — the organisational operating model | 0 | closed | built | 1 | docs/SPEC_V2.md |
| T0 | Model and contracts | 0 | active | built | 3 | docs/SPEC_V2.md#12 |
| T1 | Plan spine | 1 | closed | built | 2 | docs/SPEC_V2.md#12 |
| T10 | SAFe cadence and MSP tranches | 4 | active | built | 1 | docs/SPEC_V2.md#12 |
| T11 | Metrics, metering and maturity | 1 | closed | built | 2 | docs/SPEC_V2.md#12 |
| T12 | One organisation loop | 13 | active | proposed | 1 | docs/SPEC_V2.md#12 |
| T13 | Tool platform | 3 | active | built | 2 | docs/SPEC_V2.md#12 |
| T14 | Estate toolkits | 4 | closed | built | 1 | docs/SPEC_V2.md#12 |
| T15 | Tool authoring and BYO | 12 | active | proposed | 1 | docs/SPEC_V2.md#12 |
| T16 | SOP, RDF/OWL and process-document ingestion | 4 | closed | built | 1 | docs/SPEC_V2.md#12 |
| T17 | Tenant asset authoring | 5 | active | proposed | 1 | docs/SPEC_V2.md#12 |
| T2 | Decision ladder | 2 | closed | built | 1 | docs/SPEC_V2.md#12 |
| T3 | PM job | 3 | closed | built | 1 | docs/SPEC_V2.md#12 |
| T4 | Kanban coach | 4 | active | built | 1 | docs/SPEC_V2.md#12 |
| T5 | Kata | 10 | active | proposed | 2 | docs/SPEC_V2.md#12 |
| T6 | Development project | 11 | active | proposed | 1 | docs/SPEC_V2.md#12 |
| T7 | Operations | 5 | closed | built | 2 | docs/SPEC_V2.md#12 |
| T8 | Organisational memory | 11 | active | built | 1 | docs/SPEC_V2.md#12 |
| T9 | TOGAF ADM capability | 4 | active | built | 1 | docs/SPEC_V2.md#12 |

**Inference measure.** One by-project row is recorded for project `01a1dcb8-d24b-76de-b901-56fd56e001bc`: 8 calls (8 priced, 0 unpriced), 3978 prompt tokens, 1040 completion tokens, 5018 total tokens, cost USD 0.000848.

_Source: programme.json#/projects, measure.json#/inference/by_project_

## Risks and support

The register holds 17 risks against the programme. Severity values are high and medium; probability values are H, M and high; every row carries status open.

| Ref | Title | Severity | Probability | Impact | Status | Review by | Owner job | Detail |
|---|---|---|---|---|---|---|---|---|
| — | V2 acceptance (#88/T12) remains open | high | high | 5 | open | — | — | The one-organisation-loop proof (issue #88, T12) has no test and T5/T6 are proposed. The programme's viability verdict must not claim V2 acceptance; tranche 12 cannot record a continue on unbuilt work. |
| — | The six benefit baselines are placeholders | high | high | 4 | open | — | — | All six benefit profiles are draft with placeholder baselines and no measurement instrument. U6 owns the instruments and the before/after transition; no benefit may be claimed realized before that measurement. |
| — | Tranches 5 and 10-13 cannot deliver on proposed projects | medium | high | 4 | open | — | — | T5, T6, T12, T15 and T17 are proposed, not built. Their tranches must end in pause or stop rather than a fabricated continue, and no project is chartered or closed on unbuilt work. |
| R1 | Scope vs capacity: 538 packages + 480 artefacts + 13 tranches | high | H | 5 | open | 2026-11-29 | 01a1db6b-4f17-7e76-838d-590d71578ad1 | — |
| R2 | Record theatre: sections resolve thinly, registers look operated but are not | medium | M | 3 | open | 2026-11-29 | 01a1db6b-4f13-7822-8c9a-09e67d5670e0 | — |
| R3 | Instrument self-deception: a check passes by construction | medium | M | 3 | open | 2026-11-29 | 01a1db6b-4f1b-7180-86f8-f991cb9b78d0 | — |
| R4 | Live transport/pool: SSH forward, branch binary, one writer | medium | M | 3 | open | 2026-11-29 | 01a1db6b-4f17-71cf-b84b-73a675ff91f2 | — |
| R5 | Shared binary/target race | medium | M | 3 | open | 2026-11-29 | 01a1db6b-4f0f-7b77-ab6f-5b49038bef37 | — |
| R6 | Register staleness: allocation from an old snapshot | high | H | 3 | open | 2026-11-29 | 01a1db6b-4f17-7e76-838d-590d71578ad1 | — |
| R7 | Provenance residual: historical service decisions | medium | M | 5 | open | 2026-11-29 | 01a1db6b-4f17-7e76-838d-590d71578ad1 | — |
| R8 | Standard completeness: a tailored profile omits a clause | medium | M | 5 | open | 2026-11-29 | 01a1db6b-4efe-73bf-9e8b-004de1b88c50 | — |
| R9 | Peers/shared main: overlapping files and pending SPEC edits | high | H | 3 | open | 2026-11-29 | 01a1db6b-4f17-7e76-838d-590d71578ad1 | — |
| R10 | v1 quality unknown: the verdict may find real work | high | H | 5 | open | 2026-11-29 | 01a1db6b-4f0c-7bd5-940f-3674a1ddf7fd | — |
| R11 | Nullable project_id: a consumer returns zero rows silently | medium | M | 5 | open | 2026-11-29 | 01a1db6b-4ef7-7e90-accc-c4d025595477 | — |
| R12 | Seed quality: wrong statuses or duplicate ADR ids | medium | M | 5 | open | 2026-11-29 | 01a1db6b-4f0e-7ded-9a2c-42628510422a | — |
| R13 | Evidence theatre: the plan claims progress it cannot read back | high | H | 5 | open | 2026-11-29 | 01a1db6b-4f17-7e76-838d-590d71578ad1 | — |
| R14 | CI/agent budget: an agent burst or a probe run | medium | M | 3 | open | 2026-11-29 | 01a1db6b-4f11-75a6-bec6-675c8fd11224 | — |

Of the 17 risk rows, 3 carry neither `review_at` nor `owner_job_id`; those Review by and Owner job cells show —.

_Source: msp.json#/register_items_

## Delivery options

The 2026-11-22 snapshot (historical baseline) held 14 tranche options; states were 1 authorised, 3 closed and 10 planned. The current record holds 18 tranches with 13 benefit profiles and 83 projects. Each row states entry and exit criteria and, where the record carries them, the review date or authorisation.

| Tranche | State | Entry criteria | Exit criteria | Review by | Authorised at | Authorisation review |
|---|---|---|---|---|---|---|
| 0 | closed | the programme is mandated and P0 exists | every project in tranche 0 (DESIGN-PUBLISH, P0, PLATFORM, S00, S01, SPEC-V2, T0) meets its acceptance with published evidence, and the review records continue, pause or stop | 2026-11-17T00:00:00+00:00 | — | — |
| 1 | closed | the tranche 0 review decides continue; its exit criteria are met | every project in tranche 1 (S02, T1, T11) meets its acceptance with published evidence, and the review records continue, pause or stop | — | 2026-11-21T01:11:46.972175+00:00 | 01a1ed84-e111-7082-9fa8-7fe77ccc9024 |
| 2 | closed | the tranche 1 review decides continue; its exit criteria are met | every project in tranche 2 (S03, T2) meets its acceptance with published evidence, and the review records continue, pause or stop | — | 2026-11-21T19:51:16.779077+00:00 | 01a1ffa9-c06f-7921-9d6b-611d871ce6cc |
| 3 | authorised | the tranche 2 review decides continue; its exit criteria are met | every project in tranche 3 (S04, T13, T3) meets its acceptance with published evidence, and the review records continue, pause or stop | — | 2026-11-22T07:28:08.375579+00:00 | 01a20227-ca12-708d-b844-8ad4c08076bb |
| 4 | planned | the tranche 3 review decides continue; its exit criteria are met | every project in tranche 4 (S05, S07, S09, T10, T14, T16, T4, T9) meets its acceptance with published evidence, and the review records continue, pause or stop | — | — | — |
| 5 | planned | the tranche 4 review decides continue; its exit criteria are met | every project in tranche 5 (S06, S08, S17, T17, T7) meets its acceptance with published evidence, and the review records continue, pause or stop | — | — | — |
| 6 | planned | the tranche 5 review decides continue; its exit criteria are met | every project in tranche 6 (S06a, S06b, S10, S11) meets its acceptance with published evidence, and the review records continue, pause or stop | — | — | — |
| 7 | planned | the tranche 6 review decides continue; its exit criteria are met | every project in tranche 7 (S06c, S15, S16) meets its acceptance with published evidence, and the review records continue, pause or stop | — | — | — |
| 8 | planned | the tranche 7 review decides continue; its exit criteria are met | every project in tranche 8 (S06d, S13, S19) meets its acceptance with published evidence, and the review records continue, pause or stop | — | — | — |
| 9 | planned | the tranche 8 review decides continue; its exit criteria are met | every project in tranche 9 (S18, S20, S21) meets its acceptance with published evidence, and the review records continue, pause or stop | — | — | — |
| 10 | planned | the tranche 9 review decides continue; its exit criteria are met | every project in tranche 10 (S12, T5) meets its acceptance with published evidence, and the review records continue, pause or stop | — | — | — |
| 11 | planned | the tranche 10 review decides continue; its exit criteria are met | every project in tranche 11 (S14, T6, T8) meets its acceptance with published evidence, and the review records continue, pause or stop | — | — | — |
| 12 | planned | the tranche 11 review decides continue; its exit criteria are met | every project in tranche 12 (T15) meets its acceptance with published evidence, and the review records continue, pause or stop | — | — | — |
| 13 | planned | the tranche 12 review decides continue; its exit criteria are met | every project in tranche 13 (T12) meets its acceptance with published evidence, and the review records continue, pause or stop | — | — | — |

_Source: msp.json#/tranches_

## Candidate projects and timing

The record holds 48 candidate projects spanning tranches 0–13. Their statuses are active, archived and closed, and measured statuses are 1 archived, 39 built, 2 partial, 5 proposed and 1 standing.

| Key | Name | Tranche | Status | Measured status | Viability | Cards | Plan |
|---|---|---|---|---|---|---|---|
| DESIGN-PUBLISH | Publish the SPEC_V2 studio design pack, live | 0 | closed | built | rework | 4 | docs/design/STUDIO-SPEC.md |
| P0 | Programme definition — vision, blueprint, plan and project briefs | 0 | closed | built | rework | 2 | docs/plans/P0-programme-definition.md |
| PLATFORM | CI, runners and platform | 0 | active | standing | rework | 30 | docs/plans/development-process-speed.md |
| S00 | Usage inventory → parity/parity.yaml | 0 | closed | built | rework | 1 | docs/plans/slices/S00-usage-inventory.md |
| S01 | UI spike — Leptos CSR vs Leptos SSR | 0 | closed | built | rework | 1 | docs/plans/slices/S01-ui-spike.md |
| S02 | Skeleton — workspace, tenancy, auth, jobs, SSE | 1 | closed | built | rework | 1 | docs/plans/slices/S02-skeleton.md |
| S03 | Domain and schema — aggregates, state machines, baseline domain migration | 2 | closed | built | rework | 1 | docs/plans/slices/S03-domain-schema.md |
| S04 | Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest | 3 | active | built | rework | 2 | docs/plans/slices/S04-action-registry.md |
| S05 | Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE | 4 | closed | built | rework | 1 | docs/plans/slices/S05-board.md |
| S06 | Control plane — claims, runs, approvals, andon, comms and notifications | 5 | active | built | rework | 2 | docs/plans/slices/S06-control-plane.md |
| S06a | mcp_server signed channel — both directions | 6 | archived | archived | fold | 1 | docs/plans/slices/S06a-mcp-server-channel.md |
| S06b | Agent direct interface — the conveyor's own MCP surface | 6 | closed | built | rework | 1 | docs/plans/slices/S06b-agent-direct-interface.md |
| S06c | MCP tasks — a long-running project asks for input | 7 | closed | built | rework | 1 | docs/plans/slices/S06c-mcp-tasks.md |
| S06d | Interaction connector standard — web, Telegram, MCP first | 8 | closed | built | rework | 1 | docs/plans/slices/S06d-connector-standard.md |
| S07 | Requirements, catalogues, revisions, quality scoring, search | 4 | closed | built | rework | 1 | docs/plans/slices/S07-requirements-search.md |
| S08 | Governance, modelling, render and export | 5 | closed | built | rework | 1 | docs/plans/slices/S08-governance-modelling.md |
| S09 | Documents, repositories, secrets, workers UI, reports/metrics, billing display | 4 | closed | built | rework | 1 | docs/plans/slices/S09-documents-integrations.md |
| S10 | Copilot / AG-UI — one action surface, proposals, conversations | 6 | closed | built | rework | 1 | docs/plans/slices/S10-copilot-ag-ui.md |
| S11 | Processes, steps and SOPs — executable documentation | 6 | closed | built | rework | 1 | docs/plans/slices/S11-procedures.md |
| S12 | UI build-out | 10 | closed | built | rework | 4 | docs/plans/slices/S12-ui-buildout.md |
| S13 | Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored | 8 | closed | built | rework | 1 | docs/plans/slices/S13-n8n-engine.md |
| S14 | Cutover — deploy, seed, rehearse, decommission fr / RM / Planka | 11 | active | partial | rework | 2 | docs/plans/slices/S14-cutover.md |
| S15 | Capability, knowledge and memory | 7 | active | built | rework | 2 | docs/plans/slices/S15-capability-knowledge-memory.md |
| S16 | Inference ledger and prompt audit | 7 | closed | built | rework | 1 | docs/plans/slices/S16-inference-audit.md |
| S17 | Native benchmark harness | 5 | active | built | rework | 1 | docs/plans/slices/S17-benchmark-harness.md |
| S18 | Kata continuous improvement | 9 | active | built | rework | 2 | docs/plans/slices/S18-kata-improvement.md |
| S19 | Eval builder | 8 | active | built | rework | 3 | docs/plans/slices/S19-eval-builder.md |
| S20 | Eval hillclimb | 9 | active | built | rework | 1 | docs/plans/slices/S20-eval-hillclimb.md |
| S21 | S21 | 9 | active | partial | rework | 1 | docs/plans/slices/S21-message-construction.md |
| SPEC-V2 | SPEC V2 — the organisational operating model | 0 | closed | built | rework | 1 | docs/SPEC_V2.md |
| T0 | Model and contracts | 0 | active | built | rework | 3 | docs/SPEC_V2.md#12 |
| T1 | Plan spine | 1 | closed | built | rework | 2 | docs/SPEC_V2.md#12 |
| T10 | SAFe cadence and MSP tranches | 4 | active | built | rework | 1 | docs/SPEC_V2.md#12 |
| T11 | Metrics, metering and maturity | 1 | closed | built | rework | 2 | docs/SPEC_V2.md#12 |
| T12 | One organisation loop | 13 | active | proposed | rework | 1 | docs/SPEC_V2.md#12 |
| T13 | Tool platform | 3 | active | built | rework | 2 | docs/SPEC_V2.md#12 |
| T14 | Estate toolkits | 4 | closed | built | rework | 1 | docs/SPEC_V2.md#12 |
| T15 | Tool authoring and BYO | 12 | active | proposed | rework | 1 | docs/SPEC_V2.md#12 |
| T16 | SOP, RDF/OWL and process-document ingestion | 4 | closed | built | rework | 1 | docs/SPEC_V2.md#12 |
| T17 | Tenant asset authoring | 5 | active | proposed | rework | 1 | docs/SPEC_V2.md#12 |
| T2 | Decision ladder | 2 | closed | built | rework | 1 | docs/SPEC_V2.md#12 |
| T3 | PM job | 3 | closed | built | rework | 1 | docs/SPEC_V2.md#12 |
| T4 | Kanban coach | 4 | active | built | rework | 1 | docs/SPEC_V2.md#12 |
| T5 | Kata | 10 | active | proposed | rework | 2 | docs/SPEC_V2.md#12 |
| T6 | Development project | 11 | active | proposed | rework | 1 | docs/SPEC_V2.md#12 |
| T7 | Operations | 5 | closed | built | rework | 2 | docs/SPEC_V2.md#12 |
| T8 | Organisational memory | 11 | active | built | rework | 1 | docs/SPEC_V2.md#12 |
| T9 | TOGAF ADM capability | 4 | active | built | rework | 1 | docs/SPEC_V2.md#12 |

_Source: programme.json#/projects_
