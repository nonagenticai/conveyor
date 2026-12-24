#!/usr/bin/env bash
# tenant_rollup.sh — #2441 connections / tenant-provisioning acceptance harness.
#
# @verify=RUP-TENANT.1 — seven registered rows and typed probe states; live harness NOT-RUN without env
# @verify=RUP-TENANT.2 — measured consumer calls and the honest gaps (vlm/ocr, video_gen, media.generate_image)
# @verify=RUP-TENANT.3 — signup intake queued; unbound Telegram sender refused; bound approver decides
# @verify=RUP-TENANT.4 — approved request provisions tenant, first user and the one-time licence token once
# @verify=RUP-TENANT.5 — removal, removal-retry and resolve lifecycle with retained evidence
#
# Usage: bash scripts/ci/tests/tenant_rollup.sh [RUP-TENANT.1|RUP-TENANT.2|RUP-TENANT.3|RUP-TENANT.4|RUP-TENANT.5]
#
# Offline binding witness only: no compiling `cargo` runs here. scenario_attest executes this
# harness on a cold ubuntu-latest checkout with a 300 s bound (`--run-exec`); the dedicated Rust
# tests in crates/api/tests/tenant_rollup.rs compile and run in preflight.yml and the ci-public
# checks-shard nextest suites. This harness asserts every scenario carries a literal
# verify tag (RUP-TENANT.1 through RUP-TENANT.5) on a non-ignored test, checks the committed receipts and the
# delivered signup/removal seams the tests exercise, and runs verify_id_audit on its own verdict
# lines; the `ok: <id>` lines print only on success.
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-}"
case "$only" in
  ""|RUP-TENANT.1|RUP-TENANT.2|RUP-TENANT.3|RUP-TENANT.4|RUP-TENANT.5) ;;
  *)
    echo "tenant_rollup: unknown scenario: $only" >&2
    exit 2
    ;;
esac

TEST_FILE="crates/api/tests/tenant_rollup.rs"
fail=0
bad() { echo "FAIL: $1" >&2; fail=1; }

if [ ! -f "$ROOT/$TEST_FILE" ]; then
  echo "FAIL: $TEST_FILE is missing" >&2
  exit 1
fi
if grep -q '#\[ignore' "$ROOT/$TEST_FILE"; then
  echo "FAIL: a dedicated test in $TEST_FILE is #[ignore]d" >&2
  exit 1
fi

check_key() { # scenario-id key
  local id="$1" key="$2"
  if ! grep -qF "@verify=${key}" "$ROOT/$TEST_FILE"; then
    bad "$id: literal @verify=${key} is missing from $TEST_FILE"
  fi
}

check_seam() { # label needle file
  local label="$1" needle="$2" file="$3"
  if ! grep -qF "$needle" "$ROOT/$file"; then
    bad "$label: the seam '$needle' is missing from $file"
  fi
}

evidence_py() {
  python3 -I - "$ROOT" <<'PY'
import json
import sys
from pathlib import Path

root = Path(sys.argv[1])
base = root / "docs/evidence/live-connections/2026-12-14"
rows = json.loads((base / "rows.json").read_text())["services"]
probes = json.loads((base / "probes.json").read_text())
calls = json.loads((base / "calls.json").read_text())
readme = (base / "README.md").read_text()

seven = ["inference", "tts", "asr", "image_gen", "vlm", "ocr", "laya"]
by_name = {row["service"]: row for row in rows}
for name in seven:
    assert name in by_name, f"missing row {name}"
    assert by_name[name]["source"] in ("tenant", "env"), f"row source {name}"
assert by_name["video_gen"]["source"] == "unconfigured", "video_gen unconfigured"
for name in ("inference", "tts", "asr", "laya"):
    assert probes[name]["state"] == "reachable" and probes[name]["http_status"] == 200, name
for name in ("vlm", "ocr"):
    assert probes[name]["state"] == "unexpected_status", name
    assert probes[name]["http_status"] == 404, name
assert probes["image_gen"]["state"] == "reachable", "image_gen env probe"
assert "video_gen" not in probes, "video_gen was never probed"
print("ok: RUP-TENANT.1")

for action in ("produce.speech", "media.transcribe", "produce.script", "laya.classify"):
    assert action in calls, f"missing measured call {action}"
assert "media.generate_image" not in calls, "media.generate_image is NOT-RUN"
assert "media.generate_image" in readme and "NOT-RUN" in readme, "image gap recorded"
assert "vlm and ocr answer 404" in readme and "#2474" in readme, "vlm/ocr gap recorded"
assert "video_gen" in readme and "unconfigured" in readme, "video_gen gap recorded"
print("ok: RUP-TENANT.2")
PY
}

