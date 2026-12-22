---
document: architecture-buildout/pt1-benefit-baselines
version: 1
status: prepared-live-pending
category: evidence-pack
owner: benefits-manager
reviewer: programme owner / SRO
review_date: 2027-01-15
---

# PT-1 benefit baselines — prepared decision and evidence pack (conveyor#3186)

**Status: prepared, live-pending.** This is the Phase 0 decision/evidence pack for
`PT-1` / `G-06`: the five unmeasured benefit baselines `BL-01…BL-05` from
`docs/plans/merqi/M1/benefit-baselines.md` §1 and §3.

- **No owner disposition or approval row is written.** Every unavailable baseline is marked
  `owner_disposition_required: true`, `owner_disposition_status: pending`; the programme owner /
  BCM must confirm the source is unavailable (or point to an accessible export).
- **No live benefit row is written.** No `benefits.*` write ran; all live recording and read-back
  is `live-pending`.
- **No value is invented or zero.** Every baseline is `unavailable`; no target is invented and no
  benefit-realisation claim is made.
- **No old-practice application was restored, started or modified.** Probes were read-only local
  and read-only cluster pod listing (`availability-probes.md`).

Machine-readable evidence: [`evidence.json`](evidence.json). Exact probe commands and results:
[`availability-probes.md`](availability-probes.md).

## 1. Baseline result

| ID | Candidate | Named source | Window | Result | Owner disposition |
|---|---|---|---|---|---|
| BL-01 | Lead response time | sales application store — unverified in this unit (a later M1 unit) | 30 consecutive days of the old practice before the M2 design freeze | `unavailable` — sales store has no readable rows locally; no M2 design-freeze date recorded | pending — owner sign-off required |
| BL-02 | Campaign-to-lead conversion | marketing application store — unverified in this unit (a later M1 unit) | one campaign cycle (programme-brief §2) | `unavailable` — marketing store has no readable rows locally; no campaign cycle or spend rows recorded | pending — owner sign-off required |
| BL-03 | Manual touches per closed deal | sales/CRM stores — unverified in this unit (later M1 units) | 30 consecutive days of the old practice | `unavailable` — sales and CRM stores have no readable rows locally; no closed-deal/intervention rows or window dates | pending — owner sign-off required |
| BL-04 | Cost per produced asset | `w2v-orchestrator:src/database/models.py:1415` (`run_usage`) and `src/services/llm/metering.py`; conveyor `crates/actions/src/inference/usage.rs:15`, `crates/actions/src/integrations/external.rs:276` | one calendar month of production runs | `unavailable` — w2v `run_usage` store has no readable rows locally; no production run is metered; conveyor snapshot has tenant-wide inference totals only (cross-check surface, not the baseline) | pending — owner sign-off required |
| BL-05 | Incident rate on marketing/sales flows | `w2v-orchestrator:src/database/models.py:1025` (`runs.status`, `failure_class`); conveyor `runs.*` and `ops.*` incident surfaces | 4 consecutive weeks of the old practice | `unavailable` — w2v `runs` store has no readable rows locally; conveyor snapshot has 540 workflow runs with `error_class` and 7 ops cards, none an old-practice marketing/sales flow over 4 weeks | pending — owner sign-off required |

All five rows are `unavailable`. No baseline was silently left unmeasured: each has a reason,
evidence rows/queries and an explicit owner-disposition requirement.

## 2. Per-baseline evidence and method

### BL-01 — Lead response time

- **Definition / method:** time from inbound lead to first recorded outreach
  (`docs/plans/merqi/M1/benefit-baselines.md:22`, `:64`).
- **Named source:** sales application store — unverified in this unit (a later M1 unit).
- **Window:** 30 consecutive days of the old practice before the M2 design freeze.
- **Value:** `unavailable` (never zero).
- **Reason:** the sales store (`rmt_sales` on `sales-postgres:5432`, declared only at
  `~/Movies/nonagenticai/sales_app/.env.example:11-15`) has no data files in the checkout, no
  running local container and no cluster pod; no log/row is readable locally. `grep -rn -i
  'design freeze' docs/plans/merqi` returns only the BL-01 row itself, so the window's end date
  (M2 design freeze) is not recorded.
