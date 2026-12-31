#!/usr/bin/env bash
# Issue #3140 — the declared T1/T2 rules enforced on their production paths.
#
# @verify=RULESP1.1 — a project inherits programme shared_config with locked keys kept.
# @verify=RULESP1.2 — project, binding, policy, budget and cadence production reads consume
#                     the resolved programme configuration.
# @verify=RULESP2.1 — trace links resolve architecture_contract, wbs_node and approval ends and
#                     trace_links.view walks the full chain requirement → evidence.
# @verify=RULESP2.2 — an ADM-phase card is refused 409 card_trace_link_required without a trace
#                     link, whether in an architecture project or under an ADM phase WBS node.
# @verify=RULESP3.1 — an INVEST criterion marked met without its rule evidence is refused 422
#                     work_package_dor_unmet (domain readiness and cards.spec_put).
# @verify=RULESP3.2 — a run starts only from a spec whose rule evidence is complete; the refusal
#                     names the criterion.
# @verify=RULESP4.1 — the default §7.3 decision policies and option sets are seeded in the
#                     repository seed and in a freshly seeded tenant.
# @verify=RULESP4.2 — request classification, project type, job routing, coach triage/remedy,
#                     severity and kata candidate selection are laya decisions recorded with
#                     pins; the fail policy is applied on low-confidence/unavailable answers.
# @verify=RULESP4.3 — the gate pre-check never skips laya: an unconfigured tenant is refused
#                     when a gate is named; a configured tenant records a pinned decision.
#
# The Rust proofs run in the PR's ci-public suite; this offline verifier asserts every scenario's
# proving test target, production hook, seed row and gate binding exists in the tree so a deleted
# proof cannot pass silently. No cargo, no database, no network.
#
# Usage: bash scripts/ci/tests/t1_t2_declared_rules.sh [RULESP1.1 ... RULESP4.3]
#   no argument runs all nine scenarios.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

runs() { [ -z "$only" ] || [ "$1" = "$only" ]; }

have_test() { # <scenario> <file> <fn-name>
  local scenario="$1" file="$2" name="$3"
  if [ ! -f "$file" ]; then
    bad "$scenario missing $file"
    return 1
  fi
  if grep -Eq "^[[:space:]]*(pub[[:space:]]+)?(async[[:space:]]+)?fn ${name}[[:space:]]*\(" "$file"; then
    ok "$scenario $file defines $name"
  else
    bad "$scenario $file does not define $name"
  fi
}

have_text() { # <scenario> <file> <literal>
  local scenario="$1" file="$2" needle="$3"
  if [ ! -f "$file" ]; then
    bad "$scenario missing $file"
    return 1
  fi
  if grep -Fq -- "$needle" "$file"; then
    ok "$scenario $file names $needle"
  else
    bad "$scenario $file does not name $needle"
  fi
}

have_not_text() { # <scenario> <file> <literal>
  local scenario="$1" file="$2" needle="$3"
  if [ ! -f "$file" ]; then
    bad "$scenario missing $file"
    return 1
  fi
  if grep -Fq -- "$needle" "$file"; then
    bad "$scenario $file still names $needle"
  else
    ok "$scenario $file no longer names $needle"
  fi
}

STORE_SHARED="crates/store/tests/programme_shared_config.rs"
STORE_PORTFOLIO="crates/store/src/portfolio.rs"
STORE_TRACE="crates/store/src/trace_link.rs"
STORE_TRACE_TEST="crates/store/tests/trace_chain_3140.rs"
ACTION_TRACE="crates/actions/src/governance/trace.rs"
ACTION_TRACE_VIEWS="crates/actions/src/governance/views.rs"
ACTION_CARDS="crates/actions/src/board/cards.rs"
ACTION_PROJECTS="crates/actions/src/board/projects.rs"
ACTION_RUN="crates/actions/src/control/run_create.rs"
ACTION_APPROVALS="crates/actions/src/control/approvals.rs"
ACTION_SPINE="crates/actions/src/spine/mod.rs"
ACTION_COACH="crates/actions/src/coach.rs"
ACTION_INCIDENTS="crates/actions/src/ops/incidents.rs"
ACTION_REQUESTS="crates/actions/src/governance/requests.rs"
ACTION_KATA="crates/actions/src/kata.rs"
ACTION_INTERNAL="crates/actions/src/executor/internal_agent.rs"
ACTION_DECISION="crates/actions/src/decision_case.rs"
SPEC_STORE="crates/store/src/work_package_spec.rs"
SPEC_ACTIONS="crates/actions/src/board/work_package_specs.rs"
SPEC_DOMAIN="crates/domain/src/work_package_spec.rs"
SEED_LADDER="crates/store/src/seed_ladder.rs"
SEED_DOCUMENT="seed/decision-policies.json"
SEED_RS="crates/store/src/seed.rs"
SEED_PROGRAMME="crates/store/src/seed_programme.rs"
T1_GATE="scripts/check-t1-spine-gate.py"
T2_GATE="scripts/check-t2-decision-ladder-gate.py"
TESTS="crates/actions/tests/t1_t2_declared_rules.rs"
RUNTIME_TESTS="crates/actions/tests/internal_agent_runtime.rs"

