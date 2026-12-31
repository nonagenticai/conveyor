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
# Offline: asserts that each named Rust test is a #[test] in its file and is not #[ignore]d (a row
# may name several, all required), that this check notices when one is gone, and that the AS
# service design still declares the scenario. The Rust proofs themselves run in preflight.yml /
# ci-public; this harness never compiles.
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
  "svc-09.4|crates/actions/tests/development_closure_receipt.rs|a_fabricated_run_id_is_refused a_resolved_run_and_merge_close|closure resolves the CI run and merge sha and refuses a fabricated run"
  "svc-29.1|crates/actions/tests/dev_family.rs|dev_verify_records_a_verdict_and_merge_pins_the_exact_ci_head|a unit is merged only after its gate is green"
  "svc-29.2|crates/actions/tests/dev_family.rs|dev_merge_on_red_ci_is_refused_with_409|a merge before a green verdict is refused"
  "svc-29.3|crates/actions/tests/dev_family.rs|dev_rollback_restores_the_previous_revision_after_a_failed_probe|a failed deploy is rolled back"
  "svc-29.4|crates/actions/tests/dev_family.rs|dev_open_without_a_claimed_issue_or_pushed_lane_is_refused|opening a lane without a claimed unit is refused"
)

AS_DOCS=(
  docs/plans/architecture/services/AS-09-delivery-project-record.md
  docs/plans/architecture/services/AS-29-development-execution.md
)

is_live_test() { # <file> <fn-name>: exit 0 when <fn-name> is a #[test] that is not #[ignore]d
  python3 -I - "$1" "$2" <<'PY'
import importlib.util, re, sys
from pathlib import Path
path, name = sys.argv[1], sys.argv[2]
script = Path("scripts/ci/gate_evidence.py").resolve()
spec = importlib.util.spec_from_file_location("gate_evidence", script)
module = importlib.util.module_from_spec(spec)
sys.dont_write_bytecode = True
spec.loader.exec_module(module)
source = Path(path).read_text(encoding="utf-8")
declared = re.search(
    r"^#\[(?:tokio::)?test\b[^\]]*\]\s*(?:#\[[^\]]*\]\s*)*(?:pub\s+)?(?:async\s+)?fn\s+"
    + re.escape(name) + r"\s*\(",
    source,
    re.MULTILINE,
)
if not declared:
    raise SystemExit(f"does not define the test {name}")
if module.rust_test_ignored(source, name):
    raise SystemExit(f"{name} is #[ignore]d (an ignored test proves nothing)")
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

run_scenario() { # <id> <file> <fns> <description>
  local id="$1" file="$2" fns="$3" desc="$4" fn why
  if [ ! -f "$file" ]; then
    bad "$id — missing $file"
    return
  fi
  if [ -z "$fns" ]; then
    bad "$id — the row names no test"
    return
  fi
  for fn in $fns; do
    if ! why="$(is_live_test "$file" "$fn" 2>&1)"; then
      bad "$id — $file: $why"
      return
    fi
    # The control: the same file without this one test is refused.
    sed "s/fn ${fn}(/fn removed(/" "$file" >"$planted"
    if is_live_test "$planted" "$fn" 2>/dev/null; then
      bad "$id — the check does not notice that $file::$fn is gone"
      return
    fi
  done
  if ! as_declares "$id"; then
    bad "$id — no AS-09/AS-29 design carries @verify=$id"
    return
  fi
  ok "$id $desc — $file defines un-ignored: $fns"
  echo "ok: $id"
}

planted="$(mktemp)" || exit 1
trap 'rm -f "$planted"' EXIT

matched=0
for row in "${ROWS[@]}"; do
  IFS='|' read -r id file fns desc <<<"$row"
  selected=0
  if [ -z "$only" ] || [ "$only" = "$id" ]; then
    selected=1
  fi
  for fn in $fns; do
    if [ "$only" = "$file::$fn" ]; then
      selected=1
    fi
  done
  if [ "$selected" -eq 1 ]; then
    matched=1
    run_scenario "$id" "$file" "$fns" "$desc"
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
