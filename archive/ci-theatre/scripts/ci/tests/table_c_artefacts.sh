#!/usr/bin/env bash
# conveyor#3116 — author the adopted Table C strategy artefacts: Business Model Canvas by
# planning horizon, three-horizon planning, SWOT and Balanced Scorecard, the strategic-workshop
# sequence, the Enterprise Continuum and industry capability templates.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/table_c_artefacts.sh TABC.1
#   bash scripts/ci/tests/table_c_artefacts.sh TABC.2
#   bash scripts/ci/tests/table_c_artefacts.sh TABC.3
#   bash scripts/ci/tests/table_c_artefacts.sh TABC.4
# Reads committed package content only: no network, no clock, no database, no cargo compile.
#
# @verify=TABC.1 the Business Model Canvas by planning horizon is authored as a package strategy
#                 artefact: three canvases H1..H3 x nine blocks from slide 55, prompts, the
#                 key_activities -> capability anchor, no invented cell content
# @verify=TABC.2 three-horizon planning and the SWOT / Balanced Scorecard artefacts are authored
#                 as templates from slide 54 and articles §3 with every cell/target left GAP
# @verify=TABC.3 the strategic-workshop sequence is authored as a facilitated workshop sequence
#                 artefact from slides 53/56 (inputs, three workshops, BMC spans Workshops 1-2)
# @verify=TABC.4 the Enterprise Continuum (ABB/SBB/deployed) and industry capability templates
#                 are authored as reference artefacts from articles §7/§5 (3 approaches, 2 refs)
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
DOC_REL = f"{PKG_REL}/05-model/STRATEGY-ARTEFACTS.md"
CHECKER = f"{PKG_REL}/05-model/check_strategy_artefacts.py"
PACKAGE_CHECK = f"{PKG_REL}/check_package.py"
MODEL_CHECK = f"{PKG_REL}/05-model/check_model.py"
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
    if needle not in text:
        error(f"{where} does not carry {needle!r}")


def run_checker():
    code, out = run([sys.executable, "-I", CHECKER])
    if code != 0:
        error(f"check_strategy_artefacts.py exited {code}: {out.strip().splitlines()[:2]}")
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
        code, out = run([sys.executable, "-I", CHECKER, probe])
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
for needle in ("TABC.1", "TABC.2", "TABC.3", "TABC.4"):
    must_contain(changelog, needle, "CHANGELOG.md")
must_contain(changelog, "Architecture buildout slice #3116", "CHANGELOG.md")
must_contain(readme, "STRATEGY-ARTEFACTS.md", "05-model/README.md")
must_contain(readme, "check_strategy_artefacts.py", "05-model/README.md")
must_contain(viewpoints, "## (g) Table C strategy artefacts", "VIEWPOINTS.md")
must_contain(trace, "## (i) Table C strategy artefacts", "TRACEABILITY.md")

if tag == "TABC.1":
    run_checker()
    code, out = run([sys.executable, "-I", PACKAGE_CHECK])
    if code != 0:
        error(f"check_package.py exited {code}: {out.strip().splitlines()[:2]}")
    code, out = run([sys.executable, "-I", MODEL_CHECK])
    if code != 0:
        error(f"check_model.py exited {code}: {out.strip().splitlines()[:2]}")
    for needle in (
        "Use one canvas for each planning horizon.",
        "The Business Model Canvas spans Workshops 1 and 2.",
        "Horizon 1 — Improvements to the current situation",
        "Horizon 2 — Renewal and new business",
        "Horizon 3 — Innovation and future developments",
        "3 canvases × 9 blocks = 27 cells",
        "slide 55 note",
        "articles §3",
        "articles §4",
        "key_activities",
        "`capability`",
        "TC-GAP-01",
        "TC-GAP-02",
    ):
        must_contain(doc, needle, "STRATEGY-ARTEFACTS.md")
    blocks = [
        "key_partners", "key_activities", "value_propositions", "customer_relationships",
        "customer_segments", "key_resources", "channels", "cost_structure", "revenue_streams",
    ]
    for key in blocks:
        must_contain(doc, f"`{key}`", "STRATEGY-ARTEFACTS.md")
    must_contain(trace, "| Business Model Canvas by planning horizon | ADOPTED | `TABC.1`", "TRACEABILITY.md")
    must_contain(trace, "### (i.3) Horizon × Canvas block matrix (27 cells, all GAP)", "TRACEABILITY.md")
    must_contain(glossary, "Business Model Canvas (BMC)", "GLOSSARY.md")
    must_contain(glossary, "STRATEGY-ARTEFACTS.md` §1", "GLOSSARY.md")
    negative_fixture(
        "GAP — body cell blank in the deck",
        "INVENTED H1 canvas content",
        "TABC.1 uncovered horizon cell",
    )

