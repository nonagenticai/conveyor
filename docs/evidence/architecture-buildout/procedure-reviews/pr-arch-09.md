# Review pack: pr-arch-09 — RCDA decision cycle

**Status: awaiting the owner's review.** Issue #3155. No review is recorded by this page.

**Published now:** version 1, id `01a2b152-84a1-7759-917e-26ec5586cc5a`, since 2026-12-26 07:48:26 UTC. The test account "FR Test", which agents use, created it and published it within two seconds (audit log). Nobody reviewed it: conveyor asks for a review only when a procedure has a source document, and this one has none. Issue #3155 asks for a human review first.

## What it is for

Decide architecture questions in order of risk and cost, and record each decision with its options, evidence and a link to the concern.

## What it makes people or agents do

- The solution architect, with the programme architect, puts a concern in one backlog and orders it by risk and cost.
- They read the existing artefacts and decisions, research options with their trade-offs, and record the decision (ADR).
- The Architecture Board decides when a contract, a principle or a deviation changes.

**Gates:** No decision without researched options. Board decision and a different approver when a contract, principle or deviation changes.

## What the published version lacks

| The issue asks for | In the published row | In the document |
|---|---|---|
| Steps | none; the row has no field for them | 6 steps, each with its actions |
| Gates | no field; partly in the 3 "done" checks | yes |
| Gherkin | 4 plain sentences | 4 scenarios |
| Outputs | yes | yes |
| (not asked) What to do on failure, and who acts | no | 4 failure branches; role named |

- The check after a run only asks whether the output is not empty. It does not read the acceptance criteria.
- "No decision exists without researched options" is a rule for people. I found no check for options in the decision actions; the test for it only records two options and reads them back.
- "An author decision is refused" holds for `approvals.decide`. It does not hold for `architecture.board_decide`, which does not compare the decider with the requester.

Document: `docs/plans/procedures/architecture-and-pm-procedures.md`, section PR-ARCH-09. None of the 493 published processes and none of the 11 job bindings uses this procedure.

## What to check

- Is risk times cost the order you want, and who sets the two numbers?
- May work go on while the Board has not decided?

## The decision asked

1. **Approve as it is.** Not advised: the steps, gates and Gherkin that the issue asks for are missing.
2. **Approve after these changes** (advised), as version 2, which you review before it is published:
   - Put the steps and gates where a run uses them: a process that calls this procedure, or new fields in the product.
   - Add the scenarios, and a check that reads the criteria.
   - State that the options rule is checked by the reviewer, or have the product refuse a decision without options.
   - Say who decides for the Board, and that this is never the account that asked.
3. **Withdraw.** Version 1 is retired. Nothing stops working, because no process or job uses it.

Until you decide, version 1 stays published without a review.
