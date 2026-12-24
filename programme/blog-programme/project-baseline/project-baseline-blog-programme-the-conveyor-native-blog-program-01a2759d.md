---
document_id: "01a2759d-7f2b-71e0-a43c-96eee4324af2"
version: 1
title: "Project baseline — BLOG-PROGRAMME the conveyor-native blog programme"
project: "BLOG-PROGRAMME"
unit: "BLOG-PROGRAMME"
category: "project-baseline"
published_at: "2026-12-14T17:49:05.368836+00:00"
---

# Project baseline — BLOG-PROGRAMME the conveyor-native blog programme

## Scope

The scope baseline is `BLOG-SPEC.md` v1 (2026-12-06) as decomposed by `docs/plans/blog/00-INDEX.md`:
B01–B10, R01–R05 and R06–R11, one architecture register and one project per article. The scope is
frozen by the plan-set coverage table (each BLOG-SPEC section has exactly one owning plan). No
change request has been recorded against this scope in the live snapshot.

## Schedule

No schedule baseline is recorded: the `msp.project_baselines` collection has 141 rows and none
names `BLOG-PROGRAMME`, and the project has no start/finish dates. Three measured plan baselines do
exist as commit pins: inception `main@d8bb574bb927b90678a7858af2de4b84db610d0c` (2026-12-06),
phase 2 `main@6a5199d1b4fea99af0d1515156b5977184a55908` (2026-12-09) and phase 3
`main@78f0eb1ff11d13edd3cb672ec0c59980b05c2e47` (2026-12-09). The determination is that these are
plan baselines, not a schedule baseline.

## Cost

No cost baseline exists: the snapshot carries no cost, budget or effort rows for the project. The
only quantified control is the WIP limit — one article in `draft` per editor, expressed as a
programme config key and enforced at the draft stage, not a scheduler. The programme records no
spend target; no cost figure is fabricated here.

## Approval

The baseline is **unapproved**. Evidence: zero project-baseline rows for `BLOG-PROGRAMME`, project
status `draft` at version 1, and no approval decision naming the project. Under the delivery
contract a baseline is approved by a distinct approver after the scope, schedule and cost are
recorded; none of the three is recorded, so the gate has not been reached.
