# U6 — the live slice: B7/T19 enacted, B8 measured

Measured 2026-11-29 through the **deployed engine** (the operator action path, tenant
`nonagentic`), not from a replay or a hand-built fixture. This is slice 2 of #853: the live writes
for P2 and P3 and the enactment half of P4. The post-measurement of P4 needs a real event and is
not claimed.

## What was written

All writes went through `conveyor admin action invoke` on `deploy/conveyor` (the same engine as
`POST /api/actions/<name>/invocations`); `If-Match` is the row version read immediately before.

| # | Action | Target | If-Match | Result |
|---|---|---|---|---|
| 1 | `benefits.update` | B8 `01a21af9-cfcd-73ab-8eff-39cab33f7525` | 1 | v2 — six groups + `operational_area` |
| 2 | `benefits.measure` | B8, `kind: baseline` | — | reading `01a22617-9a83-718d-a911-c0945827239d`; profile v3 |
| 3 | `benefits.link` | B8 → G0 `01a21bf7-39d4-7ba7-b937-a160b74c1308` | — | link `01a22618-017a-7cb8-8860-3453c5239353` |
| 4 | `benefits.update` | B7 `01a20c80-c0c3-7788-9cc2-bb18a102a2f7` | 3 | v4 — six groups, observable outcome, `status: active` |
| 5 | `benefits.update` | B7 `status: draft` | 4 | v5 — the baseline can be corrected on a non-approved profile |
| 6 | `benefits.measure` | B7, `kind: baseline` | — | reading `01a22618-654f-7be4-a247-da5a9ddd3cb4`; profile v6 |
| 7 | `benefits.update` | B7 `status: active` | 6 | v7 — active at the transition |
| 8 | `benefits.transition_upsert` | B7 | — | transition `01a22618-9415-7b47-9945-fec119a57b23` |

Steps 4–7 are ordered this way because `record_measured_baseline_tx` refuses a baseline that
disagrees with a **complete** baseline on an already-active/approved profile
(`benefit_change_required`); the correction was made while the profile was draft, then the profile
was activated. This is the recorded sequence, not a workaround.

## The read-backs (live, 2026-11-29)

### The profile receipt (P2.2) — every id and version

| Ref | id | version | status | operational area |
|---|---|---|---|---|
| B1 | `01a1e9de-4e4f-757e-a8c8-bf3522e5adcf` | 7 | active | the conveyor programme |
| B2 | `01a1e9df-0308-7fdc-8492-32db1e582a2d` | 6 | active | the conveyor programme |
| B3 | `01a1e9df-0c4b-7807-b35c-5810ec418d45` | 2 | draft | the conveyor programme |
| B4 | `01a1e9df-1592-79a5-839e-037d8fe4251b` | 6 | active | the conveyor programme |
| B5 | `01a1e9df-1e42-7199-87e1-23c577c62f8e` | 6 | active | the conveyor programme |
| B6 | `01a1e9df-27b8-7827-ae4e-6d48ca5904e8` | 6 | active | the conveyor programme |
| B7 | `01a20c80-c0c3-7788-9cc2-bb18a102a2f7` | 7 | active | BCM |
| B8 | `01a21af9-cfcd-73ab-8eff-39cab33f7525` | 3 | draft | the conveyor programme |

B3 and B8 stay `draft`: B3 is complete but has no transition; B8's target (52 destinations with a
passing spec) is unmet (0 of 56 verified), so it cannot be activated as realized. Neither is a gap
for the audit.

- **B7** — v7, `active`; six groups set; `operational_area` `BCM`; baseline
  `{value: 0, unit: "meetings with a position per required department", measured_at:
  2026-11-24T23:59:59Z, method: …}`; the transition row carries `baseline_measured_at`
  2026-11-24 < `enacted_at` 2026-11-25, `post_measured_at` null, evidence: the T19F live gate and
  the sitting `01a210c8-94ee-73ba-9147-88f2b4729ae0`.
- **B8** — v3, `draft`; six groups set; `operational_area` `the conveyor programme`; map edge to
  the Gemba Walk deliverable `01a21bf7-39d4-7ba7-b937-a160b74c1308`; baseline
  `{value: 0, unit: "destinations with a passing spec", measured_at: 2026-11-27T00:00:00Z}`.
- **B3** — v2, unchanged: its baseline is already a record (0 self-development runs, T6
  instrument).
- `benefits.measurement_list` returns the B8 baseline, the new B7 baseline, and the superseded
  B7 token reading (`2026-11-22`); `latest_measurement_tx` orders by `measured_at`, so the
  meeting reading is the current baseline.
- `benefits.transition_list` returns one row: B7.

