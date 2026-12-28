#!/usr/bin/env bash
# keybind_gap_superseded-fixes.sh — gap unit #3422: bind the unbound closed-unit @verify keys of
# the superseded readiness, walk, S18 follow-up, seed and turn-ceiling fixes (#1914 #1917 #1924
# #1942 #1954 #2042) to dedicated offline checks.
#
# Strict owner ruling 2026-12-22: no legacy tagging of successor keys on existing tests; each
# check here is a dedicated new check or a dedicated new test file for the closed unit's
# scenarios.
#
# Offline and deterministic: no network, no gh, no database, no Rust compile, no Playwright.
# Every verdict line carries its id literally so
# `python3 scripts/ci/verify_id_audit.py scripts/ci/tests/keybind_gap_superseded-fixes.sh`
# classes every declared id emitted.
#
# Two modes are live on purpose and explicit (omitted from the no-argument offline run):
# `readiness-endpoints-live` (#1917 P2) executes the issue's read-only Verify probe (deployment
# readyReplicas/replicas = 2/2 and the public /health = 200) and never reports ok without running
# it; KEYBIND_WITNESS=<path> writes the executed probe receipt. `readiness-cause-recorded`
# (#1917 P3) reads the live incident card, its linked postmortem governed asset and the approval
# gate back (cards.get / governed_assets.get / approvals.list), requires the approved human
# no-action mitigation record and a postmortem naming the mechanism, evidence line, timeline and
# detection gap, and refuses a record whose checker accepts a mutated postmortem.
# `KBR.SUPERSEDED.1917` is the offline aggregation over the committed executed receipts
# docs/evidence/readiness/2026-12-22-endpoints-live.json and
# docs/evidence/readiness/2026-12-23-cause-recorded.json, and it invokes the cause-recorded
# checker over the committed read-back fixtures 2026-12-23-incident-card-readback.json,
# 2026-12-23-postmortem-readback.json and 2026-12-23-approval-readback.json.
#
# @verify=KBR.SUPERSEDED.1914
# @verify=KBR.SUPERSEDED.1917
# @verify=readiness-endpoints-live
# @verify=readiness-cause-recorded
# @verify=KBR.SUPERSEDED.1924
# @verify=KBR.SUPERSEDED.1942
# @verify=SESSRETRY.2
# @verify=TURNLEVER.1
# @verify=TURNLEVER.2
# @verify=KBR.SUPERSEDED.1954
# @verify=seed-status.1
# @verify=KBR.SUPERSEDED.2042
# @verify=TURNCEIL.4
#
# Usage: bash scripts/ci/tests/keybind_gap_superseded-fixes.sh [<id>]   (no argument = every scenario)
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

# A dedicated Rust test module runs only when its crate's tests/all.rs registers it; a text
# check alone never proves the module compiles (validator finding).
if ! python3 -I - "$ROOT" <<'PY'
import sys
from pathlib import Path
root = Path(sys.argv[1])
for rel in ("crates/api/tests/keybind_gap_readiness.rs",):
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
case "$only" in
  ""|KBR.SUPERSEDED.1914|api-readiness-bounded|api-readiness-fails-on-a-dead-dependency|api-readiness-probe-headroom|readiness-probe-budget|KBR.SUPERSEDED.1917|readiness-endpoints-live|readiness-cause-recorded|KBR.SUPERSEDED.1924|P3.1.1|P3.2.1|KBR.SUPERSEDED.1942|SESSRETRY.2|TURNLEVER.1|TURNLEVER.2|KBR.SUPERSEDED.1954|seed-status.1|KBR.SUPERSEDED.2042|TURNCEIL.4) ;;
  *) echo "keybind_gap_superseded-fixes: unknown id: $only" >&2; exit 2 ;;
esac

fail=0
ok() { printf 'ok: %s %s\n' "$1" "$2"; }
bad() { printf 'FAIL: %s %s\n' "$1" "$2"; fail=1; }

# ── #1914 — readiness is fast, bounded and honest (api-readiness-*) ──────────────────────────
if [ -z "$only" ] || [ "$only" = "KBR.SUPERSEDED.1914" ] || [ "$only" = "api-readiness-bounded" ] || [ "$only" = "api-readiness-fails-on-a-dead-dependency" ] || [ "$only" = "api-readiness-probe-headroom" ]; then
  p=0
  if ! python3 -I - "$ROOT" <<'PY'
