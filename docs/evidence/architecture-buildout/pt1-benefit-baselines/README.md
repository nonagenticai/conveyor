---
document: architecture-buildout/pt1-benefit-baselines
version: 2
status: measured-live-pending
category: evidence-pack
owner: benefits-manager
reviewer: programme owner / SRO
review_date: 2027-01-15
---

# PT-1 benefit baselines — decision and measurement evidence pack (conveyor#3186)

**Status: measured (local) / recording live-pending.** This pack records the work done on
`PT-1` / `G-06`: the five benefit baselines `BL-01…BL-05` from
`docs/plans/merqi/M1/benefit-baselines.md` §1 and §3. On 2026-12-22 the old-practice stores that
remain readable were re-probed beyond the local checkouts: the master Postgres primary, the
2026-12-01 pre-19 upgrade dump, the retained Twenty CRM PVC backup (`twenty-pvc-2026-11-18.tgz` on the backup host, path redacted), `chat_bridge_merqi`, `listmonk`, and the committed
conveyor snapshot. Four baselines now carry a measured value; BL-02 stays `unavailable`.

- **Owner disposition recorded from the owner's 2026-12-22 answer via session question — no DB
  approval row is written.** The owner accepted the four measured baselines (BL-01, BL-03, BL-04,
  BL-05) and adopted the ambitious targets recorded below; the `unavailable` disposition of BL-02
  is accepted with no target set. Every baseline carries `owner_disposition_required: true` and
  `owner_disposition_status: owner-accepted`; this pack writes no DB approval row, no approval
  record, no owner signature and no live benefit row.
- **No live benefit row is written.** No `benefits.*` write ran; all live recording and read-back
  is `live-pending`.
- **No value is invented or zero.** Measured values come from identified rows or the committed
  snapshot; BL-02 is `unavailable` with a reason, never zero; no benefit-realisation claim is
  made — the targets are the owner's accepted 2026-12-22 target set, not a measured outcome.
- **Old-practice reads were read-only.** The Twenty CRM backup was copied and restored in a local
  throw-away `postgres:15` container; the master Postgres databases were queried read-only; no
  live row, application or database was modified.
- **Privacy redaction (2026-12-22).** Host addresses, the operator SSH key path, node names and
  backup host paths across this pack are replaced with role aliases (`the control-plane node`,
  `the master Postgres primary`, `the backup host`, `<backup-path>`); measured values, queries,
  rows and sha256s are unchanged.

Machine-readable evidence: [`evidence.json`](evidence.json). Exact measurements, queries, rows
and provenance: [`measurements-2026-12-22.json`](measurements-2026-12-22.json). Probe commands and
results: [`availability-probes.md`](availability-probes.md).

## 1. Baseline result

| ID | Candidate | Named source / measured source | Window | Result | Owner disposition (2026-12-22 session question) |
|---|---|---|---|---|---|
| BL-01 | Lead response time | old merqi.nl chat backend `chat_bridge_merqi` (read-only DB on the master Postgres primary) + Twenty CRM backup cross-check | 30 consecutive days ending 2026-11-04 (old merqi services archived) | **measured 3.53 s median** (n=4 in the 30-day window; all 13 available old-practice sessions median 3.79 s) | accepted — target ≤ 1.8 s median |
| BL-02 | Campaign-to-lead conversion | `rmt_marketing` absent from the master Postgres primary (33 databases) and the 2026-12-01 pre-19 dump; `listmonk` readable | one campaign cycle (programme-brief §2) | `unavailable` — listmonk has 4 campaigns (3 finished 2026-06-30), 5 subscribers, 0 views, 0 clicks, 0 bounces, no spend/budget or qualified-lead linkage | accepted unavailable — target unset |
| BL-03 | Manual touches per closed deal | Twenty CRM backup `twenty-pvc-2026-11-18.tgz` (sha256 `7bf92229bd7ecca0c8f468789037c22093e4eadcccfac1e2c5a6bfd13e4ec07c`), restored read-only locally | 30 days of the old practice, October 2026 (deal 2026-10-06..2026-10-07) | **measured 8 manual touches** (5 linked notes + 3 linked tasks) for the one non-demo closed deal (Proefzorg Verzekeringen NV); Merqi demo deal 7 touches flagged separately; seeded zero-touch demo rows excluded | accepted — target ≤ 4 manual touches per closed deal |
| BL-04 | Cost per produced asset | `w2v_orchestrator` `run_usage` DB absent; conveyor snapshot `measure.json` + `artefacts.json` (named cross-check surface) | committed snapshot generated 2026-12-21T08:18:20Z | **measured 0.003223 USD per published output** (7.115312 USD inference cost / 2208 published output documents; 0.003278 USD incl. tool cost 0.123516) | accepted — target ≤ USD 0.0016 per produced asset |
| BL-05 | Incident rate on marketing/sales flows | `w2v_orchestrator` `runs` DB absent; conveyor snapshot `work.json` + `ops.json` (named cross-check surface) | 4 consecutive complete weeks 2026-11-16..2026-12-14 | **measured 5.5 failed runs/week** (mean; 22/41 runs failed = 0.5366; weekly failed [2,1,15,4]); ops incidents 7 total, 4 dated (1 conveyor rollout 2026-12-04, 3 injected ops-proof), 0 marketing/sales-flow-specific | accepted — target ≤ 2.75 failed runs/week |

