#!/usr/bin/env bash
# Gap unit #3414 — closed-unit @verify keys: connections, service endpoints and webscraper egress.
# Offline, deterministic: no network, no gh, no DB, no Rust compile, no browser.
# Executed offline checks run real repo tools: scripts/check-egress.py (--check/--self-test),
# scripts/check-migration-ledger.py (--check/--self-test), scripts/check-data-architecture.py
# (--check/--self-test), scripts/ci/gate-affected.sh --self-test (migration-edit refusal),
# scripts/check-registry-invariants.py (--check/--self-test),
# scripts/ci/tests/spec_covers_register.sh --byo, and scripts/ci/tests/service_connections_live.sh
# (asserted to answer NOT-RUN exit 77 without CONVEYOR_BASE_URL/CONVEYOR_TOKEN).
#
# #2030 connections: the tenant service endpoint is probed, tuned and clearable
# @verify=CONN.7
# @verify=CONN.8
# @verify=CONN.9
# @verify=CONN.10
# #2106 connections: every GPU service is BYO — vlm/ocr, video options, the owner's URLs
# @verify=CONN.P5.1
# @verify=CONN.P5.2
# #1991 fix: migration 0157 must carry a plain-http destination instead of aborting
# #2070 bug: migration 0157 was edited in place and the migrate container rejects its checksum
# #2484 analyse: named vlm and ocr actions consume the tenant registrations
# @verify=U8.P4.1
# #2770 webscraper: POST /api/search works from its deployed egress
#
# Acceptance scenarios of this gap unit:
# @verify=KBR.CONNECTIONS.2030
# @verify=KBR.CONNECTIONS.2106
# @verify=KBR.CONNECTIONS.1991
# @verify=KBR.CONNECTIONS.2070
# @verify=KBR.CONNECTIONS.2484
# @verify=KBR.CONNECTIONS.2770
#
# Usage: bash scripts/ci/tests/keybind_gap_connections.sh [KBR.CONNECTIONS.<n>]
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

# A dedicated Rust test module runs only when its crate's tests/all.rs registers it; a text
# check alone never proves the module compiles (validator finding).
if ! python3 -I - "$ROOT" <<'PY'
import sys
from pathlib import Path
root = Path(sys.argv[1])
for rel in ("crates/actions/tests/keybind_gap_connections.rs", "apps/research/tests/keybind_gap_search.rs"):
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

# Run a real repository tool offline; its output is shown only when it fails.
run_check() {
  local label="$1"
  shift
  local out rc
  out="$("$@" 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    printf 'keybind_gap_connections: %s failed (exit %s)\n%s\n' "$label" "$rc" "$out" >&2
  fi
  return "$rc"
}

# Execute the real live-connections harness without credentials: it must refuse to pass
# (exit 77, NOT-RUN) and name the first missing input, never report a fabricated pass.
live_harness_refuses_without_inputs() {
  local out rc
  out="$(env -u CONVEYOR_BASE_URL -u CONVEYOR_TOKEN \
    bash scripts/ci/tests/service_connections_live.sh 2>&1)"
  rc=$?
  if [ "$rc" -ne 77 ]; then
    printf 'keybind_gap_connections: service_connections_live.sh expected exit 77, got %s\n%s\n' \
      "$rc" "$out" >&2
    return 1
  fi
  case "$out" in
    *NOT-RUN*CONVEYOR_BASE_URL*) return 0 ;;
    *)
      printf 'keybind_gap_connections: service_connections_live.sh did not name the missing input\n%s\n' \
        "$out" >&2
      return 1
      ;;
  esac
}

# Execute the repository's BYO-surface contract checker over the M5T spec.
byo_spec_check() {
  run_check "spec_covers_register.sh --byo" \
    bash scripts/ci/tests/spec_covers_register.sh --byo
}

case "$only" in
  ""|KBR.CONNECTIONS.2030|KBR.CONNECTIONS.2106|KBR.CONNECTIONS.1991|KBR.CONNECTIONS.2070|KBR.CONNECTIONS.2484|KBR.CONNECTIONS.2770) ;;
  *) printf 'keybind_gap_connections: unknown unit id: %s\n' "$only" >&2; exit 2 ;;
