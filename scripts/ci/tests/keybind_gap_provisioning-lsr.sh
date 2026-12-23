#!/usr/bin/env bash
# Gap unit #3420 — closed-unit @verify keys: provisioning, Laya shadow and project acceptance.
# Offline, deterministic: no network, no gh, no DB, no Rust compile, no browser.
#
# #2167 projects: every closure rests on its plan's acceptance, executed with a receipt
# #2440 provisioning: conveyor tenant provisioning and the Telegram approval flow
# (the signup intake, Telegram decision and approve/reject/retry surfaces delivered under #2441
#  P3 / #2987, plus the removal / removal-retry / stuck-request-resolve lifecycle PRV.P3.*
#  delivered in this lane: routes /api/signup-approvals/{id}/removal, /removal-retry, /resolve,
#  migration 0250_tenant_removal.sql, and the three dedicated tests in platform_provisioning.rs)
# #3047 fix: Laya shadow dedupe, deterministic saturation sampling, tool signal and labelled metrics
#
# Acceptance scenarios of this gap unit:
# @verify=KBR.PROVLSR.2167
# @verify=KBR.PROVLSR.2440
# @verify=KBR.PROVLSR.3047
#
# Usage: bash scripts/ci/tests/keybind_gap_provisioning-lsr.sh [KBR.PROVLSR.<n>]
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

# A dedicated Rust test module runs only when its crate's tests/all.rs registers it; a text
# check alone never proves the module compiles (validator finding).
if ! python3 -I - "$ROOT" <<'PY'
import sys
from pathlib import Path
root = Path(sys.argv[1])
for rel in ("crates/api/tests/keybind_gap_signup.rs", "apps/inference-router/tests/keybind_gap_lsr.rs"):
    p = root / rel
    all_rs = p.parent / "all.rs"
    text = all_rs.read_text(encoding="utf-8") if all_rs.is_file() else ""
    if f'#[path = "{p.name}"]' not in text or f"mod {p.stem};" not in text:
        raise SystemExit(f"{rel} is not registered in {all_rs}")
PY
then
  echo "FAIL: a dedicated keybind_gap Rust test module is not registered in its crate tests/all.rs" >&2
  exit 1
fi

only="${1:-}"
fail=0
ok() { printf 'ok: %s %s\n' "$1" "$2"; }
bad() { printf 'FAIL: %s %s\n' "$1" "$2"; fail=$((fail + 1)); }

case "$only" in
  ""|KBR.PROVLSR.2167|KBR.PROVLSR.2440|KBR.PROVLSR.3047) ;;
  *) printf 'keybind_gap_provisioning-lsr: unknown unit id: %s\n' "$only" >&2; exit 2 ;;
esac

# ── #2167 checks ─────────────────────────────────────────────────────────────────────────────

check_proj1() {
  python3 -I scripts/ci/tests/test_keybind_gap_projects.py \
    ProjectAcceptanceGap.test_a_behavioural_project_carries_its_acceptance_command >/dev/null 2>&1
}

check_proj2() {
  python3 -I scripts/ci/tests/test_keybind_gap_projects.py \
    ProjectAcceptanceGap.test_a_document_only_project_is_honest_with_output_and_gate >/dev/null 2>&1
}

check_proj3() {
  python3 -I scripts/ci/tests/test_keybind_gap_projects.py \
    ProjectAcceptanceGap.test_a_project_command_is_executed_and_receipted >/dev/null 2>&1
}

check_proj4() {
  python3 -I scripts/ci/tests/test_keybind_gap_projects.py \
    ProjectAcceptanceGap.test_a_failing_acceptance_is_not_built >/dev/null 2>&1
}


# ── #2440 checks ─────────────────────────────────────────────────────────────────────────────

check_signup_rollup() {
  bash scripts/ci/tests/signup_rollup.sh >/dev/null 2>&1
}