import sys
from pathlib import Path

root = Path(sys.argv[1])
health = (root / "crates/api/src/routes/health.rs").read_text(encoding="utf-8")
test_path = root / "crates/api/tests/keybind_gap_readiness.rs"
if not test_path.is_file():
    raise SystemExit("FAIL: the dedicated readiness test file is missing")
test = test_path.read_text(encoding="utf-8")

for needle in (
    "pub const READINESS_TTL: Duration = Duration::from_secs(30);",
    "pub const FINGERPRINT_TTL: Duration = READINESS_TTL;",
    "pub const SWEEP_TIMEOUT: Duration = Duration::from_secs(10);",
    "if let Err(error) = conveyor_store::ping(&state.pool).await",
    'return Err(ApiError::service_unavailable("database is not ready"));',
    "state.readiness.fresh(&fingerprint)",
    "if state.readiness.matches(&fingerprint)",
    "spawn_fingerprint_refresh(&state)",
    "tokio::time::timeout(SWEEP_TIMEOUT, action_surface(",
):
    if needle not in health:
        raise SystemExit(f"FAIL: health.rs lost the bounded readiness path: {needle}")

bounded = (
    "/// @verify" "=api-readiness-bounded",
    "async fn readiness_answers_twenty_calls_below_the_latency_budget",
    "for probe in 0..20",
    "durations.push(started.elapsed());",
    "let p95 = durations[18];",
    "Duration::from_millis(300)",
)
dead = (
    "/// @verify" "=api-readiness-fails-on-a-dead-dependency",
    "async fn a_dead_database_fails_readiness",
    "running.state.pool.close().await;",
    "503",
)
headroom = (
    "/// @verify" "=api-readiness-probe-headroom",
    "async fn repeated_probes_stay_well_inside_the_probe_timeout",
    "let mut slowest = Duration::ZERO;",
    ".timeout(Duration::from_secs(1))",
    "Duration::from_millis(750)",
)
for label, needles in (("bounded", bounded), ("dead-dependency", dead), ("headroom", headroom)):
    for needle in needles:
        if needle not in test:
            raise SystemExit(f"FAIL: the dedicated {label} readiness test lacks {needle!r}")
print("ok: the cached readiness route and the dedicated scenario tests hold")
PY
  then
    p=1
  fi
  if [ "$p" -eq 0 ]; then
    ok "api-readiness-bounded" "the readiness route serves from the bounded cache (READINESS_TTL/FINGERPRINT_TTL/SWEEP_TIMEOUT, off-path refresh) and the dedicated new test measures 20 calls with p95 < 300 ms (static route check; the new Rust test crates/api/tests/keybind_gap_readiness.rs runs via cargo-guard/CI)"
    ok "api-readiness-fails-on-a-dead-dependency" "health.rs fails readiness with a 503 when conveyor_store::ping errors, and the dedicated new test closes the pool and asserts 503 (static route check; dedicated Rust test runs via cargo-guard/CI)"
    ok "api-readiness-probe-headroom" "the readiness route answers from the cached path and the dedicated new test drives 20 probes under a 1 s probe client timeout with >=750 ms reported headroom (static route check; dedicated Rust test runs via cargo-guard/CI)"
    ok "KBR.SUPERSEDED.1914" "closed-unit #1914 scenarios are bound to the dedicated readiness tests"
  else
    bad "api-readiness-bounded" "the readiness bounded check failed"
    bad "api-readiness-fails-on-a-dead-dependency" "the readiness dead-dependency check failed"
    bad "api-readiness-probe-headroom" "the readiness headroom check failed"
    bad "KBR.SUPERSEDED.1914" "closed-unit #1914 scenarios failed"
  fi
fi

# ── #1917 P1 — readiness answers inside the 1 s probe budget (readiness-probe-budget) ───────
if [ -z "$only" ] || [ "$only" = "readiness-probe-budget" ] || [ "$only" = "KBR.SUPERSEDED.1917" ]; then
  p=0
  if ! python3 -I - "$ROOT" <<'PY'