esac

# ── #2030 checks ─────────────────────────────────────────────────────────────────────────────

check_conn7() {
  run_check "check-egress.py --check" python3 -I scripts/check-egress.py --check &&
  run_check "check-egress.py --self-test" python3 -I scripts/check-egress.py --self-test
}

check_conn8() {
  python3 -I - <<'PY'
from pathlib import Path

spec = Path("apps/web/e2e/settings-services.spec.ts").read_text(encoding="utf-8")
screen = Path("apps/web/src/screens/services.rs").read_text(encoding="utf-8")
ui = Path("apps/web/tests/services_ui.rs").read_text(encoding="utf-8")
for token in (
    'data-testid="probe"',
    'data-testid="probe-result"',
    'data-testid="clear-token"',
    'data-testid="token-status"',
    'data-testid="token"',
    "clear_token_click",
    "can_clear_token",
    'format!("setting-{key}")',
):
    assert token in screen, f"services screen missing {token}"
for token in (
    'getByTestId("probe").click()',
    'getByTestId("setting-voice").fill("alloy")',
    'getByTestId("clear-token").click()',
    "clear_token: true",
    'toHaveText("no token present")',
    "expect(mock.responses.some((body) => body.includes(SECRET))).toBe(false)",
    "expect(page.getByText(SECRET, { exact: true })).toHaveCount(0)",
):
    assert token in spec, f"settings-services e2e missing {token}"
for name in (
    "test_input_carries_draft_overrides_without_stored_token",
    "write_input_uses_contract_body_and_preserves_blank_token",
):
    assert name in ui, name
PY
}

check_conn9() {
  run_check "check-egress.py --check" python3 -I scripts/check-egress.py --check &&
  live_harness_refuses_without_inputs &&
  python3 -I - <<'PY'
import json
from pathlib import Path

probe = Path("crates/actions/tests/service_endpoint_probe.rs").read_text(encoding="utf-8")
for token in (
    "live_probe_of_the_cluster_gpu_services",
    "CONVEYOR_LIVE_GPU",
    "CONVEYOR_GPU_PROBE_TOKEN",
    '("tts", "https://api.nonagentic.ai/tts/", "tts-1")',
    '("asr", "https://api.nonagentic.ai/asr/", "asr-1")',
    '"https://api.nonagentic.ai/image-gen/"',
    "video_gen",
    '"unconfigured"',
):
    assert token in probe, f"gated live probe missing {token}"

base = Path("docs/evidence/live-connections/2026-12-14")
probes = json.loads((base / "probes.json").read_text(encoding="utf-8"))
for service in ("tts", "asr"):
    row = probes[service]
    assert row["state"] == "reachable" and row["http_status"] == 200, row
    assert row["source"] == "tenant", row
image = probes["image_gen"]
assert image["state"] == "reachable" and image["http_status"] == 200, image
for service in ("vlm", "ocr"):
    row = probes[service]
    assert row["state"] == "unexpected_status" and row["http_status"] == 404, row
rows = json.loads((base / "rows.json").read_text(encoding="utf-8"))["services"]
video = next(row for row in rows if row["service"] == "video_gen")
assert video["source"] == "unconfigured" and video["resolved_url"] is None, video
readme = (base / "README.md").read_text(encoding="utf-8")
assert "video_gen" in readme and "NOT-RUN" in readme
assert 'POST /api/actions/service_endpoint.test/invocations {"input":{"service":"video_gen"}}' in readme
for row in probes.values():
    for key in row:
        assert not any(word in key.lower() for word in ("token", "secret", "credential", "bearer")), row
PY
}

