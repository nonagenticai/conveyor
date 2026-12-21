#!/usr/bin/env python3
"""Offline checker for the architecture KPI set, capability heat-map criteria and
Goal/Objective/Service view (#3121; stdlib only; no network, no DB).

Usage: python3 05-model/check_kpi_heatmap_view.py [KPI-HEATMAP-VIEW.md]

Checks the authored page (05-model/KPI-HEATMAP-VIEW.md):
  * the three parts KPI.1..KPI.3 and the exact counts (1 objective; 8 critical success factors;
    7 example indicators KPI-01..KPI-07; 5 grounded measures; 3 heat-map criteria; 7 assessment
    criteria; 9 required-data items; 12 goals; 21 active business services; 37 derived
    goal<->service links; 8 KPI-GAP rows);
  * the slide 49 objective and critical success factors and the articles §4/§5 heat-map wording;
  * the no-invented-target rule: every frequency, method and target cell without a source is an
    explicit GAP, never filled; the cost/importance/maturity data that is absent stays GAP;
  * the Goal/Objective/Service matrix is recomputed from the two model files
    (business_service -[realization]-> capability and capability meta.goals) and compared row by
    row, so an invented goal<->service link is refused;
  * the source citations resolve, the model counts are in line (143/217/4 and 164/318/5 minimums), and
    no legacy principle id appears in the page.

Scope: package-content structure and source grounding only; not a live publish, render, hash or
DB check.
"""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
DEFAULT = HERE / "KPI-HEATMAP-VIEW.md"
PACKAGE = HERE.parent
ROOT = HERE.parents[2]
MODEL_REL = "docs/conveyor-strategy-architecture-2026-12-19/05-model/conveyor-target.archimate.json"
BIZ_MODEL_REL = "docs/architecture/conveyor-strategy/models/business_hld.archimate.json"
BA_REL = "docs/conveyor-strategy-architecture-2026-12-19/BUSINESS-ARCHITECTURE.md"

CSFS = [
    "Planning: schedule architecture work and runway",
    "Governance: apply principles and waiver controls",
    "Management: identify IT opportunities using ROI",
    "Communication and support across ADM and RCDA",
    "Documentation and reuse of patterns and blocks",
    "Stakeholder participation in the process",
    "Process adoption and continuous improvement",
    "Architect skills aligned with business needs",
]
KPI_INDICATORS = [
    "Application compliance with standards",
    "Application total cost of ownership",
    "Application strategic fit",
    "Application value contribution",
    "Degree of standardization",
    "Functional redundancy",
    "Total number of applications",
]
GROUNDED_MEASURES = [
    "Benefit-profile measurements",
    "Coverage/evidence rows",
    "Compliance-review coverage",
    "Refusal counts",
    "Metering/billing rows",
]
CRITERIA = [
    "Cost",
    "Strategic importance",
    "Maturity",
    "Efficiency",
    "Priority",
    "Complexity",
    "Adaptability",
]
GAPS = [f"KPI-GAP-{n:02d}" for n in range(1, 9)]
LEGACY_PRINCIPLE_RE = re.compile(r"\b(P(?:[1-9]|1[01])|AP-\d\d|DP-\d+|PR-\d\d)\b")
ID_TOKEN_RE = re.compile(r"`([A-Za-z0-9._/:-]+)`")


def cells(line: str) -> list[str]:
    return [c.strip() for c in line.strip().strip("|").split("|")]


def bare(value: str) -> str:
    return value.strip().strip("`").strip()


def table_rows(block: str) -> list[list[str]]:
    rows = []
    for line in block.splitlines():
        s = line.strip()
        if not s.startswith("|") or not s.endswith("|"):
            continue
        got = cells(s)
        if all(re.fullmatch(r":?-{3,}:?", c) for c in got):
            continue
        rows.append(got)
    return rows


def section(text: str, marker: str) -> str:
    idx = text.find(marker)
    if idx < 0:
        return ""
    rest = text[idx + len(marker):]
    nxt = rest.find("\n## ")
    return marker + (rest[:nxt] if nxt >= 0 else rest)


