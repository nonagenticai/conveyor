---
document_id: "01a27599-f74e-7348-b4b8-06d58ffa02b7"
version: 1
title: "Inception Analysis — T0"
project: "T0"
unit: "T0"
category: "inception-analysis"
published_at: "2026-12-14T17:45:11.020358+00:00"
---

# Inception Analysis — T0

## Current state

At T0's inception V2 exists as a written model and V1 is the live application: projects, boards, cards, runs, approvals, procedures, capabilities, capability agents, knowledge and memory bindings, the inference ledger, the SWE-bench harness, evals, hillclimb and the compiled-prompt pipeline, live on `conveyor.nonagentic.ai` (3 pods, health 200, deploy record 2026-11-10). V1 has no industry, department, job, release or binding, no decision-ladder types, no internal `Executor` contract and no ownership matrix. T0 is the first V2 slice — the dependency line is T0 → T1 → T2 → T3, with T0–T3 plus T13 as the first three months — so its job is to approve the model and install the spine the later jobs consume. The slice's gate is a job created in the conveyor, a release published, a binding pinning its hash, and a run on a retired binding refusing `409 job_binding_stale`.

## Reuse sources

V1's typed action registry, its run/approval/`action_invocation`/`event` primitives, the tenant and RLS machinery and the single Rust binary are the substrate T0 extends rather than replaces. The agent platform's KH concepts — industry → department(s) → job, immutable release, the compile order — are the proven shape for the catalogue, release and binding, reused as ideas and implemented by the conveyor (D33); no manifest is imported at runtime. V1's existing run path is the seam the internal `Executor` contract formalises: `procedure` and `internal_agent` are two live implementations behind one contract, with `executor_kind` an extensible enum (D46/D61). The ownership matrix (§10.1) is the seam contract that says which system owns each fact, and the tenant-configuration principle (P11) says policy values are versioned rows with platform defaults.

## Build vs reuse

Build the V2 approval and the ownership matrix; the `industry`, `department`, `job_catalogue`, `job_release` and `job_binding` tables; the decision-ladder types; and the internal `Executor` contract with the two live kinds and an extensible `executor_kind`. Reuse V1's primitives as the run, approval and action path the new aggregates join. Do not introduce a second store for any concept (P1), do not branch the run path per executor kind, and do not import the agent platform's manifest: the join is internal and `job_binding` references the conveyor's own rows. The gate is explicit — a test-only third executor kind must register without editing the run path, and no concept may have two stores.

## Risks

- **Two stores for one concept**: the ownership matrix is only a document unless tested. First check: a contract test per seam, and a review finding for any duplicate definition.
- **Executor kind as a branch**: a `match` through the run path makes the seam a lie. First check: a test-only third kind registers and runs without editing the run path.
- **Release drift**: a binding points at a superseded release. First check: the release is immutable, the binding pins its hash, a retired binding refuses `409 job_binding_stale`, and the run records the release hash it used.
- **Over-abstraction**: T0–T3 must stay the spine, not every future aggregate. First check: P10 — a table exists because a named procedure uses it and a metric reads it.
- **Policy in code**: a hard-coded threshold is a review finding. First check: every policy value is a tenant-scoped versioned row with a platform default (P11).

Sources: docs/SPEC_V2.md §12 (T0 row), §1.1–§1.2, §2, §10.1, §14 (R1, R3, R8), §15.1 (D33, D61)
