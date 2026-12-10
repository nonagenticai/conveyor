---
document: merqi/M1-benefit-baselines
version: 1
status: draft
project: M1
category: benefit-profile
owner: benefits-manager
reviewer: SRO
review_date: 2027-01-15
---

# M1 — benefit baselines

The candidate measures in `M0/programme-brief.md` §2, measured while the old practice still runs.
An unmeasured candidate is written **`unmeasured`**, never zero, and no benefit profile exists
until a baseline is measured.

## 1. Candidate baselines (5 rows)

| ID | Candidate | Value | Method | Window | Source |
|---|---|---|---|---|---|
| BL-01 | Lead response time | unmeasured | time from inbound lead to first recorded outreach | 30 consecutive days of the old practice before the M2 design freeze | sales application store — unverified in this unit (a later M1 unit) |
| BL-02 | Campaign-to-lead conversion | unmeasured | qualified leads per campaign divided by spend | one campaign cycle (programme-brief §2) | marketing application store — unverified in this unit (a later M1 unit) |
| BL-03 | Manual touches per closed deal | unmeasured | recorded manual interventions per closed deal | 30 consecutive days of the old practice | sales/CRM stores — unverified in this unit (later M1 units) |
| BL-04 | Cost per produced asset | unmeasured | sum of `run_usage.cost_usd` per produced deliverable; conveyor cross-check `inference_usage.report` + `billing.rollup` | one calendar month of production runs | `w2v-orchestrator:src/database/models.py:1415` (`run_usage`) and `src/services/llm/metering.py`; conveyor `crates/actions/src/inference/usage.rs:15`, `crates/actions/src/integrations/external.rs:276` |
| BL-05 | Incident rate on marketing/sales flows | unmeasured | failed runs and silent-failure reports per week | 4 consecutive weeks of the old practice | `w2v-orchestrator:src/database/models.py:1025` (`runs.status`, `failure_class`); conveyor `runs.*` and `ops.*` incident surfaces |

All five candidates are `unmeasured` in this unit: the runtime sources are named and structured,
but no log, row or metered record was read. The lead-response, conversion and manual-touch candidates depend on the later M1 units named in
`M0/briefs/M1-as-is-analysis.md` §First unit.

## 2. Measured inventory facts (supporting, not benefit measures)

These are measured facts about the surface, not benefit values; they are what M2 designs from and
must not be read as a baseline of performance.

| Fact | Value | Source |
|---|---|---|
| actions in the compiled registry | 856 | `docs/design/data/actions.json` version 1 |
| actions in the six content/production families | 50 (produce 9, media 19, analyse 9, decks 1, youtube 10, webscraper 2) | `docs/design/data/actions.json` |
| blueprints committed | 16 | `crates/produce/src/manifest.rs:BLUEPRINT_JSON` |
| blueprint phases | 70, binding 27 distinct actions | `crates/produce/blueprints/*.json` |
| six-family actions applied by a blueprint phase | 26 | the sixteen blueprint documents |
| six-family actions registered only | 24 | the sixteen blueprint documents |
| unresolved blueprint phases | 0 (`unresolved.json` is `[]`) | `crates/produce/blueprints/unresolved.json`; `crates/produce/tests/manifest.rs:124` |
| w2v orchestrator project types | 16 | `w2v-orchestrator:src/services/blueprints/registry.py` |
| w2v stage directories / `.py` files in the 16 blueprint dirs | 18 / 141 | `w2v-orchestrator:src/services/stages/` |
| shared primitive files (9 names) | 46 | `w2v-orchestrator:src/services/stages/*/` |
| w2v StageSpec definitions | 140 | `w2v-orchestrator:src/services/blueprints/*.py` |
| w2v authoring presets / prompt templates | 5 / 21 | `w2v-orchestrator:src/services/planning/presets.py`; `w2v-orchestrator:templates/` |
| recommended drops awaiting signature | 9 | `docs/plans/merqi/M1/drop-register.md` |

## 3. Re-measurement protocol

- **Cost per produced asset** — sum `run_usage.cost_usd` per produced deliverable over one
  calendar month of production runs; cross-check the conveyor side from `inference_usage.report`
  (`crates/actions/src/inference/usage.rs:15`) and `billing.rollup`
  (`crates/actions/src/integrations/external.rs:276`). The w2v table is
  `w2v-orchestrator:src/database/models.py:1415`; the writer is
  `w2v-orchestrator:src/services/llm/metering.py`.
- **Incident rate** — count `runs.status = 'failed'` and `failure_class` rows per week
  (`w2v-orchestrator:src/database/models.py:1025`), plus silent-failure reports from the ops
  surfaces; four consecutive weeks.
- **Lead response, conversion, manual touches** — measured by the later M1 units against the
  sales/marketing/CRM stores; no value is derivable from the content/production surface.
- Every window above is a measurement window, not a claim about the programme's benefit; the
  target is fixed after M1 (`M0/programme-brief.md` §2).
