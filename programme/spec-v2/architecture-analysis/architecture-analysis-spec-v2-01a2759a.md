---
document_id: "01a2759a-279f-7216-86ef-97ae5adcdc04"
version: 1
title: "Architecture Analysis — SPEC-V2"
project: "SPEC-V2"
unit: "SPEC-V2"
category: "architecture-analysis"
published_at: "2026-12-14T17:45:27.007299+00:00"
---

# Architecture Analysis — SPEC-V2

## Current state

`docs/SPEC_V2.md` is the adopted V2 operating model (status: adopted 2026-11-26; the V2 model is implemented and operating), and it keeps V1 (`docs/SPEC.md`) as the build record binding for the slices it defines while reopening no V1 slice. Section 12 opens by requiring each slice to be proved locally (compose + real Postgres + integration tests) before it is called done, and by building V2 on V1's S-slices rather than re-opening them. It defines four units — job, card, approval, run — and the organisation spine (industry → ordered department(s) → job), the work hierarchy (tenant → computed portfolio / programme → project → WBS → work package → run → step/attempt), the decision ladder and the executable TOGAF/SAFe/MSP/PMP rigour. Section 12 carries the delivery plan: T0–T20 plus T19F, each with a gate and the dependency line that orders them. The spec's scope is explicit: it is a general engine for project, continuous-line and line-management work, starting with IT development and operations, and it does not do customer care.

## Options considered

Each V2 decision is written as an answer that can be accepted, amended or rejected as a unit, and the spec records the alternatives it rejected: the conveyor owns its whole model rather than importing the agent platform's manifest (D33), with the agent as a user-interaction front end over MCP; one runtime with two live executor kinds behind one internal `Executor` contract and an external runtime deferred until four conditions hold (D46, D61); a computed portfolio read model rather than a portfolio row, and a programme defined by shared configuration plus a project dependency graph (D49); and metrics and C0–C5 maturity as computed read models with thresholds stored as configuration (D37, D52). The field comparison is explicit — CrewAI, ChatDev and n8n build agent conversations or flow execution, not positions, work products, gates, baselines and evidence — and the v4 lesson keeps the roles but deletes the generated-flow mechanism ("no generated flows; procedures are data; one engine"). Every gate is paired with a negative check, and "no speculative aggregate" (D40) is the rule that removes an unused table rather than defending it.

## Risks

Section 14 records twenty risks with mitigations: over-abstraction (P10, kill any table with zero use after one programme cycle), meta-job recursion (closed triage/remedy sets and a depth cap), reimplementation drift (the conveyor owns the model, no runtime import), LLM decision creep (generation has no transition path and a negative test per surface), governance theatre (every gate ships with a negative test and never-refused gates are flagged), release drift (`409 job_binding_stale` before any model call), tool sprawl and contract drift (one owner per service, probes, pinned toolkit versions) and meeting theatre (typed agenda items, a closed outcome set, policy quorum, and commitments with an owner and a date). The first checks are structural: the T0 gate registers a test-only third executor kind without editing the run path, a phase missing a mandatory artefact is refused, and a transition that never measured its baseline cannot report the benefit realized. The spec's limits are also explicit: no TOGAF/SAFe/PMP/MSP certification, no full ADM conformance, no ArchiMate modelling tool, no portfolio optimiser, no schedule solver and no benefit-forecasting model.

## Dependency map

Section 12's order is T0 → T1 → T2 → T3; T4 after T3; T5 after T2 and V1's S16–S20; T6 after T5 and T13; T7 after T2/T4 and T13; T9/T10 after T1/T3; T8 after T5; T11 continuous; T12 after all; T13 after T2; T14 after T13; T15 after T13 and T6; T16 after T2 and T13; T17 after T16 and T3; T18 starts after T0–T3 and closes after T12; T19 after T1–T3; T19F after T19 and T17; T20 after T0, T1 and T2. The first three months are T0–T3 plus T13, which installs the organisation spine and the tool spine before the jobs that use them. T9 and T10 may run in parallel once T1 and T3 exist, and their board and cadence binding to T19's meeting types is a follow-up integration unit (T19F), not a rebuild. The edge direction is spine first — no role, tool or UI slice precedes the model, decision or plan primitives it binds to.

Sources: docs/SPEC_V2.md