import sys
from pathlib import Path

root = Path(sys.argv[1])
health = (root / "crates/api/src/routes/health.rs").read_text(encoding="utf-8")
test = (root / "crates/api/tests/keybind_gap_readiness.rs").read_text(encoding="utf-8")
if "pub const READINESS_TTL: Duration = Duration::from_secs(30);" not in health:
    raise SystemExit("FAIL: health.rs has no readiness TTL bound")
if "pub const SWEEP_TIMEOUT: Duration = Duration::from_secs(10);" not in health:
    raise SystemExit("FAIL: health.rs has no bounded sweep timeout")
for needle in (
    "/// @verify" "=readiness-probe-budget",
    "async fn every_probe_answers_200_inside_the_one_second_budget",
    ".timeout(Duration::from_secs(1))",
    "for probe in 0..20",
    "elapsed < Duration::from_secs(1)",
):
    if needle not in test:
        raise SystemExit(f"FAIL: the dedicated probe-budget test lacks {needle!r}")
print("ok: the dedicated probe-budget scenario test and bounded readiness path hold")
PY
  then
    p=1
  fi
  if [ "$p" -eq 0 ]; then
    ok "readiness-probe-budget" "the readiness route is cached/bounded and the dedicated new test asserts every one of 20 probes answers 200 inside the 1 s probe budget (static route check; dedicated Rust test runs via cargo-guard/CI; the live per-pod curl was the #1918 deployment fix)"
  else
    bad "readiness-probe-budget" "the readiness probe-budget check failed"
  fi
fi

# ── #1917 P2 — the deployment is 2/2 ready and the public /health answers 200 ───────────────
# Executes the issue's read-only Verify probe against the live deployment. Explicit mode only
# (never part of the no-argument offline run); never ok without running the probe.
if [ "$only" = "readiness-endpoints-live" ]; then
  live_ok=0
  live_ssh="${KEYBIND_LIVE_SSH:-}"
  live_key="${KEYBIND_LIVE_SSH_KEY:-}"
  live_url="${KEYBIND_LIVE_HEALTH_URL:-https://conveyor.nonagentic.ai/health}"
  checked_at=$(date -u +%Y-%m-%dT%H:%M:%SZ)
  ready=""
  code=""
  if [ -z "$live_ssh" ] || [ -z "$live_key" ]; then
    bad "readiness-endpoints-live" "KEYBIND_LIVE_SSH and KEYBIND_LIVE_SSH_KEY must name the control-plane ssh target (no private host is committed to this repo)"
  else
    ready=$(ssh -o ConnectTimeout=6 -o BatchMode=yes -i "$live_key" -o IdentitiesOnly=yes "$live_ssh" "sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n conveyor get deploy conveyor -o jsonpath='{.status.readyReplicas}/{.status.replicas}'" 2>/dev/null || true)
    code=$(curl -sS -m 8 -o /dev/null -w '%{http_code}' "$live_url" 2>/dev/null || true)
    if [ "$ready" = "2/2" ] && [ "$code" = "200" ]; then
      live_ok=1
      ok "readiness-endpoints-live" "live probe at $checked_at: kubectl -n conveyor deploy conveyor ready $ready; GET $live_url -> HTTP $code (executed live probe)"
    else
      bad "readiness-endpoints-live" "live probe at $checked_at: ready replicas '${ready:-unreachable}' (want 2/2); GET $live_url -> '${code:-unreachable}' (want 200)"
    fi
  fi
  if [ -n "${KEYBIND_WITNESS:-}" ]; then
    python3 -I - "$KEYBIND_WITNESS" "$checked_at" "$ready" "$code" "$live_url" "$live_ok" <<'PY'
import json
import sys
from pathlib import Path

path, at, ready, code, url, ok = sys.argv[1:7]
doc = {
    "scenario": "readiness-endpoints-live",
    "issue": 1917,
    "checked_at": at,
    "commands": [
        "ssh <control-plane from KEYBIND_LIVE_SSH> sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml "
        "kubectl -n conveyor get deploy conveyor -o jsonpath='{.status.readyReplicas}/{.status.replicas}'",
        f"curl -sS -o /dev/null -w '%{{http_code}}' {url}",
    ],
    "observed": {"ready_replicas": ready or "unreachable", "health_http_code": code or "unreachable"},
    "expected": {"ready_replicas": "2/2", "health_http_code": "200"},
    "result": "ok" if ok == "1" else "FAIL",
}
target = Path(path)
target.parent.mkdir(parents=True, exist_ok=True)
target.write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")
PY
  fi
