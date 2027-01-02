---
document: ARCH-MODEL/user-stories
version: 1
status: draft
project: ARCH-MODEL
category: user-stories
phase: A
plateau: PSA
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
---

# ARCH-MODEL — User stories

One story per behavioural scenario in `acceptance/programme/ARCH-MODEL.toml`. The manifest is
the source of the scenario ids and their commands; the `@verify` tags bind to
`scripts/ci/tests/arch_projects_acceptance_proof.sh`. The stories below restate the manifest's
scenario descriptions — they add no capability beyond C-18, RQ-04 and RQ-12.

## Story map

| Story | Requirement | Scenario | Story |
|---|---|---|---|
| US-1 | RQ-04 | ARCHMODEL.1 | As a programme architect, I want the programme Motivation/Strategy model core to validate structurally, so that the published model is a profile-legal `models.*` graph rather than untyped entries. |
| US-2 | RQ-04 | ARCHMODEL.2 | As a programme architect, I want the published mirror to bind the model revision by content hash, so that the committed mirror and the live published revision cannot drift. |
| US-3 | RQ-12 | ARCHMODEL.3 | As a programme manager, I want strategy sets and campaigns to join the programme and project by tenant-composite keys, so that strategy anchors are tenant-scoped and referentially enforced. |
| US-4 | RQ-12 | ARCHMODEL.4 | As a benefits manager, I want `benefits.trace` to read the motivation-to-benefit path as a tenant read, so that a benefit names the model elements that realise it. |
| US-5 | RQ-12 | ARCHMODEL.5 | As an agent session, I want the `strategy-architect` allowlist to hold the machine-grantable actions including `strategy.claim.approve`, so that model authoring is bounded by a declared allowlist. |
| US-6 | RQ-04 | ARCHMODEL.6 | As a programme architect, I want a model element to trace to the operational record it governs, so that requirements catalog trace links are validated in both directions. |

## Notes on the scenario inventory

The A3 plan records 31 prior scenario ids for this project (`ARCH-CU`, `ARCH-CU1.1` …
`ARCH-CU7.4`). The acceptance manifest records them as **dropped**: they come from the prior
input `docs/conveyor-strategy-architecture-2026-12-19/01-prior/03-app-capability-analysis.md`,
no test in the repository binds them, and the same decision as the T0 meta ids (conveyor#4299,
P2.1) applies. The canonical scenarios re-authored from that prior input (CU1.x…CU9.x, CU7.x,
CU6.x, CU5.x, CU4.x, CU2.x) are proved by the committed offline harnesses and are what the
manifest's six scenarios invoke.

## Delivery shape

Per the work-package anchor bodies (read 2026-12-28), the four delivery artefacts (user story,
acceptance criteria Gherkin, definition of ready, definition of done) live on the work-package PR
body for each anchor:

| Anchor | Work package | Story scope |
|---|---|---|
| #3868 | architecture contract and scope baseline | contract, scope baseline and architecture design output |
| #3869 | Requirements Catalog types and trace links (RQ-04) | RQ-04 trace links (ARCHMODEL.1, ARCHMODEL.2, ARCHMODEL.6) |
| #3870 | Strategy claim evidence and person approval (M8) (RQ-12) | RQ-12 strategy joins, trace and allowlist (ARCHMODEL.3, ARCHMODEL.4, ARCHMODEL.5) |

## Closed state

The three anchors #3868, #3869, #3870 were discharged on 2026-12-29 and the live WBS work
packages are accepted. The scenario receipt
(`docs/evidence/rework/ARCH-MODEL/scenario-runs.json`) records the six scenarios passing at
snapshot `5271e6eaa0…`; the project closed on 2026-12-29 (version 6, `measured_status: built`).
The re-probed receipt remains red on the programme-wide standards-audit packages, which remain
open audit packages.

## Links

- Manifest: `acceptance/programme/ARCH-MODEL.toml`
- Acceptance criteria: `docs/plans/ARCH-MODEL/acceptance-criteria.md`
- Definition of ready: `docs/plans/ARCH-MODEL/definition-of-ready.md`
- Definition of done: `docs/plans/ARCH-MODEL/definition-of-done.md`
- Anchors: #3868, #3869, #3870
