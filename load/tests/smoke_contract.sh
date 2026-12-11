#!/usr/bin/env bash
# @verify=VER9.1.1 — the smoke profile's safe-shape contract, asserted without k6 and offline.
#
# The live acceptance is `bash load/run.sh https://conveyor.nonagentic.ai`; this test is what CI
# can run on every pull request. It refuses the regressions that would turn the "smoke" into a
# different gate: a mutation verb, a credential, an unbounded profile, a missing threshold, or a
# workflow that stops carrying the target URL. k6 itself is not needed — the script is read.
#
#   bash load/tests/smoke_contract.sh
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

SMOKE=load/smoke.js
RUNNER=load/run.sh
WORKFLOW=.github/workflows/load.yml
fail=0

refuse() {
  echo "smoke_contract: FAIL $*" >&2
  fail=1
}

# 1. Read-only: the only request verb is http.get, and no credentials are sent.
if grep -Eq 'http\.(post|put|patch|delete|del)\b' "$SMOKE"; then
  refuse "$SMOKE carries a mutating request verb"
fi
grep -q 'http\.get(' "$SMOKE" || refuse "$SMOKE makes no GET request"
if grep -Eqi 'authorization|bearer|token|cookie' "$SMOKE"; then
  refuse "$SMOKE carries a credential or cookie"
fi

# 2. Bounded: a handful of VUs for seconds, never a ramp into sustained load.
vus="$(sed -n "s/.*vus:[[:space:]]*\([0-9][0-9]*\).*/\1/p" "$SMOKE" | head -1)"
[ -n "$vus" ] || refuse "$SMOKE declares no vus"
[ -n "$vus" ] && [ "$vus" -le 5 ] || refuse "$SMOKE uses $vus VUs (cap 5)"
duration="$(sed -n "s/.*duration:[[:space:]]*'\([0-9][0-9]*\)s'.*/\1/p" "$SMOKE" | head -1)"
[ -n "$duration" ] || refuse "$SMOKE declares no second-bound duration"
[ -n "$duration" ] && [ "$duration" -le 30 ] || refuse "$SMOKE runs $duration s (cap 30)"

# 3. The target comes from the environment and the runner requires the URL argument.
grep -q '__ENV.BASE_URL' "$SMOKE" || refuse "$SMOKE does not read __ENV.BASE_URL"
grep -q 'usage: \$0 <base-url>' "$RUNNER" || refuse "$RUNNER does not require a base URL"
grep -q 'exec k6 run' "$RUNNER" || refuse "$RUNNER does not exec k6 (the exit code must propagate)"

# 4. Thresholds: a failed request and a failed check are failures, both latencies are bounded.
grep -q "http_req_failed: \['rate==0'\]" "$SMOKE" || refuse "$SMOKE does not fail on a failed request"
grep -q "checks: \['rate==1'\]" "$SMOKE" || refuse "$SMOKE does not fail on a failed check"
grep -q "http_req_duration{name:health}" "$SMOKE" || refuse "$SMOKE has no health latency threshold"
grep -q "http_req_duration{name:design}" "$SMOKE" || refuse "$SMOKE has no design latency threshold"

# 5. The dispatch job carries the target URL as an input and runs the same runner.
[ -f "$WORKFLOW" ] || refuse "$WORKFLOW is missing"
if [ -f "$WORKFLOW" ]; then
  grep -q 'workflow_dispatch:' "$WORKFLOW" || refuse "$WORKFLOW is not workflow_dispatch"
  grep -q 'base_url:' "$WORKFLOW" || refuse "$WORKFLOW has no base_url input"
  grep -q 'default: https://conveyor.nonagentic.ai' "$WORKFLOW" || refuse "$WORKFLOW does not default to the deployed route"
  grep -q 'bash load/run.sh' "$WORKFLOW" || refuse "$WORKFLOW does not run load/run.sh"
  grep -q 'K6_SHA256' "$WORKFLOW" || refuse "$WORKFLOW installs k6 without a checksum"
  grep -q 'persist-credentials: false' "$WORKFLOW" || refuse "$WORKFLOW keeps checkout credentials"
  # A pinned action: 40-hex commit, never a tag.
  grep -Eq 'actions/checkout@[0-9a-f]{40}' "$WORKFLOW" || refuse "$WORKFLOW does not pin actions/checkout by SHA"
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
echo "smoke_contract: PASS ($SMOKE read-only, $vus VUs, ${duration}s; $WORKFLOW carries base_url)"
