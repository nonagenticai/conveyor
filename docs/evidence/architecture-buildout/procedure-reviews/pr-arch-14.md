# Review pack: pr-arch-14 — Board lifecycle

**Status: awaiting the owner's review.** Issue #3153. No review is recorded by this page.

**Published now:** version 1, id `01a2b152-eab0-7ba8-843e-ba4e7f17a2ca`, since 2026-12-26 07:48:52 UTC. The test account "FR Test", which agents use, created it and published it within two seconds (audit log). Nobody reviewed it: conveyor asks for a review only when a procedure has a source document, and this one has none. Issue #3153 asks for a human review first.

## What it is for

Set up a governing body (Architecture Board or Design Board), let it start, take decisions and end it.

## What it makes people or agents do

- The enterprise architect opens the body as a draft with its charter, authority, limits and seats.
- The body starts only through its own approved decision.
- It holds sittings and records decisions; an active body cannot be changed quietly; it is retired at the end.

**Gates:** A draft body cannot decide. Starting needs its own decision. A decision under a delegation must name that delegation. Charter, members and limits of an active body cannot be edited.

## What the published version lacks

| The issue asks for | In the published row | In the document |
|---|---|---|
| Steps | none; the row has no field for them | 7 steps, each with its actions |
| Gates | no field; partly in the 3 "done" checks | yes |
| Gherkin | 4 plain sentences | 4 scenarios |
| Outputs | yes | yes |
| (not asked) What to do on failure, and who acts | no | 5 failure branches; role named |

- The check after a run only asks whether the output is not empty. It does not read the acceptance criteria.
- Both texts say that charter, authority and members must be filled. The product also demands the decision limits, so a body made exactly by this text can be refused.
- The document says that the requester never approves its own subject. The product does not check that here. The live Design Board was requested and started by the same account.
- The Design Board has no meeting type, quorum or sitting rules, so the sitting in this procedure cannot be held for it yet.

Document: `docs/plans/procedures/architecture-and-pm-procedures.md`, section PR-ARCH-14. None of the 493 published processes and none of the 11 job bindings uses this procedure.

## What to check

- May one account both ask for a board and start it?
- Is a board decision by an agent account under a delegation acceptable for starting a board?

## The decision asked

1. **Approve as it is.** Not advised: the steps, gates and Gherkin that the issue asks for are missing.
2. **Approve after these changes** (advised), as version 2, which you review before it is published:
   - Put the steps and gates where a run uses them: a process that calls this procedure, or new fields in the product.
   - Add the scenarios, and a check that reads the criteria.
   - Add the decision limits.
   - Say who starts a body, and that this is not the account that opened it. Have the product refuse it if you want that enforced.
3. **Withdraw.** Version 1 is retired. Nothing stops working, because no process or job uses it.

Until you decide, version 1 stays published without a review.
