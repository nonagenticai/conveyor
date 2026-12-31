#!/usr/bin/env bash
# T7 (#4332) — operations: the 4 behavioural @verify scenarios of AS-30 (operations), each
# bound to the Rust test (or the test module, where no single test proves the whole scenario)
# that proves it.
#
# @verify=svc-30.1 — an incident is triaged with no cluster write
# @verify=svc-30.2 — a destructive cluster write without its approval is refused
# @verify=svc-30.3 — an incident resolves with one linked postmortem and a systemic finding opens one kata
# @verify=svc-30.4 — cluster reads are broker-only and unconfigured clients fail closed
#
# Offline: asserts that each named Rust test is defined in its file and is not #[ignore]d (or,
# for a scenario proved by several tests in one module, that the module defines at least one
# non-ignored test), and that the AS-30 service design still declares the scenario. The Rust
# proofs themselves run in preflight.yml / ci-public; this harness never compiles.
#
# Usage: bash scripts/ci/tests/t7_svc_proof.sh [<rust-test-ref>|<scenario-id>]
#   <rust-test-ref> is crates/actions/tests/<file>.rs::<fn>; an id or no argument runs by
#   scenario id / all.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

AS_DOC="docs/plans/architecture/services/AS-30-operations.md"

ROWS=(
  "svc-30.1|crates/actions/tests/ops.rs|an_incident_is_triaged_with_no_write|an incident is triaged with no cluster write"
  "svc-30.2|crates/actions/tests/ops_write.rs|a_destructive_call_without_approval_is_refused|a destructive cluster write without its approval is refused"
  "svc-30.3|crates/actions/tests/ops.rs||an incident resolves with one linked postmortem and a systemic finding opens one kata"
  "svc-30.4|crates/actions/tests/ops_read.rs||cluster reads are broker-only and unconfigured clients fail closed"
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
    bad "$id — AS-30 design carries no @verify=$id"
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
  echo "t7_svc_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "t7_svc_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "t7_svc_proof: $only ok"
else
  echo "t7_svc_proof: all 4 scenarios ok"
fi
