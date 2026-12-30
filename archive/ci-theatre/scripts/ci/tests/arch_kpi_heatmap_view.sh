#!/usr/bin/env bash
# conveyor#3121 — author the architecture KPI set, capability heat-map criteria and
# Goal/Objective/Service view (P-BA-05; owner decisions 2026-12-19; Table B #8/#9).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_kpi_heatmap_view.sh KPI.1
#   bash scripts/ci/tests/arch_kpi_heatmap_view.sh KPI.2
#   bash scripts/ci/tests/arch_kpi_heatmap_view.sh KPI.3
# Reads committed package content, the two model files and the profile source only: no network,
# no clock, no database, no cargo compile.
#
# @verify=KPI.1 the architecture KPI/measure set is authored under C-07/C-19/C-20 with indicator,
#                 frequency, method and target, and no target is invented
# @verify=KPI.2 capability heat-map criteria (cost, importance, maturity) are authored and the
#                 required data is named
# @verify=KPI.3 the Goal/Objective/Service view is authored linking goals to the services that
#                 serve them
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import re
import subprocess
import sys
import tempfile
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
PKG_REL = "docs/conveyor-strategy-architecture-2026-12-19"
DOC_REL = f"{PKG_REL}/05-model/KPI-HEATMAP-VIEW.md"
CHECKER = f"{PKG_REL}/05-model/check_kpi_heatmap_view.py"
PACKAGE_CHECK = f"{PKG_REL}/check_package.py"
MODEL_CHECK = f"{PKG_REL}/05-model/check_model.py"
BIZ_MODEL_CHECK = f"{PKG_REL}/05-model/check_business_model.py"
TRACE_REL = f"{PKG_REL}/TRACEABILITY.md"
README_REL = f"{PKG_REL}/05-model/README.md"
GLOSSARY_REL = f"{PKG_REL}/GLOSSARY.md"
CHANGELOG_REL = f"{PKG_REL}/CHANGELOG.md"
VIEWPOINTS_REL = f"{PKG_REL}/05-model/VIEWPOINTS.md"
ERRORS = []


def error(message):
    ERRORS.append(message)


def read(path):
    try:
        return (ROOT / path).read_text(encoding="utf-8")
    except OSError as exc:
        error(f"{path} is unreadable: {exc}")
        return ""


def run(args):
    completed = subprocess.run(args, cwd=str(ROOT), capture_output=True, text=True)
    return completed.returncode, (completed.stdout or "") + (completed.stderr or "")


def must_contain(text, needle, where):
    if needle not in text and needle not in " ".join(text.split()):
        error(f"{where} does not carry {needle!r}")


def run_checker(path=None):
    args = [sys.executable, "-I", CHECKER]
    if path:
        args.append(path)
    code, out = run(args)
    return code, out


def negative_fixture(old, new, label):
    """Tamper a temp copy of the authored page; the checker must refuse it."""
    text = read(DOC_REL)
    if old not in text:
        error(f"cannot build the negative fixture {label}: anchor text absent")
        return
    with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8") as handle:
        handle.write(text.replace(old, new, 1))
        probe = handle.name
    try:
        code, out = run_checker(probe)
        if code == 0:
            error(f"checker accepted the negative fixture {label} (expected refusal)")
    finally:
        Path(probe).unlink(missing_ok=True)


doc = read(DOC_REL)
trace = read(TRACE_REL)
readme = read(README_REL)
glossary = read(GLOSSARY_REL)
changelog = read(CHANGELOG_REL)
viewpoints = read(VIEWPOINTS_REL)

# The shared declarations must exist in every valid scenario.
for needle in ("KPI.1", "KPI.2", "KPI.3"):
    must_contain(changelog, needle, "CHANGELOG.md")
must_contain(changelog, "Architecture buildout slice #3121", "CHANGELOG.md")
must_contain(readme, "KPI-HEATMAP-VIEW.md", "05-model/README.md")
must_contain(readme, "check_kpi_heatmap_view.py", "05-model/README.md")
must_contain(viewpoints, "## (h) Goal/Objective/Service view", "VIEWPOINTS.md")
must_contain(trace, "## (j) Architecture KPI set", "TRACEABILITY.md")
must_contain(glossary, "architecture KPI set", "GLOSSARY.md")
must_contain(glossary, "Goal/Objective/Service view", "GLOSSARY.md")

