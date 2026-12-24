---
document_id: "01a2758a-5bb9-716f-810c-06c9642f82f4"
version: 1
title: "Definition of done — Decision ladder (T2)"
project: "T2"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:33:58.601590+00:00"
---

# Definition of done — Decision ladder (T2)

## Acceptance criteria

| Criterion | Evidence | Verify |
|---|---|---|
| T2.1 a rule, a laya decision and a human decision share one audit shape | #73 row: pass at `a2a47d1`; `crates/actions/tests/decision_ladder.rs` | `cargo test -p conveyor-actions --test decision_ladder a_rule_a_laya_and_a_human_decision_share_one_audit_shape` |
| T2.2 a refinement changes a threshold without a code change | pass at `a2a47d1`; gated `refinements.publish` in `crates/actions/src/ladder/mod.rs` | `cargo test -p conveyor-actions --test decision_ladder a_refinement_changes_a_threshold_without_a_code_change` |
| T2.3 every decision pins the refinement and laya config versions | pass at `a2a47d1`; `0086_ladder_laya_provenance.sql` | `cargo test -p conveyor-actions --test decision_ladder every_decision_pins_the_refinement_and_laya_config_versions` |
| T2.4 a generated draft does not compile into a transition | pass at `a2a47d1`; `compile_fail` doctest in `crates/domain/src/ladder.rs` | `cargo test -p conveyor-domain --doc GeneratedDraft` |
| T2.5 a stored draft cannot transition a card without its gate | pass at `a2a47d1`; `ladder.apply_draft` | `cargo test -p conveyor-actions --test decision_ladder a_generated_draft_cannot_transition_a_card` |

## Evidence at completion

#73 is closed; all five scenarios passed at `a2a47d1`, one row per scenario in the issue. The schema landed as `0046_decision_ladder.sql`, renumbered from the planned 0045 at merge, and the ladder's later slices added `0071_ladder_option_sets.sql`, `0086_ladder_laya_provenance.sql`, `0099_step_decisions.sql` and `0103_ladder_option_set_union.sql`. Open question 2 is resolved: the delivered actions are `ladder.prepare|evaluate|record|list|apply_draft`, `decision_policies.*`, `refinements.*` and `laya_configs.*`.

## Repo gate

The issue's gate named `rbuild --gate`; that route is retired (owner 2026-11-20). The local gate is non-compiling — `cargo fmt --all -- --check`, `cargo metadata --locked` and actionlint on changed workflows — and the compile/lint verdict comes from the repository's GitHub-hosted `preflight.yml` and the PR's CI. The migrations are numbered against the served sequence; the renumber from 0045 to 0046 is the collision handled at merge.

## Merge and closure

One PR `Closes #73` merged; #73 is closed; the seed reads T2 `status: closed` and `measured_status: built`. The lane is `issue/73-decision-ladder`.

## Links

- Plan `docs/SPEC_V2.md` §7.1–§7.5, §12 T2; #73; `seed/programme.json` T2.
