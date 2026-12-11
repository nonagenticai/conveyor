# R10 — The two disclosed defects

Unit: #1979. Programme rollup: #1940. Baseline: `main@78f0eb1ff11d13edd3cb672ec0c59980b05c2e47`, measured 2026-12-09. Depends on R01, B07.

## Context

R10 owns the two phase-1 defects the programme disclosed and closes them: the OG card's fourth-line branch, deleted with no test that fails if it returns, and `blog.publish` accepting a file plan outside the allowed artefact set because the plan is never passed through `check_plan` before transport. Spec coverage: §10 (sharing and the OG card), §8 and §13 (publish discipline). R10 adds a re-introduction guard and a pre-transport validation; it does not redesign the card or the transport.

## Current state

- **OG fourth line.** `blog.og_render` composes a 1200×630 card with a title of at most 60 characters over at most three lines (`crates/actions/src/blog/og.rs:37-40`; B07 § Target design). The branch that could emit a fourth line was deleted and no test fails if it is reintroduced (issue #1979 P7).
- **Publish plan.** The publish submodules are registered in `crates/actions/src/blog/mod.rs:43-47` (`og`, `pr_status`, `publish`, `render`, `verify`). `check_plan` exists at `crates/actions/src/blog/publish.rs:135-196` and requires each published file to carry a `document_id` (R01 § Current state), but the plan is not passed through it before transport (issue #1979 P7).
- **Allowed artefacts.** A publish plan always carries the four artefacts plus the figure set: `blog/<slug>.html`, `docs/blog/research/<slug>.toml`, `assets/og/blog-<slug>.png`, the `docs/blog/BACKLOG.md` row edit, and the figure files R02 splices (B07 § Target design; R02).
- **Transport is bounded and never merges.** `crates/actions/src/integrations/github.rs` exposes `branch_head`, `commit_tree`, `tree`, `create_blob`, `create_tree`, `create_commit`, `create_ref` and `open_pull`, and the module header says "Never merges." (B07 § Current state).

## Target design

- **Re-introduction guard.** A guard test beside the OG render (`crates/actions/tests/blog_og_render.rs`) calls the real wrap function across titles at the 60-character cap and the wrap rule's boundary, and asserts the rendered card never carries a fourth line. The test fails if the branch is reintroduced, so the deletion is pinned by a test rather than a comment.
- **Plan validation before transport.** `blog.publish` calls `check_plan` on the ordered plan before any transport call. A plan naming a path outside the four artefacts plus the figure set is refused with a stable code; a compliant plan of four artefacts and two figures passes every path and the transport proceeds.
- **Refusal precedes transport.** Validation runs before `branch_head`/`commit_tree`/`open_pull`, so a refused plan leaves no branch ref, commit or pull request. The test asserts the absence, not merely an error return.

## Critical assessment

- **A snapshot proves nothing about the boundary.** One title at 60 characters passes today whether or not the fourth-line branch exists; the guard must sweep titles at 55–60 characters and the wrap boundary so the test is sensitive to the branch it is guarding.
- **The defect is a missing call, not a missing function.** `check_plan` exists and is correct; R10 wires it ahead of transport rather than adding a second validator, which would fork the rule.
- **Refusal is proven by absence.** A test that asserts an error after transport has already opened a PR is the defect replayed; the assertion must be that no branch ref, commit or PR exists.
- **The allowed set includes R02's figures.** A validator that hard-codes only the four artefacts will wrongly refuse a compliant plan with two figure files; the plan and its test name the figure set explicitly.
- **Rejected:** a prefix match that accepts any path starting with `docs/blog/` (a path outside the artefacts must be refused), and validating after the transport sequence has begun.

## Tools and engine changes

| Artefact | Kind | Input → output |
|---|---|---|
| `blog.publish` `check_plan` call | edit (`crates/actions/src/blog/publish.rs`) | plan + allowed set → accept or a stable refusal before transport |
| `crates/actions/tests/blog_og_render.rs` | test (extend) | titles at the cap → no fourth line |
| `crates/actions/tests/blog_publish.rs` | test (extend) | out-of-set plan refused, compliant plan accepted, no transport on refusal |
| `crates/actions/src/integrations/github.rs` | unchanged | the existing transport, called only after validation |

No new action, no transport change, no card redesign.

## Acceptance criteria

```gherkin
Feature: The two disclosed defects are closed

  @verify=R10.1
  Scenario: A re-introduced OG fourth line is caught
    Given the OG wrapper's wrap rule and the 60-character title cap
    When the guard test runs across titles at the cap
    Then it asserts no fourth line can be emitted and fails if the branch is reintroduced
    Verify: crates/actions/tests/blog_og_render.rs::fourth_line_reintroduction_is_caught — sweeps titles at the cap and the wrap boundary and asserts no fourth line.

  @verify=R10.2
  Scenario: Publish validates its plan before transport
    Given a plan naming a path outside the four artefacts plus the figure set
    When blog.publish runs
    Then it refuses before any transport call and no branch or PR exists
    Verify: crates/actions/tests/blog_publish.rs::plan_outside_artefacts_refused — asserts the stable refusal and no transport call.

  @verify=R10.3
  Scenario: A compliant plan still publishes
    Given a plan with the four artefacts and two figure files
    When check_plan runs
    Then it accepts every path and the transport proceeds
    Verify: crates/actions/tests/blog_publish.rs::compliant_plan_accepted — asserts every allowed path is accepted and the transport is reached.

  @verify=R10.4
  Scenario: Refusal precedes the transport
    Given a refused plan
    When blog.publish runs
    Then no branch ref, commit or pull request is created
    Verify: crates/actions/tests/blog_publish.rs::refusal_precedes_transport — asserts no branch ref, no commit and no PR exist after the refusal.
```

Verify R10.1: `crates/actions/tests/blog_og_render.rs::fourth_line_reintroduction_is_caught` (to create)
Verify R10.2: `crates/actions/tests/blog_publish.rs::plan_outside_artefacts_refused` (to create)
Verify R10.3: `crates/actions/tests/blog_publish.rs::compliant_plan_accepted` (to create)
Verify R10.4: `crates/actions/tests/blog_publish.rs::refusal_precedes_transport` (to create)

## Dependencies

| Edge | Type | What R10 needs |
|---|---|---|
| R01 | hard | the rendered article is a document carrying a `document_id`, which `check_plan` requires per file |
| B07 | hard | the four artefacts, the transport sequence and the "never merges" boundary |
| R02 | soft | the figure set is part of the allowed paths; a compliant plan names two figures |
| #1979 | unit | this plan is a slice of the phase-3 delivery unit |

## Out of scope

- Redesigning the OG card or changing the wrap rule's contract (B07).
- Changing `render_markdown` or the render step (R01).
- The retrieval verification and PR status (B07).
- Rendering figures (R02); R10 only validates that their paths are allowed.
- A general path allow-list for other services; the set is the blog publish plan.

## Open questions

1. **The refusal code.** Which stable code does a plan-outside-artefacts refusal carry — an existing `check_plan` code reused, or a new one? Reusing the existing code keeps one refusal surface.
2. **Figure-set size.** The scenario names two figure files; is the count fixed per article or does R02 emit a variable set? The validator must accept the set R02 produces.
3. **Guard placement.** Does the guard run only in the OG test, or also as a `blog.contract_check` rule over a committed card? The scenario asks for the test; the contract rule is a possible second surface.
