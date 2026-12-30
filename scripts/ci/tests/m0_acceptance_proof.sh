#!/usr/bin/env bash
# conveyor — M0's acceptance proof harness (close plan B2 / manifest backfill).
#
# One scenario per M0 acceptance row in acceptance/programme/M0.toml. Each row binds to the
# committed offline proof that exercises the project's declared behaviour: a committed check
# that runs and must exit 0 with its success marker, a committed audit unittest run by its
# test class, or a named Rust test asserted defined and not #[ignore]d. M0.G9 is not a manifest
# scenario: it binds the manifest's own G9 row to the real checker. The Rust proof itself
# runs in preflight.yml / ci-public; this harness never compiles, never touches the network or
# a database.
#
# @verify=M0.1 the merqi M0 registration definition set holds across its ten scenarios (pack, doctrine, produce evidence, seed row, tranches, frozen seed counts, output standard, output set, index, design-pack build)
# @verify=M0.2 every M0 output names its real gate, commit, owner and existing page
# @verify=M0.3 the frozen programme seed matches the live rows and a unit never rewrites it
# @verify=M0.G9 the M0 manifest gates on its own benefit measurement, a recorded transition with a changed value passes it, and a missing, unevidenced or undeclared equal value does not
#
# Usage: bash scripts/ci/tests/m0_acceptance_proof.sh [<scenario-id>]
#   an id runs that one scenario; no argument runs all of them.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1 ${2:-}"; }
bad() { echo "FAIL: $1 ${2:-}"; fail=1; }

