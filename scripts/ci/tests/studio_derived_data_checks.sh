#!/usr/bin/env bash
# conveyor#3344 — the derived-data currency harness for the studio checks.
#
# One scenario per `@verify` id:
#   STUD.1 build-coverage.py --check parses coverage.js and names the real committed status
#   STUD.2 the issue-registry workflow reacts to edited issue events
#   STUD.3 DATA-DIA.1 fails on a stale pre-rendered SVG against its .mmd source
#
# Usage: bash scripts/ci/tests/studio_derived_data_checks.sh [STUD.1|STUD.2|STUD.3]
# Every fixture runs in a temp copy; the repository is never mutated. Offline only.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

only="${1:-}"
case "$only" in
  ""|STUD.1|STUD.2|STUD.3) ;;
  *) echo "studio_derived_data_checks: unknown scenario $only" >&2; exit 2 ;;
esac
runs() { [ -z "$only" ] || [ "$only" = "$1" ]; }

pass=0
fail=0
ok() { pass=$((pass + 1)); printf 'ok: %s %s\n' "$1" "$2"; }
bad() { fail=$((fail + 1)); printf 'FAIL: %s %s\n' "$1" "$2"; }

tmp="$(mktemp -d "${TMPDIR:-/tmp}/studio-derived.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

# ── @verify=STUD.1 — coverage.js staleness names the real committed record ────────────────
coverage_fixture_root() { # <dest> — symlinked tree with a private docs/design/data
  local dest="$1" entry name
  mkdir -p "$dest/docs/design/data"
  for name in seed migrations crates apps scripts; do
    [ -e "$ROOT/$name" ] || continue
    ln -s "$ROOT/$name" "$dest/$name"
  done
  for entry in "$ROOT"/docs/*; do
    name="$(basename "$entry")"
    [ "$name" = "design" ] && continue
    ln -s "$entry" "$dest/docs/$name"
  done
  for entry in "$ROOT"/docs/design/*; do
    name="$(basename "$entry")"
    [ "$name" = "data" ] && continue
    ln -s "$entry" "$dest/docs/design/$name"
  done
  for name in issues.json actions.json programme.json coverage.json coverage.js; do
    [ -f "$ROOT/docs/design/data/$name" ] || continue
    cp "$ROOT/docs/design/data/$name" "$dest/docs/design/data/$name"
  done
}

check_stud1() {
  local fixture="$tmp/coverage-root" out rc key old measured
  coverage_fixture_root "$fixture"
  # Recompute from the fixture's own inputs so the test does not depend on whether the
  # committed coverage happens to be current in this checkout.
  if ! out="$(python3 "$ROOT/scripts/build-coverage.py" --root "$fixture" 2>&1)"; then
    printf '%s\n' "$out"
    return 1
  fi
  key="$(python3 -I - "$fixture/docs/design/data/coverage.js" <<'PY'
import json
import pathlib
import sys

path = pathlib.Path(sys.argv[1])
prefix = "window.CONVEYOR_COVERAGE = "
raw = path.read_text(encoding="utf-8").strip()
assert raw.startswith(prefix), "coverage.js lacks the window.CONVEYOR_COVERAGE wrapper"
document = json.loads(raw[len(prefix):].rstrip().rstrip(";"))
row = document["projects"][0]
measured = row["status"]
old = "planned" if measured != "planned" else "unproven"
row["status"] = old
path.write_text(
    prefix + json.dumps(document, sort_keys=True, separators=(",", ":")) + ";\n",
    encoding="utf-8",
)
print(row["key"])
PY
)"
  old="$(python3 -I - "$fixture/docs/design/data/coverage.js" <<'PY'
import json
import pathlib
import sys
raw = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8").strip()
document = json.loads(raw[len("window.CONVEYOR_COVERAGE = "):].rstrip().rstrip(";"))
print(document["projects"][0]["status"])
PY
)"
  measured="$(python3 -I - "$fixture/docs/design/data/coverage.json" <<'PY'
import json
import pathlib
import sys
print(json.loads(pathlib.Path(sys.argv[1]).read_text())["projects"][0]["status"])
PY
)"
  out="$(python3 "$ROOT/scripts/build-coverage.py" --root "$fixture" --check 2>&1)"
  rc=$?
  if [ "$rc" -ne 1 ]; then
    printf 'expected exit 1, got %s\n%s\n' "$rc" "$out"
    return 1
  fi
  if ! grep -qF 'coverage.js is STALE' <<<"$out"; then
    printf 'missing stale-coverage.js line:\n%s\n' "$out"
    return 1
  fi
  if grep -qF 'committed=None' <<<"$out"; then
    printf 'stale diff still reports committed=None:\n%s\n' "$out"
    return 1
  fi
  if ! grep -qF "$key: committed=$old measured=$measured" <<<"$out"; then
    printf 'stale diff lacks %s: committed=%s measured=%s:\n%s\n' "$key" "$old" "$measured" "$out"
    return 1
  fi
  if ! grep -qF 'regenerate with `python3 scripts/build-coverage.py`' <<<"$out"; then
    printf 'stale diff lacks generator guidance:\n%s\n' "$out"
    return 1
  fi
  printf 'stale diff reported %s: committed=%s measured=%s and exit 1\n' "$key" "$old" "$measured"
}

if runs STUD.1; then
  if note="$(check_stud1 2>&1)"; then
    ok STUD.1 "$note"
  else
    printf '%s\n' "$note"
    bad STUD.1 "coverage.js staleness did not report the real committed record"
  fi
fi

# ── @verify=STUD.2 — issue-registry triggers on edited issue events ───────────────────────
workflow_has_edited() { # <workflow file>
  python3 -I - "$1" <<'PY'
import pathlib
import re
import sys

text = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
match = re.search(r"(?m)^  issues:\s*\n((?:^    .*\n?)+)", text)
if not match:
    print("workflow has no issues trigger block")
    sys.exit(1)
block = match.group(1)
types_match = re.search(r"(?m)^\s+types:\s*\[([^\]]+)\]", block)
if not types_match:
    print("issues trigger has no types list")
    sys.exit(1)
types = [item.strip() for item in types_match.group(1).split(",") if item.strip()]
required = ["opened", "edited", "closed", "reopened"]
missing = [item for item in required if item not in types]
if missing:
    print(f"issues.types lacks: {', '.join(missing)} (got: {', '.join(types)})")
    sys.exit(1)
PY
}

check_stud2() {
  local copy="$tmp/issue-registry.yml"
  cp "$ROOT/.github/workflows/issue-registry.yml" "$copy"
  if ! workflow_has_edited "$copy"; then
    return 1
  fi
  # Negative control: a copy without `edited` must be refused by the same predicate.
  sed 's/\(types: \[[^]]*\)edited, /\1/' "$copy" > "$tmp/issue-registry-no-edited.yml"
  if workflow_has_edited "$tmp/issue-registry-no-edited.yml" >/dev/null 2>&1; then
    echo "control failed: the predicate accepted a workflow without edited"
    return 1
  fi
  echo "issues.types lists edited alongside opened, closed, reopened (label churn dropped, #3332)"
}

if runs STUD.2; then
  if note="$(check_stud2 2>&1)"; then
    ok STUD.2 "$note"
  else
    printf '%s\n' "$note"
    bad STUD.2 "issue-registry workflow does not trigger on edited issue events"
  fi
fi

# ── @verify=STUD.3 — DATA-DIA.1 fails on a stale SVG render ───────────────────────────────
check_stud3() {
  local fixture="$tmp/diagram-root" out rc key
  mkdir -p "$fixture/docs/design/architecture/diagrams" "$fixture/scripts/ci/tests"
  cp "$ROOT/docs/design/architecture.js" "$fixture/docs/design/architecture.js"
  cp "$ROOT/scripts/ci/tests/data_architecture_review.sh" \
    "$fixture/scripts/ci/tests/data_architecture_review.sh"
  cp "$ROOT/scripts/check-architecture-diagram-renders.py" \
    "$fixture/scripts/check-architecture-diagram-renders.py"
  for key in data-full-scope data-lineage-chain data-master-metadata data-maturity-roadmap; do
    for suffix in .mmd .light.svg .dark.svg .light.svg.sha256 .dark.svg.sha256 .source.sha256; do
      cp "$ROOT/docs/design/architecture/diagrams/$key$suffix" \
        "$fixture/docs/design/architecture/diagrams/$key$suffix"
    done
  done
  git init -q "$fixture"
  # Positive control: the copied current fixture passes DATA-DIA.1.
  out="$(cd "$fixture" && bash scripts/ci/tests/data_architecture_review.sh DATA-DIA.1 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ] || ! grep -qF 'ok: DATA-DIA.1' <<<"$out"; then
    printf 'current fixture did not pass DATA-DIA.1 (exit %s):\n%s\n' "$rc" "$out"
    return 1
  fi
  # Stale fixture: edit a .mmd source without re-rendering its SVG pair.
  key="data-lineage-chain"
  printf '\n%%%% stale fixture: source edited without a re-render\n' \
    >> "$fixture/docs/design/architecture/diagrams/$key.mmd"
  out="$(cd "$fixture" && bash scripts/ci/tests/data_architecture_review.sh DATA-DIA.1 2>&1)"
  rc=$?
  if [ "$rc" -eq 0 ]; then
    printf 'DATA-DIA.1 accepted a stale SVG render:\n%s\n' "$out"
    return 1
  fi
  if ! grep -qF "FAIL: DATA-DIA.1" <<<"$out"; then
    printf 'DATA-DIA.1 did not emit a failure verdict:\n%s\n' "$out"
    return 1
  fi
  if ! grep -qF "$key" <<<"$out" || ! grep -qi 'stale render' <<<"$out"; then
    printf 'DATA-DIA.1 did not name the stale render (%s):\n%s\n' "$key" "$out"
    return 1
  fi
  echo "DATA-DIA.1 failed naming the stale render for $key"
}

if runs STUD.3; then
  if note="$(check_stud3 2>&1)"; then
    ok STUD.3 "$note"
  else
    printf '%s\n' "$note"
    bad STUD.3 "DATA-DIA.1 did not refuse a stale SVG render"
  fi
fi

echo "studio-derived-data-checks: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
