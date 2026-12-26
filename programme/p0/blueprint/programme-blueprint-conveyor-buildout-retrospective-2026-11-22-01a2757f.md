---
document_id: "01a2757f-5688-74cb-aecf-af6718ec95cb"
version: 1
title: "Programme Blueprint — conveyor buildout (retrospective, 2026-11-22)"
project: "P0"
unit: ""
category: "blueprint"
published_at: "2026-12-14T17:05:56.707115+00:00"
---

> **A2 reconciliation (2026-12-26).** Current record (reconciled 2026-12-26): 83 projects, 18 tranches, 13 benefit profiles. The figures below describe the 2026-11-22 retrospective snapshot (48 projects, 14 tranches, 7 benefit profiles) — the superseded historical baseline, not current; the definition seed carries 75 projects, 17 tranches and 12 benefit profiles.


# Programme blueprint — conveyor buildout

## Aggregates and services

The configuration record holds 18 aggregates and services: 15 tenant capabilities and 3 system services. All 18 rows are recorded with status active.

| Code | Label | Kind | Status | Description | ID |
|---|---|---|---|---|---|
| analysis | Analysis | tenant | active | Card types for analysis. | 01a1d039-0cfa-7ac7-bba6-2394150b788b |
| architecture | Architecture | tenant | active | Card types for architecture. | 01a1d039-0cfb-7325-8a65-4585704a3c82 |
| asset_library_statistics | Asset library statistics | tenant | active | Card types for principle, requirement and decision library statistics. | 01a1d039-0cfb-7852-b6ca-9a25373b0714 |
| bdd_tdd | BDD / TDD | tenant | active | Card types for behaviour- and test-driven development. | 01a1d039-0cfb-7d04-9cc0-3157c3c0f666 |
| change_management | Change management | tenant | active | Card types that deal with change management. | 01a1d039-0cfc-7240-89e0-5f501719c920 |
| design | Design | tenant | active | Card types for design. | 01a1d039-0cfc-76d1-8531-53e09084286d |
| development | Development | tenant | active | Card types for development. | 01a1d039-0cfc-7a7b-bc5c-b5fb2970977e |
| kaizen | Kaizen | tenant | active | Card types for flow improvements. | 01a1d039-0cfc-7e1b-b34b-32a3c79e7b94 |
| kanban_coach | Kanban coach | system | active | Protector of flow. Any card interruption invokes a card for the kanban coach. Owns all flow-related decisions and fr/human interaction during a phase: blocked cards, comments, human input and answers, in-flow approvals, and rework limit reached (R34). | 01a1d039-0cfd-71e9-99ed-2c1e8707de00 |
| kata | Kata | system | active | The continuous-improvement loop: open a kata from a benchmark or eval finding, run the improvement iteration, and report the verdict (SPEC D20/D29, S18). | 01a1d039-0cfd-74e2-bb29-3005a47f3db7 |
| meta_procedure | Procedure improvement | tenant | active | Card types for procedure improvements for agents. | 01a1d039-0cfd-77d5-95c8-8c0abd282e64 |
| meta_prompt | Prompt improvement | tenant | active | Card types for prompt improvement in flows. | 01a1d039-0cfd-7b5f-b09a-19939e065f76 |
| program_management | Program management | tenant | active | Card types that deal with program management. | 01a1d039-0cfd-7e59-b07e-a8a5a0811cfd |
| project_management | Project management | system | active | Card types that deal with project management. | 01a1d039-0cfe-71a0-905c-cd4b4311f6ce |
| refactoring | Refactoring | tenant | active | Card types for refactoring. | 01a1d039-0cfe-7597-9194-0b4949c47f1d |
| research | Research | tenant | active | Card types for research. | 01a1d039-0cfe-7947-9696-3720318718c2 |
| testing | Testing | tenant | active | Card types for testing. | 01a1d039-0cfe-7c4b-b583-eaaad074e6ad |
| workflow_engineering | Workflow engineering | tenant | active | Card types for changing the workflow itself: observe, probe, root cause and andon scope. | 01a1d039-0cfe-7f5e-b4f6-58bba833fa2d |

_Source: config.json#/capabilities_

## Action registry and data model

The product snapshot does not project the action registry and data model; the action registry is published by the design pack's actions.json, and the record carries no items for this heading, so the gap is named here.

_Source: none recorded._

## Deployment estate

The heading combines two registers from the 2026-11-22 snapshot (historical baseline): 48 projects from the programme record and 22 jobs from the organisation record, 70 rows in all. The current record holds 83 projects and 18 tranches. Of the projects, 26 are closed, 21 active and 1 archived; every project row is of type it. Of the jobs, 5 are active and 17 draft.

