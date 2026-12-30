#!/usr/bin/env bash
# conveyor#3120 — WP-5: compliance-review refactor reports and prepared GitHub issue bodies
# (R-03: no waiver; refactor from written reports that become GitHub issues; REF.1, REF.2 and
# REF.3).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/p_series_refactor_reports.sh REF.1
#   bash scripts/ci/tests/p_series_refactor_reports.sh REF.2
#   bash scripts/ci/tests/p_series_refactor_reports.sh REF.3
# Reads committed source, evidence and docs only: no network, no clock, no database, no cargo
# compile. Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=REF.1 a written report exists for every live compliance review whose reviewed record
#                 cites a retired principle id (derived from the committed local record: reissue
#                 review records, live-record replay and rework documents); each report names the
#                 review, the stale ids and their AP-## replacements verified against the PF-1 v5
#                 crosswalk, with source citations; live DB verification is marked pending.
# @verify=REF.2 each written report has one GitHub issue opened on 2026-12-21 from its
#                 prepared body (opened with owner approval; opened_issue recorded), checked against the
#                 read-only duplicate check,
#                 carrying the mapping and stating explicitly that no waiver is granted.
# @verify=REF.3 18 prepared offline re-author payloads plus the index under
#                 docs/evidence/architecture-preliminary/p-series-refactor/re-authors/ exist, one per
#                 review, each mapped to its exact opened issue (#3299–#3316) and to crosswalk.spec_v2_s3;
#                 each payload's rewritten draft section contains no retired SPEC §3 P-id citation and
#                 uses only the crosswalk AP-## entries, keeps the immutable-record rule (new version,
#                 never in-place), stays prepared-live-pending with live DB verification pending, no
#                 review level change and no waiver; tampered payloads and wrong AP mappings fail closed.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

