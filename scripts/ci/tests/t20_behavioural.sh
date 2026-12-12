#!/usr/bin/env bash
# T20's five behavioural groups — the runnable commands behind
# acceptance/programme/T20.toml's command checks.
#
# Each group names the exact test targets that docs/evidence/rework/T20.json (delivered by
# #2229) recorded as NOT-RUN with "cargo is withheld on this box". The gate row is this
# command; the manifest asks the verifier to run it, so a group can no longer be silently
# absent from the record.
#
# `--no-tests=fail` is load-bearing: a renamed or deleted test is a red group, never a green
# run over zero tests. The database is the ephemeral one the suite's harness expects
# (`TEST_DATABASE_URL`, a SUPERUSER URL) — CI's checks job and the acceptance harness export
# the same variables; the local run uses the same route.
#
# Usage: bash scripts/ci/tests/t20_behavioural.sh <group>
#   chart-projections | escalation | one-accountable | sole-holder | benefit-accountable-seat
set -euo pipefail

group="${1:-}"
cd "$(git rev-parse --show-toplevel)"

nextest=(cargo nextest run --no-tests=fail --color never --locked)

case "$group" in
  chart-projections)
    # crates/actions/tests/positions.rs — the chain and the chart are one graph; the chart
    # carries the RACI overlay. The web proof apps/web/e2e/org-chart.spec.ts is the web-gate's
    # and is named as a NOT-RUN in the record, not claimed here.
    "${nextest[@]}" -p conveyor-actions --test positions \
      -E 'test(the_chain_and_the_chart_read_the_same_graph) | test(the_chart_carries_the_raci_overlay_of_its_scope)'
    ;;
  escalation)
    # crates/actions/tests/positions.rs — accept resolves to the lowest ancestor holding the
    # class, refuses no_authority_in_chain, and a lapsed delegation or a vacant seat stops
    # resolving while a withhold beats a delegation and a live delegation resolves.
    "${nextest[@]}" -p conveyor-actions --test positions \
      -E 'test(escalation_lands_on_the_lowest_holder) | test(no_holder_in_the_chain_refuses) | test(a_lapsed_delegation_is_ignored_by_the_escalation) | test(a_vacant_seat_cannot_decide_on_the_escalation_path) | test(a_closed_ancestor_does_not_hold_the_class) | test(a_withhold_beats_a_delegation_at_escalation) | test(a_live_delegation_resolves_the_escalation)'
    ;;
  one-accountable)
    # a second A is refused and one seat is never both R and A — at the action and at the
    # store's partial unique index — and the implementer cannot be the accountable.
    "${nextest[@]}" -p conveyor-actions --test raci \
      -E 'test(a_second_accountable_is_refused) | test(one_holder_as_accountable_and_responsible_is_refused) | test(the_implementer_cannot_be_the_accountable)'
    "${nextest[@]}" -p conveyor-store --test raci_graph \
      -E 'test(a_second_accountable_is_refused) | test(a_vacant_accountable_never_collides) | test(one_holder_cannot_be_both) | test(the_implementer_cannot_be_the_accountable)'
    "${nextest[@]}" -p conveyor-actions --test development_project \
      -E 'test(the_implementer_cannot_decide_its_own_merge_gate)'
    ;;
  sole-holder)
    # one active human member may carry R and A on two seats; one seat as both letters stays
    # refused; the waiver round-trips and the sole holder may decide its own gates.
    "${nextest[@]}" -p conveyor-actions --test raci \
      -E 'test(a_one_human_tenant_completes_a_subject_with_two_seats) | test(one_seat_is_never_both_letters_in_a_one_human_tenant) | test(the_sole_member_may_account_for_the_project_they_implement)'
    "${nextest[@]}" -p conveyor-actions --test approval_policies \
      -E 'test(the_sole_holder_waiver_round_trip)'
    "${nextest[@]}" -p conveyor-actions --test development_project \
      -E 'test(the_sole_holder_implementer_decides_its_own_merge_gate)'
    "${nextest[@]}" -p conveyor-api --test pm_self_approval \
      -E 'test(the_sole_holder_decides_its_own_charter_gate)'
    ;;
  benefit-accountable-seat)
    # a benefit resolves to its accountable seat through the RACI A or the change chain's
    # approve class; vacancies, an empty chain and disagreeing roots refuse or name the class.
    "${nextest[@]}" -p conveyor-actions --test benefits_accountability \
      -E 'test(the_raci_accountable_wins) | test(the_programmes_accountable_serves_a_project_with_none) | test(the_chain_escalates_to_the_lowest_ancestor_holding_approve) | test(the_change_chain_seat_itself_answers_when_it_holds_approve) | test(a_one_human_tenant_resolves_and_never_refuses) | test(an_empty_chain_names_the_class_and_its_root) | test(a_resolved_vacant_accountable_seat_is_refused) | test(a_resolved_vacant_chain_seat_is_refused) | test(several_chain_roots_that_disagree_are_ambiguous) | test(several_roots_that_agree_resolve_once)'
    "${nextest[@]}" -p conveyor-api --test organisation_loop \
      -E 'test(architecture_and_benefits_acceptance)'
    ;;
  *)
    echo "usage: $0 chart-projections|escalation|one-accountable|sole-holder|benefit-accountable-seat" >&2
    exit 2
    ;;
esac
