# Review pack: pr-arch-10 — Architecture runway

**Status: awaiting the owner's review.** Issue #3155. No review is recorded by this page.

**Published now:** version 1, id `01a2b152-9999-719e-8a9a-492a60d45341`, since 2026-12-26 07:48:31 UTC. The test account "FR Test", which agents use, created it and published it within two seconds (audit log). Nobody reviewed it: conveyor asks for a review only when a procedure has a source document, and this one has none. Issue #3155 asks for a human review first.

## What it is for

Plan architecture groundwork (an "enabler") in the same backlog as user features, with a measurable requirement and a link to the artefact it builds.

## What it makes people or agents do

- The solution architect creates a feature of the kind "architecture enabler" in the tranche.
- They give it a quality requirement with a target and a way to measure it, and link it to the architecture artefact.
- A different person approves the artefact when it is not approved yet.

**Gates:** A requirement without target or measurement, with more than one scope, or a link to an unknown artefact is refused.

## What the published version lacks

| The issue asks for | In the published row | In the document |
|---|---|---|
| Steps | none; the row has no field for them | 6 steps, each with its actions |
| Gates | no field; partly in the 3 "done" checks | yes |
| Gherkin | 4 plain sentences | 4 scenarios |
| Outputs | yes | yes |
| (not asked) What to do on failure, and who acts | no | 5 failure branches; role named |

- The check after a run only asks whether the output is not empty. It does not read the acceptance criteria.
- "Never a shadow backlog" is a rule for people; the product cannot see a second backlog.
- The distinct approver (step 6 of the document) is only "the approval where required" in the row.

Document: `docs/plans/procedures/architecture-and-pm-procedures.md`, section PR-ARCH-10. None of the 493 published processes and none of the 11 job bindings uses this procedure.

## What to check

- The live backlog holds one enabler (RUNWAY-ART16, made on 29 December as evidence). Is that the practice you want to start with?
- How much room may enablers take beside user features? Neither text says.

## The decision asked

1. **Approve as it is.** Not advised: the steps, gates and Gherkin that the issue asks for are missing.
2. **Approve after these changes** (advised), as version 2, which you review before it is published:
   - Put the steps and gates where a run uses them: a process that calls this procedure, or new fields in the product.
   - Add the scenarios, and a check that reads the criteria.
   - Name the distinct approver in the acceptance criteria.
   - Say who decides between an enabler and a user feature.
3. **Withdraw.** Version 1 is retired. Nothing stops working, because no process or job uses it.

Until you decide, version 1 stays published without a review.
