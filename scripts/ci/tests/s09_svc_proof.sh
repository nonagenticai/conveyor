#!/usr/bin/env bash
# S09 (#4332) — Documents (AS-36): the 4 behavioural @verify scenarios of AS-36, each bound to
# the Rust integration module that proves it.
#
# @verify=svc-36.1 — a publish records the approval that decided it
# @verify=svc-36.2 — a document with no content cannot publish
# @verify=svc-36.3 — a generated draft cannot attach to a card through compose
# @verify=svc-36.4 — an HTML document round-trips and a binary body is refused
#
# Offline: asserts that each named Rust test is defined in its file and is not #[ignore]d (or,
# where no single test fn carries the whole scenario, that the file defines at least one
# un-ignored #[test]/#[tokio::test] fn), and that AS-36 still declares the scenario. The Rust
# proofs themselves run in preflight.yml / ci-public; this harness never compiles.
#
# Usage: bash scripts/ci/tests/s09_svc_proof.sh [<rust-test-ref>|<scenario-id>]
#   <rust-test-ref> is the filter the S09 manifest's [[scenario]] commands pass
#   (crates/actions/tests/<file>.rs::<fn>); an id or no argument runs by scenario id / all.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok $1"; }
bad() { echo "FAIL: $1"; fail=1; }

AS_DOC="docs/plans/architecture/services/AS-36-documents.md"

ROWS=(
  "svc-36.1|crates/actions/tests/document_gate.rs||a publish records the approval that decided it"
  "svc-36.2|crates/actions/tests/documents_bodyless_publish.rs|a_document_with_no_content_is_refused|a document with no content cannot publish"
  "svc-36.3|crates/actions/tests/documents_compose_gate.rs||a generated draft cannot attach to a card through compose"
  "svc-36.4|crates/actions/tests/documents_html.rs|text_html_round_trips_and_a_binary_body_is_refused|an HTML document round-trips and a binary body is refused"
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

file_has_live_test() { # <file>: exit 0 when the file defines at least one non-ignored Rust test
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
attr = re.compile(r"#\[\s*(?:tokio::)?test\b[^\]]*\]")
fn = re.compile(r"\b(?:async\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)\s*\(")
live = []
for match in attr.finditer(source):
    tail = source[match.end():]
    found = fn.search(tail)
    if not found:
        continue
    if attr.search(tail[: found.start()]):
        continue
    name = found.group(1)
    if not module.rust_test_ignored(source, name):
        live.append(name)
if not live:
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
    if ! file_has_live_test "$file"; then
      bad "$id — $file defines no un-ignored #[test]/#[tokio::test] fn"
      return
    fi
  fi
  if ! grep -Fq "@verify=$id" "$AS_DOC"; then
    bad "$id — $AS_DOC carries no @verify=$id"
    return
  fi
  if [ -n "$fn" ]; then
    ok "$id $desc — $file::$fn is defined and un-ignored"
  else
    ok "$id $desc — $file defines un-ignored tests"
  fi
  echo "ok: $id"
}

matched=0
for row in "${ROWS[@]}"; do
  IFS='|' read -r id file fn desc <<<"$row"
  ref="$file"
  [ -n "$fn" ] && ref="$file::$fn"
  if [ -z "$only" ] || [ "$only" = "$id" ] || [ "$only" = "$ref" ]; then
    matched=1
    run_scenario "$id" "$file" "$fn" "$desc"
  fi
done

if [ -n "$only" ] && [ "$matched" -eq 0 ]; then
  echo "s09_svc_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "s09_svc_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "s09_svc_proof: $only ok"
else
  echo "s09_svc_proof: all 4 scenarios ok"
fi
