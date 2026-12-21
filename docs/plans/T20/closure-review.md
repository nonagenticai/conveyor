---
document: T20/closure-review
version: 1
status: draft
project: T20
category: closure-review
artifact_kind: closure-review
phase: G
plateau: capability
owner: programme-manager
reviewer: SRO
review_date: 2026-12-07
---

# T20 — Org charts, the chain of command and RACI: closure review

Draft prepared with the T20 pack. It frames the closure and leaves every verdict, live artefact id
and approval **to record** by the delivery session that closes the project. Nothing in this
document is a closure, a verdict or an approval.

## Project state

| Fact | Value |
|---|---|
| Live project record | `development_projects` row `01a249bc-6380-7de8-bf09-8367397aa880` |
| ADM phase | G |
| `programme_stage` | capability |
| Declared closure output | `closure-review` (this document; T20-A17) — its live `meta.closure_outputs` entry and publication are **to record** |
| Plan | `docs/plans/T20-org-charts-and-chain-of-command.md` |

## Closure statement — what closing T20 asserts

Closing T20 asserts, on live evidence and not on this pack:

1. **The project gate (§1) is met.** A programme and a project each render their chart from the one
   graph; `accept` resolves to the lowest ancestor holding it and refuses
   `409 no_authority_in_chain` where none does; a second `A` is `409 accountable_exists`; one seat as
   both `R` and `A` is `422 dual_control_same_holder`, with the sole-active-member exception; a
   benefit resolves to its accountable seat; the implementer cannot accept their own work package;
   a lapsed delegation stops resolving; a note to a vacant seat is `409 position_vacant` and moves
   no card.
2. **Every delivery unit is accepted on its own gate.** U1–U7 are merged on `origin/main` per the
   measured record (`evidence.md`); each §9 gate's result is to record. The per-unit summary is
   §Acceptance summary below.
