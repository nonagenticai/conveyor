# BLOG-PROGRAMME — Project brief

- **Status:** draft
- **Version:** 1.0
- **Author / date:** conveyor programme session (business-analyst role) / 2026-12-13
- **Reviewer / review date:** SRO / 2027-01-15
- **Related project:** BLOG-PROGRAMME — the conveyor-native blog programme · programme row · plan `docs/plans/blog/00-INDEX.md`
- **Rationale:** state the inception basis for the blog programme: the estate's websites get one conveyor-native production seam from commission to retrieval proof, with the owner's private development fleet recorded only as a reference input and no CMS or fleet dependency.
- **Published document:** not yet published — this record is the inception body; the live document id is recorded at publication.
- **Contract:** pending — the programme row is active at tranche 15 with measured status `proposed`; this record authorises no tranche and no delivery contract.
- **ADM phase / plateau:** G / PSA for the artefact; the architecture register is `docs/architecture/blog-programme/`.
- **Entries:** outcome, boundary, reuse sources, inception units, dependencies, acceptance, capabilities, plan, risks, links.
- **Derivation / realization / reuse / dependency:** derived from the plan set B01–B10 and R01–R11 and from the fleet reference input by role; reuse sources below; related to the phase-2 unit (#1941), the phase-3 unit (#1979) and the projects whose verification and publish seams it consumes (T6, T13, W1).
- **Links:** `docs/plans/blog/00-INDEX.md`; `docs/plans/reuse/fleet-reference-inputs.md`; `docs/architecture/blog-programme/manifest.json`; `01-inception-analysis.md`; `02-architecture-design.md`.

## Outcome

The estate's websites run one conveyor-native blog production seam: a commissioned backlog row becomes
one governed article project and one work package, research becomes a validated typed dossier,
authoring diverges and converges, a fresh reviewer certifies, publication produces the website's
article HTML and social card through a pull request, and post-publication retrieval is proven. One
article is one project; every step is a registered action, a named workflow or a typed evidence row;
no step is a private script or an external CMS. The owner's private development fleet is the worked
reference for the pipeline shape by role, never a runtime dependency.

## Boundary

**In:** commissioning and claim; research planning and the typed dossier; the figure manifest and its
committed source/render pair; divergent authoring and convergence; review and fact validation;
publication and the retrieval proof; the content contract that binds the article shape; the plan set
and the architecture register that govern the seam.

**Out:** the websites' site build, theme, hosting and deployment (the publish target is the estate
website repository, by role); ownership of the backlog, source, taxonomy, research-question and role
registers (they are read at a pinned ref and written only through the publish pull request); any CMS;
any runtime dependency on the private fleet; marketing campaigns (M4) and media generation (M5A).

## Reuse sources

| Source | Question the analysis answers |
|---|---|
| The plan set `docs/plans/blog/00-INDEX.md`, B01–B10 and R01–R11 | which seam each unit owns, and in what order |
| `docs/plans/reuse/fleet-reference-inputs.md` | what the worked pipeline looks like by role, and what is generic versus house-specific configuration |
| The registered `blog.*` actions (`crates/actions/src/blog/`, `blog_start.rs`, `blog_commission.rs`) | which step is already an action and which remains a plan |
| The named workflows `blog.divergent_authoring`, `blog.research` and `blog.review` (`seed/processes/workflows/catalogue.yaml`) | where the engine drives the step |
| The five typed evidence tables (`migrations/0167_blog_evidence.sql`) | which evidence rows are authoritative at the gate |
| The `blog_programme` and `blog_article` project types (`seed/catalogue.json`) | what a delivered article is as a project and a card |
| Documents, repositories, approvals, procedures and runs | which platform primitive each step consumes |

## Inception units

`analysis` — the measured current state and the reuse/build split. `architecture` — the delivery
design against the existing register and the open seam units. The plan index records the inception
unit as #1711; this record does not claim that unit's live state.

## Dependencies

The programme row's `depends_on` is empty; the edges below are relations, not construction blockers.

| Relation | Issue / project | Why |
|---|---|---|
| related | #1940 | phase-2 rollup: the production seam |
| related | #1941 | phase-2 unit: render, figures, typed ingestion and end-to-end integration |
| related | #1979 | phase-3 unit: fan-out, convergence and typed evidence |
| relation | T6 | the verification ladder and separation of duties |
| relation | T13 | tool and credential governance |
| relation | W1 | the publish → dist → deploy → retrieval acceptance shape |
| relation | M4, M5A | downstream consumers of the content and figure discipline |

## Acceptance

The acceptance follows the programme row's gate — *the blog production seam publishes a commissioned
article end to end* — and maps each scenario to the project's open units and to the plan that owns
the area.

