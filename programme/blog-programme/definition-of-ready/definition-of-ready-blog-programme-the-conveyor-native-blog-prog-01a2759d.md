---
document_id: "01a2759d-6f1a-75a8-9879-cc9af9480ebd"
version: 1
title: "Definition of ready — BLOG-PROGRAMME the conveyor-native blog programme"
project: "BLOG-PROGRAMME"
unit: "BLOG-PROGRAMME"
category: "definition-of-ready"
published_at: "2026-12-14T17:48:55.480235+00:00"
---

# Definition of ready — BLOG-PROGRAMME the conveyor-native blog programme

## Independent

The ten units are separately deliverable: each plan owns its area, states its dependencies, and can
be taken as its own issue, lane and PR. B01 blocks B02/B03/B04/B07/B10 and B02 blocks only its own
consumers, so no plan requires the whole programme to land at once. The live record carries no
`project_dependencies` row yet, which is a determination about the register, not a merge of scope.

## Negotiable

Every plan carries `## Out of scope` and `## Open questions`. Open questions are real: the
`blog_programme` type name, WIP representation, tranche promotion, reconciliation owner, the pinned
homepage ref, and the dossier key spelling are explicitly left to the owner or a later decision.
Scope is described by outcome and acceptance, not fixed solution detail.

## Valuable

The recorded outcome is that each article runs as a governed conveyor project, researched,
authored, reviewed, published as one PR and verified on the merge SHA. The problem statement is a
chain of agents with no run state, no evidence ledger and no measured process. B04's story states
the reader-facing value: every citation resolves to a claim and every step gets only the evidence it
needs.

## Estimable

The plans name concrete files, actions and tests: `seed/catalogue.json`, `seed/processes/types/
blog_article.yaml`, `crates/actions/src/integrations/research_evidence.rs`, `crates/blog`, eight
`research.*` operations, four `blog.dossier_*` actions, and per-scenario test names. The work is
large but bounded and measurable; no plan relies on an unstated platform capability.

## Small

The delivery unit is one article = one project and one work package = one card. The programme is
split into ten phase-1 plans plus eleven R-plans, each with 4–8 scenarios. A single plan is a
session-sized unit; the programme is not one monolithic change.

## Testable

Every scenario has a unique `@verify` id (B01.1 … B04.7 and the R ids) and a runnable `Verify:`
line. The plan-set gate is `scripts/ci/check-blog-plans.py --plan B0N`; action work runs
`bash scripts/ci/gate-affected.sh`. The DoD is scenario-by-scenario, so "done" is a command and a
result, not an opinion.

## Dependencies

Typed edges are stated: B01 → B02/B03/B04/B07/B10; B02 → B01/B04/B08; B03 ↔ B04; B04 → B08/B09;
phase 3 depends on PR #1959. The live record has no `project_dependency` row yet, so these are
plan-level dependencies; the definition of ready is met in the plan set, not in the project
register.