check_ref1() {
  # The live check of the same reports needs the live record; here only its offline self-test runs.
  if ! python3 -I scripts/ci/p_series_live_check.py --self-test; then
    fail=1
  fi
  if ! python3 -I - <<'PY'
import json
import re
from pathlib import Path

ROOT = Path.cwd()
DATA = ROOT / "docs/evidence/architecture-preliminary/p-series-refactor/reports.json"
README = ROOT / "docs/evidence/architecture-preliminary/p-series-refactor/README.md"
SNAP = ROOT / "docs/architecture/principles/catalogue.v5.json"
REPLAY = ROOT / "docs/evidence/record-w4/replay.jsonl"
BATCH_GLOB = "docs/evidence/rework/batch"

errors = []


def error(message):
    errors.append(f"REF.1 {message}")


def read(path):
    p = ROOT / path
    if not p.is_file():
        error(f"missing file: {path}")
        return ""
    return p.read_text(encoding="utf-8", errors="ignore")


def decode(text):
    t = text.replace(r"\\u00a7", "\u00a7").replace(r"\u00a7", "\u00a7")
    t = t.replace(r"\\u2013", "\u2013").replace(r"\u2013", "\u2013")
    t = re.sub(r"\\u([0-9a-fA-F]{4})", lambda m: chr(int(m.group(1), 16)), t)
    return t


# Citation patterns are assembled from pieces so the harness itself carries no legacy citation.
S2 = "SPEC" + "_V2"
SECT = chr(0xa7)
DASH = chr(0x2013)
P_ONE = "P" + str(1)
P_ELEVEN = "P" + str(11)
PAT_SCOPE = re.compile(S2 + r"(?:\.md)?\s*" + SECT + r"\s*3\s*\(?\s*" + P_ONE + r"\s*[" + DASH + r"-]\s*" + P_ELEVEN)
PAT_SECTION3 = re.compile(SECT + r"\s*3\s+P(\d{1,2})\b")
PAT_WORD_RANGE = re.compile(r"[Pp]rincip\w*\s+" + P_ONE + r"\s*[" + DASH + r"-]\s*" + P_ELEVEN)
PAT_AND = re.compile(S2 + r"(?:\.md)?\s*" + SECT + r"[0-9.]+\s+and\s+P(\d{1,2})\b")
PAT_CONFLICT = re.compile("P" + str(4) + r"\s+conflict\s+exclusion")
PAT_PAREN = re.compile(r"\(P(\d{1,2})\)")
PAT_RANGE = re.compile(
    r"(?:" + S2 + r"(?:\.md)?\s*" + SECT + r"\s*3\s*\(?\s*|" + SECT + r"\s*3\s+[Pp]rincip\w*\s+|[Pp]rincip\w*\s+)"
    + r"P(\d{1,2})\s*[" + DASH + r"-]\s*P(\d{1,2})"
)
OLD_AP = re.compile(r"(?<![-\w])AP-\d{2}\b")
OLD_DP = re.compile(r"(?<![-\w])DP-\d{1,2}\b")
OLD_PF = re.compile(r"\bPF" + r"-1\b")


def cited_ids_from_text(text):
    ids = set()
    for m in PAT_RANGE.finditer(text):
        a, b = int(m.group(1)), int(m.group(2))
        if 1 <= a <= b <= 20:
            ids.update("P" + str(i) for i in range(a, b + 1))
    for m in PAT_SECTION3.finditer(text):
        ids.add("P" + str(int(m.group(1))))
    for m in PAT_AND.finditer(text):
        ids.add("P" + str(int(m.group(1))))
    for m in PAT_CONFLICT.finditer(text):
        ids.add("P" + str(4))
    for m in PAT_PAREN.finditer(text):
        n = int(m.group(1))
        if 1 <= n <= 20:
            ids.add("P" + str(n))
    return ids


def pattern_hit(text):
    for pat in (PAT_SCOPE, PAT_SECTION3, PAT_WORD_RANGE, PAT_AND, PAT_CONFLICT):
        if pat.search(text):
            return True
    return False


data_text = read(str(DATA.relative_to(ROOT)))
if not data_text:
    for e in errors:
        print("FAIL:", e)
    raise SystemExit(1)
try:
    data = json.loads(data_text)
    snapshot = json.loads(SNAP.read_text(encoding="utf-8"))
except (json.JSONDecodeError, OSError) as exc:
    print("FAIL: REF.1 reports.json or crosswalk unreadable:", exc)
    raise SystemExit(1)

crosswalk = snapshot["crosswalk"]
spec_map = crosswalk["spec_v2_s3"]
entry_ids = {e["id"] for e in snapshot["entries"]}

if data.get("schema") != "wp5-p-series-refactor-reports/v1":
    error(f"reports.json schema is {data.get('schema')!r}")
if data.get("issue") != 3120:
    error("reports.json issue is not 3120")
if "opened" not in json.dumps(data) or "2026-12-21" not in json.dumps(data):
    error("reports.json does not record the issues opened on 2026-12-21 with owner approval")
if "live-pending" not in json.dumps(data):
    error("reports.json does not mark the reports live-pending")
if "no waiver" not in json.dumps(data).lower():
    error("reports.json does not record that no waiver is granted")
dc = data.get("duplicate_check") or {}
if "gh issue list" not in str(dc.get("method", "")).lower() or "no existing open issue" not in str(dc.get("result", "")).lower():
    error("reports.json lacks the read-only duplicate check record")

reports = data.get("reports") or []
for rep in reports:
    if not isinstance(rep.get("opened_issue"), int):
        error(f"reports.json report {rep.get('project')} lacks the opened GitHub issue number")
if not reports:
    error("reports.json carries no reports")
projects = [r.get("project") for r in reports]
if len(projects) != len(set(projects)):
    error("reports.json has duplicate projects")
review_ids = [r.get("review_id") for r in reports]
if len(review_ids) != len(set(review_ids)):
    error("reports.json has duplicate review ids")


def mapping_errors(report, mapping, ids):
    errs = []
    stale = report.get("stale_ids") or []
    reps = report.get("replacements") or {}
    if not stale:
        errs.append("stale_ids is empty")
    if set(reps) != set(stale):
        errs.append(f"replacements keys {sorted(reps)} differ from stale_ids {sorted(stale)}")
    for sid in stale:
        if sid not in mapping:
            errs.append(f"stale id {sid} is not a key of crosswalk.spec_v2_s3")
            continue
        want = mapping[sid]
        got = reps.get(sid)
        if got != want:
            errs.append(f"{sid} maps to {got!r} in the report, crosswalk says {want!r}")
        if want not in ids:
            errs.append(f"replacement {want} is not an AP-01…AP-33 entry")
    return errs


def report_text_errors(text, report):
    errs = []
    low = text.lower()
    for needle in (
        report["project"],
        report["review_id"],
        report["contract_id"],
        report["level"],
    ):
        if str(needle) not in text:
            errs.append(f"report {report['project']} does not name {needle!r}")
    for sid in report.get("stale_ids") or []:
        if sid not in text:
            errs.append(f"report {report['project']} does not name stale id {sid}")
    for ap in (report.get("replacements") or {}).values():
        if ap not in text:
            errs.append(f"report {report['project']} does not name replacement {ap}")
    if "no waiver is granted" not in low:
        errs.append(f"report {report['project']} does not state that no waiver is granted")
    if "live-pending" not in low:
        errs.append(f"report {report['project']} is not marked live-pending")
    if "prepared" not in low:
        errs.append(f"report {report['project']} is not marked prepared")
    return errs


def source_errors(root, src):
    errs = []
    rel = src.get("path", "")
    p = root / rel
    if not p.is_file():
        errs.append(f"source citation path does not exist: {rel}")
        return errs
    raw = p.read_text(encoding="utf-8", errors="ignore")
    dec = decode(raw)
    token = src.get("citation", "")
    if token and token not in dec:
        errs.append(f"source {rel} does not contain citation token {token!r}")
    nk = src.get("natural_key")
    if nk and nk not in dec:
        errs.append(f"source {rel} does not contain natural key {nk!r}")
    return errs


def stale_coverage_errors(report):
    errs = []
    expected = set()
    for src in report.get("sources") or []:
        rel = src.get("path", "")
        sp = ROOT / rel
        if not sp.is_file():
            continue
        expected |= cited_ids_from_text(decode(sp.read_text(encoding="utf-8", errors="ignore")))
    if not expected:
        errs.append("no cited stale id could be derived from the cited source text")
        return errs
    missing = sorted(expected - set(report.get("stale_ids") or []), key=lambda s: int(s[1:]))
    if missing:
        errs.append(f"stale_ids {report.get('stale_ids')} do not cover cited ids {missing}")
    return errs


def parse_json_record(path):
    text = path.read_text(encoding="utf-8", errors="ignore")
    if text.lstrip().startswith("{"):
        try:
            return json.loads(text)
        except json.JSONDecodeError:
            return None
    idx = text.find("{")
    if idx < 0:
        return None
    try:
        obj, _ = json.JSONDecoder().raw_decode(text[idx:])
        return obj
    except json.JSONDecodeError:
        return None


def review_errors(report):
    errs = []
    src = ROOT / report.get("review_source", "")
    if not src.is_file():
        errs.append(f"review source missing: {report.get('review_source')}")
    else:
        obj = parse_json_record(src)
        if obj is None:
            errs.append(f"review source is not readable JSON: {src}")
        elif "items" in obj and isinstance(obj["items"], list):
            match = [it for it in obj["items"] if isinstance(it, dict) and it.get("id") == report["review_id"]]
            if not match:
                errs.append(f"review id {report['review_id']} not found in {src.name}")
            else:
                item = match[0]
                for key in ("project_id", "contract_id", "level"):
                    if item.get(key) != report[key]:
                        errs.append(f"review record {key} mismatch: {item.get(key)!r} != {report[key]!r}")
        else:
            if obj.get("id") != report["review_id"]:
                errs.append(f"review id mismatch in {src.name}: {obj.get('id')!r}")
            for key in ("project_id", "contract_id", "level"):
                if obj.get(key) != report[key]:
                    errs.append(f"review record {key} mismatch for {report['project']}: {obj.get(key)!r} != {report[key]!r}")
    inp = ROOT / report.get("input_source", "")
    if not inp.is_file():
        errs.append(f"review input source missing: {report.get('input_source')}")
    else:
        obj = parse_json_record(inp)
        if obj is None:
            errs.append(f"review input source is not readable JSON: {inp}")
        elif "items" not in obj:
            for key in ("project_id", "contract_id", "level"):
                if obj.get(key) != report[key]:
                    errs.append(f"review input {key} mismatch for {report['project']}: {obj.get(key)!r} != {report[key]!r}")
    return errs


for report in reports:
    proj = report.get("project", "?")
    for key in ("project", "slug", "project_id", "review_id", "contract_id", "level",
                "review_source", "input_source", "report", "prepared_issue", "stale_namespace",
                "stale_ids", "replacements", "stale_citations", "sources"):
        if key not in report or report[key] in (None, "", [], {}):
            error(f"report {proj} missing field {key}")
    if report.get("stale_namespace") != "spec_v2_s3":
        error(f"report {proj} stale_namespace is {report.get('stale_namespace')!r}, expected spec_v2_s3")
    for problem in mapping_errors(report, spec_map, entry_ids):
        error(f"report {proj}: {problem}")
    rp = ROOT / report.get("report", "")
    if not rp.is_file():
        error(f"report {proj} missing written report file: {report.get('report')}")
    else:
        for problem in report_text_errors(rp.read_text(encoding="utf-8", errors="ignore"), report):
            error(problem)
    for src in report.get("sources") or []:
        for problem in source_errors(ROOT, src):
            error(f"report {proj}: {problem}")
    for problem in stale_coverage_errors(report):
        error(f"report {proj}: {problem}")
    for problem in review_errors(report):
        error(f"report {proj}: {problem}")
    if not (ROOT / report.get("prepared_issue", "")).is_file():
        error(f"report {proj} missing prepared issue body: {report.get('prepared_issue')}")

# Derivation completeness: re-scan the committed local review evidence and compare the set.
derived = set()
if REPLAY.is_file():
    for line in REPLAY.read_text(encoding="utf-8", errors="ignore").splitlines():
        try:
            obj = json.loads(line)
        except json.JSONDecodeError:
            continue
        nk = str(obj.get("natural_key", ""))
        if not (nk.startswith("artefact:") and ":statement-of-architecture-work:" in nk):
            continue
        parts = nk.split(":")
        payload = obj.get("payload") if isinstance(obj.get("payload"), dict) else {}
        body = payload.get("body") if isinstance(payload, dict) else None
        text = decode(body if isinstance(body, str) else json.dumps(obj))
        if pattern_hit(text):
            derived.add(parts[1])
batch_root = ROOT / BATCH_GLOB
if batch_root.is_dir():
    for p in sorted(batch_root.rglob("statement-of-architecture-work.md")):
        if pattern_hit(decode(p.read_text(encoding="utf-8", errors="ignore"))):
            derived.add(p.parent.name)
for rel, proj in (
    ("docs/evidence/rework/tranche-0/rework-content-T0.json", "T0"),
    ("docs/evidence/rework/SPEC-V2/post-live-readback.json", "SPEC-V2"),
):
    p = ROOT / rel
    if p.is_file() and pattern_hit(decode(p.read_text(encoding="utf-8", errors="ignore"))):
        derived.add(proj)
spec_content = ROOT / "docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json"
if spec_content.is_file() and PAT_PAREN.search(decode(spec_content.read_text(encoding="utf-8", errors="ignore"))):
    derived.add("SPEC-V2")
t12 = ROOT / "docs/evidence/rework/tranche-13/rework-content-T12.json"
if t12.is_file() and PAT_AND.search(decode(t12.read_text(encoding="utf-8", errors="ignore"))):
    derived.add("T12")
t19 = ROOT / "docs/evidence/rework/T19/reissue-contract-approve.json"
if t19.is_file() and PAT_CONFLICT.search(decode(t19.read_text(encoding="utf-8", errors="ignore"))):
    derived.add("T19")

reported = set(projects)
if derived != reported:
    error(f"derived review set {sorted(derived)} differs from reported set {sorted(reported)}")

# The committed review records do not cite the other old namespaces (old AP series,
# PF-1 v4 series, data-principle series); scope the scan honestly.
review_record_files = set()
for f in (ROOT / "docs/evidence/rework").glob("*/reissue-review-record*.json"):
    review_record_files.add(f)
for f in (ROOT / "docs/evidence/rework/batch").rglob("statement-of-architecture-work.md"):
    review_record_files.add(f)
for rel in (
    "docs/evidence/rework/tranche-0/rework-content-T0.json",
    "docs/evidence/rework/tranche-0/rework-content-SPEC-V2.json",
    "docs/evidence/rework/tranche-13/rework-content-T12.json",
    "docs/evidence/rework/SPEC-V2/post-live-readback.json",
    "docs/evidence/rework/T0/reissue-live-contracts-before.json",
    "docs/evidence/rework/T19/reissue-contract-approve.json",
    "docs/evidence/t19f/acceptance-fix/05-live-review-readback.json",
):
    cand = ROOT / rel
    if cand.is_file():
        review_record_files.add(cand)
if REPLAY.is_file():
    review_record_files.add(REPLAY)
for f in (ROOT / "docs/evidence/live-contract-reviews/20261204T180500Z").glob("*.txt"):
    review_record_files.add(f)
for f in sorted(review_record_files):
    text = decode(f.read_text(encoding="utf-8", errors="ignore"))
    for label, pat in (("old AP-##", OLD_AP), ("data principles DP-#", OLD_DP), ("PF-1", OLD_PF)):
        if pat.search(text):
            error(f"review record {f.relative_to(ROOT)} cites {label}; broaden the report set and crosswalk namespace mapping")

readme = read(str(README.relative_to(ROOT)))
if readme:
    low = readme.lower()
    for phrase in ("live db verification is pending", "no waiver is granted", "held", "prepared", "crosswalk"):
        if phrase not in low:
            error(f"README lacks {phrase!r}")
    if "found no" not in low or "ap-01…ap-20" not in low or "dp-1…dp-13" not in low:
        error("README does not state that no old AP/DP/PF-1 v4 citations were found in the committed review records")
    if str(len(reports)) not in readme:
        error("README does not state the report count")

# Negative fixtures: tampered/invented content must fail the same checks.
probe = json.loads(json.dumps(reports[0]))
sid = probe["stale_ids"][0]
probe["replacements"][sid] = "AP-99"
if not mapping_errors(probe, spec_map, entry_ids):
    error("negative fixture: mapping_errors accepted a tampered replacement AP-99")
if not source_errors(ROOT, {"path": reports[0]["sources"][0]["path"], "citation": "INVENTED CITE"}):
    error("negative fixture: source_errors accepted an invented citation token")
rtext = (ROOT / reports[0]["report"]).read_text(encoding="utf-8", errors="ignore")
if not report_text_errors(re.sub(r"no waiver is granted", "", rtext, flags=re.I), reports[0]):
    error("negative fixture: report_text_errors accepted a report with no waiver text")
probe_cov = json.loads(json.dumps(reports[0]))
first_sid = probe_cov["stale_ids"][0]
probe_cov["stale_ids"] = [first_sid]
probe_cov["replacements"] = {first_sid: spec_map[first_sid]}
if not stale_coverage_errors(probe_cov):
    error("negative fixture: stale_coverage_errors accepted a report with an incomplete stale_ids list")

if errors:
    for e in errors:
        print("FAIL:", e)
    raise SystemExit(1)
print(
    f"ok: REF.1 {len(reports)} written reports cover the derived live compliance-review set; "
    "each maps stale retired ids to AP-## via the PF-1 v5 crosswalk with source citations (live DB pending)"
)
PY
  then
    fail=1
  fi
}

