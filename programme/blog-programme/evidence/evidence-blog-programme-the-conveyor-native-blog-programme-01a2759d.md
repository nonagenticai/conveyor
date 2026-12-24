---
document_id: "01a2759d-7560-7683-8e45-f2ec3fd8ce3c"
version: 1
title: "Evidence — BLOG-PROGRAMME the conveyor-native blog programme"
project: "BLOG-PROGRAMME"
unit: "BLOG-PROGRAMME"
category: "evidence"
published_at: "2026-12-14T17:48:58.857334+00:00"
---

# Evidence — BLOG-PROGRAMME the conveyor-native blog programme

## Claim

The live programme record carries a `BLOG-PROGRAMME` development-project row with an attached
architecture-artifact register and published artefacts; the project is the conveyor-native
implementation of `BLOG-SPEC.md` v1 and is still `draft`.

## Evidence

- Project row: `01a24d28-ff17-713e-9270-5e00b83ee86a`, key `BLOG-PROGRAMME`, name "BLOG-PROGRAMME —
  the conveyor-native blog programme", type `architecture`, status `draft`, version 1, created and
  updated 2026-12-06T21:01:01.683649+00:00, `repo_url` null.
- Placement: `programme_id` `01a1d039-0d24-7d16-ae52-4841e96ccfac` (`conveyor buildout`),
  `portfolio_id` `01a2377d-6a8b-7035-a6e1-2ffd1524c337`.
- Architecture rows: 29 artifact rows bound to the project across 10 artifact types —
  solution_concept, business_capability_map, business_use_case, process_flow, logical_data,
  application_communication, application_use_case, process_application_realization,
  project_context_diagram and benefits_diagram; artifact versions 1–3.
- Documents: 26 rows — 25 `architecture-artifact-instance` pages and one `project-dossier`
  (`01a25c0b-68e9-75c0-94c1-0ba00169f793`, "Project dossier — BLOG-PROGRAMME (retrospective, issue
  #1485)").
- Procedures: 10 rows across five names — Article production, Editorial review, Publish and verify,
  Programme cadence, Research and review fan-out.
- Cards: 3 on board `01a24d29-01e1-7393-9468-0354bf6088e7`; "Project start request analysis"
  (`01a24d29-059c-7316-87a8-450e2d2ef77f`) and two "Coach: Project start request analysis".
- WBS: 9 phase rows (Phase preliminary, Phase a–h), all `open`, with empty acceptance arrays.

## Verification

Read-only extraction from the snapshot `/tmp/u3-live2/data/`: `programme.json` (`projects` row by
key), `architecture.json` (`artifacts` filtered on the project/document link), `artefacts.json`
(`documents` by `project_id`), `config.json` (`procedures`) and `work.json` (`boards`, `cards`).
Plan facts are cited from `docs/plans/blog/00-INDEX.md` in the issue-2489 worktree. No write was
made to the live record.

## Links

Rollup #1709, inception unit #1711, phase-2 rollup #1940 and unit #1941, phase-3 unit #1979, PR #1959.
Project `01a24d28-ff17-713e-9270-5e00b83ee86a`; programme `01a1d039-0d24-7d16-ae52-4841e96ccfac`;
portfolio `01a2377d-6a8b-7035-a6e1-2ffd1524c337`; project dossier
`01a25c0b-68e9-75c0-94c1-0ba00169f793`; register path `docs/architecture/blog-programme/`.

## Gap

The record carries no architecture contract, no compliance review, no waiver, no project baseline,
no register item, no benefit profile and no acceptance or run result for this project; each
collection returned zero BLOG-bound rows. These are determinations about absent record content, not
claims that the plan work does not exist. The project being `draft` makes an empty gate record
expected, but it remains unproven by any live row.
