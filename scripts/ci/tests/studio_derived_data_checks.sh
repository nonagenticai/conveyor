#!/usr/bin/env bash
# conveyor#3344 — STUD.1–STUD.3: derived-data currency checks tell the truth.
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/studio_derived_data_checks.sh STUD.1
#   bash scripts/ci/tests/studio_derived_data_checks.sh STUD.2
#   bash scripts/ci/tests/studio_derived_data_checks.sh STUD.3
#
# Reads committed files and runs offline checks only: no network, no clock, no database, no
# cargo compile.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=STUD.1 `scripts/build-coverage.py --check` parses the committed `coverage.js` wrapper
#                 (`window.CONVEYOR_COVERAGE = ...;`) into the real committed document
#                 (`parse_committed_document`) and the stale-project diff names the real
#                 committed status and module (`stale_project_lines`), not `committed=None`;
#                 the `--check` path calls both helpers. Fixtures prove the stale line names
#                 the committed status and `committed=None` never appears.
# @verify=STUD.2 `.github/workflows/issue-registry.yml` lists the state changes opened, closed
#                 and reopened in `on.issues.types` and no label-churn types (#3332); removing
#                 `reopened` from a fixture is observed by the same parser.
# @verify=STUD.3 each of the four data architecture diagrams has a recorded `.source.sha256`
#                 digest matching its `.mmd`, and `scripts/check-architecture-diagram-renders.py`
#                 fails naming the stale key when a `.mmd` changes without a re-render;
#                 `DATA-DIA.1` runs that check and the `.mmd` sources stay equal to the embedded
#                 `architecture.js` sources. A fixture with a mutated `.mmd` is refused naming
#                 the stale render.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import importlib.util
import json
import pathlib
import shutil
import subprocess
import sys
import tempfile

tag = sys.argv[1]
ROOT = pathlib.Path.cwd()
ERRORS = []


def error(message):
    ERRORS.append(f"{tag} {message}")


if tag == "STUD.1":
    script = ROOT / "scripts" / "build-coverage.py"
    spec = importlib.util.spec_from_file_location("build_coverage", script)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    measured = {
        "projects": [
            {"key": "P0", "status": "built", "module": "stable"},
            {"key": "S04", "status": "partial", "module": "active"},
        ]
    }
    wrapper = "window.CONVEYOR_COVERAGE = " + json.dumps(measured, sort_keys=True) + ";\n"
    parsed = module.parse_committed_document(wrapper, ".js")
    if parsed != measured:
        error(f"parse_committed_document did not parse the coverage.js wrapper: {parsed}")
    json_parsed = module.parse_committed_document(json.dumps(measured), ".json")
    if json_parsed != measured:
        error("parse_committed_document broke the .json parse")
    stale = {"projects": [{"key": "P0", "status": "planned", "module": "old"}]}
    lines = module.stale_project_lines(measured, stale)
    if not lines:
        error("stale_project_lines reported no stale project")
    else:
        line = lines[0]
        if "committed=planned" not in line or "committed_module=old" not in line:
            error(f"stale line does not name the real committed record: {line}")
        if "committed=None" in line:
            error(f"stale line still reports committed=None: {line}")
        if "measured=built" not in line or "measured_module=stable" not in line:
            error(f"stale line does not name the measured record: {line}")
    source = script.read_text(encoding="utf-8")
    for needle in (
        "def parse_committed_document(",
        "def stale_project_lines(",
        "committed = parse_committed_document(actual, path.suffix)",
        "for line in stale_project_lines(document, committed):",
    ):
        if needle not in source:
            error(f"build-coverage.py lacks {needle!r}")
    if "committed = {}" in source:
        error("build-coverage.py still keeps the bogus `committed = {}` fallback for coverage.js")

