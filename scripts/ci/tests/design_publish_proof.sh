#!/usr/bin/env bash
# DESIGN-PUBLISH (#2856) — the acceptance scenarios DESIGN-PUBLISH.1-DESIGN-PUBLISH.3, and two extra checks
#
# DESIGN-PUBLISH.1 — the declared gate is discharged by an executable capability check
# DESIGN-PUBLISH.2 — every output has its gate and commit, and none is retrospective or placeholder
# DESIGN-PUBLISH.3 — closed only when P1 and P2 pass, otherwise held open with the gaps recorded
#
# The extra checks are not scenarios of the issue and run only by name:
# DESIGN-PUBLISH-GAP-RECORD — the recorded provenance gap is what the outputs measure
# DESIGN-PUBLISH-PROVEN — the project is proven; it runs this harness itself
#
# Offline: runs the named audit test class of scripts/ci/tests/test_audit_design_publish.py and
# requires exit 0. A scenario judges the pinned design-pack snapshot, not the live record, and its
# output names that snapshot. The rules behind .2, .3 and the extra checks have fixtures in both directions:
# design_publish_packages.sh --rules. This harness never compiles and never touches a database.
#
# Usage: bash scripts/ci/tests/design_publish_proof.sh [<scenario-id>|<file>::<ref>|--list]
#   no argument runs DESIGN-PUBLISH.1-DESIGN-PUBLISH.3; --list prints those ids.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# id|kind|file|ref|doc|description
ROWS=(
  "DESIGN-PUBLISH.1|py|scripts/ci/tests/test_audit_design_publish.py|CapabilityManifestTests|scripts/ci/tests/test_audit_design_publish.py|the declared gate is discharged by an executable capability check"
  "DESIGN-PUBLISH.2|py|scripts/ci/tests/test_audit_design_publish.py|ProvenanceTests|scripts/ci/tests/test_audit_design_publish.py|every output has its gate and commit, and none is retrospective or placeholder"
  "DESIGN-PUBLISH.3|py|scripts/ci/tests/test_audit_design_publish.py|StatusTruthTests|scripts/ci/tests/test_audit_design_publish.py|closed only when P1 and P2 pass, otherwise held open with the gaps recorded"
  "DESIGN-PUBLISH-GAP-RECORD|py|scripts/ci/tests/test_audit_design_publish.py|GapRecordTests|scripts/ci/tests/test_audit_design_publish.py|the recorded provenance gap is what the outputs measure"
  "DESIGN-PUBLISH-PROVEN|py|scripts/ci/tests/test_audit_design_publish.py|ProjectProofTests|scripts/ci/tests/test_audit_design_publish.py|the project is proven: every gate check passes now, and P2 is closed"
)

run_scenario() { # <id> <kind> <file> <ref> <doc> <description>
  local id="$1" kind="$2" file="$3" ref="$4" doc="$5" desc="$6"
  if [ ! -f "$file" ]; then
    bad "$id — missing $file"
    return
  fi
  case "$kind" in
    py)
      if ! grep -Fq "@verify=$id" "$file"; then
        bad "$id — $file carries no @verify=$id"
        return
      fi
      local out rc
      out="$(python3 -I "$file" "$ref" 2>&1)"
      rc=$?
      printf '%s\n' "$out" | grep -F "$id: " || true
      if [ "$rc" -ne 0 ]; then
        bad "$id — $file $ref exited non-zero: $(printf '%s' "$out" | tail -1)"
        return
      fi
      ok "$id $desc — $file $ref passed"
      echo "ok: $id"
      ;;
    *)
      bad "$id — unknown kind $kind"
      ;;
  esac
}

by_name_only() { case "$1" in DESIGN-PUBLISH-GAP-RECORD | DESIGN-PUBLISH-PROVEN) return 0 ;; esac; return 1; }
if [ "$only" = "--list" ]; then
  for row in "${ROWS[@]}"; do
    by_name_only "${row%%|*}" || echo "${row%%|*}"
  done
  exit 0
fi

matched=0
for row in "${ROWS[@]}"; do
  IFS='|' read -r id kind file ref doc desc <<<"$row"
  if [ -z "$only" ] && by_name_only "$id"; then
    continue
  fi
  if [ -z "$only" ] || [ "$only" = "$id" ] || [ "$only" = "$file::$ref" ]; then
    matched=1
    run_scenario "$id" "$kind" "$file" "$ref" "$doc" "$desc"
  fi
done

if [ -n "$only" ] && [ "$matched" -eq 0 ]; then
  echo "design_publish_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "design_publish_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "design_publish_proof: $only ok"
else
  echo "design_publish_proof: DESIGN-PUBLISH.1-DESIGN-PUBLISH.3 ok"
fi
