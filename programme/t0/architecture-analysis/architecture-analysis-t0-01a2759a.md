---
document_id: "01a2759a-2987-7126-bbef-16ef1ea49595"
version: 1
title: "Architecture Analysis — T0"
project: "T0"
unit: "T0"
category: "architecture-analysis"
published_at: "2026-12-14T17:45:27.827974+00:00"
---

# Architecture Analysis — T0

## Current state

Section 12 defines T0 as "Model and contracts": approve V2, the ownership matrix, `industry`/`department`/`job_catalogue`/`job_release`/`job_binding`, the decision-ladder types, and the internal `Executor` contract with two live kinds and an extensible `executor_kind`. The slice's boundary is V1: V2 slices build on V1's S-slices and do not reopen them, and T0 is the first of the spine slices that the rest of V2 binds to. Its gate has four executable properties — a job created, a release published and a binding pinning its hash; a run on a retired binding refusing `409 job_binding_stale`; no concept with two stores; and a test-only third executor kind registering without editing the run path. T0–T3 plus T13 are named as the first three months of work.

## Options considered

Section 12 does not record a separate options table for T0; the options it fixes are visible in the gate and the contract it names. The executor seam keeps one internal `Executor` contract with two live kinds and an extensible `executor_kind` rather than branching a third runtime through the run path, which is the option D61 records at near-zero cost while an external runtime stays an explicit non-goal until four conditions hold. "No concept has two stores" chooses one owner per fact over a mirrored model, which is D33's ownership rule in its T0 form. Approving the model and contracts before any role or tool feature chooses the spine-first order over feature-first delivery.

## Risks

The two risks the T0 gate names are a concept with two stores and an executor kind that edits the run path, and each is checked by its own gate property rather than asserted. Release drift is the third: a run on a retired binding, or on a release that is not the binding's pin, must refuse `409 job_binding_stale` before any model call, and the check is internal with no catalogue call and no caller-declared hash (D38). The decision-ladder types are also T0's, so an unpinned decision cannot be reconstructed later, and the gate's no-duplicate-store property is the first check against a second decision store appearing in T2. The ownership matrix is the remaining risk: an ambiguous owner shows up as a duplicate store, which is exactly the property the gate refuses.

## Dependency map

T0 is first in section 12's chain: T1 after T0, T2 after T1, T3 after T2, and T13 after T2; T18 starts after T0–T3, T19 after T1–T3 and T20 after T0, T1 and T2. T0–T3 plus T13 are the first three months, so every other V2 slice is downstream of this spine. The direction is one-way: T0 supplies the catalogue/release/binding model, the decision-ladder types and the `Executor` contract that T1–T17 bind to, and no later slice invents its own executor or store. T11 is continuous and reads the rows T0 creates; it does not gate T0.

Sources: docs/SPEC_V2.md (§12, §15.1)
