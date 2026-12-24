---
document_id: "01a27599-00d6-71c4-994b-fd1d8829b5d0"
version: 1
title: "Definition of done — T8 Organisational memory (retrospective, 2026-11-28)"
project: "T8"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:43:18.899755+00:00"
---

# Definition of done — T8 Organisational memory (retrospective, 2026-11-28)

## Acceptance criteria

All four criteria are evidenced at their merge head: AC1 by the action and store tests, AC2 by the promotion and rejection scenarios, AC3 by the bad-run scenario, and AC4 by the merged commit and its preflight run. A criterion without a named test is not done.

## Evidence at completion

The evidence is `crates/actions/tests/lessons.rs`, `crates/store/tests/lesson.rs`, migration `0069_lesson_lifecycle.sql`, the merge `57d8ef8fe07de413e6a73430584ddd2cf2d59d7f` (PR #664, head `9e2b7f57`) and preflight run 45393424722.

## Repo gate

The compile and lint verdict is the repository's GitHub-hosted preflight; the targeted suites run through the sanctioned route. No local cargo build is a gate, and the closure does not claim one.

## Merge and closure

The delivery merged and the project closes in tranche 11 through its closure gate: the closure review is published with its four sections, the manifest states `closed`, and the receipt is green at the pinned snapshot. Incident references remain T7's scope.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #79 — T8 — Organisational memory
  - #963 — programme: tranche 11 — S14, T6, T8 packs, readiness and the two closures
  - #1334 — record: S19 — the 2 open rework packages as one project work package
- This document's published page: `docs/design/docs/output-01a22bb0-98d6-76bb-9cbb-2f90b7669801.html`.