case "$only" in
  ""|RULESP1.1|RULESP1.2|RULESP2.1|RULESP2.2|RULESP3.1|RULESP3.2|RULESP4.1|RULESP4.2|RULESP4.3) ;;
  *) echo "t1_t2_declared_rules: unknown scenario: $only" >&2; exit 2 ;;
esac

gate_self_test() { # <scenario> <script> <needle>
  local scenario="$1" script="$2" needle="$3" out
  if ! out="$(python3 -I "$script" --self-test 2>&1)"; then
    bad "$scenario $script --self-test failed: $out"
    return 1
  fi
  case "$out" in
    *"$needle"*) ok "$scenario $script --self-test ($needle)" ;;
    *) bad "$scenario $script --self-test does not report $needle: $out" ;;
  esac
}

seed_document_check() {
  python3 -I - "$SEED_DOCUMENT" <<'PY'
import json
import sys

path = sys.argv[1]
try:
    with open(path, encoding="utf-8") as handle:
        doc = json.load(handle)
except OSError as error:
    print(f"FAIL: cannot read {path}: {error}")
    sys.exit(1)
cases = doc.get("cases")
assert isinstance(cases, list) and len(cases) == 7, f"expected seven §7.3 cases, got {cases!r}"
expected = {
    "request.classify",
    "project.type",
    "job.route",
    "coach.triage",
    "coach.remedy",
    "ops.incident",
    "gate.precheck",
    "kata.candidate",
}
policies = [policy for case in cases for policy in case.get("policies", [])]
kinds = {policy.get("kind") for policy in policies}
assert kinds == expected, f"seed kinds {sorted(kinds)} != {sorted(expected)}"
for policy in policies:
    kind = policy.get("kind")
    assert isinstance(policy.get("threshold"), (int, float)), f"{kind}: no threshold"
    assert 0.0 <= policy["threshold"] <= 1.0, f"{kind}: threshold out of range"
    assert policy.get("fail_policy") in ("closed", "open"), f"{kind}: fail_policy"
    assert policy.get("action") in ("handover", "block", "annotate"), f"{kind}: action"
    options = policy.get("options", [])
    assert 2 <= len(options) <= 255, f"{kind}: option set size {len(options)}"
    keys = [option.get("key") for option in options]
    assert len(set(keys)) == len(keys), f"{kind}: duplicate option keys"
by_kind = {policy["kind"]: policy for policy in policies}
assert by_kind["request.classify"]["fail_policy"] == "open"
assert by_kind["project.type"]["fail_policy"] == "closed"
assert by_kind["job.route"]["fail_policy"] == "closed"
assert by_kind["coach.triage"]["fail_policy"] == "open"
assert by_kind["coach.remedy"]["fail_policy"] == "open"
assert by_kind["ops.incident"]["fail_policy"] == "closed"
assert by_kind["gate.precheck"]["fail_policy"] == "closed"
assert by_kind["kata.candidate"]["fail_policy"] == "open"
assert "laya_config" in doc and doc["laya_config"].get("model_ref")
print("ok: seed/decision-policies.json carries the seven cases, eight policies, option sets and fail policies")
PY
  if [ "$?" -ne 0 ]; then
    bad "RULESP4.1 seed/decision-policies.json does not carry the default §7.3 policies"
  fi
}

if runs RULESP1.1 || runs RULESP4.1; then
  gate_self_test "RULESP1.1" "$T1_GATE" "clauses" || true
fi
if runs RULESP2.1 || runs RULESP4.2 || runs RULESP4.3; then
  gate_self_test "RULESP4.2" "$T2_GATE" "clauses" || true
fi