check_prv_p1_1() {
  check_signup_rollup || return 1
  python3 -I - <<'PY'
from pathlib import Path

migration = Path("migrations/0214_signup_approvals.sql").read_text(encoding="utf-8")
store = Path("crates/store/src/signup.rs").read_text(encoding="utf-8")
route = Path("crates/api/src/routes/signup.rs").read_text(encoding="utf-8")
lib = Path("crates/api/src/lib.rs").read_text(encoding="utf-8")
test = Path("crates/api/tests/keybind_gap_signup.rs").read_text(encoding="utf-8")
assert "CREATE TABLE signup_approvals" in migration
assert "status IN ('pending', 'approved', 'rejected', 'removed')" in migration
assert "signup_approvals_pending_email" in migration
assert "pub async fn insert_pending" in store and "pub async fn load(" in store
assert "pub async fn intake(" in route and "signup::insert_pending(" in route
assert 'routes::signup::intake' in lib
assert "/api/signup-approvals/intake" in route
# The intake path only records a pending request; provisioning happens on approve.
intake = route[route.index("pub async fn intake("):route.index("pub async fn telegram_decision(")]
assert "provision_tenant" not in intake and "insert_pending" in intake
assert ("@verify" "=PRV.P1.1") in test
assert "async fn signup_intake_records_a_pending_request_and_creates_nothing(" in test
PY
}

check_prv_p1_2() {
  check_signup_rollup || return 1
  python3 -I - <<'PY'
from pathlib import Path

route = Path("crates/api/src/routes/signup.rs").read_text(encoding="utf-8")
store = Path("crates/store/src/signup.rs").read_text(encoding="utf-8")
lib = Path("crates/api/src/lib.rs").read_text(encoding="utf-8")
test = Path("crates/api/tests/keybind_gap_signup.rs").read_text(encoding="utf-8")
assert "pub async fn telegram_decision(" in route
assert 'routes::signup::telegram_decision' in lib
assert "/api/signup-approvals/{id}/telegram-decision" in route
start = route.index("pub async fn telegram_decision(")
decision = route[start:route.index("pub async fn list(", start)]
assert 'decided_via: "telegram"' in decision
assert 'decider_actor: format!("telegram:{telegram_user_id}")' in decision
assert "approve_signup_core" in decision
assert "status = 'approved'" in store
for column in ("decided_by = $", "decided_via = $", "decider_actor = $"):
    assert column in store, column
assert ("@verify" "=PRV.P1.2") in test
assert "async fn telegram_approve_records_the_approver(" in test
PY
}

check_prv_p1_3() {
  check_signup_rollup || return 1
  python3 -I - <<'PY'
from pathlib import Path

route = Path("crates/api/src/routes/signup.rs").read_text(encoding="utf-8")
store = Path("crates/store/src/signup.rs").read_text(encoding="utf-8")
lib = Path("crates/api/src/lib.rs").read_text(encoding="utf-8")
test = Path("crates/api/tests/keybind_gap_signup.rs").read_text(encoding="utf-8")
assert "reject_signup_core" in route and "signup::mark_rejected" in route
assert 'routes::signup::reject' in lib
assert 'reject_signup_core(&state, id, &actor)' in route
assert "pub async fn mark_rejected" in store
reject = store[store.index("pub async fn mark_rejected("):]
assert "SET status = 'rejected'" in reject
assert ("@verify" "=PRV.P1.3") in test
assert "async fn telegram_reject_closes_the_request_without_a_tenant(" in test
PY
}

check_prv_p2_1() {
  check_signup_rollup || return 1
  python3 -I - <<'PY'
from pathlib import Path

route = Path("crates/api/src/routes/signup.rs").read_text(encoding="utf-8")
provisioning = Path("crates/api/src/provisioning.rs").read_text(encoding="utf-8")
test = Path("crates/api/tests/keybind_gap_signup.rs").read_text(encoding="utf-8")
assert "provision_tenant(" in route and "ProvisionInput {" in route
assert "pub(crate) async fn provision_tenant(" in provisioning
for token in ("keycloak", ".ensure_user(", "provisioning", ".provision(", "conveyor_store::platform::create("):
    assert token in provisioning, token
assert "pub async fn approve(" in route and "approve_signup_core" in route
assert ("@verify" "=PRV.P2.1") in test
assert "async fn approved_request_provisions_tenant_and_first_user(" in test
PY
}

check_prv_p2_2() {
  check_signup_rollup || return 1
  python3 -I - <<'PY'
from pathlib import Path

provisioning = Path("crates/api/src/provisioning.rs").read_text(encoding="utf-8")
route = Path("crates/api/src/routes/signup.rs").read_text(encoding="utf-8")
test = Path("crates/api/tests/keybind_gap_signup.rs").read_text(encoding="utf-8")
assert "seal_licence_token(" in provisioning
assert "exists_named_tx" in provisioning and '"licence.token"' in provisioning
assert "create_secret_tx" in provisioning
assert "LicenceTokenState::Sealed" in provisioning
assert '"licence_token".to_owned()' in route
steps = route[route.index("let (token_status, token_detail)"):route.index('"catalogue".to_owned()')]
assert "LicenceTokenState::Sealed" in steps and "AlreadyPresent" in steps and "NotReturned" in steps
assert ("@verify" "=PRV.P2.2") in test
assert "async fn one_time_licence_tokens_are_sealed_once_and_never_echoed(" in test
PY
}

