# U6 — the benefit inventory and the instruments

Measured 2026-11-27. This is slice 1 of #853: the per-profile inventory, the instruments for every
gap, and the first-transition design. Slice 2 (2026-11-29) is the live write and its read-backs —
see [`u6-transition.md`](u6-transition.md). The profile table below is updated to the live state at
2026-11-29; the method and baseline references in it remain the slice-1 ones unless the row says
otherwise.

## Method

- The live snapshot: `git_sha 54e1ffcaa`, generated 2026-11-27T14:00Z, tenant `nonagentic`
  (`manifest.json`, `msp.json`).
- `seed/programme-definition.json` at main@746f5a90f (blob `0f3756ea`) — the 7 seeded benefits and
  8 map links.
- The staged record on `issue/526-u5a`: 20 `benefits.update` journal entries, the baseline inputs
  for B1/B2/B4/B5/B6, and the profile updates. They land with #526; nothing below duplicates them.
- `docs/evidence/walk-coverage.json` at main@746f5a90f (blob `3db1357a`) — B8's instrument record.
- The role standard (`.claude/skills/benefits-manager`): **six mandatory groups** — identification
  and purpose, performance (KPI, baseline, target, method), cost, conditions (capabilities,
  preconditions, operating-practice change), uncertainty and dependencies, responsibility and
  attribution (BCM owner, operational area) — plus the map path. The BCM owns measurement; the
  SRO sets the target and signs the realization.
- The audit's narrower rule (`scripts/audit-programme-conformance.py`, `benefits()`): `target`,
  `measurement_method`, `operational_area`, an owner job, a benefits-map edge; the baseline must be
  a record of `value`, `unit`, `measured_at` and `method`.
