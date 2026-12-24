#!/usr/bin/env bash
# T13 (#3133) — tool platform: real S3/MinIO wire proof, broker-only coding path, sealed MinIO
# credential profile and per-tool metrics. The offline half of the acceptance scenarios.
#
# @verify=T13P1.1 — the wire tests run un-ignored against a real S3 endpoint, not memory
# @verify=T13P1.2 — the T13 gate refuses an ignored mapped test and binds the wire proof receipt
# @verify=T13P2.1 — all 28 coding External actions refuse a direct call 403 internal_action
# @verify=T13P2.2 — a bound call reaches coding only through tools.call and records one row
# @verify=T13P3.1 — the storage adapter opens MinIO from a sealed tenant credential profile
# @verify=T13P3.2 — the SSE-S3 escape is removed; every sealed write requests AES256
# @verify=T13P4.1 — tools.usage reports success rate, p95, error classes and cost from the ledger
# @verify=T13P4.2 — window boundaries, refused calls and zero-use tools stay truthful
#
# The Rust proofs run in preflight/ci-public (`cargo test` targets named below; the real-S3
# proof is the ci-public RustFS step and `scripts/prove-s3.sh`). This offline verifier asserts
# that the proving test targets, code anchors, un-ignored wire tests and gate/receipt bindings
# exist in the tree, so a deleted or ignored target cannot pass silently.
#
# Usage: bash scripts/ci/tests/t13_tool_platform_proof.sh <ID>
#   IDs: T13P1.1 T13P1.2 T13P2.1 T13P2.2 T13P3.1 T13P3.2 T13P4.1 T13P4.2
#        (no argument runs every scenario)
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

have_text() { # <file> <literal> <description>
  if [ ! -f "$1" ]; then
    bad "missing $1 ($3)"
    return 1
  fi
  if grep -Fq -- "$2" "$1"; then
    ok "$3"
  else
    bad "$3 — $1 does not contain $2"
  fi
}

forbid_text() { # <file> <literal> <description>
  if [ ! -f "$1" ]; then
    bad "missing $1 ($3)"
    return 1
  fi
  if grep -Fq -- "$2" "$1"; then
    bad "$3 — $1 still contains $2"
  else
    ok "$3"
  fi
}

have_test() { # <file> <fn-name> <description>
  if [ ! -f "$1" ]; then
    bad "missing $1 ($3)"
    return 1
  fi
  if grep -Eq "(async )?fn ${2}\(" "$1"; then
    ok "$3"
  else
    bad "$3 — $1 does not define $2"
  fi
}

not_ignored() { # <file> <fn-name>
  python3 -I - "$1" "$2" <<'PY'
import importlib.util, sys
from pathlib import Path
path, name = sys.argv[1], sys.argv[2]
script = Path("scripts/ci/gate_evidence.py").resolve()
spec = importlib.util.spec_from_file_location("gate_evidence", script)
module = importlib.util.module_from_spec(spec)
sys.dont_write_bytecode = True
spec.loader.exec_module(module)
source = Path(path).read_text(encoding="utf-8")
if module.rust_test_ignored(source, name):
    raise SystemExit(1)
PY
}

check_unignored() { # <file> <fn-name> <description>
  if not_ignored "$1" "$2"; then
    ok "$3"
  else
    bad "$3 — $1::$2 is ignored or missing"
  fi
}

runs() { [ -z "$only" ] || [ "$1" = "$only" ]; }

case "$only" in
  "" | T13P1.1 | T13P1.2 | T13P2.1 | T13P2.2 | T13P3.1 | T13P3.2 | T13P4.1 | T13P4.2) ;;
  *) echo "t13_tool_platform_proof: unknown scenario: $only" >&2; exit 2 ;;
esac

TMP="$(mktemp -d "${TMPDIR:-/tmp}/t13-proof.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

