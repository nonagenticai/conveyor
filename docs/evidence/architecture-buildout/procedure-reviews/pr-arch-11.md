# Review pack: pr-arch-11 — Compliance review

**Status: awaiting the owner's review.** Issue #3153. No review is recorded by this page.

**Published now:** version 1, id `01a2b152-adcf-7900-b821-e2dde0eebdb2`, since 2026-12-26 07:48:37 UTC. The test account "FR Test", which agents use, created it and published it within two seconds (audit log). Nobody reviewed it: conveyor asks for a review only when a procedure has a source document, and this one has none. Issue #3153 asks for a human review first.

## What it is for

Judge a delivery against its approved contract before the design gate (Phase G), and deal with every deviation.

## What it makes people or agents do

- The programme architect reads the live delivery contract, the approved artefacts and the profile.
- A reviewer who did not request the contract records one of six levels.
- A deviation is rejected, repaired or waived for a limited time; then the design gate is checked.

**Gates:** Reviewer is not the requester. One level per contract. A high or unknown risk needs a Board decision. The gate needs a live contract, its review, a live Statement of Intent and, for a deviation, a valid waiver.

## What the published version lacks

| The issue asks for | In the published row | In the document |
|---|---|---|
| Steps | none; the row has no field for them | 7 steps, each with its actions |
| Gates | no field; partly in the 3 "done" checks | yes |
| Gherkin | 4 plain sentences | 4 scenarios |
| Outputs | yes | yes |
| (not asked) What to do on failure, and who acts | no | 5 failure branches; role named |

- The check after a run only asks whether the output is not empty. It does not read the acceptance criteria.
- The row leaves out two of the three answers to a deviation: reject the change, or repair it. Read alone, it leads every deviation to a waiver.
- Nothing says how deep the reviewer must look. All five ARCH reviews say "consistent", while 20 of the 28 packages lack something they promised.

Document: `docs/plans/procedures/architecture-and-pm-procedures.md`, section PR-ARCH-11. None of the 493 published processes and none of the 11 job bindings uses this procedure.

## What to check

- Must each promise in the contract be checked against evidence, or is one level enough?
- Who may review? Today agents record the reviews through the conveyor-approver account.

## The decision asked

1. **Approve as it is.** Not advised: the steps, gates and Gherkin that the issue asks for are missing.
2. **Approve after these changes** (advised), as version 2, which you review before it is published:
   - Put the steps and gates where a run uses them: a process that calls this procedure, or new fields in the product.
   - Add the scenarios, and a check that reads the criteria.
   - Add "reject" and "repair" to the criteria.
   - Require one finding per promise in the contract, with its evidence.
3. **Withdraw.** Version 1 is retired. Nothing stops working, because no process or job uses it.

Until you decide, version 1 stays published without a review.