3. **Every declared output is published.** All 17 expected outputs and the declared `closure-review`
   output carry a published, readable live artefact; a declared output that is unpublished blocks
   closure (the quality-manager #302 closure-evidence rule, §Outputs). The pack's markdown file is
   not publication; a row is published only when the live record says so.
4. **The Phase-G compliance review is recorded.** T20-A8 exists as a live verdict against the live
   delivery contract (T20-A7), with any follow-ups named. An absent compliance review blocks closure
   exactly as an unpublished output does.
5. **The seat read is live.** `benefits.accountable_seat` resolves a benefit to its accountable seat
   through the RACI `A` or the change chain's `approve` class, and the §9 U6 gate records T12's
   re-run naming the accountable seat per benefit in the tranche review: tranche-review copy `docs/evidence/t20/tranche-review/tranche-review-copy.md`, receipt `t12-rerun-receipt.json` (live `tranche-review` document `01a29783-8ccc-722c-acdf-0780c3a02efe`, published 2026-12-21T07:33:40Z; T12 re-run `architecture_and_benefits_acceptance` + `architecture_and_benefits_acceptance_one_human` both passed in CI run `50740124212` at `ae6c9ae6f5`; live half not exercised — owner ruling 2026-11-24; B7 remains unmeasured).
6. **The programme row is advanced through the programme's own path.** The closure is recorded by
   the closing session through `delivery-unit` and reconciled by `programme-sync`; this pack session
   does not write the row.

Closing T20 does **not** assert benefit realization. The benefit section below stays unmeasured
until a measurement is recorded by the owning role.

**Hard precondition.** Closure needs both (a) the Phase-G compliance review recorded against the
live delivery contract and (b) every declared output published. Either missing keeps the project
open regardless of the units delivered.

## Outputs

One row per register output (T20-A0–A17), in the artefact register's order: the live project's 17
`expected_outputs` plus the declared closure output. Every live artefact id and publication status
is **to record**; the closing session replaces "to record" only from a read-back of the live
record, never from the presence of a pack file.

| ID | Output | Document (per the artefact register) | Live artefact id | Publication status |
|---|---|---|---|---|
| T20-A0 | project-brief | `docs/plans/T20/project-brief.md` | to record | to record |
| T20-A1 | evidence | `docs/plans/T20/evidence.md` | to record | to record |
| T20-A2 | inception-analysis | `docs/plans/T20/inception-analysis.md` | to record | to record |
| T20-A3 | architecture-analysis | `docs/plans/T20/architecture-design.md` (PSA/analysis half; split at delivery if the live category is read alone) | to record | to record |
| T20-A4 | architecture-design | `docs/plans/T20/architecture-design.md` | to record | to record |
| T20-A5 | architecture-artifact | `docs/architecture/t20/manifest.json` (`model-artefacts/v1`, `project_key` T20, `project_id` `01a249bc-6380-7de8-bf09-8367397aa880`) and the seven live approved T9 rows traced in `docs/plans/T20/architecture-design.md:85-94` | to record | to record |
| T20-A6 | statement-of-architecture-work | `docs/plans/T20/statement-of-architecture-work.md`; live contract and board decision to record | to record | to record |
| T20-A7 | delivery-contract | `docs/plans/T20/delivery-contract.md`; live contract and board decision to record | to record | to record |
| T20-A8 | compliance-review | `docs/plans/T20/compliance-review.md`; live Phase-G verdict to record | to record | to record |
| T20-A9 | project-wbs | `docs/plans/T20/project-wbs-baseline-registers.md` (WBS section) | to record | to record |
| T20-A10 | project-baseline | `docs/plans/T20/project-wbs-baseline-registers.md` (baseline section) | to record | to record |
| T20-A11 | project-registers | `docs/plans/T20/project-wbs-baseline-registers.md` (registers) and `docs/plans/T20/artifact-register.md` | to record | to record |
| T20-A12 | change-control | `docs/plans/T20/project-wbs-baseline-registers.md` (change-control section) | to record | to record |
| T20-A13 | user-stories | `docs/plans/T20/bdd-pack.md` | to record | to record |
| T20-A14 | acceptance-criteria | `docs/plans/T20/bdd-pack.md` | to record | to record |
| T20-A15 | definition-of-ready | `docs/plans/T20/bdd-pack.md` | to record | to record |
| T20-A16 | definition-of-done | `docs/plans/T20/bdd-pack.md` | to record | to record |
| T20-A17 | closure-review (declared closure output) | `docs/plans/T20/closure-review.md` (this document); live `meta.closure_outputs` entry to record | to record | to record |

Supporting pack documents (`msp-profile.md`, `safe-epic.md`) satisfy no expected-output category; the
register's determination on whether `benefit-profile` or `epic` joins the live output set is
**to record**.

## Benefit status

Benefit status is **unmeasured**. T20's U7 adds `benefits.accountable_seat`, a read that resolves a
benefit to the seat accountable for it through the RACI `A` or the change chain's `approve` class.
That read is a resolution, not a measurement: it creates no baseline, target, transition or
realization claim.

- The benefit profile the pack registers (`B7`/`R20` facts per the artefact register) stays
  **unmeasured** at this draft, and every other profile whose accountable seat the read resolves
  does too.
- No value, target, measurement date, benefit owner or realization percentage is invented here; a
  profile leaves "unmeasured" only through the benefits-manager's recorded baseline and, later, a
  realization claim accepted by the SRO/BCM.
- Closing T20 asserts that the accountable-seat resolution exists and is evidenced; it does not
  assert that any benefit was realized.

## Acceptance summary — plan §9 gates per unit

Unit build order per plan §8, gate per plan §9; U7's gate is §8's acceptance because §9 names no
separate U7 row. The plan's §8 unit-state text is superseded by the measured record in
`evidence.md`. Every result is **to record**.

| Unit | Delivery state (measured) | Gate to evidence (plan §9) | Result |
|---|---|---|---|
| T20 gate | project-level, §1 | the §1 gate sentence above, proved end to end | to record |
| U1 | delivered #1130 | migration applied forward-only on real Postgres; the scope-violation, cycle and vacant-seat refusals | to record |
| U2 | delivered #1136 | the refusal proved through HTTP, not a unit call; a position grant cannot exceed the meta-role | to record |
| U3 | delivered #1141 | the three refusals as three separate scenarios (`accountable_exists`, `responsible_required`, `dual_control_same_holder`) | to record |
| U4 | delivered, #1169 (PR #1294) | a note cannot move a card; a thread resolves into a card or an approval, never a decision; a consultation writes a `C` row or is refused | to record |
| U5 | delivered, #1182 (PR #1323) | the three `apps/web` destinations and the walk's Organisation routes proved with Playwright: empty, error, happy and one refusal each | to record |
| U6 | delivered, #1183 (PR #1353) | T12's re-run with the chart, naming the accountable seat per benefit, recorded in the tranche review; `seed/programme.json` unchanged by T20's own actions | recorded — tranche-review copy `docs/evidence/t20/tranche-review/tranche-review-copy.md`, receipt `t12-rerun-receipt.json` (live `tranche-review` document `01a29783-8ccc-722c-acdf-0780c3a02efe`, published 2026-12-21T07:33:40Z; T12 re-run `architecture_and_benefits_acceptance` + `architecture_and_benefits_acceptance_one_human` both passed in CI run `50740124212` at `ae6c9ae6f5`; live half not exercised — owner ruling 2026-11-24; B7 remains unmeasured) |
| U7 | delivered, #1194 (PR #1309) | sole-holder two-seat case; `benefits.accountable_seat` via RACI `A` or change-chain `approve`; vacant seat `409 position_vacant`, none `409 no_authority_in_chain` | to record |

The evidence output (T20-A1) is authored as `docs/plans/T20/evidence.md`, but its measured results
are **to record**: no executed suite, Playwright run or live-Postgres read-back has been captured,
and `docs/evidence/t20/` does not exist. Until those results are recorded, the per-unit results
above cannot be filled, and closure is not assessable.

## Residual risks (plan §10)

| Risk | Mitigation carried by the design | Residual status |
|---|---|---|
| A second role store grows beside `membership`/`tenant_role_scope` | the resolver reads position → meta-role → compiled scope, and no action takes a position id where it takes a role | to record |
| The four charts drift because one is built as a stored structure | `positions.chart` is the only chart read; the views are not tables (plan §4) | to record |
| Messaging becomes a chat | a note carries no assignment; a thread resolves into a card or an approval; a note to a vacant seat is refused | to record |
| The seed row and §12 disagree | both are written in the registering unit and the seed test validates `seed/programme.json` | to record |
| A delegation is forgotten into permanence | `ends_at` is mandatory and the resolver ignores a lapsed row | to record |

## Recommendation

**To record.** This draft recommends nothing. The closing session records the recommendation only
when each condition below is evidenced, and records which one it relied on:

1. every row in §Outputs carries a published live artefact id;
2. the Phase-G compliance review (T20-A8) is recorded against the live delivery contract with its
   verdict and named follow-ups;
3. every unit gate in §Acceptance summary has a result from recorded evidence (T20-A1);
4. the project row is advanced through the programme's own update path, not edited by hand from
   this pack.

## Sign-off

Roles only. The preparer (programme-manager) prepares this review and does not approve it; the seat
that authored the pack does not decide the closure. The owner, the SRO and the named reviewers sign
in the live record; no signature is recorded in this document.

| Role | Decision | Date | Live reference |
|---|---|---|---|
| Owner (sponsoring group) | to record | to record | to record |
| SRO | to record | to record | to record |
| Reviewer — Architecture Board | to record | to record | to record |
| Quality-manager — closure evidence (#302) | to record | to record | to record |
