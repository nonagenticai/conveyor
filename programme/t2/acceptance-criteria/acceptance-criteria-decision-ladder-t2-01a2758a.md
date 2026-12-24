---
document_id: "01a2758a-5b63-75d4-a37c-04c6238f530f"
version: 1
title: "Acceptance criteria — Decision ladder (T2)"
project: "T2"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:33:58.521591+00:00"
---

# Acceptance criteria — Decision ladder (T2)

## Scenarios

```gherkin
@verify=T2.1
Scenario: a rule, a laya decision and a human decision share one audit shape
Given one tenant with an L0 rule outcome, an L1 laya choice and an L3 human approval
When all three are recorded
Then each projects the same columns — rung, policy, option-set version, answer, confidence, actor, latency — with only the values differing
```

```gherkin
@verify=T2.2
Scenario: a refinement changes a threshold without a code change
Given a platform policy at min_confidence 0.8 that refuses a 0.7 answer
When the tenant publishes an approved refinement at 0.5
Then the identical input is accepted and no code changed
```

```gherkin
@verify=T2.3
Scenario: every decision pins the refinement and laya config versions
Given a decision taken under refinement v1 and laya config v1
When v2 of each is published
Then the stored row still names v1/v1 and a write with any pin missing is refused
```

```gherkin
@verify=T2.4
Scenario: a generated draft does not compile into a transition
Given the card transition entry point and the GeneratedDraft type
When a draft is offered where a transition input is expected
Then it does not compile, proved by the compile_fail doctest
```

```gherkin
@verify=T2.5
Scenario: a stored draft cannot transition a card
Given a stored draft artefact
When an action tries to apply it to a card
Then the attempt is refused and the only accepted path is the gated ladder.apply_draft action that leaves a decision record
```

## Verify commands

- T2.1 — `cargo test -p conveyor-actions --test decision_ladder a_rule_a_laya_and_a_human_decision_share_one_audit_shape`
- T2.2 — `cargo test -p conveyor-actions --test decision_ladder a_refinement_changes_a_threshold_without_a_code_change`
- T2.3 — `cargo test -p conveyor-actions --test decision_ladder every_decision_pins_the_refinement_and_laya_config_versions`
- T2.4 — `cargo test -p conveyor-domain --doc GeneratedDraft`
- T2.5 — `cargo test -p conveyor-actions --test decision_ladder a_generated_draft_cannot_transition_a_card`

## Results

All five scenarios passed at `a2a47d1`, one row per scenario in #73's evidence table. The tree carries them: `crates/actions/tests/decision_ladder.rs` holds the four integration tests and `crates/domain/src/ladder.rs` holds the `compile_fail` doctest on `GeneratedDraft`. The schema landed as `0046_decision_ladder.sql`, renumbered from the planned 0045 at merge, with the ladder's later slices adding `0071_ladder_option_sets.sql`, `0086_ladder_laya_provenance.sql`, `0099_step_decisions.sql` and `0103_ladder_option_set_union.sql`. The actions live in `crates/actions/src/ladder/mod.rs`: `ladder.prepare|evaluate|record|list|apply_draft`, `decision_policies.create|update|list`, `refinements.publish|list`, `laya_configs.create|list` — open question 2 resolved in favour of the `ladder.*` split. The laya client landed with signed requests: a forged key is refused and a tampered request does not verify. P3.1's wire replay under the pins stays the laya client's slice; slice 1 evaluates an injected confidence.

## Status

met — #73 is closed with all five scenarios passing at `a2a47d1`; the tests and the migration set are in the tree. There is no local Rust compile gate (rbuild retired 2026-11-20); a re-run goes through the repository's preflight.

## Links

- Plan §7.1–§7.5, §12 T2; #73; `seed/programme.json` T2 gate.