The first table renders the 48 project rows of the historical 2026-11-22 snapshot (the current record holds 83 projects).

| Key | Name | Type | Status | Boards | Cards | Repository | ID |
|---|---|---|---|---|---|---|---|
| DESIGN-PUBLISH | Publish the SPEC_V2 studio design pack, live | it | closed | 1 | 4 | https://github.com/nonagenticai/conveyor | 01a1d039-0d39-7414-b43c-450de170ffe1 |
| P0 | Programme definition — vision, blueprint, plan and project briefs | it | closed | 1 | 2 | https://github.com/nonagenticai/conveyor | 01a1dcb8-d24b-76de-b901-56fd56e001bc |
| PLATFORM | CI, runners and platform | it | active | 1 | 30 | https://github.com/nonagenticai/conveyor | 01a1d039-0d39-79ce-84b6-1173b94bc67f |
| S00 | Usage inventory → parity/parity.yaml | it | closed | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d26-7573-9b0c-e0f60af92003 |
| S01 | UI spike — Leptos CSR vs Leptos SSR | it | closed | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d27-724c-9bae-af96b2d926b1 |
| S02 | Skeleton — workspace, tenancy, auth, jobs, SSE | it | closed | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d27-7b45-abb5-bf851a4c3d4a |
| S03 | Domain and schema — aggregates, state machines, baseline domain migration | it | closed | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d28-743b-86c7-0d0698ed69c1 |
| S04 | Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest | it | active | 1 | 2 | https://github.com/nonagenticai/conveyor | 01a1d039-0d28-7eb6-a62a-f420e742595c |
| S05 | Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE | it | closed | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d29-796d-967b-1e819a4dd40a |
| S06 | Control plane — claims, runs, approvals, andon, comms and notifications | it | active | 1 | 2 | https://github.com/nonagenticai/conveyor | 01a1d039-0d2a-7007-bcd8-29bb24f36b54 |
| S06a | mcp_server signed channel — both directions | it | archived | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d2a-779c-8d89-3bc79003b513 |
| S06b | Agent direct interface — the conveyor's own MCP surface | it | closed | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d2a-7ea9-b809-929452f221fd |
| S06c | MCP tasks — a long-running project asks for input | it | closed | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d2b-7542-9574-e961ffd1b597 |
| S06d | Interaction connector standard — web, Telegram, MCP first | it | closed | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d2b-7b80-93fe-c1daf60c5c1f |
| S07 | Requirements, catalogues, revisions, quality scoring, search | it | closed | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d2c-7322-b2f9-4dd041153894 |
| S08 | Governance, modelling, render and export | it | closed | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2 |
| S09 | Documents, repositories, secrets, workers UI, reports/metrics, billing display | it | closed | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d2d-71f1-a403-c9abe52c1888 |
| S10 | Copilot / AG-UI — one action surface, proposals, conversations | it | closed | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d2d-787e-853e-fef542ec8815 |
| S11 | Processes, steps and SOPs — executable documentation | it | closed | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d2d-7ec6-aef0-4096ea66e7a4 |
| S12 | UI build-out | it | closed | 1 | 4 | https://github.com/nonagenticai/conveyor | 01a1d039-0d2e-7585-8cb4-ab197d2e6dab |
| S13 | Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored | it | closed | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e |
| S14 | Cutover — deploy, seed, rehearse, decommission fr / RM / Planka | it | active | 1 | 2 | https://github.com/nonagenticai/conveyor | 01a1d039-0d2f-75f2-a1fb-aa95893aa206 |
| S15 | Capability, knowledge and memory | it | active | 1 | 2 | https://github.com/nonagenticai/conveyor | 01a1d039-0d2f-7ca0-9d3d-534ca7d673fb |
| S16 | Inference ledger and prompt audit | it | closed | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d30-72a1-9bba-29fadf6170cf |
| S17 | Native benchmark harness | it | active | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d30-794f-bd53-c72986b18e60 |
| S18 | Kata continuous improvement | it | active | 1 | 2 | https://github.com/nonagenticai/conveyor | 01a1d039-0d30-7f95-9d93-30eaabfec6da |
| S19 | Eval builder | it | active | 1 | 3 | https://github.com/nonagenticai/conveyor | 01a1d039-0d31-77b6-80e2-1c7205d63f99 |
| S20 | Eval hillclimb | it | active | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d31-7d0f-ab1f-16240952e223 |
| S21 | S21 | it | active | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d32-71f6-bad4-81493c102060 |
| SPEC-V2 | SPEC V2 — the organisational operating model | it | closed | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d39-7f3b-bd04-211f7dfe1e50 |
| T0 | Model and contracts | it | active | 1 | 3 | https://github.com/nonagenticai/conveyor | 01a1d039-0d32-7734-98da-fb7f1e2386c7 |
| T1 | Plan spine | it | closed | 1 | 2 | https://github.com/nonagenticai/conveyor | 01a1d039-0d32-7c81-8365-371217d16ef7 |
| T10 | SAFe cadence and MSP tranches | it | active | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d36-70c1-a5e8-f50956c5e3f9 |
| T11 | Metrics, metering and maturity | it | closed | 1 | 2 | https://github.com/nonagenticai/conveyor | 01a1d039-0d36-782b-8b18-ff07a64dedbe |
| T12 | One organisation loop | it | active | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d36-7de8-891c-4d3dcf110cf5 |
| T13 | Tool platform | it | active | 1 | 2 | https://github.com/nonagenticai/conveyor | 01a1d039-0d37-730f-8f8a-2f50e5a0933d |
| T14 | Estate toolkits | it | closed | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d37-7896-adfb-fa7bd2279dfd |
| T15 | Tool authoring and BYO | it | active | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d37-7f20-9959-979c31daeb5e |
| T16 | SOP, RDF/OWL and process-document ingestion | it | closed | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d38-76fb-9394-b75934d16fcd |
| T17 | Tenant asset authoring | it | active | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d38-7db1-b685-d76bd4cebf47 |
| T2 | Decision ladder | it | closed | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d33-7282-b7b0-6dde32c38ab1 |
| T3 | PM job | it | closed | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d33-7915-8833-75f4dc31cc07 |
| T4 | Kanban coach | it | active | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d33-7e7e-890e-b437b0c78db9 |
| T5 | Kata | it | active | 1 | 2 | https://github.com/nonagenticai/conveyor | 01a1d039-0d34-73db-975e-5d178d729cef |
| T6 | Development project | it | active | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d34-7973-8989-0b83246fc888 |
| T7 | Operations | it | closed | 1 | 2 | https://github.com/nonagenticai/conveyor | 01a1d039-0d34-7f89-a0be-f3de3c9f540e |
| T8 | Organisational memory | it | active | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d35-76bb-a22e-be49e3e95d16 |
| T9 | TOGAF ADM capability | it | active | 1 | 1 | https://github.com/nonagenticai/conveyor | 01a1d039-0d35-7bd1-945d-cea12c5dfd6d |