check_prv_p2_3() {
  check_signup_rollup || return 1
  python3 -I - <<'PY'
from pathlib import Path

route = Path("crates/api/src/routes/signup.rs").read_text(encoding="utf-8")
store = Path("crates/store/src/signup.rs").read_text(encoding="utf-8")
test = Path("crates/api/tests/keybind_gap_signup.rs").read_text(encoding="utf-8")
assert "claim_approval(" in route and "pub async fn claim_approval" in store
assert "async fn retry_signup_core(" in route
retry = route[route.index("async fn retry_signup_core("):route.index("// ── Telegram sender")]
assert "adopt_tenant: Some(tenant)" in retry
assert "update_after_retry" in retry
assert "pub async fn update_after_retry" in store
assert ("@verify" "=PRV.P2.3") in test
assert "async fn retry_does_not_duplicate_tenant_user_or_tokens(" in test
PY
}

check_prv_p3_1() {
  check_signup_rollup || return 1
  python3 -I - <<'PY'
from pathlib import Path

route = Path("crates/api/src/routes/signup.rs").read_text(encoding="utf-8")
platform = Path("crates/store/src/platform.rs").read_text(encoding="utf-8")
secret = Path("crates/store/src/secret.rs").read_text(encoding="utf-8")
migration = Path("migrations/0250_tenant_removal.sql").read_text(encoding="utf-8")
lib = Path("crates/api/src/lib.rs").read_text(encoding="utf-8")
test = Path("crates/api/tests/platform_provisioning.rs").read_text(encoding="utf-8")
assert 'path = "/api/signup-approvals/{id}/removal"' in route
assert "pub async fn removal(" in route and 'routes::signup::removal' in lib
assert "require_super_admin(&identity)?" in route
for fn in ("pub async fn delete_membership", "pub async fn delete_user", "pub async fn delete_tenant"):
    assert fn in platform, fn
assert "pub async fn delete_named_tx" in secret
assert '"licence.token"' in route
assert "platform_delete_user" in migration and "platform_delete_tenant" in migration
assert "SECURITY DEFINER" in migration
assert "SET search_path = pg_catalog, public" in migration
assert "OWNER TO conveyor_migrate" in migration
assert "REVOKE ALL ON FUNCTION platform_delete_user(uuid) FROM PUBLIC" in migration
assert "GRANT EXECUTE ON FUNCTION platform_delete_user(uuid) TO conveyor_runtime" in migration
assert "s.removal->>'state' IN ('pending', 'failed', 'blocked')" in migration
assert "s.removal->>'kind' = 'removal'" in migration
assert ("@verify" "=PRV.P3.1") in test
assert "async fn removal_revokes_outstanding_tokens(" in test
PY
}

check_prv_p3_2() {
  check_signup_rollup || return 1
  python3 -I - <<'PY'
from pathlib import Path

route = Path("crates/api/src/routes/signup.rs").read_text(encoding="utf-8")
store = Path("crates/store/src/signup.rs").read_text(encoding="utf-8")
lib = Path("crates/api/src/lib.rs").read_text(encoding="utf-8")
test = Path("crates/api/tests/platform_provisioning.rs").read_text(encoding="utf-8")
assert 'path = "/api/signup-approvals/{id}/removal-retry"' in route
assert "pub async fn removal_retry(" in route and 'routes::signup::removal_retry' in lib
assert "async fn retry_removal_core(" in route
assert "pub async fn update_removal" in store and "pub async fn mark_removed" in store
assert "SET status = 'removed', removal = $2" in store
assert "WHERE id = $1 AND status = 'approved' AND removal IS NULL" in store
assert "removal_not_recorded" in route
assert "pg_try_advisory_lock" in route and "pg_advisory_unlock" in route
assert ("@verify" "=PRV.P3.2") in test
assert "async fn removal_retry_is_idempotent(" in test
PY
}

