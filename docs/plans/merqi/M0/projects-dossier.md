---
document: merqi/M0-projects-dossier
version: 1
status: draft
project: M0
category: projects-dossier
owner: programme-manager
reviewer: SRO
review_date: 2027-01-15
---

# Projects dossier — merqi consolidation increment

## 1. The projects

| Key | Project | Tranche | Depends on | Output | Registers when |
|---|---|---|---|---|---|
| M0 | Programme registration & definition | 14 | — | This pack; M0 seed row; tranche plan 14–16 | now (issue #1513) |
| M1 | As-is capability audit | 14 | M0 | Evidenced capability inventory + disposition register (keep/refactor/drop/reuse) for the sales, marketing and growth applications, the CRM and the w2v stack; measured baselines | its first unit is opened |
| M2 | Target architecture & dependency decisions | 14 | M0, M1 | `architecture_contract`, blueprint delta realised as typed ArchiMate/UML/BPMN artefacts, Gemba Marketing/Sales destination map, dependency decisions (CRM, growth/ACS, media, licensing) | its first unit is opened |
| M3 | Sales capability in conveyor (Rust) | 15 | M2, M5 | The agentic sales pipeline as conveyor actions, procedures and documents | its first unit is opened |
| M4 | Marketing capability in conveyor (Rust) | 15 | M2, M5 | The pull-based marketing engine on analysis, scraping, inference and runs | its first unit is opened |
| M5 | W2V production toolset completion | 15 | M2 | `produce.still`, `produce.render`, `produce.qc` over the existing blueprint manifest; remaining w2v services retired at parity | its first unit is opened |
| M6 | Growth refactor & Twenty dependency | 15 | M1, M2 | Growth refactored in place to the programme standard; the CRM decision executed (fork depth, SSO, provisioning, integration API) | its first unit is opened |
| M7 | Cutover & decommission | 16 | M3, M4, M5, M6 | The old applications and remaining w2v services retired; data migrated; live probes; drop register signed | its first unit is opened |

**Registration staging.** Only M0 is a seed row today, with issue #1513. The design-pack gate
(`docs/design/scripts/check-coverage.cjs`) refuses a non-built project with no open unit, so each
candidate registers when its first unit exists — never with a placeholder issue.

## 2. Outputs per project

Each project produces the standard delivery set in `seed/output-standard.json` for the
`merqi-proposed`/`merqi-built` classes: project brief, inception analysis, architecture design and
artefacts, statement of architecture work, delivery contract, compliance review, WBS, baseline,
registers, change control, user stories, acceptance criteria, DoR and DoD — with evidence and a
closure review. The M0 class (`merqi-definition`) carries the definition set described in the
plan of record.

## 3. Resource requirements

Unmeasured. The known shape: Rust delivery in the conveyor workspace (M3–M5), one TypeScript
application refactor (M6), analysis and architecture sessions (M1–M2), and release/operations time
(M7). M1 measures the surface counts; M2 estimates the delivery; the tranche-14 review re-baselines
the dossier.

## 4. Interdependencies

- M1 feeds M2's current-state analysis and the benefit baselines.
- M2's decisions gate M3–M6: no delivery project starts without a live architecture contract.
- M5's production actions gate the marketing/sales flows that publish assets (M3/M4).
- M6's CRM decision shapes the lead/handover data model in M2's contract.
- M7 waits for every delivery project to close and for the drop register to be signed.

## 5. Risks affecting delivery

| Risk | Affects | Response |
|---|---|---|
| Old surfaces are duplicated or broken | M1, M3, M4 | disposition register with signed drops; no parity claim |
| CRM coupling is deeper than expected | M2, M6 | analysis question first; fork-depth pricing before commitment |
| Production gap is underestimated | M5, M4 | the blueprint manifest already exists; the gap is three actions plus QC |
| Licensing/metering inherited wrongly | M2–M4 | gates designed in the contract, not copied from policy defaults |
| Tranche-14 review pauses the increment | all | the dossier is the evidence; the owner decides continue/pause/stop |
