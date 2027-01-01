#!/usr/bin/env python3
"""Scenario tests for the 2026-12-29 owner decisions recorded in-tree (issue #4515).

Run through the harness:
    bash scripts/ci/tests/owner_decisions_2026_12_29.sh ODR29.1
    ...
    bash scripts/ci/tests/owner_decisions_2026_12_29.sh all

Each scenario prints `ok: ODR29.n` on success and `FAIL: ODR29.n` with its gaps on failure.
Offline: reads committed files only; no network, no clock, no database.
"""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
DOC = ROOT / "docs/plans/architecture/owner-decisions-2026-12-29.md"
DOC_27 = ROOT / "docs/plans/architecture/owner-decisions-2026-12-27.md"
HARNESS = ROOT / "scripts/ci/tests/owner_decisions_2026_12_29.sh"
TESTMOD = ROOT / "scripts/ci/tests/test_owner_decisions_2026_12_29.py"
WIRING = ROOT / "scripts/ci/tests/ci_wiring.sh"
HARNESS_27 = ROOT / "scripts/ci/tests/owner_decisions_record.sh"
SCENARIOS = ["ODR29.1", "ODR29.2", "ODR29.3", "ODR29.4"]

SESSION_KEYS = ["C1 authorship", "C6 task model", "A4 acceptance", "Tranche 0", "Drill repository"]
DECISION_KEYS = [f"D{n}" for n in range(1, 17)]


def ok(condition: bool, message: str, gaps: list[str]) -> None:
    if not condition:
        gaps.append(message)


def front_matter(text: str) -> dict[str, str]:
    """The YAML-ish front-matter block of the document: `key: value` lines."""
    m = re.match(r"\A---\n(.*?)\n---\n", text, re.S)
    if not m:
        return {}
    fields: dict[str, str] = {}
    for line in m.group(1).splitlines():
        if ":" in line and not line.startswith((" ", "\t")):
            key, value = line.split(":", 1)
            fields[key.strip()] = value.strip()
    return fields


def section(text: str, number: str) -> str:
    """The body of the `## <number>.` section, up to the next `## ` heading."""
    m = re.search(rf"(?ms)^## {re.escape(number)}\..*?\n(.*?)(?=^## |\Z)", text)
    return m.group(1) if m else ""


def table_rows(block: str) -> dict[str, list[str]]:
    """Rows of every markdown table in the block: first cell (unquoted) -> all cells."""
    rows: dict[str, list[str]] = {}
    for line in block.splitlines():
        line = line.strip()
        if not line.startswith("|"):
            continue
        cells = [c.strip() for c in line.strip("|").split("|")]
        if not cells or set(cells[0]) <= set("-| "):
            continue
        key = cells[0].strip("`").strip()
        if key:
            rows[key] = cells
    return rows


