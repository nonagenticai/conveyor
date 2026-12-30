#!/usr/bin/env bash
# The PROMPT-PARTS acceptance files hold together. Offline: no network, no compile.
# @verify=PPCL.1 the manifest declares PMP.1-PMP.8 and its named gaps, and every gate check resolves
# @verify=PPCL.2 the checker accepts only a successful run at the exact commit that names every test
# @verify=PPCL.3 the CI evidence pin is valid for the tree
# @verify=PPCL.4 the baseline and contract harness refuses each missing or wrong row (its fixtures, not the live record)
# Usage: bash scripts/ci/tests/prompt_parts_closure_lane.sh [PPCL.1|PPCL.2|PPCL.3|PPCL.4]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1
only="${1:-}"
fail=0
run() { # <id> <command...>
  local id="$1"; shift
  [ -z "$only" ] || [ "$only" = "$id" ] || return 0
  if "$@"; then echo "ok: $id"; else echo "FAIL: $id"; fail=1; fi
}

manifest() { python3 -I - <<'PY'
import tomllib
doc = tomllib.load(open("acceptance/programme/PROMPT-PARTS.toml", "rb"))
checks = {row["id"] for row in doc["check"]}
assert set(doc["project"]["gate_checks"]) == checks, "gate_checks and [[check]] rows differ"
assert [row["id"] for row in doc["scenario"]] == [f"PMP.{n}" for n in range(1, 9)]
assert any(row.get("check") == "benefit_measurement" for row in doc["check"])
mapped = {row["id"] for row in doc["scope"] if row["kind"] == "requirement"}
assert mapped == {"RQ-05"}, f"requirements mapped to a scenario: {mapped}"
PY
}

checker() { python3 -I - <<'PY'
import importlib.util
spec = importlib.util.spec_from_file_location("s", "scripts/ci/prompt_parts_scenarios.py")
s = importlib.util.module_from_spec(spec)
spec.loader.exec_module(s)
sha = "a" * 40
rust = "\n".join(f"x Z PASS [ 0.1s] ( 1/9) conveyor-actions::integration {t}" for t in s.SCENARIOS["PMP.3"][1])
web = "\n".join(f"x Z  ✓  47{n} e2e/recipes.spec.ts:4{n}:1 › {t} (1.2s)" for n, t in enumerate(s.SCENARIOS["PMP.8"][1]))
def doc(workflow, log, head=sha, conclusion="success"):
    return {"runs": [{"workflow": workflow, "run_id": "1", "head_sha": head, "conclusion": conclusion, "log": log}]}
assert s.judge("PMP.3", sha, doc("ci", rust)) == []
assert s.judge("PMP.8", sha, doc("web", web)) == []
assert s.judge("PMP.3", sha, doc("ci", rust, head="b" * 40)), "another commit was accepted"
assert s.judge("PMP.3", sha, doc("ci", rust, conclusion="failure")), "a failed run was accepted"
assert s.judge("PMP.3", sha, doc("ci", rust.split("\n")[0])), "a missing test was accepted"
assert s.judge("PMP.3", sha, doc("ci", rust.replace("PASS", "FAIL"))), "a failed test was accepted"
assert s.judge("PMP.8", sha, doc("web", web.replace("✓", "✘"))), "a failed web test was accepted"
assert s.judge("PMP.8", sha, doc("ci", web)), "a web scenario was accepted from ci"
assert s.judge("PMP.1", sha, {"runs": []}), "an empty record was accepted"
PY
}

pin() { python3 -I - <<'PY'
import subprocess, sys, tomllib
doc = tomllib.load(open("acceptance/programme/PROMPT-PARTS.toml", "rb"))
row = next(row for row in doc["check"] if row["id"] == "PROMPT-PARTS-ci-evidence-pin")
sys.exit(subprocess.run(["bash", "-c", row["command"]], stdout=subprocess.DEVNULL).returncode)
PY
}

run PPCL.1 manifest
run PPCL.2 checker
run PPCL.3 pin
run PPCL.4 bash scripts/ci/tests/prompt_parts_scope.sh --self-test
exit "$fail"
