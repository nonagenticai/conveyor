# R04 — Phase-1 defects

Unit: #1941. Programme rollup: #1940. Baseline: `main@6a5199d1b4fea99af0d1515156b5977184a55908`, measured 2026-12-09. Depends on B05 and B07.

## Context

R04 closes two defects that the phase-1 plans left in the authoring and card stages, and that block the phase-2 seam from being trusted end to end. First, the three divergent writers must not start until every beat slice id is resolved. Second, the OG card's fourth-line refusal under the 60-character cap is either exercised by a test or is dead code to delete. Both are defects in code that already exists, not new capability.

## Current state

- **Beat slice ids.** `crates/workflow/src/blog.rs:174-196` carries the beat-to-slice map (`beat_slices`); `:207` is the "a core beat has no slice row" presence check. The check is key-presence only, so an unresolved slice id can still reach a writer once the three writer nodes start.
- **OG fourth line.** `crates/actions/src/blog/og.rs:35` sets `TITLE_MAX_CHARS = 60`; `:123-132` refuses a title that would wrap to a fourth line (`title_too_many_lines`); `:12` states the action refuses a title over 60 characters or one needing a fourth line. Under the 60-character cap the fourth-line branch may be unreachable, and no test exercises it today.

## Target design

1. **Resolve slice ids before the writers.** The framings node resolves every beat slice id (the four core beats at minimum) before any writer node starts. An unresolved id blocks the run with a typed code; no writer starts on an unresolved id. The map's presence check is backed by a resolution step, not left to the writer.
2. **The OG fourth line is tested or deleted.** Add a test in `crates/actions/tests/blog_og_render.rs` that either exercises `title_too_many_lines` (if a title within the 60-character cap can require a fourth line) or, if the 60-character cap makes the branch unreachable, delete the branch as dead code. The 60-character cap keeps its own test either way.

## Critical assessment

- A slice-id presence check is not resolution: a map can name an id that no dossier row satisfies. R04 makes "resolved" a precondition of the first writer, so the failure is typed and early rather than an empty prompt at writer A.
- Deleting unexercised code is preferable to keeping an untested branch, but only if the branch is genuinely unreachable under the cap; the test decides between test and delete, and the plan does not presuppose which.
- Both fixes are behind existing behaviour; neither changes the authoring shape or the card layout.
- The 60-character cap is a card constraint; R04 must not raise it to make the fourth line reachable.

## Tools and engine changes

| Artefact | Kind | Input → output |
|---|---|---|
| slice-id resolution | change in `crates/workflow/src/blog.rs:174-207` (to create) | resolve all beat slice ids before writer A, or a typed block |
| OG fourth-line test or delete | change in `crates/actions/src/blog/og.rs:123-132` + `crates/actions/tests/blog_og_render.rs` (to create/change) | a tested refusal or dead-code removal |
| `crates/actions/tests/blog_slice_ids.rs` | test (to create) | the two slice-id scenarios |

## Acceptance criteria

```gherkin
Feature: Slice ids resolve before writers and the OG fourth-line branch is decided

  @verify=R04.1
  Scenario: Every beat slice id is resolved before the writers start
    Given a dossier whose beat-to-slice map names an id with no resolving slice row
    When the authoring workflow reaches the writer nodes
    Then the run blocks with a typed unresolved-slice code before writer A starts
    And no writer, judge or synthesiser run is created
    Verify: crates/actions/tests/blog_slice_ids.rs::unresolved_slice_blocks_writers asserts the typed block and zero writer runs.

  @verify=R04.2
  Scenario: A resolved slice id reaches each writer
    Given a dossier whose beat slice ids all resolve
    When the writer nodes start
    Then each writer receives the resolved slice id for its beat
    Verify: crates/actions/tests/blog_slice_ids.rs::resolved_slice_reaches_writer asserts each writer prompt carries its resolved id.

  @verify=R04.3
  Scenario: The OG fourth-line refusal is tested or deleted
    Given a title that would wrap to a fourth line under the 60-character cap
    When blog.og_render runs
    Then either the refusal fires with title_too_many_lines and a test asserts it
    Or the branch is deleted as unreachable and no caller can reach it
    Verify: crates/actions/tests/blog_og_render.rs::fourth_line_refused_or_removed asserts the tested refusal or asserts the branch is absent.

  @verify=R04.4
  Scenario: The 60-character title cap is still enforced
    Given a title longer than 60 characters
    When blog.og_render runs
    Then it is refused with the title-cap code
    Verify: crates/actions/tests/blog_og_render.rs::title_cap_enforced asserts the title-cap refusal.
```

Verify R04.1: `crates/actions/tests/blog_slice_ids.rs::unresolved_slice_blocks_writers` (to create)
Verify R04.2: `crates/actions/tests/blog_slice_ids.rs::resolved_slice_reaches_writer` (to create)
Verify R04.3: `crates/actions/tests/blog_og_render.rs::fourth_line_refused_or_removed` (to create)
Verify R04.4: `crates/actions/tests/blog_og_render.rs::title_cap_enforced` (to create)

## Dependencies

| Edge | Type | What R04 needs |
|---|---|---|
| B05 | hard | the framings node and the writer nodes whose ordering it fixes |
| B07 | hard | `blog.og_render` and the 60-character card cap it must not raise |
| #1941 | unit | this plan is a slice of the phase-2 delivery unit |

## Out of scope

- New authoring capability or a different writer count (B05, B08).
- Changing the OG card layout or raising the title cap (B07).
- The renderer, figures and ingestion (R01–R03).

## Open questions

1. **Reachability.** Can a title within 60 characters ever wrap to a fourth line at the card's line width, or is the branch dead? The answer decides test versus delete.
2. **Resolution source.** Does slice-id resolution live in the framings tool or in a separate check node?
