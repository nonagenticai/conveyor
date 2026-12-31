#!/usr/bin/env python3
"""conveyor#3120 — live check: every live review whose record cites a retired principle id
has a written report and a GitHub issue, and nothing marked corrected still cites one.

`p_series_refactor_reports.sh` reads committed files only, so it cannot see a citation that is
still published. This check reads the live rows and compares them with `reports.json`.

    P_SERIES_PSQL='psql -XqAt -d conveyor' python3 -I scripts/ci/p_series_live_check.py --tenant <uuid>
    python3 -I scripts/ci/p_series_live_check.py --snapshot rows.json --issues issues.json
    python3 -I scripts/ci/p_series_live_check.py --self-test

`P_SERIES_PSQL` is a command that reads SQL on stdin; it runs one SELECT in a READ ONLY
transaction. Issue bodies are read with `gh issue view`. Nothing is written anywhere.

What is read: the reviews, and for every project with a review on a live contract the live
contracts, the entries of approved artefacts and the active published documents.

What counts as a citation (the crosswalk is `docs/architecture/principles/catalogue.v5.json`):
  - P1-P11 next to `§3` or the word "principle", and every id in a "Principles applied" list;
  - P1-P11 followed by the principle's own wording (`WORDING` below);
  - an id listed with a section or a decision, such as `§10.1, P1` or `P10, D40`;
  - `(P4)` to `(P11)` in brackets, or a bracketed list with one of them;
  - an id after "per" or "bypass", before "holds", or `card (P2)`;
  - an entry named `P<n> ...` in an artefact whose title contains "principle".
Any other bracketed `(P1)` to `(P3)` is not checked: in most documents those are priorities.
A match that is not a citation is listed with its text and reason in
`live-citation-exclusions.json`; an unlisted match fails the check until it is corrected or
listed. While the report's issue is open, its citations are counted but do not fail the check.

Exit: 0 all covered; 1 a gap, or nothing could be read; 2 usage.
"""

from __future__ import annotations

import argparse
import copy
import json
import os
import re
import shlex
import subprocess
import sys
import uuid
from pathlib import Path

BASE = "docs/evidence/architecture-preliminary/p-series-refactor"
REPORTS = f"{BASE}/reports.json"
EXCLUSIONS = f"{BASE}/live-citation-exclusions.json"
CATALOGUE = "docs/architecture/principles/catalogue.v5.json"

PID = r"P(?:1[01]|[1-9])(?![\w-]|\.\w)"
SEP = r"\s*(?:,|/|–|-|and)\s*"
IDS = rf"(?P<ids>{PID}(?:{SEP}{PID})*)"
WORDING = {
    1: r"one record|draft and published row",
    2: r"(?:the )?decision ladder|rule →",
    3: r"card, action|no work without|no transition without",
    4: r"(?:the )?(?:executor|publisher)|no self-approval|exclusion",
    5: r"(?:measurement|replay)",
    6: r"meta-jobs?|ordinary jobs?",
    7: r"builds itself",
    8: r"fail(?:s|ing)? closed",
    9: r"model calls?|every (?:model |inference )?call|scan before",
    10: r"no speculative",
    11: r"tenant (?:config|policy)|approval depth|polic(?:y|ies)",
}
WORDED = "|".join(
    rf"P{n}(?=(?:\*\*)?(?::| —| -)? (?i:{words}))" for n, words in WORDING.items()
)
PATTERNS = [
    re.compile(pattern)
    for pattern in (
        rf"(?:§ ?3\b(?!\.)|\b[Pp]rinciples?\b)[^.|\n]{{0,25}}?\b{IDS}",
        rf"\((?=[^)]*P(?:1[01]|[4-9])\b)(?:per )?{IDS}\)",
        rf"§ ?\d[\d.]*(?:[–-]§? ?[\d.]+)?, {IDS}",
        rf"\b{IDS}, (?:§ ?|D)\d",
        rf"\b{IDS} holds\b",
        rf"\b(?:per|bypass) {IDS}",
        r"\bcard \((?P<ids>P[23])\)",
        rf"\b(?P<ids>{WORDED})",
    )
]
# A "Principles applied" list runs to the next paragraph; a table directly below belongs to it.
APPLIED = re.compile(r"[Pp]rinciples applied(?:(?!\n\s*\n(?!\s*\|)|\n#).)*", re.S)
LISTED = re.compile(rf"\b{IDS}")
NAMED = re.compile(r"^[^\w\n]*(?P<ids>P(?:1[01]|[1-9])) [A-Z]", re.M)

