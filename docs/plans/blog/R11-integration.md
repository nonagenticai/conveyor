# R11 — The variable-N integration run

Unit: #1979. Programme rollup: #1940. Baseline: `main@78f0eb1ff11d13edd3cb672ec0c59980b05c2e47`, measured 2026-12-09. Depends on R06, R07, R08, R09.

## Context

R11 owns the end-to-end proof of the phase-3 graph and the artefacts that carry it: one deterministic variable-N run — five framings, eight research items and six unresolved sentences — executed twice with a byte-identical replay, the architecture model extended (ArchiMate logical data, UML class and sequence, BPMN research and review lanes), and the studio serving the new documents. It covers §15 (the workflow) and the programme register. It is the integration that proves R06–R10 compose, not a second copy of each fan-out action.

## Current state

- The new graph is absent: only `blog.divergent_authoring` is seeded (`seed/processes/workflows/catalogue.yaml:79`); there is no `blog.research` or `blog.review` row (issue #1979 P4).
- Framings are capped at three (`crates/workflow/src/blog.rs:32` `FRAMING_CAP = 3`); research batches at three (`crates/actions/src/blog_start.rs:61-63` `CLAIM_BATCH_CAP = 3`); review has one verifier node for all unresolved sentences (`crates/workflow/src/blog_review.rs`; issue #1979 P1–P3).
- The typed evidence rows do not exist; the document is the only ledger (R09 § Current state; issue #1979 P5).
- No `crates/actions/tests/blog_seam_variable.rs` and no `crates/actions/tests/blog_register.rs` exist (to create).
- Phase 2's `R05-integration.md` is the single-run precedent; R11 generalises it to variable N.

## Target design

- **Recorded fixture.** One commission recorded with five framings, eight research items and six unresolved sentences, committed beside `crates/actions/tests/blog_seam_variable.rs` in the shape R05's recorded run uses. The fixture fixes every input so two runs read identical bytes.
- **One run, every step settles.** The run executes the whole graph: framings fan out (R06), research runs one researcher per item (R07), review runs one verifier per sentence (R08), and the typed rows are written (R09). Every step reaches a terminal state.
- **Byte-identical replay.** The same fixture twice yields the same article bytes, the same dossier bytes and the same assigned ids — the stable ids `blog.dossier_merge` assigns and the content-addressed document ids.
- **Plan accepted, no PR.** The run's publish plan passes `check_plan` but no PR is opened; the integration asserts the plan verdict, not a transport.
- **Model and studio.** The architecture model is extended with the ArchiMate logical data, the UML class and sequence diagrams and the BPMN research and review lanes; `model-artefacts --verify` passes. The published programme snapshot carries the new documents, and each fetched document returns 200 with its artefact key.

## Critical assessment

- **Determinism is a property of the output, not the run.** The fixture must fix every input and the stored bytes must exclude clock and run id (R01 determinism; R09 stable ids); a replay that differs only in `created_at` proves nothing unless the compared bytes exclude it.
- **N must exceed every old cap.** Five framings, eight research items and six sentences exercise the three ceilings that were three; a fixture at N=3 would pass without lifting anything. The three numbers are chosen against the caps, not for convenience.
- **The run must not open a PR.** The acceptance is `check_plan` accepting the plan, so the test asserts no PR exists; a live publish in the integration would make the test depend on the transport and the base branch.
- **Canonical order is the replay's precondition.** The article bytes depend on R06's composer and the dossier bytes on the merge's canonical TOML; both must be pinned by the test's byte comparison, or the replay passes on normalized output and hides an order drift.
- **The model and studio are the programme's artefacts.** They reference R06–R10 so a plan change is a deliberate model bump, not a silent re-render; a model that forks the plans is out of scope.
- **Rejected:** a live publish, a fixture below the old caps, a subset-of-bytes comparison, and a second copy of the plan content inside the model.

## Tools and engine changes

| Artefact | Kind | Input → output |
|---|---|---|
| `crates/actions/tests/blog_seam_variable.rs` | test (to create) | fixture commission → two runs, replay compared |
| `crates/actions/tests/blog_register.rs` | test (to create) | model and studio carry the new shape |
| `docs/architecture/blog-programme/` | model extension | ArchiMate logical data, UML class and sequence, BPMN research and review lanes |
| `seed/processes/workflows/catalogue.yaml` | edit | seed `blog.research` and `blog.review` alongside `blog.divergent_authoring` |

No production action change beyond R06–R10; the integration asserts what they build.

## Acceptance criteria

```gherkin
Feature: The variable-N integration run

  @verify=R11.1
  Scenario: Variable N runs end to end
    Given the recorded fixture commission with five framings, eight research items and six unresolved sentences
    When the run executes twice
    Then every step settles and the replay is byte-identical
    And the publish plan passes check_plan without opening a PR
    Verify: crates/actions/tests/blog_seam_variable.rs::variable_n_runs_end_to_end — asserts every step settles, the replay bytes match and check_plan accepts the plan with no PR.

  @verify=R11.2
  Scenario: The model and studio carry the new shape
    Given the extended ArchiMate logical data, UML class and sequence, and the BPMN research and review lanes
    When model-artefacts --verify runs
    Then it passes
    Verify: crates/actions/tests/blog_register.rs::model_and_studio_carry_the_fanout — asserts model-artefacts --verify passes over the extended model.

  @verify=R11.3
  Scenario: The variable-N replay is byte-identical
    Given the same fixture commission
    When the run executes twice
    Then the article bytes, the dossier bytes and the assigned ids match
    Verify: crates/actions/tests/blog_seam_variable.rs::variable_n_replay_is_byte_identical — asserts the article bytes, dossier bytes and assigned ids match across two runs.

  @verify=R11.4
  Scenario: The studio serves the new documents
    Given the published programme snapshot
    When each new document is fetched
    Then each returns 200 and carries its artefact key
    Verify: crates/actions/tests/blog_register.rs::studio_serves_the_new_documents — fetches each new document and asserts 200 and its artefact key.
```

Verify R11.1: `crates/actions/tests/blog_seam_variable.rs::variable_n_runs_end_to_end` (to create)
Verify R11.2: `crates/actions/tests/blog_register.rs::model_and_studio_carry_the_fanout` (to create)
Verify R11.3: `crates/actions/tests/blog_seam_variable.rs::variable_n_replay_is_byte_identical` (to create)
Verify R11.4: `crates/actions/tests/blog_register.rs::studio_serves_the_new_documents` (to create)

## Dependencies

| Edge | Type | What R11 needs |
|---|---|---|
| R06 | hard | five framings fan out and a bounded composer produces the cores |
| R07 | hard | eight research items run one researcher each and merge once |
| R08 | hard | six unresolved sentences run one verifier each and converge |
| R09 | hard | the typed rows the run writes and the stable ids it compares |
| R10 | soft | `check_plan` accepts the publish plan with no PR |
| R05 | soft | the phase-2 single-run fixture shape this generalises |
| #1979 | unit | this plan is a slice of the phase-3 delivery unit |

## Out of scope

- The individual fan-out actions and their refusals (R06–R08).
- The typed tables and their differential (R09).
- The two disclosed defects (R10).
- The homepage publish transport and retrieval verification (B07).
- A live cluster deploy; the run is the recorded fixture, not an operational deployment.

## Open questions

1. **Fixture location and pin.** Is the recorded commission a committed fixture file beside the test, or an action fixture both runs read — and by what id is it pinned so a run cannot drift?
2. **Register ref.** Does `model-artefacts --verify` cover the new diagrams at the register's pinned ref, or does the register need a deliberate bump to name them?
3. **Studio snapshot.** Which published programme snapshot is "the published programme snapshot", and where does its index name the new documents so the fetch test can resolve their keys?
