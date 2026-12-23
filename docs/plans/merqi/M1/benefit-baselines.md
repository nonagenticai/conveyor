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

Measured 2026-12-22 against the old-practice data that remains readable (full queries, rows and
methods in `docs/evidence/architecture-buildout/pt1-benefit-baselines/measurements-2026-12-22.json`);
four baselines now carry a measured value and BL-02 stays `unmeasured`. An unmeasured candidate is
never zero.

| ID | Candidate | Value | Method | Window | Source |
|---|---|---|---|---|---|
| BL-01 | Lead response time | measured 3.53 s median (n=4; all available sessions median 3.79 s, n=13) | time from inbound lead to first recorded outreach | 30 consecutive days ending 2026-11-04 (old merqi services archived) | `chat_bridge_merqi` old chat backend (read-only DB on strato master); Twenty CRM backup cross-check |
| BL-02 | Campaign-to-lead conversion | unmeasured | qualified leads per campaign divided by spend | one campaign cycle (programme-brief §2) | `rmt_marketing` DB absent from strato master and the 2026-12-01 pre-19 dump; listmonk has 4 campaigns, 5 subscribers, 0 views/clicks, no spend |
| BL-03 | Manual touches per closed deal | measured 8 touches (n=1 non-demo closed deal) | recorded manual interventions per closed deal | 30 days of the old practice, October 2026 (deal 2026-10-06..2026-10-07) | Twenty CRM backup (`twenty-pvc-2026-11-18.tgz`): Proefzorg deal 5 notes + 3 tasks; Merqi demo deal 7 flagged separately |
| BL-04 | Cost per produced asset | measured 0.003223 USD per published output (tool cost excluded; 0.003278 incl. tool cost) | sum of `run_usage.cost_usd` per produced deliverable; conveyor cross-check `inference_usage.report` + `billing.rollup` | committed snapshot 2026-12-21 (calendar-month cross-check) | conveyor snapshot (`measure.json` 7.115312 USD / `artefacts.json` 2208 published outputs); w2v `run_usage` DB absent |
| BL-05 | Incident rate on marketing/sales flows | measured 5.5 failed runs/week (mean; 22/41 runs failed, rate 0.5366) | failed runs and silent-failure reports per week | 4 consecutive weeks 2026-11-16..2026-12-14 | conveyor snapshot (`work.json` 540 runs, `ops.json` 7 incidents); w2v `runs` DB absent |

BL-02 remains `unmeasured`: the old marketing database does not exist on the strato master (33
databases, 2026-12-22) or in the pre-19 upgrade dump (2026-12-01), and the readable listmonk store
has no spend or qualified-lead linkage. **Owner disposition (owner answer 2026-12-22 via session
question):** the measured baselines BL-01, BL-03, BL-04 and BL-05 are accepted; BL-02 is accepted
as `unmeasured` (target unset). Targets recorded alongside the accepted baselines: BL-01 ≤ 1.8 s
median lead response; BL-03 ≤ 4 manual touches per closed deal; BL-04 ≤ USD 0.0016 per produced
asset; BL-05 ≤ 2.75 failed runs per week. The disposition and targets are recorded in the evidence
pack (`docs/evidence/architecture-buildout/pt1-benefit-baselines/`), with no approval row and no
live `benefits.*` row written; live benefit recording remains live-pending.

## 2. Measured inventory facts (supporting, not benefit measures)

These are measured facts about the surface, not benefit values; they are what M2 designs from and
must not be read as a baseline of performance.

| Fact | Value | Source |
|---|---|---|
| actions in the compiled registry | 856 at the issue baseline; 1382 at 2026-12-23 (221 families; 1327 at 2026-12-22) | `docs/design/data/actions.json` version 1 |
| actions in the six content/production families | 90 (produce 22, media 29, analyse 18, decks 4, youtube 15, webscraper 2) | `docs/design/data/actions.json` |
| blueprints committed | 16 | `crates/produce/src/manifest.rs:BLUEPRINT_JSON` |
| blueprint phases | 143, binding 38 distinct actions | `crates/produce/blueprints/*.json` |
| six-family actions applied by a blueprint phase | 36 | the sixteen blueprint documents |
| six-family actions registered only | 54 | the sixteen blueprint documents |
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
  (`crates/actions/src/integrations/external.rs:2477`). The w2v table is
  `w2v-orchestrator:src/database/models.py:1415`; the writer is
  `w2v-orchestrator:src/services/llm/metering.py`.
- **Incident rate** — count `runs.status = 'failed'` and `failure_class` rows per week
  (`w2v-orchestrator:src/database/models.py:1025`), plus silent-failure reports from the ops
  surfaces; four consecutive weeks.
- **Lead response, conversion, manual touches** — measured 2026-12-22 from the readable
  old-practice stores: `chat_bridge_merqi` and the restored Twenty CRM backup (BL-01, BL-03), while
  BL-02 stays unmeasured; the original protocol named the later M1 units to measure these rows
  against the sales/marketing/CRM stores. The old sales/marketing databases are no longer present
  on master (see the evidence pack).
- Every window above is a measurement window, not a claim about the programme's benefit; the
  target is fixed after M1 (`M0/programme-brief.md` §2).