def tokens(cell: str, family: str) -> list[str]:
    return sorted(
        m.group(1) for m in ID_TOKEN_RE.finditer(cell)
        if re.fullmatch(rf"{family}-\d\d", m.group(1))
    )


def load_json(path: Path, errors: list[str]) -> dict:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        errors.append(f"cannot read {path}: {exc}")
        return {}


def main() -> int:
    path = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else DEFAULT
    errors: list[str] = []

    def err(msg: str) -> None:
        errors.append(msg)

    try:
        text = path.read_text(encoding="utf-8")
    except OSError as exc:
        print(f"FAIL: cannot read {path}: {exc}")
        return 1

    # ---- sections exist ----
    markers = [
        "## 1. Architecture KPI/measure set",
        "## 2. Capability heat-map criteria",
        "## 3. Goal/Objective/Service view",
        "## 4. Gap register and verification",
    ]
    for marker in markers:
        if section(text, marker) == "":
            err(f"missing section: {marker}")
    if errors:
        for e in errors:
            print(f"FAIL: {e}")
        return 1

    s1 = section(text, markers[0])
    s2 = section(text, markers[1])
    s3 = section(text, markers[2])
    s4 = section(text, markers[3])

    # ---- header counts and scenarios ----
    for scenario in ("KPI.1", "KPI.2", "KPI.3"):
        if scenario not in text:
            err(f"scenario id {scenario} is not named")
    for needle in (
        "1 objective; 8 critical success factors; 7 example indicators (`KPI-01…KPI-07`); "
        "5 grounded measures; 0 targets filled (all GAP)",
        "3 heat-map criteria (cost, strategic importance, maturity); 7 assessment criteria; "
        "9 required-data items; 5-step method referenced",
        "1 objective statement; 12 goals `GO-01…GO-12`; 21 active business services "
        "`BS-01…BS-22` (`BS-11` deferred); 37 derived goal↔service links; service metric per "
        "goal GAP",
        "KPI-GAP-01…KPI-GAP-08",
    ):
        if needle not in text:
            err(f"count summary missing {needle!r}")

    # ---- Part 1: KPI/measure set ----
    objective = "Business and IT configurations that support current and future strategies."
    if objective not in s1:
        err("§1.1 does not carry the slide 49 objective verbatim")
    if "slide 49" not in s1 and "Slide 49" not in s1:
        err("§1 does not cite slide 49")
    cs_rows = [r for r in table_rows(s1) if len(r) == 3 and re.fullmatch(r"[1-8]", r[0] or "")]
    if len(cs_rows) != 8:
        err(f"§1.2 has {len(cs_rows)} critical success factor rows, expected 8")
    for idx, phrase in enumerate(CSFS, 1):
        row = next((r for r in cs_rows if r[0] == str(idx)), None)
        if row is None:
            err(f"§1.2 lacks critical success factor {idx}")
        elif phrase not in row[1]:
            err(f"§1.2 row {idx} does not carry {phrase!r}")

    kpi_rows = [r for r in table_rows(s1) if len(r) == 5 and re.fullmatch(r"KPI-\d\d", bare(r[0]))]
    if len(kpi_rows) != 7:
        err(f"§1.3 has {len(kpi_rows)} KPI register rows, expected 7")
    for idx, indicator in enumerate(KPI_INDICATORS, 1):
        kid = f"KPI-{idx:02d}"
        row = next((r for r in kpi_rows if bare(r[0]) == kid), None)
        if row is None:
            err(f"§1.3 lacks KPI register row {kid}")
            continue
        if indicator not in row[1]:
            err(f"§1.3 {kid} indicator is not {indicator!r}")
        for label, cell in (("frequency", row[2]), ("method", row[3]), ("target", row[4])):
            if not bare(cell).upper().startswith("GAP"):
                err(f"§1.3 {kid} {label} is filled without a source (must stay explicit GAP): {cell!r}")
    for phrase in ("no target is invented", "For each KPI: indicator, measurement frequency, measurement method and target"):
        if phrase not in s1.lower() and phrase not in " ".join(s1.split()):
            err(f"§1 does not state {phrase!r}")
    if "KPI-GAP-01" not in s1 or "KPI-GAP-02" not in s1:
        err("§1 does not cite KPI-GAP-01/KPI-GAP-02")

    grounded_rows = [r for r in table_rows(s1) if len(r) == 6 and r[0] in GROUNDED_MEASURES]
    if len(grounded_rows) != 5:
        err(f"§1.4 has {len(grounded_rows)} grounded measure rows, expected 5")
    for name in GROUNDED_MEASURES:
        row = next((r for r in grounded_rows if r[0] == name), None)
        if row is None:
            err(f"§1.4 lacks grounded measure {name!r}")
            continue
        if not bare(row[2]).upper().startswith("GAP"):
            err(f"§1.4 {name}: frequency is filled without a source (must stay GAP)")
        if not bare(row[4]).upper().startswith("GAP"):
            err(f"§1.4 {name}: target is filled without a source (must stay GAP)")
    for needle in ("100 of 151", "2026-12-16", "benefit profile six mandatory field groups"):
        if needle not in s1:
            err(f"§1 does not carry the grounded reading {needle!r}")
    for cap in ("C-07", "C-19", "C-20"):
        if f"`{cap}`" not in s1:
            err(f"§1.5 capability frame does not name {cap}")
    for needle in ("P-BA-05", "Table B #8", "00-decisions/02", "§3b", "metrics.*",
                   "architecture.reviews_record", "capabilities.list", "capabilities.portfolio"):
        if needle not in s1:
            err(f"§1 does not carry {needle!r}")

    # ---- Part 2: capability heat-map criteria ----
    for needle in (
        "total IT cost per capability",
        "dark blue high, light blue low",
        "operational cost of existing systems (run)",
        "investment in new IT (change)",
        "how much the customer uses those systems",
        "weighted average of a capability's relevance against the company's five strategic, long-term goals",
        "program portfolio board in IT investment planning",
    ):
        flat = " ".join(s2.split())
        if needle not in s2 and needle not in flat:
            err(f"§2 does not carry the articles §4 heat-map rule {needle!r}")
    crit_rows = [r for r in table_rows(s2) if len(r) == 4 and r[0] in CRITERIA]
    if len(crit_rows) != 7:
        err(f"§2.2 has {len(crit_rows)} assessment criterion rows, expected 7")
    for name in CRITERIA:
        row = next((r for r in crit_rows if r[0] == name), None)
        if row is None:
            err(f"§2.2 lacks assessment criterion {name!r}")
            continue
        if name in ("Cost", "Strategic importance") and "GAP" not in row[3]:
            err(f"§2.2 criterion {name!r} status must record the absent data as GAP")
        if "GAP" not in row[3] and "PARTIAL" not in row[3]:
            err(f"§2.2 criterion {name!r} status is neither GAP nor PARTIAL: {row[3]!r}")
    data_rows = [r for r in table_rows(s2) if len(r) == 5 and re.fullmatch(r"[1-9]", r[0] or "")]
    if len(data_rows) != 9:
        err(f"§2.3 has {len(data_rows)} required-data rows, expected 9")
    for idx, row in enumerate(data_rows, 1):
        if row[0] != str(idx):
            err(f"§2.3 required-data row number is {row[0]!r}, expected {idx}")
    cost_row = next((r for r in data_rows if r[0] == "1"), None)
    if cost_row is None:
        err("§2.3 lacks the run-cost required-data row")
    elif not bare(cost_row[4]).upper().startswith("GAP"):
        err("§2.3 run-cost status is filled without a source (must stay GAP)")
    mat_row = next((r for r in data_rows if r[0] == "6"), None)
    if mat_row is None:
        err("§2.3 lacks the maturity required-data row")
    elif "PRESENT" not in mat_row[4]:
        err("§2.3 maturity row must record the source-stated capability-level maturity as PRESENT")
    for idx in ("7", "8", "9"):
        row = next((r for r in data_rows if r[0] == idx), None)
        if row is None or "GAP" not in row[4]:
            err(f"§2.3 required-data row {idx} must record the absent data as GAP")
    for needle in (
        "customer-usage allocation", "relevance weights", "five-goal",
        "as-is maturity", "required (to-be) level",
        "people, processes, technology, and information",
        "demand, regulation, or customer needs",
        "Efficiency, priority and complexity",
        "five-step", "articles §4", "articles §5", "Table B #9", "P-BA-05",
        "STRATEGY-ARTEFACTS.md` §4.3", "KPI-GAP-03", "KPI-GAP-04", "KPI-GAP-05", "KPI-GAP-06",
    ):
        if needle not in s2 and needle not in " ".join(s2.split()):
            err(f"§2 does not carry {needle!r}")

    # ---- Part 3: Goal/Objective/Service view recomputed from the two models ----
    model = load_json(ROOT / MODEL_REL, errors)
    biz = load_json(ROOT / BIZ_MODEL_REL, errors)
    ba_text = ""
    try:
        ba_text = (ROOT / BA_REL).read_text(encoding="utf-8")
    except OSError as exc:
        err(f"cannot read {BA_REL}: {exc}")

    if len(model.get("elements", [])) != 143 or len(model.get("relationships", [])) != 217 or len(model.get("views", [])) != 4:
        err("the Motivation/Strategy model is not 143 elements / 217 relationships / 4 views")
    if len(biz.get("elements", [])) < 164 or len(biz.get("relationships", [])) < 318 or len(biz.get("views", [])) < 5:
        err("the Phase B business model is below 164 elements / 318 relationships / 5 views")
    flat_text = " ".join(text.split())
    for needle in ("143 elements / 217 relationships / 4 views", "164 elements / 318 relationships / 5 views"):
        if needle not in flat_text:
            err(f"the page does not state the unchanged model counts {needle!r}")

    goals = {
        e["key"]: (e.get("meta", {}).get("id", e["key"].upper()), e.get("name", ""))
        for e in model.get("elements", []) if e.get("kind") == "goal"
    }
    if len(goals) != 12:
        err(f"model has {len(goals)} goal elements, expected 12")
    cap_goals = {
        e["key"]: sorted(e.get("meta", {}).get("goals", []))
        for e in model.get("elements", []) if e.get("kind") == "capability"
    }
    if len(cap_goals) != 21:
        err(f"model has {len(cap_goals)} capability elements, expected 21 active")
    biz_svcs = {
        e["key"]: e.get("name", "")
        for e in biz.get("elements", []) if e.get("kind") == "business_service"
    }
    if len(biz_svcs) != 21 or "bs-11" in biz_svcs:
        err(f"business model has {len(biz_svcs)} business_service elements (expected 21 active, BS-11 absent)")
    bs_rel = {
        r["source"]: r["target"]
        for r in biz.get("relationships", [])
        if r.get("kind") == "realization" and str(r.get("source", "")).startswith("bs-")
    }
    if len(bs_rel) != 21:
        err(f"business model has {len(bs_rel)} business_service -> capability realization edges, expected 21")

    # Parse BUSINESS-ARCHITECTURE.md §6 to cross-check the business model and the page names.
    sec6 = ba_text.split("## 6. Business services", 1)[1].split("## 7.", 1)[0] if "## 6. Business services" in ba_text else ""
    ba_svcs: dict[str, tuple[str, str]] = {}
    for line in sec6.splitlines():
        m = re.match(r"\|\s*\*\*(BS-\d\d)\*\*\s*([^|]+?)\s*\|\s*(C-\d\d)\s*\|", line)
        if m:
            ba_svcs[m.group(1)] = (m.group(2).strip(), m.group(3))
    if len(ba_svcs) != 22:
        err(f"BUSINESS-ARCHITECTURE.md §6 parsed {len(ba_svcs)} business services, expected 22 (21 active + BS-11)")
    active_svcs = sorted(k for k in ba_svcs if k != "BS-11")
    for bs in active_svcs:
        name, cid = ba_svcs[bs]
        if bs_rel.get(bs.lower()) != cid.lower():
            err(f"{bs} realization in the business model is {bs_rel.get(bs.lower())!r}, §6 says {cid!r}")
        if bs.lower() not in biz_svcs:
            err(f"{bs} is absent from the business model")
        elif not biz_svcs[bs.lower()].startswith(bs) or name not in biz_svcs[bs.lower()]:
            err(f"{bs} business-model name {biz_svcs[bs.lower()]!r} does not match §6 {name!r}")
    if "bs-11" in biz_svcs or bs_rel.get("bs-11") is not None:
        err("deferred BS-11 must be absent from the business model and its edges")

    expected_goal_bs: dict[str, set[str]] = {gid: set() for gid, _ in goals.values()}
    expected_goal_caps: dict[str, set[str]] = {gid: set() for gid, _ in goals.values()}
    for bs in active_svcs:
        ckey = ba_svcs[bs][1].lower()
        for gkey in cap_goals.get(ckey, []):
            gid = goals[gkey][0]
            expected_goal_bs[gid].add(bs)
            expected_goal_caps[gid].add(ba_svcs[bs][1])

    goal_rows_doc = [r for r in table_rows(s3) if len(r) == 5 and re.fullmatch(r"GO-\d\d", bare(r[0]))]
    if len(goal_rows_doc) != 12:
        err(f"§3.3 has {len(goal_rows_doc)} goal rows, expected 12")
    doc_goal_ids = sorted(bare(r[0]) for r in goal_rows_doc)
    if doc_goal_ids != sorted(gid for gid, _ in goals.values()):
        err(f"§3.3 goal ids are {doc_goal_ids}, expected GO-01..GO-12")
    for row in goal_rows_doc:
        gid = bare(row[0])
        if gid not in expected_goal_bs:
            err(f"§3.3 unknown goal {gid}")
            continue
        want_name = goals[gid.lower()][1]
        if want_name not in row[1]:
            err(f"§3.3 {gid} name must carry the model name {want_name!r}")
        got_bs = tokens(row[2], "BS")
        if got_bs != sorted(expected_goal_bs[gid]):
            err(f"§3.3 {gid} serving services are {got_bs}, expected {sorted(expected_goal_bs[gid])}")
        got_caps = tokens(row[3], "C")
        if got_caps != sorted(expected_goal_caps[gid]):
            err(f"§3.3 {gid} capabilities are {got_caps}, expected {sorted(expected_goal_caps[gid])}")
        if "GAP" not in row[4]:
            err(f"§3.3 {gid} service metric per goal is filled without a source (must stay GAP)")

    svc_rows_doc = [r for r in table_rows(s3) if len(r) == 5 and re.fullmatch(r"BS-\d\d", bare(r[0]))]
    if len(svc_rows_doc) != 21:
        err(f"§3.4 has {len(svc_rows_doc)} service rows, expected 21 active")
    doc_svc_ids = sorted(bare(r[0]) for r in svc_rows_doc)
    if doc_svc_ids != active_svcs:
        err(f"§3.4 service ids are {doc_svc_ids}, expected {active_svcs}")
    for row in svc_rows_doc:
        bs = bare(row[0])
        if bs not in ba_svcs:
            err(f"§3.4 unknown service {bs}")
            continue
        name, cid = ba_svcs[bs]
        if bs == "BS-11":
            err("§3.4 must not carry the deferred BS-11")
        if name not in row[1]:
            err(f"§3.4 {bs} name does not carry {name!r}")
        if bare(row[2]) != cid:
            err(f"§3.4 {bs} capability is {bare(row[2])}, expected {cid}")
        want_goals = sorted(goals[g][0] for g in cap_goals.get(cid.lower(), []))
        got_goals = tokens(row[3], "GO")
        if got_goals != want_goals:
            err(f"§3.4 {bs} goals are {got_goals}, expected {want_goals}")
        if not row[4].strip():
            err(f"§3.4 {bs} source cell is empty")

    total_links = sum(len(v) for v in expected_goal_bs.values())
    if total_links != 37:
        err(f"derived goal<->service links are {total_links}, expected 37")
    for gid, svcs in expected_goal_bs.items():
        if not svcs:
            err(f"goal {gid} has no serving business service")
    for bs in active_svcs:
        if not any(bs in svcs for svcs in expected_goal_bs.values()):
            err(f"service {bs} serves no goal")
    if "BS-11" not in s3:
        err("§3 does not record BS-11 as deferred/excluded")
    for needle in ("37 goal↔service links", "service metric per goal", "not yet authored",
                   "no direct", "none is invented", "KPI-GAP-07", "KPI-GAP-08",
                   "slide 49", "P-BA-05", "00-decisions/02", "BUSINESS-ARCHITECTURE.md` §6",
                   "business_hld.archimate.json", "conveyor-target.archimate.json",
                   "no new model element, edge, view"):
        if needle not in s3 and needle not in " ".join(s3.split()):
            err(f"§3 does not carry {needle!r}")

    # ---- gap register and verification ----
    gap_rows = [r for r in table_rows(s4) if r and bare(r[0]) in GAPS]
    if sorted(bare(r[0]) for r in gap_rows) != GAPS:
        err(f"§4 gap register rows are {sorted(bare(r[0]) for r in gap_rows)}, expected {GAPS}")
    for scenario in ("KPI.1", "KPI.2", "KPI.3"):
        if f"arch_kpi_heatmap_view.sh {scenario}" not in s4:
            err(f"§4 verification does not name arch_kpi_heatmap_view.sh {scenario}")
    for needle in ("check_kpi_heatmap_view.py", "check_package.py", "check_model.py", "check_business_model.py"):
        if needle not in s4:
            err(f"§4 verification does not name {needle}")

    # ---- cited files resolve ----
    for rel in (
        "DECISION-REGISTER.md", "BUSINESS-ARCHITECTURE.md", "TRACEABILITY.md",
        "03-sources/06-framework-application.md",
        "03-sources/01-deck-togaf-adm-non-agentic.md",
        "03-sources/02-deck-adm-applied-architecture-capability.md",
        "03-sources/03-articles-digest.md",
        "00-decisions/02-capability-catalogue-decision.md",
        "00-decisions/03-data-architecture-evolution.md",
        "01-prior/02-strategy-motivation-analysis.md",
        "05-model/README.md", "05-model/OUT-CATALOGUE.md", "05-model/STRATEGY-ARTEFACTS.md",
        "05-model/VIEWPOINTS.md", "05-model/KPI-HEATMAP-VIEW.md",
    ):
        if not (PACKAGE / rel).is_file():
            err(f"cited package source does not exist: {rel}")
    for rel in (MODEL_REL, BIZ_MODEL_REL):
        if not (ROOT / rel).is_file():
            err(f"cited model does not exist: {rel}")

    # ---- no legacy principle ids in the authored page ----
    for match in LEGACY_PRINCIPLE_RE.finditer(text):
        err(f"legacy principle id token {match.group(0)!r} appears in the authored page")

    if errors:
        print(f"FAIL: {len(errors)} error(s) in {path.name}")
        for e in errors[:100]:
            print(f"  - {e}")
        if len(errors) > 100:
            print(f"  ... and {len(errors) - 100} more")
        return 1

    print(
        "PASS: KPI-HEATMAP-VIEW.md authors the architecture KPI set (KPI.1: 1 objective, "
        "8 critical success factors, 7 example indicators, 5 grounded measures, all targets "
        "GAP), the capability heat-map criteria (KPI.2: cost / strategic importance / maturity "
        "+ 4 articles §5 criteria, 9 required-data items) and the Goal/Objective/Service view "
        "(KPI.3: 12 goals, 21 active services, 37 derived links, service metric per goal GAP); "
        "8 KPI-GAP rows; model counts at or above 143/217/4 and 164/318/5"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
