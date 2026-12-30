#!/usr/bin/env bash
# P0 (#4328) — the programme definition acceptance scenarios P0.1-P0.4
#
# @verify=P0.1 — the declared gate is discharged by an executable capability check
# @verify=P0.2 — every closure output names its real gate and commit
# @verify=P0.3 — the live status is corrected to the measured state
# @verify=P0.4 — the live design site serves the declared P0 definition set with complete provenance
#
# Offline: asserts each named Rust test is defined and not #[ignore]d and that the design
# declares the scenario; runs the named offline shell harness or audit unittest and requires
# exit 0. P0.4 is a live read: it is refused, and fails, without CONVEYOR_LIVE_READ=1 (see
# programme_design_live_read.sh). The Rust proofs themselves run in preflight.yml / ci-public; this harness never
# compiles.
#
# Usage: bash scripts/ci/tests/p0_programme_definition_proof.sh [<scenario-id>|<file>::<ref>]
#   <scenario-id> or no argument runs by scenario id / all.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# id|kind|file|ref|doc|description
ROWS=(
  "P0.1|py|scripts/ci/tests/test_audit_p0.py|DeclaredGateTests|scripts/ci/tests/test_audit_p0.py|the declared gate is discharged by an executable capability check"
  "P0.2|py|scripts/ci/tests/test_audit_p0.py|OutputProvenanceTests|scripts/ci/tests/test_audit_p0.py|every closure output names its real gate and commit"
  "P0.3|py|scripts/ci/tests/test_audit_p0.py|StatusTruthTests|scripts/ci/tests/test_audit_p0.py|the live status is corrected to the measured state"
  "P0.4|shell|scripts/ci/tests/programme_design_live_read.sh|P0.4|scripts/ci/tests/programme_design_live_read.sh|the live design site serves the declared P0 definition set with complete provenance"
)

not_ignored() { # <file> <fn-name>: exit 0 when the test is not #[ignore]d
  python3 -I - "$1" "$2" <<'PY'
import importlib.util, sys
from pathlib import Path
path, name = sys.argv[1], sys.argv[2]
script = Path("scripts/ci/gate_evidence.py").resolve()
spec = importlib.util.spec_from_file_location("gate_evidence", script)
module = importlib.util.module_from_spec(spec)
sys.dont_write_bytecode = True
spec.loader.exec_module(module)
source = Path(path).read_text(encoding="utf-8")
if module.rust_test_ignored(source, name):
    raise SystemExit(1)
PY
}

run_scenario() { # <id> <kind> <file> <ref> <doc> <description>
  local id="$1" kind="$2" file="$3" ref="$4" doc="$5" desc="$6"
  if [ ! -f "$file" ]; then
    bad "$id — missing $file"
    return
  fi
  case "$kind" in
    rust)
      if ! grep -Eq "(async )?fn ${ref}\(" "$file"; then
        bad "$id — $file does not define $ref"
        return
      fi
      if ! not_ignored "$file" "$ref"; then
        bad "$id — $file::$ref is #[ignore]d (an ignored test proves nothing)"
        return
      fi
      if ! grep -Fq "@verify=$id" "$doc"; then
        bad "$id — $doc carries no @verify=$id"
        return
      fi
      ok "$id $desc — $file::$ref is defined and un-ignored"
      echo "ok: $id"
      ;;
    shell)
      local out
      out="$(bash "$file" "$ref" 2>&1)"
      if [ $? -ne 0 ]; then
        bad "$id — $file $ref exited non-zero: $(printf '%s' "$out" | tail -1)"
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
      local out
      out="$(python3 -I "$file" "$ref" 2>&1)"
      if [ $? -ne 0 ]; then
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
  echo "p0_programme_definition_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "p0_programme_definition_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "p0_programme_definition_proof: $only ok"
else
  echo "p0_programme_definition_proof: all ${#ROWS[@]} scenarios ok"
fi
