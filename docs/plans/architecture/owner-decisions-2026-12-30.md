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
rationale: the owner's ruling of 2026-12-30 that PLATFORM is a standing project, recorded in-tree with the rule the tranche exit gate applies, the classification of its seven packages and the choices still open.
---

# Owner decisions — 2026-12-30

This record complements `docs/plans/architecture/owner-decisions-2026-12-29.md`, which is unchanged.
The ruling reached the delivery session through the coordinating session; the owner confirms the
wording by reviewing the pull request that adds this file. No `owner`, `approved_by` or `SRO` row is
written by this record, and it accepts no work package.

## 1. The ruling

| Decision | Owner answer (2026-12-30) |
|---|---|
| `PLATFORM-STANDING` | `PLATFORM` is a standing project: it stays ongoing and does not close with tranche 0. The tranche 0 exit requires its delivered packages to be accepted instead of the project being closed. |

The ruling covers `PLATFORM` only. Adding a project needs its own dated owner decision, a row in
`docs/plans/architecture/standing-projects.json` and a change to the test that pins the list.

## 2. How the exit gate applies it

`scripts/standing_projects.py` judges the project, called by `scripts/tranche_exit_gate.py`.

- **Packages judged:** the live `work_package` rows, the packages in the newest approved scope
  baseline, and the packages in `docs/plans/architecture/a3-remediation-plan.json`. A baseline or plan
  package with no live row refuses the exit.
- **Delivered:** every one of those packages, unless `ongoing_packages` in the declaration lists it.
- **Accepted:** the live row says `accepted` and passes the ordinary acceptance rule of gate G3, which
  needs evidence paths in the tree, a succeeded run for each scenario and a verified definition of done.
  The status in the plan file does not count.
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

## 4. Open choice — which packages are ongoing service work

The plan and the baseline do not say which packages are delivered once and which are service work, so
the declaration lists none as ongoing. All seven must then be accepted, which is the strictest reading.

| Option | Delivered (must be accepted) | Listed as ongoing |
|---|---|---|
| `A` (in force) | all seven | none |
| `B` | the three A3 plan packages | the four scope baseline packages, whose titles describe a service being available |
| `C` | the four scope baseline packages and the architecture contract | CON-07 and CON-08, which are standing rules rather than one-time deliveries |

One earlier record supports `A` and `C`: the change row `01a22cab-e896-7ed1-8801-e5077d59b04f` of
2026-11-30 calls the four scope baseline packages "delivered estate work". They were accepted then and
are open again in the live record.

## 5. Not changed by this record

- **The engine.** `apps/server/src/tranche_driver.rs` opens the tranche review request only when every
  member is `closed` or `archived`, so it will not open one for tranche 0 while `PLATFORM` is active.
- **The exit criteria text.** The live tranche row and the plan say "every project in this tranche is
  FULLY DONE on the nine-gate standard". Changing that wording is a governed act for the owner.
- **Gate G6.** The nine-gate evaluator still composes the full closure check for `PLATFORM`.