BL-02 remains `unavailable`: the old marketing database does not exist on the master Postgres primary or in
the pre-19 upgrade dump, and the readable listmonk store has no spend or qualified-lead linkage.
No baseline was silently left unmeasured: each has a measured value with queries/rows or an
unavailable reason, and the owner's 2026-12-22 disposition recorded below.

### Owner disposition and targets (owner answer, 2026-12-22, via session question)

| Baseline | Measured baseline | Owner-accepted target | Disposition |
|---|---|---|---|
| BL-01 | 3.53 s median (measured 3.529 s) | ≤ 1.8 s median | accepted 2026-12-22 (session question) |
| BL-02 | `unavailable` | unset (no target) | unavailable accepted 2026-12-22 (session question) |
| BL-03 | 8 manual touches per closed deal | ≤ 4 manual touches per closed deal | accepted 2026-12-22 (session question) |
| BL-04 | 0.003223 USD per published output | ≤ USD 0.0016 per produced asset | accepted 2026-12-22 (session question) |
| BL-05 | 5.5 failed runs/week | ≤ 2.75 failed runs/week | accepted 2026-12-22 (session question) |

The owner answered on 2026-12-22 via a session question: the four measured baselines are
accepted and the ambitious targets above are adopted; BL-02 remains unavailable and its
`unavailable` disposition is accepted with no target set. The answer is recorded in this pack
only — it is **not** a DB approval row or approval record, and no live benefit row is written.

## 2. Per-baseline evidence and method

### BL-01 — Lead response time

- **Definition / method:** time from inbound lead to first recorded outreach
  (`docs/plans/merqi/M1/benefit-baselines.md` §1, §3).
- **Measured source:** `chat_bridge_merqi` messages (`sessions` 24, `messages` 65; visitor first
  message to first `assistant`/`george` response); Twenty CRM opportunities cross-check
  (opportunity `createdAt` to earliest linked note/task).
- **Window:** 30 consecutive days ending 2026-11-04 (old merqi services archived 2026-11-04);
  all available old-practice sessions 2026-07-08..2026-11-01 reported as secondary.
- **Value:** **3.529 s median** (n=4; min 2.804 s, max 7.260 s) in the 30-day window; all 13
  available sessions median 3.788 s (min 2.777 s, max 19.507 s, mean 6.660 s). CRM cross-check:
  Proefzorg 3 s, Proeflead 9,836 s (2h44m), Merqi demo 3 s.
- **Evidence:** `measurements-2026-12-22.json` (`sources.chat_bridge_merqi`,
  `baselines.BL-01`); `availability-probes.md` §7; `evidence.json` `baselines[0]`.
- **Caveat / owner disposition:** small sample (n=4 in window); the window ends at the archival
  date because the M2 design-freeze date is not recorded. Owner accepted 2026-12-22 via session
  question; target ≤ 1.8 s median.

### BL-02 — Campaign-to-lead conversion

- **Definition / method:** qualified leads per campaign divided by spend
  (`docs/plans/merqi/M1/benefit-baselines.md` §1, §3).
