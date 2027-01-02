# Review pack: pr-arch-12 — Waiver and PDCA review calendar

**Status: awaiting the owner's review.** Issue #3153. No review is recorded by this page.

**Published now:** version 1, id `01a2b152-c2a0-7566-892d-aa4fb630e690`, since 2026-12-26 07:48:42 UTC. The test account "FR Test", which agents use, created it and published it within two seconds (audit log). Nobody reviewed it: conveyor asks for a review only when a procedure has a source document, and this one has none. Issue #3153 asks for a human review first.

## What it is for

Accept a deviation for a limited time only, with a named owner, and look at it again on a fixed date (plan, do, check, act).

## What it makes people or agents do

- The programme architect plans the answer to a deviation and a date for the next look.
- The waiver is recorded with owner, reason, cost, risk and date; the calendar moves from plan to do.
- On the date, the owner renews it (check) or closes it with evidence (act).

**Gates:** The owner is not the reviewer. Who waives is not the contract requester. A high or unknown risk needs a Board decision. Only the owner renews or closes.

## What the published version lacks

| The issue asks for | In the published row | In the document |
|---|---|---|
| Steps | none; the row has no field for them | 7 steps, each with its actions |
| Gates | no field; partly in the 3 "done" checks | yes |
| Gherkin | 4 plain sentences | 4 scenarios |
| Outputs | yes | yes |
| (not asked) What to do on failure, and who acts | no | 5 failure branches; role named |

- The check after a run only asks whether the output is not empty. It does not read the acceptance criteria.
- The row does not say what happens when nobody acts on the date. The document does: the waiver lapses and the design gate refuses.
- The row does not name the last step of the document: take it to the Board, or order repair.
- The one live cycle (29 December) was renewed and closed by a test account that agents use. It shows that the actions work, not that an owner looked.

Document: `docs/plans/procedures/architecture-and-pm-procedures.md`, section PR-ARCH-12. None of the 493 published processes and none of the 11 job bindings uses this procedure.

## What to check

- How long may a waiver last, and how often may it be renewed? Neither text sets a limit.
- Who is a fit owner: may that be an agent account?

## The decision asked

1. **Approve as it is.** Not advised: the steps, gates and Gherkin that the issue asks for are missing.
2. **Approve after these changes** (advised), as version 2, which you review before it is published:
   - Put the steps and gates where a run uses them: a process that calls this procedure, or new fields in the product.
   - Add the scenarios, and a check that reads the criteria.
   - Add the lapse rule and the step to the Board.
   - Set a longest duration and a number of renewals, or state that there is none.
3. **Withdraw.** Version 1 is retired. Nothing stops working, because no process or job uses it.

Until you decide, version 1 stays published without a review.
