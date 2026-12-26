#!/usr/bin/env bash
# @verify=REGTRIG.1 — the issue-registry workflow keeps its schedule and issue-event triggers
# and allows only the age-gated push: main trigger (#3775) with the content gate intact.
# @verify=regage.1 — the push: main trigger is age-gated: the workflow passes the committed
# registry age and the 21600 s threshold to registry-throttle.sh and keeps the other triggers.
# Static trigger contract for .github/workflows/issue-registry.yml (age-gated push: main).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

wf=".github/workflows/issue-registry.yml"
on_block="$(awk '/^on:/{flag=1;next} /^[a-z]/{if(flag) exit} flag' "$wf")"

age_gate_ok() { # <workflow file>: push: main is gated by the registry age passed to the throttle
  local file="$1"
  local block
  block="$(awk '/^on:/{flag=1;next} /^[a-z]/{if(flag) exit} flag' "$file")"
  printf '%s\n' "$block" | grep -qE '^  push:' &&
    printf '%s\n' "$block" | grep -qE '^    branches:.*\[.*main.*\]' &&
    grep -q 'registry-throttle.sh' "$file" &&
    grep -q 'docs/design/data/issues.json' "$file" &&
    grep -q 'registry_age' "$file" &&
    grep -q '21600' "$file"
}

if [ ! -f "$wf" ]; then
  echo "FAIL: REGTRIG.1 $wf does not exist"
  exit 1
fi

fail=0
if age_gate_ok "$wf"; then
  echo "ok: REGTRIG.1 issue-registry triggers on an age-gated push: main"
else
  echo "FAIL: issue-registry push: main trigger is missing or not age-gated"
  fail=1
fi

# Negative fixture: a push: main trigger without the age gate must be refused.
negative="$(mktemp "${TMPDIR:-/tmp}/issue-registry-no-age.XXXXXX")"
trap 'rm -f "$negative"' EXIT
sed 's/21600//g' "$wf" > "$negative"
if age_gate_ok "$negative"; then
  echo "FAIL: the contract accepted push: main without the 21600 s age gate"
  fail=1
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
if printf '%s\n' "$on_block" | grep -qE '^  workflow_dispatch:'; then
  echo "ok: REGTRIG.1 issue-registry keeps workflow_dispatch"
else
  echo "FAIL: issue-registry lost workflow_dispatch"
  fail=1
fi
if grep -q 'fetch-issues.sh' "$wf" && grep -q 'STALE_HOURS' "$wf"; then
  echo "ok: REGTRIG.1 registry content/no-timestamp-churn gate remains"
else
  echo "FAIL: registry content gate missing"
  fail=1
fi
if [ "$fail" -eq 0 ]; then
  echo "ok: regage.1 issue-registry has an age-gated push: main trigger and keeps schedule/issues/dispatch"
fi
exit "$fail"
