---
document_id: "01a2758a-523f-757a-9089-aa65887b9097"
version: 1
title: "User stories — Decision ladder (T2)"
project: "T2"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:33:44.992131+00:00"
---

# User stories — Decision ladder (T2)

## Personas

- **The programme administrator / policy author** — writes the platform `decision_policy` and the tenant `decision_policy_refinement`.
- **The approver** — decides at L3; their approval must read as the same record as a rule's.
- **The board member** — applies a draft through the gated `ladder.apply_draft` action.
- **The auditor** — reads every decision, whatever its rung, and re-derives it from its pins.
- **The laya tenant** — owns a `laya_inference_config`; the choice is asked in their own scope.
- **The delivery leads on T3, T5, T7, T13, T16** — consume the ladder's actions.

## Stories

- As a policy author, I want one `decision` record with rungs L0–L3, so that a rule, a laya choice and a human approval are comparable without a join.
- As a laya tenant, I want my choice asked under my own `laya_inference_config`, so that latency, confidence and provenance belong to my scope.
- As a programme administrator, I want to publish a versioned refinement that overrides a threshold, so that a threshold change needs no build or deploy.
- As an auditor, I want every decision to pin its policy, refinement and laya config versions, so that a superseded input cannot make the record unreproducible.
- As a board member, I want a generated draft to reach a card only through a gated action, so that generation cannot move work on its own.
- As a delivery lead on T3, T5, T7, T13 or T16, I want the ladder actions to exist, so that my routing, remedy, candidate, metering and job decisions start from a shared record.

## Scenarios

```gherkin
@verify=T2.1
Scenario: a rule, a laya decision and a human decision share one audit shape
Given one tenant with an L0 rule outcome, an L1 laya choice and an L3 human approval
When all three are recorded through ladder.evaluate and ladder.record
Then each row carries rung, policy, option-set version, answer, confidence, actor and latency, and only the values differ
```

```gherkin
@verify=T2.2
Scenario: a refinement changes a threshold without a code change
Given a platform policy at min_confidence 0.8 that refuses a 0.7 answer
When the tenant publishes an approved refinement at 0.5
Then the identical input is accepted and no code or deploy changed
```

```gherkin
@verify=T2.3
Scenario: every decision pins the refinement and laya config versions
Given a decision taken under refinement v1 and laya config v1
When v2 of each is published afterwards
Then the stored row still names v1/v1 and a write with any pin missing is refused
```

```gherkin
@verify=T2.4
Scenario: a generated draft does not compile into a transition
Given the GeneratedDraft result type and the card transition entry point
When a draft is offered where a Move is expected
Then it does not compile, proved by the compile_fail doctest
```

```gherkin
@verify=T2.5
Scenario: a stored draft cannot transition a card without its gate
Given a stored draft artefact
When an action tries to apply it to a card
Then the attempt is refused and the only accepted path is ladder.apply_draft behind an accepted L3 draft.apply gate, which leaves a decision record
```

## Verify

- T2.1 — `cargo test -p conveyor-actions --test decision_ladder a_rule_a_laya_and_a_human_decision_share_one_audit_shape`
- T2.2 — `cargo test -p conveyor-actions --test decision_ladder a_refinement_changes_a_threshold_without_a_code_change`
- T2.3 — `cargo test -p conveyor-actions --test decision_ladder every_decision_pins_the_refinement_and_laya_config_versions`
- T2.4 — `cargo test -p conveyor-domain --doc GeneratedDraft`
- T2.5 — `cargo test -p conveyor-actions --test decision_ladder a_generated_draft_cannot_transition_a_card`

## Links

- Plan: `docs/SPEC_V2.md` §7.1–§7.5, §12 T2; issue #73.

## Notes

Reconstructed for standard v4 on 2026-11-28 from #73's record and the delivered code. The issue's own `rbuild` route is retired; the test identities above are the ones it named.