- **Checked sources:** master Postgres primary (33 databases, 2026-12-22) — no `rmt_marketing`, `sales`,
  `rmt_sales`, `twenty`, `w2v_orchestrator`; pre-19 dump (`pre19-20261201T135028Z.sql.gz`,
  33 `CREATE DATABASE` lines) — none of them; marketing checkout — no data files; `listmonk` —
  4 campaigns (1 draft, 3 finished 2026-06-30), 5 subscribers, 0 `campaign_views`, 0
  `link_clicks`, 0 `bounces`, no spend column, no qualified-lead linkage.
- **Value:** `unavailable` (never zero).
- **Evidence:** `measurements-2026-12-22.json` (`sources.listmonk`,
  `sources.master_postgres_databases_missing`, `baselines.BL-02`); `availability-probes.md` §7;
  `evidence.json` `baselines[1]`.
- **Owner disposition:** unavailable accepted by the owner on 2026-12-22 via session question; no
  target is set. No accessible export was designated.

### BL-03 — Manual touches per closed deal

- **Definition / method:** recorded manual interventions per closed deal
  (`docs/plans/merqi/M1/benefit-baselines.md` §1, §3).
- **Measured source:** Twenty CRM PVC backup `twenty-pvc-2026-11-18.tgz` (498 MB, sha256
  `7bf92229bd7ecca0c8f468789037c22093e4eadcccfac1e2c5a6bfd13e4ec07c`, data dir `PG_VERSION` 15,
  6 workspaces, 463 core tables), restored read-only in a local `postgres:15` container.
- **Window:** 30 days of the old practice, October 2026 (deal window 2026-10-06..2026-10-07).
- **Value:** **8 manual touches** (5 linked notes: `sales_proposal_delivered` ×2,
  `sales_contract_coordinated`, `sales_deal_closed`, `cs_onboarding_kickoff`; 3 linked tasks:
  `Fits ICP`, `SDR handover: the prospect asked to speak to a person`, `Sales handover follow-up`)
  for the one non-demo closed deal (RaiseMyTickets tenant-dev, Proefzorg Verzekeringen NV,
  `CUSTOMER`). The Merqi deal (`Nonagentic BV — Merqi — Autonomous GTM Engine`, 7 touches) carries
  a demo-provenance note and is reported separately. YCombinator (50 seeded demo opportunities,
  created in one second) and the per-tenant seeded zero-touch `CUSTOMER` rows are excluded as seed
  data.
- **Evidence:** `measurements-2026-12-22.json` (`sources.twenty_crm`, `baselines.BL-03`);
  `availability-probes.md` §7; `evidence.json` `baselines[2]`.
- **Caveat / owner disposition:** n=1 non-demo closed deal; the old sales database itself is
  absent. Owner accepted 2026-12-22 via session question; target ≤ 4 manual touches per closed
  deal.

### BL-04 — Cost per produced asset

- **Definition / method:** sum of `run_usage.cost_usd` per produced deliverable over one calendar
  month; conveyor cross-check `inference_usage.report` + `billing.rollup`
  (`docs/plans/merqi/M1/benefit-baselines.md` §1, §3).
- **Measured source:** committed conveyor snapshot `docs/design/data/measure.json`
  (`inference.totals`: calls 3017, `cost_usd` 7.115312, `tool_cost_usd` 0.123516) and
  `docs/design/data/artefacts.json` (2208 documents with `publishable=true` and `published_at`
  set; 311 governed assets), generated 2026-12-21T08:18:20Z. The w2v `run_usage` database is
  absent (not on master, not in the pre-19 dump).
- **Window:** committed snapshot 2026-12-21 (calendar-month cross-check surface).
- **Value:** **0.003223 USD per published output** (inference cost only); **0.003278 USD**
  including tool cost.
- **Evidence:** `measurements-2026-12-22.json` (`baselines.BL-04`); `availability-probes.md` §7;
  `docs/design/data/measure.json`; `docs/design/data/artefacts.json`; `evidence.json`
  `baselines[3]`.
- **Caveat / owner disposition:** measured on the conveyor cross-check surface because the w2v
  `run_usage` store is gone; tenant-wide inference totals attributed to published outputs at
  portfolio level, not a per-run causal cost. Owner accepted 2026-12-22 via session question;
  target ≤ USD 0.0016 per produced asset.