gate_check() {
  local snapshot="$1"
  python3 -I scripts/check-t13-tool-platform-gate.py --self-test
  if [ -f docs/design/data/manifest.json ]; then
    python3 -I scripts/check-t13-tool-platform-gate.py --check
  else
    # A fresh checkout has no design-pack data (a build output); bind the recorded snapshot's
    # revision so --check validates the receipt content locally, as the verifier does in CI
    # where the design pack is materialised.
    mkdir -p "$TMP/snapshot/data"
    python3 -I - "$TMP/snapshot/data/manifest.json" <<'PY'
import json, sys
receipt = json.load(open("docs/evidence/rework/T13.json", encoding="utf-8"))
snapshot = receipt.get("snapshot") or {}
json.dump(
    {
        "git_sha": snapshot.get("git_sha"),
        "generated_at": snapshot.get("generated_at"),
    },
    open(sys.argv[1], "w", encoding="utf-8"),
)
PY
    VERIFY_SNAPSHOT="$TMP/snapshot/data" \
      python3 -I scripts/check-t13-tool-platform-gate.py --check
  fi
}

# ── T13P1.1 — the wire tests run un-ignored against a real S3 endpoint ─────────────────────
if runs T13P1.1; then
  check_unignored crates/actions/tests/s3_wire.rs the_s3_wire_round_trips_over_http_with_sigv4 \
    "s3_wire::the_s3_wire_round_trips_over_http_with_sigv4 is un-ignored"
  check_unignored crates/actions/tests/s3_wire.rs the_job_storage_adapter_round_trips_under_the_tenant_prefix \
    "s3_wire::the_job_storage_adapter_round_trips_under_the_tenant_prefix is un-ignored"
  check_unignored crates/actions/tests/tool_job_storage.rs a_job_storage_round_trip_survives_a_new_process \
    "tool_job_storage::a_job_storage_round_trip_survives_a_new_process is un-ignored"
  have_test crates/actions/tests/tool_job_storage.rs the_child_process_reads_the_job_object \
    "the child half exists"
  if not_ignored crates/actions/tests/tool_job_storage.rs the_child_process_reads_the_job_object; then
    bad "the child half must stay reachable only through the parent re-exec"
  else
    ok "the child half stays reachable only through the parent re-exec"
  fi
  have_text crates/actions/tests/tool_job_storage.rs '"tool_job_storage::the_child_process_reads_the_job_object"' \
    "the parent re-execs the child by its merged-binary exact name"
  have_text crates/actions/tests/tool_job_storage.rs '"--exact"' \
    "the parent re-exec uses --exact"
  have_text scripts/prove-s3.sh 's3_wire' "prove-s3 runs the s3_wire target"
  have_text scripts/prove-s3.sh 'tool_job_storage' "prove-s3 runs the tool_job_storage target"
  have_text scripts/prove-s3.sh 'S3_WIRE_PROVEN' "prove-s3 prints S3_WIRE_PROVEN"
  have_text scripts/prove-s3.sh 'RUSTFS_SSE_S3_MASTER_KEY' \
    "prove-s3 configures the proof server to accept SSE-S3"
  have_text scripts/prove-s3.sh 'CONVEYOR_S3_BACKEND' "prove-s3 checks the memory backend"
  have_text scripts/prove-s3.sh 'exit 1' "prove-s3 refuses a memory-backend run"
  forbid_text scripts/prove-s3.sh '--ignored' "prove-s3 runs the wire tests un-ignored"
  have_text .github/workflows/ci-public.yml 'RUSTFS' "ci-public starts a real RustFS endpoint"
  have_text .github/workflows/ci-public.yml 'RUSTFS_SSE_S3_MASTER_KEY' \
    "ci-public configures SSE-S3 for the proof server"
  have_text .github/workflows/ci-public.yml 'CONVEYOR_S3_ENDPOINT' \
    "ci-public exports the real S3 endpoint for the wire tests"
  have_text .github/workflows/ci-public.yml 'scripts/ci/shard_s3_profile.py' \
    "ci-public selects the RustFS shards from the shard plan helper"
  have_text .github/workflows/ci-public.yml "needs_s3 == 'true'" \
    "ci-public gates the RustFS step on the shard's wire selection"
  forbid_text .github/workflows/ci-public.yml "matrix.shard == 1 || matrix.shard == 4" \
    "ci-public does not hard-code the wrong RustFS shard numbers"
