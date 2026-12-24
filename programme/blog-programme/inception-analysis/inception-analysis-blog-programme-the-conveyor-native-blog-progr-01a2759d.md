---
document_id: "01a2759d-778d-744d-89da-be74c413ccc9"
version: 1
title: "Inception analysis — BLOG-PROGRAMME the conveyor-native blog programme"
project: "BLOG-PROGRAMME"
unit: "BLOG-PROGRAMME"
category: "inception-analysis"
published_at: "2026-12-14T17:49:00.399243+00:00"
---

# Inception analysis — BLOG-PROGRAMME the conveyor-native blog programme

## Current state

The portfolio → programme → project hierarchy already exists in
`migrations/0123_portfolio_hierarchy.sql`; the programme is `conveyor buildout`
(`01a1d039-0d24-7d16-ae52-4841e96ccfac`) with tranche `pending`. The `program` project type in
`seed/catalogue.json` is a stub with `"phases": []` and `"card_types": []`. There is no
parent-project link: `migrations/*.sql` has no `parent_project`. There is no programme runtime; a
`programme` row is planning metadata and runs execute on projects, cards and processes. Roll-ups are
derived at read time by `crates/store/src/metrics.rs`, not stored.

The blog today is a chain of Claude Code agents and Python scripts: `scripts/research.py` (web,
media, book, papers, ledger), `scripts/blog_check.py`, `scripts/visuals.py` and `scripts/blog_index.py`
in `nonagentic_homepage`. `crates/blog` does not exist; no `blog_*` table and no dossier action
exist. `crates/actions/src/integrations/research.rs` declares generic scraper reads only, and the
GitHub transport `crates/actions/src/integrations/github.rs` is write-shaped with no read-only
file-at-ref method. `media_transcript` is blocked on #1674 (no path templating / POST read).
Documents are capped at 1 MiB output, 10 MiB upload, and `text/html` is not an allowed type.

## Reuse sources

- `migrations/0123_portfolio_hierarchy.sql` and `migrations/0051_tranche_review.sql` — placement and
  the append-only tranche decision record.
- `crates/store/src/seed.rs::catalogue()` (`seed/catalogue.json`), `crates/store/src/process_seed.rs`
  (`seed/processes/`), `crates/actions/src/process/call.rs` — install and child-process lifecycle.
- `crates/store/src/metrics.rs` — `tranche_rows_tx`, `usage_by_level_tx`, `benefit_rows_tx`.
- `crates/actions/src/integrations/github.rs` (`branch_head`, `commit_tree`, `tree`) and
  `research.rs` (`webscraper.scrape_url`, `webscraper.scrape_bulk`).
- `crates/actions/src/documents/mod.rs` and `crates/actions/src/prompt/mod.rs` — the document
  envelope and the refused-not-truncated prompt budget.
- Homepage authority: `scripts/research.py::check_dossier`, `scripts/blog_check.py`,
  `docs/blog/sources.toml`, `docs/blog/research/<slug>.toml`.

## Build vs reuse

Reuse the portfolio/tranche schema, the catalogue and process installers, the derived metrics, the
document store and the GitHub transport reads. Build: `blog_programme` and `blog_article` project
types (six phases `commission → research → draft → review → publish → verify`), the `blog_article`
card type and `seed/processes/types/blog_article.yaml` with regenerated `manifest.yaml`,
`blog.programme_bind`, `blog.commission_check`, `blog.start`, `projects.find`, the eight
`research.*` actions in `crates/actions/src/integrations/research_evidence.rs`, and the pure
`crates/blog` crate with the four `blog.dossier_*` actions and (at corpus mode) the five typed
tables.

Deliberately not built: a `parent_project_id` column (would create a second hierarchy beside the
dependency-edge model), a programme scheduler (no runtime exists), stored roll-ups (a second source
of truth), nested article workflows (the engine refuses nesting), shelling out to
`scripts/research.py` (a developer-machine contract), external handlers for tenant-scoped reads,
and substitute sources for an unobtainable edition.

## Risks

- Overloading the zero-phase `program` stub would leave a project unable to start a run; mitigated
  by separate `blog_programme`/`blog_article` types.
- The two-part catalogue install is order-sensitive: processes without the catalogue/prompt
  catalogue leave 123 agents and 0 prompt rows (README measurement, 2026-11-15).
- A hand-edited `seed/processes/manifest.yaml` is a defect; it is regenerated from type files.
- Dual truth can drift between homepage registers and conveyor; reconciliation is a
  `project_register_item(kind='issue')` on `BLOG-PROGRAMME`, never a silent edit.
- `media_transcript` is blocked until #1674; the shelf is private and a 393-page PDF ingest was
  OOM-killed; the GitHub transport is write-shaped; the dossier key spelling (`pages` vs `page`) is
  unverified in this session.
