#!/usr/bin/env bash
# conveyor#2778 — the data architecture review and data maturity roadmap harness.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/data_architecture_review.sh [DATA-REV.1|...|DATA-ISS.1]
# Exits non-zero when any scenario fails. The harness reads committed files only: no network,
# no clock, no database. The scenario attestation runs it at the PR head and reads `ok: <id>`.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

only="${1:-}"
case "$only" in
  ""|DATA-REV.1|DATA-REV.2|DATA-ROAD.1|DATA-ROAD.2|DATA-DOC.1|DATA-DOC.2|DATA-DOC.3|DATA-DIA.1|DATA-DIA.2|DATA-ISS.1) ;;
  *) echo "data_architecture_review: unknown scenario $only" >&2; exit 2 ;;
esac
runs() { [ -z "$only" ] || [ "$only" = "$1" ]; }

pass=0
fail=0
ok() { pass=$((pass + 1)); printf 'ok: %s %s\n' "$1" "$2"; }
no() { fail=$((fail + 1)); printf 'FAIL: %s %s\n' "$1" "$2"; }
verdict() { # id description exit-code
  if [ "$3" -eq 0 ]; then ok "$1" "$2"; else no "$1" "$2"; fi
}

REVIEW="docs/plans/architecture/data-architecture-review.md"
ROADMAP="docs/plans/architecture/data-maturity-roadmap.md"
JS="docs/design/architecture.js"
CHECK_ARCH="docs/design/scripts/check-architecture.cjs"
DIAGRAMS="docs/design/architecture/diagrams"
DESIGN_PACK="scripts/ci/design-pack.sh"
EVIDENCE="docs/evidence/2026-12-15-data-maturity-issues.md"

# ── P1 — the full-scope data architecture review ───────────────────────────────────────────
# @verify=DATA-REV.1
check_rev1() {
  test -f "$REVIEW" || return 1
  python3 -I - "$REVIEW" <<'PY'
import sys, pathlib
text = pathlib.Path(sys.argv[1]).read_text()
required = [
    "## 1. Scope, method and evidence rule",
    "## 2. The measured full-scope landscape",
    "## 3. Target full-scope data architecture",
    "## 4. Findings register",
    "## 5. Recommendations and the roadmap",
    "## 6. Corrections applied to the programme documents",
]
missing = [h for h in required if h not in text]
if missing:
    print("missing headings:", missing)
    sys.exit(1)
# The measured full-scope landscape: record DB, external service stores, strata, MinIO, served record, execution.
for token in [
    "370 tables", "13 bounded contexts", "286 migration files", "28 of them core",
    "24 migration files", "88 `CREATE TABLE` statements", "strata", "MinIO",
    "record_snapshot", "record_page", "GitHub", "Kubernetes",
    "check-data-architecture.py --check", "ls migrations/*.sql",
]:
    if token not in text:
        print("missing measured fact or command:", token)
        sys.exit(1)
# Every part names the command or source that measured it.
if text.count("`main@cb09be41de`") < 2:
    print("the baseline main@cb09be41de is not recorded")
    sys.exit(1)
PY
}
if runs DATA-REV.1; then
if check_rev1 >/tmp/da-rev1-$$.log 2>&1; then verdict DATA-REV.1 "the review names the measured full-scope landscape" 0; else cat /tmp/da-rev1-$$.log; verdict DATA-REV.1 "the review names the measured full-scope landscape" 1; fi
fi
rm -f /tmp/da-rev1-$$.log

