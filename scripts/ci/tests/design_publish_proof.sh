#!/usr/bin/env bash
# DESIGN-PUBLISH (#2856) — the acceptance scenarios DESIGN-PUBLISH.1-DESIGN-PUBLISH.4
#
# DESIGN-PUBLISH.1 — the declared gate is discharged by an executable capability check
# DESIGN-PUBLISH.2 — every closure output names its real gate and commit
# DESIGN-PUBLISH.3 — the live status is corrected to the measured state
# DESIGN-PUBLISH.4 — the live design site serves the declared DESIGN-PUBLISH outputs with complete provenance
#
# Offline: runs the named audit test class of scripts/ci/tests/test_audit_design_publish.py and
# requires exit 0, or the committed shell harness of a live read. The test class itself proves
# the scenario positively on the repository state and negatively on fixtures that must be
# refused; the live read (DESIGN-PUBLISH.4) reads the served /design/ page and outputs.js
# against the declared set in the seed, and is refused, and fails, without CONVEYOR_LIVE_READ=1.
# This harness never compiles.
#
# Usage: bash scripts/ci/tests/design_publish_proof.sh [<scenario-id>|<file>::<ref>]
#   <scenario-id> or no argument runs by scenario id / all.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# id|kind|file|ref|doc|description
ROWS=(
  "DESIGN-PUBLISH.1|py|scripts/ci/tests/test_audit_design_publish.py|CapabilityManifestTests|scripts/ci/tests/test_audit_design_publish.py|the declared gate is discharged by an executable capability check"
  "DESIGN-PUBLISH.2|py|scripts/ci/tests/test_audit_design_publish.py|ProvenanceGapTests|scripts/ci/tests/test_audit_design_publish.py|every closure output names its real gate and commit (OPEN: recorded, not claimed)"
  "DESIGN-PUBLISH.3|py|scripts/ci/tests/test_audit_design_publish.py|StatusTruthTests|scripts/ci/tests/test_audit_design_publish.py|the live status is corrected to the measured state (OPEN: held open, gaps recorded)"
  "DESIGN-PUBLISH.4|shell|scripts/ci/tests/programme_design_live_read.sh|DESIGN-PUBLISH.4|scripts/ci/tests/programme_design_live_read.sh|the live design site serves the declared DESIGN-PUBLISH outputs with complete provenance"
)

run_scenario() { # <id> <kind> <file> <ref> <doc> <description>
  local id="$1" kind="$2" file="$3" ref="$4" doc="$5" desc="$6"
  if [ ! -f "$file" ]; then
    bad "$id — missing $file"
    return
  fi
  case "$kind" in
    shell)
      local out rc
      out="$(bash "$file" "$ref" 2>&1)"
      rc=$?
      if [ "$rc" -ne 0 ]; then
        bad "$id — $file $ref exited $rc: $(printf '%s' "$out" | tail -1)"
        return
      fi
      # Exit 0 is not enough: only the reader's own ok line is a live read.
      if ! grep -q "^ok: $id " <<<"$out"; then
        bad "$id — $file $ref printed no 'ok: $id' line: $(printf '%s' "$out" | tail -1)"
        return
      fi
      ok "$id $desc — $file $ref passed"
      echo "ok: $id"
      ;;
    py)
      if ! grep -Fq "@verify=$id" "$file"; then
        bad "$id — $file carries no @verify=$id"
        return
      fi
      local out rc
      out="$(python3 -I "$file" "$ref" 2>&1)"
      rc=$?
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

matched=0
for row in "${ROWS[@]}"; do
  IFS='|' read -r id kind file ref doc desc <<<"$row"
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
  echo "design_publish_proof: all ${#ROWS[@]} scenarios ok"
fi
