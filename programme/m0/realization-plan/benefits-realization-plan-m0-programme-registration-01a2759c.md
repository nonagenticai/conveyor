---
document_id: "01a2759c-fd06-726e-b3e8-40712c5bfbd7"
version: 1
title: "Benefits realization plan — M0 Programme registration"
project: "M0"
unit: "M0"
category: "realization-plan"
published_at: "2026-12-14T17:48:29.387891+00:00"
---

# Benefits realization plan — M0 Programme registration

## Transition

**Determination: no benefit transition exists for the increment.** The live `msp.json`
`benefit_transitions` collection holds nine rows and none names `merqi`, `M0` or a merqi benefit;
there is no profile to transition. This is by design: P0 §6 refuses a realization plan without a
measured baseline, and M1 measures the baselines while the old practice still runs
(`M0-programme-registration.md` §6).

What can be stated is the shape of the intended transition and what it is **not**:

- The old sales, marketing, growth and Twenty applications are **not** cut over, migrated or
  decommissioned (D4). Their capabilities move into conveyor as a rebuild, not a migration, so there
  is no readiness check or handover at cutover for those four.
- The only retirement transition in the increment is M7: the remaining v1 w2v services retired with
  parity evidence, after M5A/M5B/M5C. Video/render retirement is deferred until the capability exists
  (D10). M7 has no readiness evidence yet because the projects that supply parity have not run.
- The capability's own go-live is gated by the owner's implementation decision (D6) and, for M5T,
  by D10; no go-live date is recorded.

## Embedding

The embedding plan is organisational rather than procedural at M0:

- Marketing and Sales remain role presets in the Gemba Walk; campaign, lead and pipeline work rides
  the existing Portfolio & plan destinations (`/portfolio`, `/programme`, `/plan`, `/validation`,
  `/execution`, `/boards`, `/card/:card_id`), and no new walk rooms are built (D5;
  `blueprint-delta.md` §2).
- `apps/web` (Leptos) is the operator UI and accessible product path; every new capability must be
  reachable there (`blueprint-delta.md` §2).
- Tenant operators must find the work auditable and licensed; the gates and runbooks are M2's and
  the delivery projects' outputs, and the live probes follow (`M0/stakeholders.md`).

**Determination: no embedding activity, owner or date is recorded**, because no capability has
shipped. The tranche-15 projects produce the operating practice.

## Post-closure measurement

**Determination: no post-closure measurement owner or cadence is recorded.** The governance role
table assigns benefit realization to the BCM (`M0/governance.md` §1), but no BCM is appointed and no
merqi benefit row carries a `benefit_owner_job_id`. The intended measurement is the M1 baseline
versus a post-transition reading, reported at a tranche review (`M0/mandate.md` §5), with the
candidate measures in `M0/programme-brief.md` §2. The measurement method for the post-transition
reading does not yet exist and is a named gap, not an assumed instrument.

## Ownership

| Artefact | Owner | State |
|---|---|---|
| Benefit profile(s) | BCM, prepared by `benefits-manager` | not created; blocked on M1 baselines and a BCM appointment |
| Realization acceptance | SRO | not exercised; tranche-14 review has not occurred |
| Baselines | M1 (business analyst) | planned; `analysis-plan.md` `@verify=M1.4` |
| Post-closure measurement | unassigned | determination: not recorded |
| Capability operation | tenant operators and operations | downstream of tranche 15; no handover date |

The record therefore supports one honest conclusion: the realization plan is **pre-baseline**. Its
content is the baseline step and the prohibition on claiming an unmeasured benefit; everything after
the baseline is deferred to the project that will produce it.