### BL-05 — Incident rate on marketing/sales flows

- **Definition / method:** failed runs and silent-failure reports per week over 4 consecutive
  weeks (`docs/plans/merqi/M1/benefit-baselines.md` §1, §3).
- **Measured source:** committed conveyor snapshot `docs/design/data/work.json` (540 runs,
  created 2026-11-14T18:57Z..2026-12-21T07:49Z; `status`/`error_class`) and `docs/design/data/ops.json`
  (7 incident cards; 4 with `detected_at`). The w2v `runs` database is absent.
- **Window:** 4 consecutive complete weeks 2026-11-16..2026-12-14.
- **Value:** **5.5 failed runs/week** (mean; 22 failed of 41 runs = rate 0.5366; weekly failed
  runs [2, 1, 15, 4]; weekly rates 0.3333, 0.3333, 0.8824, 0.2667). Error classes across all 540
  runs: `process_step_failed` 429, `workflow_failed` 16, `crashed` 4. Ops incidents: 7 cards,
  4 dated (1 conveyor rollout incident 2026-12-04, 3 injected ops-proof test incidents), 0
  marketing/sales-flow-specific.
- **Evidence:** `measurements-2026-12-22.json` (`baselines.BL-05`); `availability-probes.md` §7;
  `docs/design/data/work.json`; `docs/design/data/ops.json`; `evidence.json` `baselines[4]`.
- **Caveat / owner disposition:** measured on the conveyor cross-check surface because the w2v
  `runs` store is gone; no marketing/sales-flow-specific runs filter exists in the snapshot.
  Owner accepted 2026-12-22 via session question; target ≤ 2.75 failed runs/week.

## 3. Owner disposition recorded; what remains live-pending

1. **Disposition for BL-01…BL-05 — recorded from the owner's 2026-12-22 session-question
   answer.** The owner accepted the measured values of BL-01, BL-03, BL-04 and BL-05 with the
   ambitious targets in §1 and accepted BL-02 as `unavailable` with no target set. This record is
   the owner's answer in the pack; this pack writes **no** DB approval row, approval record or
   owner signature and no live benefit row.
2. **Recording through live `benefits.*` actions** (below) is `live-pending`; no live row is
   written by this pack.
3. **B8/B10 profile state:** the live `B8` profile is the Gemba Walk benefit
   (`01a21af9-cfcd-73ab-8eff-39cab33f7525`, `docs/plans/benefits/README.md` §The B8 collision); the
   M3/M4 marketing B8 has no live profile. B10 exists as a draft profile
   (`01a27f47-4899-7328-aeee-80f416ff1699`) with a placeholder baseline note. Any measured baseline
   recording must respect both facts and use only the owner-accepted targets above.

## 4. Prepared recording plan — live-pending

This plan names the existing `benefits.*` actions and read-back steps. **Nothing is written and no
live recording passed claim is made.**

Actions (writes, only when a real measured baseline exists and the owner/BCM approves):

| Action | Exists at | Use |
|---|---|---|
| `benefits.create` | `crates/actions/src/spine/mod.rs:4212` | create a benefit profile only after a baseline is measured; a missing baseline, target, method or owner is refused; never create from an unmeasured/unavailable baseline and never invent a target |
| `benefits.baseline` | `crates/actions/src/spine/mod.rs:4940` | baseline leg of `benefits.measure` over `record_measured_baseline_tx`; requires `measured_at`, `actual_value`, `unit`, `method`, `evidence`; refuses a baseline without evidence (`benefit_measurement_evidence_missing`) |
| `benefits.measure` | `crates/actions/src/spine/mod.rs:4362` | record one measurement with `kind` = `baseline` / `interim` / `post`; baseline requires non-empty evidence |
| `benefits.transition_upsert` | `crates/actions/src/spine/mod.rs:4848` | realization record: `baseline_measured_at`, readiness, `enacted_at`, `post_measured_at`, `retired_at`, evidence; If-Match when it exists; post without measured baseline is refused |
| `benefits.update` | `crates/actions/src/spine/mod.rs:4556` | profile edit / status with If-Match; `status='realized'` refused while baseline or post measurement is missing (`benefit_baseline_missing` / `benefit_post_measurement_missing`, `crates/store/src/spine.rs:3445-3479`); a non-draft or approved profile's measurement fields change only through an approved change request (`crates/store/src/spine.rs:3480-3489`); the store enforces no separate BCM/SRO approval guard on realization |
| `benefits.close` | `crates/actions/src/spine/mod.rs:5008` | terminal close; store guard refuses a retired or stale profile or an open transition (`crates/store/src/spine.rs:3732-3752`) — it checks no open transition/retired only, not that realization is proved (that guard sits on `benefits.update status='realized'`) |

