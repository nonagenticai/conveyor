# 0039 — WEBSITE-PROSPECTS: the website prospects decision record

**Status:** Accepted · Date: 2026-12-15
- **Project:** WEBSITE-PROSPECTS `01a260ea-fd7a-7009-ae83-c715ac36d787` (active)
- **Scope:** the project's governing decision record (`project_decision_record:WEBSITE-PROSPECTS`)
  and its tranche placement (`project_in_unauthorised_tranche:WEBSITE-PROSPECTS`, #2487)
- **Owner decision:** 2026-12-15 — placed in tranche 14; one approved ADR per project

## Context

WEBSITE-PROSPECTS ("Website prospects") is an active CRM-type project of the conveyor buildout
programme holding 14 intake cards. Its record carries no description and no written brief, and it
declared no tranche and no approved decision row, so the conformance audit reported
`project_in_unauthorised_tranche:WEBSITE-PROSPECTS` (P2) and
`project_decision_record:WEBSITE-PROSPECTS` (P2).

## Decision

WEBSITE-PROSPECTS is the website-prospects CRM intake project. On 2026-12-15 the owner placed it
in tranche 14 (`meta.tranche = 14`); it stays active in tranche 14, which the tranche-14
end-of-tranche review decides continue. This ADR is the project's approved decision record and
the row carries its `project_id`.

## Alternatives considered

1. Archive or retire the project — rejected: it holds 14 live intake cards and is current work.
2. Place it in the closed tranche 13 — rejected: the owner chose tranche 14.
3. Leave it unplaced — rejected: the register would keep reporting an active project outside an
   authorised tranche.

## Evidence

- Live project row `01a260ea-fd7a-7009-ae83-c715ac36d787`: name, `project_type_code = crm`,
  `meta.output_class = none`, status `active`, 14 cards on its board.
- Owner decisions 2026-12-15: tranche 14 (placement); one approved ADR per project (#2487).

## Consequences

The two gaps close on the next audit of a fresh snapshot: the tranche placement sits in tranche
14 (closed authorising after the continue review) and this row names the project.
