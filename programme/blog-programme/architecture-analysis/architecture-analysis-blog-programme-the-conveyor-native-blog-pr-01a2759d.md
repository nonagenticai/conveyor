---
document_id: "01a2759d-4fa9-71b0-8354-5dd65dac4020"
version: 1
title: "Architecture analysis — BLOG-PROGRAMME the conveyor-native blog programme"
project: "BLOG-PROGRAMME"
unit: "BLOG-PROGRAMME"
category: "architecture-analysis"
published_at: "2026-12-14T17:48:51.517168+00:00"
---

# Architecture analysis — BLOG-PROGRAMME the conveyor-native blog programme

## Current state

The live record holds 29 architecture artifact rows for `BLOG-PROGRAMME`
(`01a24d28-ff17-713e-9270-5e00b83ee86a`) across ten ArchiMate-aligned types, published as 25
rendered instance documents plus one project dossier. The declared register home is
`docs/architecture/blog-programme/`; `00-INDEX.md` describes 6 models, 9 diagram bindings and 4 BPMN
processes. The record has no architecture contract, no compliance review and no waiver for this
project. Placement is by `migrations/0123_portfolio_hierarchy.sql`; there is no parent-project link.

## Options considered

- **Programme type** — reuse the zero-phase `program` stub or add `blog_programme`/`blog_article`.
  Chosen: add both types; `program` cannot start a run.
- **Ownership** — add `parent_project_id` or use sibling plus `project_dependency` edges. Chosen:
  edges; a parent column would create a second hierarchy beside §5.1.
- **Roll-ups** — stored totals or derived reads. Chosen: derive through `metrics.rs`; a stored total
  adds a write path and a second source of truth.
- **Cadence** — programme scheduler or config key plus stage gating plus tranche-review records.
  Chosen: the latter; no programme runtime exists.
- **Dossier storage** — five typed tables first or documents-first pilot then corpus. Chosen: pilot
  documents, then the five tables sharing one pure crate and the same ids.
- **Research handlers** — external or internal for tenant-scoped reads. Chosen: internal wherever
  `X-Tenant-Id` is needed, so a caller cannot forge the tenant header.
- **Evidence acquisition** — shell out to `scripts/research.py` or build typed actions. Chosen:
  typed actions; the CLI is a developer-machine, not tenant-scoped, contract.

## Risks

Order-sensitive two-part catalogue install; a hand-edited `seed/processes/manifest.yaml`; dual truth
between homepage registers and conveyor; a write-shaped GitHub transport that must not be reused to
read; `media_transcript` blocked on #1674; private-shelf coverage and a 393-page PDF OOM; document
ceilings (1 MiB output, no `text/html`); no token counting, so a claim-id slice can still exceed the
character budget; unverified dossier key spelling. Mitigations are named in the owning plans.

## Dependency map

- B01 → B02, B03, B04, B07, B10 (blocks).
- B02 → B01, B04, B08 (hard dependencies for project, card, brief and GitHub reads).
- B03 ↔ B04 (evidence produced versus evidence modelled and persisted); both consume B08.
- B04 → B08 (documents, prompt budgets) and B09 (sources, taxonomy, `research:` manifest field).
- B05, B06, B10 consume dossier slices and review rows; B07 owns the one register write path.
- Phase 2 R01–R05 (unit #1941) and phase 3 R06–R11 (unit #1979); phase 3 depends on PR #1959.