fi

# ── T13P1.2 — the gate rejects ignored mapped tests and binds the wire proof receipt ─────
if runs T13P1.2; then
  have_text scripts/check-t13-tool-platform-gate.py 'ignored_test_problems' \
    "the T13 gate uses the shared ignored-test refusal"
  have_text scripts/check-t13-tool-platform-gate.py 'the_s3_wire_round_trips_over_http_with_sigv4' \
    "the gate maps the S3 wire round trip"
  have_text scripts/check-t13-tool-platform-gate.py 'wire_proof_problems' \
    "the gate binds the executed wire proof receipt"
  have_text scripts/check-t13-tool-platform-gate.py 'RECONCILED_CLAUSES' \
    "the gate binds the reconciled 2026-12-23 open items"
  have_test crates/actions/tests/sop_ingestion.rs a_missing_operation_opens_a_tool_request_and_binds_once_published \
    "the v1-p116-1 tool-request test exists"
  have_test crates/actions/tests/tool_platform.rs a_call_over_the_tool_timeout_is_pending_and_resumes \
    "the v1-w4a-5 timeout/pending/resume test exists"
  have_test crates/actions/tests/tool_platform.rs a_declared_redact_field_is_replaced \
    "the v1-p111-3 redaction test exists"
  have_test crates/actions/tests/tool_authoring.rs a_published_tool_carries_its_idempotency_and_output_schema \
    "the v1-p118-2 output_schema test exists"
  have_test crates/actions/tests/byo_tools.rs only_the_bound_subset_is_callable_and_each_call_is_audited \
    "the v1-w4a-6 bound-subset test exists"
  have_test crates/actions/tests/byo_tools.rs a_call_time_url_is_refused_and_a_byo_toolkit_is_tenant_scoped \
    "the v1-w4a-6 call-time URL refusal test exists"
  have_test crates/actions/tests/tool_authoring.rs the_publishing_job_cannot_widen_its_own_effect_ceiling \
    "the v1-w4a-6 effect-ceiling test exists"
  have_test crates/actions/tests/tool_execution_destructive.rs a_destructive_tool_executes_under_its_gate \
    "the authorised destructive-execution test exists"
  have_test crates/actions/tests/toolkit_publish_live.rs coding_and_kagera_toolkits_publish_with_probes \
    "the kag-era live-probe proof exists"
  have_test crates/actions/tests/tool_v1_migration.rs a_v1_external_action_migrates_and_runs_live \
    "the V1 migration live-call proof exists"
  have_text docs/evidence/t14/live/2026-11-26/01-probe.json '"key": "retrieval"' \
    "the dated retrieval live-probe receipt exists"
  have_text docs/evidence/t14/live/2026-11-26/14-call-retrieval.json '"timings_ms"' \
    "the dated retrieval live-call receipt carries its answer"
  if gate_check "$TMP"; then
    ok "the T13 gate --self-test and --check exit 0 at the head"
  else
    bad "the T13 gate --self-test or --check failed"
  fi
  python3 -I scripts/ci/tests/test_audit_t13.py >/dev/null 2>&1
  if [ $? -eq 0 ]; then
    ok "test_audit_t13.py (gate mapping, ignored-test negative fixture and wire proof binding) is green"
  else
    python3 -I scripts/ci/tests/test_audit_t13.py >&2 || true
    bad "test_audit_t13.py failed"
  fi
fi

