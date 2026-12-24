---
document_id: "01a27594-f57c-74d8-ba92-6693f90b47f8"
version: 1
title: "User stories — S06 Control Plane (retrospective, 2026-11-27)"
project: "S06"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:45:22.963699+00:00"
---

# User stories

## Personas

The tenant user works cards, runs and approvals; the operator watches the run queue and engages the andon; the approver decides in the cockpit and its decision shows the decider kind; the agent acts through the same action path and is distinguishable from a person.

## Stories

As a tenant user, I want one conditional claim per card with a monotonic fence, so that two workers never own the same card. As an approver, I want one `approvals.decide` path shared by web and Telegram, so that every decision records who decided and through which channel. As an operator, I want an andon that pauses the poller and refuses `runs.create`, so that an incident stops work without a second switch. As a tenant user, I want one message plus N delivery rows per notification with a bounded retry, so that a failed channel is retried and never silently dropped.

## Scenarios

```gherkin
@verify=s06-us-1
Scenario: a second claim on the same card is refused, not serialised
  Given a card claimed with a claim fence
  When a second worker claims it before the lease ends
  Then the claim is refused and the fence is unchanged

@verify=s06-us-2
Scenario: the dual-control approval decides once and records the decider kind
  Given an approval requiring two decisions
  When the first decision approves and the second approves
  Then the approval is approved once, and decided_by_kind distinguishes a rule from a person

@verify=s06-us-3
Scenario: engaging the andon refuses new runs
  Given the andon is engaged
  When a caller creates a run
  Then the run is refused and the poller is paused

@verify=s06-us-4
Scenario: a failed delivery is retried and the message is not duplicated
  Given a message with two delivery rows, one failing
  When the failing delivery is retried
  Then it is retried within the bound and the message row is not duplicated
```

## Verify

The scenarios are the slice gate in `acceptance/programme/S06.toml`: the six `conveyor-api` gate binaries (`golden_path`, `claim_race`, `approval_dual`, `notifications`, `sse_control`, `channel_inbound`) and the four `conveyor-server` ones (`run_retry`, `approval_expire`, `andon`, `delivery_retry`). At the 2026-11-27 snapshot no run is recorded; this rework reconstructs the lifecycle record and records that rather than claiming a pass.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #4 — S06 — one shared decision boundary; Telegram sender identity
  - #604 — bug: the multicast approval test times out at 10 s under full-suite load
  - #952 — programme: tranche 8 — S06d, S13, S19 packs, readiness and S13's workflow catalogue
  - #1197 — governance: the sole-holder waiver — a one-human tenant decides its own gates, recorded (S06)
  - #1198 — approvals: the sole-holder waiver is visible and settable in the app and the walk (S06 UI)
- This document's published page: `docs/design/docs/output-01a2282c-02b2-7258-b7b6-174d4c5e9e40.html`.

## Notes

- Scope: the stories of S06 — Control plane — claims, runs, approvals, andon, comms and notifications; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
