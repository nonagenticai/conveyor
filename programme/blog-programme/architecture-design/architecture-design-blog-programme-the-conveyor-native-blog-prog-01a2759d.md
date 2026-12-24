---
document_id: "01a2759d-589e-7769-8e0f-2996084a8241"
version: 1
title: "Architecture design — BLOG-PROGRAMME the conveyor-native blog programme"
project: "BLOG-PROGRAMME"
unit: "BLOG-PROGRAMME"
category: "architecture-design"
published_at: "2026-12-14T17:48:54.447775+00:00"
---

# Architecture design — BLOG-PROGRAMME the conveyor-native blog programme

## Context and boundary

The design implements `BLOG-SPEC.md` v1 as conveyor delivery. The boundary is the same one B01
fixes: conveyor is authoritative for execution state (projects, cards, runs, dossiers), the homepage
repository is authoritative for registers (`BACKLOG.md`, `sources.toml`, `taxonomy.json`,
`role-map.md`, research questions, `BLOG-SPEC.md`). Conveyor reads registers at a pinned ref and
writes nothing; the only writer is B07's publish PR. `BLOG-PROGRAMME` is a sibling of the article
projects, not their parent, because the schema has no parent-project link.

## Aggregates, tables and actions

- Project types: `blog_programme` and `blog_article`, phases `commission → research → draft →
  review → publish → verify`, installed from `seed/catalogue.json` by `seed.rs::catalogue()`.
- Card type `blog_article` with four list-stage processes `READY`, `DOING`, `QA`, `DONE` from
  `seed/processes/types/blog_article.yaml`, manifest regenerated, installed by `process_seed.rs`.
- Dossier tables at corpus mode (B04): `blog_claim`, `blog_artefact`, `blog_open_question`,
  `blog_article_evidence`, `blog_review`; one service, one database, one user. Pilot mode stores
  dossiers and slices as documents only.
- Actions: `blog.programme_bind`; `blog.commission_check`, `blog.start`, `projects.find`; eight
  `research.*` operations; `blog.dossier_merge`, `blog.dossier_validate`, `blog.dossier_slice`,
  `blog.dossier_export`.
- Card-before-run is enforced by `migrations/0097_work_package_card.sql`
  (`run_job_card_required`, `wbs_node_work_package_card_required`).
- Procedures in the live record: Article production, Editorial review, Publish and verify, Programme
  cadence, Research and review fan-out.

## Decisions

- Two new project types over the `program` stub; ownership is an edge, never `parent_project_id`.
- Registers have one source and one write path; drift is recorded, not silently edited.
- Research and writing are separate steps; every producing step returns `{document_id, sha256}` and
  verdicts, never evidence prose in `run_step.output`.
- A slice is always a document and refuses `slice_covers_whole_dossier`.
- Absence is typed: `unavailable` and `not_found` are distinct from an empty collection; papers fail
  closed when the provider URL is empty.
- The article workflow is not nested inside commissioning; the engine refuses nesting.
- A split is an owner/backlog decision recorded as `NEEDS-SPLIT`, never auto-performed.

## Acceptance

B01.1–B01.7 (placement, sibling relation, project types, card processes, one work package, edges,
register truth); B02.1–B02.6 (unclaimed start, duplicate subject, claimed signal, replay, brief,
split); B03.1–B03.8 (snapshot, pinned read, book, media search/transcript, papers, web capture,
artifact lookup); B04.1–B04.7 (merge, conflict, validate, coverage, slice, context, export
round-trip). Verify commands are `scripts/ci/check-blog-plans.py --plan B0N`,
`bash scripts/ci/gate-affected.sh`, and the named nextest tests run through
`[redacted-path] for interactive work (the gate verdict is preflight).

## Architecture artefacts

The record's 29 artifact rows cover ten types: solution concept (9 entries), business capability map
(9), business use case (12), process flow / step tables (4–12 entries per procedure), logical data
(11, latest 23), application communication (12, latest 16), application use case (8),
process/application realization (12), project context (25) and benefits (7). They are published as
architecture-artifact-instance documents and one project-dossier
(`01a25c0b-68e9-75c0-94c1-0ba00169f793`). `00-INDEX.md` also names the register home
`docs/architecture/blog-programme/`.