check_conn10() {
  python3 -I - <<'PY'
import json
from pathlib import Path

base = Path("docs/evidence/live-connections/2026-12-14")
calls = json.loads((base / "calls.json").read_text(encoding="utf-8"))
speech = calls["produce.speech"]
assert speech["document"]["content_type"] == "audio/wav", speech
assert speech["document"]["size_bytes"] > 0 and speech["document"]["id"], speech
assert speech["provider"] == "kokoro", speech


def has_secret_key(value):
    if isinstance(value, dict):
        for key, item in value.items():
            if any(word in key.lower() for word in ("token", "secret", "credential", "bearer")):
                return True
            if has_secret_key(item):
                return True
    elif isinstance(value, list):
        return any(has_secret_key(item) for item in value)
    return False


assert not has_secret_key(speech), "the produce.speech receipt carries a credential field"
readme = (base / "README.md").read_text(encoding="utf-8")
assert "produce.speech" in readme and "PASS" in readme
assert speech["document"]["id"] in readme
PY
}


# ── #2106 checks ─────────────────────────────────────────────────────────────────────────────

check_conn_p3_1() {
  byo_spec_check &&
  python3 -I - <<'PY'
import json
from pathlib import Path

mod = Path("crates/actions/src/service_endpoint/mod.rs").read_text(encoding="utf-8")
invoke = Path("crates/actions/src/invoke.rs").read_text(encoding="utf-8")
test = Path("crates/actions/tests/keybind_gap_connections.rs").read_text(encoding="utf-8")
assert 'source: "tenant".to_owned()' in mod
assert '"standard_dependency".to_owned()' in mod
assert '"unconfigured".to_owned()' in mod
assert "registry::read_row" in mod
assert "The tenant's own row wins over the platform environment" in invoke
assert "tenant_service_url" in invoke
catalogue = json.loads(
    Path("docs/contracts/tenant-services/v1/catalogue.json").read_text(encoding="utf-8")
)
by_key = {service["key"]: service for service in catalogue["services"]}
assert by_key["tts"]["absent_behavior"] == "unconfigured"
assert by_key["strata_rag"]["absent_behavior"] == "standard_dependency"
assert ("@verify" "=CONN.P3.1") in test
assert "the_tenant_row_is_the_destination_and_falls_to_a_typed_state" in test
PY
}

check_conn_p4_1() {
  run_check "check-egress.py --check" python3 -I scripts/check-egress.py --check &&
  python3 -I - <<'PY'
from pathlib import Path

probe = Path("crates/actions/src/service_endpoint/probe.rs").read_text(encoding="utf-8")
test = Path("crates/actions/tests/keybind_gap_connections.rs").read_text(encoding="utf-8")
existing = Path("crates/actions/tests/service_endpoint_probe.rs").read_text(encoding="utf-8")
assert "const PROBE_TIMEOUT: Duration = Duration::from_secs(3);" in probe
assert "reqwest::redirect::Policy::none()" in probe
assert "guarded_client(&destination_url, Some(PROBE_TIMEOUT))" in probe
for state in ("reachable", "unauthorized", "unexpected_status", "unreachable", "destination_not_allowed"):
    assert f'"{state}"' in probe, state
assert "never contains the token" in probe
assert ("@verify" "=CONN.P4.1") in test
assert "the_probe_is_bounded_typed_and_secret_free" in test
assert "a_registered_service_is_probed_and_the_credential_is_never_echoed" in existing
PY
}

check_conn_p4_2() {
  python3 -I - <<'PY'
from pathlib import Path

mod = Path("crates/actions/src/service_endpoint/mod.rs").read_text(encoding="utf-8")
invoke = Path("crates/actions/src/invoke.rs").read_text(encoding="utf-8")
test = Path("crates/actions/tests/keybind_gap_connections.rs").read_text(encoding="utf-8")
existing = Path("crates/actions/tests/service_endpoint_probe.rs").read_text(encoding="utf-8")
assert '"clear_token_conflict"' in mod
assert "delete_secret_tx" in mod
assert "token_cleared" in mod
alias = invoke.find("candidates.push(alias)")
tenant_token = invoke.find("candidates.push(&tenant_secret)", alias + 1 if alias >= 0 else 0)
assert alias >= 0 and tenant_token > alias, "the run alias must outrank the tenant token"
assert ("@verify" "=CONN.P4.2") in test
assert "clearing_a_credential_keeps_the_destination" in test
assert "clearing_the_credential_keeps_the_endpoint" in existing
PY
}