The second table renders the 22 job rows.

| Key | Name | Family | Status | Executor | Model | Limits | Authority | ID |
|---|---|---|---|---|---|---|---|---|
| architect | Architect | architecture | active | internal_agent | router/high | 16 turns · 60k tokens · $4.00 | draft contracts and ADRs; no merge | 01a1db6b-4efe-73bf-9e8b-004de1b88c50 |
| backend_engineer | Backend engineer | engineering | active | internal_agent | router/medium | 12 turns · 40k tokens · $2.50 | implement, test, propose PR | 01a1db6b-4ef7-7e90-accc-c4d025595477 |
| data_engineer | Data engineer | engineering | draft | not set | not set | not set | not set | 01a1db6b-4f0e-7ded-9a2c-42628510422a |
| frontend_engineer | Frontend engineer | engineering | draft | not set | not set | not set | not set | 01a1db6b-4f0d-7d9c-a925-a60e124a0657 |
| incident_commander | Incident commander | operations | draft | not set | not set | not set | not set | 01a1db6b-4f16-7551-9c4b-0850b18d2647 |
| kanban_coach | Kanban coach | improvement | active | procedure | laya | closed sets · no LLM remedy | triage + remedy within the closed set | 01a1db6b-4f04-7c14-9fb0-89c1b1f802a6 |
| kata_facilitator | Kata facilitator | improvement | draft | not set | not set | not set | not set | 01a1db6b-4f1a-703c-a4c6-64260c850671 |
| measurement_engineer | Measurement engineer | improvement | draft | not set | not set | not set | not set | 01a1db6b-4f1b-7180-86f8-f991cb9b78d0 |
| performance_engineer | Performance engineer | verification | draft | not set | not set | not set | not set | 01a1db6b-4f15-77f1-97d2-74fa066e7869 |
| platform_engineer | Platform engineer | engineering | draft | not set | not set | not set | not set | 01a1db6b-4f0f-7b77-ab6f-5b49038bef37 |
| platform_operator | Platform operator | operations | draft | not set | not set | not set | not set | 01a1db6b-4f17-71cf-b84b-73a675ff91f2 |
| pm | PM | product | active | procedure | laya + router/small | 8 turns · 20k tokens · $1.00 | create/close project; never sole approver | 01a1db6b-4f01-7876-8daa-e701c00b3ea8 |
| portfolio_analyst | Portfolio analyst | product | draft | not set | not set | not set | not set | 01a1db6b-4f19-7072-af61-f501850b6cbf |
| product_owner | Product owner | product | draft | not set | not set | not set | not set | 01a1db6b-4f0b-7602-a195-6efa4f9cbce7 |
| programme_manager | Programme manager | product | draft | not set | not set | not set | not set | 01a1db6b-4f17-7e76-838d-590d71578ad1 |
| qa_engineer | QA engineer | verification | draft | not set | not set | not set | not set | 01a1db6b-4f13-7822-8c9a-09e67d5670e0 |
| release_manager | Release manager | release | draft | not set | not set | not set | not set | 01a1db6b-4f11-75a6-bec6-675c8fd11224 |
| reviewer | Reviewer | verification | draft | not set | not set | not set | not set | 01a1db6b-4f10-770d-be8c-c29b6de7587f |
| security_reviewer | Security reviewer | verification | draft | not set | not set | not set | not set | 01a1db6b-4f14-77ac-b57f-de88b8df0a04 |
| sre | SRE / on-call | operations | active | internal_agent | router/medium | 10 turns · 30k tokens · $3.00 | read-first; write behind a gate | 01a1db6b-4f07-7bbb-bc27-823f9fc63ce7 |
| tech_lead | Tech lead | engineering | draft | not set | not set | not set | not set | 01a1db6b-4f0c-7bd5-940f-3674a1ddf7fd |
| technical_writer | Technical writer | knowledge | draft | not set | not set | not set | not set | 01a1db6b-4f12-74a5-93cd-e4a7651a6b47 |