- **Zeros below are counted, never assumed.** A measured zero carries the method and the date that
  prove the absence; where no instrument can observe a value, it is reported `unmeasured` and no
  transition or realization is recorded (the role's refusal). The audit has no `baseline_status`
  escape, so a counted zero is the honest representation of an observed absence.

## The profiles (live)

| Ref | Description | Target | Method | Area | Owner | Map edge | Six groups | Baseline (live) |
|---|---|---|---|---|---|---|---|---|
| B1 | Auditable decisions | present | present | present (landed with #852) | present | T2, T18 | complete (landed with #852) | 0.15861 decisions/run (105/662 at 2026-11-22) |
| B2 | Less bespoke tooling | present | present | present | present | T13 | complete (63 capabilities, 51 risks) | 18 tool_call rows (2026-11-22) |
| B3 | Self-development | present | present | present | present | T6 | complete | record: 0 self-development runs (2026-11-22, T6 instrument) |
| B4 | Public collaboration | present | present | present | present | DESIGN-PUBLISH | complete | 0 outside contributions (2026-11-22) |
| B5 | One model | present | present | present | present | T0 | complete | 1 model store (2026-11-22) |
| B6 | Predictable delivery | present | present | present | present | P0 | complete | 28 open register findings (2026-11-22) |
| B7 | Deliberated cross-department decisions | present | present | BCM | present | T19 | complete (2026-11-29) | record: 0 qualifying meetings (2026-11-24; the T19 live-gate drill is excluded — see `u6-transition.md`) |
| B8 | UI-independent action contract | present (dict, value 52) | present | present (2026-11-29) | present | G0, the Gemba Walk deliverable (2026-11-29) | complete (2026-11-29) | record: 0 of 56 verified (2026-11-27; 54 registered, 2 absent) |

`financial_value` is empty on every profile; the role standard says it is recorded "where
expressible", so an empty value is not a gap.

**2026-12-10 update:** the live record carries a ninth profile, **B-LOOP** (T12's loop; v3,
`draft`, baseline 10.0 h measured 2026-12-04), and every profile's six groups, owner job and
operational area are non-empty in the live read-back
([`u6-live-readback-2026-12-10.json`](u6-live-readback-2026-12-10.json)). The eight-row table above
is the 2026-11-29 inventory; B-LOOP was added by T12 after it.

## The gaps, and what closed each

Closed on 2026-11-29 by the live writes in [`u6-transition.md`](u6-transition.md):

| Gap | Closed by | Evidence |
|---|---|---|
| B1 six groups and `operational_area` | the #852 promotion | `benefits.get` B1 (live) |
| B1/B2/B4/B5/B6 placeholder baselines | the #852 promotion | `benefits.get` per profile (live) |
| B3 baseline | already a record (0 self-development runs, T6 instrument) | `benefits.get` B3 v2 |
| B7 six groups and observable outcome | `benefits.update` B7 v4 | `u6-transition.md` write 4 |
| B7 status `draft` | activated at the transition | `benefits.update` B7 v7 |
| B7 baseline (token instrument) | replaced with the meeting instrument, `benefits.measure` v6 | `u6-transition.md` write 6 |
| B8 six groups | `benefits.update` B8 v2 | `u6-transition.md` write 1 |
| B8 `operational_area` | `the conveyor programme`, write 1 | `benefits.get` B8 |
| B8 map edge | `benefits.link` to the Gemba Walk deliverable `01a21bf7-39d4-…` | `u6-transition.md` write 3 |
| B8 baseline | `benefits.measure` `{0, destinations with a passing spec}` | `u6-transition.md` write 2 |

## The instruments

Each instrument reads rows or committed records; none writes.

- **B1 — decisions per run.** `count(approval_decision) / count(run)` at one snapshot. Staged value:
  105/662 = **0.15861** at 2026-11-22. Re-read the numerator and denominator after the promotion.
- **B2 — tool calls per toolkit.** `select toolkit_id, count(*) from tool_call group by toolkit_id`;
  zero-use is a toolkit with 0 rows in the window (`tools.usage` already computes `zero_use`).
  Staged value: **18 tool_call rows** at 2026-11-22.
- **B3 — self-development runs reaching live verification.** Count `run` rows of the development
  procedure that carry a live-verification receipt. Today the `dev.*` action family is unbuilt
  (`v1-p91-1`) and no deploy/live-verify gate exists (`v1-p93-2`), so the count is a **measured 0**
  at 2026-11-27; the method names both findings, which is what makes the zero observed rather than
  assumed. The instrument becomes the run row plus the deploy/live-verify evidence once the dev
  family lands.
- **B4 — outside contributions.** Merged PR authors from the GitHub issue registry; outside = an
  author other than the owner or the automation. Staged value: **0** at 2026-11-22.
- **B5 — one model store.** The T0 ownership-matrix check; a second home is a defect. Staged value:
  **1** model store at 2026-11-22.
- **B6 — open register findings.** `check-registers.py` at one snapshot. Staged value: **28** at
  2026-11-22.
- **B7 — meetings per cross-department decision.** Read-time aggregates over `meeting`,
  `meeting_agenda_item`, `meeting_attendance`, `meeting_position`, `approval_decision` and
  `project_dependency`; a metric reads rows and writes nothing. Measured value: **0 qualifying
  meetings** at 2026-11-24; the only meeting on that date was the T19 live-gate drill
  `01a20c8a-33ac-…` (1 attendee, 0 positions), which the method excludes.
- **B8 — walk destinations with a passing spec.** `scripts/build-walk-coverage.py --check` and the
  committed record's summary: at `10e6531` (the 2026-11-27 record), `routes_total 56`,
  `registered 54`, `verified 0`, `absent 2`. Measured value: **0** of a target 52 at 2026-11-27.

## The first transition

The programme owner's 2026-11-27 decision (recorded on #853, "decide rather than ask") picked
**B7 with T19** as the first transition. It is enacted on the live record (2026-11-29):

- baseline **0 qualifying meetings** at `2026-11-24T23:59:59Z`, before the T19F forum bindings;
- enacted at the T19F live gate `2026-11-25T09:14:16Z` (the transition row records
  `enacted_at 2026-11-26T00:00:00Z`), **12/12** at `2329d06fa`
  (`docs/evidence/t19f/live-gate-check.txt`); the sitting `01a210c8-94ee-73ba-9147-88f2b4729ae0`
  carries the seated decision;
- post-measurement: **taken 2026-12-04** — meeting `01a24269-efc6-7a65-b3f4-99f093d53f90`, one
  counted position, post reading **1.0 qualifying meeting** (see `u6-transition.md`, § 2026-12-10).

The transition row is `01a22618-9415-7b47-9945-fec119a57b23`; `post_measured_at` was null at
2026-11-29 by design and is **2026-12-04T18:57:30Z** in the 2026-12-10 read-back.
`realized` is written only with the BCM/SRO approval, and the engine refuses it while either
measurement is missing.

The alternative, B2 with T13's tool retirement, remains as designed: baseline 18 tool_call rows
(2026-11-22), enactment `tools.retire` unbinding a zero-use tool under an owner decision
(`v1-p119-1`), post-measurement the tool_call count and the retired row.

## What lands with #526 and is not duplicated here

The journal's 20 `benefits.update` entries carry: B1's six groups and `operational_area`, the
B1/B2/B4/B5/B6 baseline records, their preconditions, and `status: active` for B1, B2, B4, B5 and
B6. After #852, this unit re-reads every field and writes only what is missing.

## Acceptance mapping

Measured 2026-11-29 on the fresh live snapshot (`u6-transition.md`):

| Check | Result |
|---|---|
| `benefit_profile_incomplete` (audit) | **0** |
| `benefit_baseline_placeholder` (audit) | **0** |
| Six groups (role standard) | every profile's six groups non-empty by `benefits.get` |
| `realized_without_transition` | **0** (no profile is `realized`) |
| `transition_order` | **0** (B7: baseline 2026-11-24 < enacted 2026-11-25; post null) |
| P4.1's end-to-end measurement | **met 2026-12-10** — B7's sitting 2026-12-04, post 1.0; baseline 2026-11-24 < enacted 2026-11-26 < post 2026-12-04T18:57:30Z |

**2026-12-10 re-check:** the four benefit rules are 0 on the published pack (register
[`u6-audit-2026-12-10.json`](u6-audit-2026-12-10.json)); the live read-back is
[`u6-live-readback-2026-12-10.json`](u6-live-readback-2026-12-10.json).
