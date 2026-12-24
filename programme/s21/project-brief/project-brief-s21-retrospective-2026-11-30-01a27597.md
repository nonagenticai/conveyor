---
document_id: "01a27597-4f9d-7401-89f4-1ca45bd2ae07"
version: 1
title: "Project Brief — S21 (retrospective, 2026-11-30)"
project: "S21"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:41:22.682137+00:00"
---

# Project Brief — S21 Message Construction (retrospective, 2026-11-28)

## Outcome

Every model call carries a compiled prompt the run selected for this step: the procedure, the capability and its role, pinned knowledge, the run's prior steps and the card's memory, the declared request and the card's data, rendered in trust order with a recipe pin and a 64-hex SHA-256 recorded. A generated draft reaches a card only through an L1 laya decision or an L3 human approval that names it, and a release compiles its knowledge layers or refuses. The owner ruling of 2026-11-09 sets the frame: a prompt is a run-time compilation stored in Postgres, not a template.

## Boundary

S21 owns the compiler, the recipe lifecycle, the executor runtime's message half, the applied-draft gate, the memory selection and the release's knowledge layers. It does not own a second compiler, PDDL as storage, an external runtime, the executor budget mechanism (the #526 lane's `v1-p75-1`), any UI, parent-run memory in a child's prompt, a claim or lane verb, or the programme record. The judge's SOP document stays in the process judge; laya is not a prompt source.

## Reuse sources

The plan names S15's capability and knowledge tables, S16's prompt audit, S13's `agent.run`, S11's procedure steps and S09's `retrieval.query` and `strata` packs as the seams it extends. Inside the tree it reuses `prompt` and `prompt_section` from migration 0030, the pure renderer in `conveyor_domain::prompt`, the T0 executor contract and the #556/#568 bound-tool projection, and the existing approval and job primitives rather than adding a parallel escalation or queue.

## Inception units

Eleven build steps: budgets and the role component; the plan projection and declared step outputs; the work-package prompt envelope (#15); the `internal_agent` executor runtime and its tool grant (#581); the applying gate (#590); the work package's run (#599); the run's episodic memory (#612); the Request source (#624); the handoff (#649); the L1 laya gate (#656); and the level closing — apply on accept, prompt_ref required, the authorable ceiling and the release layers (#697). Each step names its suites and its receipt.

## Dependencies

The project's recorded dependencies are S09, S11, S13, S15, S16, T2 and T13. All nine linked issues (#15, #581, #590, #599, #612, #624, #649, #656, #697) are closed at the snapshot. The budget mechanism is the #526 lane's and is not carried here. The live wire proof depends on an owner-provisioned licensed caller and reachable inference-router and laya bridge, and the receipt records the proof as blocked on that caller.

## Acceptance

`acceptance/programme/S21.toml` carries the project-level acceptance, and the plan's §9 is its content: a required source refuses by name before a model call; equal facts compile byte-identically; the card moves the hash and another tenant's card does not; an over-budget section refuses with its measured size; and the audit names `(prompt_ref, prompt_sha256)`. Each step's build record adds its measured suites and reversal proofs; a green product gate at this snapshot is the build lane's to report, not this pack's to claim.

## Capabilities

Six. Author the recipe: a tenant admin creates a draft with sections, selectors and a ceiling, and activates or retires versions. Compile the request: the run's sources become one hashed prompt in trust order. Execute the work package: one step under the release anatomy with a closed grant. Gate and apply: L1 or L3 decides and the one helper applies. Hand off the card: binding, note as memory and the bound run in one transaction. Pin the release: typed grants and compiled knowledge layers.

## Plan

The plan is `docs/plans/slices/S21-message-construction.md`, status built, with its §10–§23 build records and the receipts `docs/evidence/S21-PLAN.md`, `S21-WORKPACKAGE.md`, `S21-EXECUTOR.md`, `S21-APPLY.md`, `S21-RUN.md`, `S21-MEMORY.md`, `S21-REQUEST.md`, `S21-HANDOFF.md`, `S21-LAYA.md` and `S21-EXECUTION.md`. The project stays active: this brief accompanies the record set and the two declared outputs and does not close the project.