SQL = """
BEGIN READ ONLY;
SELECT set_config('app.current_tenant', '{tenant}', true) IS NOT NULL;
WITH review AS (
  SELECT r.id, r.level, r.project_id, p.key AS project, c.status AS contract_status
    FROM architecture_compliance_review r
    JOIN architecture_contract c ON c.id = r.contract_id AND c.tenant_id = r.tenant_id
    JOIN project p ON p.id = r.project_id AND p.tenant_id = r.tenant_id
   WHERE r.tenant_id = '{tenant}'
), scope AS (SELECT DISTINCT project_id, project FROM review WHERE contract_status = 'live'),
line AS (
  SELECT 'contract' AS kind, c.id, s.project, c.title, c.body::text AS text
    FROM architecture_contract c JOIN scope s USING (project_id)
   WHERE c.tenant_id = '{tenant}' AND c.status = 'live'
  UNION ALL
  SELECT 'artefact', a.id, s.project, a.title,
         concat_ws(chr(10), e.axis_a, e.axis_b, e.value->>'name', e.value::text)
    FROM architecture_artifact a JOIN scope s USING (project_id)
    JOIN architecture_artifact_entry e ON e.artifact_id = a.id AND e.tenant_id = a.tenant_id
   WHERE a.tenant_id = '{tenant}' AND a.status = 'approved'
  UNION ALL
  SELECT 'document', d.id, s.project, d.title, d.body
    FROM document d JOIN scope s USING (project_id)
   WHERE d.tenant_id = '{tenant}' AND d.status = 'active' AND d.published_at IS NOT NULL
)
SELECT jsonb_build_object(
  'reviews', (SELECT coalesce(jsonb_agg(review), '[]') FROM review),
  'rows', (SELECT coalesce(jsonb_agg(line), '[]') FROM line WHERE text ~ '[[:<:]]P[1-9]'));
COMMIT;
"""


def parse_live(output: str) -> dict:
    lines = [line for line in output.splitlines() if line.startswith("{")]
    if len(lines) != 1:
        raise RuntimeError("the live read returned no result")
    return json.loads(lines[0])


def read_live(tenant: str) -> dict:
    command = os.environ.get("P_SERIES_PSQL")
    if not command:
        raise RuntimeError("P_SERIES_PSQL is not set, so the live rows cannot be read")
    done = subprocess.run(
        shlex.split(command), input=SQL.format(tenant=tenant), capture_output=True, text=True
    )
    if done.returncode != 0 or "ERROR" in done.stderr:
        raise RuntimeError(f"the live read failed: {done.stderr.strip()[-400:]}")
    return parse_live(done.stdout)


def read_issues(numbers: list[int]) -> dict:
    issues = {}
    for number in numbers:
        done = subprocess.run(
            ["gh", "issue", "view", str(number), "--json", "number,state,body"],
            capture_output=True,
            text=True,
        )
        if done.returncode == 0:
            issues[str(number)] = json.loads(done.stdout)
    return issues


def expand(ids: str) -> list[str]:
    """`P1–P11` and `P1, P2` as a sorted list of ids."""
    found: set[int] = set()
    for low, high in re.findall(r"P(\d+)(?:\s*[–-]\s*P(\d+))?", ids):
        found.update(range(int(low), int(high or low) + 1))
    return [f"P{n}" for n in sorted(found)]


