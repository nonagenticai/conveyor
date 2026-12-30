#!/usr/bin/env bash
# Conformance fixture for the work-package PR lineage (ADR 0043 / owner direction 2026-12-27)
# under the accepted ADR 0044 project = one PR model (owner direction 2026-12-28, adopted
# 2026-12-29): the session entry contract, the skill cards, the migration notice and the
# hook/gate conflict report state the current rule, the retained work-package identity and the
# legacy exemption.
#   @verify=WPS.1 the entry contract and delivery plan state the project = one PR lineage (ADR 0044) and the retained work-package identity with the legacy exemption
#   @verify=WPS.2 the delivery skills carry the current project = one PR rule, date note and legacy exemption
#   @verify=WPS.3 no skill states the old issue-per-branch rule as the default for new work and each carries a dated rule note
#   @verify=WPS.4 every in-flight open PR and claimed issue carries the migration notice and the ledger records it
#   @verify=WPS.5 the conflicting hooks, workflow triggers and scripts are named in the committed report, and preflight matches the live wp/** trigger
# Offline: no network, no gh, no clock.
# Usage: bash scripts/ci/tests/work_package_session_contract.sh [WPS.1|WPS.2|WPS.3|WPS.4|WPS.5]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|WPS.1|WPS.2|WPS.3|WPS.4|WPS.5) ;;
  *) echo "work_package_session_contract.sh: unknown scenario $only (want WPS.1|WPS.2|WPS.3|WPS.4|WPS.5)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

need() { # need <scenario> <file> <needle>
  local sc="$1" f="$2" needle="$3"
  if [ ! -f "$f" ]; then bad "$sc $f is missing"; return; fi
  grep -qF -- "$needle" "$f" || bad "$sc $f does not contain: $needle"
}

CLAUDE="CLAUDE.md"
DELIVERY="docs/plans/03-DELIVERY.md"
PICKUP=".claude/skills/issue-pickup/SKILL.md"
DELIVER=".claude/skills/issue-deliver/SKILL.md"
CREATE=".claude/skills/issue-create/SKILL.md"
CI_FLOW=".claude/skills/conveyor-ci-flow/SKILL.md"
GIT=".claude/skills/conveyor-git/SKILL.md"
REFUSALS=".claude/skills/conveyor-refusals/SKILL.md"
SWEEP=".claude/skills/issue-sweep/SKILL.md"
QUEUE=".claude/skills/queue-operations/SKILL.md"
UNIT=".claude/skills/delivery-unit/SKILL.md"
SYNC=".claude/skills/programme-sync/SKILL.md"
BDD=".claude/skills/bdd-delivery/SKILL.md"
SCOUT=".claude/agents/conveyor-scout.md"
NOTICE="scripts/ci/work_package_migration_notice.py"
LEDGER="docs/evidence/work-package-lineage/2026-12-27-migration-notice.json"
CONFLICTS="docs/evidence/work-package-lineage/2026-12-27-hook-gate-conflicts.md"

# --------------------------------------------------------------------------- WPS.1
if wants WPS.1; then
  for f in "$CLAUDE" "$DELIVERY"; do
    for needle in \
      "owner direction 2026-12-27" \
      "owner direction 2026-12-28" \
      "ADR 0044" \
      "project = one PR" \
      "0043-work-package-pr-lineage.md" \
      "work-package" \
      "wp:<uuid>" \
      "wp/<project-key>-<wp8>-<slug>" \
      "duplicate_work_package_pr" \
      "task_pr_forbidden" \
      "Legacy exemption" \
      "2026-12-27T00:00:00Z"; do
      need WPS.1 "$f" "$needle"
    done
  done
  for needle in "work-package" "wp/<project-key>-<wp8>-<slug>" "one PR" "task" "never gets its own branch or PR"; do
    need WPS.1 "$CLAUDE" "$needle"
  done
  for needle in "Closes #<anchor>" "Closes #<task>" "One rule covers both." "one lane and exactly one PR"; do
    need WPS.1 "$DELIVERY" "$needle"
  done
  for f in "docs/plans/00-INDEX.md" "README.md" "CONTRIBUTING.md" "docs/plans/07-BDD-DELIVERY.md" "docs/SPEC_V2.md"; do
    need WPS.1 "$f" "2026-12-27"
    need WPS.1 "$f" "work-package"
  done
  need WPS.1 "docs/SPEC_V2.md" "wp/<project-key>-<wp8>-<slug>"
  [ "$fail" -eq 0 ] && ok "WPS.1 the entry contract and delivery plan state the work-package PR lineage with the legacy exemption"
fi

# --------------------------------------------------------------------------- WPS.2
if wants WPS.2; then
  for f in "$PICKUP" "$DELIVER" "$CREATE" "$CI_FLOW"; do
    need WPS.2 "$f" "owner direction 2026-12-28"
    need WPS.2 "$f" "work-package"
    need WPS.2 "$f" "wp/<project-key>-<wp8>-<slug>"
    need WPS.2 "$f" "wp:<uuid>"
    grep -qE 'one PR per project|one project = one PR|project = one PR|project = exactly one PR|project is \*\*one PR\*\*|project is delivered as one PR' "$f" \
      || bad "WPS.2 $f does not state one project = one PR"
  done
  need WPS.2 "$PICKUP" "ADR 0043"
  need WPS.2 "$PICKUP" "task"
  need WPS.2 "$DELIVER" "Closes #<anchor>"
  need WPS.2 "$DELIVER" "Closes #<task>"
  need WPS.2 "$DELIVER" "legacy"
  need WPS.2 "$CREATE" "task"
  need WPS.2 "$CI_FLOW" "legacy"
  [ "$fail" -eq 0 ] && ok "WPS.2 the delivery skills carry the work-package rule, date note and legacy exemption"