elif tag == "TABC.2":
    run_checker()
    for needle in (
        "Three-horizon planning",
        "Shared strategy",
        "Department strategy",
        "Horizon 1 — Improvements to the current situation",
        "Horizon 2 — Renewal and new business",
        "Horizon 3 — Innovation and future developments",
        "SWOT analysis artefact",
        "Balanced Scorecard artefact",
        "Strengths", "Weaknesses", "Opportunities", "Threats",
        "Financial", "Customer", "Internal business processes", "Learning and growth",
        "no target is invented",
        "articles §3",
        "AS-01…AS-08",
        "P-BA-05",
        "#3121",
        "TC-GAP-01", "TC-GAP-03", "TC-GAP-04",
    ):
        must_contain(doc, needle, "STRATEGY-ARTEFACTS.md")
    must_contain(trace, "| Three-horizon planning | ADOPTED | `TABC.2`", "TRACEABILITY.md")
    must_contain(trace, "| SWOT and Balanced Scorecard | ADOPTED | `TABC.2`", "TRACEABILITY.md")
    for term in ("three-horizon planning", "SWOT analysis", "Balanced Scorecard"):
        must_contain(glossary, f"**{term}**", "GLOSSARY.md")
    negative_fixture(
        "GAP — no target invented",
        "TARGET 100% INVENTED",
        "TABC.2 invented Balanced Scorecard target",
    )

elif tag == "TABC.3":
    run_checker()
    for needle in (
        "Ambition; Vision; Public policy; Market",
        "Three horizons; Business Model Canvas; Power grid",
        "Business Model Canvas; Target operating model; Business blueprint",
        "Adaptive architecture; Value stream map; Capability map",
        "The Business Model Canvas spans Workshops 1 and 2.",
        "slide 56 \"Workshop notes\" carries no content",
        "685800", "3448050", "6210300", "8972550",
        "04-originals/",
        "TC-GAP-05",
        "slides 53",
        "slide 56",
    ):
        must_contain(doc, needle, "STRATEGY-ARTEFACTS.md")
    must_contain(trace, "| Strategic-workshop sequence | ADOPTED | `TABC.3`", "TRACEABILITY.md")
    must_contain(trace, "### (i.4) Strategic-workshop sequence matrix", "TRACEABILITY.md")
    must_contain(glossary, "**strategic-workshop sequence**", "GLOSSARY.md")
    negative_fixture(
        "| Workshop 1 | Three horizons; Business Model Canvas; Power grid |",
        "| Workshop 1 | Three horizons; Business Model Canvas; Business blueprint |",
        "TABC.3 wrong Workshop 1 item",
    )

elif tag == "TABC.4":
    run_checker()
    for needle in (
        "Architecture Building Block (ABB)",
        "Solution Building Block (SBB)",
        "Deployed solutions",
        "does not use \"plateaus\"",
        "Plateaus are a separate abstraction",
        "New architectures",
        "An additional layer",
        "Separate models",
        "application_function",
        "application_component",
        "specialization",
        "IT4IT",
        "BIAN",
        "Business Architecture Guild",
        "reference only",
        "articles §5",
        "articles §7",
        "C-01…C-22",
        "vocabulary does not change",
        "TC-GAP-06", "TC-GAP-07", "TC-GAP-08",
    ):
        must_contain(doc, needle, "STRATEGY-ARTEFACTS.md")
    must_contain(trace, "| Enterprise Continuum: ABB, SBB, deployed solutions | ADOPTED | `TABC.4`", "TRACEABILITY.md")
    must_contain(trace, "| Industry capability templates — BIAN, Business Architecture Guild | ADOPTED (reference) | `TABC.4`", "TRACEABILITY.md")
    must_contain(trace, "### (i.5) Enterprise Continuum: levels × ArchiMate approaches (articles §7)", "TRACEABILITY.md")
    must_contain(trace, "### (i.6) Industry capability template references", "TRACEABILITY.md")
    must_contain(glossary, "Enterprise Continuum (ABB / SBB / deployed solutions)", "GLOSSARY.md")
    must_contain(glossary, "industry capability templates", "GLOSSARY.md")
    negative_fixture(
        "GAP (TC-GAP-06)",
        "MODELLED DEPLOYED SOLUTIONS (INVENTED)",
        "TABC.4 invented deployed-solutions approach",
    )

else:
    print(f"FAIL: {tag} unknown scenario")
    sys.exit(2)

if ERRORS:
    for message in ERRORS:
        print(f"FAIL: {tag} {message}")
    sys.exit(1)

if tag == "TABC.1":
    print(
        "ok: TABC.1 the Business Model Canvas by planning horizon is authored as a strategy "
        "artefact: three canvases H1..H3 x nine blocks, slide 55 prompts, key_activities -> "
        "capability, no invented cell content (TC-GAP-01/02)"
    )
elif tag == "TABC.2":
    print(
        "ok: TABC.2 three-horizon planning and the SWOT / Balanced Scorecard artefacts are "
        "authored as templates from slide 54 and articles §3 with every cell and target GAP "
        "(TC-GAP-01/03/04)"
    )
elif tag == "TABC.3":
    print(
        "ok: TABC.3 the strategic-workshop sequence is authored as a facilitated workshop "
        "sequence artefact: four inputs, three workshops x three items, BMC spans Workshops "
        "1 and 2, slide 56 notes blank (TC-GAP-05)"
    )
else:
    print(
        "ok: TABC.4 the Enterprise Continuum (ABB/SBB/deployed) and industry capability "
        "templates are authored as reference artefacts: 3 levels x 3 ArchiMate approaches, "
        "BIAN and Business Architecture Guild references, 5-step method (TC-GAP-06/07/08)"
    )
PY
  then
    fail=1
  fi
}

case "$scenario" in
  TABC.1 | TABC.2 | TABC.3 | TABC.4) run_check "$scenario" ;;
  *)
    echo "usage: bash scripts/ci/tests/table_c_artefacts.sh TABC.1|TABC.2|TABC.3|TABC.4" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "table_c_artefacts: FAIL" >&2
  exit 1
fi