check_conn_p5_1() {
  python3 -I - <<'PY'
import json
from pathlib import Path

catalogue = json.loads(
    Path("docs/contracts/tenant-services/v1/catalogue.json").read_text(encoding="utf-8")
)
services = catalogue["services"]
keys = [service["key"] for service in services]
assert len(keys) == 17 and len(set(keys)) == 17, keys
for service in ("vlm", "ocr", "tts", "asr", "image_gen", "video_gen", "decision_model"):
    assert service in keys, service
video = next(service for service in services if service["key"] == "video_gen")
assert video["closed_field_values"]["provider"] == ["kling", "runway", "veo", "sora", "seedance"]

spec = Path("apps/web/e2e/settings-services.spec.ts").read_text(encoding="utf-8")
screen = Path("apps/web/src/screens/services.rs").read_text(encoding="utf-8")
ui = Path("apps/web/tests/services_ui.rs").read_text(encoding="utf-8")
for token in (
    "toHaveCount(17)",
    'getByTestId("provider")',
    'toHaveJSProperty("tagName", "SELECT")',
    'getByTestId("token-status")',
    'toHaveValue("")',
    "not.toContainText(SECRET)",
):
    assert token in spec, f"services e2e missing {token}"
for token in (
    'data-testid="service-row"',
    'data-testid="service-groups"',
    'data-testid="token-status"',
    "token_present",
    "provider_is_closed",
):
    assert token in screen, f"services screen missing {token}"
for name in (
    "catalogue_groups_are_the_four_contract_groups_in_order",
    "write_body_respects_closed_provider_and_settings",
):
    assert name in ui, name
PY
}

check_conn_p5_2() {
  live_harness_refuses_without_inputs &&
  byo_spec_check &&
  python3 -I - <<'PY'
import json
from pathlib import Path

base = Path("docs/evidence/live-connections/2026-12-14")
probes = json.loads((base / "probes.json").read_text(encoding="utf-8"))
for service in ("vlm", "ocr"):
    row = probes[service]
    assert row["state"] == "unexpected_status" and row["status_class"] == "4xx", row
    assert "detail" in row and "404" in row["detail"], row
readme = (base / "README.md").read_text(encoding="utf-8")
for token in ("vlm", "ocr", "video_gen", "NOT-RUN"):
    assert token in readme, token
assert 'POST /api/actions/service_endpoint.test/invocations {"input":{"service":"video_gen"}}' in readme
for row in probes.values():
    for key in row:
        assert not any(word in key.lower() for word in ("token", "secret", "credential", "bearer")), row
PY
}


# ── #1991 / #2070 checks ─────────────────────────────────────────────────────────────────────

check_write_refusal() {
  run_check "check-data-architecture.py --check" \
    python3 -I scripts/check-data-architecture.py --check &&
  run_check "check-data-architecture.py --self-test" \
    python3 -I scripts/check-data-architecture.py --self-test &&
  run_check "check-migration-ledger.py --check" \
    python3 -I scripts/check-migration-ledger.py --check &&
  python3 -I - <<'PY'
import json
from pathlib import Path

policy = json.loads(
    Path("docs/contracts/tenant-services/v1/destination-policy.json").read_text(encoding="utf-8")
)
assert policy["policy"]["scheme"] == "https_only"
assert any(
    vector.get("url", "").startswith("http://") and vector.get("expected") == "refuse"
    for vector in policy["vectors"]
), "the policy carries an explicit plain-HTTP refusal vector"
destination = Path("crates/actions/src/service_endpoint/destination.rs").read_text(encoding="utf-8")
assert 'if parsed.scheme() != "https"' in destination
assert '"insecure_scheme"' in destination
mod = Path("crates/actions/src/service_endpoint/mod.rs").read_text(encoding="utf-8")
assert "destination::check_url(raw)" in mod
assert '"destination_not_allowed"' in mod
registration = Path("crates/actions/tests/service_endpoint_registration.rs").read_text(encoding="utf-8")
assert '"http://router.example/v1"' in registration and '"destination_not_allowed"' in registration
test = Path("crates/actions/tests/keybind_gap_connections.rs").read_text(encoding="utf-8")
assert ("@verify" "=mig157.2") in test and ("@verify" "=bug0157.3") in test
assert "the_write_path_refuses_a_plaintext_destination" in test
m157 = Path("migrations/0157_tenant_service_endpoint.sql").read_text(encoding="utf-8")
assert "CHECK (destination_url ~ '^https://[^[:space:]]+$')" in m157
m163 = Path("migrations/0163_tenant_service_endpoint_http_carry.sql").read_text(encoding="utf-8")
assert "CHECK (destination_url ~ '^https?://[^[:space:]]+$')" in m163
PY
}