fi

# --------------------------------------------------------------------------- WPS.3
if wants WPS.3; then
  for f in "$PICKUP" "$DELIVER" "$CREATE" "$CI_FLOW" "$GIT" "$REFUSALS" "$SWEEP" "$QUEUE" "$UNIT" "$SYNC" "$BDD" "$SCOUT"; do
    if [ ! -f "$f" ]; then bad "WPS.3 $f is missing"; continue; fi
    grep -qE 'work-package|work package|work package PR' "$f" || bad "WPS.3 $f names no work package"
    grep -qE '2026-12-27|ADR 0043|2026-12-28|ADR 0044' "$f" || bad "WPS.3 $f carries no dated delivery-rule note (2026-12-27/ADR 0043 or 2026-12-28/ADR 0044)"
    if grep -qE 'one issue = one branch|One issue = one branch|one issue, one branch, one PR|One issue is one branch' "$f"; then
      grep -qiE 'legacy|grandfathered|in.flight|transitional' "$f" \
        || bad "WPS.3 $f states the old issue-per-branch rule with no legacy exemption note"
    fi
  done
  for f in "$SWEEP" "$QUEUE" "$UNIT" "$SYNC" "$REFUSALS" "$SCOUT"; do
    grep -qE 'wp/|work-package' "$f" || bad "WPS.3 $f names no wp/ branch or work-package rule"
  done
  [ "$fail" -eq 0 ] && ok "WPS.3 no skill states the old issue-per-branch rule as the default for new work"
fi

# --------------------------------------------------------------------------- WPS.4
if wants WPS.4; then
  if [ ! -f "$NOTICE" ]; then
    bad "WPS.4 $NOTICE is missing"
  else
    msg="$(python3 "$NOTICE" --message 2>&1)" || bad "WPS.4 notice script --message failed"
    for needle in \
      "work-package-lineage-migration-2026-12-27" \
      "work-package" \
      "wp:<uuid>" \
      "wp/<project-key>-<wp8>-<slug>" \
      "task" \
      "legacy" \
      "grandfathered" \
      "0043-work-package-pr-lineage.md"; do
      case "$msg" in *"$needle"*) ;; *) bad "WPS.4 notice message missing: $needle" ;; esac
    done
    for needle in "--verify" "--post" "status:claimed" "pulls?state=open"; do
      need WPS.4 "$NOTICE" "$needle"
    done
  fi
  if [ ! -f "$LEDGER" ]; then
    bad "WPS.4 $LEDGER is missing"
  else
    python3 - "$LEDGER" <<'PY' || bad "WPS.4 ledger is malformed or incomplete"
import json, sys
data = json.load(open(sys.argv[1], encoding="utf-8"))
assert data.get("schema") == "work-package-lineage-migration-notice/v1", "schema"
assert "work-package-lineage-migration-2026-12-27" in data.get("marker", ""), "marker"
prs = data.get("open_prs") or []
issues = data.get("claimed_issues") or []
assert prs, "open_prs empty"
assert issues, "claimed_issues empty"
counts = data.get("counts") or {}
assert counts.get("open_prs") == len(prs), "counts.open_prs mismatch"
assert counts.get("claimed_issues") == len(issues), "counts.claimed_issues mismatch"
assert counts.get("total") == len(prs) + len(issues), "counts.total mismatch"
assert counts.get("missing") == 0, "counts.missing is not 0"
for row in prs + issues:
    assert row.get("marker_present") is True, f"unmarked recipient #{row.get('number')}"
    assert row.get("comment_url"), f"recipient #{row.get('number')} has no comment_url"
PY
  fi
  [ "$fail" -eq 0 ] && ok "WPS.4 every in-flight open PR and claimed issue carries the migration notice and the ledger records it"
fi

# --------------------------------------------------------------------------- WPS.5
if wants WPS.5; then
  if [ ! -f "$CONFLICTS" ]; then
    bad "WPS.5 $CONFLICTS is missing"
  else
    for needle in \
      "block-unissued-pr.py" \
      "block-unready-claim.py" \
      "block-over-cap-lane.py" \
      "preflight.yml" \
      "board.py" \
      "issue_contract.py" \
      "pr_contract.py" \
      "queue_alarm.py" \
      "queue_heal.py" \
      "served-spec-lock.py" \
      "wip.py" \
      "control_snapshot.py" \
      "wp/**" \
      "gate-wiring"; do
      need WPS.5 "$CONFLICTS" "$needle"
    done
  fi
  # The guarded hooks are not edited by this unit: the legacy patterns are still on the tree.
  need WPS.5 ".claude/hooks/block-unissued-pr.py" '^issue/[0-9]+-.+'
  need WPS.5 ".claude/hooks/block-unready-claim.py" '^issue/(\d+)(?:-|$)'
  need WPS.5 ".claude/hooks/block-over-cap-lane.py" 'BRANCH_PREFIX = "issue/"'
  need WPS.5 ".github/workflows/preflight.yml" "branches: ['issue/**', 'lane/**', 'slice/**', 'wp/**']"
  if grep -qF "'project/**'" .github/workflows/preflight.yml || grep -qF "'tranche/**'" .github/workflows/preflight.yml; then
    bad "WPS.5 .github/workflows/preflight.yml must not trigger on project/** or tranche/** (ADR 0044 per-level CI)"
  fi
  [ "$fail" -eq 0 ] && ok "WPS.5 the conflicting hooks, workflow triggers and scripts are named in the committed report"
fi

exit "$fail"