fi

# ── #1917 P3 — the recorded incident card and postmortem name the cause ─────────────────────
# Executes the issue's read-only Verify probe against the live record: reads the incident card
# (cards.get) and its linked postmortem governed asset (governed_assets.get) back and requires
# the cause-recorded checker to accept them. Explicit mode only; never ok without running it.
if [ "$only" = "readiness-cause-recorded" ]; then
  cause_ok=0
  cause_ssh="${KEYBIND_LIVE_SSH:-}"
  cause_key="${KEYBIND_LIVE_SSH_KEY:-}"
  cause_id="${KEYBIND_INCIDENT_ID:-01a2a2f2-7cc0-7541-9e77-ed7f60b668c6}"
  cause_at=$(date -u +%Y-%m-%dT%H:%M:%SZ)
  cause_asset=""
  if [ -z "$cause_ssh" ] || [ -z "$cause_key" ]; then
    bad "readiness-cause-recorded" "KEYBIND_LIVE_SSH and KEYBIND_LIVE_SSH_KEY must name the control-plane ssh target (no private host is committed to this repo)"
  elif ! python3 -I scripts/ci/tests/test_keybind_gap_readiness_cause.py >/dev/null 2>&1; then
    bad "readiness-cause-recorded" "the negative fixture for the cause-recorded checker failed (a mutated postmortem must be refused)"
  else
    cause_dir=$(mktemp -d)
    printf '{"input":{"id":"%s"}}' "$cause_id" | ssh -o ConnectTimeout=6 -o BatchMode=yes -i "$cause_key" -o IdentitiesOnly=yes "$cause_ssh" "sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n conveyor exec -i deploy/conveyor -- conveyor admin action invoke --tenant nonagentic --name cards.get --input /dev/stdin" > "$cause_dir/card.json" 2>/dev/null || true
    cause_asset=$(python3 -I - "$cause_dir/card.json" <<'PY'
import json
import sys

try:
    doc = json.load(open(sys.argv[1], encoding="utf-8"))
except (OSError, ValueError):
    raise SystemExit(0)
card = doc.get("card", doc) if isinstance(doc, dict) else {}
meta = card.get("meta") if isinstance(card.get("meta"), dict) else {}
value = meta.get("postmortem_asset_id")
print(value if isinstance(value, str) else "")
PY
)
    if [ -z "$cause_asset" ]; then
      bad "readiness-cause-recorded" "live read-back at $cause_at: incident card $cause_id has no postmortem asset to read (or the card could not be read back)"
    else
      printf '{"input":{"id":"%s"}}' "$cause_asset" | ssh -o ConnectTimeout=6 -o BatchMode=yes -i "$cause_key" -o IdentitiesOnly=yes "$cause_ssh" "sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n conveyor exec -i deploy/conveyor -- conveyor admin action invoke --tenant nonagentic --name governed_assets.get --input /dev/stdin" > "$cause_dir/asset.json" 2>/dev/null || true
      printf '{"input":{"card_id":"%s","limit":20}}' "$cause_id" | ssh -o ConnectTimeout=6 -o BatchMode=yes -i "$cause_key" -o IdentitiesOnly=yes "$cause_ssh" "sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n conveyor exec -i deploy/conveyor -- conveyor admin action invoke --tenant nonagentic --name approvals.list --input /dev/stdin" > "$cause_dir/approvals.json" 2>/dev/null || true
      if python3 -I scripts/ci/tests/keybind_gap_readiness_cause.py "$cause_dir/card.json" "$cause_dir/asset.json" "$cause_dir/approvals.json" >/dev/null 2>&1; then
        cause_ok=1
        ok "readiness-cause-recorded" "live read-back at $cause_at: incident card $cause_id (type incident, service conveyor, triaged, mitigated with action=none no_action_required=true, resolved) with approved human gate, and postmortem governed asset $cause_asset name the mechanism, evidence line, timeline and detection gap; no cluster write performed"
      else
        bad "readiness-cause-recorded" "live read-back at $cause_at: incident card $cause_id, postmortem asset '${cause_asset:-none}' or the approved ops.mitigate read-back does not name the mechanism, evidence line and detection gap (or the card is not resolved with an approved no-action mitigation)"
      fi
    fi
    if [ -n "${KEYBIND_WITNESS:-}" ]; then
      python3 -I - "$KEYBIND_WITNESS" "$cause_at" "$cause_id" "$cause_asset" "$cause_ok" "$cause_dir/card.json" <<'PY'
