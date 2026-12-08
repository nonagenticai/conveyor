#!/usr/bin/env bash
# #1871: the acceptance live probes retry a transient roll-window failure, and a persistent one
# still fails. Offline: the self-test drives check_probes with a synthetic fetcher.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

rc=0
out="$(python3 scripts/acceptance.py --self-test 2>&1)" || rc=$?
if [ "$rc" -eq 0 ]; then
  ok "the acceptance self-test passes"
else
  bad "the acceptance self-test must pass"
  printf '%s\n' "$out"
fi

# @verify=ACCPROBE.1
if grep -qF "acceptance self-test: ok — a transient 503 that recovers is reachable" <<<"$out"; then
  ok "a transient 503 that recovers is reachable"
else
  bad "a transient 503 that recovers must be reachable"
fi

# @verify=ACCPROBE.2
if grep -qF "acceptance self-test: ok — a persistent 503 is still refused" <<<"$out"; then
  ok "a persistent 503 is still refused"
else
  bad "a persistent 503 must still be refused"
fi

exit "$fail"