def scenario_1() -> list[str]:
    """The record carries its front-matter and the four 2026-12-29 session decisions."""
    gaps: list[str] = []
    ok(DOC.is_file(), f"missing {DOC.relative_to(ROOT)}", gaps)
    if not DOC.is_file():
        return gaps
    text = DOC.read_text(encoding="utf-8")
    meta = front_matter(text)
    ok(meta.get("document") == "architecture/owner-decisions-2026-12-29",
       f"front-matter document is {meta.get('document')!r}", gaps)
    ok(meta.get("status") == "current", f"front-matter status is {meta.get('status')!r}", gaps)
    ok("programme-owner" in meta.get("owner", "") and "2026-12-29" in meta.get("owner", ""),
       f"front-matter owner is {meta.get('owner')!r}", gaps)
    ok(meta.get("review_date") == "2027-01-15", f"front-matter review_date is {meta.get('review_date')!r}", gaps)
    ok(meta.get("category") == "programme-governance", f"front-matter category is {meta.get('category')!r}", gaps)
    ok(meta.get("programme") == "conveyor buildout", f"front-matter programme is {meta.get('programme')!r}", gaps)

    rows = table_rows(section(text, "1"))
    for key in SESSION_KEYS:
        ok(key in rows, f"§1 table lacks the row {key!r}", gaps)
    low = {k: " ".join(rows.get(k, [])).lower() for k in SESSION_KEYS}
    ok("prepared lane only" in low["C1 authorship"], "C1 authorship row does not say prepared lane only", gaps)
    ok("two scopes" in low["C6 task model"] and "checklist item" in low["C6 task model"]
       and "a card" in low["C6 task model"], "C6 task model row does not state the two scopes", gaps)
    ok("cr-a4-01" in low["A4 acceptance"]
       and "01a2b624-a0d3-70da-9ec6-4f81a72ea9bc" in low["A4 acceptance"],
       "A4 acceptance row lacks CR-A4-01 or decision 01a2b624-…", gaps)
    ok("authorised" in low["Tranche 0"]
       and "01a2be9d-0570-7037-8742-6b108f65d81e" in low["Tranche 0"],
       "Tranche 0 row lacks the authorisation or approval 01a2be9d-…", gaps)
    ok("unarchive" in low["Drill repository"] and "archived again after the drill" in low["Drill repository"],
       "Drill repository row lacks the unarchive decision", gaps)
    ok("no `owner`, `approved_by` or `sro` row" in text.lower(),
       "the record does not state that no owner/approved_by/SRO row is written", gaps)
    return gaps


def scenario_2() -> list[str]:
    """The record carries the tranches-0-2 full-delivery rulings D1-D12."""
    gaps: list[str] = []
    if not DOC.is_file():
        return [f"missing {DOC.relative_to(ROOT)}"]
    text = DOC.read_text(encoding="utf-8")
    rows = table_rows(section(text, "2"))
    for key in [f"D{n}" for n in range(1, 13)]:
        ok(key in rows, f"§2 table lacks the row {key}", gaps)
    low = {k: " ".join(rows.get(k, [])).lower() for k in [f"D{n}" for n in range(1, 13)]}
    ok("no n/a pass" in low["D1"], "D1 does not record the no-N/A-pass G9 semantics", gaps)
    ok("full fidelity" in low["D2"] and "3,155" in low["D2"], "D2 does not record the full-fidelity A4/WBS ruling", gaps)
    ok("lift all m* pauses" in low["D3"], "D3 does not record the M* pauses lifted", gaps)
    ok("project = one pr" in low["D4"] and "adr 0044" in low["D4"],
       "D4 does not record project = one PR (ADR 0044)", gaps)
    ok("kpi" in low["D5"], "D5 does not record the B4 KPI change", gaps)
    ok("b8" in low["D6"], "D6 does not record the B8/B1 ruling", gaps)
    ok("conveyor-approver" in low["D7"], "D7 does not record the conveyor-approver route", gaps)
    ok("od-49" in low["D8"], "D8 does not record the pending-approvals ruling (OD-49)", gaps)
    ok("bcm" in low["D9"], "D9 does not record the B5 fresh BCM reading", gaps)
    ok("53" in low["D10"], "D10 does not record the kata 53 rows", gaps)
    ok("superseded by d14" in low["D11"], "D11 does not record that D14 supersedes it", gaps)
    ok("addendum" in low["D12"] and "od-49" in low["D12"], "D12 does not record the doc-drift addendum", gaps)
    return gaps