import json
import sys
from pathlib import Path

path, at, incident, asset, ok, card_path = sys.argv[1:7]
approval_id = None
try:
    card_doc = json.load(open(card_path, encoding="utf-8"))
    meta = ((card_doc.get("card") or card_doc).get("meta") or {})
    value = (meta.get("mitigation") or {}).get("approval_id")
    approval_id = value if isinstance(value, str) else None
except (OSError, ValueError, AttributeError):
    pass
doc = {
    "scenario": "readiness-cause-recorded",
    "issue": 1917,
    "checked_at": at,
    "incident_card_id": incident,
    "approval_id": approval_id,
    "postmortem_asset_id": asset or None,
    "result": "ok" if ok == "1" else "FAIL",
}
target = Path(path)
target.parent.mkdir(parents=True, exist_ok=True)
target.write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")
PY
    fi
    rm -rf "$cause_dir"
  fi
fi

# The cause-recorded checker's offline negative fixture runs in the ordinary offline pass too.
if [ -z "$only" ]; then
  if python3 -I scripts/ci/tests/test_keybind_gap_readiness_cause.py >/dev/null 2>&1; then
    ok "cause-recorded-checker-fixture" "the #1917 cause-recorded checker accepts the complete record and refuses a mutated postmortem, a cluster-write mitigation and an unlinked asset (offline negative fixture)"
  else
    bad "cause-recorded-checker-fixture" "the #1917 cause-recorded checker negative fixture failed"
  fi
fi

# ── #1917 — the closed-unit aggregation over the recorded executed evidence ─────────────────
# Offline: validates the committed receipts from the executed live probes (2026-12-22 endpoints
# probe; 2026-12-23 incident card + postmortem + approval read-backs), invokes the cause-recorded
# checker over the committed read-back fixtures, and proves the checker refuses a mutated
# postmortem, a wrong or missing approval and an unlinked asset.
if [ "$only" = "KBR.SUPERSEDED.1917" ]; then
  p=0
  if ! python3 -I - "$ROOT" <<'PY'
import hashlib
import json
import sys
from pathlib import Path

root = Path(sys.argv[1])
endpoints = json.loads((root / "docs/evidence/readiness/2026-12-22-endpoints-live.json").read_text(encoding="utf-8"))
if endpoints.get("result") != "ok":
    raise SystemExit("FAIL: readiness-endpoints-live receipt is not ok")
if endpoints.get("observed") != {"ready_replicas": "2/2", "health_http_code": "200"}:
    raise SystemExit("FAIL: readiness-endpoints-live receipt does not record 2/2 ready and HTTP 200")
cause = json.loads((root / "docs/evidence/readiness/2026-12-23-cause-recorded.json").read_text(encoding="utf-8"))
if cause.get("result") != "ok":
    raise SystemExit("FAIL: readiness-cause-recorded receipt is not ok")
obs = cause.get("observed") or {}
if obs.get("state") != "resolved" or obs.get("cluster_write_performed") is not False:
    raise SystemExit("FAIL: readiness-cause-recorded receipt is not a resolved no-cluster-write record")
mit = obs.get("mitigation") or {}
if mit.get("action") != "none" or mit.get("no_action_required") is not True or not mit.get("approval_id"):
    raise SystemExit("FAIL: readiness-cause-recorded receipt lacks the no-action mitigation approval record")
asset = json.loads((root / "docs/evidence/readiness/2026-12-23-postmortem-readback.json").read_text(encoding="utf-8"))
body_sha = hashlib.sha256((asset.get("body") or "").encode()).hexdigest()
if body_sha != (obs.get("postmortem") or {}).get("body_sha256"):
    raise SystemExit("FAIL: the postmortem read-back body sha256 does not match the receipt")