check_0157_ledger() {
  run_check "check-migration-ledger.py --check" \
    python3 -I scripts/check-migration-ledger.py --check &&
  run_check "check-migration-ledger.py --self-test" \
    python3 -I scripts/check-migration-ledger.py --self-test
}



# ── #2484 checks ─────────────────────────────────────────────────────────────────────────────

check_registry_invariants() {
  run_check "check-registry-invariants.py --check" \
    python3 -I scripts/check-registry-invariants.py --check &&
  run_check "check-registry-invariants.py --self-test" \
    python3 -I scripts/check-registry-invariants.py --self-test
}

check_u8_p4_1() {
  python3 -I - <<'PY'
import json
import re
from pathlib import Path

actions = json.loads(Path("docs/design/data/actions.json").read_text(encoding="utf-8"))
names = actions["actions"]
assert "analyse.vision" in names and "analyse.ocr" in names
registry = Path("crates/actions/tests/registry.rs").read_text(encoding="utf-8")
expected = re.search(r"const EXPECTED: \[&str; \d+\] = \[(.*?)\];", registry, re.S)
assert expected is not None
for name in ("analyse.vision", "analyse.ocr"):
    assert f'"{name}"' in expected.group(1), name
family = registry.index("the_analysis_family_is_the_twelve_declared_verbs")
block = registry[family:family + 2000]
assert '"analyse.vision"' in block and '"analyse.ocr"' in block
assert '"analyse.inspect"' in block and '"analyse.site"' in block
lock = json.loads(Path("served-spec.lock.json").read_text(encoding="utf-8"))
operations = lock.get("operations", lock)
for name in ("analyse.vision", "analyse.ocr"):
    assert f"POST /api/actions/{name}/invocations" in operations, name
parity = Path("crates/actions/tests/parity_http_mcp.rs").read_text(encoding="utf-8")
assert '"analyse.vision"' in parity and '"analyse.ocr"' in parity
PY
}


# ── #2770 checks ─────────────────────────────────────────────────────────────────────────────

check_search_source() {
  run_check "check-egress.py --check" python3 -I scripts/check-egress.py --check &&
  python3 -I - <<'PY'
from pathlib import Path

source = Path("apps/research/src/search.rs").read_text(encoding="utf-8")
router = Path("apps/research/src/router.rs").read_text(encoding="utf-8")
assert "parse_seznam_results" in source and "parse_mwmbl_results" in source
assert "fn providers(" in source and "Seznam" in source and "Mwmbl" in source
assert '"search_unavailable"' in router or "search_unavailable" in source
assert 'EXTENSION_ROUTES: &[(&str, &str)] = &[("POST", "/api/search")]' in router
assert '.route("/api/search", post(search_web))' in router
for fixture in ("apps/research/tests/fixtures/search/seznam.html",
                "apps/research/tests/fixtures/search/mwmbl.json"):
    assert Path(fixture).is_file(), fixture
PY
}

