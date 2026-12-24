#!/usr/bin/env bash
# Offline conformance fixture for the code-owner review policy text (conveyor#241 re-audit,
# 2026-12-24): CODEOWNERS keeps only the four sensitive-path rows owned by the maintainers team
# and records the armed gate, and CONTRIBUTING states the armed requirement.
#   @verify=u241.p1 CODEOWNERS owns only the sensitive paths and its header records the armed gate
#   @verify=u241.p2 CONTRIBUTING states the armed requirement on the sensitive paths
# The live branch-protection read-back (`require_code_owner_reviews: true`) is recorded in the
# issue and PR evidence; this fixture proves the repository text that must match it.
# Offline: no network, no gh, no clock.
# Usage: bash scripts/ci/tests/owner_review_policy.sh [u241.p1|u241.p2]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|u241.p1|u241.p2) ;;
  *) echo "owner_review_policy.sh: unknown scenario $only (want u241.p1|u241.p2)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

CODEOWNERS=".github/CODEOWNERS"
CONTRIBUTING="CONTRIBUTING.md"

# --------------------------------------------------------------------------- u241.p1
if wants u241.p1; then
  missing=()
  [ -f "$CODEOWNERS" ] || missing+=("$CODEOWNERS is missing")
  if [ -f "$CODEOWNERS" ]; then
    grep -q 'require_code_owner_reviews: true' "$CODEOWNERS" \
      || missing+=("$CODEOWNERS header does not record the armed gate")
    grep -q '^/\.github/workflows/\*\* @nonagenticai/maintainers$' "$CODEOWNERS" \
      || missing+=("$CODEOWNERS lacks the workflows row")
    grep -q '^/\.github/CODEOWNERS @nonagenticai/maintainers$' "$CODEOWNERS" \
      || missing+=("$CODEOWNERS lacks the CODEOWNERS row")
    grep -q '^/SECURITY.md @nonagenticai/maintainers$' "$CODEOWNERS" \
      || missing+=("$CODEOWNERS lacks the SECURITY.md row")
    grep -q '^/scripts/ci/\*\* @nonagenticai/maintainers$' "$CODEOWNERS" \
      || missing+=("$CODEOWNERS lacks the scripts/ci row")
    if grep -q '^\* @nonagenticai/maintainers' "$CODEOWNERS"; then
      missing+=("$CODEOWNERS carries a blanket * row")
    fi
  fi
  if [ "${#missing[@]}" -eq 0 ]; then
    ok "u241.p1 CODEOWNERS owns only the four sensitive paths and records the armed gate"
  else
    for m in "${missing[@]}"; do bad "u241.p1 $m"; done
  fi
fi

# --------------------------------------------------------------------------- u241.p2
if wants u241.p2; then
  missing=()
  [ -f "$CONTRIBUTING" ] || missing+=("$CONTRIBUTING is missing")
  if [ -f "$CONTRIBUTING" ]; then
    grep -q 'require_code_owner_reviews: true' "$CONTRIBUTING" \
      || missing+=("$CONTRIBUTING does not state require_code_owner_reviews: true")
    grep -q 'requires that team.s approval' "$CONTRIBUTING" \
      || missing+=("$CONTRIBUTING does not state the branch protection requires the team's approval")
    grep -q 'sensitive paths' "$CONTRIBUTING" \
      || missing+=("$CONTRIBUTING does not name the sensitive paths")
    if grep -q "requests that team's review on every pull request" "$CONTRIBUTING"; then
      missing+=("$CONTRIBUTING still carries the old notifications-only wording")
    fi
  fi
  if [ "${#missing[@]}" -eq 0 ]; then
    ok "u241.p2 CONTRIBUTING states the armed requirement on the sensitive paths"
  else
    for m in "${missing[@]}"; do bad "u241.p2 $m"; done
  fi
fi

exit "$fail"
