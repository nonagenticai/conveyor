#!/usr/bin/env bash
# @verify=REGTRIG.1 — the issue-registry workflow has no push: main trigger (no self-loop) and
# keeps its schedule and issue-event triggers.
# Static trigger contract for .github/workflows/issue-registry.yml (no loop on push: main).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

wf=".github/workflows/issue-registry.yml"
on_block="$(awk '/^on:/{flag=1;next} /^[a-z]/{if(flag) exit} flag' "$wf")"

fail=0
if printf '%s\n' "$on_block" | grep -qE '^  push:'; then
  echo "FAIL: issue-registry still triggers on push"
  fail=1
else
  echo "ok: REGTRIG.1 issue-registry has no push trigger"
fi
if printf '%s\n' "$on_block" | grep -qE '^  schedule:'; then
  echo "ok: REGTRIG.1 issue-registry keeps its schedule trigger"
else
  echo "FAIL: issue-registry lost its schedule trigger"
  fail=1
fi
if printf '%s\n' "$on_block" | grep -qE '^  issues:'; then
  echo "ok: REGTRIG.1 issue-registry triggers on issue events"
else
  echo "FAIL: issue-registry has no issues trigger"
  fail=1
fi
if printf '%s\n' "$on_block" | grep -qE 'types:.*\bedited\b' && \
   printf '%s\n' "$on_block" | grep -qE 'types:.*\bclosed\b'; then
  echo "ok: REGTRIG.1 issue-registry covers edited and closed issue events"
else
  echo "FAIL: issue-registry lacks edited/closed issue event coverage"
  fail=1
fi
if grep -q 'fetch-issues.sh' "$wf" && grep -q 'STALE_HOURS' "$wf"; then
  echo "ok: REGTRIG.1 registry content/no-timestamp-churn gate remains"
else
  echo "FAIL: registry content gate missing"
  fail=1
fi
exit "$fail"
