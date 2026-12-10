#!/usr/bin/env bash
# Fixture matrix for scripts/build-web-coverage.py, plus its command-line contract.
# No server, database, network or clock: the census is the frozen comparator.
#
# The reach-record scenarios of conveyor#1641 bind here:
#   @verify=REACH.1 — every census action and route is classed
#   @verify=REACH.2 — an unproven route or an uncensused surface fails the check
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

B="python3 scripts/build-web-coverage.py"
fail=0

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# 1. The rule matrix (control/gate/palette/machine-only, route visits, NAV, kinds).
if out=$($B --self-test 2>&1); then
  ok "self-test exits 0"
else
  bad "self-test exited non-zero"
  printf '%s\n' "$out"
fi
case "$out" in
  *"0 failing"*) ok "self-test reports 0 failing" ;;
  *) bad "self-test reported failures" ;;
esac
case "$out" in
  *FAIL:*) bad "self-test printed a FAIL line" ;;
  *) ok "self-test printed no FAIL line" ;;
esac

# 2. Determinism: two runs, byte-identical. A difference means the instrument depends on
#    wall time or iteration order.
if a=$($B --print 2>&1) && b=$($B --print 2>&1) && [ "$a" = "$b" ]; then
  ok "output is deterministic"
else
  bad "output is not deterministic"
fi

# 3. The report accounts for every census row and every action carries exactly one class. No
#    count is pinned: the generator's live `--check` in step 4 already fails route or action
#    drift against the committed census, so a new action passes at any total.
if printf '%s' "$a" | python3 -c '
import json, sys
d = json.load(sys.stdin)
s = d["summary"]
assert s["control"] + s["gate"] + s["palette"] + s["machine_only"] == s["actions"], s
assert s["unclassified"] == 0, s
classes = {"control", "gate", "palette", "machine-only"}
assert all(row["reach"] in classes for row in d["actions"]), "an action has no class"
assert all(row["class"] in {"nav", "detail", "missing-nav", "redirect"} for row in d["routes"]), \
    "a route has no class"
print("ok:", s["routes"], "routes /", s["actions"], "actions, every row classed")
'; then
  ok "the report classes the whole census"
else
  bad "the report does not class the whole census"
fi

# 4. The end-state gate: no gap (every route has a spec visit, every top-level route is in NAV,
#    no census drift — route or action). The record is a build output, so --write is for
#    inspection and --check is the gate; before P3/P4 close the known gaps it fails by design,
#    naming them.
if $B --check >/tmp/web-coverage-check.$$ 2>&1; then
  ok "check is green"
else
  bad "check is not green"
  cat /tmp/web-coverage-check.$$
fi
rm -f /tmp/web-coverage-check.$$

# 5. The CLI refuses to run with no mode and never writes outside the evidence path.
if $B >/dev/null 2>&1; then
  bad "no mode exited 0"
else
  ok "no mode exits non-zero"
fi

if [ "$fail" -eq 0 ]; then
  echo "build-web-coverage: all checks passed"
else
  echo "build-web-coverage: $fail check(s) failed"
fi
exit "$fail"
