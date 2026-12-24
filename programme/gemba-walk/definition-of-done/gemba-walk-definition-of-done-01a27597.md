---
document_id: "01a27597-77e0-725b-9865-e44952c06eaa"
version: 1
title: "GEMBA-WALK — Definition of done"
project: "GEMBA-WALK"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:41:35.848973+00:00"
---

# GEMBA-WALK — Definition of done

## Acceptance criteria

A unit is done when every scenario in its issue passes at the PR head and the evidence table has one
row per `@verify` key. The project is done when the P6 gate is green — no absent census row, every
registered route verified by that run's report, every action schema-rendered, an empty drift, no
expired exemption — the deployed full matrix passes with a real sign-in, the accessibility and
performance budgets are met, the closure evidence is published and read back, the fourteen mandatory
documents and the ten artefact instances are complete, and `projects.close` reads the project back
`closed`.

## Evidence at completion

The evidence is the command and its printed result at the exact head, never a narrative. The census
instrument prints 56 routes and 638 actions with zero absent and zero drift; the walk suite prints
its pass count; the deployed suite prints the real sign-in and the Portfolio read; the a11y and
performance records print their budgets and the soak ratio; the document publishes print the id of
each read-back; the ten `--rework-check` results print each package's state. A result without a
recorded run is `not measured`, never a pass.

## Repo gate

The repo gate is `bash scripts/ci/gate-affected.sh` plus the repository's GitHub-hosted preflight
for the compile and lint verdict, the PR's `ci-public` as the final gate, and the walk workflow for
the browser suite. Docs changes also run `build-docs.py`, `check-docs.cjs`, `check-outputs.cjs`,
`check-registers.py` and `no-private-refs.sh`. A red gate is fixed or the unit stops; it is never
waived. The CI budget is the PR and its merge, plus at most one fix run after a red.

## Merge and closure

The PR is non-draft, carries `Closes #<n>`, and merges through the queue; the merge commit is
verified and the branch deleted. The project closes only in U12 (#817), after the game layer, with
the close's store subjects re-read and the call-level gate re-read after the final publish. A
stopped unit leaves a `<!-- handoff -->` comment on its issue; it never ends on a verbal status.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #792 — GEMBA-WALK inception — register the programme project and publish the MSP/TOGAF/SAFe set
  - #806 — architecture: the Gemba Walk's bevy_ecs world layer — ADR 0022, the ECS design and its publication
  - #813 — G0 — Gemba Walk foundation: census/instrument, renderer spike, bevy_ecs world, Portfolio end-to-end
  - #814 — S1 — Gemba Walk: Portfolio & plan + Organisation read/write parity
  - #815 — S2 — Gemba Walk: Procedures & authoring + Govern & design read/write parity
  - … and 52 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a22b4c-5c17-7128-85a4-244dbee54123.html`.
