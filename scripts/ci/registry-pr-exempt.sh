#!/usr/bin/env bash
# registry-pr-exempt.sh — is this run the automated issue-registry refresh PR? (#3332)
#
# Exit 0 when the pull_request head ref starts with `automation/issue-registry-`; exit 1
# otherwise. The issue-registry workflow's refresh PR rewrites docs/design/data/issues.json from
# GitHub's live issue state and touches no closure evidence, ledger or gate code. The four
# closure checks in `design-data (3)` resolve `issue:<n>` carriers against that registry, so a
# unit issue closed since the last snapshot legitimately flips a carrier from OPEN to CLOSED and
# reds those checks on the refresh PR itself (measured 2026-12-23 on automation/issue-registry-
# 20261223T134907Z: closure_reviews.sh, closure_item_owner.sh, t17_gate.sh, standing_gates.sh).
# Those checks exempt exactly this automation prefix and run unchanged everywhere else.
#
# Head-ref resolution:
#   * pull_request: GITHUB_HEAD_REF (set by Actions to the PR's source branch).
#   * merge_group:  MERGE_GROUP_HEAD_REF is gh-readonly-queue/<base>/pr-<n>-<sha>; when a token
#     is available, ask the read-only pulls API which branch that queued PR has.
# Missing inputs/token/gh degrade to "not exempt", never to a silent skip.
set -euo pipefail

head_ref="${GITHUB_HEAD_REF:-${PR_HEAD_REF:-}}"
if [ -z "$head_ref" ] && [ -n "${MERGE_GROUP_HEAD_REF:-}" ] && [ -n "${GH_TOKEN:-}" ]; then
  if [[ "$MERGE_GROUP_HEAD_REF" =~ pr-([0-9]+)- ]] && command -v gh >/dev/null 2>&1; then
    pr_number="${BASH_REMATCH[1]}"
    if [ -n "${GITHUB_REPOSITORY:-}" ]; then
      head_ref="$(gh pr view "$pr_number" --repo "$GITHUB_REPOSITORY" --json headRefName --jq .headRefName 2>/dev/null || true)"
    else
      head_ref="$(gh pr view "$pr_number" --json headRefName --jq .headRefName 2>/dev/null || true)"
    fi
  fi
fi

case "$head_ref" in
  automation/issue-registry-*) exit 0 ;;
  *) exit 1 ;;
esac
