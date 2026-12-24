#!/usr/bin/env bash
# head-freshness.sh — is this pull_request run's head still the PR's current head? (#3332)
#
# Prints "fresh" or "superseded". Used by a workflow's head-freshness skip guard so a run whose
# runner starts after a newer push has already moved the PR head exits before paying its long
# suite (proof's 90-minute Lean build; walk-gate's Playwright suite). The workflow concurrency
# block remains the primary supersession; this guard covers the queue/start race and is
# FAIL-OPEN: missing inputs, no gh, a failed API call or an unparseable answer all print "fresh"
# so a lookup error can never turn a real gate into a silent pass.
#
# Inputs (environment, exported by the workflow step):
#   REPO       owner/name (github.repository)
#   PR_NUMBER  pull request number (github.event.pull_request.number)
#   HEAD_SHA   the pull_request head sha this run was queued for
#   GH_TOKEN   token for the read-only pulls API (github.token)
set -euo pipefail

if [ -z "${REPO:-}" ] || [ -z "${PR_NUMBER:-}" ] || [ -z "${HEAD_SHA:-}" ]; then
  echo fresh
  exit 0
fi
if ! command -v gh >/dev/null 2>&1; then
  echo fresh
  exit 0
fi

current="$(gh api "repos/${REPO}/pulls/${PR_NUMBER}" --jq .head.sha 2>/dev/null || true)"
if [ -z "$current" ]; then
  echo fresh
  exit 0
fi
if [ "$current" = "$HEAD_SHA" ]; then
  echo fresh
else
  echo superseded
fi
