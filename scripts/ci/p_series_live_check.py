#!/usr/bin/env python3
"""conveyor#3120 — live check: no live record cites a retired principle id.

Every live review whose record cited one also needs its written report and its GitHub issue.

    export P_SERIES_PSQL='psql -XqAt -d conveyor'
    python3 -I scripts/ci/p_series_live_check.py --tenant <uuid>
    python3 -I scripts/ci/p_series_live_check.py --pack docs/design [--issues issues.json]
    python3 -I scripts/ci/p_series_live_check.py --snapshot rows.json --issues issues.json

`P_SERIES_PSQL` is a command that reads SQL on stdin; it runs one SELECT in a READ ONLY
transaction. `--pack` reads the published design pack instead, so it needs no database; the pack
holds no model elements, and its contracts carry no purpose and no scope. Issue bodies are read
with `gh issue view`. Nothing is written anywhere.
`scripts/ci/tests/test_principle_citations.py` tests the rules below.

What is read, for every project of the tenant: the reviews, the live contracts, the approved
artefacts with their entries, the active published documents and the model elements.

What counts as a citation (the crosswalk is `docs/architecture/principles/catalogue.v5.json`):
  - P1-P13 next to `§3` or the word "principle", and every id in a "Principles applied" list;
  - every id under a heading about principles, and in an artefact or document whose title is
    about principles;
  - an id that starts a sentence in a paragraph about "principles";
  - P1-P11 followed by the principle's own wording (`WORDING` below);
  - an id listed with a section or a decision, such as `§10.1, P1`, `P10, D40` or `D31, P6`;
  - `(P4)` to `(P13)` in brackets, or a bracketed list with one of them;
  - `(P1)` to `(P3)` in brackets when the same text cites another principle id;
  - an id after "per" or "bypass", before "holds", or `card (P2)`;
  - a model element of the kind principle named `P<n> ...`;
  - every `DP-<n>` and `P-0<n>`.
Any other id is not checked: most are priorities, severities or parts of a plan. `--mentions`
prints them, so that a person can look; a green result says nothing about them.

What does not count:
  - a text that says the id is retired, and the catalogue row that holds the crosswalk;
  - history: the words of a superseded contract, quoted unchanged by a text that names that
    contract's id. A superseded row keeps its words, so a corrected quotation would be false.
    These are counted and printed, not reported;
  - a match listed with its text and reason in `live-citation-exclusions.json`.
While the report's issue is open, its citations are counted but do not fail the check.

Exit: 0 all covered; 1 a gap, or nothing could be read; 2 usage.
"""

from __future__ import annotations

import argparse
import html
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

PID = r"P(?:1[0-3]|[1-9])(?![\w-]|\.\w)"
OLD = r"(?:DP-(?:1[0-3]|[1-9])|P-0[1-6])(?![\w-]|\.\w)"
SEP = r"\s*(?:,|/|–|-|…|and)\s*"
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
WORDED = "|".join(rf"P{n}(?=(?:\*\*)?(?::| —| -)? (?i:{words}))" for n, words in WORDING.items())
PATTERNS = [
    re.compile(pattern)
    for pattern in (
        rf"(?:§ ?3\b(?!\.)|\b[Pp]rinciples?\b)[^.|\n]{{0,25}}?\b{IDS}",
        rf"\((?=[^)]*P(?:1[0-3]|[4-9])\b)(?:per )?{IDS}\)",
        rf"§ ?\d[\d.]*(?:[–-]§? ?[\d.]+)?, {IDS}",
        rf"\b{IDS}, (?:§ ?|D)\d",
        rf"\bD\d+, {IDS}",
        rf"\b{IDS} holds\b",
        rf"\b(?:per|bypass) {IDS}",
        r"\bcard \((?P<ids>P[23])\)",
        rf"\b(?P<ids>{WORDED})",
        rf"(?<![\w-])(?P<ids>{OLD})",
    )
]
# A "Principles applied" list runs to the next paragraph; a table directly below belongs to it.
APPLIED = re.compile(r"[Pp]rinciples applied(?:(?!\n\s*\n(?!\s*\|)|\n#).)*", re.S)
LISTED = re.compile(rf"\b{IDS}")
NAMED = re.compile(r"^[^\w\n]*(?P<ids>P(?:1[0-3]|[1-9])) [A-Z]", re.M)
# The text below a heading about principles, up to the next heading.
SECTION = re.compile(
    r"^#{1,6} [^\n]*\bprinciples?\b[^\n]*\n(?:(?!#{1,6} ).*(?:\n|\Z))*", re.M | re.I
)
PARAGRAPH = re.compile(r"(?:[^\n]+(?:\n|\Z))+")
OPENS = re.compile(rf"(?<=[.;:] ){IDS} [a-z]")
LOW = re.compile(r"\((?P<ids>P[1-3])\)")
# An id directly after "retired" is named as retired; "an unused one is retired (<id>)" cites it.
RETIRED = re.compile(
    r"\b(?:retired|re-versioned from) "
    r"(?:(?:SPEC\S*|PF-1|v4|the|old|retired|§ ?3|principles?|ids?) )*$"
)
TITLE = re.compile(r"(?<![\w-])principles?\b", re.I)
MENTION = re.compile(rf"(?<![\w.#/-])(?:{PID}|{OLD})")