_Source: programme.json#/projects, organisation.json#/jobs_

## The to-be the projects deliver

The 2026-11-22 snapshot (historical baseline) holds 48 project rows, all of type it: 26 closed, 21 active and 1 archived. The current record holds 83 projects, 18 tranches and 13 benefit profiles. No row carries a phase code. The table renders every row with the description held in the record.

| Key | Name | Status | Boards | Cards | Description | ID |
|---|---|---|---|---|---|---|
| DESIGN-PUBLISH | Publish the SPEC_V2 studio design pack, live | closed | 1 | 4 | Programme-level unit (plan: docs/design/STUDIO-SPEC.md) | 01a1d039-0d39-7414-b43c-450de170ffe1 |
| P0 | Programme definition — vision, blueprint, plan and project briefs | closed | 1 | 2 | Programme-level unit (plan: docs/plans/P0-programme-definition.md) | 01a1dcb8-d24b-76de-b901-56fd56e001bc |
| PLATFORM | CI, runners and platform | active | 1 | 30 | Programme-level unit (plan: docs/plans/development-process-speed.md) | 01a1d039-0d39-79ce-84b6-1173b94bc67f |
| S00 | Usage inventory → parity/parity.yaml | closed | 1 | 1 | Plan: docs/plans/slices/S00-usage-inventory.md | 01a1d039-0d26-7573-9b0c-e0f60af92003 |
| S01 | UI spike — Leptos CSR vs Leptos SSR | closed | 1 | 1 | Plan: docs/plans/slices/S01-ui-spike.md | 01a1d039-0d27-724c-9bae-af96b2d926b1 |
| S02 | Skeleton — workspace, tenancy, auth, jobs, SSE | closed | 1 | 1 | Plan: docs/plans/slices/S02-skeleton.md | 01a1d039-0d27-7b45-abb5-bf851a4c3d4a |
| S03 | Domain and schema — aggregates, state machines, baseline domain migration | closed | 1 | 1 | Plan: docs/plans/slices/S03-domain-schema.md | 01a1d039-0d28-743b-86c7-0d0698ed69c1 |
| S04 | Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest | active | 1 | 2 | Plan: docs/plans/slices/S04-action-registry.md | 01a1d039-0d28-7eb6-a62a-f420e742595c |
| S05 | Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE | closed | 1 | 1 | Plan: docs/plans/slices/S05-board.md | 01a1d039-0d29-796d-967b-1e819a4dd40a |
| S06 | Control plane — claims, runs, approvals, andon, comms and notifications | active | 1 | 2 | Plan: docs/plans/slices/S06-control-plane.md | 01a1d039-0d2a-7007-bcd8-29bb24f36b54 |
| S06a | mcp_server signed channel — both directions | archived | 1 | 1 | Plan: docs/plans/slices/S06a-mcp-server-channel.md | 01a1d039-0d2a-779c-8d89-3bc79003b513 |
| S06b | Agent direct interface — the conveyor's own MCP surface | closed | 1 | 1 | Plan: docs/plans/slices/S06b-agent-direct-interface.md | 01a1d039-0d2a-7ea9-b809-929452f221fd |
| S06c | MCP tasks — a long-running project asks for input | closed | 1 | 1 | Plan: docs/plans/slices/S06c-mcp-tasks.md | 01a1d039-0d2b-7542-9574-e961ffd1b597 |
| S06d | Interaction connector standard — web, Telegram, MCP first | closed | 1 | 1 | Plan: docs/plans/slices/S06d-connector-standard.md | 01a1d039-0d2b-7b80-93fe-c1daf60c5c1f |
| S07 | Requirements, catalogues, revisions, quality scoring, search | closed | 1 | 1 | Plan: docs/plans/slices/S07-requirements-search.md | 01a1d039-0d2c-7322-b2f9-4dd041153894 |
| S08 | Governance, modelling, render and export | closed | 1 | 1 | Plan: docs/plans/slices/S08-governance-modelling.md | 01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2 |
| S09 | Documents, repositories, secrets, workers UI, reports/metrics, billing display | closed | 1 | 1 | Plan: docs/plans/slices/S09-documents-integrations.md | 01a1d039-0d2d-71f1-a403-c9abe52c1888 |
| S10 | Copilot / AG-UI — one action surface, proposals, conversations | closed | 1 | 1 | Plan: docs/plans/slices/S10-copilot-ag-ui.md | 01a1d039-0d2d-787e-853e-fef542ec8815 |
| S11 | Processes, steps and SOPs — executable documentation | closed | 1 | 1 | Plan: docs/plans/slices/S11-procedures.md | 01a1d039-0d2d-7ec6-aef0-4096ea66e7a4 |
| S12 | UI build-out | closed | 1 | 4 | Plan: docs/plans/slices/S12-ui-buildout.md | 01a1d039-0d2e-7585-8cb4-ab197d2e6dab |
| S13 | Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored | closed | 1 | 1 | Plan: docs/plans/slices/S13-n8n-engine.md | 01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e |
| S14 | Cutover — deploy, seed, rehearse, decommission fr / RM / Planka | active | 1 | 2 | Plan: docs/plans/slices/S14-cutover.md | 01a1d039-0d2f-75f2-a1fb-aa95893aa206 |
| S15 | Capability, knowledge and memory | active | 1 | 2 | Plan: docs/plans/slices/S15-capability-knowledge-memory.md | 01a1d039-0d2f-7ca0-9d3d-534ca7d673fb |
| S16 | Inference ledger and prompt audit | closed | 1 | 1 | Plan: docs/plans/slices/S16-inference-audit.md | 01a1d039-0d30-72a1-9bba-29fadf6170cf |
| S17 | Native benchmark harness | active | 1 | 1 | Plan: docs/plans/slices/S17-benchmark-harness.md | 01a1d039-0d30-794f-bd53-c72986b18e60 |
| S18 | Kata continuous improvement | active | 1 | 2 | Plan: docs/plans/slices/S18-kata-improvement.md | 01a1d039-0d30-7f95-9d93-30eaabfec6da |
| S19 | Eval builder | active | 1 | 3 | Plan: docs/plans/slices/S19-eval-builder.md | 01a1d039-0d31-77b6-80e2-1c7205d63f99 |
| S20 | Eval hillclimb | active | 1 | 1 | Plan: docs/plans/slices/S20-eval-hillclimb.md | 01a1d039-0d31-7d0f-ab1f-16240952e223 |
| S21 | S21 | active | 1 | 1 | Plan: docs/plans/slices/S21-message-construction.md | 01a1d039-0d32-71f6-bad4-81493c102060 |
| SPEC-V2 | SPEC V2 — the organisational operating model | closed | 1 | 1 | Programme-level unit (plan: docs/SPEC_V2.md) | 01a1d039-0d39-7f3b-bd04-211f7dfe1e50 |
| T0 | Model and contracts | active | 1 | 3 | SPEC_V2 slice T0 (docs/SPEC_V2.md §12) | 01a1d039-0d32-7734-98da-fb7f1e2386c7 |
| T1 | Plan spine | closed | 1 | 2 | SPEC_V2 slice T1 (docs/SPEC_V2.md §12) | 01a1d039-0d32-7c81-8365-371217d16ef7 |
| T10 | SAFe cadence and MSP tranches | active | 1 | 1 | SPEC_V2 slice T10 (docs/SPEC_V2.md §12) | 01a1d039-0d36-70c1-a5e8-f50956c5e3f9 |
| T11 | Metrics, metering and maturity | closed | 1 | 2 | SPEC_V2 slice T11 (docs/SPEC_V2.md §12) | 01a1d039-0d36-782b-8b18-ff07a64dedbe |
| T12 | One organisation loop | active | 1 | 1 | SPEC_V2 slice T12 (docs/SPEC_V2.md §12) | 01a1d039-0d36-7de8-891c-4d3dcf110cf5 |
| T13 | Tool platform | active | 1 | 2 | SPEC_V2 slice T13 (docs/SPEC_V2.md §12) | 01a1d039-0d37-730f-8f8a-2f50e5a0933d |
| T14 | Estate toolkits | closed | 1 | 1 | SPEC_V2 slice T14 (docs/SPEC_V2.md §12) | 01a1d039-0d37-7896-adfb-fa7bd2279dfd |
| T15 | Tool authoring and BYO | active | 1 | 1 | SPEC_V2 slice T15 (docs/SPEC_V2.md §12) | 01a1d039-0d37-7f20-9959-979c31daeb5e |
| T16 | SOP, RDF/OWL and process-document ingestion | closed | 1 | 1 | SPEC_V2 slice T16 (docs/SPEC_V2.md §12) | 01a1d039-0d38-76fb-9394-b75934d16fcd |
| T17 | Tenant asset authoring | active | 1 | 1 | SPEC_V2 slice T17 (docs/SPEC_V2.md §12) | 01a1d039-0d38-7db1-b685-d76bd4cebf47 |
| T2 | Decision ladder | closed | 1 | 1 | SPEC_V2 slice T2 (docs/SPEC_V2.md §12) | 01a1d039-0d33-7282-b7b0-6dde32c38ab1 |
| T3 | PM job | closed | 1 | 1 | SPEC_V2 slice T3 (docs/SPEC_V2.md §12) | 01a1d039-0d33-7915-8833-75f4dc31cc07 |
| T4 | Kanban coach | active | 1 | 1 | SPEC_V2 slice T4 (docs/SPEC_V2.md §12) | 01a1d039-0d33-7e7e-890e-b437b0c78db9 |
| T5 | Kata | active | 1 | 2 | SPEC_V2 slice T5 (docs/SPEC_V2.md §12) | 01a1d039-0d34-73db-975e-5d178d729cef |
| T6 | Development project | active | 1 | 1 | SPEC_V2 slice T6 (docs/SPEC_V2.md §12) | 01a1d039-0d34-7973-8989-0b83246fc888 |
| T7 | Operations | closed | 1 | 2 | SPEC_V2 slice T7 (docs/SPEC_V2.md §12) | 01a1d039-0d34-7f89-a0be-f3de3c9f540e |
| T8 | Organisational memory | active | 1 | 1 | SPEC_V2 slice T8 (docs/SPEC_V2.md §12) | 01a1d039-0d35-76bb-a22e-be49e3e95d16 |
| T9 | TOGAF ADM capability | active | 1 | 1 | SPEC_V2 slice T9 (docs/SPEC_V2.md §12) | 01a1d039-0d35-7bd1-945d-cea12c5dfd6d |

