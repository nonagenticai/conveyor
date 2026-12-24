---
document_id: "01a2759c-dd9f-716d-8a84-82780e7638d7"
version: 1
title: "Benefits map — M0 Programme registration"
project: "M0"
unit: "M0"
category: "benefits-map"
published_at: "2026-12-14T17:48:18.655863+00:00"
---

# Benefits map — M0 Programme registration

## Benefit paths

**Determination: the live record carries no merqi benefit path.** `msp.json` `benefit_links` holds
12 links and `plan_bindings` holds nine bindings, all to the programme-definition benefits plan
(`B-LOOP`, `B1`–`B8`); none names `merqi`, `M0` or an M-project. `msp.json` `strategic_themes` is
empty, so there is no strategic-objective row for a path to terminate in.

M0 records candidate chains only (`programme-brief.md` §1–§2, `blueprint-delta.md` §1), unratified:

| Output | Capability | Operational outcome | Candidate benefit | Strategic objective |
|---|---|---|---|---|
| M4 marketing actions | target discovery, engagement, qualification | pull-based pipeline | campaign-to-lead conversion; lead response time | owner objective O1 |
| M3 sales actions | governed pipeline cards and documents | demo to contract without leaving the record | manual touches per closed deal | owner objective O2 |
| M5A/M5B/M5T content actions | creation and QC as conveyor actions | assets produced and checked in one record | cost per produced asset | owner objective O3 |
| M6 native cards and governance gap | CRM facts as typed cards | one system of record | incident rate on marketing/sales flows | owner objective O5 |

The objectives O1–O6 are in `M0/mandate.md` §3; they are mandate objectives, not MSP strategic-theme
rows. A benefit path becomes real only when M1 supplies a baseline and `benefits-manager` creates
the profile.

## Dependencies

Project dependencies are recorded in the dossier and in the M2 row. The typed chain is:
M1 → M2 → {M3, M4, M5A, M5B, M5C, M6}; M5T → M5V; {M5A, M5B, M5C} → M7; M0 → every project.
M5T is the one exception to the D6 design gate: D10 (2026-12-06) authorises its definition/SAFe unit
now (`M0/projects-dossier.md` §4).

**Determination: no benefit-to-benefit dependency is recorded.** `msp.json` `benefit_dependencies`
holds four edges and none involves merqi; the increment's benefits are candidate measures that
depend on project outputs, not on one another.

## Benefits at risk

Because no profile exists, the at-risk register is the risk register of the programme brief §4 and
the dossier §5. The benefits each threatens:

| Risk | Benefit at risk | Early warning |
|---|---|---|
| Current applications' behaviour is untrustworthy | every flow measure — a ported baseline may measure a broken behaviour | M1 `@verify=M1.2` dispositions and signed drops |
| Old applications stay in service and drift | attribution of any flow improvement | D4 input-only posture; measure the conveyor flow on its own |
| Autonomy-governance coverage is assumed | incident-rate benefit | `M0/autonomy-governance-coverage.md` covered/partial/absent |
| Content toolset gap (`produce.still`, `produce.qc`) | cost-per-asset benefit | M5A/M5B acceptance |
| Video/render is assumed in scope | campaign delivery benefit | D10 external provider; `produce.render` deferred to M5V (#1749, CR-M5T-004) |
| Autonomous spend runs away | cost-per-asset benefit | D9 per-programme budget; server refuses or routes to a person |
| Tranche-14 review pauses the increment | all benefits | the dossier is the evidence; the owner decides continue/pause/stop |

The first checking point is the tranche-14 review, whose record is currently `review: null` with the
flag `review_missing` (`msp.json` `tranche_reconciliation`, number 14).
