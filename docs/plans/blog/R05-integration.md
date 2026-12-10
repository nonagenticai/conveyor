# R05 — Integration and artefacts

Unit: #1941. Programme rollup: #1940. Baseline: `main@6a5199d1b4fea99af0d1515156b5977184a55908`, measured 2026-12-09. Depends on R01, R02, R03 and B07.

## Context

R05 proves the seam end to end. It does not add a capability; it wires the seam's steps — commission, research, dossier, authoring, review, render, figures, publish — into one deterministic fixture run over a recorded workflow trace (`recorded_flow`), updates the blog programme's architecture register and studio artefact for the phase-2 seam, and records the design's phase-2 acceptance R6.1–R6.3 against that run.

## Current state

- No end-to-end fixture run exists for the seam. Each area is tested in isolation, if at all.
- `docs/architecture/blog-programme/` carries the phase-1 artefacts only.
- A recorded-flow replay substrate exists: `crates/workflow/src/recorded_flow.rs` (re-exported at `crates/actions/src/workflow/trace.rs:21-23` as `read_snapshot` and `project_execution`); `crates/workflow/tests/foreach_outputs.rs` already replays it.
- The seam's actions — R01 `blog.render`, R02 figures, R03 typed references, B07 publish — are built in their own plans; R05 consumes them.

## Target design

- **Deterministic fixture.** One fixture drives the whole seam against a recorded `recorded_flow` snapshot: no network, no model call, no clock. Replaying the same snapshot produces byte-identical output.
- **End-to-end run.** The run goes commission → research → dossier → authoring → review → render (with figures) → publish file plan, asserting each step's typed output is present and the final file plan carries the rendered article, the figures and the dossier.
- **Artefacts.** Update the blog programme architecture register (`docs/architecture/blog-programme/`) and the studio artefact with the phase-2 seam: the new actions, the workflow node after `synthesise`, and the figure and ingestion seams.
- **Acceptance.** The design's phase-2 end-to-end acceptance, R6.1–R6.3 as named by the unit and the approved design, pass against the recorded run.

## Critical assessment

- A deterministic run over a recorded trace is the only honest end-to-end proof here: it exercises the real node graph without a model or a network, so a failure is the seam's, not the model's.
- The fixture cannot prove output quality; it proves the steps connect, the documents are typed, and replay is stable. Quality remains B06's review.
- Updating the register is part of the delivery, not documentation polish: the register is the programme's record that the seam exists.
- R6.1–R6.3 are the design's acceptance ids; R05 records their result against this run and does not restate or rename them.

## Tools and engine changes

| Artefact | Kind | Input → output |
|---|---|---|
| end-to-end fixture | test fixture (to create) | a `recorded_flow` snapshot → a deterministic seam run |
| `crates/actions/tests/blog_seam.rs` | test (to create) | the two run scenarios |
| architecture register update | docs (`docs/architecture/blog-programme/`) | phase-2 seam models and bindings |
| studio artefact | artefact update | the phase-2 seam |
| acceptance record | evidence | R6.1–R6.3 results against the recorded run |

No new action; R05 composes the actions the other plans build.

## Acceptance criteria

```gherkin
Feature: The blog production seam runs end to end deterministically

  @verify=R05.1
  Scenario: The seam runs end to end on a recorded snapshot
    Given a recorded_flow snapshot of a commissioned project
    When the seam fixture runs over it
    Then each step produces its typed output through to a publish file plan carrying the article, the figures and the dossier
    And no network call and no model call is made
    Verify: crates/actions/tests/blog_seam.rs::seam_runs_end_to_end asserts each typed output and the final file plan, with no network or model call.

  @verify=R05.2
  Scenario: Replaying the snapshot is byte-identical
    Given the same recorded_flow snapshot
    When the seam fixture runs twice
    Then both runs produce byte-identical output
    Verify: crates/actions/tests/blog_seam.rs::replay_is_byte_identical asserts equal output bytes across two runs.

  @verify=R05.3
  Scenario: The architecture register and studio artefact carry the phase-2 seam
    Given the seam is built
    When the register and studio artefact are updated
    Then they name the render, figure and ingestion actions and the workflow node after synthesise
    Verify: docs/architecture/blog-programme/ review asserts the phase-2 actions and the post-synthesise node are present.

  @verify=R05.4
  Scenario: The register and the plan corpus pass their offline checks
    Given the extended register and the five phase-2 plans
    When the plan checker and the register check run
    Then both exit 0, and the live studio publish is recorded as a post-merge release step
    Verify: crates/actions/tests/blog_register.rs::register_and_plans_pass_their_offline_checks
```

Verify R05.1: `crates/actions/tests/blog_seam.rs::seam_runs_end_to_end` (to create)
Verify R05.2: `crates/actions/tests/blog_seam.rs::replay_is_byte_identical` (to create)
Verify R05.3: `crates/actions/tests/blog_register.rs::model_carries_the_render_and_dist_steps` (to create)
Verify R05.4: `crates/actions/tests/blog_register.rs::register_and_plans_pass_their_offline_checks` (to create)

## Dependencies

| Edge | Type | What R05 needs |
|---|---|---|
| R01 | hard | `blog.render` producing the stored article document |
| R02 | hard | the figure plan and splice |
| R03 | hard | the typed research reference on `blog.dossier_merge` |
| B07 | hard | the publish file plan and `blog.publish check_plan` |
| recorded_flow | hard | `crates/workflow/src/recorded_flow.rs` snapshot and replay |
| #1941 | unit | this plan is a slice of the phase-2 delivery unit |

## Out of scope

- New capability in any area plan (R01–R03, B07).
- Model-quality or prose-quality judgement (B06 review).
- A live model run or a live publish; R05 is a recorded, deterministic run.
- Renaming or restating the design's R6.1–R6.3.

## Open questions

1. **Snapshot source.** Which phase-1 run supplies the `recorded_flow` snapshot the seam fixture replays?
2. **Register binding.** Does the studio artefact update use the same model-to-artefact binding the phase-1 register already uses?
3. **R6.1–R6.3 text.** The exact R6.1–R6.3 statements live in the approved design; R05 records their results but does not copy them into the plan.