# @verify=DATA-REV.2
check_rev2() {
  test -f "$REVIEW" || return 1
  python3 -I - "$REVIEW" <<'PY'
import sys, pathlib, re
text = pathlib.Path(sys.argv[1]).read_text()
rows = []
header = None
for line in text.splitlines():
    if not line.startswith("|"):
        continue
    cells = [c.strip() for c in line.strip().strip("|").split("|")]
    if any("Severity" in c for c in cells) and any("Evidence" in c for c in cells):
        header = cells
        continue
    if re.match(r"^\|?\s*`DA-R\d\d`", line):
        rows.append(cells)
if header is None:
    print("no findings table header with Severity and Evidence")
    sys.exit(1)
for col in ("ID", "Severity", "Gap", "Evidence", "Recommendation", "Horizon"):
    if not any(col.lower() in h.lower() for h in header):
        print("findings header lacks column:", col)
        sys.exit(1)
if len(rows) < 10:
    print(f"expected at least 10 DA-R findings, found {len(rows)}")
    sys.exit(1)
sev_index = next(i for i, h in enumerate(header) if "Severity" in h)
gap_index = next(i for i, h in enumerate(header) if "Gap" in h)
ev_index = next(i for i, h in enumerate(header) if "Evidence" in h)
rec_index = next(i for i, h in enumerate(header) if "Recommendation" in h)
for cells in rows:
    if len(cells) < max(sev_index, gap_index, ev_index, rec_index) + 1:
        print("short findings row:", cells[:1])
        sys.exit(1)
    if not re.search(r"High|Medium|Low", cells[sev_index]):
        print("finding has no severity:", cells[0])
        sys.exit(1)
    for name, idx in (("gap", gap_index), ("evidence", ev_index), ("recommendation", rec_index)):
        if not cells[idx]:
            print(f"finding has empty {name}:", cells[0])
            sys.exit(1)
PY
}
if runs DATA-REV.2; then
if check_rev2 >/tmp/da-rev2-$$.log 2>&1; then verdict DATA-REV.2 "the findings register is typed and evidence-backed" 0; else cat /tmp/da-rev2-$$.log; verdict DATA-REV.2 "the findings register is typed and evidence-backed" 1; fi
fi
rm -f /tmp/da-rev2-$$.log

# ── P2 — the data maturity roadmap ─────────────────────────────────────────────────────────
# @verify=DATA-ROAD.1
check_road1() {
  test -f "$ROADMAP" || return 1
  python3 -I - "$ROADMAP" <<'PY'
import sys, pathlib, re
text = pathlib.Path(sys.argv[1]).read_text()
for heading in ("## 2. Maturity model", "### 2.1 The five-level scale", "### 2.2 Dimensions, as-is evidence and targets"):
    if heading not in text:
        print("missing heading:", heading)
        sys.exit(1)
dims = re.findall(r"^\|\s*(\d+)\s*\|\s*([^|]+)\|\s*(L[1-5])\s*\|\s*([^|]+)\|\s*(L[1-5][^|]*)\|\s*([^|]+)\|", text, re.M)
if len(dims) != 10:
    print(f"expected 10 dimension rows, found {len(dims)}")
    sys.exit(1)
for num, name, asis, evidence, target, horizon in dims:
    if not name.strip() or not evidence.strip():
        print("dimension has no name or evidence:", num)
        sys.exit(1)
    if not re.search(r"H[0-3]", horizon):
        print("dimension has no target horizon:", num)
        sys.exit(1)
PY
}
if runs DATA-ROAD.1; then
if check_road1 >/tmp/da-road1-$$.log 2>&1; then verdict DATA-ROAD.1 "every dimension carries an evidence-anchored as-is level and a target" 0; else cat /tmp/da-road1-$$.log; verdict DATA-ROAD.1 "every dimension carries an evidence-anchored as-is level and a target" 1; fi
fi
rm -f /tmp/da-road1-$$.log

# @verify=DATA-ROAD.2
check_road2() {
  test -f "$ROADMAP" || return 1
  python3 -I - "$ROADMAP" <<'PY'
import sys, pathlib, re
text = pathlib.Path(sys.argv[1]).read_text()
for horizon in ("### H0 —", "### H1 —", "### H2 —", "### H3 —"):
    if horizon not in text:
        print("missing horizon:", horizon)
        sys.exit(1)
deliverables = [line for line in text.splitlines() if line.startswith("- **H")]
if len(deliverables) < 8:
    print(f"expected at least 8 deliverables (H0-D1 to H3-D3), found {len(deliverables)}")
    sys.exit(1)
for line in deliverables:
    if "Acceptance:" not in line:
        print("deliverable has no Acceptance:", line[:60])
        sys.exit(1)
    if "Issue:" not in line:
        print("deliverable has no Issue:", line[:60])
        sys.exit(1)
# H0–H2 deliverables name a filed issue number; H3 is proposed and names the owner decision.
for line in deliverables:
    if re.search(r"\*\*H[0-2]-D", line) and not re.search(r"#\d+", line):
        print("deliverable names no filed issue number:", line[:80])
        sys.exit(1)
issues = set(re.findall(r"#(\d+)", "\n".join(deliverables)))
if len(issues) < 4:
    print(f"expected at least 4 distinct filed issue numbers, found {sorted(issues)}")
    sys.exit(1)
PY
}
if runs DATA-ROAD.2; then
if check_road2 >/tmp/da-road2-$$.log 2>&1; then verdict DATA-ROAD.2 "every horizon deliverable maps to an acceptance and a filed issue" 0; else cat /tmp/da-road2-$$.log; verdict DATA-ROAD.2 "every horizon deliverable maps to an acceptance and a filed issue" 1; fi
fi
rm -f /tmp/da-road2-$$.log