```gherkin
Feature: the blog production seam publishes a commissioned article end to end

  @verify=BLOG.1
  Scenario: a commissioned row becomes one governed article project
    Given an unclaimed backlog row
    When the commissioning action runs
    Then one project, one work package card and one run are created
    And a second claim of the same subject is refused, not duplicated

  @verify=BLOG.2
  Scenario: research produces a validated typed dossier
    Given a commissioned article with a research plan
    When the research fan-out and the dossier merge complete
    Then the claim, artefact, open-question, article-evidence and review rows are authoritative
    And a typed unavailable is an open question, never a substitute source

  @verify=BLOG.3
  Scenario: prose renders into the website article shape with figures spliced from committed pairs
    Given a converged draft and a figure manifest
    When the article is rendered
    Then the prose is the website article HTML
    And each figure splices from its committed source and render pair

  @verify=BLOG.4
  Scenario: review converges one verifier per unresolved sentence and never edits
    Given a draft with unresolved sentences
    When the review workflow runs
    Then each unresolved sentence has one fresh verifier verdict
    And convergence is deterministic and the reviewer never edits the article

  @verify=BLOG.5
  Scenario: publication opens one pull request and never merges
    Given a certified article
    When publication runs
    Then exactly one branch, commit and pull request carry the article, its figures and the register update
    And a second publication of the same snapshot adopts that pull request

  @verify=BLOG.6
  Scenario: retrieval is proven after the merge, not before
    Given the publication pull request is merged
    When the retrieval proof runs at the merge revision
    Then the article is findable through the site's retrieval surface
    And an unmerged or queued revision is reported as unverified
```

Verify: `crates/actions/tests/blog_start.rs::claimed_signal_blocks` and
`crates/actions/tests/blog_commission.rs::duplicate_subject_refused` — BLOG.1 (phase 1, unit #1940).

Verify: `crates/actions/tests/blog_seam_variable.rs::research_lane_drives_eight_items_through_real_actions`
and plan `docs/plans/blog/R09-typed-evidence.md` — BLOG.2 (phase 3, unit #1979).

Verify: `crates/actions/tests/blog_figures.rs::figure_splices_into_beat` and plan
`docs/plans/blog/R01-render.md` — BLOG.3 (phase 2, unit #1941).

Verify: `crates/actions/tests/blog_seam_variable.rs::review_lane_drives_six_verifiers_through_real_actions`
and plan `docs/plans/blog/R08-review-convergence.md` — BLOG.4 (phase 3, unit #1979).

Verify: `crates/actions/tests/blog_publish.rs::one_pr_no_merge` and
`crates/actions/tests/blog_publish.rs::second_publish_adopts_pr` — BLOG.5 (phase 2, unit #1941).

Verify: `crates/actions/tests/blog_verify_retrieval.rs::unmerged_refused_queued_unverified` and
`crates/actions/tests/blog_verify_retrieval.rs::retrieval_confirmed_after_merge` — BLOG.6 (phase 2,
unit #1941; phase 3, unit #1979).

## Capabilities

Solution architecture, Rust delivery, the BDD delivery item, release operations, and the editorial
roles by role: commissioner, researcher, illustrator, writer and fresh editor.

## Plan

The project registers when its first unit is opened; the programme row is active at tranche 15 with
measured status `proposed`. The plan index records the phase-2 rollup #1940 with unit #1941 and the
phase-3 unit #1979; those are the open units this acceptance reflects. No tranche authorisation is
claimed here. Session starter: `docs/plans/blog/00-INDEX.md` and the owning `B##`/`R##` plan.

## Risks

- The fleet is treated as a dependency rather than a reference → check: the fleet reference's boundary
  section is read at the first unit; no path, credential, prompt or script is imported.
- The publish target is mistaken for a CMS → check: publication is a pull request and never merges.
- Evidence stays prose while delivery advances → check: the five typed tables are read at the gate
  and the typed-evidence unit (#1979) owns the migration.
- A queued run is claimed as retrieval proof → check: the retrieval action treats a queued revision
  as unverified.
- The phase-2 unit is based on a lane that has not merged → check: the index's stated baseline before
  the unit starts.
- The plan set and the register drift apart → check: `scripts/ci/check-blog-plans.py`.
- The fleet's house-specific taxonomy and thesis leak into core code → check: the fleet reference
  names them as tenant configuration, never core.

## Links

- Plan index and section ownership: `docs/plans/blog/00-INDEX.md`.
- Phase-2 plans: `docs/plans/blog/R01-render.md` … `R05-integration.md`.
- Phase-3 plans: `docs/plans/blog/R06-framings-fanout.md` … `R11-integration.md`.
- Fleet reference input (by role): `docs/plans/reuse/fleet-reference-inputs.md`.
- Architecture register: `docs/architecture/blog-programme/manifest.json`.
- `01-inception-analysis.md`; `02-architecture-design.md`.