check_ref2() {
  if ! python3 -I - <<'PY'
import json
import re
from pathlib import Path

ROOT = Path.cwd()
DATA = ROOT / "docs/evidence/architecture-preliminary/p-series-refactor/reports.json"
ISSUES_README = ROOT / "docs/evidence/architecture-preliminary/prepared-issues/README.md"
ISSUES_DIR = ROOT / "docs/evidence/architecture-preliminary/prepared-issues"

errors = []


def error(message):
    errors.append(f"REF.2 {message}")


def read(path):
    p = ROOT / path
    if not p.is_file():
        error(f"missing file: {path}")
        return ""
    return p.read_text(encoding="utf-8", errors="ignore")


try:
    data = json.loads(DATA.read_text(encoding="utf-8"))
    reports = data.get("reports") or []
except (json.JSONDecodeError, OSError) as exc:
    print("FAIL: REF.2 reports.json unreadable:", exc)
    raise SystemExit(1)


def prepared_body_errors(text, report):
    errs = []
    low = text.lower()
    if "opened on github" not in low:
        errs.append("prepared issue body does not state that it is opened on GitHub")
    opened = report.get("opened_issue")
    if not isinstance(opened, int):
        errs.append("report carries no opened GitHub issue number")
    elif f"opened_issue: {opened}" not in text:
        errs.append(f"prepared issue body does not record its opened GitHub issue #{opened}")
    if "2026-12-21" not in text:
        errs.append("prepared issue body does not date the opening 2026-12-21")
    if "prepared" not in low:
        errs.append("prepared issue body is not marked prepared")
    if "no waiver is granted" not in low:
        errs.append("prepared issue body does not state that no waiver is granted")
    if "duplicate check" not in low or "no existing open issue" not in low or "gh issue list" not in low:
        errs.append("prepared issue body lacks the read-only duplicate check record")
    for needle in (report["project"], report["review_id"], report["contract_id"], report["report"]):
        if str(needle) not in text:
            errs.append(f"prepared issue body does not name {needle!r}")
    for sid in report.get("stale_ids") or []:
        if sid not in text:
            errs.append(f"prepared issue body does not name stale id {sid}")
    for ap in (report.get("replacements") or {}).values():
        if ap not in text:
            errs.append(f"prepared issue body does not name replacement {ap}")
    return errs


prepared_paths = set()
review_seen = {}
for report in reports:
    path = ROOT / report.get("prepared_issue", "")
    prepared_paths.add(str(report.get("prepared_issue", "")))
    if not path.is_file():
        error(f"prepared issue body missing for {report.get('project')}: {report.get('prepared_issue')}")
        continue
    text = path.read_text(encoding="utf-8", errors="ignore")
    for problem in prepared_body_errors(text, report):
        error(f"{report.get('project')}: {problem}")
    if report["review_id"] in review_seen:
        error(f"review {report['review_id']} appears in two prepared issue bodies")
    review_seen[report["review_id"]] = report.get("prepared_issue")

# Exactly one prepared issue body per report (plus the R-04 adoption body and the README).
expected = prepared_paths | {
    "docs/evidence/architecture-preliminary/prepared-issues/r04-capability-catalogue-adoption.md",
    "docs/evidence/architecture-preliminary/prepared-issues/README.md",
}
actual = {
    str(p.relative_to(ROOT))
    for p in ISSUES_DIR.glob("*")
    if p.is_file()
}
if actual != expected:
    error(f"prepared-issues directory mismatch: extra={sorted(actual - expected)} missing={sorted(expected - actual)}")

# No prepared issue body claims an opened issue.
for rel in sorted(actual):
    if not rel.endswith(".md") or rel.endswith("README.md"):
        continue
    text = (ROOT / rel).read_text(encoding="utf-8", errors="ignore")
    if re.search(r"\bgh issue create\b", text):
        error(f"{rel} carries a live gh issue create command")
    if "opened on github" not in text.lower():
        error(f"{rel} lacks the opened marker")
    if "waiver is granted" in text.lower() and "no waiver is granted" not in text.lower():
        error(f"{rel} claims a waiver is granted")

# Duplicate check record and README.
readme = read(str(ISSUES_README.relative_to(ROOT)))
if readme:
    low = readme.lower()
    for phrase in ("opened on github", "no waiver is granted", "gh issue list", "2026-12-21", "no existing open issue"):
        if phrase not in low:
            error(f"prepared-issues README lacks {phrase!r}")
    if "r04-capability-catalogue-adoption.md" not in readme:
        error("prepared-issues README does not list the R-04 prepared issue body")
    for report in reports:
        name = Path(report["prepared_issue"]).name
        if name not in readme:
            error(f"prepared-issues README does not list {name}")

# Negative fixtures: tampered prepared body must fail the same check.
probe = reports[0]
text = (ROOT / probe["prepared_issue"]).read_text(encoding="utf-8", errors="ignore")
no_opened = text.replace("opened on GitHub", "")
if not prepared_body_errors(no_opened, probe):
    error("negative fixture: prepared_body_errors accepted a body without the opened marker")
waiver = re.sub(r"no waiver is granted", "A waiver is granted", text, flags=re.I)
if not prepared_body_errors(waiver, probe):
    error("negative fixture: prepared_body_errors accepted a body claiming a waiver")
wrong_review = text.replace(probe["review_id"], "00000000-0000-7000-8000-000000000000")
if not prepared_body_errors(wrong_review, probe):
    error("negative fixture: prepared_body_errors accepted an invented review id")

if errors:
    for e in errors:
        print("FAIL:", e)
    raise SystemExit(1)
print(
    f"ok: REF.2 {len(reports)} GitHub issues opened on 2026-12-21 from the prepared bodies (one per written report), "
    "no waiver granted, duplicate check recorded"
)
PY
  then
    fail=1
  fi
}