# ── P3 — the programme and Phase C data documentation ─────────────────────────────────────
# @verify=DATA-DOC.1
check_doc1() {
  python3 -I - <<'PY'
import pathlib, sys
p = pathlib.Path("docs/plans/architecture/current-state.md")
text = p.read_text()
for token in [
    "286 migration files", "370 tables", "13 bounded contexts", "28 core",
    "357 force-RLS tables and 13 globally allowlisted tables",
    "data-architecture-review.md", "data-maturity-roadmap.md",
    "strata", "MinIO", "record_snapshot",
]:
    if token not in text:
        print("current-state.md §4 lacks:", token)
        sys.exit(1)
if "to measure`" in text.split("Measured footprint")[1][:500] if "Measured footprint" in text else False:
    print("current-state.md still says the table count is to measure")
    sys.exit(1)
PY
}
if runs DATA-DOC.1; then
if check_doc1 >/tmp/da-doc1-$$.log 2>&1; then verdict DATA-DOC.1 "the as-is data domain carries the measured footprint and full-scope inventory" 0; else cat /tmp/da-doc1-$$.log; verdict DATA-DOC.1 "the as-is data domain carries the measured footprint and full-scope inventory" 1; fi
fi
rm -f /tmp/da-doc1-$$.log

# @verify=DATA-DOC.2
check_doc2() {
  python3 -I - <<'PY'
import pathlib, sys
files = {
    "docs/plans/architecture/future-state.md": ["data-architecture-review.md", "data-maturity-roadmap.md", "governance", "lineage", "master data", "metadata"],
    "docs/plans/architecture/programme-architecture.md": ["data-architecture-review.md", "data-maturity-roadmap.md", "governance", "lineage", "master data", "metadata"],
    "docs/design/architecture/data-architecture.md": ["data-architecture-review.md", "data-maturity-roadmap.md", "strata", "MinIO", "served record"],
}
for path, tokens in files.items():
    text = pathlib.Path(path).read_text().lower()
    for t in tokens:
        if t.lower() not in text:
            print(f"{path} lacks: {t}")
            sys.exit(1)
PY
}
if runs DATA-DOC.2; then
if check_doc2 >/tmp/da-doc2-$$.log 2>&1; then verdict DATA-DOC.2 "the target data domain, programme data layer and Phase C doc link the review and roadmap" 0; else cat /tmp/da-doc2-$$.log; verdict DATA-DOC.2 "the target data domain, programme data layer and Phase C doc link the review and roadmap" 1; fi
fi
rm -f /tmp/da-doc2-$$.log