elif tag == "STUD.2":
    workflow = (ROOT / ".github/workflows/issue-registry.yml").read_text(encoding="utf-8")

    def issue_types(text):
        lines = text.splitlines()
        for i, line in enumerate(lines):
            if line.strip() == "issues:":
                for follow in lines[i + 1 : i + 8]:
                    stripped = follow.strip()
                    if stripped.startswith("types:"):
                        raw = stripped[len("types:") :].strip()
                        if raw.startswith("[") and raw.endswith("]"):
                            return [item.strip() for item in raw[1:-1].split(",") if item.strip()]
                        return []
                return []
        return []

    types = issue_types(workflow)
    for expected in ("opened", "closed", "reopened"):
        if expected not in types:
            error(f"issue-registry.yml issues.types lacks {expected!r}: {types}")
    for dropped in ("edited", "labeled", "unlabeled"):
        if dropped in types:
            error(f"issue-registry.yml issues.types still carries label-churn type {dropped!r} (#3332): {types}")
    if "reopened" not in types:
        error(f"issue-registry.yml issues.types lacks reopened: {types}")
    if issue_types(workflow.replace(", reopened", "")) == types:
        error("negative fixture: removing reopened was not observed by the parser")
    if "reopened" in issue_types(workflow.replace("types: [opened, closed, reopened]", "types: [opened, closed]")):
        error("negative fixture: reopened still appears after removal")

elif tag == "STUD.3":
    helper = ROOT / "scripts/check-architecture-diagram-renders.py"
    diagrams = ROOT / "docs/design/architecture/diagrams"
    keys = ["data-full-scope", "data-lineage-chain", "data-master-metadata", "data-maturity-roadmap"]
    for key in keys:
        mmd = diagrams / f"{key}.mmd"
        digest = diagrams / f"{key}.source.sha256"
        if not mmd.is_file() or not digest.is_file():
            error(f"missing source/digest for {key}")
    code = subprocess.run([sys.executable, "-I", str(helper), "--root", str(ROOT)],
                          capture_output=True, text=True)
    if code.returncode != 0:
        error("current diagrams fail the render check: " + (code.stdout + code.stderr).strip())
    with tempfile.TemporaryDirectory() as raw:
        tmp = pathlib.Path(raw)
        target = tmp / "docs/design/architecture/diagrams"
        target.mkdir(parents=True)
        for key in keys:
            for suffix in (".mmd", ".source.sha256", ".light.svg", ".dark.svg"):
                source = diagrams / f"{key}{suffix}"
                if source.is_file():
                    shutil.copyfile(source, target / f"{key}{suffix}")
        ok = subprocess.run([sys.executable, "-I", str(helper), "--root", str(tmp)],
                            capture_output=True, text=True)
        if ok.returncode != 0:
            error("positive fixture failed the render check: " + (ok.stdout + ok.stderr).strip())
        stale_key = "data-master-metadata"
        with (target / f"{stale_key}.mmd").open("a", encoding="utf-8") as handle:
            handle.write("\n%% stale fixture edit\n")
        bad = subprocess.run([sys.executable, "-I", str(helper), "--root", str(tmp)],
                             capture_output=True, text=True)
        if bad.returncode == 0:
            error("negative fixture: a stale .mmd passed the render check")
        out = bad.stdout + bad.stderr
        if stale_key not in out or "stale render" not in out:
            error(f"stale refusal does not name {stale_key} and the stale render: {out.strip()}")
    review = (ROOT / "scripts/ci/tests/data_architecture_review.sh").read_text(encoding="utf-8")
    if "check-architecture-diagram-renders.py" not in review:
        error("DATA-DIA.1 does not run scripts/check-architecture-diagram-renders.py")
    builder = (ROOT / "docs/design/scripts/build-architecture-diagrams.sh").read_text(encoding="utf-8")
    if ".source.sha256" not in builder:
        error("build-architecture-diagrams.sh does not record the source digest sidecar")

else:
    print(f"FAIL: {tag} unknown scenario")
    sys.exit(2)

if ERRORS:
    for message in ERRORS:
        print(f"FAIL: {message}")
    sys.exit(1)
print(f"ok: {tag} derived-data currency check passed")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  STUD.1 | STUD.2 | STUD.3) run_check "$scenario" ;;
  *)
    echo "usage: bash scripts/ci/tests/studio_derived_data_checks.sh STUD.1|STUD.2|STUD.3" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "studio_derived_data_checks: FAIL" >&2
  exit 1
fi
