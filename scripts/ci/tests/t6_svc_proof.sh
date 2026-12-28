#!/usr/bin/env bash
# T6 — development project: the 8 behavioural @verify scenarios of AS-09 (delivery project
# record) and AS-29 (development execution), each bound to the Rust test that proves it.
#
# @verify=svc-09.1 — a development project records every step in order and refuses a skipped step
# @verify=svc-09.2 — a red CI run refuses the merge gate
# @verify=svc-09.3 — the implementer cannot decide its own merge gate
# @verify=svc-09.4 — closure resolves the CI run and merge sha and refuses a fabricated run
# @verify=svc-29.1 — a unit is merged only after its gate is green
# @verify=svc-29.2 — a merge before a green verdict is refused
# @verify=svc-29.3 — a failed deploy is rolled back
# @verify=svc-29.4 — opening a lane without a claimed unit is refused
#
# Offline: asserts that each named Rust test is defined in its file and is not #[ignore]d, and
# that the AS service design still declares the scenario. The Rust proofs themselves run in
# preflight.yml / ci-public; this harness never compiles.
#
# Usage: bash scripts/ci/tests/t6_svc_proof.sh [<rust-test-ref>|<scenario-id>]
#   <rust-test-ref> is the filter the T6 manifest's [[scenario]] commands pass
#   (crates/actions/tests/<file>.rs::<fn>); an id or no argument runs by scenario id / all.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok $1"; }
bad() { echo "FAIL: $1"; fail=1; }

ROWS=(
  "svc-09.1|crates/actions/tests/development_project.rs|a_development_project_records_every_step_from_lane_to_live_verify|a development project records every step in order and refuses a skipped step"
  "svc-09.2|crates/actions/tests/development_project.rs|a_red_ci_run_refuses_the_merge_gate|a red CI run refuses the merge gate"
  "svc-09.3|crates/actions/tests/development_project.rs|the_implementer_cannot_decide_its_own_merge_gate|the implementer cannot decide its own merge gate"
  "svc-09.4|crates/actions/tests/development_closure_receipt.rs||closure resolves the CI run and merge sha and refuses a fabricated run"
  "svc-29.1|crates/actions/tests/dev_family.rs|dev_verify_records_a_verdict_and_merge_pins_the_exact_ci_head|a unit is merged only after its gate is green"
  "svc-29.2|crates/actions/tests/dev_family.rs|dev_merge_on_red_ci_is_refused_with_409|a merge before a green verdict is refused"
  "svc-29.3|crates/actions/tests/dev_family.rs|dev_rollback_restores_the_previous_revision_after_a_failed_probe|a failed deploy is rolled back"
  "svc-29.4|crates/actions/tests/dev_family.rs|dev_open_without_a_claimed_issue_or_pushed_lane_is_refused|opening a lane without a claimed unit is refused"
)

AS_DOCS=(
  docs/plans/architecture/services/AS-09-delivery-project-record.md
  docs/plans/architecture/services/AS-29-development-execution.md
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

file_has_test() { # <file>: exit 0 when the file defines at least one non-ignored test fn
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
names = re.findall(
    r"#\[(?:tokio::)?test\b[^\]]*\]\s*(?:pub\s+)?(?:async\s+)?fn\s+([A-Za-z_]\w*)\s*\(",
    source,
)
if not any(not module.rust_test_ignored(source, name) for name in names):
    raise SystemExit(1)
PY
}

as_declares() { # <id>: exit 0 when one of this project's AS designs carries @verify=<id>
  local id="$1" doc
  for doc in "${AS_DOCS[@]}"; do
    if grep -Fq "@verify=$id" "$doc"; then
      return 0
    fi
  done
  return 1
}

run_scenario() { # <id> <file> <fn> <description>
  local id="$1" file="$2" fn="$3" desc="$4"
  if [ ! -f "$file" ]; then
    bad "$id — missing $file"
    return
  fi
  if [ -z "$fn" ]; then
    if ! file_has_test "$file"; then
      bad "$id — $file defines no non-ignored #[test]/#[tokio::test] function"
      return
    fi
  else
    if ! grep -Eq "(async )?fn ${fn}\(" "$file"; then
      bad "$id — $file does not define $fn"
      return
    fi
    if ! not_ignored "$file" "$fn"; then
      bad "$id — $file::$fn is #[ignore]d (an ignored test proves nothing)"
      return
    fi
  fi
  if ! as_declares "$id"; then
    bad "$id — no AS-09/AS-29 design carries @verify=$id"
    return
  fi
  if [ -z "$fn" ]; then
    ok "$id $desc — $file defines a non-ignored test"
  else
    ok "$id $desc — $file::$fn is defined and un-ignored"
  fi
  echo "ok: $id"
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
  echo "t6_svc_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "t6_svc_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "t6_svc_proof: $only ok"
else
  echo "t6_svc_proof: all 8 scenarios ok"
fi