# @verify=DATA-DOC.3
check_doc3() {
  python3 -I - <<'PY'
import json, pathlib, re, sys
cat = json.loads(pathlib.Path("docs/design/architecture/data-entities.json").read_text())
tables = len(cat["entities"])
contexts = len(cat["contexts"])
allowlist = len(cat["tenancy_allowlist"])
force = sum(1 for e in cat["entities"] if e.get("tenancy") == "force")
migrations = len(list(pathlib.Path("migrations").glob("*.sql")))
js = pathlib.Path("docs/design/architecture.js").read_text()
for token, what in (
    (f"{tables}-table", f"{tables}-table catalogue"),
    (f"{contexts} contexts", f"{contexts} contexts"),
    (f"{migrations} migration", f"{migrations} migrations"),
    (f"{force} force-RLS", f"{force} force-RLS tables"),
    (f"{allowlist} globally allowlisted", f"{allowlist} globally allowlisted tables"),
):
    if token not in js:
        print(f"architecture.js caption does not name the measured {what} ({token!r})")
        sys.exit(1)
for stale in ("239-table", "239 tables", "179-table", "183 migration", "8 global allowlist"):
    if stale in js:
        print(f"architecture.js still carries the stale caption {stale!r}")
        sys.exit(1)
# The document assertions of capability_envelope.sh that this unit must not break.
cs = pathlib.Path("docs/plans/architecture/current-state.md").read_text()
for h in ("Business domain (as-is)", "Application domain (as-is)", "Data domain (as-is)", "Technology domain (as-is)", "As-is gaps and issues"):
    if h not in cs:
        print("current-state heading lost:", h)
        sys.exit(1)
fs = pathlib.Path("docs/plans/architecture/future-state.md").read_text()
if "Gap closure matrix" not in fs or len(re.findall(r"^\| \*\*G-", fs, re.M)) < 13:
    print("future-state gap closure matrix weakened")
    sys.exit(1)
if "Layer consistency" not in fs:
    print("future-state layer consistency heading lost")
    sys.exit(1)
pl = pathlib.Path("docs/plans/architecture/plateau-plan.md").read_text()
if len(re.findall(r"P-tranche-", pl)) < 17 or "Programme plateaus" not in pl or "Project plateaus" not in pl:
    print("plateau-plan constraints weakened")
    sys.exit(1)
cm = pathlib.Path("docs/plans/architecture/capability-model.md").read_text()
if "Capability → resource realization matrix" not in cm or len(re.findall(r"^\| \*\*C-", cm, re.M)) < 17:
    print("capability-model constraints weakened")
    sys.exit(1)
st = pathlib.Path("docs/plans/architecture/state-by-tranche.md").read_text()
if len(re.findall(r"^### 3\.", st, re.M)) != 17:
    print("state-by-tranche section count changed")
    sys.exit(1)
PY
}
if runs DATA-DOC.3; then
if check_doc3 >/tmp/da-doc3-$$.log 2>&1; then verdict DATA-DOC.3 "the architecture page names the measured table count and the envelope document assertions stay green" 0; else cat /tmp/da-doc3-$$.log; verdict DATA-DOC.3 "the architecture page names the measured table count and the envelope document assertions stay green" 1; fi
fi
rm -f /tmp/da-doc3-$$.log

# ── P4 — the data architecture and maturity diagrams ─────────────────────────────────────
# @verify=DATA-DIA.1
check_dia1() {
  python3 -I - <<'PY'
import hashlib, pathlib, re, subprocess, sys
# STUD.3: a .mmd edited without re-rendering the SVGs is a stale render and fails DATA-DIA.1.
render_check = subprocess.run(
    [sys.executable, "-I", "scripts/check-architecture-diagram-renders.py", "--root", "."],
    capture_output=True,
    text=True,
)
if render_check.returncode != 0:
    print((render_check.stdout + render_check.stderr).strip())
    sys.exit(1)
keys = ["data-full-scope", "data-lineage-chain", "data-master-metadata", "data-maturity-roadmap"]
js = pathlib.Path("docs/design/architecture.js").read_text()
start = js.index("const SOURCES = {")
end = js.index("const DIAGRAMS = {")
block = js[start:end]
for key in keys:
    mmd = pathlib.Path(f"docs/design/architecture/diagrams/{key}.mmd")
    if not mmd.is_file():
        print("missing source:", mmd)
        sys.exit(1)
    source = mmd.read_text().strip()
    source_digest = hashlib.sha256(mmd.read_bytes()).hexdigest()
    for theme in ("light", "dark"):
        svg = pathlib.Path(f"docs/design/architecture/diagrams/{key}.{theme}.svg")
        if not svg.is_file() or svg.stat().st_size < 1000:
            print("missing or empty render:", svg)
            sys.exit(1)
        # The renderer records the .mmd digest beside each SVG; a source edited without a
        # re-render leaves the record behind and must fail naming the stale render.
        digest_file = pathlib.Path(f"docs/design/architecture/diagrams/{key}.{theme}.svg.sha256")
        if not digest_file.is_file():
            print(
                f"stale render: {key}.{theme}.svg has no recorded source digest "
                f"({digest_file.name}); re-render with docs/design/scripts/build-architecture-diagrams.sh"
            )
            sys.exit(1)
        recorded = digest_file.read_text().strip().split()[0] if digest_file.read_text().strip() else ""
        if recorded != source_digest:
            print(
                f"stale render: {key}.{theme}.svg was rendered from a different .mmd source "
                f"(recorded {recorded[:12] or 'nothing'} != current {source_digest[:12]}); "
                "re-render with docs/design/scripts/build-architecture-diagrams.sh"
            )
            sys.exit(1)
    marker = f'"{key}": `'
    pos = block.find(marker)
    if pos < 0:
        print("architecture.js SOURCES lacks:", key)
        sys.exit(1)
    body_start = pos + len(marker)
    body_end = block.find("`", body_start)
    embedded = block[body_start:body_end].strip()
    if embedded != source:
        print("embedded source differs from the .mmd:", key)
        sys.exit(1)
PY
}
if runs DATA-DIA.1; then
if check_dia1 >/tmp/da-dia1-$$.log 2>&1; then verdict DATA-DIA.1 "the four diagrams have both theme renders matching their sources" 0; else cat /tmp/da-dia1-$$.log; verdict DATA-DIA.1 "the four diagrams have both theme renders matching their sources" 1; fi
fi
rm -f /tmp/da-dia1-$$.log