check_search_test() {
  python3 -I - "$1" "$2" <<'PY'
import sys
from pathlib import Path

name, verify_id = sys.argv[1], sys.argv[2]
path = Path("apps/research/tests/keybind_gap_search.rs")
assert path.is_file(), "dedicated search test file is missing"
text = path.read_text(encoding="utf-8")
tag = "@verify" + "=" + verify_id
assert tag in text, f"missing literal {tag}"
assert f"async fn {name}(" in text, f"missing test fn {name}"
existing = Path("apps/research/tests/search.rs").read_text(encoding="utf-8")
for successor in ("WS-SEARCH-RELEVANT-4", "WS-SEARCH-FALLBACK-5", "WS-SEARCH-REFUSAL-6"):
    assert successor in existing, successor
PY
}



check_bug0157_3() {
  run_check "gate-affected.sh --self-test" bash scripts/ci/gate-affected.sh --self-test &&
  check_0157_ledger &&
  check_write_refusal
}
check_u8_p4_1_parts() { check_registry_invariants && check_u8_p4_1; }

# ── dispatch ─────────────────────────────────────────────────────────────────────────────────

if [ -z "$only" ] || [ "$only" = "KBR.CONNECTIONS.2030" ]; then
  part=0
  if check_conn7; then
    ok "CONN.7" "only allowlisted transports call an HTTP client (scripts/check-egress.py --check and --self-test executed)"
  else
    bad "CONN.7" "egress allowlist check failed"
    part=1
  fi
  if check_conn8; then
    ok "CONN.8" "services screen and e2e cover test, voice setting, clear token and no secret render"
  else
    bad "CONN.8" "services screen/e2e flow check failed"
    part=1
  fi
  if check_conn9; then
    ok "CONN.9" "executed check-egress --check and the live harness NOT-RUN gate (exit 77), plus static gated-probe and receipt assertions"
  else
    bad "CONN.9" "live GPU probe receipt check failed"
    part=1
  fi
  if check_conn10; then
    ok "CONN.10" "live produce.speech receipt stores the WAV document and returns no credential"
  else
    bad "CONN.10" "produce.speech live receipt check failed"
    part=1
  fi
  if [ "$part" -eq 0 ]; then
    ok "KBR.CONNECTIONS.2030" "the four unbound #2030 keys are literally tagged; CONN.7 and CONN.9 execute repo checks, CONN.8 and CONN.10 remain static source/receipt assertions (Rust/Playwright/live evidence not runnable offline)"
  else
    bad "KBR.CONNECTIONS.2030" "one or more #2030 keys failed"
  fi
fi

if [ -z "$only" ] || [ "$only" = "KBR.CONNECTIONS.2106" ]; then
  part=0
  if check_conn_p3_1; then
    ok "CONN.P3.1" "executed spec_covers_register.sh --byo plus static tenant-row precedence and catalogue assertions"
  else
    bad "CONN.P3.1" "tenant-row precedence check failed"
    part=1
  fi
  if check_conn_p4_1; then
    ok "CONN.P4.1" "executed check-egress --check (probe.rs is a declared transport) plus static bounded/typed/secret-free probe assertions"
  else
    bad "CONN.P4.1" "bounded typed secret-free probe check failed"
    part=1
  fi
  if check_conn_p4_2; then
    ok "CONN.P4.2" "clear credential keeps the destination; alias outranks the tenant token"
  else
    bad "CONN.P4.2" "credential-clear precedence check failed"
    part=1
  fi
  if check_conn_p5_1; then
    ok "CONN.P5.1" "services screen and e2e render one row per catalogue service with closed video provider"
  else
    bad "CONN.P5.1" "services screen row check failed"
    part=1
  fi
  if check_conn_p5_2; then
    ok "CONN.P5.2" "executed live-harness NOT-RUN gate and spec_covers_register.sh --byo plus static receipt assertions for vlm/ocr and video_gen NOT-RUN"
  else
    bad "CONN.P5.2" "owner registration live receipt check failed"
    part=1
  fi
  if [ "$part" -eq 0 ]; then
    ok "KBR.CONNECTIONS.2106" "the five unbound #2106 keys are literally tagged in the dedicated Rust tests and harness (P3.1/P4.1/P5.2 execute repo checks; P4.2/P5.1 remain static; the Rust tests execute in CI)"
  else
    bad "KBR.CONNECTIONS.2106" "one or more #2106 keys failed"
  fi
