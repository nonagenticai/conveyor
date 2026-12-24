---
document_id: "01a27594-fbe3-7102-9af4-c816571631d1"
version: 1
title: "Acceptance criteria — S06 Control Plane (retrospective, 2026-11-27)"
project: "S06"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:45:25.282626+00:00"
---

# Acceptance criteria

## Scenarios

```gherkin
@verify=s06-a1
Scenario: the golden card-type by list path succeeds end to end
  Given the seeded board and the six card types
  When each card type moves through its list path
  Then the transition is stored and its event is emitted

@verify=s06-a2
Scenario: a claim is one conditional update with a monotonic fence
  Given two workers racing for one card
  When both claim
  Then exactly one wins and the fence is strictly monotonic

@verify=s06-a3
Scenario: the run survives a kill and closes its retry
  Given a run started and the process killed
  When the runner restarts
  Then the run resumes or closes within the retry bound

@verify=s06-a4
Scenario: the andon pauses the poller and refuses runs.create
  Given an engaged andon
  When the poller ticks and a run is created
  Then the poller does not start a run and the create is refused

@verify=s06-a5
Scenario: no timer scan remains in the control plane
  Given the crates and apps at the snapshot
  When the code is searched for setInterval
  Then no timer scan remains; jobs are rows with a period

@verify=s06-a6
Scenario: the approval path distinguishes human from agent decisions
  Given one approval decided by a rule and one by a person
  When both are read back
  Then decided_by_kind records the distinction and the channel is named
```

## Verify commands

A1, A2 and A6: `cargo test -p conveyor-api --test golden_path --test claim_race --test approval_dual --test notifications --test sse_control --test channel_inbound`. A3, A4 and A6: `cargo test -p conveyor-server --test run_retry --test approval_expire --test andon --test delivery_retry`. A5: `rg -n 'setInterval' crates apps` is empty.

## Results

| Criterion | Result at the 2026-11-27 snapshot | Date | Status |
|---|---|---|---|
| A1 | no run recorded in the snapshot; the gate is the slice gate in `acceptance/programme/S06.toml` | 2026-11-27 | not run |
| A2 | no run recorded; the refusal is specified by `claim_race` | 2026-11-27 | not run |
| A3 | no run recorded; `run_retry` is the retry gate | 2026-11-27 | not run |
| A4 | no run recorded; `andon` is the refusal gate | 2026-11-27 | not run |
| A5 | the search is the recorded state of the code at the snapshot | 2026-11-27 | not run |
| A6 | no run recorded; `approval_dual` names the distinction | 2026-11-27 | not run |

## Status

Retrospective: the record claims the slice built (`meta.measured_status: built`) but carries no gate run at the snapshot, and the Phase-G review is `non_conformant` for that reason. The acceptance criteria are the contract the gate must meet; they are not claimed as passed.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #4 — S06 — one shared decision boundary; Telegram sender identity
  - #604 — bug: the multicast approval test times out at 10 s under full-suite load
  - #952 — programme: tranche 8 — S06d, S13, S19 packs, readiness and S13's workflow catalogue
  - #1197 — governance: the sole-holder waiver — a one-human tenant decides its own gates, recorded (S06)
  - #1198 — approvals: the sole-holder waiver is visible and settable in the app and the walk (S06 UI)
- This document's published page: `docs/design/docs/output-01a2282c-22ca-77d0-8f85-0382f0be5df7.html`.