- **Evidence:** `docs/plans/merqi/M1/benefit-baselines.md:22`, `:64`;
  `availability-probes.md` §1–§3, §6; `evidence.json` `baselines[0]`.
- **Owner disposition required:** yes — pending. Owner must confirm the sales store is
  unavailable (or supply an accessible export/dump and the M2 design-freeze date).

### BL-02 — Campaign-to-lead conversion

- **Definition / method:** qualified leads per campaign divided by spend
  (`docs/plans/merqi/M1/benefit-baselines.md:23`, `:64`).
- **Named source:** marketing application store — unverified in this unit (a later M1 unit).
- **Window:** one campaign cycle (programme-brief §2).
- **Value:** `unavailable` (never zero).
- **Reason:** the marketing store (`rmt_marketing` on `marketing-postgres:5432`, declared only at
  `~/Movies/nonagenticai/marketing/docker-compose.dev.yml:17,45-51`) has no data files, running
  local container or cluster pod; no campaign spend or qualified-lead rows are readable. No
  campaign-cycle dates are recorded (`grep -rn -i 'campaign cycle' docs/plans/merqi` returns only
  the BL-02 row).
- **Evidence:** `docs/plans/merqi/M1/benefit-baselines.md:23`, `:64`;
  `availability-probes.md` §1–§3, §6; `evidence.json` `baselines[1]`.
- **Owner disposition required:** yes — pending. Owner must confirm the marketing store is
  unavailable (or supply an accessible export and the campaign-cycle boundary).

### BL-03 — Manual touches per closed deal

- **Definition / method:** recorded manual interventions per closed deal
  (`docs/plans/merqi/M1/benefit-baselines.md:24`, `:64`).
- **Named source:** sales/CRM stores — unverified in this unit (later M1 units).
- **Window:** 30 consecutive days of the old practice.
- **Value:** `unavailable` (never zero).
- **Reason:** the sales store (`sales-postgres:5432/rmt_sales`,
  `sales_app/.env.example:11-15`) and CRM store (`twenty-postgres:5432/twenty`,
  `sales_app/docker-compose.dev.yml:147,169-176`) have no data files in `sales_app` / `twenty`, no
  running local container and no cluster pod; no closed deals or manual-intervention records are
  readable and no 30-day old-practice window dates are recorded.
- **Evidence:** `docs/plans/merqi/M1/benefit-baselines.md:24`, `:64`;
  `availability-probes.md` §1–§3; `evidence.json` `baselines[2]`.
- **Owner disposition required:** yes — pending. Owner must confirm the sales/CRM stores are
  unavailable (or supply an accessible export and the 30-day window dates).

### BL-04 — Cost per produced asset

- **Definition / method:** sum of `run_usage.cost_usd` per produced deliverable over one calendar
  month of production runs; conveyor cross-check `inference_usage.report` + `billing.rollup`
  (`docs/plans/merqi/M1/benefit-baselines.md:25`, `:55-60`).
- **Named source:** `w2v-orchestrator:src/database/models.py:1415` (`run_usage`) and
  `src/services/llm/metering.py`; conveyor `crates/actions/src/inference/usage.rs:15`,
  `crates/actions/src/integrations/external.rs:276` (on this branch `billing.rollup` is at
  `external.rs:2477`).
- **Window:** one calendar month of production runs.
- **Value:** `unavailable` (never zero).
- **Reason:** the w2v `run_usage` store (`w2v_orchestrator_postgres:5432/w2v_orchestrator`,
  `w2v_orchestrator/docker-compose.yml:5,21,136`) has no data files in the checkout, no running
  container and no cluster pod; `RunUsage.cost_usd` exists only as schema
  (`models.py:1414`, `:1474`). The committed snapshot's B10 draft profile evidence note records
  "no production run is metered yet", and `docs/design/data/measure.json` carries tenant-wide
  inference totals (`calls=3017`, `cost_usd=7.115312`) — a cross-check surface, not
  `run_usage.cost_usd` per produced deliverable over a production window. The snapshot's numeric
  placeholder is not used as a measurement.
