#!/usr/bin/env bash
# guard_bypasses.sh — acceptance harness for the four PR-creation guard bypasses (conveyor#3318).
#
# Four shapes let a pull request past the PR-creation guards unrecognised, measured open at
# main@15557e2f08: a lone `&` (`true & gh pr create …` presents `true` as the command word),
# parentheses, a `GATE_OVERRIDE` that appears only inside a heredoc body, and the REST
# PR-creating shape (`gh api -X POST repos/OWNER/REPO/pulls`, and its `curl` equivalent).
#
# The assertions live in the repository's guard suite, `.claude/hooks/tests/test-guards.py`,
# which owns the fixtures these guards need (a throwaway worktree, the audit log, the stamp
# state). This harness is the repository-artifact entry point the issue contract requires: it
# runs that suite once and reports one `ok: <id>` per scenario, so a regression is named here
# rather than buried in 167 lines of suite output.
#
# Offline: no network, no compile, no browser.
#
# The scenarios this harness reports. The assertions live in the guard suite, and the `@verify`
# tags are on that suite — this harness must NOT re-tag them: one id binds exactly one tagged
# test among the files a change carries, and a second copy in this file makes the binding
# ambiguous rather than proved twice.
#
#   sepsplit.1      a lone ampersand no longer presents a harmless command word
#   sepsplit.2      parentheses no longer hide the command word
#   sepsplit.3      the seven split_simple copies stay behaviourally identical
#   gateoverride.1  a heredoc body that mentions the override does not admit a PR
#   gateoverride.2  an override on the command itself still admits and is audited
#   apipr.1         an explicit POST to the pulls endpoint is recognised as PR creation
#   apipr.2         the scope stops at PR creation: a read or another repo is not caught
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

if ! command -v python3 >/dev/null 2>&1; then
  echo "SKIP: guard_bypasses (python3 not installed)"
  exit 0
fi

rc=0
out="$(python3 -I .claude/hooks/tests/test-guards.py 2>&1)" || rc=$?

# Every case tag the suite must report PASS for, per scenario id. An id whose tags are all
# present and passing is the scenario; a tag that disappeared is a scenario that stopped being
# proved, which is why the tags are enumerated rather than matched by prefix.
declare -a TAGS=(
  "sepsplit.1|sepsplit.1-lone-amp"
  "sepsplit.2|sepsplit.2-parens"
  "sepsplit.3|sepsplit.3-seven-copies-agree"
  "gateoverride.1|gateoverride.1-heredoc-mention-denied"
  "gateoverride.2|gateoverride.2-prefix-admits-and-audits"
  "apipr.1|apipr.1-gh-api-post|apipr.1-curl-post"
  "apipr.2|apipr.2-get-reads|apipr.2-other-repo|apipr.2-other-endpoint"
)

for entry in "${TAGS[@]}"; do
  id="${entry%%|*}"
  rest="${entry#*|}"
  missing=""
  IFS='|' read -r -a tags <<< "$rest"
  for tag in "${tags[@]}"; do
    if ! printf '%s\n' "$out" | grep -q "^PASS $tag"; then
      missing="$missing $tag"
    fi
  done
  if [ -z "$missing" ]; then
    ok "$id"
  else
    bad "$id (suite rc=$rc; tags not PASS:$missing)"
  fi
done

if [ "$fail" -ne 0 ]; then
  echo "guard_bypasses fixture matrix FAILED"
  printf '%s\n' "$out" | tail -5
  exit 1
fi
echo "guard_bypasses fixture matrix passed"
exit 0