print("ok: the recorded readiness live probes and cause receipt hold")
PY
  then
    p=1
  fi
  # The checks are derived from the committed read-backs by the checker, not from the receipt's
  # self-declared booleans: a mutated postmortem or a wrong/missing approval must fail here.
  if ! python3 -I scripts/ci/tests/keybind_gap_readiness_cause.py \
      docs/evidence/readiness/2026-12-23-incident-card-readback.json \
      docs/evidence/readiness/2026-12-23-postmortem-readback.json \
      docs/evidence/readiness/2026-12-23-approval-readback.json >/dev/null 2>&1; then
    p=1
  fi
  fx=0
  python3 -I scripts/ci/tests/test_keybind_gap_readiness_cause.py >/dev/null 2>&1 || fx=1
  if [ "$p" -eq 0 ] && [ "$fx" -eq 0 ]; then
    ok "KBR.SUPERSEDED.1917" "closed-unit #1917 scenarios are bound: readiness-probe-budget (dedicated test), readiness-endpoints-live (executed 2026-12-22 probe receipt, 2/2 ready, /health 200) and readiness-cause-recorded (executed 2026-12-23 live read-back receipt: incident card resolved with no-action mitigation, postmortem names mechanism, evidence line, timeline and detection gap; checker refuses a mutated postmortem)"
  else
    bad "KBR.SUPERSEDED.1917" "closed-unit #1917 scenarios failed: recorded-evidence check p=$p, negative fixture fx=$fx"
  fi
fi

# ── #1924 — walk coverage instrument reads the whole population and publishes it (P3.1.1/P3.2.1)
if [ -z "$only" ] || [ "$only" = "KBR.SUPERSEDED.1924" ] || [ "$only" = "P3.1.1" ] || [ "$only" = "P3.2.1" ]; then
  p311=1
  p321=1
  python3 -I scripts/ci/tests/test_keybind_gap_walk.py P3.1.1 >/dev/null 2>&1 && p311=0
  python3 -I scripts/ci/tests/test_keybind_gap_walk.py P3.2.1 >/dev/null 2>&1 && p321=0
  if [ "$p311" -eq 0 ]; then
    ok "P3.1.1" "the walk coverage instrument verifies every route and action only from job-backed executed scenario evidence, accepts only signed/unexpired exclusions (signer, reason, disposition), refuses a zero/unexecuted or partial record, and accepts an absent census route (executed python fixture test)"
  else
    bad "P3.1.1" "the walk coverage population/exclusion check failed"
  fi
  if [ "$p321" -eq 0 ]; then
    ok "P3.2.1" "the published walk-coverage record carries the counts and the executed-evidence baseline sha; require-walk-verified.py refuses zero/unverified/partial records and accepts fully verified/absent records before the walk-live ref update (executed python test)"
  else
    bad "P3.2.1" "the walk publish-guard/record check failed"
  fi
  if [ "$p311" -eq 0 ] && [ "$p321" -eq 0 ]; then
    ok "KBR.SUPERSEDED.1924" "closed-unit #1924 scenarios are bound"
  else
    bad "KBR.SUPERSEDED.1924" "closed-unit #1924 scenarios failed"
  fi
fi

# ── #1942 — S18 follow-ups: evidence record + retry path (SESSRETRY.2/TURNLEVER.1/TURNLEVER.2)
if [ -z "$only" ] || [ "$only" = "KBR.SUPERSEDED.1942" ] || [ "$only" = "SESSRETRY.2" ] || [ "$only" = "TURNLEVER.1" ] || [ "$only" = "TURNLEVER.2" ]; then
  p_t1=0
  if ! python3 -I - "$ROOT" <<'PY'
import sys
from pathlib import Path

root = Path(sys.argv[1])
evidence = (root / "docs/evidence/2026-12-09-s18-followups.md").read_text(encoding="utf-8")
for needle in (
    "01a261a4-1352-7775-aa20-cd0dc420a84e",
    "denominator 8",
    "agent.turn_limit",
    "**7**",
    "TURNLEVER.1 is met",
):
    if needle not in evidence:
        raise SystemExit(f"FAIL: TURNLEVER.1 evidence lacks {needle!r}")
