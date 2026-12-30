---
document: architecture/owner-decisions-2026-12-30
version: 1
status: current
owner: programme-owner (decided 2026-12-30)
prepared_by: delivery session issue #4597
review_date: 2027-01-15
category: programme-governance
programme: conveyor buildout
related_project: PLATFORM
rationale: the owner's ruling of 2026-12-30 that PLATFORM is a standing project, recorded in-tree with the rule the tranche exit gate applies, the classification of its seven packages and the owner's answer that all seven must be accepted.
---

# Owner decisions — 2026-12-30

This record complements `docs/plans/architecture/owner-decisions-2026-12-29.md`, which is unchanged.
Both owner answers below reached the delivery session through the coordinating session. No `owner`, `approved_by` or `SRO` row is
written by this record, and it accepts no work package.

## 1. The ruling

| Decision | Owner answer (2026-12-30) |
|---|---|
| `PLATFORM-STANDING` | `PLATFORM` is a standing project: it stays ongoing and does not close with tranche 0. The tranche 0 exit requires its delivered packages to be accepted instead of the project being closed. |
| `PLATFORM-PACKAGES` | For `PLATFORM`, all seven packages must be accepted before tranche 0 can end. |

**Delivery policy, not part of the ruling.** The owner ruled on `PLATFORM` only. This change adds its
own rule for any other project: a dated owner decision, a row in
`docs/plans/architecture/standing-projects.json` and a change to the test that pins the list.

## 2. How the exit gate applies it

`scripts/standing_projects.py` judges the project, called by `scripts/tranche_exit_gate.py`.

- **Which project:** exactly one live row must carry the declared key and project id, in the declared
  tranche. A missing, renamed, duplicated or moved row refuses the exit.
- **Packages judged:** the live `work_package` rows, the packages in every approved, frozen scope
  baseline, and the packages in `docs/plans/architecture/a3-remediation-plan.json`. A baseline or plan
  package with no live row, an approved scope baseline with no packages, or a package id on two live
  rows refuses the exit.
- **Known limit of that check:** a package in an approved scope baseline that an approved change later
  removes from the live record refuses the exit from then on. Given that change, `wbs.delete` refuses
  only a node with children, and an approved baseline cannot be edited, so the baseline keeps naming a package with no
  live row. This fails closed and blocks nothing today: all four baseline packages have live rows. If
  it happens, the rule needs a reviewed change; the check is not to be loosened in passing.
- **Delivered:** every one of those packages, unless `ongoing_packages` in the declaration lists it.
- **Accepted:** the live row says `accepted` and passes the ordinary acceptance rule of gate G3, which
  needs evidence paths in the tree, a succeeded run for each scenario and a verified definition of done.
  Package evidence that is a directory is refused. The status in the plan file does not count.
- **Refusals:** no delivered package; a package neither accepted nor listed as ongoing; a listed
  package that is unknown or no longer open; an open P0; a missing risk, issue, assumption or
  dependency register row; an unmeasured benefit; a receipt that is not green and fresh.

## 3. The seven packages of PLATFORM

Measured on `design-pack-data@0572b41fd0`. All seven are `open` in the live record.

| Live row | Package | Source |
|---|---|---|
| `01a1fdd8-cdf3-7108-aac5-0cec790e988d` | CI and runners available | scope baseline |
| `01a1fdd8-ce5c-70c8-87be-2dd12bf61cb0` | Registry and ingress available | scope baseline |
| `01a1fdd8-cedd-74c2-bad5-a22aa9918c87` | Postgres primary, backups and restore | scope baseline |
| `01a1fdd8-cf24-737d-a364-b0bdc88eac00` | Shared workflows and archetypes | scope baseline |
| `01a2c1ac-273a-743d-a31d-c204ab939466` | PLATFORM — architecture contract and scope baseline | A3 plan `fb082af4` |
| `01a2c1ac-10e8-726c-874d-21c3597cdf63` | PLATFORM — One service = one database = one database user (CON-07) | A3 plan `b8e14535` |
| `01a2c1ac-3cef-70dd-beac-8a5bebc6c836` | PLATFORM — No local Rust compilation (CON-08) | A3 plan `0433984e` |

## 4. The owner's answer — all seven

The plan and the baseline do not say which packages are delivered once and which are service work. On
2026-12-30 the owner was asked which `PLATFORM` packages must be accepted for tranche 0 and answered
"All seven (Recommended)". The declaration therefore lists no package as ongoing. The table shows the
readings this session had set out; the answer matches `A`.

| Option | Delivered (must be accepted) | Listed as ongoing |
|---|---|---|
| `A` (in force) | all seven | none |
| `B` | the three A3 plan packages | the four scope baseline packages, whose titles describe a service being available |
| `C` | the four scope baseline packages and the architecture contract | CON-07 and CON-08, which are standing rules rather than one-time deliveries |

An earlier record agrees with treating the baseline packages as delivered: the change row `01a22cab-e896-7ed1-8801-e5077d59b04f` of
2026-11-30 calls the four scope baseline packages "delivered estate work". They were accepted then and
are open again in the live record.

## 5. Not changed by this record

- **The engine.** `apps/server/src/tranche_driver.rs` opens the tranche review request only when every
  member is `closed` or `archived`, so it will not open one for tranche 0 while `PLATFORM` is active.
- **The reach of this rule** (inferred from reading the code, not tested). The driver is not the only
  way to a review: `approvals.request` can open the `tranches.review` gate directly, and neither
  `tranches.review` nor `review_tranche_tx` checks the status of the member projects or this rule. The
  rule therefore binds only where `scripts/programme-record.py` runs the exit gate before the write.
- **Other projects.** The exit script has never required a project to be closed. An open project that is
  not declared here still passes it with a green, fresh receipt.
- **The exit criteria text.** The live tranche row and the plan say "every project in this tranche is
  FULLY DONE on the nine-gate standard". Changing that wording is a governed act for the owner.
- **Gate G6.** The nine-gate evaluator still composes the full closure check for `PLATFORM`.