fi

if [ -z "$only" ] || [ "$only" = "KBR.CONNECTIONS.1991" ]; then
  if check_write_refusal; then
    ok "mig157.2" "migration replay, catalogue and ledger checks executed; static https-only policy/migration/write-edge assertions hold"
    ok "KBR.CONNECTIONS.1991" "the unbound #1991 key is literally tagged in the dedicated Rust test and harness (migration replay and ledger checks executed; source assertions static; the Rust test executes in CI)"
  else
    bad "mig157.2" "plaintext write refusal check failed"
    bad "KBR.CONNECTIONS.1991" "the #1991 key failed"
  fi
fi

if [ -z "$only" ] || [ "$only" = "KBR.CONNECTIONS.2070" ]; then
  if check_bug0157_3; then
    ok "bug0157.3" "gate-affected --self-test executed the #2070 migration-edit refusal, migration ledger consistent, write path refuses a plaintext destination"
    ok "KBR.CONNECTIONS.2070" "the unbound #2070 key is literally tagged in the dedicated Rust test and harness (gate-affected --self-test and migration ledger executed; source assertions static; the Rust test executes in CI)"
  else
    bad "bug0157.3" "migration ledger or plaintext write refusal check failed"
    bad "KBR.CONNECTIONS.2070" "the #2070 key failed"
  fi
fi

if [ -z "$only" ] || [ "$only" = "KBR.CONNECTIONS.2484" ]; then
  if check_u8_p4_1_parts; then
    ok "U8.P4.1" "executed check-registry-invariants.py --check and --self-test; analyse.vision/analyse.ocr asserted in every mirror"
    ok "KBR.CONNECTIONS.2484" "the unbound #2484 key is literally tagged; check-registry-invariants.py --check and --self-test execute and the mirrors are asserted statically"
  else
    bad "U8.P4.1" "registry invariant or mirror check failed"
    bad "KBR.CONNECTIONS.2484" "the #2484 key failed"
  fi
fi

if [ -z "$only" ] || [ "$only" = "KBR.CONNECTIONS.2770" ]; then
  part=0
  if check_search_source && check_search_test \
      a_primary_provider_query_returns_titled_deduplicated_http_results "WS-SEARCH-BING-1"; then
    ok "WS-SEARCH-BING-1" "primary provider query returns titled deduped http results within limit and is cached (executed check-egress --check plus static test-presence assertion; the Rust test executes in CI)"
  else
    bad "WS-SEARCH-BING-1" "search primary-provider test/artefact check failed"
    part=1
  fi
  if check_search_source && check_search_test \
      a_failed_primary_falls_back_once_and_all_failures_are_a_named_502 "WS-SEARCH-FALLBACK-2"; then
    ok "WS-SEARCH-FALLBACK-2" "a failed primary falls back once and every provider failing is a named 502 (executed check-egress --check plus static test-presence assertion; the Rust test executes in CI)"
  else
    bad "WS-SEARCH-FALLBACK-2" "search fallback test/artefact check failed"
    part=1
  fi
  if check_search_source && check_search_test \
      malformed_queries_are_refused_before_any_fetch "WS-SEARCH-REFUSAL-3"; then
    ok "WS-SEARCH-REFUSAL-3" "malformed queries are refused 422 before any fetch (executed check-egress --check plus static test-presence assertion; the Rust test executes in CI)"
  else
    bad "WS-SEARCH-REFUSAL-3" "search refusal test/artefact check failed"
    part=1
  fi
  if [ "$part" -eq 0 ]; then
    ok "KBR.CONNECTIONS.2770" "the three unbound #2770 keys are literally tagged in the dedicated Rust tests and harness (check-egress --check executes; source/test assertions static; the Rust tests execute in CI)"
  else
    bad "KBR.CONNECTIONS.2770" "one or more #2770 keys failed"
  fi
fi

exit "$([ "$fail" -eq 0 ] && printf 0 || printf 1)"