# ── T13P2.1 — a direct call to any coding external action is refused 403 internal_action ─
if runs T13P2.1; then
  have_text crates/actions/src/integrations/external.rs 'pub fn is_coding_destination' \
    "the 28 coding External destinations are named by one predicate"
  have_text crates/actions/src/integrations/external.rs 'action.starts_with("coding_jobs.")' \
    "coding_jobs.* are broker-only"
  have_text crates/actions/src/integrations/external.rs 'action.starts_with("coding_workspaces.")' \
    "coding_workspaces.* are broker-only"
  have_text crates/actions/src/integrations/external.rs 'action == "coding_github.call"' \
    "coding_github.call is broker-only"
  have_text crates/actions/src/invoke.rs 'is_coding_destination' \
    "precheck enforces the coding broker-only rule"
  have_text crates/actions/src/invoke.rs 'coding destination dispatched through tools.call' \
    "the refusal names the broker path"
  have_text crates/actions/src/invoke.rs '"internal_action"' \
    "the refusal carries the typed internal_action code"
  have_text crates/actions/tests/coding_jobs.rs 'every_coding_external_action_refuses_a_direct_call' \
    "the all-28 direct-call refusal test exists"
  have_text crates/actions/tests/coding_jobs.rs 'FROM action_invocation' \
    "the refusal test asserts no invocation ledger row"
  have_text crates/actions/tests/coding_jobs.rs 'FROM tool_call' \
    "the refusal test asserts no tool_call ledger row"
  have_text crates/api/tests/externals_declared.rs 'fn no_handler_calls_a_service_directly' \
    "the no-direct-service-handler guard exists"
  count="$(python3 -I - <<'PY'
import re
from pathlib import Path
text = Path("crates/actions/src/integrations/external.rs").read_text(encoding="utf-8")
names = re.findall(r'name:\s*"(coding_jobs\.[a-z_]+|coding_workspaces\.[a-z_]+|coding_github\.call)"', text)
print(len(set(names)))
PY
)"
  if [ "$count" = "28" ]; then
    ok "the registry declares all 28 coding External actions"
  else
    bad "expected 28 coding External actions, counted $count"
  fi
fi

# ── T13P2.2 — a bound job reaches coding only through tools.call; one ledger row ──────────
if runs T13P2.2; then
  have_test crates/actions/tests/tool_platform.rs a_bound_job_calls_coding_through_the_broker \
    "tool_platform::a_bound_job_calls_coding_through_the_broker exists"
  have_test crates/actions/tests/coding_jobs.rs a_granted_agent_reaches_coding_through_the_broker \
    "coding_jobs::a_granted_agent_reaches_coding_through_the_broker exists"
  have_test crates/actions/tests/tool_platform.rs one_call_is_one_ledger_row \
    "tool_platform::one_call_is_one_ledger_row exists"
  have_test crates/actions/tests/tool_platform.rs a_registered_binding_writer_creates_the_grant \
    "tool_platform::a_registered_binding_writer_creates_the_grant exists"
  have_test crates/actions/tests/tool_bindings.rs the_production_path_writes_a_binding \
    "tool_bindings::the_production_path_writes_a_binding exists"
  have_text crates/actions/src/toolkits/bindings.rs 'name = "tool_bindings.create"' \
    "the registered binding writer action exists"
  have_text crates/actions/tests/coding_jobs.rs 'tools.call' \
    "the coding_jobs tests route through tools.call"
  have_text crates/actions/tests/coding_jobs.rs 'tool_call' \
    "the coding_jobs tests assert the tool_call ledger"
  have_text crates/actions/tests/coding_workspaces.rs 'tools.call' \
    "the coding_workspaces tests route through tools.call"
  have_text crates/actions/tests/coding_round3.rs 'tools.call' \
    "the coding_round3 tests route through tools.call"
  direct="$(python3 -I - <<'PY'
import re
from pathlib import Path
files = [
    "crates/actions/tests/coding_jobs.rs",
    "crates/actions/tests/coding_workspaces.rs",
    "crates/actions/tests/coding_round3.rs",
]
bad = []
for name in files:
    text = Path(name).read_text(encoding="utf-8")
    for m in re.finditer(r'\.invoke\(\s*"((?:coding_jobs|coding_workspaces|coding_github)\.[a-z_]+)"', text):
        bad.append(f"{name}:{m.group(1)}")
