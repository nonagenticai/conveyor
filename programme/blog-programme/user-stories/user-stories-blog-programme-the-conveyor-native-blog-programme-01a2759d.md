---
document_id: "01a2759d-94de-704c-8c16-ceecc3accfc4"
version: 1
title: "User stories — BLOG-PROGRAMME the conveyor-native blog programme"
project: "BLOG-PROGRAMME"
unit: "BLOG-PROGRAMME"
category: "user-stories"
published_at: "2026-12-14T17:49:08.185783+00:00"
---

# User stories — BLOG-PROGRAMME the conveyor-native blog programme

## Personas

- **Blog programme owner** — the business actor who owns the programme decision and the spec
  (recorded in the solution-concept artifact entries).
- **Editor** — the business role that runs the review checklist and records a quoted verdict.
- **Reader** — the business actor the published articles serve.
- **Evidence curator** — the role named by the B04 user story: one canonical dossier per article.
- **Researcher and writer** — the roles B03 (evidence) and B05 (divergent authoring) separate.
- **Commissioner** — the role B02 replaces: picks one unclaimed BACKLOG row and starts the project.

## Stories

- As the evidence curator for the blog, I want one canonical dossier model with merge, validate,
  slice and export, so that every article's citations resolve to claims and every producing step
  receives only the evidence it needs. (B04, verbatim user story.)
- As a programme owner, I want each article to be a governed conveyor project with one work-package
  card, so that blog delivery is indistinguishable from any other delivery in the estate. (B01.)
- As a commissioner, I want an unclaimed BACKLOG row to start exactly one project, card and run, so
  that two sessions cannot claim the same subject. (B02.)
- As a researcher, I want evidence acquisition to be tenant-scoped builtin actions, so that a
  dossier carries provenance instead of a researcher's home-directory script. (B03.)
- As an editor, I want the review checklist to produce a recorded verdict, so that publication has
  a gate rather than a chat assertion. (B06.)

## Scenarios

The stories are expressed as Gherkin in the plan files. Phase 1: B01.1–B01.7 (placement, sibling
relation, project types, card processes, one work package, edges, register truth); B02.1–B02.6
(unclaimed start, duplicate subject, claimed signal, replay, brief, split); B03.1–B03.8 (snapshot,
pinned read, book query, media search, transcript, papers, web capture, artifact lookup); B04.1–B04.7
(merge, conflict, validation, coverage, slice, context, export). Phases 2 and 3 add the R-plan
scenarios for render, figures, ingestion, defects, integration, fan-out, convergence, typed
evidence and the variable-N run.

## Verify

Each scenario carries a `@verify` id and a `Verify:` line. The plan-set gate is
`python3 -I scripts/ci/check-blog-plans.py --plan B0N`; action changes run
`bash scripts/ci/gate-affected.sh`; the named nextest tests are run through
`[redacted-path] for interactive work, with the repository's preflight as the
compile verdict. A story whose scenario has no runnable verify line is not ready.
