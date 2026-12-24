---
document_id: "01a27597-4105-7155-bd0b-11be8b0a4f15"
version: 1
title: "Inception Analysis — S21 Message construction (retrospective, 2026-11-28)"
project: "S21"
unit: ""
category: "inception-analysis"
published_at: "2026-12-14T17:41:18.737832+00:00"
---

# Inception Analysis — S21 Message construction (retrospective, Phase G)

## Current state

Before S21 the message was a fixed five-section template: the prompt catalogue held a recipe and the pure renderer compiled it, but the run selected no sources, memory never reached the prompt, a generated draft could be attached without a decision that named it, and a release never compiled its knowledge layers. The slice plan records the seam as real — exact-pin resolution, a pure renderer and a recorded hash — and the work as eleven build steps that turn the compile into a selection and budget step over many candidate sources. At the 2026-11-28 readiness snapshot the record measures the project built and all nine linked issues are closed; the production-derived record carries the project row closed inside tranche 9, the manifest pins active, and the factory's first act reopens it before the rework.

## Reuse sources

The plan reuses S15's capability, capability_agent and capability_knowledge rows, S16's prompt audit, S13's `agent.run`, S11's procedure and step rows and S09's `retrieval.query` and `strata` packs, and inside this tree it reuses the prompt catalogue and pure renderer from the v1 seam, the T0 executor contract, the bound-tool projection and the existing approval, job and memory primitives rather than adding a parallel escalation or queue. Each reuse is a live row, action or module at the same snapshot, so the build extends a seam instead of forking one.

## Build vs reuse

The build side is the selector with kinds, limits and a deterministic order; the recipe CRUD surface with one draft and one active version per key; card-scoped memory selection with its ids inside the hash; the `internal_agent` executor and its closed tool grant; the applying gate with its parked run and resume worker; the declared request source; the handoff's one transaction; and the L1 laya gate that makes and verifies its own call. Refused by the plan: a second prompt compiler, PDDL as storage, an external runtime, a second retrieval path, a second apply path and the executor budget mechanism, which another lane already owns.

## Risks

Three risks are carried. A later unit could reconstruct a prompt in its own code and record a hash that covers a different text, which the one-compiler rule and the recorded `(prompt_ref, prompt_sha256)` pair are there to prevent. The live wire proof against the real inference-router and laya bridge is blocked on the estate's licensed caller, so the product's live evidence is absent while its suites are green. And tenant-authored recipes widen the authoring surface, with the compiler's trust sort and measured budget as the only invariants a tenant-authored version must still pass.
