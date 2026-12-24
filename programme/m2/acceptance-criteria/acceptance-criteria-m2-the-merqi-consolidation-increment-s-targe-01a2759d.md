---
document_id: "01a2759d-199a-7673-b798-14d5445a8577"
version: 1
title: "Acceptance Criteria — M2 the merqi consolidation increment's target architecture"
project: "M2"
unit: "M2"
category: "acceptance-criteria"
published_at: "2026-12-14T17:48:36.689484+00:00"
---

# Acceptance Criteria — M2 the merqi consolidation increment's target architecture

Project M2 (`01a260f9-567f-7bf9-a803-d62df315f434`), plan
`docs/plans/merqi/M0/briefs/M2-target-architecture.md`, live status `paused` (measured
`proposed`, version 5, updated 2026-12-13). The criteria are the brief's five `@verify=M2.n`
scenarios. The record's evidence is the live delivery contract and the typed artefact set.

## Scenarios

- `@verify=M2.1` — the architecture contract is live and fits the blueprint. Given the M0
  blueprint delta and the M1 evidence, when the contract is approved, then it names the flows,
  aggregates, actions, modules, integrations, tools, licence gates and the per-programme budget
  enforcement, and a deviation is a decision record, not a silent fork.
- `@verify=M2.2` — the required artefacts are typed and valid. Given the ADM phase and plateau,
  when the artefacts are published, then each is a typed `architecture_artifact` row with its
  document, and `check-modelling-skills` passes for the plan.
- `@verify=M2.3` — every capability screen reuses an existing destination. Given the walk spec's
  role presets and the existing Portfolio & plan routes, when the client-surface map is
  published, then every capability screen names an existing `apps/web` or walk destination, and
  no new walk room or GEMBA spec amendment is proposed.
- `@verify=M2.4` — the input-only dependency posture is confirmed. Given the four input
  repositories and the coverage note, when the design is approved, then no runtime dependency on
  sales, marketing, growth or Twenty is introduced, and any reopen has a measured M1 case and a
  recorded decision.
- `@verify=M2.5` — a fresh agent validates the design before implementation. Given the completed
  design and its artefacts, when the independent verifier runs, then the verdict is recorded as
  evidence in the design pack, and the owner's implementation decision follows the verdict.

## Verify commands

- M2.1 — `docs/plans/merqi/M2/architecture-design.md`: to contain the contract version and its
  approval, the flows, aggregates, actions, modules, integrations, tools, licence-gate and
  per-programme-budget sections, and the input-only confirmation; an empty file fails.
- M2.2 — `python3 -I scripts/ci/check-modelling-skills.py --plan docs/plans/merqi/M2-target-architecture.md --require-model`.
- M2.3 — `docs/plans/merqi/M2/client-surface-map.md`: one row per capability screen, each naming
  an existing `apps/web` or walk destination, and no new walk room; an empty file fails.
- M2.4 — `docs/plans/merqi/M2/dependency-decisions.md`: the input-only confirmation for each of
  the four repositories and a recorded reopen decision for any measured M1 case.
- M2.5 — `docs/plans/merqi/M2/design-validation.md`: the independent verifier's verdict, its
  evidence and the owner's implementation decision.

## Results

- M2.1 — met at the record level. Delivery contract `01a26100-44bd-70f7-bd43-3d1701600ed8` is
  `live` and was approved 2026-12-10T17:29:03Z by the conveyor-approver seat; its body carries
  flows, aggregates, actions, modules, integrations, tools, licence gates, budget and
  orchestration.
- M2.2 — partly evidenced. The set document
  `01a26f72-4526-7471-9cbc-bc4944b823bb` is published and active (SHA-256
  `a91cf0cd…37cee6`, rendered from `e490ddfe…`). Four artefacts are approved v2; three remain
  draft (capability map, client surfaces, content orchestration). No run of
  `check-modelling-skills` is recorded.
- M2.3 — paused. A client-surfaces/application-communication diagram exists as draft artefact
  `01a260ff-f65e-77ad-a04d-a9a341eeb1d9`, but `docs/plans/merqi/M2/client-surface-map.md` is
  absent from the worktree, so the screen-by-screen reuse assertion is not evidenced.
- M2.4 — partly evidenced. Driver D2 of the artefact set and the contract state the four
  repositories are read-only inputs with zero runtime calls; `dependency-decisions.md` is absent.
- M2.5 — not run. No fresh-agent verdict and no owner implementation decision are recorded;
  `design-validation.md` is absent.

## Status

`paused` in the live programme record; `measured_status` is `proposed`. The design unit is not
closed, no implementation unit is claimable, and the project's `closure_outputs` (`evidence`,
`closure-review`) have not been produced. The artefact set is the strongest current evidence;
the design pack under `docs/plans/merqi/M2/` is empty in this worktree.