## The instruments as recorded

- **B7** — 0 qualifying meetings at 2026-11-24. The only meeting on that date was T19's live-gate
  drill `01a20c8a-33ac-7f2a-b02f-0d2165ef05d5` (closed; 1 attendee, 0 positions), which does not
  qualify as a cross-department decision meeting. The method and the exclusion are in the baseline
  evidence.
- **B8** — 0 of 56 destinations have a passing spec at 2026-11-27 (`git_sha 10e6531`): 54
  registered, 2 absent, 0 verified. The target (52) is the owner's target and was not changed.

## Acceptance

```sh
# A live snapshot through the deployed binary, then the audit against its data dir:
python3 scripts/audit-programme-conformance.py --snapshot /tmp/u6-snap/data \
  --out /tmp/u6-audit --report
```

Result: the gap register carries **0** `benefit_profile_incomplete`, **0**
`benefit_baseline_placeholder`, **0** `realized_without_transition` and **0** `transition_order`.
The register's other gaps are programme-wide (mandatory artefacts, unauthorised tranches,
declared/unpublished outputs) and are unchanged by this unit.

Two runs, both on live snapshots taken through the pod's own binary (688 files each), not from a
stale checkout:

| Run | Head | Snapshot | The four benefit rules | Other gaps |
|---|---|---|---|---|
| 1 | `4e5b68bd3` | 2026-11-29T07:00Z, manifest `b3174f27…` | 0 / 0 / 0 / 0 | 143 |
| 2 | `e0e9ae406` (main `571549651` merged, v4 audit) | 2026-11-29T08:58Z, manifest `6e8820db…` | 0 / 0 / 0 / 0 | 138 |

Run 2 re-tests the same record with main's merged audit (the v4 evidence set and the INVEST/DoD
contract); the benefit rules are unchanged, and the delta in the other gaps is other sessions'
programme work, not this lane.

## 2026-12-10 — P4.1 met, the live re-read and the audit

The sitting this slice could not claim was held on 2026-12-04 and recorded by #1478's receipt
([`realisations-2026-12-06.md`](realisations-2026-12-06.md)): meeting
`01a24269-efc6-7a65-b3f4-99f093d53f90` closed at 2026-12-04T18:57:11Z with one counted position,
its item resolved to an approved approval through the meeting, and the minutes published and
approved; the post reading `01a2426b-4fcb-7bfc-ac2c-7378bf1e14c2` is **1.0 qualifying meeting**.

This session re-read the live record through the operator action path (`conveyor admin action
invoke` on `deploy/conveyor`, tenant `nonagentic`) on 2026-12-10. The read-backs are committed as
[`u6-live-readback-2026-12-10.json`](u6-live-readback-2026-12-10.json):

| Read | Result |
|---|---|
| `benefits.transition_list` | B7 transition `01a22618-9415-7b47-9945-fec119a57b23` v6: `baseline_measured_at` 2026-11-24 < `enacted_at` 2026-11-26 < `post_measured_at` 2026-12-04T18:57:30Z; the evidence names the meeting and the 0 → 1 values. |
| `benefits.measurement_list` | 22 readings; B7's post is the 1.0-meeting reading, with the superseded token reading kept as history. |
| `benefits.list` | 9 profiles; every six-group field, `owner_job_id`, `operational_area` and the map edge are non-empty on all nine (including B-LOOP, added by T12). |
| `python3 -I scripts/audit-programme-conformance.py --snapshot <published pack 2026-12-10T08:25:05Z @ 7ece7f87> --out … --report` | `benefit_profile_incomplete` 0 · `benefit_baseline_placeholder` 0 · `realized_without_transition` 0 · `transition_order` 0; 44 other programme-wide gaps, none a benefit rule. Register: [`u6-audit-2026-12-10.json`](u6-audit-2026-12-10.json). |

**P4.1 is met** at this read-back. The boundary below records the 2026-11-29 state and is
superseded on this point.

## Boundary

- ~~**P4.1 is not met.**~~ **Superseded 2026-12-10** (see the section above): the sitting was held
  2026-12-04 and the post is recorded. At 2026-11-29 the transition was enacted with its baseline
  and `post_measured_at` was null by design.
- `status: realized` is not written: the engine refuses it without a post reading, and the BCM
  prepares while the SRO signs.
  (2026-12-10: B1, B5 and B8 read `realized`; B7 is `active` with its post recorded — the
  realization sign is the BCM/SRO's, not this session's.)
- The T19F live gate is **12/12 at 2026-11-25** (`2329d06fa`,
  `docs/evidence/t19f/live-gate-check.txt`), superseding the inventory's first-draft "13/13,
  2026-11-27".
