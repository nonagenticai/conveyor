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


# ── #2073: the acceptance contract proves each declared scenario ──────────────────────────────
# @verify=ACCTEST.1
if grep -qF "acceptance self-test: ok — a nested suite's passing spec proves its declared scenario id" <<<"$out"; then
  ok "a nested suite's passing spec proves its declared scenario id"
else
  bad "a nested suite's passing spec must prove its declared scenario id"
fi

# @verify=ACCTEST.2
# A declared id is refused when it is absent, failed, skipped, or only a longer id starting with
# it is present — every case the harness must refuse.
if grep -qF "acceptance self-test: ok — a declared id with no spec is refused, never silently counted" <<<"$out" \
   && grep -qF "acceptance self-test: ok — a failed spec does not prove its id" <<<"$out" \
   && grep -qF "acceptance self-test: ok — a skipped spec does not prove its id" <<<"$out" \
   && grep -qF "acceptance self-test: ok — a longer id does not prove the shorter id it starts with" <<<"$out"; then
  ok "a declared id with no passing test is refused"
else
  bad "a declared id with no passing test must be refused"
fi

# ids_present <toml> <id>... — every id is declared in the contract's require_tests.
ids_present() {
  local file=$1 id
  shift
  for id in "$@"; do grep -qF "@verify=$id" "$file" || return 1; done
}

# @verify=ACCTEST.3
# The tier-1 contract selects its six files (min_tests = 18) and binds its seven D1 ids (#1966).
if grep -q 'min_tests = 18' acceptance/domains/tier1.toml \
   && ids_present acceptance/domains/tier1.toml \
        D1.memory.1 D1.knowledge.1 D1.agent.1 D1.agent.2 D1.procedure.1 D1.process.1 D1.department.1; then
  ok "tier-1 names its six files and binds its seven D1 scenario ids"
else
  bad "tier-1 must bind its seven D1 scenario ids"
fi

# @verify=ACCTEST.4
# The tier-2 contract binds its six D2 ids, including the kata refusal scenario D2.kata.2 (#1981).
if ids_present acceptance/domains/tier2.toml \
        D2.project.1 D2.portfolio.1 D2.programme.1 D2.coach.1 D2.kata.1 D2.kata.2; then
  ok "tier-2 binds its six D2 scenario ids"
else
  bad "tier-2 must bind its six D2 scenario ids"
fi

exit "$fail"
