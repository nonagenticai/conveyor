---
document_id: "01a27597-484c-771f-a0a7-0de647565ee5"
version: 1
title: "Acceptance criteria — S21 Message construction (retrospective, 2026-11-28)"
project: "S21"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:41:20.927370+00:00"
---

# Acceptance criteria — S21 Message construction (retrospective, Phase G)

## Scenarios

The acceptance is the plan's §9 five criteria, each also carried at step level: a required source refuses by name before a model call; the same recipe and facts compile byte-identically with hash equality as the test; a card change moves the hash while another tenant's card does not; an over-budget section refuses with the measured size and never truncates; and the audit names the compiled text by `(prompt_ref, prompt_sha256)`. The step records add the recipe lifecycle, the parked run and resume, the handoff transaction and the release's knowledge layers.

## Verify commands

`python3 scripts/rework-content-check.py --project S21 --content docs/evidence/rework/tranche-9/rework-content-S21.json --snapshot /tmp/snap-9c/data --wsjf 9,6,7,8 --closes false` proves the pack against the pinned snapshot; the factory command applies it and writes the project receipt. The product evidence remains the named suites and their receipts, read as the plan's measured records; since the owner direction of 2026-11-20 retired local compilation, the compile and lint verdict is the GitHub-hosted preflight and the PR's CI, with every filtered test named before it is run.

## Results

The plan's build records report the measured suites: prompt compile 7/7, store prompt catalogue 5, prompt recipes 7/7, domain prompt memory 8, prompt knowledge 4/4, the store memory suite 4, executor runtime 5/5, internal agent runtime 16 with two ignored live proofs, draft apply 7, decision ladder 7, and the card binding, run memory, card handoff, ladder laya and organisation suites green, each with reversal proofs fired and reverted. The live proof is recorded blocked, not passed.

## Status

The project measures built and ends active: the manifest `acceptance/programme/S21.toml` declares the record checks and no closure checks, so no content pack can close it, while the readiness record carries it closed and the factory's first act reopens it. This Phase-G set is retrospective and answers the five packages the rebuilt record measures — the P0 `project_in_unauthorised_tranche` and the P1s `closed_without_closure_review`, `closure_outputs_undeclared`, `unpublished_declared_output` and `mandatory_artefacts` — of which the two closure packages clear on the factory's reopen and the authorisation package is never a pack's to supply. The product's live evidence stays open on the licensed caller.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #15 — S21 — tenant recipe authoring and memory selection into the compiled prompt
  - #581 — add: the internal_agent executor runtime and its tool grant
  - #590 — add: the applying gate — a handover parks the run and the approval applies the draft
  - #599 — add: the work package's run — card binding, memory write-back and the live model/laya proof
  - #612 — add: the run's episodic memory — prior steps in the compiled prompt and honest hot/digest
  - … and 6 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a22b3b-2b63-725d-9f4b-0bfcf92e9077.html`.