# ── P1 — programme shared_config inheritance consumed in production ────────────────────────
if runs RULESP1.1; then
  have_test RULESP1.1 "$STORE_SHARED" "a_production_read_resolves_the_project_config_and_keeps_locked_keys" || true
  have_text RULESP1.1 "$STORE_SHARED" "the locked programme value wins" || true
  have_text RULESP1.1 "$STORE_SHARED" "an unlocked key takes the project override" || true
  have_text RULESP1.1 "$STORE_SHARED" "resolved[\"locked\"]" || true
  have_text RULESP1.1 "$STORE_PORTFOLIO" "pub fn resolve_shared_config" || true
  have_text RULESP1.1 "$STORE_PORTFOLIO" "effective_project_config_tx" || true
  have_test RULESP1.1 "$TESTS" "programme_shared_config_is_consumed_on_project_binding_policy_budget_and_cadence_paths" || true
  have_text RULESP1.1 "$TESTS" '"locked": ["pi_length_weeks", "budget"]' || true
fi

if runs RULESP1.2; then
  have_test RULESP1.2 "$TESTS" "programme_shared_config_is_consumed_on_project_binding_policy_budget_and_cadence_paths" || true
  have_text RULESP1.2 "$STORE_PORTFOLIO" "pub async fn project_effective_config_tx" || true
  have_text RULESP1.2 "$STORE_PORTFOLIO" "pub async fn binding_effective_config_tx" || true
  have_text RULESP1.2 "$STORE_PORTFOLIO" "pub async fn policy_effective_config_tx" || true
  have_text RULESP1.2 "$STORE_PORTFOLIO" "pub async fn budget_effective_config_tx" || true
  have_text RULESP1.2 "$STORE_PORTFOLIO" "pub async fn cadence_effective_config_tx" || true
  have_text RULESP1.2 "$STORE_PORTFOLIO" "resolve_shared_config(&programme_config, &overrides)" || true
  have_text RULESP1.2 "$ACTION_PROJECTS" "project_effective_config_tx" || true
  have_text RULESP1.2 "$ACTION_PROJECTS" "budget_effective_config_tx" || true
  have_text RULESP1.2 "$ACTION_RUN" "binding_effective_config_tx" || true
  have_text RULESP1.2 "$ACTION_APPROVALS" "policy_effective_config_tx" || true
  have_text RULESP1.2 "$ACTION_SPINE" "cadence_effective_config_tx" || true
  have_text RULESP1.2 "$TESTS" '["values"]["binding"]' || true
  have_text RULESP1.2 "$TESTS" '"required_decisions"' || true
fi

# ── P2 — the §8.5 trace chain spans contract, WBS and approval ends ─────────────────────────
if runs RULESP2.1; then
  have_test RULESP2.1 "$STORE_TRACE_TEST" "the_trace_view_walks_the_full_chain_from_requirement_to_evidence" || true
  have_text RULESP2.1 "$STORE_TRACE" "pub const END_TYPES: [&str; 21]" || true
  have_text RULESP2.1 "$STORE_TRACE" '"architecture_contract" => Some("architecture_contract")' || true
  have_text RULESP2.1 "$STORE_TRACE" '"wbs_node" => Some("wbs_node")' || true
  have_text RULESP2.1 "$STORE_TRACE" '"approval" => Some("approval")' || true
  have_text RULESP2.1 "$STORE_TRACE" "WITH RECURSIVE reachable" || true
  have_text RULESP2.1 "$STORE_TRACE" "pub nodes: Vec<TraceViewNode>" || true
  have_text RULESP2.1 "$ACTION_TRACE_VIEWS" "pub struct TraceViewNodeOut" || true
  have_text RULESP2.1 "$ACTION_TRACE" "TraceViewNodeOut" || true
  have_text RULESP2.1 "$STORE_TRACE_TEST" 'has_node("architecture_contract"' || true
  have_text RULESP2.1 "$STORE_TRACE_TEST" 'has_node("wbs_node"' || true
  have_text RULESP2.1 "$STORE_TRACE_TEST" 'has_node("approval"' || true
  have_text RULESP2.1 "$STORE_TRACE_TEST" "insert_trace_link_tx" || true
  have_text RULESP2.1 "$STORE_TRACE_TEST" "TraceRoot::Requirement" || true
  have_text RULESP2.1 "$STORE_TRACE_TEST" "view_trace_tx" || true
  have_text RULESP2.1 "$STORE_TRACE_TEST" "view.evidence" || true
fi

