#!/usr/bin/env bash
# Conformance fixture for the delivery skills and the two repo guards (conveyor#25 re-audit,
# 2026-12-24): the three skills say what 03-DELIVERY.md says, the sweep is report-only, and the
# shared-root + unissued-PR guards exist, are registered and are exercised.
#   @verify=SC.1 the three skills agree with 03-DELIVERY on the claim cap, the Blocker: line,
#                the two-slice-label rule and the docs-only classification
#   @verify=SC.2 issue-sweep is report-only and carries the drift classes
#   @verify=SC.3 the shared-root-commit and unissued-PR guards are registered and tested
#   @verify=ONEPR.1 CLAUDE.md, the Claude skills and the Claude agents state one PR per project
#                (owner direction 2026-12-28), not one PR per work package
# Offline: no network, no gh, no clock.
# Usage: bash scripts/ci/tests/delivery_skills.sh [SC.1|SC.2|SC.3|ONEPR.1]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|SC.1|SC.2|SC.3|ONEPR.1) ;;
  *) echo "delivery_skills.sh: unknown scenario $only (want SC.1|SC.2|SC.3|ONEPR.1)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

DELIVERY="docs/plans/03-DELIVERY.md"
PICKUP=".claude/skills/issue-pickup/SKILL.md"
DELIVER=".claude/skills/issue-deliver/SKILL.md"
CREATE=".claude/skills/issue-create/SKILL.md"
SWEEP=".claude/skills/issue-sweep/SKILL.md"

# --------------------------------------------------------------------------- SC.1
if wants SC.1; then
  missing=()
  grep -q '^## Issue content contract' "$DELIVERY" || missing+=("$DELIVERY has no Issue content contract section")
  grep -q 'Blocker: #N' "$DELIVERY" || missing+=("$DELIVERY does not state the plain Blocker: #N line")
  grep -q -- '--claim-check' "$DELIVERY" || missing+=("$DELIVERY does not name the claim-time cap check")
  grep -q 'docs-only' "$DELIVERY" || missing+=("$DELIVERY does not state the docs-only classification")

  grep -q -- '--claim-check' "$PICKUP" || missing+=("$PICKUP does not name --claim-check")
  grep -q 'LANE_CAP' "$PICKUP" || missing+=("$PICKUP does not name LANE_CAP")
  grep -q 'claim at the cap\|WIP cap is checked at claim time' "$PICKUP" \
    || missing+=("$PICKUP no longer states the claim-time cap")

  grep -q 'Blocker: #' "$DELIVER" || missing+=("$DELIVER does not require the plain Blocker: #N line")
  grep -q 'register row\|coach card' "$DELIVER" || missing+=("$DELIVER does not require a register row or coach card")
  grep -q 'pr_contract.py' "$DELIVER" || missing+=("$DELIVER does not name pr_contract.py")

  grep -q 'two slice labels\|two slice' "$CREATE" || missing+=("$CREATE does not state the two-slice-label rule")
  grep -q 'docs-only' "$CREATE" || missing+=("$CREATE does not state the docs-only classification")

  if [ "${#missing[@]}" -eq 0 ]; then
    ok "SC.1 the three skills agree with 03-DELIVERY on cap, blocker line, labels and docs-only"
  else
    for m in "${missing[@]}"; do bad "SC.1 $m"; done
  fi
fi

# --------------------------------------------------------------------------- SC.2
if wants SC.2; then
  missing=()
  [ -f "$SWEEP" ] || missing+=("$SWEEP is missing")
  if [ -f "$SWEEP" ]; then
    grep -q 'report-only' "$SWEEP" || missing+=("$SWEEP does not declare report-only")
    grep -q 'never.*label\|does not.*label\|Never' "$SWEEP" || missing+=("$SWEEP does not forbid label changes")
    for cls in ready-with-branch claimed-without-branch pr-without-closes open-issue-with-merged-pr abandoned-claim; do
      grep -q "$cls" "$SWEEP" || missing+=("$SWEEP does not classify $cls")
    done
  fi
  if [ "${#missing[@]}" -eq 0 ]; then
    ok "SC.2 issue-sweep is report-only and carries the drift classes"
  else
    for m in "${missing[@]}"; do bad "SC.2 $m"; done
  fi
fi

# --------------------------------------------------------------------------- SC.3
if wants SC.3; then
  missing=()
  for g in .claude/hooks/block-shared-root-commit.py .claude/hooks/block-unissued-pr.py; do
    [ -f "$g" ] || missing+=("$g is missing")
  done
  if [ -f .claude/settings.json ]; then
    for g in block-shared-root-commit.py block-unissued-pr.py; do
      grep -q "$g" .claude/settings.json || missing+=("$g is not registered in .claude/settings.json")
    done
  else
    missing+=(".claude/settings.json is missing")
  fi
  for case in root-commit-deny worktree-commit-allow pr-nonissue-deny pr-no-closes-deny pr-ok-body-allow pr-unparseable-allow; do
    grep -q "$case" .claude/hooks/tests/test-guards.py 2>/dev/null \
      || missing+=("test-guards.py has no case $case")
  done
  if [ "${#missing[@]}" -eq 0 ]; then
    ok "SC.3 the shared-root and unissued-PR guards are registered and tested"
  else
    for m in "${missing[@]}"; do bad "SC.3 $m"; done
  fi
fi

# --------------------------------------------------------------------------- ONEPR.1
# Owner direction 2026-12-28: one PR per project, no longer one PR per work package.
if wants ONEPR.1; then
  missing=()
  grep -qF 'Project PR lineage — owner direction 2026-12-28' CLAUDE.md \
    || missing+=("CLAUDE.md lacks the Project PR lineage rule")
  grep -qF 'One PR per project' CLAUDE.md \
    || missing+=("CLAUDE.md lacks the one PR per project bullet")
  for f in \
    .claude/skills/conveyor-ci-flow/SKILL.md \
    .claude/skills/conveyor-refusals/SKILL.md \
    .claude/skills/issue-pickup/SKILL.md \
    .claude/skills/issue-deliver/SKILL.md \
    .claude/skills/issue-create/SKILL.md \
    .claude/skills/issue-sweep/SKILL.md \
    .claude/skills/bdd-delivery/SKILL.md \
    .claude/skills/delivery-unit/SKILL.md \
    .claude/skills/conveyor-git/SKILL.md \
    .claude/skills/programme-sync/SKILL.md \
    .claude/agents/conveyor-scout.md; do
    grep -qF '2026-12-28' "$f" || missing+=("$f does not cite owner direction 2026-12-28")
    grep -qE 'one PR per project|one project = one PR|project = one PR|project = exactly one PR|project is \*\*one PR\*\*|project is delivered as one PR' "$f" \
      || missing+=("$f does not state one project = one PR")
  done
  if [ "${#missing[@]}" -eq 0 ]; then
    ok "ONEPR.1 CLAUDE.md, the skills and the conveyor-scout agent state one PR per project"
  else
    for m in "${missing[@]}"; do bad "ONEPR.1 $m"; done
  fi
fi

if [ "$fail" -ne 0 ]; then
  echo "FAIL: delivery skills conformance"
  exit 1
fi
echo "ok: delivery skills conformance"