# id|kind|spec|description
#   cmd  spec = <success-marker>::<command>   (runs the committed offline check)
#   py   spec = <file>::<Class[.method]>       (runs the committed audit unittest)
#   rust spec = <file>::<fn>                   (asserts the test is defined, not #[ignore]d)
#   g9   spec = <check-id>                     (runs verify-project.py's check on fixtures)
ROWS=(
  "M0.1|cmd|10 passed, 0 failed::bash scripts/ci/tests/merqi_m0_registration.sh|the merqi M0 registration definition set holds across its ten scenarios (pack, doctrine, produce evidence, seed row, tranches, frozen seed counts, output standard, output set, index, design-pack build)"
  "M0.2|py|scripts/ci/tests/test_audit_m0.py::OutputProvenanceTests|every M0 output names its real gate, commit, owner and existing page"
  "M0.3|rust|crates/store/tests/seed_programme.rs::the_frozen_seed_matches_the_live_rows_and_a_unit_never_rewrites_it|the frozen programme seed matches the live rows and a unit never rewrites it"
  "M0.G9|g9|M0-benefit-measurement|the M0 manifest gates on its own benefit measurement, a recorded transition with a changed value passes it, and a missing, unevidenced or undeclared equal value does not"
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

run_cmd() { # <id> <spec> <desc>
  local id="$1" spec="$2" desc="$3"
  local marker="${spec%%::*}" command="${spec#*::}"
  local out rc
  out="$(bash -c "$command" 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "$id" "$command exited $rc: $(printf '%s' "$out" | tail -1)"
    return
  fi
  if ! printf '%s\n' "$out" | grep -Fq "$marker"; then
    bad "$id" "$command printed no '$marker'"
    return
  fi
  ok "$id" "$desc — $command passed"
}

run_py() { # <id> <spec> <desc>
  local id="$1" spec="$2" desc="$3"
  local file="${spec%%::*}" ref="${spec#*::}"
  if [ ! -f "$file" ]; then
    bad "$id" "missing $file"
    return
  fi
  if ! grep -Fq "@verify=$id" "$file"; then
    bad "$id" "$file carries no @verify=$id"
    return
  fi
  local out rc
  out="$(python3 -I "$file" "$ref" 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "$id" "$file $ref exited $rc: $(printf '%s' "$out" | tail -1)"
    return
  fi
  ok "$id" "$desc — $file::$ref passed"
}

run_rust() { # <id> <spec> <desc>
  local id="$1" spec="$2" desc="$3"
  local file="${spec%%::*}" fn="${spec#*::}"
  if [ ! -f "$file" ]; then
    bad "$id" "missing $file"
    return
  fi
  if ! grep -Eq "(async )?fn ${fn}\(" "$file"; then
    bad "$id" "$file does not define $fn"
    return
  fi
  if ! not_ignored "$file" "$fn"; then
    bad "$id" "$file::$fn is #[ignore]d (an ignored test proves nothing)"
    return
  fi
  ok "$id" "$desc — $file::$fn is defined and un-ignored"
}

run_g9() { # <id> <check-id> <desc>
  local id="$1" check_id="$2" desc="$3" out rc
  out="$(python3 -I - "$check_id" 2>&1 <<'PY'
import importlib.util, sys, tomllib
from pathlib import Path
from types import SimpleNamespace

check_id = sys.argv[1]
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("verify_project", Path("scripts/verify-project.py").resolve())
vp = importlib.util.module_from_spec(spec)
sys.modules["verify_project"] = vp
spec.loader.exec_module(vp)

manifest = tomllib.loads(Path("acceptance/programme/M0.toml").read_text(encoding="utf-8"))
rows = [row for row in manifest["check"] if row.get("check") == "benefit_measurement"]
if [row.get("id") for row in rows] != [check_id] or rows[0].get("severity") not in ("P0", "P1"):
    # verify-project.py fails the project on P0 and P1 alike; P2 is only a warning.
    raise SystemExit(f"the manifest needs exactly one P0/P1 benefit_measurement row {check_id}: {rows}")
if check_id not in manifest["project"]["gate_checks"]:
    raise SystemExit(f"gate_checks does not name {check_id}")

check = vp.CHECKS[rows[0]["check"]]
baseline = {"value": 0, "unit": "u", "measured_at": "2026-12-29", "method": "m", "evidence": {"r": 1}}
profile = {"id": "b", "project_id": "m0", "baseline": baseline}
moved = {"benefit_id": "b", "baseline_measured_at": "2026-12-29", "enacted_at": "2026-12-30",
         "post_measured_at": "2026-12-31", "post_value": 3, "evidence": {"r": 2}}
cases = (
    ("no profile", [], [], False),
    ("a profile bound to another project", [dict(profile, project_id="other")], [moved], False),
    ("a baseline with no transition", [profile], [], False),
    ("a post value equal to the baseline with no maintained-benefit declaration", [profile], [dict(moved, post_value=0)], False),
    ("a transition with no evidence", [profile], [dict(moved, evidence={})], False),
    ("a recorded transition with a changed value", [profile], [moved], True),
)
for name, profiles, transitions, expected in cases:
    snapshot = SimpleNamespace(project=lambda key: {"id": "m0"},
                               msp={"benefit_profiles": profiles, "benefit_transitions": transitions})
    got, detail = check(snapshot, "M0", {})
    if got is not expected:
        raise SystemExit(f"{name}: expected {expected}, got {got} ({detail})")
PY
)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "$id" "$check_id: $(printf '%s' "$out" | tail -1)"
    return
  fi
  ok "$id" "$desc — $check_id"
}

matched=0
for row in "${ROWS[@]}"; do
  IFS='|' read -r id kind spec desc <<<"$row"
  if [ -z "$only" ] || [ "$only" = "$id" ]; then
    matched=1
    case "$kind" in
      cmd) run_cmd "$id" "$spec" "$desc" ;;
      py) run_py "$id" "$spec" "$desc" ;;
      rust) run_rust "$id" "$spec" "$desc" ;;
      g9) run_g9 "$id" "$spec" "$desc" ;;
      *) bad "$id" "unknown row kind $kind" ;;
    esac
  fi
done

if [ -n "$only" ] && [ "$matched" -eq 0 ]; then
  echo "m0_acceptance_proof: unknown scenario: $only" >&2
  exit 2
fi
if [ "$fail" -ne 0 ]; then
  echo "m0_acceptance_proof: FAILED" >&2
  exit 1
fi
if [ -n "$only" ]; then
  echo "m0_acceptance_proof: $only ok"
else
  echo "m0_acceptance_proof: all ${#ROWS[@]} scenarios ok"
fi
