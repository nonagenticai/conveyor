---
document_id: "01a27597-4fb8-74e6-b027-b90be117ea94"
version: 1
title: "Definition of done — S21 Message construction (retrospective, 2026-11-28)"
project: "S21"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:41:24.523346+00:00"
---

# Definition of done — S21 Message construction (retrospective, Phase G)

## Acceptance criteria

The manifest `acceptance/programme/S21.toml` is the acceptance of record, with the plan's §9 as its content: a required source refuses by name; equal facts compile byte-identically; the card moves the hash and another tenant's card does not; an over-budget section refuses with its measurement; and the audit names `(prompt_ref, prompt_sha256)`. Each of the five open packages maps to a row the pack or its receipt supplies, to the factory's reopen of the closed record row, or to an explicit escalation for the tranche authorisation that no content file can grant.

## Evidence at completion

The receipt is the evidence: one row per manifest check at the pinned snapshot, the content checker's verdict over this pack, the factory's post-write record and the transcript of the acts. The pack also carries the close-gate document set of eight authored documents plus the artefact index, the charter, baseline, contract and review, and the ten step receipts the plan names. The live wire proof is recorded blocked on the licensed caller rather than met, and the review evidence records the absent audit suite for the pair rather than asserting one.

## Repo gate

The change is docs-only: the design gates (`build-docs.py --check`, `check-docs.cjs`, `check-data.cjs`) and `git diff --check` run locally, and the repository's GitHub-hosted preflight plus the PR's CI are the compile, lint and final gates at the exact head. No local compiling cargo is run, and every filtered test is named by exact name before it is invoked, because a filter that selects zero tests exits zero and would read as a pass.

## Merge and closure

One pull request on the issue lane carries the pack, its receipt and the close-gate set, and it merges only after the content check and the local gate are green. The project does not close here: the manifest declares no closure checks and the factory leaves the project active, so closure is a later decision with a distinct approver. The tranche-9 authorisation remains the sponsoring group's or the programme owner's decision, and the pack ends by naming it rather than by assuming it.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #15 — S21 — tenant recipe authoring and memory selection into the compiled prompt
  - #581 — add: the internal_agent executor runtime and its tool grant
  - #590 — add: the applying gate — a handover parks the run and the approval applies the draft
  - #599 — add: the work package's run — card binding, memory write-back and the live model/laya proof
  - #612 — add: the run's episodic memory — prior steps in the compiled prompt and honest hot/digest
  - … and 6 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a22b3b-7dac-70a1-ad49-615980a8f647.html`.
