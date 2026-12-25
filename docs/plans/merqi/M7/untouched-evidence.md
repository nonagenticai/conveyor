---
document: merqi/M7/untouched-evidence
version: 1
status: draft
project: M7
category: acceptance
owner: release-manager
reviewer: SRO
review_date: 2027-01-15
---

# M7 acceptance — the old sales, marketing, growth and Twenty applications are untouched (M7.2)

Status: **draft — prepared measurement plan.** This document is the local verify target for
M7.2 (`acceptance/programme/M7.toml`). Its presence satisfies the M7.2 presence check only.
**No unchanged-state evidence has been measured or recorded yet**, and no claim is made that the
four applications are currently unchanged; every live clause is live-pending. No owner,
`approved_by` or approval row is written here (separation of duties).

## Scenario (M7.2)

From `docs/plans/merqi/M0/briefs/M7-cutover-decommission.md`:

> **M7.2 — the old sales, marketing, growth and Twenty applications are untouched.** Given the
> programme's input-only posture (D4), when the retirement completes, then no deployment,
> repository or traffic of the four applications is changed, and the evidence records the
> unchanged state.

## What exists in the repository

- **The input-only posture is decided.** D4
  (`docs/plans/merqi/M0/decisions/D4-fresh-build-posture.md`, owner 2026-12-04) makes the four
  repositories (`sales_app`, `marketing`, `growth`, `twenty`) read-only inputs; the old
  applications are left untouched operationally — **no freeze, no archive, no traffic change, no
  data migration and no decommission** by this programme. D3
  (`docs/plans/merqi/M0/decisions/D3-twenty-and-growth.md`) is amended in part by D4.
- **The programme record repeats the boundary.** `docs/plans/merqi/M0/briefs/M7-cutover-decommission.md`
  places "migrating or decommissioning the sales, marketing, growth or Twenty applications; any
  traffic switch of those applications" out of scope. The M1 and M6 disposition registers state
  that a `drop` means *not carried into conveyor*, not that a running old application is changed
  or decommissioned (`docs/plans/merqi/M1/drop-register.md`,
  `docs/plans/merqi/M6/disposition-register.md`), and `docs/plans/merqi/M1/disposition-register.md`
  records that D4 leaves the running old systems untouched.
- **The four sources were not measured by M1's first unit.**
  `docs/plans/merqi/M1/capability-inventory.md` §6 states that the sales, marketing, growth and
  CRM sources were not measured in that unit, and `docs/plans/merqi/M1/benefit-baselines.md` §1
  records the sales/CRM baselines as `unmeasured`. No repository file holds a read-only snapshot
  of the four applications' deployments, repositories or traffic state for comparison.
- **The retirement evidence that does exist covers the dead w2v estate, not these four.**
  `docs/evidence/2026-11-16-w2v-retirement.md` records the removal of dead w2v deployments in
  the `w2v` namespace; it does not measure the sales, marketing, growth or Twenty applications.

## Prepared read-only measurement plan (not executed)

1. **Baseline at M7 start.** With the read-only access the owner supplies, capture for each of
   the four applications, without writing anything: the repository head commit (read-only
   query), the deployed revision/digest and replica count, and a read-only endpoint/traffic
   check (status code sampled over the window). Record the command, timestamp and output.
2. **End-state capture at retirement completion.** Repeat the same read-only capture after the
   M7 retirement sequence and compare against the baseline; every field must be unchanged (no
   deployment, repository or traffic change).
3. **Record the unchanged state.** Store the two captures and the diff in the M7 closure
   evidence, naming the actor and date; an inaccessible source is a blocker, not an unverified
   claim. No write, switch, migration or decommission is performed as part of this check.
4. **Independent verification.** A fresh verifier checks the captures and the absence of changes
   (separation of duties); the owner signs the closure record.

## Sources

- `docs/plans/merqi/M0/briefs/M7-cutover-decommission.md`
- `docs/plans/merqi/M0/decisions/D3-twenty-and-growth.md`
- `docs/plans/merqi/M0/decisions/D4-fresh-build-posture.md`
- `docs/plans/merqi/M0/session-playbook.md`
- `docs/plans/merqi/M1/capability-inventory.md`
- `docs/plans/merqi/M1/disposition-register.md`
- `docs/plans/merqi/M1/drop-register.md`
- `docs/plans/merqi/M1/benefit-baselines.md`
- `docs/plans/merqi/M6/disposition-register.md`
- `docs/plans/merqi/M7/retirement-parity.md`
- `docs/plans/05-W2V-ABSORPTION.md`
- `docs/evidence/2026-11-16-w2v-retirement.md`

## Evidence status

The D4 posture, the brief's out-of-scope boundary, the disposition-register rules and the
statement that the four sources were not measured exist in the repository at this revision. No
baseline or end-state capture of the four applications was taken in this record and no unchanged
state is asserted.

## Live clauses

| Clause | State |
|---|---|
| No deployment, repository or traffic of the old sales, marketing, growth or Twenty applications is changed by the M7 retirement | live-pending |
| Read-only baseline and end-state captures record the unchanged state of the four applications | live-pending |
| A fresh verifier confirms the captures and the absence of any change | live-pending |
| The owner signs the M7 closure record carrying the unchanged-state evidence | live-pending |