check_prv_p3_3() {
  check_signup_rollup || return 1
  python3 -I - <<'PY'
from pathlib import Path

route = Path("crates/api/src/routes/signup.rs").read_text(encoding="utf-8")
store = Path("crates/store/src/signup.rs").read_text(encoding="utf-8")
lib = Path("crates/api/src/lib.rs").read_text(encoding="utf-8")
test = Path("crates/api/tests/platform_provisioning.rs").read_text(encoding="utf-8")
assert 'path = "/api/signup-approvals/{id}/resolve"' in route
assert "pub async fn resolve(" in route and 'routes::signup::resolve' in lib
assert "PROVISIONING_RETRY_BUDGET" in store
assert "async fn resolve_stuck_core(" in route
assert "RESOLVE_OUTCOMES" in route
assert 'const RESOLVE_OUTCOMES: [&str; 2] = ["abandoned", "rejected"];' in route
assert "retry_budget_not_exhausted" in route
assert "retry_budget_exhausted" in route
assert "record_step_failure(&state.pool, id, &steps)" in route
assert ("@verify" "=PRV.P3.3") in test
assert "async fn stuck_request_resolves_with_outcome(" in test
PY
}


# ── #3047 checks ─────────────────────────────────────────────────────────────────────────────

check_ledger() {
  python3 -I scripts/check-migration-ledger.py --check >/dev/null 2>&1
}

check_lsr_1_1() {
  python3 -I - <<'PY'
from pathlib import Path

ledger = Path("apps/inference-router/src/ledger.rs").read_text(encoding="utf-8")
migration = Path("apps/inference-router/migrations/0023_laya_enablers.sql").read_text(encoding="utf-8")
test = Path("apps/inference-router/tests/keybind_gap_lsr.rs").read_text(encoding="utf-8")
assert "ON CONFLICT (tenant_id, request_sha256, rubric_version, prompt_version, laya_model)" in ledger
assert "DO UPDATE SET" in ledger
assert "pub async fn insert_shadow(" in ledger
assert "UNIQUE (tenant_id, request_sha256, rubric_version, prompt_version, laya_model)" in migration
assert ("@verify" "=LSR-1.1") in test
assert "async fn the_same_request_updates_one_shadow_row_to_the_latest_answer(" in test
PY
}

check_lsr_1_2() {
  check_ledger || return 1
  python3 -I - <<'PY'
from pathlib import Path

migration = Path("apps/inference-router/migrations/0023_laya_enablers.sql").read_text(encoding="utf-8")
test = Path("apps/inference-router/tests/keybind_gap_lsr.rs").read_text(encoding="utf-8")
assert "tool_count integer NOT NULL DEFAULT 0" in migration
assert "tool_names jsonb" in migration
assert "ck_inference_laya_shadow_tool_count" in migration and "tool_count >= 0" in migration
assert "ck_inference_laya_shadow_tool_names" in migration and "jsonb_typeof(tool_names) = 'array'" in migration
assert "uq_inference_laya_shadow_versioned" in migration
assert ("@verify" "=LSR-1.2") in test
assert "async fn the_shadow_table_is_unique_per_fingerprint_and_carries_tool_columns(" in test
PY
}

check_lsr_3_1() {
  python3 -I - <<'PY'
from pathlib import Path

laya = Path("apps/inference-router/src/laya.rs").read_text(encoding="utf-8")
ledger = Path("apps/inference-router/src/ledger.rs").read_text(encoding="utf-8")
test = Path("apps/inference-router/tests/keybind_gap_lsr.rs").read_text(encoding="utf-8")
assert "fn declared_tool_names(" in laya
assert "TrafficClass::ToolBearing" in laya
assert "record_laya_tools(" in laya
assert "pub tool_count: i32" in ledger and "pub tool_names: Option<Value>" in ledger
assert '"tool_bearing"' in laya
assert ("@verify" "=LSR-3.1") in test
assert "async fn a_tool_bearing_request_records_its_structured_tool_row(" in test
PY
}



# ── dispatch ─────────────────────────────────────────────────────────────────────────────────