def excluded_spans(row_id: str, text: str, exclusions: list[dict]) -> list[tuple[int, int]]:
    """Where the excluded texts of this row stand; the whitespace between words may differ."""
    return [
        found.span()
        for e in exclusions
        if e["row"] == row_id
        for found in re.finditer(r"\s+".join(map(re.escape, e["text"].split())), text)
    ]


def citations(row: dict, exclusions: list[dict]) -> list[tuple[str, str]]:
    """(retired ids, surrounding text) for every citation in one row that is not excluded."""
    # Bodies stored as JSON text keep dashes, section signs and line ends escaped.
    text = re.sub(r"\\+u([0-9a-fA-F]{4})", lambda m: chr(int(m.group(1), 16)), row["text"] or "")
    text = re.sub(r"\\+n", "\n", text)
    matches = [m for pattern in PATTERNS for m in pattern.finditer(text)]
    for applied in APPLIED.finditer(text):
        matches += LISTED.finditer(text, *applied.span())
    if row["kind"] == "artefact" and "principle" in row["title"].lower():
        matches += NAMED.finditer(text)
    skip = excluded_spans(row["id"], text, exclusions)
    found: dict[tuple[str, str], None] = {}
    end = 0
    # Several patterns can find the same id: the longest list from the first id wins.
    for match in sorted(matches, key=lambda m: (m.start("ids"), -m.end("ids"))):
        start, stop = match.span("ids")
        if start < end:
            continue
        end = stop
        # An exclusion covers an id only when its text contains part of that id.
        if any(low < stop and start < high for low, high in skip):
            continue
        around = " ".join(text[max(0, start - 60) : stop + 60].split())
        found[(", ".join(expand(match.group("ids"))), around)] = None
    return list(found)


def problems(live, reports, crosswalk, issues, exclusions, report_exists, carried=None):
    """Every gap as one line; `carried` collects the citations an open issue still carries."""
    out: list[str] = []
    reviews = {r["id"]: r for r in live.get("reviews", [])}
    current = {r["project"]: r for r in reviews.values() if r["contract_status"] == "live"}
    expected = {r["project"]: r for r in reports.get("reports", [])}
    if not reviews:
        return ["0 live reviews were read"]
    if not expected:
        return ["reports.json lists no report"]
    for project, report in sorted(expected.items()):
        name, number = report["review_id"], report.get("opened_issue")
        if name not in reviews:
            out.append(f"{project}: reported review {name} does not exist live")
        if not report_exists(report.get("report") or ""):
            out.append(f"{project}: the report file {report.get('report')!r} is missing")
        group = crosswalk.get(report.get("stale_namespace"), {})
        for old in report.get("stale_ids", []):
            if not group.get(old) or report.get("replacements", {}).get(old) != group[old]:
                out.append(f"{project}: {old} has no matching replacement in the crosswalk")
        issue = issues.get(str(number))
        if issue is None:
            out.append(f"{project}: issue #{number} could not be read")
        elif name not in (issue.get("body") or ""):
            out.append(f"{project}: issue #{number} does not name review {name}")
    for row in live.get("rows", []):
        found = citations(row, exclusions)
        if not found:
            continue
        project = row["project"]
        if project not in expected:
            review = current.get(project, {}).get("id", "?")
            verdict = f"review {review} has no report and no issue"
        else:
            number = expected[project].get("opened_issue")
            if (issues.get(str(number)) or {}).get("state") != "CLOSED":
                if carried is not None:
                    carried += [(project, number)] * len(found)
                continue  # the open issue still carries the correction
            verdict = f"issue #{number} is closed but this text is not corrected"
        for ids, around in found:
            out.append(
                f"{project}: {row['kind']} {row['id']} ({row['title']}) cites {ids}: "
                f"{verdict} — “{around}”"
            )
    return out


