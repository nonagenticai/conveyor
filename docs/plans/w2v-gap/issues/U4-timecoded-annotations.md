# U4 — Timecoded annotations on run stages

## Goal

A reviewer can leave an annotation pinned to a moment of a video run stage and drive it from open to applied or dismissed, so that review feedback is attached to the exact frame instead of an unstructured comment.

## Plan / audit source

- Gap register `docs/plans/08-W2V-GAP-REGISTER.md` § U4 — **to create** (this artifact set), row sourced from `/tmp/w2v-gap-input.md` § "GAPS" item 6 and § "Unowned units" U4.
- Absorption context `docs/plans/05-W2V-ABSORPTION.md` — w2v `annotations` route and open→applied/dismissed lifecycle.
- Unit contract `docs/plans/03-DELIVERY.md` § "Issue content contract".

## Programme

| Field | Value |
|---|---|
| Tranche | 15 |
| Brief | pending #1725 |
| ADM phase/plateau | — (no architecture change) |
| Benefits | enabling — no direct benefit; it removes the measured annotations gap (gap register U4) that blocks review-product parity |

## References

| Kind | Reference | Resolves at |
|---|---|---|
| Register | `docs/plans/08-W2V-GAP-REGISTER.md` § U4 | **to create** |
| Absorption | `docs/plans/05-W2V-ABSORPTION.md` § annotations | lane/studio-tools@62dd11e2 |
| Code | `crates/actions/src/ops/writes.rs` — the only existing `annotation` symbols are ops-incident notes, not run annotations | lane/studio-tools@62dd11e2 |
| Code | `crates/runner/src/session.rs` — runner event annotations are log events, not reviewable stage annotations | lane/studio-tools@62dd11e2 |
| Code | `crates/actions/src/media.rs` — playable video stage surface the timecode validates against | lane/studio-tools@62dd11e2 |
| Code | `crates/actions/src/annotations.rs` — CRUD + lifecycle actions | **to create** |
| Migration | `migrations/` — new `run_annotation` table and state column | **to create** (next free number) |
| Data | `docs/design/data/actions.json` — regenerated for the new actions | regenerated at delivery |
| Spec | `served-spec.lock.json` — refreshed by `--print-openapi --check-lock` | regenerated at delivery |
| Test | `crates/actions/tests/annotations.rs::create_list_tenant_scoped` | **to create** |
| Test | `crates/actions/tests/annotations.rs::timecode_validation` | **to create** |
| Test | `crates/actions/tests/annotations.rs::lifecycle_transitions` | **to create** |
| Issue | #1749 | open |
| Issue | #1802 | open |

## Baseline

- Code baseline: `origin/main@e76813ff05`, measured 2026-12-07; the lane-measured files are cited as `lane/studio-tools@62dd11e2915572eda48955234b52cdb76341f503`.
- Code: `lane/studio-tools@62dd11e2915572eda48955234b52cdb76341f503` (worktree `lane/studio-tools`, the merge base this artifact set was measured on) · measured 2026-12-07.
- Docs: `docs/plans/05-W2V-ABSORPTION.md` and `docs/plans/03-DELIVERY.md` read at the same ref (worktree shas differ per blob; re-verify with `git rev-parse 62dd11e2:<path>` at claim).
- Live measurements at the baseline: no annotation table, no annotation action, no open→applied/dismissed state. `grep -rn "annotation" crates/actions/src` returns only `ops/writes.rs` incident-note code; the w2v `annotations` route has no conveyor counterpart.

## Current state (measured)

| Part | State | Evidence |
|---|---|---|
| P1 — annotation store, create/list/update, tenant-scoped | ABSENT | `grep -rn "annotation" crates/actions/src` → only ops-incident notes; no `run_annotation` migration at `migrations/`@lane/studio-tools@62dd11e2 |
| P2 — timecode on video stages | ABSENT | no timecode field or media-duration validation in `crates/actions/src/media.rs`@lane/studio-tools@62dd11e2 |
| P3 — open→applied/dismissed lifecycle | ABSENT | no state column or apply/dismiss action in the tree at 62dd11e2 |

## User story

As a video producer reviewing a generated run, I want to leave timecoded annotations on run stages and move each one from open to applied or dismissed, so that review feedback is attached to the exact moment of the video instead of an unstructured comment.