print("ok: TURNLEVER.1 recorded split names agent.turn_limit as dominant with its denominator")
PY
  then
    p_t1=1
  fi
  p_t2=0
  if ! python3 -I - "$ROOT" <<'PY'
import sys
from pathlib import Path

root = Path(sys.argv[1])
evidence = (root / "docs/evidence/2026-12-09-s18-followups.md").read_text(encoding="utf-8")
for needle in (
    "01a26288-7fae-712e-a666-e65903afd8d9",
    "5 resolved, 1 unresolved, 9 withheld",
    "resolved ≥ 7",
    "keep is refused",
    "reverted to `max_iterations: 20` (v8)",
):
    if needle not in evidence:
        raise SystemExit(f"FAIL: TURNLEVER.2 evidence lacks {needle!r}")
print("ok: TURNLEVER.2 recorded the 32-turn probe, threshold and keep-refused revert")
PY
  then
    p_t2=1
  fi
  p_sr=0
  if ! python3 -I - "$ROOT" <<'PY'
import sys
from pathlib import Path

root = Path(sys.argv[1])
evidence = (root / "docs/evidence/2026-12-09-s18-followups.md").read_text(encoding="utf-8")
producer = (root / "apps/server/src/benchmark_producer.rs").read_text(encoding="utf-8")
producer_test = (root / "apps/server/tests/benchmark_producer.rs").read_text(encoding="utf-8")
for needle in (
    "`SESSRETRY.2`) is **met** on run `01a261a4-",
    "zero session-start timeouts",
    "retry path itself was exercised on run `01a2616f-",
    "attempts 1→3",
):
    if needle not in evidence:
        raise SystemExit(f"FAIL: SESSRETRY.2 evidence lacks {needle!r}")
for needle in (
    "the case session is not ready: {error}",
    "JobFailure::retryable",
):
    if needle not in producer:
        raise SystemExit(f"FAIL: the producer retry path lacks {needle!r}")
if "async fn session_not_ready_is_retryable" not in producer_test:
    raise SystemExit("FAIL: benchmark_producer lacks the retryable session test")
print("ok: SESSRETRY.2 recorded zero start-timeout withholding and the retry path exists")
PY
  then
    p_sr=1
  fi
  if [ "$p_t1" -eq 0 ]; then
    ok "TURNLEVER.1" "docs/evidence/2026-12-09-s18-followups.md records run 01a261a4 with agent.turn_limit 7 of 8 withheld reasons as dominant and TURNLEVER.1 met (record artefact check)"
  else
    bad "TURNLEVER.1" "the TURNLEVER.1 evidence-record check failed"
  fi
  if [ "$p_t2" -eq 0 ]; then
    ok "TURNLEVER.2" "docs/evidence/2026-12-09-s18-followups.md records the 32-turn probe run 01a26288 (5 resolved, 1 unresolved, 9 withheld) against the pre-registered threshold resolved ≥ 7, keep refused and v8 reverted (record artefact check)"
  else
    bad "TURNLEVER.2" "the TURNLEVER.2 evidence-record check failed"
  fi
  if [ "$p_sr" -eq 0 ]; then
    ok "SESSRETRY.2" "docs/evidence/2026-12-09-s18-followups.md records SESSRETRY.2 met on run 01a261a4 with zero start-timeout withholding and the retry exercised on run 01a2616f; benchmark_producer.rs carries JobFailure::retryable for an unready session and its test (record + source check)"
  else
    bad "SESSRETRY.2" "the SESSRETRY.2 evidence/retry check failed"
  fi
  if [ "$p_t1" -eq 0 ] && [ "$p_t2" -eq 0 ] && [ "$p_sr" -eq 0 ]; then
    ok "KBR.SUPERSEDED.1942" "closed-unit #1942 scenarios are bound"
  else
    bad "KBR.SUPERSEDED.1942" "closed-unit #1942 scenarios failed"
  fi
fi