def self_test() -> int:
    row = {"kind": "document", "id": "d1", "project": "A", "title": "Design", "text": ""}
    live = {
        "reviews": [
            {"id": "rev-a", "project": "A", "level": "compliant", "contract_status": "live"},
            {"id": "rev-b", "project": "B", "level": "compliant", "contract_status": "live"},
        ],
        "rows": [],
    }
    report = {
        "project": "A",
        "review_id": "rev-a",
        "report": "a.md",
        "opened_issue": 1,
        "stale_namespace": "spec_v2_s3",
        "stale_ids": ["P4"],
        "replacements": {"P4": "AP-03"},
    }
    reports = {"reports": [report]}
    crosswalk = {"spec_v2_s3": {"P4": "AP-03"}}
    issues = {"1": {"number": 1, "state": "CLOSED", "body": "review rev-a"}}
    # The citations below are assembled, so that this file itself cites no retired id.
    one, four, ten = "P" + "1", "P" + "4", "P" + "10"
    span = f"{one}–P" + "11"
    failures: list[str] = []

    def run(change=None, files=("a.md",), exclusions=()):
        data = copy.deepcopy([live, reports, crosswalk, issues])
        if change:
            change(*data)
        return problems(*data, list(exclusions), lambda path: path in files)

    def expect(name, result, needle):
        if needle is None and result:
            failures.append(f"{name}: expected no problem, got {result}")
        elif needle is not None and not any(needle in line for line in result):
            failures.append(f"{name}: expected {needle!r}, got {result}")

    def cite(project, text, **more):
        added = {**row, "project": project, "text": text, **more}
        return lambda data, *_: data["rows"].append(added)

    def reopened(*data):
        cite("A", "never merges (P4).")(*data)
        data[3]["1"]["state"] = "OPEN"

    expect("clean record", run(), None)
    expect("no reviews", run(lambda data, *_: data.update(reviews=[])), "0 live reviews")
    expect("review gone", run(lambda data, *_: data["reviews"].pop(0)), "does not exist live")
    expect("report removed", run(files=()), "is missing")
    expect("issue missing", run(lambda *d: d[3].clear()), "could not be read")
    expect("other review", run(lambda *d: d[3]["1"].update(body="rev-z")), "does not name review")
    expect(
        "wrong replacement",
        run(lambda *d: d[1]["reports"][0]["replacements"].update(P4="AP-09")),
        "no matching replacement",
    )
    expect("new citation", run(cite("B", f"SPEC §3 ({span})")), "has no report")
    expect("corrected record still cites", run(cite("A", "never merges (P4).")), "is closed but")
    expect("an open issue carries the citation", run(reopened), None)
    for text in (
        f"{four} executor never approves",
        f"{ten}: no speculative aggregate",
        f"Principles applied: {one} one record",
        f"\\u00a73 {span}".replace("–", "\\u2013"),
        "(per P8)",
        f"stored twice ({one}, {ten})",
        f"no transition ({'P' + '9'} / {ten})",
        f"no second store (§10.1, {one}).",
        f"| tenant rows | {one}, §10.1 |",
        f"not defended ({ten}, D40)",
        f"{'P' + '2'} rule → laya",
        f"{'P' + '9'} scan before publication",
        f"refused, 409 per {four}",
        "cannot transition a card (P2).",
        f"**Principles applied.** kept short; {ten} (no portfolio row)",
        f"**Principles applied.**\n\n| Principle | Use |\n|---|---|\n| {'P' + '3'} / {four} | x |",
        f"{four} holds",
    ):
        expect(f"citation {text!r}", run(cite("B", text)), "has no report")
    for text in (
        "scenario P4.1 passes",
        "severity (P1)",
        "parts (P1–P3)",
        "§3.2 P4 part",
        "half of P7",
        "AP-04",
        "scenarios P1–P8 / P9",
        "a card, then (P1)",
        f"**Principles applied.** none\n\nParts {one} and P2 follow.",
    ):
        expect(f"not a citation {text!r}", run(cite("B", text)), None)
    entry = cite("B", "x\nP4 Publication is a decision", kind="artefact", title="Principle map")
    expect("principle artefact entry", run(entry), "has no report")
    skip = [{"row": "d1", "text": "never merges (P4)", "reason": "test"}]
    expect("excluded text", run(cite("B", "never merges (P4)."), exclusions=skip), None)
    expect(
        "an exclusion covers only its text",
        run(cite("B", "refuses the merge (P8)."), exclusions=skip),
        "has no report",
    )
    near = cite("B", "never merges (P4). It refuses (P8).")
    expect("an exclusion hides no neighbour", run(near, exclusions=skip), "cites P8")
    both = [*skip, {"row": "d1", "text": "refuses (P8)", "reason": "test"}]
    expect("two exclusions in one row", run(near, exclusions=both), None)
    once = [f"{four} executor never approves", f"Principles applied: {one} one record"]
    for text in once:
        if len(citations({**row, "text": text}, [])) != 1:
            failures.append(f"{text!r} is not counted exactly once")
    carried: list = []
    data = copy.deepcopy([live, reports, crosswalk, issues])
    reopened(*data)
    problems(*data, [], lambda path: True, carried)
    if carried != [("A", 1)]:
        failures.append(f"the citations an open issue carries are miscounted: {carried}")
    if expand("P1–P3, P7") != ["P1", "P2", "P3", "P7"]:
        failures.append("expand reads a range wrongly")
    for line in failures:
        print(f"FAIL: self-test — {line}", file=sys.stderr)
    if not failures:
        print("ok: self-test — a clean record passes and each broken copy is refused")
    return 1 if failures else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=(__doc__ or "").split("\n\n")[0])
    parser.add_argument("--tenant", type=uuid.UUID)
    parser.add_argument("--snapshot", type=Path, help="read live rows from this file instead")
    parser.add_argument("--issues", type=Path, help="read GitHub issues from this file instead")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if not args.tenant and not args.snapshot:
        parser.error("--tenant or --snapshot is required")
    root = Path(__file__).resolve().parents[2]

    def load(path: str) -> dict:
        return json.loads((root / path).read_text(encoding="utf-8"))

    try:
        reports, exclusions = load(REPORTS), load(EXCLUSIONS)["exclusions"]
        if any(not (e.get("row") and e.get("text") and e.get("reason")) for e in exclusions):
            raise RuntimeError("an exclusion has no row, no text or no reason")
        if args.snapshot:
            live = json.loads(args.snapshot.read_text(encoding="utf-8"))
        else:
            live = read_live(str(args.tenant))
        if args.issues:
            issues = json.loads(args.issues.read_text(encoding="utf-8"))
        else:
            numbers = [r["opened_issue"] for r in reports["reports"] if r.get("opened_issue")]
            issues = read_issues(numbers)
        crosswalk = load(CATALOGUE)["crosswalk"]
    except (RuntimeError, OSError, ValueError, KeyError) as error:
        print(f"FAIL: {error}", file=sys.stderr)
        return 1
    carried: list = []
    found = problems(
        live, reports, crosswalk, issues, exclusions,
        lambda path: bool(path) and (root / path).is_file(), carried,
    )
    on_live = sum(r["contract_status"] == "live" for r in live.get("reviews", []))
    print(
        f"read {len(live.get('reviews', []))} reviews, {on_live} on a live contract; "
        f"{len(reports['reports'])} reports"
    )
    waiting = sorted({number for _, number in carried})
    print(
        f"{len(carried)} citations not reported because their issue is still open"
        + (f": {', '.join(f'#{number}' for number in waiting)}" if waiting else "")
    )
    for line in found:
        print(f"FAIL: {line}")
    if not found:
        print("ok: every live citation of a retired principle id has a report and an issue")
    return 1 if found else 0


if __name__ == "__main__":
    raise SystemExit(main())
