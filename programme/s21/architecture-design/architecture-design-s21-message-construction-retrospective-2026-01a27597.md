---
document_id: "01a27597-4410-755f-8f71-b586cbac0c01"
version: 1
title: "Architecture Design — S21 Message construction (retrospective, 2026-11-28)"
project: "S21"
unit: ""
category: "architecture-design"
published_at: "2026-12-14T17:41:22.152831+00:00"
---

# Architecture Design — S21 Message construction (retrospective, Phase G)

## Context and boundary

The design places message construction at the run boundary: a recipe names section kinds and a character ceiling, a selector chooses concrete sources for this step, one compiler renders them in trust order and hashes the text, and the hash plus the recipe pin are the only record. In scope are the five tables and their migrations, the action families the plan lists, the prompt, memory, knowledge and executor modules, and the eleven build steps. Out of scope are a second compiler, PDDL as storage, an external runtime, a second retrieval or apply path, any UI, parent-run memory in a child's prompt, and the programme record itself.

## Aggregates, tables and actions

Five aggregates carry the design. `prompt` and `prompt_section` carry the versioned recipe with one draft and one active per tenant and key; `procedure_step.outputs` carries the declared dot-path outputs the plan projection checks; `decision_option_set` and its option rows carry the authored menu a choice-type policy is asked over; `organisation_layer` carries base, industry, department archetype, each department in declared order and the job; and the `inference_call` columns carry the call's identity. The actions are the recipe family, `cards.assign`, `ladder.prepare`, `laya.classify`, `ladder.evaluate`, the option and organisation-layer families, and `ladder.apply_draft` as the one apply path.

## Decisions

The recorded decisions are: budgets in characters, measured on the block as written, with `budget = measured` compiling and `measured - 1` refusing; the role from the capability binding rather than the run principal's scopes; the plan projection derived on demand and enforced at publish, never stored; park by default on an accepted draft, with the policy opting into apply; the prompt pin required for every active internal agent, so no model call runs without compiled text and a 64-hex hash; and the compiled text never stored, with source identities inside the hash's pre-image.

## Acceptance

The plan's §9 is the acceptance: a step whose recipe requires `procedure` and whose run has none fails by name before a model call; the same recipe and the same facts compile byte-identically, with hash equality as the test; changing the card moves the hash and changing an unrelated tenant's card does not; an over-budget section refuses with its measured size and never truncates; and the prompt audit names the compiled text it audited by `(prompt_ref, prompt_sha256)`. Each build step adds its own named suites and receipt, and the project-level acceptance is the manifest `acceptance/programme/S21.toml`.

## Architecture artefacts

The set is the seven mandatory Phase A–D artefacts at the delivery profile: the Stakeholder Map, the Driver/Goal/Objective Catalog, the Requirements Catalog and the Solution Concept Diagram at phase A; the Business Capability Map at phase B; the Data Entity/Data Component Catalog at phase C; and the Technology Standards Catalog at phase D, each with an authored body dated 2026-11-28 and linked to another artefact of the set. The Architecture Artefact Index documents their titles, order and link kinds, so the close gate can read one published document per category without re-reading the plan.