def scenario_3() -> list[str]:
    """The record carries the v3 rulings D13-D16 and the D14 conflict as not executed."""
    gaps: list[str] = []
    if not DOC.is_file():
        return [f"missing {DOC.relative_to(ROOT)}"]
    text = DOC.read_text(encoding="utf-8")
    rows = table_rows(section(text, "3"))
    for key in ["D13", "D14", "D15", "D16"]:
        ok(key in rows, f"§3 table lacks the row {key}", gaps)
    low = {k: " ".join(rows.get(k, [])).lower() for k in ["D13", "D14", "D15", "D16"]}
    ok("full closure chain" in low["D13"], "D13 does not record the kata full closure chain", gaps)
    ok("include in scope" in low["D14"] and "25" in low["D14"],
       "D14 does not record the five extras included (tranche 0 = 25 members)", gaps)
    ok("cancel" in low["D15"], "D15 does not record the reconciliation cancel rule", gaps)
    ok("accept the baseline" in low["D16"] and "rework" in low["D16"],
       "D16 does not record the accept-baseline-and-execute ruling", gaps)
    conflict = section(text, "5").lower()
    for needle in ("od-34", "od-38", "dec-probes", "not executed", "research", "prompt-parts",
                   "process-flow-probe-2026-12-24", "openplanner-v2-demo-package-asse"):
        ok(needle in conflict, f"§5 conflict note lacks {needle!r}", gaps)
    ok("placed in tranche 0 until the owner resolves" in conflict,
       "§5 does not state the extras are not placed in tranche 0 until the owner resolves", gaps)
    for needle in ("od-50", "2013-the-researcher-tool-schemas", "for this project only",
                   "the other four extras", "| `od-50` | as its own project |"):
        ok(needle in conflict, f"§5 does not record the D14 decision for one project: lacks {needle!r}", gaps)
    ok("owner-decisions-2026-12-27.md" in text, "the record does not name owner-decisions-2026-12-27.md", gaps)
    return gaps


def scenario_4() -> list[str]:
    """The harness is offline and wired into ci_wiring.sh; the 2026-12-27 record stays green."""
    gaps: list[str] = []
    for path in (HARNESS, TESTMOD, WIRING, HARNESS_27, DOC_27):
        ok(path.is_file(), f"missing {path.relative_to(ROOT)}", gaps)
    if gaps:
        return gaps
    wiring = WIRING.read_text(encoding="utf-8")
    ok("owner_decisions_2026_12_29.sh" in wiring, "ci_wiring.sh does not invoke the harness", gaps)
    harness = HARNESS.read_text(encoding="utf-8")
    marker = "@" + "verify="
    for name in SCENARIOS:
        ok(marker + name in harness, f"harness lacks the tag for {name}", gaps)
    for token in ("curl", "wget", "ssh", "gh "):
        ok(token not in harness, f"harness is not offline: contains {token!r}", gaps)
    module = TESTMOD.read_text(encoding="utf-8")
    for token in ("urllib", "requests", "socket", "httpx", "http.client"):
        ok(not re.search(rf"(?m)^\s*(?:import|from)\s+{re.escape(token)}\b", module),
           f"test module is not offline: imports {token!r}", gaps)
    run = subprocess.run(["bash", "scripts/ci/tests/owner_decisions_record.sh", "ODREC.1"],
                         capture_output=True, text=True, cwd=str(ROOT))
    ok(run.returncode == 0 and "ok: ODREC.1" in run.stdout,
       f"owner_decisions_record.sh ODREC.1 exited {run.returncode}: {(run.stdout + run.stderr)[-200:]}", gaps)
    return gaps


SCENARIO_FUNCS = {
    "ODR29.1": scenario_1,
    "ODR29.2": scenario_2,
    "ODR29.3": scenario_3,
    "ODR29.4": scenario_4,
}


def main(argv: list[str]) -> int:
    only = argv[1] if len(argv) > 1 else "all"
    if only == "all":
        selected = SCENARIOS
    elif only in SCENARIO_FUNCS:
        selected = [only]
    else:
        print(f"usage: test_owner_decisions_2026_12_29.py [all|{'|'.join(SCENARIOS)}]", file=sys.stderr)
        return 2
    failures = 0
    for name in selected:
        gaps = SCENARIO_FUNCS[name]()
        if gaps:
            print(f"FAIL: {name}")
            for gap in gaps[:20]:
                print("  - " + gap)
            failures += 1
        else:
            print(f"ok: {name}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