if [ -z "$only" ] || [ "$only" = "RUP-TENANT.1" ]; then
  check_key RUP-TENANT.1 RUP-TENANT.1
  check_seam RUP-TENANT.1 "scripts/ci/tests/service_connections_live.sh" "$TEST_FILE"
fi

if [ -z "$only" ] || [ "$only" = "RUP-TENANT.2" ]; then
  check_key RUP-TENANT.2 RUP-TENANT.2
  check_seam RUP-TENANT.2 "media.generate_image" "$TEST_FILE"
fi

if [ -z "$only" ] || [ "$only" = "RUP-TENANT.3" ]; then
  check_key RUP-TENANT.3 RUP-TENANT.3
  check_seam RUP-TENANT.3 "signup_approver_required" "crates/api/src/routes/signup.rs"
  check_seam RUP-TENANT.3 "pub async fn telegram_decision" "crates/api/src/routes/signup.rs"
  check_seam RUP-TENANT.3 "/api/signup-approvals/intake" "crates/api/src/routes/signup.rs"
fi

if [ -z "$only" ] || [ "$only" = "RUP-TENANT.4" ]; then
  check_key RUP-TENANT.4 RUP-TENANT.4
  check_seam RUP-TENANT.4 "seal_licence_token" "crates/api/src/provisioning.rs"
  check_seam RUP-TENANT.4 "pub(crate) async fn provision_tenant" "crates/api/src/provisioning.rs"
fi

if [ -z "$only" ] || [ "$only" = "RUP-TENANT.5" ]; then
  check_key RUP-TENANT.5 RUP-TENANT.5
  check_seam RUP-TENANT.5 "/api/signup-approvals/{id}/removal" "crates/api/src/routes/signup.rs"
  check_seam RUP-TENANT.5 "/api/signup-approvals/{id}/removal-retry" "crates/api/src/routes/signup.rs"
  check_seam RUP-TENANT.5 "/api/signup-approvals/{id}/resolve" "crates/api/src/routes/signup.rs"
fi

if [ -z "$only" ] || [ "$only" = "RUP-TENANT.1" ] || [ "$only" = "RUP-TENANT.2" ]; then
  if ! evidence_py >/dev/null 2>/tmp/tenant_rollup_evidence.err; then
    bad "evidence verifier failed: $(tail -n 2 /tmp/tenant_rollup_evidence.err | tr '\n' ' ')"
  fi
fi

if ! python3 -I "$ROOT/scripts/ci/verify_id_audit.py" --fail-on missing-id \
  --json "$ROOT/scripts/ci/tests/tenant_rollup.sh" >/dev/null; then
  bad "verify_id_audit refused the harness verdict lines"
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi

emits() {
  [ -z "$only" ] || [ "$1" = "$only" ]
}

if emits RUP-TENANT.1; then echo "ok: RUP-TENANT.1 the seven rows and their typed probe states are recorded and bound"; fi
if emits RUP-TENANT.2; then echo "ok: RUP-TENANT.2 the measured consumer calls and the honest gaps are recorded and bound"; fi
if emits RUP-TENANT.3; then echo "ok: RUP-TENANT.3 the signup intake and bound Telegram approver decision are bound"; fi
if emits RUP-TENANT.4; then echo "ok: RUP-TENANT.4 the approved provisioning, first user and one-time token are bound"; fi
if emits RUP-TENANT.5; then echo "ok: RUP-TENANT.5 the removal, removal-retry and resolve lifecycle is bound"; fi
exit 0
