#!/usr/bin/env bash
# Real-app screen coverage contract (conveyor#2245 / PR #2249).
#
# build-coverage.py:screens() awards `live` only when a declared production contract resolves
# all three legs: the route literal in apps/web/src/app.rs, an action-wired screen module
# (has_action( / manifest_actions( / .invoke( / read_rows( / client.get(), never a fixture-only
# mock), and a Playwright spec whose `test(` names the route literal. A screen with no declared
# contract keeps the existing PROVEN-probe rule. The three-leg fixtures are the builder's own
# --self-test; the live census is computed in memory (build() writes nothing).
# No network, no git, no clock.
#
#   @verify=SCREEN6.1 a complete contract resolves all three legs and proves the screen (self-test)
#   @verify=SCREEN6.2 a missing route, an unwired module or a route-less spec is refused (self-test)
#   @verify=SCREEN6.3 a screen with no declared contract keeps the PROVEN-probe proof (self-test)
#   @verify=SCREEN6.4 Meetings is live from its production contract, naming the three paths (census)
#   @verify=SCREEN6.5 no other screen becomes live on the real-app proof (census)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# ── SCREEN6.1–6.3 — the contract fixtures and the probe window ─────────────────────────────
# self_test() asserts: a complete contract resolves all three legs (6.1); a contract missing its
# route, an unwired module and a spec that never names the route each fail and name the missing
# leg (6.2); and proven() keeps a screen with no declared contract live on a fresh PROVEN probe
# while a stale or absent probe is refused (6.3).
if out=$(python3 -I scripts/build-coverage.py --self-test 2>&1); then
  case "$out" in
    *"self-test OK"*) ok "SCREEN6.1-6.3 self-test exits 0 and reports OK" ;;
    *) bad "SCREEN6.1-6.3 self-test exited 0 but did not report OK: $out" ;;
  esac
else
  bad "SCREEN6.1-6.3 self-test exited non-zero"
  printf '%s\n' "$out"
fi

# ── SCREEN6.4–6.5 — the live census, computed in memory ───────────────────────────────────
if python3 -I - <<'PY'
import importlib.util, pathlib, sys

spec = importlib.util.spec_from_file_location("build_coverage", "scripts/build-coverage.py")
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)

document = mod.build(pathlib.Path(".").resolve())
rows = {row["key"]: row for row in document["screens"]}
failed = False


def check(condition, message):
    global failed
    print(("ok: " if condition else "FAIL: ") + message)
    failed = failed or not condition


# SCREEN6.4 — Meetings is live from its production contract and names the three legs.
meetings = rows["meetings"]
check(meetings["status"] == "live", f"SCREEN6.4 meetings is live (got {meetings['status']})")
check(meetings["proof"] == "REAL-APP", f"SCREEN6.4 meetings proof is REAL-APP (got {meetings['proof']})")
for leg in (
    "apps/web/src/app.rs",
    "apps/web/src/screens/meetings.rs",
    "apps/web/e2e/meetings.spec.ts",
):
    check(
        any(leg in line for line in meetings["evidence"]),
        f"SCREEN6.4 meetings evidence names {leg}",
    )

# SCREEN6.5 — no other screen becomes live on the real-app proof. The census totals are logged,
# not pinned: the named assert is honesty (no other REAL-APP row), and a pinned total would fail
# on any legitimate design-pack change.
others = sorted(k for k, r in rows.items() if k != "meetings" and r["proof"] == "REAL-APP")
check(not others, f"SCREEN6.5 no other screen carries the real-app proof (got {others})")
print("census:", document["summary"]["screens"], "live others:", sorted(
    k for k, r in rows.items() if k != "meetings" and r["status"] == "live"))

sys.exit(1 if failed else 0)
PY
then
  ok "SCREEN6.4-6.5 census asserts passed"
else
  bad "SCREEN6.4-6.5 census asserts failed"
fi

if [ "$fail" -ne 0 ]; then
  echo "web_coverage_contract: FAILED"
  exit 1
fi
echo "web_coverage_contract: passed"