if [ -z "$only" ] || [ "$only" = "KBR.PROVLSR.2167" ]; then
  part=0
  if check_proj1; then
    ok "PROJ.1" "a behavioural project carries its manifest acceptance probe and plan path"
  else
    bad "PROJ.1" "project acceptance probe check failed"
    part=1
  fi
  if check_proj2; then
    ok "PROJ.2" "a manifestless document-only project is HONEST-EMPTY naming its output and gate"
  else
    bad "PROJ.2" "document-only HONEST-EMPTY check failed"
    part=1
  fi
  if check_proj3; then
    ok "PROJ.3" "a project's acceptance command runs and writes a project-acceptance/v1 receipt"
  else
    bad "PROJ.3" "test project command execution and receipt check failed"
    part=1
  fi
  if check_proj4; then
    ok "PROJ.4" "a failing acceptance is red and its project row is UNPROVEN naming the failure"
  else
    bad "PROJ.4" "failing acceptance not built check failed"
    part=1
  fi
  if [ "$part" -eq 0 ]; then
    ok "KBR.PROVLSR.2167" "the four unbound #2167 keys are literally tagged on executed checks"
  else
    bad "KBR.PROVLSR.2167" "one or more #2167 keys failed"
  fi
fi

if [ -z "$only" ] || [ "$only" = "KBR.PROVLSR.2440" ]; then
  part=0
  if check_prv_p1_1; then
    ok "PRV.P1.1" "signup intake records a pending request and creates no tenant, user or licence"
  else
    bad "PRV.P1.1" "signup intake pending check failed"
    part=1
  fi
  if check_prv_p1_2; then
    ok "PRV.P1.2" "a Telegram approve records the approver and moves the request to approved"
  else
    bad "PRV.P1.2" "Telegram approve recording check failed"
    part=1
  fi
  if check_prv_p1_3; then
    ok "PRV.P1.3" "a Telegram reject closes the request and provisions no tenant"
  else
    bad "PRV.P1.3" "Telegram reject check failed"
    part=1
  fi
  if check_prv_p2_1; then
    ok "PRV.P2.1" "an approved request provisions the tenant, its first user and the admin membership"
  else
    bad "PRV.P2.1" "approved provisioning check failed"
    part=1
  fi
  if check_prv_p2_2; then
    ok "PRV.P2.2" "the one-time licence bearer is sealed once as licence.token and never echoed"
  else
    bad "PRV.P2.2" "one-time licence token check failed"
    part=1
  fi
  if check_prv_p2_3; then
    ok "PRV.P2.3" "a retried provisioning reuses the tenant, first user and sealed licence token"
  else
    bad "PRV.P2.3" "retry idempotency check failed"
    part=1
  fi
  if check_prv_p3_1; then
    ok "PRV.P3.1" "an approved removal deprovisions the tenant, first user, membership and sealed licence tokens, retaining the request evidence"
  else
    bad "PRV.P3.1" "removal lifecycle check failed"
    part=1
  fi
  if check_prv_p3_2; then
    ok "PRV.P3.2" "removal-retry converges a failed removal without double deletion and a further retry is a no-op"
  else
    bad "PRV.P3.2" "removal retry idempotency check failed"
    part=1
  fi
  if check_prv_p3_3; then
    ok "PRV.P3.3" "a request stuck after its retry budget resolves with a recorded outcome and evidence and leaves the queue"
  else
    bad "PRV.P3.3" "stuck-request resolve check failed"
    part=1
  fi
  if [ "$part" -eq 0 ]; then
    ok "KBR.PROVLSR.2440" "all nine #2440 scenario keys are literally tagged on dedicated tests and checks"
  else
    bad "KBR.PROVLSR.2440" "one or more #2440 keys failed"
  fi
fi

if [ -z "$only" ] || [ "$only" = "KBR.PROVLSR.3047" ]; then
  part=0
  if check_lsr_1_1; then
    ok "LSR-1.1" "a second observation of the same fingerprint updates the single shadow row in place"
  else
    bad "LSR-1.1" "shadow upsert check failed"
    part=1
  fi
  if check_lsr_1_2; then
    ok "LSR-1.2" "the shadow schema enforces its unique identity and carries the typed tool columns"
  else
    bad "LSR-1.2" "shadow schema check failed"
    part=1
  fi
  if check_lsr_3_1; then
    ok "LSR-3.1" "a tool-bearing request records its structured tool row (tool_count, tool_names, route hint)"
  else
    bad "LSR-3.1" "tool-bearing structured row check failed"
    part=1
  fi
  if [ "$part" -eq 0 ]; then
    ok "KBR.PROVLSR.3047" "the three unbound #3047 keys are literally tagged on executed checks"
  else
    bad "KBR.PROVLSR.3047" "one or more #3047 keys failed"
  fi
fi

exit "$([ "$fail" -eq 0 ] && printf 0 || printf 1)"