- **Evidence:** `docs/plans/merqi/M1/benefit-baselines.md:25`, `:55-60`;
  `availability-probes.md` §1–§5; `docs/design/data/msp.json` B10 profile; `docs/design/data/measure.json`
  `inference.totals`; `evidence.json` `baselines[3]`.
- **Owner disposition required:** yes — pending. Owner must confirm the w2v `run_usage` store is
  unavailable (or supply an export covering one calendar month of production runs with produced
  deliverables).

### BL-05 — Incident rate on marketing/sales flows

- **Definition / method:** count `runs.status = 'failed'` and `failure_class` rows per week, plus
  silent-failure reports from the ops surfaces; four consecutive weeks
  (`docs/plans/merqi/M1/benefit-baselines.md:26`, `:61-63`).
- **Named source:** `w2v-orchestrator:src/database/models.py:1025` (`runs.status`,
  `failure_class`); conveyor `runs.*` and `ops.*` incident surfaces.
- **Window:** 4 consecutive weeks of the old practice.
- **Value:** `unavailable` (never zero).
- **Reason:** the w2v `runs` store has no data files in the checkout, no running container and no
  cluster pod; `Run.status` / `Run.failure_class` exist only as schema (`models.py:1024`,
  `:1097`, `:1114`). The committed snapshot has 540 conveyor workflow runs (`work.json`, statuses
  failed=449, succeeded=63, cancelled=20, running=4, waiting_approval=4; field `error_class`, not
  `failure_class`) and 7 ops incident cards (`ops.json`, 4 with `detected_at`/`service`: ops-proof
  ×3, conveyor ×1); none is an old-practice marketing/sales flow over four consecutive weeks, so
  no incident rate is derivable.
- **Evidence:** `docs/plans/merqi/M1/benefit-baselines.md:26`, `:61-63`;
  `availability-probes.md` §1–§5; `docs/design/data/work.json` runs; `docs/design/data/ops.json`
  incidents; `evidence.json` `baselines[4]`.
- **Owner disposition required:** yes — pending. Owner must confirm the w2v `runs` store is
  unavailable (or supply an export of four consecutive old-practice weeks with
  `status`/`failure_class` rows and silent-failure reports).

## 3. What needs owner sign-off

1. **Unavailable disposition for BL-01…BL-05.** All five named old-practice/runtime sources are
   unreadable locally. The owner/BCM must either confirm each source is unavailable (with the
   reason recorded above) or designate an accessible export. This pack writes **no** owner
   disposition, approval or signature row.
2. **Recording through live `benefits.*` actions** (below) is `live-pending`; no live row is
   written by this pack.
3. **B8/B10 profile state:** the live `B8` profile is the Gemba Walk benefit
   (`01a21af9-cfcd-73ab-8eff-39cab33f7525`, `docs/plans/benefits/README.md` §The B8 collision); the
   M3/M4 marketing B8 has no live profile. B10 exists as a draft profile
   (`01a27f47-4899-7328-aeee-80f416ff1699`) with a placeholder baseline note. Any measured baseline
   recording must respect both facts and invent no target.

## 4. Prepared recording plan — live-pending

This plan names the existing `benefits.*` actions and read-back steps. **Nothing is written and no
live recording passed claim is made.**

Actions (writes, only when a real measured baseline exists and the owner/BCM approves):