_Source: programme.json#/projects_

## Organisation and skills

The organisation record holds 27 rows: 22 jobs and 5 departments. Of the jobs, 5 are active and 17 draft; the families are architecture (1), engineering (5), improvement (3), knowledge (1), operations (3), product (4), release (1), verification (4). The first table renders all 22 job rows.

| Key | Name | Family | Executor | Status | Model | Limits | Departments | Authority | ID |
|---|---|---|---|---|---|---|---|---|---|
| architect | Architect | architecture | internal_agent | active | router/high | 16 turns · 60k tokens · $4.00 | delivery | draft contracts and ADRs; no merge | 01a1db6b-4efe-73bf-9e8b-004de1b88c50 |
| backend_engineer | Backend engineer | engineering | internal_agent | active | router/medium | 12 turns · 40k tokens · $2.50 | delivery | implement, test, propose PR | 01a1db6b-4ef7-7e90-accc-c4d025595477 |
| data_engineer | Data engineer | engineering | not set | draft | not set | not set | delivery | not set | 01a1db6b-4f0e-7ded-9a2c-42628510422a |
| frontend_engineer | Frontend engineer | engineering | not set | draft | not set | not set | delivery | not set | 01a1db6b-4f0d-7d9c-a925-a60e124a0657 |
| incident_commander | Incident commander | operations | not set | draft | not set | not set | operations | not set | 01a1db6b-4f16-7551-9c4b-0850b18d2647 |
| kanban_coach | Kanban coach | improvement | procedure | active | laya | closed sets · no LLM remedy | improvement | triage + remedy within the closed set | 01a1db6b-4f04-7c14-9fb0-89c1b1f802a6 |
| kata_facilitator | Kata facilitator | improvement | not set | draft | not set | not set | improvement | not set | 01a1db6b-4f1a-703c-a4c6-64260c850671 |
| measurement_engineer | Measurement engineer | improvement | not set | draft | not set | not set | improvement | not set | 01a1db6b-4f1b-7180-86f8-f991cb9b78d0 |
| performance_engineer | Performance engineer | verification | not set | draft | not set | not set | verification | not set | 01a1db6b-4f15-77f1-97d2-74fa066e7869 |
| platform_engineer | Platform engineer | engineering | not set | draft | not set | not set | delivery | not set | 01a1db6b-4f0f-7b77-ab6f-5b49038bef37 |
| platform_operator | Platform operator | operations | not set | draft | not set | not set | operations | not set | 01a1db6b-4f17-71cf-b84b-73a675ff91f2 |
| pm | PM | product | procedure | active | laya + router/small | 8 turns · 20k tokens · $1.00 | project office | create/close project; never sole approver | 01a1db6b-4f01-7876-8daa-e701c00b3ea8 |
| portfolio_analyst | Portfolio analyst | product | not set | draft | not set | not set | project office | not set | 01a1db6b-4f19-7072-af61-f501850b6cbf |
| product_owner | Product owner | product | not set | draft | not set | not set | delivery | not set | 01a1db6b-4f0b-7602-a195-6efa4f9cbce7 |
| programme_manager | Programme manager | product | not set | draft | not set | not set | project office | not set | 01a1db6b-4f17-7e76-838d-590d71578ad1 |
| qa_engineer | QA engineer | verification | not set | draft | not set | not set | verification | not set | 01a1db6b-4f13-7822-8c9a-09e67d5670e0 |
| release_manager | Release manager | release | not set | draft | not set | not set | delivery | not set | 01a1db6b-4f11-75a6-bec6-675c8fd11224 |
| reviewer | Reviewer | verification | not set | draft | not set | not set | delivery | not set | 01a1db6b-4f10-770d-be8c-c29b6de7587f |
| security_reviewer | Security reviewer | verification | not set | draft | not set | not set | verification | not set | 01a1db6b-4f14-77ac-b57f-de88b8df0a04 |
| sre | SRE / on-call | operations | internal_agent | active | router/medium | 10 turns · 30k tokens · $3.00 | operations | read-first; write behind a gate | 01a1db6b-4f07-7bbb-bc27-823f9fc63ce7 |
| tech_lead | Tech lead | engineering | not set | draft | not set | not set | delivery | not set | 01a1db6b-4f0c-7bd5-940f-3674a1ddf7fd |
| technical_writer | Technical writer | knowledge | not set | draft | not set | not set | delivery | not set | 01a1db6b-4f12-74a5-93cd-e4a7651a6b47 |

