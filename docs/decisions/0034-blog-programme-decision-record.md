# 0034 — BLOG-PROGRAMME: the conveyor-native blog programme decision record

**Status:** Accepted · Date: 2026-12-15
- **Project:** BLOG-PROGRAMME `01a24d28-ff17-713e-9270-5e00b83ee86a` (draft)
- **Scope:** the project's governing decision record (`project_decision_record:BLOG-PROGRAMME`, #2487)
- **Owner decision:** 2026-12-15 — one approved ADR carries each of the six projects' decision record

## Context

BLOG-PROGRAMME is a project of the conveyor buildout programme
(`01a1d039-0d24-7d16-ae52-4841e96ccfac`) whose description is the BLOG-SPEC implementation:
ten delivery units, one architecture register and one project per article. Its recorded problem
statement is that blog articles are produced by a chain of Claude Code agents with no run state,
no evidence ledger and no measured process; its desired outcome is that each article runs as a
governed conveyor project — researched, authored, reviewed, published as one PR and verified on
the merge SHA. The plan set is `docs/plans/blog/00-INDEX.md` and the project brief is
`docs/plans/inception/BLOG-PROGRAMME/00-project-brief.md`. The project is `draft` and declares no
tranche. The conformance audit reported `project_decision_record:BLOG-PROGRAMME` (P2): no
approved `kind='adr'` row named the project and no determination was recorded.

## Decision

BLOG-PROGRAMME is the project of record for the conveyor-native blog programme: each article is
one governed project, and the programme's governing decisions are the brief and plan set cited
above. Its status remains `draft` with no tranche placement while its inception record is not
adopted. This ADR is the project's approved decision record and the row carries its `project_id`.

## Alternatives considered

1. Leave the gap open — rejected: the register keeps reporting the governing decision absent.
2. Record only a `meta.decision_record` determination — rejected by the owner on 2026-12-15, who
   chose one approved ADR per project.
3. Author a full project charter — rejected: the project is `draft`, has no charter gate and its
   brief already states the outcome and boundary.

## Evidence

- Live project row `01a24d28-ff17-713e-9270-5e00b83ee86a`: description, `meta.problem_statement`,
  `meta.desired_outcome`, `meta.track = v2`, status `draft`.
- `docs/plans/blog/00-INDEX.md`; `docs/plans/inception/BLOG-PROGRAMME/00-project-brief.md`.
- Owner decision 2026-12-15 (#2487).

## Consequences

The `project_decision_record:BLOG-PROGRAMME` gap closes on the next audit of a fresh snapshot;
re-seeding the register never clears the row's `project_id`.
