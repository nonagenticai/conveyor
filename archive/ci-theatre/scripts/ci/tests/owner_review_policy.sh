#!/usr/bin/env bash
# Offline conformance fixture for the code-owner review policy text (conveyor#3742, 2026-12-25):
# the owner dropped main's code-owner review requirement (`require_code_owner_reviews: false`;
# the gate was enabled 2026-12-24 under #241 and #3688/#3652/#3648 were blocked by self-approval).
# CODEOWNERS keeps only the four sensitive-path rows owned by the maintainers team, and both
# CODEOWNERS and CONTRIBUTING record the dropped gate.
#   @verify=u241.p1 CODEOWNERS header records require_code_owner_reviews: false (2026-12-25, #3688/#241) and keeps the four sensitive paths
#   @verify=u241.p2 CONTRIBUTING records require_code_owner_reviews: false (2026-12-25, #3688/#241) on the sensitive paths
#   @verify=u241.p3 the policy harness asserts the current policy (false; sensitive paths still request maintainers) and exits 0
#   @verify=u241.p4 no other tracked text asserts the armed gate as current policy
# The live branch-protection read-back (`require_code_owner_reviews: false`) is recorded in the
# issue and PR evidence; this fixture proves the repository text that must match it.
# Offline: no network, no gh, no clock.
# Usage: bash scripts/ci/tests/owner_review_policy.sh [u241.p1|u241.p2|u241.p3|u241.p4]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|u241.p1|u241.p2|u241.p3|u241.p4) ;;
  *)
    echo "owner_review_policy.sh: unknown scenario $only (want u241.p1|u241.p2|u241.p3|u241.p4)" >&2
    exit 2
    ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

CODEOWNERS=".github/CODEOWNERS"
CONTRIBUTING="CONTRIBUTING.md"
SELF="scripts/ci/tests/owner_review_policy.sh"
SENSITIVE_ROWS=(
  '/.github/workflows/** @nonagenticai/maintainers'
  '/.github/CODEOWNERS @nonagenticai/maintainers'
  '/SECURITY.md @nonagenticai/maintainers'
  '/scripts/ci/** @nonagenticai/maintainers'
)

# --------------------------------------------------------------------------- u241.p1
if wants u241.p1; then
  missing=()
  [ -f "$CODEOWNERS" ] || missing+=("$CODEOWNERS is missing")
  if [ -f "$CODEOWNERS" ]; then
    grep -q 'require_code_owner_reviews: false' "$CODEOWNERS" \
      || missing+=("$CODEOWNERS header does not record require_code_owner_reviews: false")
    grep -q '2026-12-25' "$CODEOWNERS" \
      || missing+=("$CODEOWNERS header does not record the 2026-12-25 owner decision")
    grep -q '#3688' "$CODEOWNERS" \
      || missing+=("$CODEOWNERS header does not link #3688")
    grep -q '#241' "$CODEOWNERS" \
      || missing+=("$CODEOWNERS header does not link #241")
    grep -q 'sensitive paths' "$CODEOWNERS" \
      || missing+=("$CODEOWNERS header does not name the sensitive paths")
    if grep -q 'require_code_owner_reviews: true' "$CODEOWNERS"; then
      missing+=("$CODEOWNERS still asserts require_code_owner_reviews: true")
    fi
    for row in "${SENSITIVE_ROWS[@]}"; do
      grep -Fxq -- "$row" "$CODEOWNERS" \
        || missing+=("$CODEOWNERS lacks the sensitive-path row: $row")
    done
    if grep -q '^\* @nonagenticai/maintainers' "$CODEOWNERS"; then
      missing+=("$CODEOWNERS carries a blanket * row")
    fi
  fi
  if [ "${#missing[@]}" -eq 0 ]; then
    ok "u241.p1 CODEOWNERS owns only the four sensitive paths and records require_code_owner_reviews: false (2026-12-25, #3688/#241)"
  else
    for m in "${missing[@]}"; do bad "u241.p1 $m"; done
  fi
