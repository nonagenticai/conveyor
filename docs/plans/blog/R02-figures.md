# R02 — Figures and diagrams

Unit: #1941. Programme rollup: #1940. Baseline: `main@6a5199d1b4fea99af0d1515156b5977184a55908`, measured 2026-12-09. Depends on R01, B07 and B09.

## Context

R02 owns the figure seam named by BLOG-SPEC §11: a figure plan, a `{{figure:id}}` splice in the rendered article, a committed source-and-render pair, and refusal of an unknown kind or an unassigned beat. It completes the seam so that `blog.publish` accepts the figure paths alongside the four publish artefacts. Figures are the visual half of the reading experience; the citation and prose halves are R01.

## Current state

- The figure seam is ABSENT. `blog.publish` `check_plan` (`crates/actions/src/blog/publish.rs:135-196`) requires the four artefacts; it carries no path allow-list, so an extra figure file is already accepted when it names a stored document (measured 2026-12-09). The splice is the missing half.
- `blog.render` (R01, to create) does not yet render or splice figures.
- The in-tree visual renderer exists: `crates/render/src/lib.rs:199` (`render`), `:226` (`render_svg`), `:235` (`svg_to_png`), `:253` (`svg_to_png_sized`); a figure's committed render can come from it.
- The target shape accepts the article template `docs/blog/templates/article.html` (`crates/actions/src/integrations/research_evidence.rs:68`), and the homepage build consumes it (`docs/blog/fixtures/homepage/build.py:591`).

## Target design

A figure plan document plus a splice.

- **Figure plan.** Each figure carries `id`, `kind` (one of the seven spec kinds), the `beat` it belongs to, a committed `source` path, and a committed `render` path.
- **Splice.** A `{{figure:id}}` marker in prose is spliced by `blog.render` into that figure's beat section as the figure element; an unknown id is refused.
- **Committed pair.** Both the `source` and the `render` are committed in the same PR; a plan missing either path is refused.
- **Refusals.** An unknown kind is refused; a figure whose beat is not one of the seven or is not assigned is refused.
- **Publish acceptance.** `blog.publish`'s file plan carries the figure `source`/`render` paths alongside the four publish artefacts; the check is a test that they are accepted, not a loosening. The render action consumes the committed render as a stored document and never reads the target repository. No runtime step checks that the figure's source and render paths exist in the base tree: the typed plan refuses an empty path, and the committed pair is a review-time fact the plan records rather than a gate it can enforce. A tree check would need publish's credential and is deliberately not added here.

## Critical assessment

- The renderer exists but no figure kind maps to it yet; R02 maps kinds to renderers and commits both source and render so a figure is reproducible rather than a one-off binary.
- Publish's `check_plan` requires the four artefacts but has no allow-list, so figure paths were never rejected (measured against the function, 2026-12-09; correction of this plan's first draft). The acceptance test proves it rather than changing it.
- A figure with no beat cannot be placed; refusing it is cheaper and safer than guessing a section.
- The seven kinds are B09's content contract; R02 consumes the list and refuses anything outside it.
- A committed render can drift from its source; committing both makes the drift visible in review.

## Tools and engine changes

| Artefact | Kind | Input → output |
|---|---|---|
| `figure.plan` | document (to create) | figures: id, kind, beat, source path, render path |
| `{{figure:id}}` splice | change in `blog.render` (to create) | marker → figure element in the named beat, or unknown-id refusal |
| figure paths in `check_plan` | change (`crates/actions/src/blog/publish.rs:135-196`) | file plan accepts source/render pairs |
| `crates/actions/tests/blog_figures.rs` | test (to create) | the five acceptance scenarios |

No new renderer dependency; the in-tree `conveyor-render` functions are reused.

## Acceptance criteria

```gherkin
Feature: Figures splice into the article from a committed source-and-render pair

  @verify=R02.1
  Scenario: A figure plan splices a figure into its beat
    Given a figure plan with a diagram of a known kind assigned to the mechanism beat and a source/render pair
    When the article is rendered
    Then the mechanism section carries the figure element for that id
    Verify: crates/actions/tests/blog_figures.rs::figure_splices_into_beat asserts the figure element sits in the named section.

  @verify=R02.2
  Scenario: An unknown figure id is refused
    Given prose containing {{figure:missing}} and a figure plan without that id
    When the article is rendered
    Then it refuses with a stable code and returns no HTML
    Verify: crates/actions/tests/blog_figures.rs::unknown_figure_refused asserts the typed refusal.

  @verify=R02.3
  Scenario: A committed source-and-render pair is required
    Given a figure plan whose figure names only a render or only a source
    When the plan is validated
    Then it is refused because a figure must carry both a committed source and a committed render
    Verify: crates/actions/tests/blog_figures.rs::source_and_render_required asserts the missing-pair refusal.

  @verify=R02.4
  Scenario: An unknown kind or an unassigned beat is refused
    Given a figure of an unknown kind, or a figure whose beat is not one of the seven or is unassigned
    When the plan is validated
    Then it is refused with a stable code for the kind or the beat
    Verify: crates/actions/tests/blog_figures.rs::unknown_kind_or_unassigned_beat_refused asserts both codes.

  @verify=R02.5
  Scenario: Publish accepts the figure paths
    Given a file plan that includes the four publish artefacts and a figure's source and render
    When blog.publish check_plan validates it
    Then the plan is accepted and the figure paths are carried into the PR
    Verify: crates/actions/tests/blog_figures.rs::publish_accepts_figure_paths asserts check_plan accepts the plan and the paths reach the tree.
```

Verify R02.1: `crates/actions/tests/blog_figures.rs::figure_splices_into_beat` (to create)
Verify R02.2: `crates/actions/tests/blog_figures.rs::unknown_figure_refused` (to create)
Verify R02.3: `crates/actions/tests/blog_figures.rs::source_and_render_required` (to create)
Verify R02.4: `crates/actions/tests/blog_figures.rs::unknown_kind_or_unassigned_beat_refused` (to create)
Verify R02.5: `crates/actions/tests/blog_figures.rs::publish_accepts_figure_paths` (to create)

## Dependencies

| Edge | Type | What R02 needs |
|---|---|---|
| R01 | hard | the renderer that splices `{{figure:id}}` into the beat sections |
| B09 | hard | the seven figure kinds and the beat assignment contract |
| B07 | hard | the publish file plan that must accept the figure paths |
| #1941 | unit | this plan is a slice of the phase-2 delivery unit |

## Out of scope

- Generating the figure source with a model or a human (B09 authors figures; R02 commits what the plan names).
- The citation and prose rendering (R01).
- The publish transport and retrieval verification (B07).
- Any figure kind outside the seven §11 kinds.

## Open questions

1. **Kind-to-renderer map.** Which of the seven kinds are produced by `conveyor-render` and which require a committed external render?
2. **Figure count cap.** Does §11 cap the figures per article, and is that a plan refusal or B09 review?
3. **Render freshness.** Is a changed source with an unchanged render detected by a hash, or is it left to review?