print(",".join(bad))
PY
)"
  if [ -z "$direct" ]; then
    ok "no coding test invokes a coding_* External action directly"
  else
    bad "direct coding_* invocations remain: $direct"
  fi
fi

# ── T13P3.1 — the storage adapter opens MinIO from a sealed tenant credential profile ─────
if runs T13P3.1; then
  have_text crates/actions/src/integrations/objects.rs 'pub const MINIO_PROFILE_SECRET: &str = "minio.profile"' \
    "the sealed profile secret name is defined"
  have_text crates/actions/src/integrations/objects.rs 'pub struct MinioProfile' \
    "the sealed MinIO profile type exists"
  have_text crates/actions/src/integrations/objects.rs 'pub fn from_profile(' \
    "Objects builds the sealed adapter from the profile"
  forbid_text crates/actions/src/integrations/objects.rs 'from_env_sealed' \
    "the env-backed sealed constructor is removed"
  have_text crates/actions/src/storage.rs 'pub async fn open_for_tenant' \
    "JobStorage opens the tenant's sealed profile"
  have_text crates/actions/src/storage.rs 'open_named_tx' \
    "the secret store is the one credential path"
  have_text crates/actions/src/storage_actions.rs 'open_for_tenant' \
    "storage.put/get open the tenant profile"
  have_text crates/actions/src/storage_actions.rs 'storage_unavailable' \
    "an absent/unreadable profile maps to 503 storage_unavailable"
  forbid_text crates/actions/src/storage.rs 'CONVEYOR_S3_ENDPOINT' \
    "storage.rs has no process-env endpoint fallback"
  forbid_text crates/actions/src/storage.rs 'CONVEYOR_S3_ACCESS_KEY' \
    "storage.rs has no process-env credential fallback"
  forbid_text crates/actions/src/storage_actions.rs 'CONVEYOR_S3_' \
    "storage_actions.rs reads no S3 process environment"
  have_test crates/actions/tests/tool_platform.rs a_call_uses_the_bindings_sealed_credential \
    "tool_platform::a_call_uses_the_bindings_sealed_credential exists"
  have_test crates/actions/tests/tool_platform.rs a_binding_without_a_credential_cannot_call_a_credentialed_toolkit \
    "tool_platform::a_binding_without_a_credential_cannot_call_a_credentialed_toolkit exists"
  have_test crates/actions/tests/tool_platform.rs a_job_round_trips_a_tenant_prefixed_object \
    "tool_platform::a_job_round_trips_a_tenant_prefixed_object exists"
  have_test crates/actions/tests/tool_platform.rs the_compiled_prompt_carries_no_s3_key \
    "tool_platform::the_compiled_prompt_carries_no_s3_key exists"
  have_test crates/actions/tests/tool_platform.rs a_job_storage_uses_the_tenants_sealed_minio_profile \
    "the sealed-profile round-trip test exists"
  have_test crates/actions/tests/tool_platform.rs an_absent_or_unreadable_minio_profile_is_storage_unavailable \
    "the absent/unreadable profile 503 test exists"
  have_test crates/actions/tests/tool_store.rs no_endpoint_refuses_instead_of_falling_back_to_memory \
    "tool_store::no_endpoint_refuses_instead_of_falling_back_to_memory exists"
  check_unignored crates/actions/tests/tool_store.rs no_endpoint_refuses_instead_of_falling_back_to_memory \
    "tool_store::no_endpoint_refuses_instead_of_falling_back_to_memory is un-ignored"
  have_test crates/actions/tests/storage_actions.rs a_job_object_round_trips_through_the_actions_and_a_cross_tenant_name_is_refused \
    "the storage_actions tenant round-trip test exists"
fi

