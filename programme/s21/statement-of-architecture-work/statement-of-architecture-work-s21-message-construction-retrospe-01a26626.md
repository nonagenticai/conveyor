---
document_id: "01a26626-382e-700e-9a8c-0c8e51f3383e"
version: 1
title: "Statement of Architecture Work — S21 Message construction (retrospective, 2026-11-28)"
project: "S21"
unit: ""
category: "statement-of-architecture-work"
published_at: "2026-12-11T18:05:52.673890+00:00"
---

# Statement of Architecture Work — S21 Message construction (retrospective, Phase G)

## Assignment

The architecture work assigns S21 the compiled prompt as a product surface: a recipe with authored sections and a ceiling, a selector that chooses concrete sources per run, a pure compiler that renders them in trust order and hashes the text, an `internal_agent` executor that dispatches on a typed release anatomy under a closed tool grant, an L1 laya gate that makes its own call and records the exchange it verified, an L3 human gate that applies a draft, memory that carries the run's prior steps and the card's handoff note, and a release that compiles its knowledge layers or refuses. The statement is retrospective: it records the assignment the plan set and the state the 2026-11-28 snapshot carries.

## Scope

In scope are the five tables and the migrations that add them, the recipe, handoff, ladder, option and organisation-layer actions, the `prompts:read` and `prompts:write` scopes, and the prompt, memory, knowledge and executor modules across eleven build steps. Out of scope are a second prompt compiler, PDDL as storage, the executor budget mechanism the plan assigns to another lane, an external runtime, any UI, parent-run memory in a child's prompt, a claim or lane verb, and the programme record itself, which this pack does not own.

## Responsibilities

The programme architect authors this retrospective set under the standing delegation; the Architecture Board reviews the Phase A–D artefacts and the statement; the SRO is accountable for the capability and the tranche outcome; a tenant admin holds `prompts:write` and `jobs:write` to author recipes and release anatomy; the internal agent receives only the sources the selector chose and the tools the grant enables; and a person holding the approval decides the L3 gate, because the approval writer enforces `decided_by_kind = human`. The session that authored this pack is not the accepting role, so the separation of duties holds.

## Acceptance criteria

The gate is the plan's §9 acceptance: a required source refuses by name before a model call; equal facts compile byte-identically; the card moves the hash and another tenant's card does not; an over-budget section refuses with the measured size and never truncates; and the audit names `(prompt_ref, prompt_sha256)`. Each build step adds its named suites and its receipt, and the project-level manifest is `acceptance/programme/S21.toml`. The live proof is recorded as blocked on the licensed caller rather than counted as met.

## Contract

The contract commits to one compiler for every source, one retrieval path called with no transaction open, one executor dispatch keyed by `ExecutorKind`, one `pub(crate)` apply helper shared with the resume worker, the compiled text never stored, and the model's surface as the intersection of the run's bound tools, the enabled grants and both effect ceilings. It also commits to the recipe pin and the SHA-256 as the call's provenance and to `documents.update` staying closed to generated drafts. The project stays active; this contract does not close it.