## Parts and acceptance criteria

### P1 — Annotation store and CRUD actions

Register § U4 · w2v `annotations` route.

Requirement: create, list and update an annotation on a run stage, tenant-scoped, with the author and body recorded.

```gherkin
Feature: timecoded annotations on run stages

  @verify=P1.1
  Scenario: an annotation is created and listed against its stage
    Given a run with a completed video stage
    When the reviewer creates an annotation on that stage with a body
    Then the annotation is returned with its id, author, stage and open state
    And listing the stage's annotations returns it

  @verify=P1.2
  Scenario: another tenant cannot read the annotation
    Given an annotation owned by tenant A
    When a session authenticated for tenant B lists that stage's annotations
    Then the list is empty and a direct read is refused

  @verify=P1.3
  Scenario: an annotation body is updated by its author
    Given an open annotation authored by the reviewer
    When the reviewer updates its body
    Then the read returns the new body and the original created timestamp
```

Verify: `crates/actions/tests/annotations.rs::create_list_tenant_scoped` (to create at that path) — P1.1, P1.2
Verify: `crates/actions/tests/annotations.rs::update_body` (to create at that path) — P1.3

### P2 — Timecode on video stages only

Register § U4 · w2v annotation timecode.

Requirement: an annotation on a video stage carries a timecode that must fall inside the stage's duration; non-video stages reject a timecode.

```gherkin
Feature: a timecode is valid only inside a video stage

  @verify=P2.1
  Scenario: an in-range timecode is stored and returned
    Given a video stage whose produced duration is 90 seconds
    When an annotation is created at 42.5 seconds
    Then the annotation returns timecode 42.5

  @verify=P2.2
  Scenario: an out-of-range or non-video timecode is refused
    Given a video stage of 90 seconds and a text stage
    When an annotation is created at 120 seconds, and another with a timecode on the text stage
    Then both requests are refused with a validation error naming the stage constraint
```

Verify: `crates/actions/tests/annotations.rs::timecode_validation` (to create at that path) — P2.1, P2.2

### P3 — Open, applied and dismissed lifecycle

Register § U4 · w2v open→applied/dismissed.

Requirement: apply and dismiss are the only terminal transitions; an applied annotation records the resolution reference, a dismissed one records a reason, and a terminal annotation cannot be re-opened.

```gherkin
Feature: annotation lifecycle

  @verify=P3.1
  Scenario: an open annotation is applied
    Given an open annotation on a run stage
    When the reviewer applies it with a resolution reference
    Then its state is applied and the reference is returned
    And applying it again is refused

  @verify=P3.2
  Scenario: a dismissal requires a reason and is terminal
    Given an open annotation
    When the reviewer dismisses it with a reason
    Then its state is dismissed and the reason is returned
    And a later apply is refused
```

Verify: `crates/actions/tests/annotations.rs::lifecycle_transitions` (to create at that path) — P3.1, P3.2

## Dependencies

| Relation | Issue | Why (source) | State |
|---|---|---|---|
| related | #1749 | a timecode is a pointer the M5V timeline will eventually consume; U4 stores the pointer and does not implement the editor | open |
| related | #1802 | recorded video stages from the authenticated-recording unit are another timecode source; no ordering | open |

Every `#N` above resolves; no `blocked-by`, so no `Blocker:` line.

## Definition of ready

