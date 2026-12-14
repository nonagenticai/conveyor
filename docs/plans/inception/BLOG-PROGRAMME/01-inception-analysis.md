# BLOG-PROGRAMME — Inception analysis

- **Status:** draft
- **Version:** 1.0
- **Author / date:** conveyor programme session (business-analyst role) / 2026-12-13
- **Reviewer / review date:** SRO / 2027-01-15
- **Related project:** BLOG-PROGRAMME — the conveyor-native blog programme · programme row · plan `docs/plans/blog/00-INDEX.md`
- **Rationale:** establish the measured current state and the reuse/build split for the blog programme before the architecture design.
- **Published document:** not yet published — the live document id is recorded at publication.
- **Contract:** pending — the programme row is active at tranche 15 with measured status `proposed`.
- **ADM phase / plateau:** G / PSA for the artefact.
- **Entries:** current state, reuse sources, build vs reuse, risks.
- **Derivation / realization / reuse / dependency:** derived from the plan set and the fleet reference input by role; every current-state row cites a path that resolves; every future item is plan.
- **Links:** `00-project-brief.md`; `02-architecture-design.md`; `docs/plans/blog/00-INDEX.md`.

## Current state

| Fact | Evidence | Status |
|---|---|---|
| The blog programme and article project types exist as catalogue data. | `seed/catalogue.json:project_type[code=blog_programme]`; `seed/catalogue.json:project_type[code=blog_article]` | measured |
| Commissioning and claim are registered actions. | `crates/actions/src/blog_start.rs:blog.start`; `crates/actions/src/blog_commission.rs:blog.commission_check` | measured |
| The manifest, contract and dossier actions are registered. | `crates/actions/src/blog/mod.rs:blog.manifest_parse`, `:blog.contract_check`, `:blog.dossier_merge`, `:blog.dossier_validate`, `:blog.dossier_export` | measured |
| Research fan-out, divergent authoring and review exist as named workflow data. | `seed/processes/workflows/catalogue.yaml:key=blog.research`; `:key=blog.divergent_authoring`; `:key=blog.review` | measured |
| Render, social card, publish and retrieval are registered actions. | `crates/actions/src/blog/render.rs:blog.render`; `crates/actions/src/blog/og.rs:blog.og_render`; `crates/actions/src/blog/publish.rs:blog.publish`; `crates/actions/src/blog/verify.rs:blog.verify_retrieval` | measured |
| The five typed evidence tables exist. | `migrations/0167_blog_evidence.sql:blog_claim`, `:blog_artefact`, `:blog_open_question`, `:blog_article_evidence`, `:blog_review` | measured |
| Integration tests exercise commission, review, publish and retrieval. | `crates/actions/tests/blog_start.rs`; `crates/actions/tests/blog_review.rs`; `crates/actions/tests/blog_publish.rs`; `crates/actions/tests/blog_verify_retrieval.rs` | measured |
| Variable-N research and review convergence are tested. | `crates/actions/tests/blog_seam_variable.rs:research_lane_drives_eight_items_through_real_actions`; `:review_lane_drives_six_verifiers_through_real_actions` | measured |
| The architecture register exists as sources, models, artefacts and process definitions. | `docs/architecture/blog-programme/manifest.json` (8 models, 11 artefacts, 5 processes); `docs/architecture/blog-programme/processes/blog-publish-verify.bpmn` | measured; the live row state is to measure at the first unit |
| The plan set and its section ownership exist. | `docs/plans/blog/00-INDEX.md`; `docs/plans/blog/B01-programme-and-delivery-model.md` … `B10-programme-governance.md` | measured |
| The plan-set checker exists. | `scripts/ci/check-blog-plans.py` | measured |
| The fleet authoring pipeline is recorded as a reference input, by role. | `docs/plans/reuse/fleet-reference-inputs.md` | measured; input only |
| The programme row is `proposed` at tranche 15 and records issue #1940. | `seed/programme.json:BLOG-PROGRAMME` | measured |
| The backlog, source, taxonomy, research-question and role registers live in the estate website repository. | `docs/plans/blog/00-INDEX.md` §Section coverage | decided; read at a pinned ref, written only through the publish pull request |
| No external CMS is part of the seam. | `docs/plans/reuse/fleet-reference-inputs.md` §2 (publish); `docs/plans/blog/B07-publish-and-retrieval.md` | decided |