# @verify=DATA-DIA.2
check_dia2() {
  python3 -I - <<'PY'
import pathlib, sys
js = pathlib.Path("docs/design/architecture.js").read_text()
for key in ["data-full-scope", "data-lineage-chain", "data-master-metadata", "data-maturity-roadmap"]:
    if f'figure("{key}")' not in js:
        print("architecture.js data tab lacks the panel for:", key)
        sys.exit(1)
ca = pathlib.Path("docs/design/scripts/check-architecture.cjs").read_text()
if "=== 10," not in ca or "ten data and knowledge diagrams" not in ca:
    print("check-architecture.cjs does not assert ten data and knowledge diagrams")
    sys.exit(1)
for key in ["data-full-scope", "data-lineage-chain", "data-master-metadata", "data-maturity-roadmap"]:
    if f'"{key}"' not in ca:
        print("check-architecture.cjs key list lacks:", key)
        sys.exit(1)
dp = pathlib.Path("scripts/ci/design-pack.sh").read_text()
if "scripts/ci/tests/data_architecture_review.sh" not in dp:
    print("design-pack.sh does not list the data-architecture harness")
    sys.exit(1)
PY
}
if runs DATA-DIA.2; then
if check_dia2 >/tmp/da-dia2-$$.log 2>&1; then verdict DATA-DIA.2 "the architecture page and design-pack list register the four diagrams and the harness" 0; else cat /tmp/da-dia2-$$.log; verdict DATA-DIA.2 "the architecture page and design-pack list register the four diagrams and the harness" 1; fi
fi
rm -f /tmp/da-dia2-$$.log

# ── P5 — the four implementation units filed ──────────────────────────────────────────────
# @verify=DATA-ISS.1
check_iss1() {
  test -f "$ROADMAP" || return 1
  test -f "$EVIDENCE" || return 1
  python3 -I - "$ROADMAP" "$EVIDENCE" <<'PY'
import sys, pathlib, re
roadmap = pathlib.Path(sys.argv[1]).read_text()
evidence = pathlib.Path(sys.argv[2]).read_text()
deliverables = [line for line in roadmap.splitlines() if line.startswith("- **H")]
issues = set(re.findall(r"#(\d+)", "\n".join(deliverables)))
if len(issues) < 4:
    print("roadmap names fewer than four filed issues:", sorted(issues))
    sys.exit(1)
rows = [line for line in evidence.splitlines() if line.startswith("|") and re.search(r"#\d+", line)]
rows = [r for r in rows if not re.search(r"issue \|", r, re.I)]
if len(rows) < 4:
    print(f"evidence file has {len(rows)} issue rows, expected 4")
    sys.exit(1)
for row in rows:
    if "ready" not in row.lower() and "exit 0" not in row.lower():
        print("evidence row does not record the DoR result:", row[:80])
        sys.exit(1)
evidence_issues = set(re.findall(r"#(\d+)", evidence))
missing = issues - evidence_issues
if missing:
    print("roadmap issues absent from the evidence file:", sorted(missing))
    sys.exit(1)
PY
}
if runs DATA-ISS.1; then
if check_iss1 >/tmp/da-iss1-$$.log 2>&1; then verdict DATA-ISS.1 "the four data-management units are filed with passing contracts" 0; else cat /tmp/da-iss1-$$.log; verdict DATA-ISS.1 "the four data-management units are filed with passing contracts" 1; fi
fi
rm -f /tmp/da-iss1-$$.log

echo "data-architecture-review: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
