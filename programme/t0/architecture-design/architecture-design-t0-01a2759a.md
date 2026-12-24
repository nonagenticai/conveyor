---
document_id: "01a2759a-6441-7526-ae39-9f9054e00372"
version: 1
title: "Architecture Design — T0"
project: "T0"
unit: "T0"
category: "architecture-design"
published_at: "2026-12-14T17:45:42.868459+00:00"
---

# Architecture Design — T0

## Context and boundary
T0 is the first V2 spine slice, "Model and contracts": approve V2, install the ownership matrix, the `industry`/`department`/`job_catalogue`/`job_release`/`job_binding` model, the decision-ladder types and the internal `Executor` contract with two live kinds and an extensible `executor_kind`. It sits at the front of §12's order — T1 after T0, T2 after T1, T3 after T2, T13 after T2 — and T0–T3 plus T13 are named as the first three months of work. The gate is executable: a job is created in the conveyor, a release is published, a binding pins its hash, a run on a retired binding refuses `409 job_binding_stale`, no concept has two stores, and a test-only third executor kind registers without editing the run path. The boundary is the model and its contracts, not the roles or features that bind to them; later slices may not invent their own store or executor.

## Aggregates, tables and actions
The slice installs the organisation spine's five tables — `industry`, `department`, `job_catalogue` (the position: key, placement, status; not V1's durable `job` queue), `job_release` (immutable compiled release with content hash, snapshot and status) and `job_binding` (`job_key`, `release_hash`, capability/procedure/executor, `status ∈ draft|active|retired`, `version`, `meta { department_scope[], authority, limits_override? }`) — plus the decision-ladder types. `job_binding` is the join of a position to its release, capability, procedure and executor: it is tenant-scoped, pins one immutable release through `release_hash` + `release_snapshot` JSONB, stores `executor_kind`, and refuses creation with neither a `procedure_id` nor a `capability_agent_id`. The Executor contract has two live kinds: `procedure` (a deterministic sequence of steps, no model of its own) and `internal_agent` (generation over a compiled prompt from knowledge, episodic memory, the PDDL request and the curated tool list). §12 names no individual action for T0; the observable lifecycle is the one §10.4's organisation family exposes — `industries.*`, `departments.*`, `jobs.create|update|release|retire`, `job_releases.publish|retire`, `job_bindings.create|retire|list` — with a release change being a new binding and a gate rather than an in-place update. The decision-ladder types are defined here; T2 builds the `decision` tables and the laya client.

## Decisions
The first decision is the approval of V2 itself, with the ownership matrix as the contract: one record per fact (P1/D33), no concept stored in two systems, and systems joining by pinned reference. The second is the binding decision D38: `job_key` + `release_hash` + immutable `release_snapshot` + capability/procedure/executor, with a retired binding or a release that is not the binding's pin refused `409 job_binding_stale` before any model call, and the check internal — no catalogue call, no caller-declared hash. The third is the executor seam D61: one internal `Executor` contract, `procedure` and `internal_agent` as two implementations, and `executor_kind` as an extensible enum rather than a branch through the run path; adding a kind is a new implementation plus one enum value. An external runtime is an explicit non-goal until four conditions hold: a generic work-packet ingress returning per-step evidence the conveyor can verify, governance at the boundary, separate owners and roadmaps, and beating the internal agent on the conveyor's own benchmark. The design also fixes the authoring rule: a job is one record with one owner (D33), every field lives in the conveyor's catalogue or immutable release, and a draft catalogue may be generated from the derivation chain but a person curates it into published jobs.

## Acceptance
The gate has four properties: a job is created, a release is published, and a binding pins its hash; a run on a retired binding refuses `409 job_binding_stale`; no concept has two stores; and a test-only third executor kind registers without editing the run path. The slicing rule adds the local proof requirement — compose + real Postgres + integration tests before the slice is called done — and the release-drift refusal must happen before any model call with the refusal naming the binding's release hash and the requested one. The no-duplicate-store property is the gate's check that a concept is not stored twice, and the executor property is the first check that adding a kind does not edit the run loop. No later slice owns a second executor, a second decision store or a second owner for the spine's facts.

## Architecture artefacts
The artefacts are the ownership matrix, the `job_catalogue`/`job_release`/`job_binding` schema, the decision-ladder types and the `Executor` contract; they are the architecture contract to which T1–T17 bind. The binding's frozen `release_snapshot` is the pinned artefact, like a lockfile, and the run records the binding and the resolved release it actually used. The §4.4 binding shape, the §4.5 executor table and the §10.3 data-model rows are the design record; no diagram or typed `architecture_artifact` row is named by §12 for T0. The proof artefacts are the gate's job/release/binding scenario, the `409 job_binding_stale` test and the test-only third-kind registration.

Sources: docs/SPEC_V2.md §12, §3, §4.2, §4.4–§4.5, §10.1, §10.3–§10.4