if runs RULESP2.2; then
  have_test RULESP2.2 "$TESTS" "an_adm_phase_card_is_born_traced_under_a_wbs_phase_node" || true
  have_text RULESP2.2 "$ACTION_CARDS" "wbs_node_under_adm_phase_tx" || true
  have_text RULESP2.2 "$ACTION_CARDS" "meta->>'phase_code'" || true
  have_text RULESP2.2 "$ACTION_CARDS" '"card_trace_link_required"' || true
  have_text RULESP2.2 "$ACTION_CARDS" '"card_trace_link_unapproved"' || true
  have_text RULESP2.2 "$ACTION_CARDS" '"wbs_node_id"' || true
  have_text RULESP2.2 "$ACTION_CARDS" "architecture_artifact" || true
  have_text RULESP2.2 "$ACTION_CARDS" "architecture_contract" || true
  have_text RULESP2.2 "$ACTION_CARDS" "status.as_deref() != Some(\"approved\")" || true
  have_text RULESP2.2 "$ACTION_CARDS" "status.as_deref() != Some(\"live\")" || true
  have_text RULESP2.2 "$TESTS" "wbs_node_id" || true
  have_text RULESP2.2 "$TESTS" "phase_code" || true
  have_text RULESP2.2 "$TESTS" "approved_requirement" || true
  have_text RULESP2.2 "$TESTS" "trace_link" || true
fi

# ── P3 — app-side INVEST DoR validates the rule evidence ────────────────────────────────────
if runs RULESP3.1; then
  have_test RULESP3.1 "$SPEC_DOMAIN" "an_invest_criterion_marked_met_without_its_rule_evidence_is_refused" || true
  have_test RULESP3.1 "$TESTS" "cards_spec_put_refuses_met_true_criteria_without_rule_evidence" || true
  have_text RULESP3.1 "$SPEC_DOMAIN" "fn check_independent_evidence" || true
  have_text RULESP3.1 "$SPEC_DOMAIN" "fn check_valuable_evidence" || true
  have_text RULESP3.1 "$SPEC_DOMAIN" "fn check_estimable_evidence" || true
  have_text RULESP3.1 "$SPEC_DOMAIN" "names an open blocked-by" || true
  have_text RULESP3.1 "$SPEC_DOMAIN" "names no benefit" || true
  have_text RULESP3.1 "$SPEC_DOMAIN" "names no baseline" || true
  have_text RULESP3.1 "$SPEC_DOMAIN" "names no files" || true
  have_text RULESP3.1 "$SPEC_ACTIONS" "readiness(&spec_in.dor)" || true
  have_text RULESP3.1 "$SPEC_ACTIONS" '"work_package_dor_unmet"' || true
  have_text RULESP3.1 "$TESTS" "cards.spec_put" || true
  have_text RULESP3.1 "$TESTS" '"independent"' || true
  have_text RULESP3.1 "$TESTS" '"estimable"' || true
  have_text RULESP3.1 "$TESTS" '"valuable"' || true
  have_text RULESP3.1 "$TESTS" "detail.contains(criterion)" || true
fi

if runs RULESP3.2; then
  have_test RULESP3.2 "$TESTS" "a_run_starts_only_from_a_spec_whose_rule_evidence_is_complete" || true
  have_text RULESP3.2 "$ACTION_RUN" "assert_work_package_ready_tx" || true
  have_text RULESP3.2 "$ACTION_RUN" "readiness(&spec.dor)" || true
  have_text RULESP3.2 "$ACTION_RUN" '"work_package_dor_unmet"' || true
  have_text RULESP3.2 "$TESTS" "store::work_package_spec::upsert_tx" || true
  have_text RULESP3.2 "$TESTS" "runs.create" || true
  have_text RULESP3.2 "$TESTS" "detail.contains(criterion)" || true
fi

# ── P4 — mandatory laya decisions under seeded default policies ─────────────────────────────
if runs RULESP4.1; then
  have_test RULESP4.1 "$TESTS" "the_seeded_default_decision_policies_exist_for_freshly_seeded_tenants" || true
  seed_document_check || true
  have_text RULESP4.1 "$SEED_LADDER" "DECISION_POLICIES_EXPORT" || true
  have_text RULESP4.1 "$SEED_LADDER" "seed_decision_policies_tx" || true
  have_text RULESP4.1 "$SEED_LADDER" "insert_option_set_tx" || true
  have_text RULESP4.1 "$SEED_LADDER" "publish_option_set_tx" || true
  have_text RULESP4.1 "$SEED_LADDER" "insert_policy_tx" || true
  have_text RULESP4.1 "$SEED_LADDER" "insert_laya_config_tx" || true
  have_text RULESP4.1 "$SEED_RS" "seed_decision_policies" || true
  have_text RULESP4.1 "$SEED_PROGRAMME" "seed_decision_policies_tx" || true
  have_text RULESP4.1 "$TESTS" "install_tenant_catalogue" || true
  have_text RULESP4.1 "$TESTS" "decision_policies_export" || true
fi