- [x] **Independent** — new files `crates/actions/src/annotations.rs`, one migration and one test file; it adds no `blocked-by` and touches neither the editor nor the recording executor.
- [x] **Negotiable** — the outcome (timecoded review annotations with a terminal lifecycle) is fixed; action names, table columns and the resolution-reference shape are settled in the delivery PR.
- [x] **Valuable** — closes measured gap 6 and unowned unit U4 in the w2v gap input; annotation state is the input the review inbox (U3) reads.
- [x] **Estimable** — baseline `lane/studio-tools@62dd11e2` measured 2026-12-07, five actions, one table, one test file; the only unknowns are naming, not discovery.
- [x] **Small** — one migration, one action module, one test file, one PR; it excludes the timeline (#1749) and recording (#1802).
- [x] **Testable** — seven scenarios `P1.1`–`P3.2`, each with a `crates/actions/tests/annotations.rs` test at the path named on its `Verify:` line.

- [x] Baseline named and the register/absorption refs recorded.
- [x] Every path resolves at its ref or is marked `to create`; every `#N` resolves.
- [x] Dependencies complete, typed and cited; no `status:blocked`, so no `Blocker:` line.
- [x] One-PR scope, file-disjoint: the action module, migration and test file are new; `actions.json` and `served-spec.lock.json` are regenerated, not hand-edited.
- [x] Scope corrections applied — no old-system parity work, no ledger import.

## Definition of done

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| `@verify=P1.1` | to fill | `crates/actions/tests/annotations.rs::create_list_tenant_scoped` |
| `@verify=P1.2` | to fill | `crates/actions/tests/annotations.rs::create_list_tenant_scoped` |
| `@verify=P1.3` | to fill | `crates/actions/tests/annotations.rs::update_body` |
| `@verify=P2.1` | to fill | `crates/actions/tests/annotations.rs::timecode_validation` |
| `@verify=P2.2` | to fill | `crates/actions/tests/annotations.rs::timecode_validation` |
| `@verify=P3.1` | to fill | `crates/actions/tests/annotations.rs::lifecycle_transitions` |
| `@verify=P3.2` | to fill | `crates/actions/tests/annotations.rs::lifecycle_transitions` |

- [ ] Every scenario passes at the PR head; the table has one row per scenario.
- [ ] Repo gate green at the exact head (`preflight.yml` compile/lint verdict; the PR's `ci-public` as the final gate).
- [ ] Tests added for all three parts; none skipped.
- [ ] Docs updated: register row U4, `docs/design/data/actions.json`.
- [ ] Migration and ledger handled; `--print-openapi --check-lock` refreshes `served-spec.lock.json`.
- [ ] Because this adds actions: `registry`, `parity_http_mcp`, `actions.json` and the design-pack index run locally before the PR.
- [ ] Live verification recorded where deployment is a prerequisite.
- [ ] One PR `Closes #N` MERGED; issue closed; branch deleted.

## Out of scope

- The M5V multi-track timeline editor (**owned by #1749**): U4 stores a timecode and a resolution reference; it does not trim, split, ripple or undo.
- Authenticated browser recording (**#1802**); annotations attach to stages that already exist.
- The review inbox queue and its 24 h reminder (U3), and captions (U1); U4 emits the state those units read.
- Storyboard-level notes/annotations on #1804's board — U4 annotates run stages only, never the board.
- #1725's `produce.*` estate: U4 reads the stage/run surface and changes no produce action or blueprint.

## Deployment prerequisite

Yes for the live scenario only: creating and reading annotations on a deployed run waits on the repository's deployment gate. Construction and all seven local scenarios do not.

## Open questions

| # | Question | Owner | Default |
|---|---|---|---|
| 1 | Timecode precision — frame number or milliseconds? | delivery session | milliseconds, rounded to the stage's produced frame rate at read |
| 2 | Do annotations survive a stage regenerate or bind to the stage instance? | delivery session | bind to the stage instance; a regenerate starts a new instance with an empty set |
| 3 | Is the resolution reference a free string or a typed pointer into the applied edit? | delivery session | free string for U4; typed when #1749 defines the editor model |

## Evidence at completion

| Scenario | Command / test | Result | SHA |
|---|---|---|---|
| `@verify=P1.1` | `crates/actions/tests/annotations.rs::create_list_tenant_scoped` | to fill | to fill |
| `@verify=P1.2` | `crates/actions/tests/annotations.rs::create_list_tenant_scoped` | to fill | to fill |
| `@verify=P1.3` | `crates/actions/tests/annotations.rs::update_body` | to fill | to fill |
| `@verify=P2.1` | `crates/actions/tests/annotations.rs::timecode_validation` | to fill | to fill |
| `@verify=P2.2` | `crates/actions/tests/annotations.rs::timecode_validation` | to fill | to fill |
| `@verify=P3.1` | `crates/actions/tests/annotations.rs::lifecycle_transitions` | to fill | to fill |
| `@verify=P3.2` | `crates/actions/tests/annotations.rs::lifecycle_transitions` | to fill | to fill |