fi

# --------------------------------------------------------------------------- u241.p2
if wants u241.p2; then
  missing=()
  [ -f "$CONTRIBUTING" ] || missing+=("$CONTRIBUTING is missing")
  if [ -f "$CONTRIBUTING" ]; then
    grep -q 'require_code_owner_reviews: false' "$CONTRIBUTING" \
      || missing+=("$CONTRIBUTING does not state require_code_owner_reviews: false")
    grep -q '2026-12-25' "$CONTRIBUTING" \
      || missing+=("$CONTRIBUTING does not record the 2026-12-25 owner decision")
    grep -q '#3688' "$CONTRIBUTING" \
      || missing+=("$CONTRIBUTING does not link #3688")
    grep -q '#241' "$CONTRIBUTING" \
      || missing+=("$CONTRIBUTING does not link #241")
    grep -q 'sensitive paths' "$CONTRIBUTING" \
      || missing+=("$CONTRIBUTING does not name the sensitive paths")
    grep -q '@nonagenticai/maintainers' "$CONTRIBUTING" \
      || missing+=("$CONTRIBUTING does not name @nonagenticai/maintainers")
    if grep -q 'require_code_owner_reviews: true' "$CONTRIBUTING"; then
      missing+=("$CONTRIBUTING still asserts require_code_owner_reviews: true")
    fi
    if grep -q "branch protection requires that team's approval" "$CONTRIBUTING"; then
      missing+=("$CONTRIBUTING still carries the old armed-requirement wording")
    fi
  fi
  if [ "${#missing[@]}" -eq 0 ]; then
    ok "u241.p2 CONTRIBUTING records require_code_owner_reviews: false on the sensitive paths (2026-12-25, #3688/#241)"
  else
    for m in "${missing[@]}"; do bad "u241.p2 $m"; done
  fi
fi

# --------------------------------------------------------------------------- u241.p3
if wants u241.p3; then
  missing=()
  for f in "$CODEOWNERS" "$CONTRIBUTING"; do
    if [ ! -f "$f" ]; then
      missing+=("$f is missing")
      continue
    fi
    grep -q 'require_code_owner_reviews: false' "$f" \
      || missing+=("$f does not state require_code_owner_reviews: false")
    if grep -q 'require_code_owner_reviews: true' "$f"; then
      missing+=("$f still asserts require_code_owner_reviews: true")
    fi
  done
  if [ -f "$CODEOWNERS" ]; then
    for row in "${SENSITIVE_ROWS[@]}"; do
      grep -Fxq -- "$row" "$CODEOWNERS" \
        || missing+=("$CODEOWNERS no longer requests @nonagenticai/maintainers on: $row")
    done
  fi
  if [ "${#missing[@]}" -eq 0 ]; then
    ok "u241.p3 the policy harness asserts require_code_owner_reviews: false and the four sensitive paths still request @nonagenticai/maintainers"
  else
    for m in "${missing[@]}"; do bad "u241.p3 $m"; done
  fi
fi

# --------------------------------------------------------------------------- u241.p4
if wants u241.p4; then
  missing=()
  hits="$(git grep -n -E 'require_code_owner_reviews[[:space:]]*:[[:space:]]*true|requires that team.s approval|code-owner review is armed|armed 2026-12-24' -- . \
    ":(exclude)${SELF}" ':(exclude)docs/evidence' ':(exclude)docs/design/data' 2>/dev/null || true)"
  if [ -n "$hits" ]; then
    while IFS= read -r line; do
      [ -n "$line" ] || continue
      missing+=("another text still asserts the armed gate as current: $line")
    done <<< "$hits"
  fi
  if [ "${#missing[@]}" -eq 0 ]; then
    ok "u241.p4 no other tracked text asserts the armed code-owner gate as current policy"
  else
    for m in "${missing[@]}"; do bad "u241.p4 $m"; done
  fi
fi

exit "$fail"