SQL = """
BEGIN READ ONLY;
SELECT set_config('app.current_tenant', '{tenant}', true) IS NOT NULL;
WITH place AS (SELECT id AS project_id, key AS project FROM project WHERE tenant_id = '{tenant}'),
review AS (
  SELECT r.id, r.level, r.project_id, s.project, c.status AS contract_status,
         concat_ws(chr(10), r.findings::text, r.evidence::text, r.outcome::text) AS text
    FROM architecture_compliance_review r
    JOIN architecture_contract c ON c.id = r.contract_id AND c.tenant_id = r.tenant_id
    JOIN place s ON s.project_id = r.project_id
   WHERE r.tenant_id = '{tenant}'
), line AS (
  SELECT 'review' AS kind, r.id, r.project, 'compliance review' AS title, r.text FROM review r
  UNION ALL
  SELECT 'contract', c.id, s.project, c.title,
         concat_ws(chr(10), c.title, c.purpose, c.scope, c.body::text)
    FROM architecture_contract c LEFT JOIN place s USING (project_id)
   WHERE c.tenant_id = '{tenant}' AND c.status = 'live'
  UNION ALL
  SELECT 'artefact', a.id, s.project, a.title,
         concat_ws(chr(10), a.title, a.purpose, a.scope, a.change_initiative)
    FROM architecture_artifact a LEFT JOIN place s USING (project_id)
   WHERE a.tenant_id = '{tenant}' AND a.status = 'approved'
  UNION ALL
  SELECT 'artefact', a.id, s.project, a.title,
         concat_ws(chr(10), e.axis_a, e.axis_b, e.value->>'name', e.value::text)
    FROM architecture_artifact a LEFT JOIN place s USING (project_id)
    JOIN architecture_artifact_entry e ON e.artifact_id = a.id AND e.tenant_id = a.tenant_id
   WHERE a.tenant_id = '{tenant}' AND a.status = 'approved'
  UNION ALL
  SELECT 'document', d.id, s.project, d.title, d.body
    FROM document d LEFT JOIN place s USING (project_id)
   WHERE d.tenant_id = '{tenant}' AND d.status = 'active' AND d.published_at IS NOT NULL
  UNION ALL
  SELECT 'model ' || e.kind, e.id, s.project, m.title, concat_ws(chr(10), e.name, e.documentation)
    FROM model_element e JOIN model m ON m.id = e.model_id AND m.tenant_id = e.tenant_id
    LEFT JOIN place s ON s.project_id = m.project_id
   WHERE e.tenant_id = '{tenant}'
)
SELECT jsonb_build_object(
  'reviews', (SELECT coalesce(jsonb_agg(to_jsonb(review) - 'text'), '[]') FROM review),
  'rows', (SELECT coalesce(jsonb_agg(line), '[]') FROM line WHERE text ~ '[[:<:]]D?P-?[0-9]'),
  'superseded', (SELECT coalesce(jsonb_agg(jsonb_build_object('id', id, 'body', body)), '[]')
                   FROM architecture_contract
                  WHERE tenant_id = '{tenant}' AND status = 'superseded'
                    AND body::text ~ '[[:<:]]D?P-?[0-9]'));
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


def page_text(page: str) -> str:
    """The body of one published page as plain lines: headings keep their `#`, cells a `|`."""
    body = page.partition('<main class="doc-body">')[2].partition("</main>")[0]
    body = re.sub(r'<dl class="output-provenance".*?</dl>', "", body, flags=re.S)
    body = re.sub(r"<h([1-6])[^>]*>", lambda m: "\n\n" + "#" * int(m.group(1)) + " ", body)
    body = re.sub(r"</h[1-6]>", "\n", body)
    body = re.sub(r"</t[dh]>\s*<t[dh][^>]*>", " | ", body)
    body = re.sub(r"<tr[^>]*>|</tr>", "\n|", body)
    body = re.sub(r"<(?:p|li|ul|ol|pre|table|blockquote)[^>]*>", "\n\n", body)
    return html.unescape(re.sub(r"<[^>]+>", "", body))


def read_pack(design: Path) -> dict:
    """The same rows from the published design pack (`data/` and `docs/` below `design`)."""
    record = json.loads((design / "data/architecture.json").read_text(encoding="utf-8"))
    programme = json.loads((design / "data/programme.json").read_text(encoding="utf-8"))
    listed = (design / "docs/outputs.js").read_text(encoding="utf-8")
    outputs = json.JSONDecoder().raw_decode(listed, listed.index("{"))[0]["outputs"]
    names = {p["id"]: p["key"] for p in programme["projects"]}
    contracts = {c["id"]: c for c in record["contracts"]}

    def join(*parts) -> str:
        return "\n".join(
            part if isinstance(part, str) else json.dumps(part, ensure_ascii=False)
            for part in parts
            if part
        )

    reviews, rows = [], []

    def add(kind, item, title, *parts):
        project = names.get(item.get("project_id"))
        row = {"kind": kind, "id": item["id"], "project": project, "title": title}
        rows.append({**row, "text": join(*parts)})

    for r in record["compliance_reviews"]:
        status = (contracts.get(r["contract_id"]) or {}).get("status")
        project = names.get(r["project_id"])
        reviews.append({"id": r["id"], "project": project, "contract_status": status})
        parts = (r.get("findings"), r.get("evidence"), r.get("outcome"))
        add("review", r, "compliance review", *parts)
    for c in record["contracts"]:
        if c["status"] == "live":
            add("contract", c, c["title"], c["title"], c["body"])
    for a in record["artifacts"]:
        if a["status"] == "approved":
            own = (a["title"], a["purpose"], a["scope"], a["change_initiative"])
            add("artefact", a, a["title"], *own)
            for e in a["entries"]:
                value = e["value"]
                name = value.get("name") if isinstance(value, dict) else None
                add("artefact", a, a["title"], e["axis_a"], e["axis_b"], name, value)
    for output in outputs:
        page = design / "docs" / Path(output["path"]).name
        if page.suffix == ".html":
            add("document", output, output["title"], page_text(page.read_text(encoding="utf-8")))
    superseded = [c for c in contracts.values() if c["status"] == "superseded"]
    return {"reviews": reviews, "rows": rows, "superseded": superseded}


def expand(ids: str) -> list[str]:
    """`P1–P11` and `P1, P2` as a sorted list of ids."""
    if not ids.startswith("P") or ids.startswith("P-"):
        return [ids]
    found: set[int] = set()
    for low, high in re.findall(r"P(\d+)(?:\s*[–…-]\s*P(\d+))?", ids):
        found.update(range(int(low), int(high or low) + 1))
    return [f"P{n}" for n in sorted(found)]


def readable(text: str) -> str:
    """Bodies stored as JSON text keep dashes, section signs, quotes and line ends escaped."""
    text = re.sub(r"\\+u([0-9a-fA-F]{4})", lambda m: chr(int(m.group(1), 16)), text)
    return re.sub(r"\\+n", "\n", re.sub(r'\\+"', '"', text))


def spans(text: str, part: str) -> list[tuple[int, int]]:
    """Where `part` stands in `text`; the whitespace between words may differ."""
    pattern = r"\s+".join(map(re.escape, part.split()))
    return [found.span() for found in re.finditer(pattern, text)] if pattern else []


def strings(value) -> list[str]:
    """Every string inside a JSON value."""
    if isinstance(value, str):
        return [value]
    inside = value.values() if isinstance(value, dict) else value if isinstance(value, list) else ()
    return [text for item in inside for text in strings(item)]


def quoted_spans(text: str, superseded: list[dict]) -> list[tuple[int, int]]:
    """Where the text quotes, unchanged, the body of a superseded contract that it names."""
    return [
        span
        for contract in superseded
        if contract["id"] in text
        for part in map(readable, strings(contract["body"]))
        if MENTION.search(part) and len(part.split()) > 5
        for span in spans(text, part)
    ]


def principle_matches(kind: str, title: str, text: str) -> list[re.Match]:
    """Every place that the rules in the module text call a citation, in any order."""
    found = [m for pattern in PATTERNS for m in pattern.finditer(text)]
    for applied in APPLIED.finditer(text):
        found += LISTED.finditer(text, *applied.span())
    if kind in ("artefact", "document") and TITLE.search(title):
        found += LISTED.finditer(text)
    if kind == "model principle":
        found += NAMED.finditer(text)
    for section in SECTION.finditer(text):
        found += LISTED.finditer(text, *section.span())
    for paragraph in PARAGRAPH.finditer(text):
        if re.search(r"\bprinciples\b", paragraph.group()):
            found += OPENS.finditer(text, *paragraph.span())

    def named_as_retired(match) -> bool:
        start = match.start("ids")
        return bool(RETIRED.search(text[max(0, start - 60) : start]))

    return [match for match in found if not named_as_retired(match)]


def citation_spans(row: dict, exclusions: list[dict], superseded=()) -> tuple[str, list[tuple]]:
    """The readable text, and (start, stop, quotes a superseded contract) per citation in it."""
    text = readable(row["text"] or "")
    quoted = quoted_spans(text, list(superseded))
    excluded = [s for e in exclusions if e["row"] == row["id"] for s in spans(text, e["text"])]
    matches = principle_matches(row["kind"], row["title"] or "", text)

    def inside(match, places) -> bool:
        # A place covers an id only when it contains part of that id.
        start, stop = match.span("ids")
        return any(low < stop and start < high for low, high in places)

    if any(not inside(m, excluded) for m in matches):
        matches += LOW.finditer(text)
    found = []
    end = 0
    # Several patterns can find the same id: the longest list from the first id wins.
    for match in sorted(matches, key=lambda m: (m.start("ids"), -m.end("ids"))):
        start, stop = match.span("ids")
        if start < end:
            continue
        end = stop
        if not inside(match, excluded):
            found.append((start, stop, inside(match, quoted)))
    return text, found


def citations(row: dict, exclusions: list[dict], superseded=(), history=None) -> list[tuple]:
    """(retired ids, surrounding text) for every citation in one row that is not excluded.

    `history` collects the citations that only quote a superseded contract.
    """
    text, places = citation_spans(row, exclusions, superseded)
    found: dict[tuple[str, str], None] = {}
    for start, stop, quote in places:
        around = " ".join(text[max(0, start - 60) : stop + 60].split())
        item = (", ".join(expand(text[start:stop])), around)
        if not quote:
            found[item] = None
        elif history is not None:
            history.append((row["id"], *item))
    return list(found)


def mentions(row: dict) -> list[str]:
    """Every other id of the row, with its surrounding text: no rule calls it a citation."""
    text = readable(row["text"] or "")
    known = [m.span("ids") for m in principle_matches(row["kind"], row["title"] or "", text)]
    return [
        " ".join(text[max(0, m.start() - 60) : m.end() + 60].split())
        for m in MENTION.finditer(text)
        if not any(low < m.end() and m.start() < high for low, high in known)
    ]


def problems(
    live, reports, crosswalk, issues, exclusions, report_exists, carried=None, history=None
):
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
        found = citations(row, exclusions, live.get("superseded", ()), history)
        if not found:
            continue
        project = row["project"]
        if project not in expected:
            review = current.get(project, {}).get("id")
            verdict = f"review {review} has no report and no issue" if review else "it has no issue"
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
    """The offline unittest classes of the architecture record. CI calls this command."""
    tests = Path(__file__).resolve().parent / "tests"
    names = ("test_principle_citations", "test_publish_programme_model", "test_strategy_artefacts",
             "test_verified_dod_rule")
    codes = [subprocess.run([sys.executable, "-I", str(tests / f"{name}.py")], check=False).returncode
             for name in names]
    return 1 if any(codes) else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=(__doc__ or "").split("\n\n")[0])
    parser.add_argument("--tenant", type=uuid.UUID)
    parser.add_argument("--snapshot", type=Path, help="read live rows from this file instead")
    parser.add_argument("--issues", type=Path, help="read GitHub issues from this file instead")
    parser.add_argument("--pack", type=Path, help="read the published pack below this folder")
    parser.add_argument("--mentions", action="store_true", help="print the ids no rule judges")
    parser.add_argument("--self-test", action="store_true", help="run the offline tests of the architecture record")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if not (args.tenant or args.snapshot or args.pack):
        parser.error("--tenant, --pack or --snapshot is required")
    root = Path(__file__).resolve().parents[2]

    def load(path: str) -> dict:
        return json.loads((root / path).read_text(encoding="utf-8"))

    try:
        reports, exclusions = load(REPORTS), load(EXCLUSIONS)["exclusions"]
        if any(not (e.get("row") and e.get("text") and e.get("reason")) for e in exclusions):
            raise RuntimeError("an exclusion has no row, no text or no reason")
        if args.snapshot:
            live = json.loads(args.snapshot.read_text(encoding="utf-8"))
        elif args.pack:
            live = read_pack(args.pack)
        else:
            live = read_live(str(args.tenant))
        if args.issues:
            issues = json.loads(args.issues.read_text(encoding="utf-8"))
        else:
            numbers = [r["opened_issue"] for r in reports["reports"] if r.get("opened_issue")]
            issues = read_issues(numbers)
        catalogue = load(CATALOGUE)
        crosswalk = catalogue["crosswalk"]
        # The catalogue itself names every retired id: it is the alias table.
        live["rows"] = [r for r in live["rows"] if r["id"] != catalogue["artifact"]["id"]]
    except (RuntimeError, OSError, ValueError, KeyError) as error:
        print(f"FAIL: {error}", file=sys.stderr)
        return 1
    carried: list = []
    history: list = []
    found = problems(
        live,
        reports,
        crosswalk,
        issues,
        exclusions,
        lambda path: bool(path) and (root / path).is_file(),
        carried,
        history,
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
    print(
        f"{len(history)} citations in {len({row for row, *_ in history})} texts only quote a "
        "superseded contract, which keeps its words"
    )
    others = [(row, text) for row in live["rows"] for text in mentions(row)]
    print(f"{len(others)} other P ids that no rule calls a citation (--mentions prints them)")
    if args.mentions:
        for row, text in others:
            print(f"mention: {row['project']}: {row['kind']} {row['id']} — “{text}”")
    for line in found:
        print(f"FAIL: {line}")
    if not found:
        print("ok: no live record cites a retired principle id outside an open issue")
    return 1 if found else 0


if __name__ == "__main__":
    raise SystemExit(main())
