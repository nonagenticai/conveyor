#!/usr/bin/env bash
# prepush_actionlint.sh — the local pre-push lint stays green on main's workflows (#1815).
#
# @verify=LINTLOCAL.1 — the local actionlint exits 0 over every workflow (when installed).
# @verify=LINTLOCAL.2 — the three SC2337 pipeline forms stay in the rewrite the lint names:
#   `queue-alarm.yml`'s head-clear, `walk.yml`'s classify and `walk.yml`'s config.json check.
#
# Why a static half: the findings are version-gated (shellcheck >= 0.11 implements SC2337, the
# GitHub runner's does not), so CI's lint cannot see them. This test pins the rewrite itself, so
# a future edit that reintroduces the piped form fails here rather than on a lane's push.
#
# ⚠️ The negative checks are `if grep; then fail; fi`, never `grep && fail`: under `set -e` the
# `&&` form returns 1 when the grep finds nothing and aborts a green run (the repository's own
# measured trap).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT"

fail() { echo "FAIL: $*" >&2; exit 1; }

AQ=".github/workflows/queue-alarm.yml"
WK=".github/workflows/walk.yml"

grep -qF 'grep -qx queue-red < <(gh pr view' "$AQ" \
  || fail "$AQ lost the process-substitution form of the queue-red head clear"
if grep -qF '| grep -qx queue-red' "$AQ"; then
  fail "$AQ returned to the piped 'grep -qx' form (SC2337)"
fi

grep -qF '<<< "$changed"' "$WK" \
  || fail "$WK lost the here-string form of the classify grep"
grep -qF "if grep -qE '^(apps/walk/" "$WK" \
  || fail "$WK's classify no longer greps the captured \$changed directly"
if grep -qF 'printf '\''%s\n'\'' "$changed" | grep -qE' "$WK"; then
  fail "$WK returned to the piped classify form (SC2337)"
fi

grep -qF "grep -q '\"client_id\":\"conveyor-game\"' < <(curl -sf" "$WK" \
  || fail "$WK lost the process-substitution form of the game-host config.json check"
if grep -qF 'http://127.0.0.1:8930/config.json \' "$WK"; then
  fail "$WK returned to the piped config.json check (SC2337)"
fi

if command -v actionlint >/dev/null 2>&1; then
  actionlint .github/workflows/*.yml || fail "actionlint reported findings"
fi

echo "prepush_actionlint: ok"