# ── #1954 — the closed projects' seed status reads closed (seed-status.1) ───────────────────
if [ -z "$only" ] || [ "$only" = "KBR.SUPERSEDED.1954" ] || [ "$only" = "seed-status.1" ]; then
  p=0
  if ! python3 -I - "$ROOT" <<'PY'
import json
import sys
from pathlib import Path

root = Path(sys.argv[1])
seed = json.loads((root / "seed/programme.json").read_text(encoding="utf-8"))


def find_projects(node):
    if isinstance(node, dict):
        if isinstance(node.get("projects"), list):
            return node["projects"]
        for value in node.values():
            found = find_projects(value)
            if found:
                return found
    return None


projects = {
    row.get("key"): row.get("status")
    for row in (find_projects(seed) or [])
    if isinstance(row, dict)
}
wrong = {key: projects.get(key) for key in ("PLATFORM", "S18") if projects.get(key) != "closed"}
if projects.get("GEMBA-WALK") != "active":
    wrong["GEMBA-WALK"] = projects.get("GEMBA-WALK")
if wrong:
    raise SystemExit(f"FAIL: the seed still carries non-closed status for {wrong}")
print("ok: GEMBA-WALK reads active after the 2026-12-26 reset; PLATFORM and S18 read closed in seed/programme.json")
PY
  then
    p=1
  fi
  if [ "$p" -eq 0 ]; then
    ok "seed-status.1" "seed/programme.json carries status active for GEMBA-WALK and closed for PLATFORM and S18 (seed data check)"
    ok "KBR.SUPERSEDED.1954" "closed-unit #1954 scenario seed-status.1 is bound"
  else
    bad "seed-status.1" "the seed status check failed"
    bad "KBR.SUPERSEDED.1954" "closed-unit #1954 scenario seed-status.1 failed"
  fi
fi

# ── #2042 — the 32-turn ceiling and its live probe receipt (TURNCEIL.4) ─────────────────────
if [ -z "$only" ] || [ "$only" = "KBR.SUPERSEDED.2042" ] || [ "$only" = "TURNCEIL.4" ]; then
  p=0
  if ! python3 -I - "$ROOT" <<'PY'
import sys
from pathlib import Path

root = Path(sys.argv[1])
evidence = (root / "docs/evidence/2026-12-09-s18-followups.md").read_text(encoding="utf-8")
for needle in (
    "01a26288-7fae-712e-a666-e65903afd8d9",
    "max_iterations: 32",
    "succeeded: 5 resolved, 1 unresolved, 9 withheld",
    "resolved ≥ 7",
    "keep is refused",
    "reverted to `max_iterations: 20` (v8)",
):
    if needle not in evidence:
        raise SystemExit(f"FAIL: the TURNCEIL.4 probe receipt lacks {needle!r}")
workflow_agent = (root / "crates/workflow/src/agent.rs").read_text(encoding="utf-8")
domain = (root / "crates/domain/src/capability.rs").read_text(encoding="utf-8")
if "pub const MAX_TURNS: u8 = 32;" not in workflow_agent:
    raise SystemExit("FAIL: the workflow loop ceiling is not 32")
if "pub const MAX_ITERATIONS: i32 = 32;" not in domain:
    raise SystemExit("FAIL: the domain ceiling is not 32")
migration = root / "migrations/0164_capability_max_iterations_32.sql"
if not migration.is_file():
    raise SystemExit("FAIL: the 0164 turn-ceiling migration is missing")
print("ok: the 32-turn probe receipt and the estate ceiling constants hold")
PY
  then
    p=1
  fi
  if [ "$p" -eq 0 ]; then
    ok "TURNCEIL.4" "docs/evidence/2026-12-09-s18-followups.md records the 32-turn probe run 01a26288 (resolved 5, withheld 9) against the pre-registered threshold resolved ≥ 7, keep refused and max_iterations reverted to 20; MAX_TURNS/MAX_ITERATIONS are 32 and migration 0164 exists (record + source check)"
    ok "KBR.SUPERSEDED.2042" "closed-unit #2042 scenario TURNCEIL.4 is bound"
  else
    bad "TURNCEIL.4" "the turn-ceiling receipt check failed"
    bad "KBR.SUPERSEDED.2042" "closed-unit #2042 scenario TURNCEIL.4 failed"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
exit 0
