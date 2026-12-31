#!/usr/bin/env bash
# Conformance fixture for the #4146 lineage-migration batch: one batch head carries all five
# lineage-migration deliverables (#3848–#3852), the five offline harnesses pass and the offline
# early gate passes.
#   @verify=LMB.1 the batch head carries every script, harness and evidence report of the five branches
#   @verify=LMB.2 the five lineage-migration harnesses pass at the batch head
#   @verify=LMB.3 the offline early gate passes at the batch head
# Offline: no network, no gh, no clock.
# Usage: bash scripts/ci/tests/lineage_migration_batch.sh [LMB.1|LMB.2|LMB.3]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|LMB.1|LMB.2|LMB.3) ;;
  *) echo "lineage_migration_batch.sh: unknown scenario $only (want LMB.1|LMB.2|LMB.3)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

need_file() { # need_file <scenario> <path>
  local sc="$1" f="$2"
  if [ ! -s "$f" ]; then bad "$sc $f is missing or empty"; fi
}
need_text() { # need_text <scenario> <file> <needle>
  local sc="$1" f="$2" needle="$3"
  if [ ! -f "$f" ]; then bad "$sc $f is missing"; return; fi
  grep -qF -- "$needle" "$f" || bad "$sc $f does not contain: $needle"
}

# --------------------------------------------------------------------------- LMB.1
if wants LMB.1; then
  for f in \
    scripts/ci/work_package_migration_notice.py \
    scripts/ci/issue_structure_rework.py \
    scripts/ci/wp_anchor_issues.py \
    scripts/ci/in_flight_pr_rework.py \
    scripts/ci/in_flight_map.py; do
    need_file LMB.1 "$f"
  done
  for f in \
    scripts/ci/tests/work_package_session_contract.sh \
    scripts/ci/tests/issue_structure_rework.sh \
    scripts/ci/tests/wp_anchor_issues.sh \
    scripts/ci/tests/in_flight_pr_rework.sh \
    scripts/ci/tests/in_flight_map.sh; do
    need_file LMB.1 "$f"
  done
  for f in \
    docs/evidence/work-package-lineage/2026-12-27-migration-notice.json \
    docs/evidence/work-package-lineage/2026-12-27-hook-gate-conflicts.md \
    docs/evidence/lineage/issue-structure-rework-2026-12-27.json \
    docs/evidence/lineage/wp-anchor-issues-2026-12-27.json \
    docs/evidence/lineage/in-flight-pr-rework-2026-12-27.json \
    docs/evidence/lineage/in-flight-map-2026-12-27.json \
    docs/evidence/lineage/in-flight-snapshot-2026-12-27.json; do
    need_file LMB.1 "$f"
  done
  # #3851 fix: legacy in-flight PRs keep their own title — no LEGACY prefix is applied.
  if grep -qF 'f"LEGACY {project} — {desc}"' scripts/ci/in_flight_pr_rework.py; then
    bad "LMB.1 in_flight_pr_rework.py still applies the LEGACY title prefix"
  fi
  need_text LMB.1 scripts/ci/in_flight_pr_rework.py "no LEGACY prefix is applied"
  [ "$fail" -eq 0 ] && ok "LMB.1 the batch head carries every script, harness and evidence report of the five branches"
fi

# --------------------------------------------------------------------------- LMB.2
if wants LMB.2; then
  for h in \
    work_package_session_contract.sh \
    issue_structure_rework.sh \
    wp_anchor_issues.sh \
    in_flight_pr_rework.sh \
    in_flight_map.sh; do
    if ! out="$(bash "scripts/ci/tests/$h" 2>&1)"; then
      bad "LMB.2 $h exited non-zero: $(printf '%s' "$out" | tail -2 | tr '\n' ' ')"
      continue
    fi
    printf '%s\n' "$out" | grep -q '^ok: ' || bad "LMB.2 $h printed no ok line"
  done
  [ "$fail" -eq 0 ] && ok "LMB.2 the five lineage-migration harnesses pass at the batch head"
fi

# --------------------------------------------------------------------------- LMB.3
if wants LMB.3; then
  if ! out="$(bash scripts/ci/early-gate.sh 2>&1)"; then
    bad "LMB.3 early-gate.sh exited non-zero: $(printf '%s' "$out" | tail -3 | tr '\n' ' ')"
  fi
  [ "$fail" -eq 0 ] && ok "LMB.3 the offline early gate passes at the batch head"
fi

if [ "$fail" -ne 0 ]; then exit 1; fi