check_ref3() {
  if ! python3 -I - <<'PY'
import json
import re
from pathlib import Path

ROOT = Path.cwd()
DATA = ROOT / "docs/evidence/architecture-preliminary/p-series-refactor/reports.json"
REAUTH = ROOT / "docs/evidence/architecture-preliminary/p-series-refactor/re-authors"
JSON_INDEX = REAUTH / "re-authors.json"
INDEX_README = REAUTH / "README.md"
MAIN_README = ROOT / "docs/evidence/architecture-preliminary/p-series-refactor/README.md"
SNAP = ROOT / "docs/architecture/principles/catalogue.v5.json"

errors = []


def error(message):
    errors.append(f"REF.3 {message}")


def read(path):
    p = ROOT / path
    if not p.is_file():
        error(f"missing file: {path}")
        return ""
    return p.read_text(encoding="utf-8", errors="ignore")


# Citation patterns assembled from pieces, as in REF.1 (the harness carries no literal legacy citation).
S2 = "SPEC" + "_V2"
SECT = chr(0xa7)
DASH = chr(0x2013)
P_ONE = "P" + str(1)
P_ELEVEN = "P" + str(11)
P_FOUR = "P" + str(4)
P_NUM = r"(?:1[01]|[1-9])"
PAT_SCOPE = re.compile(S2 + r"(?:\.md)?\s*" + SECT + r"\s*3\s*\(?\s*" + P_ONE + r"\s*[" + DASH + r"-]\s*" + P_ELEVEN)
PAT_SECTION3 = re.compile(SECT + r"\s*3\s+P(\d{1,2})\b")
PAT_WORD_RANGE = re.compile(r"[Pp]rincip\w*\s+" + P_ONE + r"\s*[" + DASH + r"-]\s*" + P_ELEVEN)
PAT_AND = re.compile(S2 + r"(?:\.md)?\s*" + SECT + r"[0-9.]+\s+and\s+P(\d{1,2})\b")
PAT_CONFLICT = re.compile("P" + P_NUM + r"\s+conflict\s+exclusion")
PAT_P_EXCLUSION = re.compile("P" + P_NUM + r"\s+exclusion")
PAT_EXCLUDED_BY = re.compile(r"\bexcluded\s+by\s+P" + P_NUM + r"\b")
PAT_PAREN = re.compile(r"\(P(\d{1,2})\)")
PAT_RANGE = re.compile(
    r"(?:" + S2 + r"(?:\.md)?\s*" + SECT + r"\s*3\s*\(?\s*|" + SECT + r"\s*3\s+[Pp]rincip\w*\s+|[Pp]rincip\w*\s+)"
    + r"P(\d{1,2})\s*[" + DASH + r"-]\s*P(\d{1,2})"
)
STALE_PATTERNS = (
    ("scope", PAT_SCOPE),
    ("section3", PAT_SECTION3),
    ("word-range", PAT_WORD_RANGE),
    ("and", PAT_AND),
    ("conflict-exclusion", PAT_CONFLICT),
    ("p-exclusion", PAT_P_EXCLUSION),
    ("excluded-by", PAT_EXCLUDED_BY),
    ("paren", PAT_PAREN),
    ("range", PAT_RANGE),
)
AP_PAT = re.compile(r"\bAP-(\d{2})\b")
AP_RANGE = re.compile(r"\bAP-(\d{2})\s*[" + DASH + r"-]\s*AP-(\d{2})\b")


def stale_citation_in(text):
    for label, pat in STALE_PATTERNS:
        m = pat.search(text)
        if m:
            return f"{label}: {m.group(0)!r}"
    return None


def ap_ids_in(text):
    ids = {f"AP-{m.group(1)}" for m in AP_PAT.finditer(text)}
    for m in AP_RANGE.finditer(text):
        a, b = int(m.group(1)), int(m.group(2))
        if 1 <= a <= b <= 33:
            ids.update(f"AP-{i:02d}" for i in range(a, b + 1))
    return ids


try:
    reports_data = json.loads(DATA.read_text(encoding="utf-8"))
    snapshot = json.loads(SNAP.read_text(encoding="utf-8"))
    index_data = json.loads(JSON_INDEX.read_text(encoding="utf-8"))
except (json.JSONDecodeError, OSError) as exc:
    print("FAIL: REF.3 reports.json, re-authors.json or crosswalk unreadable:", exc)
    raise SystemExit(1)

spec_map = snapshot["crosswalk"]["spec_v2_s3"]
entry_ids = {e["id"] for e in snapshot["entries"]}
reports_by = {r["project"]: r for r in reports_data.get("reports") or []}


def index_errors(data):
    errs = []
    if data.get("schema") != "wp5-p-series-re-authors/v1":
        errs.append(f"re-authors.json schema is {data.get('schema')!r}")
    if data.get("issue") != 3120:
        errs.append("re-authors.json issue is not 3120")
    if data.get("status") != "prepared-live-pending":
        errs.append("re-authors.json status is not prepared-live-pending")
    if "no waiver" not in str(data.get("waiver", "")).lower():
        errs.append("re-authors.json does not record that no waiver is granted")
    rule = str(data.get("immutable_record_rule", "")).lower()
    if "immutable" not in rule or "new document/version" not in rule or "never an in-place" not in rule:
        errs.append("re-authors.json lacks the immutable-record / new-version rule")
    if "live db verification is pending" not in str(data.get("live_pending", "")).lower():
        errs.append("re-authors.json does not mark live DB verification pending")
    if "live-pending" not in str(data.get("live_pending", "")).lower():
        errs.append("re-authors.json does not mark the re-author live-pending")
    cw = data.get("crosswalk") or {}
    if cw.get("snapshot") != "docs/architecture/principles/catalogue.v5.json":
        errs.append("re-authors.json crosswalk snapshot path mismatch")
    if cw.get("group") != "spec_v2_s3" or cw.get("map") != spec_map:
        errs.append("re-authors.json crosswalk map differs from catalogue.v5.json crosswalk.spec_v2_s3")
    projects = data.get("projects") or []
    if len(projects) != 18:
        errs.append(f"re-authors.json carries {len(projects)} projects, expected 18")
    names = [p.get("project") for p in projects]
    if len(names) != len(set(names)):
        errs.append("re-authors.json has duplicate projects")
    if set(names) != set(reports_by):
        errs.append(f"re-authors.json project set differs from reports.json: {sorted(set(names) ^ set(reports_by))}")
    reviews = [p.get("review_id") for p in projects]
    if len(reviews) != len(set(reviews)):
        errs.append("re-authors.json has duplicate review ids")
    issues = sorted(p.get("issue") for p in projects if isinstance(p.get("issue"), int))
    if issues != list(range(3299, 3317)):
        errs.append(f"re-authors.json issue numbers are not exactly #3299..#3316: {issues}")
    for p in projects:
        proj = p.get("project", "?")
        rep = reports_by.get(proj)
        if rep is None:
            errs.append(f"re-authors.json project {proj} is not in reports.json")
            continue
        for key in ("review_id", "contract_id", "level"):
            if p.get(key) != rep.get(key):
                errs.append(f"{proj}: {key} {p.get(key)!r} != reports.json {rep.get(key)!r}")
        if p.get("issue") != rep.get("opened_issue"):
            errs.append(f"{proj}: issue {p.get('issue')!r} != opened issue {rep.get('opened_issue')!r}")
        if p.get("slug") != rep.get("slug"):
            errs.append(f"{proj}: slug {p.get('slug')!r} != reports.json {rep.get('slug')!r}")
        expected_payload = f"docs/evidence/architecture-preliminary/p-series-refactor/re-authors/{rep.get('slug')}.md"
        if p.get("payload") != expected_payload:
            errs.append(f"{proj}: payload path {p.get('payload')!r} != {expected_payload!r}")
        if set(p.get("stale_ids") or []) != set(rep.get("stale_ids") or []):
            errs.append(f"{proj}: stale_ids differ from reports.json")
        if (p.get("replacements") or {}) != (rep.get("replacements") or {}):
            errs.append(f"{proj}: replacements differ from reports.json")
        for sid, ap in (p.get("replacements") or {}).items():
            if spec_map.get(sid) != ap:
                errs.append(f"{proj}: {sid} maps to {ap!r}, crosswalk says {spec_map.get(sid)!r}")
            if ap not in entry_ids:
                errs.append(f"{proj}: replacement {ap!r} is not an AP-01..AP-33 entry")
        if p.get("status") != "prepared":
            errs.append(f"{proj}: status is {p.get('status')!r}, expected prepared")
        gaps = p.get("gaps") or []
        want_gap = proj in ("S06c", "S16")
        if bool(gaps) != want_gap:
            errs.append(f"{proj}: gaps presence {bool(gaps)} expected {want_gap}")
        if want_gap and not any("GAP" in g and "not committed" in g for g in gaps):
            errs.append(f"{proj}: gap does not carry the explicit GAP — source text not committed marker")
    return errs


def payload_errors(text, meta):
    errs = []
    low = text.lower()
    for needle in (
        meta["project"], meta["review_id"], meta["contract_id"], meta["level"],
        f"conveyor#{meta['issue']}", "catalogue.v5.json", "crosswalk.spec_v2_s3",
        "prepared-live-pending", "live db verification is pending", "no waiver is granted",
        "immutable", "no review level change", "prepared",
    ):
        if str(needle).lower() not in low:
            errs.append(f"{meta['project']}: payload does not contain {needle!r}")
    if not re.search(r"never (?:an in-place )?edit|never edited in place|not edited in place|never edits? an approved record in place", text, re.I):
        errs.append(f"{meta['project']}: payload does not state the immutable-record rule (never in-place)")
    fm = re.match(r"^---\n(.*?)\n---\n", text, re.S)
    if not fm:
        errs.append(f"{meta['project']}: payload has no front-matter")
    else:
        front = fm.group(1)
        for label, pattern in (
            ("status", r"^status:\s*prepared-live-pending$"),
            ("related_issue", rf"^related_issue:\s*{meta['issue']}$"),
            ("parent_issue", r"^parent_issue:\s*3120$"),
            ("review_id", rf"^review_id:\s*{re.escape(meta['review_id'])}$"),
            ("contract_id", rf"^contract_id:\s*{re.escape(meta['contract_id'])}$"),
            ("level", rf"^level:\s*{re.escape(meta['level'])}$"),
            ("stale_namespace", r"^stale_namespace:\s*spec_v2_s3$"),
        ):
            if not re.search(pattern, front, re.M):
                errs.append(f"{meta['project']}: front-matter lacks {label}")
        for sid, ap in meta["replacements"].items():
            if not re.search(r"\|\s*`?" + re.escape(sid) + r"`?\s*\|\s*`?" + re.escape(ap) + r"`?\s*\|", text):
                errs.append(f"{meta['project']}: payload crosswalk table lacks {sid} -> {ap}")
        for src in meta.get("source_evidence") or []:
            if src["path"] not in text:
                errs.append(f"{meta['project']}: payload does not cite source path {src['path']}")
    opens = text.count("<!-- rewritten-draft:start -->")
    closes = text.count("<!-- rewritten-draft:end -->")
    if opens == 0 or opens != closes:
        errs.append(f"{meta['project']}: rewritten-draft marker pairs malformed ({opens}/{closes})")
        return errs
    drafts = re.findall(r"<!-- rewritten-draft:start -->\n(.*?)\n<!-- rewritten-draft:end -->", text, re.S)
    draft = "\n".join(drafts)
    stale = stale_citation_in(draft)
    if stale:
        errs.append(f"{meta['project']}: rewritten draft still contains retired citation pattern {stale}")
    expected = set(meta["replacements"].values())
    found = ap_ids_in(draft)
    missing = sorted(expected - found)
    if missing:
        errs.append(f"{meta['project']}: rewritten draft misses expected AP ids {missing}")
    extra = sorted(found - expected)
    if extra:
        errs.append(f"{meta['project']}: rewritten draft uses AP ids not in the crosswalk mapping {extra}")
    for ap in found:
        if ap not in entry_ids:
            errs.append(f"{meta['project']}: rewritten draft uses {ap} which is not an AP-01..AP-33 entry")
    gaps = meta.get("gaps") or []
    if gaps:
        for g in gaps:
            if g not in text:
                errs.append(f"{meta['project']}: payload does not carry its GAP text")
    else:
        if "GAP — source text not committed" in text:
            errs.append(f"{meta['project']}: payload carries a GAP marker while the index declares none")
    return errs


for problem in index_errors(index_data):
    error(problem)

meta_by_proj = {p["project"]: p for p in index_data.get("projects") or []}
payload_paths = set()
for proj, meta in meta_by_proj.items():
    rel = meta.get("payload", "")
    payload_paths.add(rel)
    p = ROOT / rel
    if not p.is_file():
        error(f"{proj}: payload missing: {rel}")
        continue
    for problem in payload_errors(p.read_text(encoding="utf-8", errors="ignore"), meta):
        error(problem)

expected_files = {Path(rel).name for rel in payload_paths} | {"README.md", "re-authors.json"}
actual_files = {p.name for p in REAUTH.glob("*") if p.is_file()}
if actual_files != expected_files:
    error(f"re-authors directory mismatch: extra={sorted(actual_files - expected_files)} missing={sorted(expected_files - actual_files)}")

index_text = read(str(INDEX_README.relative_to(ROOT)))
if index_text:
    low = index_text.lower()
    for phrase in ("prepared-live-pending", "live db verification is pending", "no waiver is granted",
                   "immutable", "no review level change", "live-pending", "crosswalk.spec_v2_s3"):
        if phrase not in low:
            error(f"re-authors README lacks {phrase!r}")
    for meta in meta_by_proj.values():
        if Path(meta["payload"]).name not in index_text:
            error(f"re-authors README does not list {Path(meta['payload']).name}")
        if f"#{meta['issue']}" not in index_text:
            error(f"re-authors README does not list issue #{meta['issue']}")
        if meta["project"] not in index_text:
            error(f"re-authors README does not list project {meta['project']}")
    if "S06c" not in index_text or "S16" not in index_text or "gap" not in low:
        error("re-authors README does not record the S06c/S16 GAP")

main_readme = read(str(MAIN_README.relative_to(ROOT)))
if main_readme:
    low = main_readme.lower()
    if "Prepared re-author payloads (2026-12-22)" not in main_readme:
        error("main p-series-refactor README lacks the Prepared re-author payloads (2026-12-22) section")
    if "live-pending" not in low or "no waiver is granted" not in low:
        error("main p-series-refactor README lacks the live-pending / no-waiver note")

# Negative fixtures: a tampered payload or mapping must fail closed.
valid = list(meta_by_proj.values())
if valid:
    meta0 = valid[0]
    p0 = ROOT / meta0["payload"]
    text0 = p0.read_text(encoding="utf-8", errors="ignore")
    tampered_cit = S2 + " " + SECT + " 3 P" + str(4)
    injected = re.sub(r"(<!-- rewritten-draft:start -->\n)", lambda m: m.group(1) + tampered_cit + "\n", text0, count=1)
    if not payload_errors(injected, meta0):
        error("negative fixture: payload_errors accepted a payload re-introducing a retired P-id citation")
    wrong_ap = re.sub(
        r"(<!-- rewritten-draft:start -->\n.*?)AP-01",
        lambda m: m.group(1) + "AP-99",
        text0,
        count=1,
        flags=re.S,
    )
    if not payload_errors(wrong_ap, meta0):
        error("negative fixture: payload_errors accepted a payload with a wrong AP mapping (AP-99)")
    probe = json.loads(json.dumps(index_data))
    sid0 = next(iter(probe["projects"][0]["replacements"]))
    probe["projects"][0]["replacements"][sid0] = "AP-99"
    if not index_errors(probe):
        error("negative fixture: index_errors accepted a tampered replacement AP-99")
    probe2 = json.loads(json.dumps(index_data))
    probe2["projects"][0]["issue"] = 9999
    if not index_errors(probe2):
        error("negative fixture: index_errors accepted a wrong issue number")
    no_issue = re.sub(r"^related_issue:.*$", "related_issue: 0", text0, flags=re.M)
    if not payload_errors(no_issue, meta0):
        error("negative fixture: payload_errors accepted a payload with the wrong related issue")

if errors:
    for e in errors:
        print("FAIL:", e)
    raise SystemExit(1)
print(
    "ok: REF.3 18 prepared offline re-author payloads + index map each review to its opened issue (#3299–#3316) "
    "and crosswalk.spec_v2_s3; rewritten drafts carry no retired SPEC §3 P-id citation, use only AP-## entries, "
    "stay prepared-live-pending (immutable new version, no level change, no waiver); tampered payloads fail closed"
)
PY
  then
    fail=1
  fi
}

case "$scenario" in
  REF.1) check_ref1 ;;
  REF.2) check_ref2 ;;
  REF.3) check_ref3 ;;
  *)
    echo "usage: bash scripts/ci/tests/p_series_refactor_reports.sh {REF.1|REF.2|REF.3}" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "FAIL: $scenario" >&2
  exit 1
fi
exit 0