if runs RULESP4.2; then
  have_test RULESP4.2 "$TESTS" "mandatory_decisions_are_made_by_laya_and_recorded_on_the_decision_ladder" || true
  have_test RULESP4.2 "$TESTS" "a_low_confidence_decision_is_handed_to_a_person" || true
  have_test RULESP4.2 "$TESTS" "an_unavailable_project_type_decision_is_an_error_not_a_question" || true
  have_text RULESP4.2 "$ACTION_DECISION" "pub async fn decide" || true
  have_text RULESP4.2 "$ACTION_DECISION" "ladder.prepare" || true
  have_text RULESP4.2 "$ACTION_DECISION" "laya.classify" || true
  have_text RULESP4.2 "$ACTION_DECISION" "ladder.evaluate" || true
  have_text RULESP4.2 "$ACTION_DECISION" "policy_version" || true
  have_text RULESP4.2 "$ACTION_DECISION" "refinement_version" || true
  have_text RULESP4.2 "$ACTION_DECISION" "laya_config_version" || true
  have_text RULESP4.2 "$ACTION_DECISION" "option_set_version" || true
  have_text RULESP4.2 "$ACTION_REQUESTS" '"request.classify"' || true
  have_text RULESP4.2 "$ACTION_PROJECTS" '"project.type"' || true
  have_not_text RULESP4.2 "$ACTION_PROJECTS" "let haystack = intent.to_lowercase();" || true
  have_not_text RULESP4.2 "$ACTION_PROJECTS" "haystack.contains(needle)" || true
  have_text RULESP4.2 "$ACTION_RUN" '"job.route"' || true
  have_text RULESP4.2 "$ACTION_COACH" '"coach.triage"' || true
  have_text RULESP4.2 "$ACTION_COACH" '"coach.remedy"' || true
  have_text RULESP4.2 "$ACTION_INCIDENTS" "INCIDENT_POLICY_KIND" || true
  have_text RULESP4.2 "$ACTION_INCIDENTS" "decide_severity_tx" || true
  have_text RULESP4.2 "$ACTION_KATA" '"kata.candidate"' || true
  for kind in request.classify project.type job.route coach.triage coach.remedy ops.incident kata.candidate; do
    have_text RULESP4.2 "$TESTS" "\"$kind\"" || true
  done
  have_text RULESP4.2 "$TESTS" "assert_laya_decision" || true
  have_text RULESP4.2 "$TESTS" '"coach.remedy", "note"' || true
  have_text RULESP4.2 "$TESTS" "fail_policy=closed" || true
  have_text RULESP4.2 "$TESTS" "project.clarify" || true
  have_text RULESP4.2 "$TESTS" "gate_unavailable" || true
  have_text RULESP4.2 "$TESTS" '"unavailable"' || true
  have_text RULESP4.2 "$T2_GATE" "mandatory_decisions_are_made_by_laya_and_recorded_on_the_decision_ladder" || true
  have_text RULESP4.2 "$T2_GATE" "a_low_confidence_decision_is_handed_to_a_person" || true
  have_text RULESP4.2 "$T2_GATE" "an_unavailable_project_type_decision_is_an_error_not_a_question" || true
fi

if runs RULESP4.3; then
  have_test RULESP4.3 "$RUNTIME_TESTS" "no_policy_refuses_the_named_gate_precheck_instead_of_skipping_it" || true
  have_test RULESP4.3 "$RUNTIME_TESTS" "a_configured_gate_precheck_records_a_laya_decision_with_its_pins" || true
  have_text RULESP4.3 "$ACTION_INTERNAL" '"gate.precheck"' || true
  have_text RULESP4.3 "$ACTION_INTERNAL" "gate_unavailable" || true
  have_text RULESP4.3 "$ACTION_INTERNAL" "policy_missing" || true
  have_text RULESP4.3 "$ACTION_INTERNAL" "no effective gate.precheck policy exists for the named gate" || true
  have_text RULESP4.3 "$ACTION_DECISION" "gate_unavailable" || true
  have_text RULESP4.3 "$RUNTIME_TESTS" "capability_ready" || true
  have_text RULESP4.3 "$RUNTIME_TESTS" "policy_version" || true
  have_text RULESP4.3 "$RUNTIME_TESTS" "refinement_version" || true
  have_text RULESP4.3 "$RUNTIME_TESTS" "laya_config_version" || true
  have_text RULESP4.3 "$T2_GATE" "a_configured_gate_precheck_records_a_laya_decision_with_its_pins" || true
fi

if [ "$fail" -ne 0 ]; then
  echo "t1_t2_declared_rules: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "t1_t2_declared_rules: $only ok"
else
  echo "t1_t2_declared_rules: all 9 scenarios ok"
fi