## Reuse sources

- `crates/actions/src/blog/mod.rs` — the manifest, contract, dossier, research, framing, review and
  metric actions the seam composes.
- `crates/actions/src/blog_start.rs:blog.start` and `crates/actions/src/blog_commission.rs` — the
  commissioning transition and its claim signals.
- `crates/actions/src/blog/render.rs:blog.render`, `blog/og.rs:blog.og_render`,
  `blog/publish.rs:blog.publish`, `blog/verify.rs:blog.verify_retrieval` — the publication seam and
  its proof.
- `seed/processes/workflows/catalogue.yaml:key=blog.research`, `:key=blog.divergent_authoring`,
  `:key=blog.review` — the engine-side workflows.
- `migrations/0167_blog_evidence.sql` — the five authoritative evidence tables.
- `seed/catalogue.json:project_type[code=blog_programme]`, `[code=blog_article]` — the project and
  card shape of a delivered article.
- `migrations/0002_domain.sql:project`, `:run`, `:approval`; `migrations/0123_portfolio_hierarchy.sql`
  — the programme placement and governance primitives.
- `migrations/0013_documents.sql:document`, `:repository`; `crates/actions/src/documents` — the
  dossier document and publish target.
- `docs/plans/reuse/fleet-reference-inputs.md` — the worked pipeline by role; an input to analyse,
  never a path to depend on.
- The plan set `docs/plans/blog/00-INDEX.md`, B01–B10 and R01–R11 — the area ownership and order.

## Build vs reuse

**Reuse as-is.** The project/board/card primitives, the run and approval records, documents and
repositories, procedures and their review/publish gates, the five typed evidence tables, the
registered `blog.*` actions and the three named workflows. The design composes these; it does not
fork them.

**Build (plan).** The open seam units only: the phase-2 unit (#1941) for render, figures, typed
ingestion and end-to-end integration, and the phase-3 unit (#1979) for N-framing fan-out, per-claim
research, review convergence and typed evidence. Each unit's exact action or migration is fixed in
that unit; this analysis names none it cannot cite.

**Not built.** A CMS, a second site build or deploy path, a second evidence store, a runtime
dependency on the private fleet, and any copy of the fleet's house-specific taxonomy, thesis or
prompts. The website's own scripts and registers remain outside this repository.

**No new table is claimed by this analysis.** If an open unit needs a migration, that unit owns it
and the typed-evidence migration is its precedent.

## Risks

| Risk | Source | Check |
|---|---|---|
| The fleet is imported as a dependency instead of analysed as a model. | `docs/plans/reuse/fleet-reference-inputs.md` §Boundary | The first unit reads the boundary; no path, credential, prompt or script crosses into this repository. |
| Evidence remains prose while delivery advances. | The five typed tables; R09 | The gate reads the typed rows; the typed-evidence unit owns any migration. |
| A queued or unmerged revision is reported as retrieval proof. | `crates/actions/src/blog/verify.rs:blog.verify_retrieval` | The action reports an unmerged revision as unverified and pins the merge revision. |
| The publish target becomes a CMS or an auto-merge. | `crates/actions/src/blog/publish.rs:blog.publish` | Publication opens one pull request and never merges; a second publish adopts it. |
| The phase-2 unit starts on a lane that has not merged. | `docs/plans/blog/00-INDEX.md` phase 2 | The index's stated baseline is checked before the unit. |
| The plan set and the register drift. | `scripts/ci/check-blog-plans.py`; `docs/architecture/blog-programme/manifest.json` | The plan-set gate runs; the register's live rows are measured at the unit. |
| The programme row is treated as an authorised tranche. | `seed/programme.json:BLOG-PROGRAMME` | The row is `proposed` at tranche 15; no tranche authorisation is claimed. |
