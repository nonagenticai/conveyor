---
document_id: "01a27597-4845-77ad-8ae6-673e786f1bc4"
version: 1
title: "User stories — S21 Message construction (retrospective, 2026-11-28)"
project: "S21"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:41:22.650726+00:00"
---

# User stories — S21 Message construction (retrospective, Phase G)

## Personas

Four personas carry the stories: a tenant admin who authors prompt recipes and release anatomy under `prompts:write` and `jobs:write`; an internal agent that executes one step and must receive only the sources the selector chose and the tools the grant enables; a person at the L3 gate who decides a parked draft; and an operator or auditor who must explain a past model call without reading a stored prompt. The SRO and the Architecture Board read the outcome, not the run.

## Stories

- As a tenant admin, I want to author a recipe with section kinds, selectors and a character ceiling and activate an immutable version, so that the prompt a run compiles is a governed instrument rather than a template edited in place.
- As an internal agent, I want exactly the procedure, capability and role, knowledge, memory and card sources this step needs, in trust order, so that the instruction block cannot be preceded by tenant-supplied text.
- As a person at the L3 gate, I want to decide a parked draft and have the resume apply it without another model call, so that generated content reaches a card only through a decision that names it.
- As an auditor, I want each recorded call to carry its recipe pin and a 64-hex hash, so that I can move from a finding to the call and to the text it was found against.

## Scenarios

S1 a required procedure with no source refuses by name before a model call. S2 the same recipe and facts compile byte-identically. S3 a card change moves the hash and another tenant's card does not. S4 an over-budget section refuses with its measured size. S5 the audit names `(prompt_ref, prompt_sha256)`. S6 a handover parks the run and a person's approval applies the draft. S7 `cards.assign` writes the binding, the note and the bound run in one transaction. S8 a release with an unresolved required kind refuses `409 release_not_ready`.

## Verify

The offline check is `python3 scripts/rework-content-check.py --project S21 --content docs/evidence/rework/tranche-9/rework-content-S21.json --snapshot /tmp/snap-9c/data --wsjf 9,6,7,8 --closes false`, followed by the factory run and its receipt assertion. The product half is the suites the plan names — prompt compile and catalogue, recipes, memory and knowledge, the executor and internal-agent runtimes, draft apply, card binding, run memory, card handoff, the decision ladder, ladder laya and organisation — read at the pinned snapshot; the live wire proof remains blocked on the licensed caller.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #15 — S21 — tenant recipe authoring and memory selection into the compiled prompt
  - #581 — add: the internal_agent executor runtime and its tool grant
  - #590 — add: the applying gate — a handover parks the run and the approval applies the draft
  - #599 — add: the work package's run — card binding, memory write-back and the live model/laya proof
  - #612 — add: the run's episodic memory — prior steps in the compiled prompt and honest hot/digest
  - … and 6 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a22b3b-0434-74b5-8021-0ca8039f01a0.html`.

## Notes

- Scope: the stories of S21 — Message construction (the compiled prompt); the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
