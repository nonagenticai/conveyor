#!/usr/bin/env bash
# T4 (#4332) — kanban coach: the 4 behavioural @verify scenarios of AS-22 (coach), each bound
# to the Rust test that proves it.
#
# @verify=svc-22.1 — an interruption yields one coach card, one triage and one remedy
# @verify=svc-22.2 — a low-confidence triage routes to ask and opens a human gate
# @verify=svc-22.3 — a repeat signature escalates instead of opening a second card
# @verify=svc-22.4 — a systemic class opens one measured kata
#
# Offline: asserts that each named Rust test is defined in its file and is not #[ignore]d, and
# that the AS-22 service design still declares the scenario. The Rust proofs themselves run in
# preflight.yml / ci-public; this harness never compiles.
#
# Usage: bash scripts/ci/tests/t4_svc_proof.sh [<rust-test-ref>|<scenario-id>]
#   <rust-test-ref> is crates/actions/tests/<file>.rs::<fn>; an id or no argument runs by
#   scenario id / all.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

AS_DOC="docs/plans/architecture/services/AS-22-coach.md"

ROWS=(
  "svc-22.1|crates/actions/tests/coach.rs|an_interruption_yields_one_coach_card_one_triage_and_one_remedy|an interruption yields one coach card, one triage and one remedy"
  "svc-22.2|crates/actions/tests/coach.rs|a_low_confidence_triage_routes_to_ask|a low-confidence triage routes to ask and opens a human gate"
  "svc-22.3|crates/actions/tests/coach.rs|a_repeat_signature_escalates_instead_of_a_second_card|a repeat signature escalates instead of opening a second card"
  "svc-22.4|crates/actions/tests/coach.rs|a_systemic_class_opens_one_measured_kata|a systemic class opens one measured kata"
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

file_has_unignored_test() { # <file>: exit 0 when the file defines a non-ignored test fn
  python3 -I - "$1" <<'PY'
import importlib.util, re, sys
from pathlib import Path
path = sys.argv[1]
script = Path("scripts/ci/gate_evidence.py").resolve()
spec = importlib.util.spec_from_file_location("gate_evidence", script)
module = importlib.util.module_from_spec(spec)
sys.dont_write_bytecode = True
spec.loader.exec_module(module)
source = Path(path).read_text(encoding="utf-8")
pattern = re.compile(
    r"#\[\s*(?:tokio::test|test)(?:\s*\([^\)]*\))?\s*\]"
    r"(?:\s*#\[[^\]]*\])*"
    r"\s*(?:pub\s+)?(?:async\s+)?fn\s+(\w+)\s*\(",
    re.S,
)
names = pattern.findall(source)
if not any(not module.rust_test_ignored(source, name) for name in names):
    raise SystemExit(1)
PY
}

run_scenario() { # <id> <file> <fn> <description>
  local id="$1" file="$2" fn="$3" desc="$4"
  if [ ! -f "$file" ]; then
    bad "$id — missing $file"
    return
  fi
  if [ -n "$fn" ]; then
    if ! grep -Eq "(async )?fn ${fn}\(" "$file"; then
      bad "$id — $file does not define $fn"
      return
    fi
    if ! not_ignored "$file" "$fn"; then
      bad "$id — $file::$fn is #[ignore]d (an ignored test proves nothing)"
      return
    fi
  else
    if ! file_has_unignored_test "$file"; then
      bad "$id — $file defines no non-ignored #[test]/#[tokio::test] function"
      return
    fi
  fi
  if ! grep -Fq "@verify=$id" "$AS_DOC"; then
    bad "$id — AS-22 design carries no @verify=$id"
    return
  fi
  if [ -n "$fn" ]; then
    ok "$id $desc — $file::$fn is defined and un-ignored"
  else
    ok "$id $desc — $file defines a non-ignored test"
  fi
}

matched=0
for row in "${ROWS[@]}"; do
  IFS='|' read -r id file fn desc <<<"$row"
  if [ -z "$only" ] || [ "$only" = "$id" ] || { [ -n "$fn" ] && [ "$only" = "$file::$fn" ]; }; then
    matched=1
    run_scenario "$id" "$file" "$fn" "$desc"
  fi
done

if [ -n "$only" ] && [ "$matched" -eq 0 ]; then
  echo "t4_svc_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "t4_svc_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "t4_svc_proof: $only ok"
else
  echo "t4_svc_proof: all 4 scenarios ok"
fi