if tag == "KPI.1":
    code, out = run_checker()
    if code != 0:
        error(f"check_kpi_heatmap_view.py exited {code}: {out.strip().splitlines()[:3]}")
    code, out = run([sys.executable, "-I", PACKAGE_CHECK])
    if code != 0:
        error(f"check_package.py exited {code}: {out.strip().splitlines()[:3]}")
    code, out = run([sys.executable, "-I", MODEL_CHECK])
    if code != 0:
        error(f"check_model.py exited {code}: {out.strip().splitlines()[:3]}")
    code, out = run([sys.executable, "-I", BIZ_MODEL_CHECK])
    if code != 0:
        error(f"check_business_model.py exited {code}: {out.strip().splitlines()[:3]}")
    for needle in (
        "Business and IT configurations that support current and future strategies.",
        "For each KPI: indicator, measurement frequency, measurement method and target.",
        "no target is invented",
        "C-07", "C-19", "C-20",
        "Table B #8",
        "P-BA-05",
        "KPI-GAP-01", "KPI-GAP-02",
        "Benefit-profile measurements",
        "Compliance-review coverage",
        "100 of 151",
        "Refusal counts",
        "Metering/billing rows",
    ):
        must_contain(doc, needle, "KPI-HEATMAP-VIEW.md")
    for phrase in (
        "Planning: schedule architecture work and runway",
        "Governance: apply principles and waiver controls",
        "Management: identify IT opportunities using ROI",
        "Communication and support across ADM and RCDA",
        "Documentation and reuse of patterns and blocks",
        "Stakeholder participation in the process",
        "Process adoption and continuous improvement",
        "Architect skills aligned with business needs",
        "Application compliance with standards",
        "Application total cost of ownership",
        "Application strategic fit",
        "Application value contribution",
        "Degree of standardization",
        "Functional redundancy",
        "Total number of applications",
    ):
        must_contain(doc, phrase, "KPI-HEATMAP-VIEW.md")
    negative_fixture(
        "| GAP — no target stated in any source |",
        "| TARGET 100% INVENTED |",
        "KPI.1 invented KPI target",
    )

elif tag == "KPI.2":
    code, out = run_checker()
    if code != 0:
        error(f"check_kpi_heatmap_view.py exited {code}: {out.strip().splitlines()[:3]}")
    for needle in (
        "articles §4", "articles §5", "Table B #9", "P-BA-05",
        "total IT cost per capability",
        "operational cost of existing systems (run)",
        "investment in new IT (change)",
        "how much the customer uses those systems",
        "five strategic, long-term goals",
        "program portfolio board in IT investment planning",
        "Cost", "Strategic importance", "Maturity",
        "Efficiency", "Priority", "Complexity", "Adaptability",
        "as-is maturity", "required (to-be) level",
        "people, processes, technology, and information",
        "changes in demand, regulation, or customer needs",
        "five-step",
        "KPI-GAP-03", "KPI-GAP-04", "KPI-GAP-05", "KPI-GAP-06",
    ):
        must_contain(doc, needle, "KPI-HEATMAP-VIEW.md")
    negative_fixture(
        "| GAP — no IT run cost per capability in any source (`KPI-GAP-03`) |",
        "| PRESENT — measured 2026-12-21 |",
        "KPI.2 invented cost data",
    )

elif tag == "KPI.3":
    code, out = run_checker()
    if code != 0:
        error(f"check_kpi_heatmap_view.py exited {code}: {out.strip().splitlines()[:3]}")
    code, out = run([sys.executable, "-I", MODEL_CHECK])
    if code != 0:
        error(f"check_model.py exited {code}: {out.strip().splitlines()[:3]}")
    code, out = run([sys.executable, "-I", BIZ_MODEL_CHECK])
    if code != 0:
        error(f"check_business_model.py exited {code}: {out.strip().splitlines()[:3]}")
    for needle in (
        "Goal/Objective/Service view",
        "GO-01", "GO-12",
        "BS-01", "BS-22", "BS-24",
        "BS-11",
        "41 goal↔service links",
        "service metric per goal",
        "not yet authored",
        "none is invented",
        "business_service -[realization]-> capability",
        "P-BA-05",
        "KPI-GAP-07", "KPI-GAP-08",
    ):
        must_contain(doc, needle, "KPI-HEATMAP-VIEW.md")
    negative_fixture(
        "| `GO-02` | GO-02 One model, one store; jobs not code paths (B5, B6) | `BS-22` | `C-22` | GAP — service metric per goal not yet authored |",
        "| `GO-02` | GO-02 One model, one store; jobs not code paths (B5, B6) | `BS-22`, `BS-02` | `C-22` | GAP — service metric per goal not yet authored |",
        "KPI.3 invented goal-service link",
    )

else:
    print(f"FAIL: {tag} unknown scenario")
    sys.exit(2)

if ERRORS:
    for message in ERRORS:
        print(f"FAIL: {tag} {message}")
    sys.exit(1)

if tag == "KPI.1":
    print(
        "ok: KPI.1 the architecture KPI/measure set is authored under C-07/C-19/C-20: one "
        "objective, 8 critical success factors, 7 example indicators KPI-01..KPI-07 and 5 "
        "grounded measures, each register row with indicator, frequency, method and target, "
        "every unsourced value GAP — no target invented"
    )
elif tag == "KPI.2":
    print(
        "ok: KPI.2 capability heat-map criteria (cost, strategic importance, maturity plus "
        "efficiency/priority/complexity/adaptability) are authored and the 9 required-data "
        "items are named, with absent data left GAP (KPI-GAP-03..06)"
    )
else:
    print(
        "ok: KPI.3 the Goal/Objective/Service view is authored linking 12 goals GO-01..GO-12 "
        "to the 24 active business services through service->capability->goal (41 derived "
        "links, C-11 active, service metric per goal GAP); no invented edge"
    )
PY
  then
    fail=1
  fi
}

case "$scenario" in
  KPI.1 | KPI.2 | KPI.3) run_check "$scenario" ;;
  *)
    echo "usage: bash scripts/ci/tests/arch_kpi_heatmap_view.sh KPI.1|KPI.2|KPI.3" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "arch_kpi_heatmap_view: FAIL" >&2
  exit 1
fi
