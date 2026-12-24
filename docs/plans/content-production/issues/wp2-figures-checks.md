> Live issue: #2943 — the live GitHub issue body is authoritative; this file preserves the design baseline.

## Goal
Land the figure and asset renderers, the figure plan and figure check, and the deterministic copy, evidence and SEO/a11y checks, and prove the blog and multimedia boundaries unchanged, so every content piece is renderable with provenance and blocked by deterministic findings.

## Plan / audit source
- Plan: `docs/plans/content-production.md` § Requirements R7–R8, R15, R18; § Target design § Figures and assets, § Deterministic checks, § Channel adapters; § Milestones M1–M2.
- Inception: `docs/plans/inception/CONTENT/00-project-brief.md`, `01-inception-analysis.md`, `02-architecture-design.md` § Requirements, § Aggregates, tables and actions (I6, I7, I12), § Decisions AD6, AD11.
- Queue: `docs/plans/content-production/issue-map.md` (design lane) — WP2 absorbs U5, U6, U7, CA4 and CA5.

## Programme
| Field | Value |
|---|---|
| Tranche | 15 (design #2914 / PR #2927; WP1 registers the CONTENT row) |
| Brief | `docs/plans/inception/CONTENT/00-project-brief.md` and `docs/plans/content-production.md` |
| ADM phase/plateau | A · PSA/HLD — adds Mermaid and HTML renders, chart-from-ledger, figure plan and deterministic checks (AD6, AD11) |
| Benefits | enabling — closes the gap that no figure provenance, chart-from-ledger renderer or deterministic content checks exist; enables CONTENT.4, CONTENT.5 and CONTENT.11 |

## Claim
| Field | Value |
|---|---|
| Branch | — |
| HEAD | — |
| Session | — |
| Updated | — |
| Adopted-from | — |

## References
| Kind | Reference | Resolves at |
|---|---|---|
| Plan | `docs/plans/content-production.md` § Target design § Figures and assets | main@ea4b8d2f7b (design PR #2927 merged) |
| Architecture | `docs/plans/inception/CONTENT/02-architecture-design.md` § Aggregates, tables and actions | main@ea4b8d2f7b (design PR #2927 merged) |
| Register | `docs/architecture/content/manifest.json` | main@ea4b8d2f7b (design PR #2927 merged) |
| Issue map | `docs/plans/content-production/issue-map.md` | main@ea4b8d2f7b (design PR #2927 merged) |
| Action | `media.render_html`, `media.generate_svg`, `media.generate_image`, `decks.render`, `produce.still`, `produce.speech`, `analyse.site` | main@ea4b8d2f7b (`docs/design/data/actions.json`) |
| Code | `crates/actions/src/media.rs`, `crates/render`, `crates/blog/src/figure.rs` | main@ea4b8d2f7b |
| Code | `crates/actions/src/blog/mod.rs` (38 `blog.*` actions) | main@ea4b8d2f7b |
| Table | `migrations/0167_blog_evidence.sql` (five typed blog tables) | main@ea4b8d2f7b |
| Workflow | `seed/processes/workflows/catalogue.yaml` (`blog.research`, `blog.divergent_authoring`, `blog.review`) | main@ea4b8d2f7b |
| Register | `docs/architecture/blog-programme/manifest.json` | main@ea4b8d2f7b |
| Test | `crates/actions/tests/blog_publish.rs::one_pr_no_merge` | main@ea4b8d2f7b |
| Test | `crates/actions/tests/blog_review.rs::b06_3_failed_review_is_counted_as_rework` | main@ea4b8d2f7b |
| Test | `crates/actions/tests/media_content_render.rs::mermaid_and_html_render_extensions`, `content_figures.rs::provenance_freshness_svg_safety`, `content_checks.rs::copy_evidence_seo_link`, `content_multimedia_assets.rs::shared_asset_plan_and_checks` | to create (this WP) |
| Issue | #2914, #1290, #2742, #2484 | open |
| Issue | #2574 | closed |

## Baseline
- Code: `main@ea4b8d2f7b13cbe41121376be05b175c78f43eb6`, measured 2026-12-16.
- Design docs resolve at main@ea4b8d2f7b (design PR #2927 merged); re-pin this baseline and the doc blob shas to the design merge sha when this issue is created after #2914 merges.

## Current state (measured)
| Part | State | Evidence |
|---|---|---|
| P1 Mermaid and HTML render extensions | ABSENT | `media.render_mermaid` is absent from `docs/design/data/actions.json`; `media.render_html` exists but the `device_scale_factor`, `full_page`, `clip` and `omit_background` extension is absent |
| P2 chart-from-ledger and figure plan/check | ABSENT | no `content.render_chart`, `content.figure_check` or `content.figure_plan/1` at baseline; `crates/blog/src/figure.rs` is a pure blog pattern only |
| P3 deterministic checks | ABSENT | `content.copy_check`, `content.evidence_check`, `content.seo_a11y_check` are absent from `docs/design/data/actions.json`; `analyse.site` exists for static analysis reuse |
| P4 shared multimedia assets and blog boundary | PARTIAL | `produce.still`, `media.generate_image`, `media.generate_svg`, `produce.speech`, `decks.render` exist in `docs/design/data/actions.json`; blog actions, five tables and three workflows exist at baseline |

## User story
As a content editor, I want every figure to carry source-to-render provenance and every page to be blocked by deterministic copy, evidence, SEO/a11y and figure checks, so that published content never ships a stale number, an unsafe diagram or a private reference.

## Parts and acceptance criteria

### P1 — Mermaid renderer and HTML render extensions
Source: `docs/plans/content-production.md` § Target design § Figures and assets; unit U5; requirement R7.
Requirement: add proposed runner kind `media.render_mermaid` producing static SVG with pinned renderer version, sha256, dimensions and safety validation, and extend existing `media.render_html` with `device_scale_factor` 1–3, `full_page`, `clip` and `omit_background` under pixel and byte caps.

```gherkin
Feature: Mermaid renders to static SVG and HTML renders support 2x, full-page and clip

  @verify=contentwp2.1
  Scenario: Mermaid SVG and extended HTML renders are pinned and bounded
    Given a source document containing Mermaid source and an HTML render request for the same page
    When media.render_mermaid and the extended media.render_html run
    Then Mermaid produces a static SVG document with renderer version, sha256, width and height, no egress by default and no script or external references
    And media.render_html accepts device_scale_factor 1–3, full_page, clip and omit_background within pixel and byte caps
    And an out-of-range scale, an unbounded clip or a render exceeding the pixel or byte cap is refused with a typed error
```

Verify: `crates/actions/tests/media_content_render.rs::mermaid_and_html_render_extensions` — contentwp2.1 (to create in this WP)

### P2 — Chart-from-ledger, figure plan and figure check
Source: `docs/plans/content-production.md` § Target design § Figures and assets; unit U6; requirement R7.
Requirement: add `content.render_chart` rendering bars, grouped bars and scorecards from ledger data, the `content.figure_plan/1` document with source-to-render sha256, renderer version, data refs, alt, caption, dimensions and provenance, and `content.figure_check` for freshness, metadata, SVG safety and origin rules.

```gherkin
Feature: figures record source-to-render provenance and figure check gates them

  @verify=contentwp2.2
  Scenario: a chart renders from ledger data and records its figure plan
    Given a content.evidence_ledger/1 with the referenced data fields and a chart spec
    When content.render_chart renders a bar, grouped-bar or scorecard figure
    Then content.figure_plan/1 records source_document_id, source_sha256, render_document_id, render_sha256, renderer name and version, data_refs, alt, caption, width and height
    And a chart referencing a field absent from the ledger is refused with a typed error and no figure is rendered

  @verify=contentwp2.3
  Scenario: figure check refuses stale, incomplete, unsafe or mislabelled figures
    Given a content.figure_plan/1 and its source ledger and render documents
    When content.figure_check runs
    Then a changed ledger value without re-render or a render sha mismatch fails with the stale-figure rule
    And missing alt, caption or dimensions fails and an SVG containing script or external references fails
    And a figure with provenance data_dashboard captioned as live product UI or a design mock labelled as a product screenshot fails
```

Verify: `crates/actions/tests/content_figures.rs::chart_from_ledger_records_plan` — contentwp2.2 (to create in this WP)
Verify: `crates/actions/tests/content_figures.rs::provenance_freshness_svg_safety` — contentwp2.3 (to create in this WP)

### P3 — Deterministic copy, evidence and SEO/a11y checks
Source: `docs/plans/content-production.md` § Target design § Deterministic checks; unit U7; requirement R8.
Requirement: add pure checks `content.copy_check`, `content.evidence_check` and `content.seo_a11y_check` returning findings with rule, block id, severity and pinned `checklist_version`, where deterministic failures block, warnings do not, and recorded allowlist exemptions are explicit.

```gherkin
Feature: deterministic checks gate copy, evidence and SEO/a11y

  @verify=contentwp2.4
  Scenario: deterministic checks fail unsafe copy, stale evidence and broken SEO or i18n
    Given a rendered content plan, its evidence ledger and the target repository metadata
    When content.copy_check, content.evidence_check and content.seo_a11y_check run
    Then public-unsafe copy such as API routes, port literals, commit hashes, internal-suffix hostnames, localhost, tenant ids, environment prefixes or private repository paths fails with a stable rule and block id
    And a superseded or retracted claim, a benchmark table missing its required caveat, a broken internal link or an en_only page carrying data-tr markers fails
    And every finding carries rule, block id, severity and the pinned checklist_version, and deterministic failures block while warnings do not

  @verify=contentwp2.5
  Scenario: clean content passes the checks with the pinned checklist version
    Given clean public-safe copy with current ledger claims, required caveats and allowlisted public repository links
    When the deterministic checks run
    Then copy_check, evidence_check and seo_a11y_check return ok with findings empty
    And the result records the pinned checklist_version and any recorded allowlist exemption
    And a recorded exemption applies only to its named rule and block id and never weakens another finding
```

Verify: `crates/actions/tests/content_checks.rs::copy_evidence_seo_link` — contentwp2.4 (to create in this WP)
Verify: `crates/actions/tests/content_checks.rs::clean_content_passes_with_checklist_version` — contentwp2.5 (to create in this WP)

### P4 — Shared multimedia assets and blog reuse boundary
Source: `docs/plans/content-production.md` § Target design § Other multimedia and § Channel adapters § Blog articles; units CA4, CA5; requirements R15, R18.
Requirement: apply the shared `content.figure_plan/1` and checks to stills, audio and decks while leaving deck theme and Office export with #2742, and verify BLOG-PROGRAMME actions, five typed tables, workflows and publish pattern are reused unchanged with no fork.

```gherkin
Feature: stills, audio and decks share the asset plan and the blog programme stays unchanged

  @verify=contentwp2.6
  Scenario: stills, audio and decks share the figure and asset plan and checks
    Given a brief planning a still, an audio item and a deck item
    When the shared figure and asset plan and checks run over the existing produce.still, media.generate_image, media.generate_svg, produce.speech, media.* and decks.render actions
    Then each asset records source and render sha256, alt or caption, dimensions or duration and provenance in content.figure_plan/1
    And public-link, licence and provenance checks apply equally to the multimedia assets
    And deck theme tokens and Office export remain owned by #2742 and are not implemented here

  @verify=contentwp2.7
  Scenario: the blog actions, tables and publish pattern stay unchanged
    Given the landed BLOG-PROGRAMME actions in crates/actions/src/blog/, five typed tables from migrations/0167_blog_evidence.sql and workflows blog.research, blog.divergent_authoring and blog.review
    When the content core is used beside the blog programme
    Then the blog actions, paths, kinds and publish pattern are unchanged with no contract fork
    And the five typed tables blog_claim, blog_artefact, blog_open_question, blog_article_evidence and blog_review are unchanged

  @verify=contentwp2.8
  Scenario: the blog review workflow stays unchanged
    Given the blog.review workflow and its review convergence and certification tests
    When the content core adds its own checks and figure plan
    Then blog review convergence and certification behave exactly as at baseline
    And no content.* action replaces or wraps a blog.* action
```

Verify: `crates/actions/tests/content_multimedia_assets.rs::shared_asset_plan_and_checks` — contentwp2.6 (to create in this WP)
Verify: `crates/actions/tests/blog_publish.rs::one_pr_no_merge` — contentwp2.7 (exists at `main@ea4b8d2f7b`)
Verify: `crates/actions/tests/blog_review.rs::b06_3_failed_review_is_counted_as_rework` — contentwp2.8 (exists at `main@ea4b8d2f7b`)

## Dependencies
| Relation | Issue | Why (source) | State |
|---|---|---|---|
| related | #2914 | design issue defining CONTENT and the issue map; closed by merged design PR #2927 | closed |
| related | #1290 | programme backlog rollup (at its 100-sub-issue limit); the live CONTENT rollup is the parent | open |
| related | #2742 | decks theme tokens and Office export are owned by #2742; adopted by the multimedia channel, not duplicated (plan Dependencies) | open |
| related | #2484 | analyse VLM/OCR actions are referenced as content-analysis reuse; not duplicated (plan Dependencies) | open |

Live issue #2943 is blocked by WP1 #2941. Shared registry files (`docs/design/data/actions.json`, `served-spec.lock.json`, registry/parity tests) are sequenced through WP1 then WP2; no parallel issue is opened for the same files.

## Definition of ready
- [ ] **Independent** — no `blocked-by`; lands new `crates/actions/src/content/` figure and check modules, the `crates/actions/src/media.rs` renderer extension and the new tests `media_content_render.rs`, `content_figures.rs`, `content_checks.rs` and `content_multimedia_assets.rs`; shares no files with WP3–WP5 and is sequenced after WP1 only on the shared registry files.
- [ ] **Negotiable** — the outcome fixed is Mermaid and extended HTML renders, chart-from-ledger, figure plan and check, deterministic checks and the blog/multimedia boundaries; rule-catalogue internals and renderer helper layout are settled at delivery.
- [ ] **Valuable** — closes the named gaps that no figure provenance or freshness check, no chart-from-ledger renderer and no deterministic copy, evidence or SEO/a11y check exists (R7, R8, R15, R18; CONTENT.4, CONTENT.5, CONTENT.11).
- [ ] **Estimable** — baseline `main@ea4b8d2f7b` measured 2026-12-16; files named: `crates/actions/src/media.rs`, new `crates/actions/src/content/` figure and check modules, `crates/render`, `crates/blog/src/figure.rs` pattern only, `docs/design/data/actions.json`, `served-spec.lock.json` and the four test files.
- [ ] **Small** — one issue, one branch, one PR for the five absorbed units (U5, U6, U7, CA4, CA5).
- [ ] **Testable** — eight scenarios `contentwp2.1`–`contentwp2.8`, each with a `Verify:` route: planned `media_content_render.rs`, `content_figures.rs`, `content_checks.rs` and `content_multimedia_assets.rs` targets plus existing `blog_publish.rs::one_pr_no_merge` and `blog_review.rs::b06_3_failed_review_is_counted_as_rework`.

## Definition of done

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| `contentwp2.1` | to fill | to fill |
| `contentwp2.2` | to fill | to fill |
| `contentwp2.3` | to fill | to fill |
| `contentwp2.4` | to fill | to fill |
| `contentwp2.5` | to fill | to fill |
| `contentwp2.6` | to fill | to fill |
| `contentwp2.7` | to fill | to fill |
| `contentwp2.8` | to fill | to fill |

## Out of scope
- Implementing `content.public_link_check` (WP4, unit U14) beyond the pure pattern reused here.
- Rendering website files, committing or serving them (WP4); browser QA and build/verify (WP3).
- New content tables; forking the blog contract, paths, kinds or publish pattern; editing `crates/actions/src/blog/` or the blog workflows.
- Deck theme tokens and Office export (owned by #2742); runtime Mermaid JavaScript or scripted SVG.
- Old-system shutdown/parity, 348-flow retirement, old-ledger import, 218-item parity and local compiling Cargo.

## Deployment prerequisite
No — the unit lands behind the repo gate (`preflight.yml` compile/lint verdict and the PR's `ci-public` suite); no deployment is required.

## Open questions
| # | Question | Owner | Default |
|---|---|---|---|
| 1 | Mermaid renderer image: pinned `@mermaid-js/mermaid-cli` in the browser image or a dedicated renderer image? | solution-architect | Pin the version in the browser image; measure size and security; a dedicated image only if required (AD6) |
| 2 | Copy-check exemptions: per-adapter or per-audience allowlist | solution-architect | Per-adapter and audience allowlist with recorded exemptions; deterministic failures block, warnings do not, never weaken all checks (AD11) |

## Evidence at completion
| Scenario | Command / test | Result | SHA |
|---|---|---|---|
