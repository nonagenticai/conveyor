# Review pack: pr-arch-13 — Phase advance

**Status: awaiting the owner's review.** Issue #3153. No review is recorded by this page.

**Published now:** version 1, id `01a2b152-d687-7a9e-b332-edcddda0795c`, since 2026-12-26 07:48:47 UTC. The test account "FR Test", which agents use, created it and published it within two seconds (audit log). Nobody reviewed it: conveyor asks for a review only when a procedure has a source document, and this one has none. Issue #3153 asks for a human review first.

## What it is for

Close one architecture phase and open the next only when everything the phase needs is approved.

## What it makes people or agents do

- The programme architect reads the open phase, the adopted profile and the contract that belongs to the phase.
- They check that the required artefacts are approved and current.
- They ask for the advance; the product closes the phase and opens the next, or refuses and changes nothing.

**Gates:** Adopted profile; the open phase; approved artefacts; live contract. Phase G also needs the review, the Statement of Intent and any waiver. Phase H needs exactly one outcome.

## What the published version lacks

| The issue asks for | In the published row | In the document |
|---|---|---|
| Steps | none; the row has no field for them | 7 steps, each with its actions |
| Gates | no field; partly in the 3 "done" checks | yes |
| Gherkin | 4 plain sentences | 4 scenarios |
| Outputs | yes | yes |
| (not asked) What to do on failure, and who acts | no | 5 failure branches; role named |

- The check after a run only asks whether the output is not empty. It does not read the acceptance criteria.
- Both texts leave out a rule of the product: the Preliminary phase is refused when the principles catalogue differs from the adopted one, or when a derivation or realization is missing.
- The row does not say how to record the new phase. The document explains which action may write it and which one refuses.

Document: `docs/plans/procedures/architecture-and-pm-procedures.md`, section PR-ARCH-13. None of the 493 published processes and none of the 11 job bindings uses this procedure.

## What to check

- Is the list of required artefacts per phase the one you adopted?
- Who may ask for an advance? The row names no role.

## The decision asked

1. **Approve as it is.** Not advised: the steps, gates and Gherkin that the issue asks for are missing.
2. **Approve after these changes** (advised), as version 2, which you review before it is published:
   - Put the steps and gates where a run uses them: a process that calls this procedure, or new fields in the product.
   - Add the scenarios, and a check that reads the criteria.
   - Add the principles rule for the Preliminary phase.
   - Name the role that asks, and the way the phase is recorded.
3. **Withdraw.** Version 1 is retired. Nothing stops working, because no process or job uses it.

Until you decide, version 1 stays published without a review.
