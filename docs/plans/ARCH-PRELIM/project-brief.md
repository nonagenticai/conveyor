---
document: ARCH-PRELIM/project-brief
version: 1
status: draft
project: ARCH-PRELIM
category: project-brief
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
artifact_kind: project-brief
phase: Preliminary
plateau: psa
---

# ARCH-PRELIM — Preliminary foundations, governance and harness: project brief

## Outcome

The architecture capability's Preliminary foundations are complete and evidenced: a chartered
Design Board and published governance procedures, an enforced contract chain and waiver/PDCA
cycle, a hardened maturity/skills surface, published RCDA procedures with an architecture runway
backlog, harness skills and runtime agent wiring, mandatory artefact metadata enforcement, and
closed ADM phase coverage gaps.

## Business problem

The live project row (`development_projects` `01a29281-ea0a-765f-8ef6-2b5f0d015b7e`, read
2026-12-28 via `projects.get`) records the problem statement: the Preliminary-phase foundations
and their follow-ups (#3152–#3157) are scattered across one-off architecture work and are not
tracked as one area of work in the programme record. The project delivers the Enterprise
architecture design (ADM) capability C-02 under requirement RQ-02, at ADM phase `preliminary`
and plateau `psa`.

## Boundary

**In:** capability-level delivery of C-02; the mandatory artefacts `principles_catalog`,
`principle_derivation` and `principle_realization` (draft contract
`01a2b65a-bcfe-75d6-95a9-64e409ee9872` body; A3 plan entry); the 18 declared outputs listed in
`docs/plans/ARCH-PRELIM/artifact-register.md`; the live WBS work packages P1.M1.1–P1.M1.4 and
P1.M2.1–P1.M2.2.

**Out, deliberately:** the project owns no application-service, component, interface or data
subject (`boundary` in the draft contract body, `01a2b65a-bcfe-75d6-95a9-64e409ee9872`).

## Governance

- Live row: `01a29281-ea0a-765f-8ef6-2b5f0d015b7e`, key `ARCH-PRELIM`, status `active`, version 4,
  tranche 0, track `architecture`, `measured_status: proposed` (`projects.get`, 2026-12-28).
- Programme `01a1d039-0d24-7d16-ae52-4841e96ccfac`; portfolio `01a2377d-6a8b-7035-a6e1-2ffd1524c337`;
  owner `01a1cf1e-09dd-7580-99cc-de395f3e86cc`; repo `https://github.com/nonagenticai/conveyor`.
- Plan of record: `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md` (`meta.plan`); A3 plan
  entry `docs/plans/architecture/a3-remediation-plan.json` (disposition `re-baselined`, tranche
  17 → 0, `meta.tranche: 0`).
- Owner decision OD-27 (2026-12-27): confirm the five ARCH-* projects in tranche 0
  (`docs/plans/architecture/owner-decisions-2026-12-27.md`).
- Separation of duties: the builder does not certify its own gate; no approval is claimed here.

## Benefit and reason

The reason is structural: the Preliminary foundations are the prerequisites the rest of the ADM
phase gates read — typed model-backed artefacts, the phase gate over mandatory approved
artefacts, staleness detection, and the governance baseline (Design Board charter, PR-ARCH
procedures, waiver calendar). `benefits` is empty in the A3 plan project entry and in the
contract bodies.

## Constraints and assumptions

- Migrations are forward-only on Postgres 19; API routes are unversioned.
- The plan's mandatory artefact set for preliminary / psa is the taxonomy's three rows named
  above (A3 plan; draft contract `01a2b65a-bcfe-75d6-95a9-64e409ee9872` body).
- The live project row carries `meta.tranche: 0`; `measured_status` stays `proposed` until the A4
  acceptance is recorded (`docs/plans/architecture/a4-owner-decision-request-2026-12-26.md`
  front-matter: acceptance unsigned).
- No approved baseline is recorded (`pm.get.baselines: []`; `baselines.list`: `items: []`) and no
  architecture compliance review is recorded (`architecture.reviews_list`: `items: []`).

## Acceptance

Manifest `acceptance/programme/ARCH-PRELIM.toml` (`evidence_class = "behavioural"`): four
scenarios ARCHPRELIM.1–4 and twelve gate checks (`ARCH-PRELIM-project`, `-baseline`, `-contract`,
`-review`, `-waivers`, `-pi-cadence`, `-wsjf`, `-demo-credits`, `-product`, `-artefact-standard`,
`-rework`, `-scope-coverage`). The receipt `docs/evidence/rework/ARCH-PRELIM/scenario-runs.json`
records all four scenarios passed (exit 0) at snapshot
`0233ef455da561b144e34d4ec137709d4d5d0cf8`, `source_sha`
`843619a91a910b3b93a50eab876e2c3a9826dd12`.

## Risks

| Risk | Posture |
|---|---|
| No approved scope baseline | `baselines.list` and `pm.get.baselines` are empty; the `-baseline` check is unmet |
| No Phase-G compliance review recorded | `architecture.reviews_list` is empty; the `-review` check is unmet |
| WBS not accepted | all 17 live WBS nodes are `open`, WSJF inputs 0.0 |
| Draft SoAW unapproved | `01a2b65a-bcfe-75d6-95a9-64e409ee9872` is `draft`, version 1 |
| Governance charter live-pending | `docs/plans/architecture/preliminary/design-board-charter.md` is `prepared` (live-pending) |

## Not claimed and gaps

No baseline, review, charter asset, closure gate or acceptance of any work package is claimed.
The 18 declared outputs are carried by this pack as drafts; live ids are cited only where the
live record returned them. Open work-package anchors: #3871, #3872.

## Links

- Pack: `docs/plans/ARCH-PRELIM/`
- A3 plan: `docs/plans/architecture/a3-remediation-plan.json`
- Governance baseline: `docs/plans/architecture/preliminary/governance-baseline.md`
- Acceptance: `acceptance/programme/ARCH-PRELIM.toml`
- Evidence receipt: `docs/evidence/rework/ARCH-PRELIM/scenario-runs.json`