| Action | Exists at | Use |
|---|---|---|
| `benefits.create` | `crates/actions/src/spine/mod.rs:4066` | create a benefit profile only after a baseline is measured; a missing baseline, target, method or owner is refused; never create from an unmeasured/unavailable baseline and never invent a target |
| `benefits.baseline` | `crates/actions/src/spine/mod.rs:4794` | baseline leg of `benefits.measure` over `record_measured_baseline_tx`; requires `measured_at`, `actual_value`, `unit`, `method`, `evidence`; refuses a baseline without evidence (`benefit_measurement_evidence_missing`) |
| `benefits.measure` | `crates/actions/src/spine/mod.rs:4216` | record one measurement with `kind` = `baseline` / `interim` / `post`; baseline requires non-empty evidence |
| `benefits.transition_upsert` | `crates/actions/src/spine/mod.rs:4702` | realization record: `baseline_measured_at`, readiness, `enacted_at`, `post_measured_at`, `retired_at`, evidence; If-Match when it exists; post without measured baseline is refused |
| `benefits.update` | `crates/actions/src/spine/mod.rs:4410` | profile edit / status with If-Match; `status='realized'` refused while baseline or post measurement is missing (`benefit_baseline_missing` / `benefit_post_measurement_missing`, `crates/store/src/spine.rs:3142-3169`); a non-draft or approved profile's measurement fields change only through an approved change request (`crates/store/src/spine.rs:3178-3186`); the store enforces no separate BCM/SRO approval guard on realization |
| `benefits.close` | `crates/actions/src/spine/mod.rs:4862` | terminal close; store guard refuses a retired or stale profile or an open transition (`crates/store/src/spine.rs:3395-3428`) — it checks no open transition/retired only, not that realization is proved (that guard sits on `benefits.update status='realized'`) |

Live read-back steps (all `effect = "read"`):

- `benefits.get` (`crates/actions/src/spine/mod.rs:4124`) — read back the profile and its recorded
  baseline/status.
- `benefits.measurement_list` (`crates/actions/src/spine/mod.rs:4279`) — read back baseline /
  interim / post measurements and their evidence.
- `benefits.list` (`crates/actions/src/spine/mod.rs:4324`) — confirm no duplicate or invented
  profile exists.
- `benefits.transition_list` (`crates/actions/src/spine/mod.rs:4676`) — read back the transition
  record.
- `benefits.report` (`crates/actions/src/spine/mod.rs:5236`) — read the realization report; an
  unmeasured benefit is never reported as realized.

Refusal rule (must hold for every baseline):

- An unmeasured or unavailable baseline **cannot be claimed as realized**. `benefits.measure`
  `kind=baseline` without evidence is refused with `benefit_measurement_evidence_missing`
  (`crates/actions/src/spine/mod.rs:4264`); `benefits.update status='realized'` is refused without
  a measured baseline and post-transition measurement (`benefit_baseline_missing` at
  `crates/actions/src/spine/mod.rs:248`, `benefit_post_measurement_missing` at `:264`); and
  `benefits.report` never reports an unmeasured benefit as realized (`:5264-5266`).
- No zero, placeholder or invented value is recorded; an unavailable baseline stays `unavailable`.

For an unavailable baseline, the owner/BCM records the disposition through the governed decision
path (not through a fake measurement), and the session signs nothing.

## 5. Harness and what it proves

- `bash scripts/ci/tests/benefit_baselines_pt1.sh PT1BASE.1` — verifies the pack accounts for all
  five baselines with evidence or explicit `unavailable` + reason, and runs negative fixtures for
  a tampered/missing baseline, an invented zero and a silent unmeasured row. It accepts two
  `owner_disposition.status` states: `pending` (written false — the state of this prepared pack)
  or `recorded` (written true with a non-empty `recorded_by`, `recorded_at` and `reference`,
  which the owner supplies through the governed decision path; every unavailable baseline then
  carries `owner_disposition_status: "recorded"` and a non-empty `disposition_reference`).
- `bash scripts/ci/tests/benefit_baselines_pt1.sh PT1BASE.2` — verifies the recording plan names
  the existing `benefits.*` actions and live read-back steps, marks live rows `live-pending`,
  refuses an unmeasured baseline claimed as realized, and runs negative fixtures (including a
  session-signed "recorded" disposition without the owner fields).

The harness is offline and static against committed files only. It **does not** prove any live
recording happened; the live recording and read-back clauses remain live-pending until the owner
records the disposition and the live acts run.

## 6. Files

| File | Content |
|---|---|
| `README.md` | this prepared decision/evidence pack |
| `evidence.json` | machine-readable all five baselines + recording plan |
| `availability-probes.md` | exact read-only probes (commands + results) and local snapshot facts |
