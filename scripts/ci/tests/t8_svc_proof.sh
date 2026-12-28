#!/usr/bin/env bash
# T8 — organisational memory: the 12 behavioural @verify scenarios of AS-24 (lessons), AS-41
# (knowledge query) and AS-42 (memory), each bound to the Rust test that proves it.
#
# @verify=svc-24.1 — a lesson needs two independent evidence references
# @verify=svc-24.2 — two independent references and a human review promote a source draft
# @verify=svc-24.3 — the proposing job cannot review its own lesson
# @verify=svc-24.4 — a rejected lesson needs new independent evidence to reopen
# @verify=svc-41.1 — a bound capability returns a hit carrying its pack and layer
# @verify=svc-41.2 — an unbound capability is refused
# @verify=svc-41.3 — an unavailable knowledge service fails closed
# @verify=svc-41.4 — another tenant's pack is not reachable
# @verify=svc-42.1 — a superseded memory keeps history and recall honours the exclusion
# @verify=svc-42.2 — an expired memory is hidden from recall while history keeps it
# @verify=svc-42.3 — a digest rebuild is a dry run until confirmed and a repeat is a no-op
# @verify=svc-42.4 — memory rows are tenant-scoped and a supersede is same-card only
#
# Offline: asserts that each named Rust test is defined in its file and is not #[ignore]d, and
# that the AS service design still declares the scenario. The Rust proofs themselves run in
# preflight.yml / ci-public; this harness never compiles.
#
# Usage: bash scripts/ci/tests/t8_svc_proof.sh [<rust-test-ref>|<scenario-id>]
#   <rust-test-ref> is the filter the T8 manifest's [[scenario]] commands pass
#   (crates/<crate>/tests/<file>.rs::<fn>); an id or no argument runs by scenario id / all.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok $1"; }
bad() { echo "FAIL: $1"; fail=1; }

ROWS=(
  "svc-24.1|crates/actions/tests/lessons.rs|one_evidence_ref_is_refused|a lesson needs two independent evidence references"
  "svc-24.2|crates/actions/tests/lessons.rs|two_independent_refs_and_a_human_review_promote_a_source_draft|two independent references and a human review promote a source draft"
  "svc-24.3|crates/actions/tests/lessons.rs|the_proposing_job_cannot_review_its_own_lesson|the proposing job cannot review its own lesson"
  "svc-24.4|crates/actions/tests/lessons.rs|a_rejected_lesson_needs_new_independent_evidence|a rejected lesson needs new independent evidence to reopen"
  "svc-41.1|crates/actions/tests/knowledge_binding.rs|a_pack_bound_capability_returns_a_hit_carrying_pack_and_layer|a bound capability returns a hit carrying its pack and layer"
  "svc-41.2|crates/actions/tests/knowledge_binding.rs|an_unbound_capability_query_is_refused|an unbound capability is refused"
  "svc-41.3|crates/actions/tests/strata_live_action.rs|an_unreachable_strata_fails_closed_naming_endpoint_or_credential|an unavailable knowledge service fails closed"
  "svc-41.4|crates/store/tests/capability.rs|the_five_capability_tables_isolate_runtime_owner_and_superuser|another tenant's pack is not reachable"
  "svc-42.1|crates/actions/tests/knowledge_read_models.rs|memory_record_lifecycle_keeps_history_and_exclusion_reason|a superseded memory keeps history and recall honours the exclusion"
  "svc-42.2|crates/actions/tests/knowledge_read_models.rs|record_expire_hides_the_record_with_expired_status|an expired memory is hidden from recall while history keeps it"
  "svc-42.3|crates/actions/tests/knowledge_read_models.rs|digest_rebuild_dry_run_then_confirmed_write_and_no_op|a digest rebuild is a dry run until confirmed and a repeat is a no-op"
  "svc-42.4|crates/store/tests/memory.rs||memory rows are tenant-scoped and a supersede is same-card only"
)

AS_DOCS=(
  docs/plans/architecture/services/AS-24-lessons.md
  docs/plans/architecture/services/AS-41-knowledge-query.md
  docs/plans/architecture/services/AS-42-memory.md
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
    bad "$id — no AS-24/AS-41/AS-42 design carries @verify=$id"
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
  echo "t8_svc_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "t8_svc_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "t8_svc_proof: $only ok"
else
  echo "t8_svc_proof: all 12 scenarios ok"
fi
