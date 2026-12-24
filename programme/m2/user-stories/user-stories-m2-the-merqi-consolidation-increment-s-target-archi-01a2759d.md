---
document_id: "01a2759d-4b21-77ce-8075-c115578d0d04"
version: 1
title: "User Stories — M2 the merqi consolidation increment's target architecture"
project: "M2"
unit: "M2"
category: "user-stories"
published_at: "2026-12-14T17:48:49.936093+00:00"
---

# User Stories — M2 the merqi consolidation increment's target architecture

Project M2 (`01a260f9-567f-7bf9-a803-d62df315f434`), status `paused`. The stories serve the
design gate: one live contract and typed artefacts before any implementation unit is claimed
(D6). Each story maps to a brief acceptance scenario.

## Personas

- **SRO** — owns the D6 implementation decision and benefit realisation; needs a validated,
  coherent design to decide against.
- **Conveyor Architecture Board (conveyor-approver seat)** — approves the contract and artefact
  conformance at a seat distinct from the author.
- **programme-architect** — checks the design against the M0 blueprint delta and the artefact
  standard, and raises deviations as decision records.
- **solution-architect** — authors the design and the typed artefacts.
- **Fresh independent verifier** — validates the completed design; did not build it.
- **Downstream delivery leads (M3, M4, M5A–M5C)** — consume the contract as the authority for
  their build.
- **Build agents** — implement against the contract, never against a silent fork.

## Stories

- As the **SRO**, I want one live architecture contract covering every marketing, sales and
  content flow, so that I can make the implementation decision on a single coherent design
  rather than five partial ones.
- As the **Conveyor Architecture Board**, I want the contract to name flows, aggregates,
  actions, modules, integrations, tools, licence gates and budget enforcement, so that I can
  certify it against the tailored ADM profile.
- As the **programme-architect**, I want the design to fit the M0 blueprint and to record every
  deviation as a decision, so that the blueprint and the delivery cannot silently diverge.
- As the **solution-architect**, I want the existing conveyor primitives and action families
  reused with only named gap units, so that the design adds no second scheduler, run store or
  provider store.
- As a **downstream delivery lead** in M3, M4 or M5A–M5C, I want a live contract and typed
  artefacts, so that my build has an authority and a definition of done.
- As the **fresh independent verifier**, I want the completed design and its evidence, so that
  my verdict is independent and recorded before the owner decides.
- As a **build agent**, I want the client-surface reuse map and input-only posture fixed, so
  that I reuse an `apps/web` or walk destination and never take a runtime dependency on the four
  source repositories.

## Scenarios

- `@verify=M2.1` — Given the M0 blueprint delta and M1 evidence, when the contract is approved,
  then it names the flows, aggregates, actions, modules, integrations, tools, licence gates and
  per-programme budget enforcement, and a deviation is a decision record.
- `@verify=M2.2` — Given the ADM phase and plateau, when the artefacts are published, then each
  is a typed `architecture_artifact` with its document and `check-modelling-skills` passes.
- `@verify=M2.3` — Given the walk spec's role presets and Portfolio & plan routes, when the
  client-surface map is published, then every screen names an existing `apps/web` or walk
  destination and no new walk room or GEMBA amendment is proposed.
- `@verify=M2.4` — Given the four input repositories and the coverage note, when the design is
  approved, then no runtime dependency on sales, marketing, growth or Twenty is introduced.
- `@verify=M2.5` — Given the completed design and artefacts, when the independent verifier runs,
  then the verdict is recorded and the owner's implementation decision follows it.

## Verify

- M2.1 — `docs/plans/merqi/M2/architecture-design.md` (contract version/approval, flows,
  aggregates, actions, modules, integrations, tools, licence gates, budget, input-only).
- M2.2 — `python3 -I scripts/ci/check-modelling-skills.py --plan docs/plans/merqi/M2-target-architecture.md --require-model`.
- M2.3 — `docs/plans/merqi/M2/client-surface-map.md`.
- M2.4 — `docs/plans/merqi/M2/dependency-decisions.md`.
- M2.5 — `docs/plans/merqi/M2/design-validation.md`.
- An empty file fails. Current status: M2.1 evidenced by the live contract; M2.2 partial (four
  approved v2, three draft); M2.3–M2.5 absent, so the project is `paused`.