# ── T13P3.2 — the SSE escape is removed; every sealed write requests AES256 ──────────────
if runs T13P3.2; then
  if grep -R -n --include='*.rs' 'CONVEYOR_S3_SSE' crates/actions/src crates/actions/tests >/dev/null 2>&1; then
    bad "CONVEYOR_S3_SSE remains in the actions code/tests"
  else
    ok "no code path reads CONVEYOR_S3_SSE"
  fi
  forbid_text scripts/prove-s3.sh 'CONVEYOR_S3_SSE' "prove-s3.sh no longer sets CONVEYOR_S3_SSE"
  forbid_text scripts/prove-s3.sh 'SSE=none' "prove-s3.sh no longer disables encryption"
  have_text crates/actions/src/integrations/objects.rs 's3 = s3.with_config(key, SSE_AES256);' \
    "every sealed adapter build requests SSE-S3 AES256"
  forbid_text crates/actions/src/integrations/objects.rs 'eq_ignore_ascii_case("none")' \
    "the SSE disable branch is gone"
  have_test crates/actions/tests/s3_wire.rs every_sealed_write_requests_sse_s3_aes256 \
    "the SSE-S3 header proof test exists"
  have_text crates/actions/tests/s3_wire.rs 'x-amz-server-side-encryption' \
    "the proof asserts the SSE header on the wire"
  have_text crates/actions/tests/s3_wire.rs 'AES256' \
    "the proof requires AES256"
fi

# ── T13P4.1 — tools.usage reports per-tool metrics from the ledger ────────────────────────
if runs T13P4.1; then
  have_text crates/actions/src/toolkits/usage.rs 'pub success_rate: Option<f64>' \
    "ToolUsage reports success_rate"
  have_text crates/actions/src/toolkits/usage.rs 'pub p95_latency_ms: Option<f64>' \
    "ToolUsage reports p95_latency_ms"
  have_text crates/actions/src/toolkits/usage.rs 'pub error_classes:' \
    "ToolUsage reports error_classes with counts"
  have_text crates/actions/src/toolkits/usage.rs 'pub total_cost: f64' \
    "ToolUsage reports total_cost"
  have_text crates/store/src/tool.rs 'percentile_disc(0.95)' \
    "the ledger query computes p95 latency"
  have_text crates/store/src/tool.rs 'c.status = ' \
    "the ledger query counts ok calls"
  have_text crates/store/src/tool.rs 'COALESCE(sum(c.cost), 0)::float8 AS total_cost' \
    "the ledger query sums cost"
  have_text crates/store/src/tool.rs 'error_class' \
    "the ledger query counts error classes"
  have_test crates/actions/tests/estate_toolkits.rs tools_usage_reports_per_tool_metrics_from_the_ledger \
    "the per-tool metrics test exists"
  have_test crates/actions/tests/estate_toolkits.rs the_zero_use_report_flags_only_uncalled_tools \
    "the zero-use report test exists"
fi

# ── T13P4.2 — window boundaries, refused calls and zero-use tools stay truthful ──────────
if runs T13P4.2; then
  have_text crates/store/src/tool.rs "c.status <> 'refused'" \
    "the ledger query excludes refused calls"
  have_text crates/actions/src/toolkits/usage.rs 'zero_use' \
    "tools.usage flags zero-use tools"
  have_text crates/actions/src/toolkits/usage.rs 'std::collections::BTreeMap::new()' \
    "zero-use tools report empty error_classes"
  have_text crates/actions/src/toolkits/usage.rs 'success_rate: if zero_use' \
    "zero-use tools report empty success_rate/latency"
  have_test crates/actions/tests/estate_toolkits.rs tools_usage_window_refused_and_zero_use_stay_truthful \
    "the window/refused/zero-use truth test exists"
  have_test crates/actions/tests/tool_platform.rs tools_retire_unbinds_a_zero_use_toolkit \
    "the retirement check for a zero-use toolkit exists"
fi

if [ "$fail" -ne 0 ]; then
  echo "t13_tool_platform_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "ok: $only"
  echo "t13_tool_platform_proof: $only ok"
else
  echo "t13_tool_platform_proof: all 8 scenarios ok"
fi
