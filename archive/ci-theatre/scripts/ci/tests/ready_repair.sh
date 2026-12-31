#!/usr/bin/env bash
# Fixture matrix for the readiness repair (#2472): the deterministic half of Definition of Ready.
# It derives the baseline, the Tranche, the per-scenario DoD skeleton with its `Verify:` commands,
# and the unresolved references; it names the items only a person can supply; and it never writes
# to GitHub (the `--body` path takes no client at all).
#
# @verify=DORGATE.7 the repair derives the baseline and the DoD skeleton, names the human
#   items, and has no GitHub write path
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

out=$(python3 scripts/ci/ready_repair.py --self-test 2>&1) || { bad "DORGATE.7a self-test failed: $out"; out=""; }
if [ -n "$out" ] && [[ "$out" == *"0 failing"* ]]; then
  ok "DORGATE.7a the self-test matrix passes"
fi

body="$tmp/issue.md"
cat >"$body" <<'EOF'
## Plan / audit source
- `docs/plans/03-DELIVERY.md` § Issue content contract.

## Parts and acceptance criteria

### P1 — one part

@verify=RR.1
Scenario: the repair derives
  Given a unit with no DoD table
  When the repair runs
  Then it emits the table

Verify: `bash scripts/ci/tests/ready_repair.sh RR.1`
EOF

rc=0
out=$(python3 scripts/ci/ready_repair.py --body "$body" --json 2>&1) || rc=$?
if [ "$rc" -eq 1 ] \
  && [[ "$out" == *'"schema": "unit-ready-repair/v1"'* ]] \
  && [[ "$out" == *'RR.1 | to fill | `bash scripts/ci/tests/ready_repair.sh RR.1`'* ]] \
  && [[ "$out" == *'main@'* ]]; then
  ok "DORGATE.7b the repair derives the baseline and a DoD row with its Verify command"
else
  bad "DORGATE.7b the repair output is wrong (exit $rc): $out"
fi

out=$(python3 scripts/ci/ready_repair.py --body "$body" 2>&1 || true)
if [[ "$out" == *"human (an instrument cannot supply these)"* ]]; then
  ok "DORGATE.7c the repair names what a person must supply"
else
  bad "DORGATE.7c no human-item section: $out"
fi

# No GitHub client on the --body path: the tool's only network call is `gh issue view`, reached
# only with --issue. Assert the module holds no write verb (the gate's own boundary).
if ! grep -Fq 'gh", "comment' scripts/ci/ready_repair.py \
  && ! grep -Fq '"api", "-X"' scripts/ci/ready_repair.py; then
  ok "DORGATE.7d the repair has no GitHub write path"
else
  bad "DORGATE.7d the repair carries a GitHub write verb"
fi

if [ "$fail" -ne 0 ]; then
  echo "ready_repair: FAILED"
  exit 1
fi
echo "ready_repair: all fixtures passed"