Live read-back steps (all `effect = "read"`):

- `benefits.get` (`crates/actions/src/spine/mod.rs:4270`) — read back the profile and its recorded
  baseline/status.
- `benefits.measurement_list` (`crates/actions/src/spine/mod.rs:4425`) — read back baseline /
  interim / post measurements and their evidence.
- `benefits.list` (`crates/actions/src/spine/mod.rs:4470`) — confirm no duplicate or invented
  profile exists.
- `benefits.transition_list` (`crates/actions/src/spine/mod.rs:4822`) — read back the transition
  record.
- `benefits.report` (`crates/actions/src/spine/mod.rs:5417`) — read the realization report; an
  unmeasured benefit is never reported as realized.

Refusal rule (must hold for every baseline):

- An unmeasured or unavailable baseline **cannot be claimed as realized**. `benefits.measure`
  `kind=baseline` without evidence is refused with `benefit_measurement_evidence_missing`
  (`crates/actions/src/spine/mod.rs:4407-4413`); `benefits.update status='realized'` is refused without
  a measured baseline and post-transition measurement (`benefit_baseline_missing` at
  `crates/actions/src/spine/mod.rs:262`, `benefit_post_measurement_missing` at `:278`); and
  `benefits.report` never reports an unmeasured benefit as realized (`:5445-5451`).
- No zero, placeholder or invented value is recorded; an unavailable baseline stays `unavailable`.

For an unavailable baseline, the owner's disposition is recorded from the 2026-12-22 session
question (not through a fake measurement), no approval row is written, and the session signs
nothing.

## 5. Harness and what it proves

- `bash scripts/ci/tests/benefit_baselines_pt1.sh PT1BASE.1` — verifies the pack accounts for all
  five baselines with evidence (measured rows cite a `measurement` row and a numeric value;
  unavailable rows cite a reason >= 20 chars, never zero), that the owner disposition and targets
  are recorded as the owner's 2026-12-22 session-question answer with no approval row (no
  `approved_by`/approval field; `written` false) and that each measured target is numeric and
  not above its baseline (BL-02 target unset), and runs negative fixtures for a tampered/missing
  baseline, an invented zero, a silent unmeasured row, a measured row with no evidence, a target
  above its baseline and a session-signed/forged approval. It accepts `owner_disposition.status`
  `pending` (written false), `recorded` (written true with non-empty `recorded_by`, `recorded_at`
  and `reference`, the owner-act governed path) or `owner-accepted` (written false with
  `answered_at`, `answer_source` naming the session question and no approval field — the state
  of this pack).
- `bash scripts/ci/tests/benefit_baselines_pt1.sh PT1BASE.2` — verifies the recording plan names
  the existing `benefits.*` actions and live read-back steps, marks live rows `live-pending`,
  refuses an unmeasured baseline claimed as realized, and runs negative fixtures.

The harness is offline and static against committed files only. The measurement evidence JSON
records the exact queries and rows from the restored Twenty backup, the master Postgres
`chat_bridge_merqi` read, `listmonk`, and the committed conveyor snapshot. The harness **does not**
prove any live recording happened; the live recording and read-back clauses remain live-pending
until the live acts run (the owner disposition is recorded from the 2026-12-22 session question,
with no DB approval row).

## 6. Files

| File | Content |
|---|---|
| `README.md` | this decision/measurement evidence pack |
| `evidence.json` | machine-readable five baselines + recording plan |
| `measurements-2026-12-22.json` | measured values, queries, rows and source provenance (2026-12-22) |
| `availability-probes.md` | exact read-only probes (commands + results), incl. §7 old-practice stores re-probe |
