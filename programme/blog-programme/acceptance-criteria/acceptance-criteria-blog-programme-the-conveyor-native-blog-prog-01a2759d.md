---
document_id: "01a2759d-4c39-7267-a109-d83c22c17e95"
version: 1
title: "Acceptance criteria — BLOG-PROGRAMME the conveyor-native blog programme"
project: "BLOG-PROGRAMME"
unit: "BLOG-PROGRAMME"
category: "acceptance-criteria"
published_at: "2026-12-14T17:48:51.319348+00:00"
---

# Acceptance criteria — BLOG-PROGRAMME the conveyor-native blog programme

## Scenarios

The plan set defines 28 phase-1 scenarios: B01.1–B01.7, B02.1–B02.6, B03.1–B03.8 and B04.1–B04.7,
plus the R-plan scenarios in phase 2 (R01–R05) and phase 3 (R06–R11). Representative criteria: an
article project carries `portfolio_id` and `programme_id` (B01.1); `BLOG-PROGRAMME` and article
projects are siblings, never parent and child (B01.2); a duplicate subject is refused before any
claim signal (B02.2); any one existing artefact blocks a row (B02.3); a file is read at a pinned sha,
never a moving branch (B03.2); papers fail closed when the provider is absent (B03.6); merge
surfaces a conflict instead of silently choosing (B04.2); a slice never returns the whole dossier
(B04.5); export round-trips with the same stable ids (B04.7).

## Verify commands

- Plan set: `python3 -I scripts/ci/check-blog-plans.py --plan B0N`.
- Action changes: `bash scripts/ci/gate-affected.sh`.
- Plan-named nextest tests: run through `[redacted-path] interactively; the gate
  verdict is the repository's `preflight.yml` on the pushed branch.
- B02 uses `gate-affected.sh` with the named `blog_commission` and `blog_start` tests; B04 uses the
  `conveyor-blog` merge/validate/slice/context/differential tests and `python3 scripts/blog_check.py
  --check` on the shared fixtures.

## Results

The live snapshot records no acceptance result for this project: there is no run, no acceptance
collection entry and no WBS node carrying a non-empty `acceptance` array. The determination is that
the criteria are defined in the plans but have not been executed and recorded against
`BLOG-PROGRAMME`. A green plan-set grep would not be a substitute for the named scenarios; no such
result is claimed.

## Status

Status: **not executed / not met**. Evidence: project `draft`, 9 WBS phase nodes all `open`, zero
live acceptance rows, zero cards carrying a work-package spec. The definitions are complete in
`docs/plans/blog/`; execution is the ten delivery units' work, each of which must attach its
scenario results before this project can claim acceptance.