The second table renders the 5 departments by ordinal; delivery is the only department marked primary.

| Ordinal | Name | Primary | ID |
|---|---|---|---|
| 1 | delivery | true | 01a1db6b-4ef2-7d79-ad7f-135d66dfaa12 |
| 2 | verification | false | 01a1db6b-4ef3-7da9-87a6-3e9599cfb591 |
| 3 | operations | false | 01a1db6b-4ef4-7958-a473-1c4b76ecd553 |
| 4 | project office | false | 01a1db6b-4ef5-75ab-9543-a576ee5dcc1e |
| 5 | improvement | false | 01a1db6b-4ef5-7f96-969a-4531d4bbab19 |

_Source: organisation.json#/jobs, organisation.json#/departments_

## Current, intermediate and target states

The baseline record holds 21 rows: 1 boundary, 1 governance, 1 management and 18 scope baselines. The three programme-level rows are version 2; the 18 project scope baselines are version 1. Every scope snapshot is recorded frozen (18 rows), and all rows name conveyor-e2e as the taker and conveyor-approver as the approver.

| Kind | Project | Frozen | WBS rows | Taken at | Version | ID |
|---|---|---|---|---|---|---|
| boundary | programme-level | not set | not set | 2026-11-21T01:12:52.166054+00:00 | 2 | 01a1fba9-d095-757c-91ed-afd21ecfa960 |
| governance | programme-level | not set | not set | 2026-11-21T01:12:38.435315+00:00 | 2 | 01a1fba9-9afd-72e3-b41b-dc4287153c35 |
| management | programme-level | not set | not set | 2026-11-21T01:12:11.15688+00:00 | 2 | 01a1fba9-308c-7cde-9d00-edb7f483f3af |
| scope | 01a1d039-0d26-7573-9b0c-e0f60af92003 | true | 1 | 2026-11-21T17:48:43.761438+00:00 | 1 | 01a1ff39-8d6e-7270-b2ba-9d235eb28b83 |
| scope | 01a1d039-0d27-724c-9bae-af96b2d926b1 | true | 1 | 2026-11-21T17:39:52.695711+00:00 | 1 | 01a1ff31-72ec-766e-8ad3-227d927f64ab |
| scope | 01a1d039-0d27-7b45-abb5-bf851a4c3d4a | true | 1 | 2026-11-21T19:12:12.47338+00:00 | 1 | 01a1ff85-faae-7c2e-b897-fe957985ca78 |
| scope | 01a1d039-0d28-743b-86c7-0d0698ed69c1 | true | 1 | 2026-11-21T23:14:08.772733+00:00 | 1 | 01a20063-7af8-727b-b092-24de3821d204 |
| scope | 01a1d039-0d28-7eb6-a62a-f420e742595c | true | 11 | 2026-11-22T08:18:56.640334+00:00 | 1 | 01a20256-44d0-731d-b345-fffc5f3ac9e8 |
| scope | 01a1d039-0d32-7734-98da-fb7f1e2386c7 | true | 1 | 2026-11-21T18:03:45.609503+00:00 | 1 | 01a1ff47-5043-73f7-b18d-2fc03832c96a |
| scope | 01a1d039-0d32-7c81-8365-371217d16ef7 | true | 1 | 2026-11-21T19:17:22.31215+00:00 | 1 | 01a1ff8a-b4f0-7e6e-9cc7-4231076e1039 |
| scope | 01a1d039-0d33-7282-b7b0-6dde32c38ab1 | true | 1 | 2026-11-21T23:06:21.585567+00:00 | 1 | 01a2005c-5a4f-7eb5-a004-ccb5545eb6fb |
| scope | 01a1d039-0d33-7e7e-890e-b437b0c78db9 | true | 1 | 2026-11-22T09:19:40.844998+00:00 | 1 | 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72 |
| scope | 01a1d039-0d35-7bd1-945d-cea12c5dfd6d | true | 1 | 2026-11-22T09:05:00.383623+00:00 | 1 | 01a20280-71de-7b06-9086-ae0158bfd36f |
| scope | 01a1d039-0d36-70c1-a5e8-f50956c5e3f9 | true | 1 | 2026-11-22T09:14:52.60631+00:00 | 1 | 01a20289-7be3-7e47-afe0-f6b1f82f1892 |
| scope | 01a1d039-0d36-782b-8b18-ff07a64dedbe | true | 1 | 2026-11-21T19:22:22.038135+00:00 | 1 | 01a1ff8f-47cb-78cf-9db8-d98d863e7dd0 |
| scope | 01a1d039-0d37-730f-8f8a-2f50e5a0933d | true | 1 | 2026-11-22T08:55:18.027529+00:00 | 1 | 01a20277-9131-7ee2-acad-7e40ffa8f947 |
| scope | 01a1d039-0d37-730f-8f8a-2f50e5a0933d | true | 2 | 2026-11-22T08:57:26.477641+00:00 | 1 | 01a20279-854d-79f6-a751-a34d51be7589 |
| scope | 01a1d039-0d39-7414-b43c-450de170ffe1 | true | 1 | 2026-11-21T17:53:56.128695+00:00 | 1 | 01a1ff3e-51c4-75b1-9db1-a2f729dd10b8 |
| scope | 01a1d039-0d39-79ce-84b6-1173b94bc67f | true | 4 | 2026-11-21T11:23:26.290608+00:00 | 1 | 01a1fdd8-cff3-7cd9-9535-26fed3d5836b |
| scope | 01a1d039-0d39-7f3b-bd04-211f7dfe1e50 | true | 1 | 2026-11-21T17:58:45.10455+00:00 | 1 | 01a1ff42-ba64-7670-b694-99bb4b1354e5 |
| scope | 01a1dcb8-d24b-76de-b901-56fd56e001bc | true | 1 | 2026-11-21T01:21:28.099656+00:00 | 1 | 01a1fbb1-b05c-76b6-a5ac-7186fb859dcc |

_Source: msp.json#/programme_baselines, msp.json#/project_baselines_
