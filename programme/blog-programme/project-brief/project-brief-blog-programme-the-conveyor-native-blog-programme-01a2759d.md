---
document_id: "01a2759d-807d-756c-9024-4f99f6c7af5b"
version: 1
title: "Project brief — BLOG-PROGRAMME the conveyor-native blog programme"
project: "BLOG-PROGRAMME"
unit: "BLOG-PROGRAMME"
category: "project-brief"
published_at: "2026-12-14T17:49:04.887582+00:00"
---

# Project brief — BLOG-PROGRAMME the conveyor-native blog programme

`BLOG-PROGRAMME` turns `BLOG-SPEC.md` v1 (homepage `docs/BLOG-SPEC.md`, 2026-12-06) into a governed
delivery programme. The live row is `01a24d28-ff17-713e-9270-5e00b83ee86a`, key `BLOG-PROGRAMME`,
type `architecture`, status `draft`, programme `01a1d039-0d24-7d16-ae52-4841e96ccfac`, portfolio
`01a2377d-6a8b-7035-a6e1-2ffd1524c337`, version 1.

## Outcome

The recorded `meta.desired_outcome` is: "Each article runs as a governed conveyor project: researched, authored, reviewed, published as one PR and verified on the merge SHA." The recorded `meta.problem_statement` is: "Blog articles are produced by a chain of Claude Code agents with no run state, no evidence ledger and no measured process." The unit is one article = one project and one work package = one card carrying the `docs/SPEC_V2.md` §5.8 contract (story, Gherkin `@verify`, INVEST DoR, scenario-per-row DoD).

## Boundary

In scope: ten delivery units B01–B10 under `docs/plans/blog/`, the phase-2 seam R01–R05 (rollup #1940, unit #1941) and phase-3 R06–R11 (unit #1979), one architecture register under `docs/architecture/blog-programme/`, and one project per article. Out of scope here: prose authoring (B05), publish execution outside B07, and platform enablers restated in B08. `BLOG-PROGRAMME` does not own the article projects: with no parent-project link, they are programme-bound siblings joined by `project_dependency` edges.

## Reuse sources

- `migrations/0123_portfolio_hierarchy.sql` — portfolio, programme and project placement.
- `migrations/0051_tranche_review.sql` — append-only `programme_tranche_review`.
- `crates/store/src/seed.rs::catalogue()` and `seed/catalogue.json` — project-type install path.
- `crates/store/src/process_seed.rs` and `seed/processes/` — card-type process install path.
- `crates/store/src/metrics.rs` — derived roll-ups (`tranche_rows_tx`, `usage_by_level_tx`).
- `docs/SPEC_V2.md` §5.8 and §5.1 — the delivery-item contract and dependency edge model.

## Inception units

- Rollup #1709; inception unit #1711.
- Phase 2: rollup #1940, unit #1941, baseline `main@6a5199d1b4fea99af0d1515156b5977184a55908` (2026-12-09).
- Phase 3: unit #1979, baseline `main@78f0eb1ff11d13edd3cb672ec0c59980b05c2e47` (2026-12-09), depending on PR #1959.
- Inception baseline `main@d8bb574bb927b90678a7858af2de4b84db610d0c` (2026-12-06), per `00-INDEX.md`.

## Dependencies

B01 blocks B02, B03, B04, B07 and B10. B02 hard-depends on B01, B04 and B08. B03 and B04 are mutual: B03 produces evidence, B04 owns its shape and persistence. B04 depends on B08 (documents, prompt budgets) and B09 (sources and taxonomy). Backlog prerequisites become `project_dependency` edges of kind `blocks|needs|supersedes|informs`; a cycle is refused at creation.

## Acceptance

Each plan carries one Gherkin `Feature` with 4–8 `@verify` scenarios: B01.1–B01.7, B02.1–B02.6, B03.1–B03.8, B04.1–B04.7 and the R-plan scenarios. The plan-set gate is `python3 -I scripts/ci/check-blog-plans.py --plan B0N`; action changes run `bash scripts/ci/gate-affected.sh`. The live record holds no acceptance result, consistent with status `draft`; that absence is a determination, not a pass.

## Capabilities

Ten plan areas and four action families: programme binding (`blog.programme_bind`), commissioning (`blog.commission_check`, `blog.start`), research evidence (eight `research.*` operations) and the dossier (`blog.dossier_merge|validate|slice|export`). The live `config.json` capabilities collection has no blog-tagged row, so the capability is plan-level, not a catalogue entry.

## Plan

| Plan | File | Area |
|---|---|---|
| B01–B04 | `B01-programme-and-delivery-model.md` … `B04-dossier-data-model.md` | Programme, commissioning, evidence, dossier |
| B05–B10 | `B05-divergent-authoring.md` … `B10-programme-governance.md` | Authoring, review, publish, enablers, content, governance |
| R01–R11 | `R01-render.md` … `R11-integration.md` | Production seam, fan-out, typed evidence |
