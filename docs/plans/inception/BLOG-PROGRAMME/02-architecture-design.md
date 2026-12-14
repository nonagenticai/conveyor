# BLOG-PROGRAMME — Architecture design

- **Status:** draft
- **Version:** 1.0
- **Author / date:** conveyor programme session (solution-architect role) / 2026-12-13
- **Reviewer / review date:** SRO / 2027-01-15 (the Board approves the contract; this record is delivery-level design)
- **Related project:** BLOG-PROGRAMME — the conveyor-native blog programme · programme row · plan `docs/plans/blog/00-INDEX.md`
- **Rationale:** define the to-be architecture of the blog production seam: its boundary, the aggregates, tables and actions it reuses, the decisions, the acceptance and the artefact set.
- **Published document:** not yet published — the live document id is recorded at publication.
- **Contract:** pending — the programme row is active at tranche 15 with measured status `proposed`; no delivery contract is claimed.
- **ADM phase / plateau:** G / PSA for the artefact; the register carries PSA, HLD and SD sources.
- **Entries:** context and boundary; aggregates, tables and actions; decisions; acceptance; architecture artefacts; migration and rollout; links.
- **Derivation / realization / reuse / dependency:** derived from the plan set and the fleet reference input by role; realised by the phase-2 unit (#1941) and the phase-3 unit (#1979); reuse sources cited below; related to T6, T13 and W1.
- **Links:** `00-project-brief.md`; `01-inception-analysis.md`; `docs/plans/blog/00-INDEX.md`; `docs/architecture/blog-programme/manifest.json`.

## Context and boundary

BLOG-PROGRAMME owns the production seam that turns a commissioned backlog row into a published,
retrievable article on the estate's websites, and the architecture register that governs it. One
article is one `blog_article` project and one work package; the programme project itself is a sibling
that owns the register and the seam, not the articles. The seam consumes the engine's actions,
workflows and typed evidence rows; it does not own the website's build, theme, hosting or deployment.

The seam runs: commission and claim → research plan and typed dossier → figure manifest and committed
source/render pair → divergent authoring and convergence → fresh review → publication as one pull
request → retrieval proof at the merged revision.

Outside the boundary: the backlog, source, taxonomy, research-question and role registers (read at a
pinned ref, written only through the publish pull request), any CMS, any runtime dependency on the
private fleet, marketing campaigns (M4) and media generation (M5A).

## Aggregates, tables and actions

**Tables reused (existing).** `migrations/0002_domain.sql:project`, `card`, `run`, `approval`,
`approval_decision`; `migrations/0123_portfolio_hierarchy.sql:portfolio`, `programme` (placement);
`migrations/0004_board.sql:custom_field` and the board tables; `migrations/0013_documents.sql:document`,
`repository`, `secret`; `migrations/0015_s11_procedure.sql:procedure`, `procedure_step`, `run_step`;
`migrations/0167_blog_evidence.sql:blog_claim`, `blog_artefact`, `blog_open_question`,
`blog_article_evidence`, `blog_review`; the model and architecture tables
(`migrations/0009_s08_models.sql:model`, `migrations/0054_architecture.sql:architecture_artifact`)
that back the register.

**No new table is claimed by this design.** The five typed evidence tables already exist. If an open
unit needs a further migration, that unit owns it and names it at the unit; this record does not
invent a second evidence, document or run store.

**Invariants.**

I1 one commissioned row is one `blog_article` project, one work package card and one run; no shadow
article record.
I2 the five typed tables are authoritative at the evidence gate; the dossier document is an export,
not a second ledger.
I3 a typed unavailable is an open question; it is never replaced by a substitute source.
I4 review is a fresh, read-only verifier per unresolved sentence; it never edits the article.
I5 publication opens exactly one branch, commit and pull request and never merges; a second publish
of the same snapshot adopts that pull request.
I6 the retrieval proof is pinned to the merged revision; a queued or unmerged revision is unverified.
I7 the plan set is the architecture register's source; the register is model-backed, never prose with
empty metadata.
I8 no CMS, no second site build and no runtime dependency on the private fleet.

**Actions reused (existing).** `blog.start`, `blog.commission_check`; `blog.manifest_parse`,
`blog.contract_check`, `blog.vocabulary_load`, `blog.dossier_merge`, `blog.dossier_validate`,
`blog.dossier_slice`, `blog.claims_query`, `blog.dossier_export`; `blog.research_plan`,
`blog.research_compose`; `blog.framings_plan`, `blog.cores_compose`, `blog.check_merge_plan`,
`blog.check_shape`, `blog.check`, `blog.claim_map`, `blog.index_check`; `blog.review_plan`,
`blog.review_certify`, `blog.review_fix`, `blog.review_recheck`, `blog.review_converge`,
`blog.split_refuse`, `blog.rq`, `blog.spec_bundle`, `blog.metrics`; `blog.render`, `blog.og_render`,
`blog.publish`, `blog.pr_status`, `blog.verify_retrieval`. Platform actions: `projects.get|create`,
`process_runs.start`, `approvals.request|decide`, `documents.create|update|publish`, and the
repository read/write client behind `repositories.*`.

**Actions proposed (plan).** None is named here. If an open unit requires a new action, the unit
fixes its exact name and schema; this record does not invent a family.

**Workflows reused (existing data).** `blog.research`, `blog.divergent_authoring`, `blog.review` in
`seed/processes/workflows/catalogue.yaml`. The engine advances the run; the actions above are the
steps.

## Decisions

D1 **One article is one project, one card and one run.** Alternative: an article row in a bespoke
table. Consequence: the article inherits the programme's projects, boards, delivery-item contract and
evidence, with no second work-item model.

D2 **The typed evidence rows are the gate's authority.** Alternative: the dossier document alone.
Consequence: the document is the portable export; the five tables carry claim, artefact, open
question, article-evidence and review rows and are read at the gate.

D3 **Publication is a pull request to the estate website repository.** Alternative: a CMS write or a
direct static upload. Consequence: one branch, commit and PR; no merge by the publisher; the
website's own CI builds the article and retrieval runs only after merge.

D4 **Review is per unresolved sentence and fresh.** Alternative: one reviewer for the whole article.
Consequence: one verifier per unresolved sentence, deterministic convergence, and separation of
duties — the writer never certifies its own draft.

D5 **The fleet is a reference input, never a dependency.** Alternative: import the fleet's scripts or
prompts. Consequence: the generic parts (role separation, dossier schema, manifest checker, fresh
review, figure provenance, publish-plus-retrieval gate) are conveyor rows; the house-specific parts
(taxonomy, thesis, source registry, branding, chat binding) are tenant configuration.

D6 **Research fans out per claim and review converges per sentence.** Alternative: a single research
pass and a single review pass. Consequence: the N-framing and variable-N runs are bounded workflow
fan-out, not unbounded agent loops.

D7 **The register is the architecture record.** Alternative: the plan set alone. Consequence: the
plan set is the source; `docs/architecture/blog-programme/` is the model-and-render record, validated
and published under the asset-authoring standard.

## Acceptance

The acceptance is the programme row's gate. It is duplicated from the brief so this design carries
its own gate.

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

## Architecture artefacts

**The register exists.** `docs/architecture/blog-programme/manifest.json` declares the project key,
five sources, **8 models** (`models/a_psa.archimate.json`, `b_hld.archimate.json`, `b_hld.uml.json`,
`c_hld.archimate.json`, `c_hld.uml.json`, `c_hld-evidence.uml.json`, `c_hld-fanout.uml.json`,
`e_hld.archimate.json`), **11 artefact bindings** (solution concept, business capability map,
application communication, application use case, benefits, business use case, class, logical data,
process/application realization, project context and sequence) and **5 process sources**
(`blog-article-production`, `blog-editorial-review`, `blog-programme-cadence`, `blog-publish-verify`,
`blog-research-review-fanout`).

**Standard applied.** The register follows the asset-authoring standard owned by the ASSET project:
`python3 -I scripts/model-artefacts.py --check --project BLOG-PROGRAMME` offline, then the hash chain
(`models.validate` → `models.publish` → `models.render`), then byte-backed publication
(`documents.create` → `documents.request_publish` → `documents.publish`), with entries, typed links
and a distinct approver. The live row state is measured at the first unit with
`--verify --project BLOG-PROGRAMME`; the register's committed pack may lag the live record.

**Artefacts planned (not created here).** Any artefact a remaining unit requires — for example the
integration model or studio view R11 names — is created at that unit against the register's standard.
No new artefact type or model kind is invented by this record; the profile is read first with
`architecture.profile_get`.

## Migration and rollout

**No migration is proposed by this record.** The five evidence tables already exist. An open unit that
needs a migration owns it, expand-only, with `--check-lock` handled at that unit.

Order (plan): the phase-2 unit (#1941) on the index's stated baseline → the phase-3 unit (#1979) →
the register's live verification and coverage read. The pack refresh follows the separate pack lane;
the `backed` column follows the committed pack, never a live claim in prose.

Rollback is the unit's own procedure retirement or migration policy; this record claims no schema to
roll back.

## Links

- Project brief: `00-project-brief.md`.
- Inception analysis: `01-inception-analysis.md`.
- Plan index: `docs/plans/blog/00-INDEX.md`.
- Fleet reference input (by role): `docs/plans/reuse/fleet-reference-inputs.md`.
- Register: `docs/architecture/blog-programme/manifest.json`.
- Asset-authoring standard: `docs/plans/asset-authoring.md`.
