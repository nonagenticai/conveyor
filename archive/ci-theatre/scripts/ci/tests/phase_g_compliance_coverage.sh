#!/usr/bin/env bash
# phase_g_compliance_coverage.sh — conveyor#3185 scenarios PT2GOV.1, PT2GOV.2, PT2GOV.3.
#
# Phase 0 prepared evidence/decision pack for the Phase-G compliance-review coverage gap
# (G-07, PT-2; docs/evidence/architecture-buildout/phase-g-compliance-coverage/). Offline and
# static: reads committed files only (the pack evidence.json / README.md / prepared-live-acts.md,
# the cited source actions in crates/actions/src/architecture.rs and
# crates/actions/src/board/projects.rs, and the cited G-07 docs). No network, database, browser,
# clock or cargo compile; no live write is performed or claimed.
#
# @verify=PT2GOV.1 the P1 re-measurement accounts for the coverage gap: the live contracts /
#                 reviews / projects counts are backed by recorded queries and results, the
#                 named uncovered contracts (100) and projects without a live contract (73) match
#                 the counts, and the 2026-12-16 study is marked historical, not current.
#                 Negative fixtures: invented current counts, stale 2026-12-16 numbers claimed
#                 current, missing named uncovered rows.
# @verify=PT2GOV.2 the prepared review/disposition plan names the real architecture.reviews_record
#                 action, enforces the distinct-actor rule (requester cannot self-review), names
#                 the waiver (owner + review date) and closed/superseded-with-reason dispositions,
#                 and claims no live write; negative fixtures (requester self-review accepted,
#                 missing actor rule, live-write claimed) fail. Live acts remain live-pending.
# @verify=PT2GOV.3 the prepared project contract-gap plan names architecture.contracts_request
#                 and architecture.contracts_approve and the explicit-reason path, covers every
#                 project without a live contract, and invents no contract or status; negative
#                 fixtures (invented contract, missing request/approve action, missing explicit
#                 reason path, live-write claimed) fail. All rows remain live-pending.
#
# Usage: bash scripts/ci/tests/phase_g_compliance_coverage.sh [PT2GOV.1|PT2GOV.2|PT2GOV.3]
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
case "$scenario" in
  ""|PT2GOV.1|PT2GOV.2|PT2GOV.3) ;;
  *)
    echo "usage: $0 [PT2GOV.1|PT2GOV.2|PT2GOV.3]" >&2
    exit 2
    ;;
esac

python3 -I - "$scenario" <<'PY'
import copy
import json
import pathlib
import re
import sys
from collections import Counter

scenario = sys.argv[1]
ROOT = pathlib.Path.cwd()
EV_DIR = ROOT / "docs/evidence/architecture-buildout/phase-g-compliance-coverage"
EVIDENCE_PATH = EV_DIR / "evidence.json"
README_PATH = EV_DIR / "README.md"
ACTS_PATH = EV_DIR / "prepared-live-acts.md"
ARCH_RS = "crates/actions/src/architecture.rs"
PROJ_RS = "crates/actions/src/board/projects.rs"

ACTION_FILES = (ARCH_RS, PROJ_RS)
REQUIRED_LEVELS = {
    "irrelevant", "consistent", "compliant", "conformant", "fully_conformant", "non_conformant",
}
CONTRACT_KINDS = {
    "statement_of_architecture_work", "delivery_contract",
    "statement_of_intent", "request_for_architecture",
}
KIND_BY_PHASE = {
    "a": "statement_of_architecture_work",
    "f": "delivery_contract",
    "g": "statement_of_intent",
    "h": "request_for_architecture",
}
ALLOWED_PLAN_PATHS = {
    "request_and_approve_contract",
    "record_explicit_reason_no_live_contract_required",
}
INVENTED_KEYS = (
    "contract_id", "invented_contract_id", "approved_contract_id",
    "live_contract_id", "prepared_contract_id", "contract_status",
)

fail = 0


def ok(msg):
    print(f"ok: {msg}")


def bad(msg):
    global fail
    print(f"FAIL: {msg}")
    fail = 1


def load_evidence():
    try:
        return json.loads(EVIDENCE_PATH.read_text(encoding="utf-8"))
    except OSError as exc:
        return {"__error__": f"evidence.json unreadable: {exc}"}
    except json.JSONDecodeError as exc:
        return {"__error__": f"evidence.json is not JSON: {exc}"}


def source_lines(rel):
    path = ROOT / rel
    try:
        return path.read_text(encoding="utf-8").splitlines()
    except OSError:
        return []


def read_text(path):
    try:
        return path.read_text(encoding="utf-8")
    except OSError as exc:
        return f"__unreadable__: {exc}"


def action_line(action):
    """Return (rel, line_no) where the action is registered, or (None, None)."""
    pat = re.compile(r'\bname\s*=\s*"' + re.escape(action) + r'"')
    for rel in ACTION_FILES:
        for idx, line in enumerate(source_lines(rel), 1):
            if pat.search(line):
                return rel, idx
    return None, None


def check_action_entry(entry, label, must_prefix=None, errs=None):
    if errs is None:
        errs = []
    if not isinstance(entry, dict):
        errs.append(f"{label}: action entry is not an object")
        return errs
    action = entry.get("action")
    if not isinstance(action, str) or not action.strip():
        errs.append(f"{label}: action entry has no action name")
        return errs
    if must_prefix and not action.startswith(must_prefix):
        errs.append(f"{label}: action {action!r} does not start with {must_prefix!r}")
    actual_rel, actual_line = action_line(action)
    if actual_rel is None:
        errs.append(f"{label}: action {action} is not registered in source")
        return errs
    exists_in = entry.get("exists_in")
    if not isinstance(exists_in, str) or ":" not in exists_in:
        errs.append(f"{label}: action {action} has no exists_in path:line")
    else:
        path, _, line_s = exists_in.rpartition(":")
        try:
            line_no = int(line_s)
        except ValueError:
            errs.append(f"{label}: {action} exists_in line is not an integer: {exists_in}")
            line_no = None
        if line_no is not None:
            lines = source_lines(path)
            if not lines or line_no < 1 or line_no > len(lines):
                errs.append(f"{label}: {action} exists_in {exists_in} is out of range")
            elif f'name = "{action}"' not in lines[line_no - 1]:
                errs.append(f"{label}: {action} exists_in {exists_in} does not name the action")
            elif path != actual_rel or line_no != actual_line:
                errs.append(
                    f"{label}: {action} exists_in {exists_in} != registered "
                    f"{actual_rel}:{actual_line}"
                )
    purpose = entry.get("purpose")
    if not isinstance(purpose, str) or not purpose.strip():
        errs.append(f"{label}: action {action} has no purpose")
    return errs


def check_protocol_sources(ev):
    errs = []
    proto = ev.get("protocol")
    if not isinstance(proto, dict):
        return ["evidence.json has no protocol block"]
    sources = proto.get("sources")
    if not isinstance(sources, list) or not sources:
        return ["protocol.sources is missing or empty"]
    for idx, entry in enumerate(sources):
        label = f"protocol.sources[{idx}]"
        if not isinstance(entry, dict):
            errs.append(f"{label}: not an object")
            continue
        path = entry.get("path")
        line = entry.get("line")
        quote = entry.get("quote_contains")
        if not isinstance(path, str):
            errs.append(f"{label}: no path")
            continue
        lines = source_lines(path)
        if not lines:
            errs.append(f"{label}: cited path not found: {path}")
            continue
        if not isinstance(line, int) or isinstance(line, bool) or line < 1 or line > len(lines):
            errs.append(f"{label}: line {line!r} out of range in {path}")
            continue
        if not isinstance(quote, str) or quote not in lines[line - 1]:
            errs.append(f"{label}: {path}:{line} does not contain {quote!r}")
    return errs


def live_honesty_errors(ev):
    """The pack must never claim a live write; all live acts stay live-pending."""
    errs = []
    if not isinstance(ev, dict):
        return ["evidence root is not a JSON object"]
    if ev.get("__error__"):
        return [ev["__error__"]]
    live = ev.get("live_record")
    if not isinstance(live, dict):
        errs.append("evidence.json has no live_record block")
    else:
        if live.get("written") is not False:
            errs.append("live-write claimed: live_record.written must be false (no live write ran)")
        if "live-pending" not in str(live.get("status", "")):
            errs.append("live_record.status must be live-pending")
    if ev.get("status") not in ("prepared-live-pending", "prepared"):
        if "live-pending" not in str(ev.get("status", "")):
            errs.append("pack status must be prepared-live-pending (live acts live-pending)")
    return errs


# ───────────────────────────── PT2GOV.1 ─────────────────────────────

REQUIRED_COUNT_KEYS = (
    "live_contracts",
    "compliance_reviews_total",
    "live_contracts_with_review",
    "live_contracts_without_review",
    "projects_total",
    "projects_with_live_contract",
    "projects_without_live_contract",
    "waivers_total",
    "self_reviews",
)
# Which recorded query result must back each current count (token match on '|' fields).
COUNT_BACKING = {
    "live_contracts": ("Q1", "Q2", "Q3"),
    "compliance_reviews_total": ("Q1", "Q2", "Q3"),
    "live_contracts_with_review": ("Q2", "Q3"),
    "live_contracts_without_review": ("Q2",),
    "projects_total": ("Q1", "Q3"),
    "projects_with_live_contract": ("Q3",),
    "projects_without_live_contract": ("Q3",),
    "waivers_total": ("Q3",),
    "self_reviews": ("Q9",),
}


def query_result_tokens(result):
    return [tok.strip() for tok in re.split(r"[|;\n]", str(result)) if tok.strip() != ""]


def count_is_backed(count_key, value, queries):
    for qid in COUNT_BACKING.get(count_key, ()):
        for q in queries:
            if isinstance(q, dict) and q.get("id") == qid:
                if str(value) in query_result_tokens(q.get("result", "")):
                    return True
    return False


def check_p1_obj(ev):
    errs = []
    if not isinstance(ev, dict):
        return ["evidence root is not a JSON object"]
    if ev.get("__error__"):
        return [ev["__error__"]]
    if ev.get("issue") != 3185:
        errs.append("evidence.json does not name issue 3185")
    errs.extend(live_honesty_errors(ev))
    errs.extend(check_protocol_sources(ev))

    hist = ev.get("historical_baseline_2026_12_16")
    if not isinstance(hist, dict):
        errs.append("evidence.json has no historical_baseline_2026_12_16 block")
    else:
        if "historical" not in str(hist.get("status", "")).lower():
            errs.append("2026-12-16 baseline must be marked historical-only-not-current")
        if hist.get("measured_on") != "2026-12-16":
            errs.append("historical_baseline_2026_12_16.measured_on must be 2026-12-16")
        for field, expected in (
            ("live_contracts", 151),
            ("compliance_reviews", 173),
            ("live_contracts_with_review", 51),
            ("live_contracts_without_review", 100),
            ("projects", 73),
            ("projects_without_live_contract", 20),
        ):
            if hist.get(field) != expected:
                errs.append(f"historical baseline {field} must be the 2026-12-16 study value {expected}")

    p1 = ev.get("p1_measurement")
    if not isinstance(p1, dict):
        return errs + ["evidence.json has no p1_measurement block"]
    status = p1.get("status")
    if status == "live-read-pending":
        # Prepared/pending branch: must record the prepared queries and claim no counts.
        queries = p1.get("prepared_queries")
        if not isinstance(queries, list) or not queries:
            errs.append("live-read-pending P1 must carry a non-empty prepared_queries list")
        else:
            for idx, q in enumerate(queries):
                sql = q.get("sql") if isinstance(q, dict) else None
                if not isinstance(sql, str) or not sql.strip().lower().startswith("select"):
                    errs.append(f"live-read-pending prepared_queries[{idx}] names no read-only SELECT")
        for key, value in (p1.get("counts") or {}).items():
            if isinstance(value, (int, float)) and not isinstance(value, bool):
                errs.append(f"live-read-pending P1 invents numeric count {key}={value}")
        return errs
    if status != "measured":
        return errs + [f"p1_measurement.status must be measured or live-read-pending, got {status!r}"]

    measured_at = p1.get("measured_at")
    if not isinstance(measured_at, str) or not measured_at.strip():
        errs.append("measured P1 has no measured_at")
    elif "2026-12-16" in measured_at:
        errs.append("stale 2026-12-16 study claimed as the current measurement")

    queries = p1.get("queries")
    if not isinstance(queries, list) or len(queries) < 10:
        errs.append("measured P1 must record the exact queries (queries[] with >= 10 entries)")
        queries = queries if isinstance(queries, list) else []
    qids = set()
    for idx, q in enumerate(queries):
        if not isinstance(q, dict):
            errs.append(f"queries[{idx}] is not an object")
            continue
        qid = q.get("id")
        if not isinstance(qid, str) or not qid.strip():
            errs.append(f"queries[{idx}] has no id")
            continue
        if qid in qids:
            errs.append(f"duplicate query id {qid}")
        qids.add(qid)
        sql = q.get("sql")
        if not isinstance(sql, str) or not sql.strip():
            errs.append(f"query {qid} has no sql")
        elif not sql.strip().upper().startswith(("SELECT", "WITH")):
            errs.append(f"query {qid} is not a read-only SELECT")
        result = q.get("result")
        if not isinstance(result, str) or not result.strip():
            errs.append(f"query {qid} has no result")

    evidence = p1.get("evidence")
    if not isinstance(evidence, list) or not evidence:
        errs.append("P1 has no evidence rows (each count must cite a query + result)")
    else:
        for idx, entry in enumerate(evidence):
            if not isinstance(entry, dict):
                errs.append(f"P1 evidence[{idx}] is not an object")
                continue
            qid = entry.get("query_id")
            if qid not in qids:
                errs.append(f"P1 evidence[{idx}] cites unknown query_id {qid!r}")
            if not isinstance(entry.get("result"), str) or not entry["result"].strip():
                errs.append(f"P1 evidence[{idx}] has no result")

    counts = p1.get("counts")
    if not isinstance(counts, dict):
        return errs + ["p1_measurement.counts is missing"]
    for key in REQUIRED_COUNT_KEYS:
        value = counts.get(key)
        if isinstance(value, bool) or not isinstance(value, int) or value < 0:
            errs.append(f"counts.{key} must be a non-negative integer, got {value!r}")
            continue
        if not count_is_backed(key, value, queries):
            errs.append(
                f"invented or unbacked current count counts.{key}={value}: not found in the "
                f"recorded query results {COUNT_BACKING[key]}"
            )

    # A stale 2026-12-16 study number cannot be labelled current.
    if isinstance(hist, dict):
        for key, hist_key in (
            ("live_contracts", "live_contracts"),
            ("compliance_reviews_total", "compliance_reviews"),
            ("projects_total", "projects"),
        ):
            if not isinstance(counts.get(key), bool) and counts.get(key) == hist.get(hist_key):
                errs.append(
                    f"stale 2026-12-16 number claimed current: counts.{key}={counts.get(key)} "
                    f"equals the historical study value"
                )

    # Internal arithmetic consistency.
    lc = counts.get("live_contracts")
    lw = counts.get("live_contracts_with_review")
    lu = counts.get("live_contracts_without_review")
    if all(isinstance(v, int) and not isinstance(v, bool) for v in (lc, lw, lu)):
        if lw + lu != lc:
            errs.append(f"live_contracts {lc} != with_review {lw} + without_review {lu}")
    pt = counts.get("projects_total")
    pw = counts.get("projects_with_live_contract")
    pn = counts.get("projects_without_live_contract")
    if all(isinstance(v, int) and not isinstance(v, bool) for v in (pt, pw, pn)):
        if pw + pn != pt:
            errs.append(f"projects_total {pt} != with_live {pw} + without_live {pn}")

    gap = p1.get("gap_counts")
    if not isinstance(gap, dict):
        errs.append("P1 has no gap_counts block")
    else:
        for gap_key, count_key in (
            ("live_contracts_without_compliance_review", "live_contracts_without_review"),
            ("projects_without_live_contract", "projects_without_live_contract"),
            ("compliance_reviews_total", "compliance_reviews_total"),
            ("live_contracts_total", "live_contracts"),
            ("live_contracts_with_review", "live_contracts_with_review"),
            ("projects_total", "projects_total"),
            ("projects_with_live_contract", "projects_with_live_contract"),
        ):
            if gap.get(gap_key) != counts.get(count_key):
                errs.append(
                    f"gap_counts.{gap_key}={gap.get(gap_key)!r} != counts.{count_key}="
                    f"{counts.get(count_key)!r}"
                )

    named = p1.get("named_uncovered_live_contracts")
    named_count = p1.get("named_uncovered_live_contracts_count")
    if not isinstance(named, list):
        errs.append("P1 named_uncovered_live_contracts is missing")
        named = []
    if named_count != counts.get("live_contracts_without_review"):
        errs.append(
            f"named_uncovered_live_contracts_count {named_count!r} != "
            f"live_contracts_without_review {counts.get('live_contracts_without_review')!r}"
        )
    if len(named) != counts.get("live_contracts_without_review"):
        errs.append(
            f"missing named uncovered contract rows: {len(named)} rows for "
            f"{counts.get('live_contracts_without_review')} uncovered live contracts"
        )
    seen_ids = set()
    for idx, row in enumerate(named):
        if not isinstance(row, dict):
            errs.append(f"named_uncovered_live_contracts[{idx}] is not an object")
            continue
        cid = row.get("contract_id")
        if not isinstance(cid, str) or not cid.strip():
            errs.append(f"named_uncovered_live_contracts[{idx}] missing contract_id")
            continue
        if cid in seen_ids:
            errs.append(f"duplicate uncovered contract_id {cid}")
        seen_ids.add(cid)
        for field in ("project_id", "project_key", "kind", "phase_code", "title", "requested_by"):
            if not isinstance(row.get(field), str) or not row[field].strip():
                errs.append(f"named uncovered contract {cid} missing {field}")
        if row.get("kind") not in CONTRACT_KINDS:
            errs.append(f"named uncovered contract {cid} has unknown kind {row.get('kind')!r}")
    if named:
        by_kind = Counter(r.get("kind") for r in named if isinstance(r, dict))
        bd = p1.get("breakdowns") if isinstance(p1.get("breakdowns"), dict) else {}
        if bd.get("uncovered_live_contracts_by_kind") != dict(by_kind):
            errs.append(
                "breakdowns.uncovered_live_contracts_by_kind does not match the named uncovered rows"
            )
        if sum(by_kind.values()) != counts.get("live_contracts_without_review"):
            errs.append("named uncovered rows by kind do not sum to live_contracts_without_review")

    named_projects = p1.get("named_projects_without_live_contract")
    named_projects_count = p1.get("named_projects_without_live_contract_count")
    if not isinstance(named_projects, list):
        errs.append("P1 named_projects_without_live_contract is missing")
        named_projects = []
    if named_projects_count != counts.get("projects_without_live_contract"):
        errs.append(
            f"named_projects_without_live_contract_count {named_projects_count!r} != "
            f"projects_without_live_contract {counts.get('projects_without_live_contract')!r}"
        )
    if len(named_projects) != counts.get("projects_without_live_contract"):
        errs.append(
            f"missing named projects without a live contract: {len(named_projects)} rows for "
            f"{counts.get('projects_without_live_contract')} projects"
        )
    seen_pids = set()
    for idx, row in enumerate(named_projects):
        if not isinstance(row, dict):
            errs.append(f"named_projects_without_live_contract[{idx}] is not an object")
            continue
        pid = row.get("project_id")
        key = row.get("project_key")
        if not isinstance(pid, str) or not pid.strip():
            errs.append(f"named_projects_without_live_contract[{idx}] missing project_id")
        if not isinstance(key, str) or not key.strip():
            errs.append(f"named_projects_without_live_contract[{idx}] missing project_key")
        if isinstance(pid, str):
            if pid in seen_pids:
                errs.append(f"duplicate project_id {pid}")
            seen_pids.add(pid)
        if not isinstance(row.get("name"), str) or not row["name"].strip():
            errs.append(f"named project {key} missing name")
        if not isinstance(row.get("status"), str) or not row["status"].strip():
            errs.append(f"named project {key} missing status")
    return errs


def check_readme_p1(text):
    errs = []
    for token in (
        "2026-12-22", "read-only", "NOT current", "historical", "live-pending",
        "151", "173", "153", "175", "127", "73",
        "Named uncovered live contracts", "named_projects_without_live_contract",
    ):
        if token not in text:
            errs.append(f"README missing required P1 statement {token!r}")
    if "No live write is claimed" not in text and "no live write is claimed" not in text.lower():
        errs.append("README does not state that no live write is claimed")
    return errs


def fixture_fails(ev, mutate, needle, base_check):
    mutated = copy.deepcopy(ev)
    mutate(mutated)
    errs = base_check(mutated)
    joined = " | ".join(errs).lower()
    if not errs:
        return f"negative fixture {needle!r} unexpectedly passed validation"
    if needle.lower() not in joined:
        return f"negative fixture {needle!r} failed for the wrong reason: {joined[:300]}"
    return None


def run_pt2gov1():
    ev = load_evidence()
    errs = check_p1_obj(ev)
    readme = read_text(README_PATH)
    if readme.startswith("__unreadable__"):
        errs.append(f"README.md unreadable: {readme}")
    else:
        errs.extend(check_readme_p1(readme))
    if errs:
        for err in errs:
            bad(f"PT2GOV.1 {err}")
        return
    fixtures = [
        (
            "invented current counts",
            lambda d: (
                d["p1_measurement"]["counts"].__setitem__("live_contracts_without_review", 42),
                d["p1_measurement"]["gap_counts"].__setitem__(
                    "live_contracts_without_compliance_review", 42
                ),
            ),
            "invented",
        ),
        (
            "stale 2026-12-16 numbers claimed current",
            lambda d: d["p1_measurement"].__setitem__("measured_at", "2026-12-16"),
            "stale",
        ),
        (
            "stale study counts claimed current",
            lambda d: d["p1_measurement"]["counts"].update(
                {"live_contracts": 151, "compliance_reviews_total": 173, "projects_total": 73}
            ),
            "stale",
        ),
        (
            "missing named uncovered rows",
            lambda d: d["p1_measurement"]["named_uncovered_live_contracts"].pop(0),
            "missing named uncovered",
        ),
        (
            "missing named uncovered project rows",
            lambda d: d["p1_measurement"]["named_projects_without_live_contract"].pop(0),
            "missing named projects",
        ),
        (
            "unbacked invented count",
            lambda d: d["p1_measurement"]["counts"].__setitem__("projects_total", 999),
            "invented",
        ),
    ]
    for name, mutate, needle in fixtures:
        problem = fixture_fails(ev, mutate, needle, check_p1_obj)
        if problem:
            bad(f"PT2GOV.1 {problem}")
            return
    ok(
        "PT2GOV.1 P1 re-measurement: live contracts/reviews/projects counts are backed by "
        "recorded read-only queries and results, named uncovered contracts (100) and projects "
        "without a live contract (73) match the counts, and 2026-12-16 stays historical; "
        "negative fixtures (invented counts, stale claimed current, missing named rows) fail"
    )


# ───────────────────────────── PT2GOV.2 ─────────────────────────────

def check_p2_obj(ev):
    errs = []
    if not isinstance(ev, dict):
        return ["evidence root is not a JSON object"]
    if ev.get("__error__"):
        return [ev["__error__"]]
    errs.extend(live_honesty_errors(ev))
    plan = ev.get("p2_review_disposition_plan")
    if not isinstance(plan, dict):
        return errs + ["evidence.json has no p2_review_disposition_plan block"]
    if plan.get("live_actions_written") is not False:
        errs.append("live-write claimed: p2_review_disposition_plan.live_actions_written must be false")
    if plan.get("live_write_claimed") is not False:
        errs.append("live-write claimed: p2 live_write_claimed must be false")
    if "live-pending" not in str(plan.get("status", "")):
        errs.append("p2_review_disposition_plan.status must be live-pending")

    actions = plan.get("actions")
    if not isinstance(actions, list) or not actions:
        errs.append("p2 plan has no actions list")
        actions = []
    action_names = []
    for idx, entry in enumerate(actions):
        errs.extend(check_action_entry(entry, f"p2.actions[{idx}]"))
        if isinstance(entry, dict) and isinstance(entry.get("action"), str):
            action_names.append(entry["action"])
    for needed in (
        "architecture.reviews_record",
        "architecture.reviews_waive",
        "architecture.contracts_supersede",
    ):
        if needed not in action_names:
            if needed == "architecture.reviews_record":
                errs.append("p2 plan missing the real action architecture.reviews_record")
            else:
                errs.append(f"p2 plan missing disposition action {needed}")

    archive = "\n".join(source_lines(ARCH_RS))
    if 'name = "architecture.reviews_record"' not in archive:
        errs.append("architecture.reviews_record is not registered in crates/actions/src/architecture.rs")

    da = plan.get("distinct_actor")
    if not isinstance(da, dict):
        errs.append("missing distinct-actor rule: p2 plan has no distinct_actor block")
    else:
        if da.get("reviewer_must_differ_from_requester") is not True:
            errs.append("requester self-review accepted: reviewer_must_differ_from_requester must be true")
        if da.get("self_review_allowed") is not False:
            errs.append("requester self-review accepted: self_review_allowed must be false")
        if da.get("refusal_code") != "requester_is_reviewer":
            errs.append("distinct-actor rule must name the requester_is_reviewer refusal")
        rule = str(da.get("rule", "")).lower()
        if not (("requester" in rule) and ("other than" in rule or "differ" in rule)):
            errs.append("missing actor rule: distinct_actor.rule must say the reviewer differs from the requester")
        if "requester_is_reviewer" not in archive:
            errs.append("source does not carry the requester_is_reviewer refusal")

    levels = plan.get("levels")
    if not isinstance(levels, list) or set(levels) != REQUIRED_LEVELS:
        errs.append("p2 plan levels must be exactly the six compliance levels")
    if plan.get("one_level_per_review") is not True:
        errs.append("p2 plan must require exactly one compliance level per review")
    if plan.get("one_review_per_project_contract") is not True:
        errs.append("p2 plan must note one review per project/contract")

    waiver = plan.get("waiver")
    if not isinstance(waiver, dict):
        errs.append("p2 plan has no waiver block (owned disposition requirements)")
    else:
        if waiver.get("action") != "architecture.reviews_waive":
            errs.append("waiver block must name architecture.reviews_waive")
        if waiver.get("owner_and_review_date_required") is not True:
            errs.append("waiver requires an accepting owner and a review/reassessment date")
        if waiver.get("requires_owner") is not True or waiver.get("requires_review_date") is not True:
            errs.append("waiver requires an accepting owner and a review/reassessment date")
        fields = waiver.get("fields_required") or []
        for field in ("owner_user_id", "reason", "reassessment_at"):
            if field not in fields:
                errs.append(f"waiver fields_required missing {field}")
        if waiver.get("owner_must_differ_from_reviewer") is not True:
            errs.append("waiver must require the accepting owner to differ from the reviewer")
        if waiver.get("requester_cannot_waive") is not True:
            errs.append("waiver must refuse the contract requester as the waiving actor")
        if waiver.get("high_or_unknown_risk_requires_board_approval") is not True:
            errs.append("waiver must require board approval for high/unknown risk")
        codes = set(waiver.get("refusal_codes") or [])
        for code in ("requester_is_waiver_owner", "reviewer_is_waiver_owner"):
            if code not in codes:
                errs.append(f"waiver refusal_codes missing {code}")
            if code not in archive:
                errs.append(f"source does not carry the waiver refusal {code}")
        if waiver.get("waiver_requires_review_first") is not True:
            errs.append("waiver must note it attaches to a compliance review (review first)")

    closed = plan.get("closed_superseded_disposition")
    if not isinstance(closed, dict):
        errs.append("p2 plan has no closed_superseded_disposition block")
    else:
        if closed.get("action") != "architecture.contracts_supersede":
            errs.append("closed/superseded disposition must name architecture.contracts_supersede")
        if closed.get("requires_reason") is not True:
            errs.append("closed/superseded disposition must require a recorded reason")
        if not str(closed.get("reason_rule", "")).strip():
            errs.append("closed/superseded disposition must state the reason requirement")

    refusal_rules = plan.get("refusal_rules")
    if not isinstance(refusal_rules, list) or not refusal_rules:
        errs.append("p2 plan refusal_rules is missing or empty")
    else:
        joined = " ".join(str(r) for r in refusal_rules)
        for code in ("requester_is_reviewer", "requester_is_waiver_owner", "reviewer_is_waiver_owner"):
            if code not in joined:
                errs.append(f"p2 refusal_rules missing {code}")

    # Coverage: every P1 uncovered contract must have a P2 row with the distinct-actor rule.
    p1 = ev.get("p1_measurement") or {}
    p1_rows = p1.get("named_uncovered_live_contracts") or []
    p1_by_id = {r.get("contract_id"): r for r in p1_rows if isinstance(r, dict)}
    cov = plan.get("coverage")
    if not isinstance(cov, dict):
        return errs + ["p2 plan has no coverage block"]
    rows = cov.get("rows")
    if not isinstance(rows, list):
        return errs + ["p2 coverage.rows is missing"]
    if cov.get("uncovered_live_contracts_total") != len(rows):
        errs.append("p2 coverage.uncovered_live_contracts_total does not match rows length")
    if len(rows) != len(p1_rows):
        errs.append(
            f"p2 plan covers {len(rows)} contracts; P1 names {len(p1_rows)} uncovered live contracts"
        )
    seen = set()
    for idx, row in enumerate(rows):
        if not isinstance(row, dict):
            errs.append(f"p2 coverage.rows[{idx}] is not an object")
            continue
        cid = row.get("contract_id")
        if cid in seen:
            errs.append(f"p2 plan repeats contract {cid}")
        seen.add(cid)
        if cid not in p1_by_id:
            errs.append(f"p2 plan names contract {cid} not in P1 uncovered set")
            continue
        if row.get("live_status") != "live-pending":
            errs.append(f"p2 row {cid} live_status must be live-pending")
        requested_by = p1_by_id[cid].get("requested_by")
        if row.get("requested_by") != requested_by or not requested_by:
            errs.append(f"p2 row {cid} requester does not match the measured contract requester")
        if row.get("reviewer_must_differ_from") != requested_by:
            errs.append(
                f"requester self-review accepted: p2 row {cid} reviewer_must_differ_from must "
                "equal the contract requester"
            )
        if row.get("self_review_allowed") is not False:
            errs.append(f"requester self-review accepted: p2 row {cid} self_review_allowed must be false")
        if row.get("required_disposition") != "compliance_review_or_owned_disposition":
            errs.append(f"p2 row {cid} must require a compliance review or owned disposition")
    missing = set(p1_by_id) - seen
    if missing:
        errs.append(f"p2 plan missing {len(missing)} uncovered contracts (e.g. {sorted(missing)[:2]})")
    return errs


def check_readme_p2(text):
    errs = []
    for token in (
        "architecture.reviews_record",
        "architecture.reviews_waive",
        "architecture.contracts_supersede",
        "distinct",
        "requester",
        "owner",
        "review date",
        "live-pending",
        "no live write" if "no live write" in text.lower() else "live-pending",
    ):
        if token not in text.lower() and token not in text:
            errs.append(f"README P2 section missing {token!r}")
    if "no live write" not in text.lower() and "No live write" not in text:
        errs.append("README does not state that no live write is claimed")
    if "architecture.reviews_record" not in text:
        errs.append("README P2 plan missing architecture.reviews_record")
    if "requester" not in text.lower() or "distinct" not in text.lower():
        errs.append("README P2 plan does not state the distinct-actor rule")
    return errs


def check_acts_p2(text, ev):
    errs = []
    if "live-pending" not in text:
        errs.append("prepared-live-acts.md does not mark the P2 acts live-pending")
    for token in (
        "architecture.reviews_record",
        "architecture.reviews_waive",
        "architecture.contracts_supersede",
        "No live write" if "No live write" in text else "no live write",
    ):
        if token not in text:
            errs.append(f"prepared-live-acts.md missing {token!r}")
    if "no live write" not in text.lower():
        errs.append("prepared-live-acts.md does not state that no live write ran")
    p1 = ev.get("p1_measurement") or {}
    missing = []
    for row in p1.get("named_uncovered_live_contracts") or []:
        cid = row.get("contract_id")
        if isinstance(cid, str) and cid not in text:
            missing.append(cid)
    if missing:
        errs.append(f"prepared-live-acts.md omits {len(missing)} uncovered contract ids (e.g. {missing[0]})")
    return errs


def run_pt2gov2():
    ev = load_evidence()
    errs = check_p2_obj(ev)
    readme = read_text(README_PATH)
    if readme.startswith("__unreadable__"):
        errs.append(f"README.md unreadable: {readme}")
    else:
        errs.extend(check_readme_p2(readme))
    acts = read_text(ACTS_PATH)
    if acts.startswith("__unreadable__"):
        errs.append(f"prepared-live-acts.md unreadable: {acts}")
    else:
        errs.extend(check_acts_p2(acts, ev))
    if errs:
        for err in errs:
            bad(f"PT2GOV.2 {err}")
        return
    fixtures = [
        (
            "requester self-review accepted",
            lambda d: d["p2_review_disposition_plan"]["distinct_actor"].__setitem__(
                "self_review_allowed", True
            ),
            "requester self-review",
        ),
        (
            "requester self-review accepted on a row",
            lambda d: d["p2_review_disposition_plan"]["coverage"]["rows"][0].__setitem__(
                "reviewer_must_differ_from", None
            ),
            "requester self-review",
        ),
        (
            "missing actor rule",
            lambda d: d["p2_review_disposition_plan"].pop("distinct_actor"),
            "distinct-actor",
        ),
        (
            "live-write claimed",
            lambda d: d["p2_review_disposition_plan"].__setitem__("live_actions_written", True),
            "live",
        ),
        (
            "waiver owner/date requirement removed",
            lambda d: d["p2_review_disposition_plan"]["waiver"].__setitem__(
                "owner_and_review_date_required", False
            ),
            "waiver",
        ),
        (
            "missing reviews_record action",
            lambda d: d["p2_review_disposition_plan"].__setitem__(
                "actions",
                [
                    a for a in d["p2_review_disposition_plan"]["actions"]
                    if a.get("action") != "architecture.reviews_record"
                ],
            ),
            "architecture.reviews_record",
        ),
        (
            "missing uncovered contract coverage row",
            lambda d: d["p2_review_disposition_plan"]["coverage"]["rows"].pop(0),
            "p2 plan covers",
        ),
    ]
    for name, mutate, needle in fixtures:
        problem = fixture_fails(ev, mutate, needle, check_p2_obj)
        if problem:
            bad(f"PT2GOV.2 {problem}")
            return
    ok(
        "PT2GOV.2 prepared review/disposition plan names the real architecture.reviews_record "
        "action, enforces the distinct-actor rule (requester cannot self-review), names waiver "
        "(owner + review date) and closed/superseded-with-reason dispositions, covers all 100 "
        "uncovered live contracts and claims no live write; negative fixtures fail; live acts "
        "remain live-pending"
    )


# ───────────────────────────── PT2GOV.3 ─────────────────────────────

def check_p3_obj(ev):
    errs = []
    if not isinstance(ev, dict):
        return ["evidence root is not a JSON object"]
    if ev.get("__error__"):
        return [ev["__error__"]]
    errs.extend(live_honesty_errors(ev))
    plan = ev.get("p3_project_contract_plan")
    if not isinstance(plan, dict):
        return errs + ["evidence.json has no p3_project_contract_plan block"]
    if plan.get("live_actions_written") is not False:
        errs.append("live-write claimed: p3_project_contract_plan.live_actions_written must be false")
    if plan.get("live_write_claimed") is not False:
        errs.append("live-write claimed: p3 live_write_claimed must be false")
    if "live-pending" not in str(plan.get("status", "")):
        errs.append("p3_project_contract_plan.status must be live-pending")

    actions = plan.get("actions")
    if not isinstance(actions, list) or not actions:
        errs.append("p3 plan has no actions list")
        actions = []
    action_by_name = {}
    for idx, entry in enumerate(actions):
        errs.extend(check_action_entry(entry, f"p3.actions[{idx}]"))
        if isinstance(entry, dict) and isinstance(entry.get("action"), str):
            action_by_name[entry["action"]] = entry
    for needed in ("architecture.contracts_request", "architecture.contracts_approve"):
        if needed not in action_by_name:
            errs.append(f"p3 plan missing the real action {needed}")
            errs.append(f"missing {needed} registry action in p3.actions")

    arch_src = "\n".join(source_lines(ARCH_RS))
    proj_src = "\n".join(source_lines(PROJ_RS))
    if 'name = "architecture.contracts_request"' not in arch_src:
        errs.append("architecture.contracts_request is not registered in source")
    if 'name = "architecture.contracts_approve"' not in arch_src:
        errs.append("architecture.contracts_approve is not registered in source")
    if "requester_is_approver" not in arch_src:
        errs.append("source does not carry the requester_is_approver refusal")
    if "board_approval_required" not in arch_src:
        errs.append("source does not carry the board_approval_required refusal")

    explicit = plan.get("explicit_reason_path")
    if not isinstance(explicit, dict):
        errs.append("missing explicit reason path: p3 plan has no explicit_reason_path block")
    else:
        eaction = explicit.get("action")
        if not isinstance(eaction, str) or not eaction.strip():
            errs.append("explicit reason path names no action")
        else:
            if eaction not in action_by_name:
                errs.append(f"explicit reason path action {eaction} is not listed in p3.actions")
            arel, aline = action_line(eaction)
            if arel is None:
                errs.append(f"explicit reason path action {eaction} is not registered in source")
        if not isinstance(explicit.get("meta_key"), str) or not explicit["meta_key"].strip():
            errs.append("explicit reason path names no meta_key")
        if explicit.get("required_value") is not False:
            errs.append("explicit reason path must record required=false (no contract invented)")
        fields = explicit.get("fields_required") or []
        for field in ("required", "reason", "recorded_by", "recorded_at"):
            if field not in fields:
                errs.append(f"explicit reason path fields_required missing {field}")
        rule = str(explicit.get("rule", "")).lower()
        if "explicit" not in rule or "reason" not in rule:
            errs.append("explicit reason path rule must name the explicit recorded reason")
        if "no contract" not in rule and "no live contract" not in rule:
            errs.append("explicit reason path must state that no contract is invented")

    rules = plan.get("rules")
    if not isinstance(rules, dict):
        errs.append("p3 plan has no rules block")
    else:
        for flag in (
            "no_invented_contract",
            "no_invented_status",
            "approver_must_differ_from_requester",
            "requester_is_approver_refused",
        ):
            if rules.get(flag) is not True:
                errs.append(f"p3 rules.{flag} must be true")
        if rules.get("approver_must_differ_from_requester") is not True:
            errs.append("p3 rules must enforce approver != requester")

    kind_map = plan.get("contract_kind_by_phase")
    if kind_map != KIND_BY_PHASE:
        errs.append("p3 contract_kind_by_phase must match the live adm_profile mapping a/f/g/h")
    gate_req = " ".join(plan.get("phase_g_gate_requires") or [])
    if "delivery_contract" not in gate_req or "statement_of_intent" not in gate_req:
        errs.append("p3 phase_g_gate_requires must name delivery_contract and statement_of_intent")

    p1 = ev.get("p1_measurement") or {}
    p1_projects = p1.get("named_projects_without_live_contract") or []
    p1_by_key = {r.get("project_key"): r for r in p1_projects if isinstance(r, dict)}
    cov = plan.get("coverage")
    if not isinstance(cov, dict):
        return errs + ["p3 plan has no coverage block"]
    rows = cov.get("rows")
    if not isinstance(rows, list):
        return errs + ["p3 coverage.rows is missing"]
    if cov.get("projects_without_live_contract_total") != len(rows):
        errs.append("p3 coverage.projects_without_live_contract_total does not match rows length")
    if len(rows) != len(p1_projects):
        errs.append(
            f"p3 plan covers {len(rows)} projects; P1 names {len(p1_projects)} projects without "
            "a live contract"
        )
    req_count = 0
    reason_count = 0
    seen = set()
    for idx, row in enumerate(rows):
        if not isinstance(row, dict):
            errs.append(f"p3 coverage.rows[{idx}] is not an object")
            continue
        key = row.get("project_key")
        if not isinstance(key, str) or not key.strip():
            errs.append(f"p3 coverage.rows[{idx}] has no project_key")
            continue
        if key in seen:
            errs.append(f"p3 plan repeats project {key}")
        seen.add(key)
        if key not in p1_by_key:
            errs.append(f"p3 plan names project {key} not in the P1 project list")
            continue
        for invented in INVENTED_KEYS:
            if row.get(invented):
                errs.append(f"invented contract/status field {invented} on project {key}")
        if row.get("live_status") != "live-pending":
            errs.append(f"p3 row {key} live_status must be live-pending")
        path = row.get("plan_path")
        if path not in ALLOWED_PLAN_PATHS:
            errs.append(f"p3 row {key} has unknown plan_path {path!r}")
            continue
        kinds = row.get("required_contract_kinds")
        if not isinstance(kinds, list):
            errs.append(f"p3 row {key} required_contract_kinds must be a list")
            kinds = []
        if path == "request_and_approve_contract":
            req_count += 1
            if not kinds:
                errs.append(f"p3 row {key} requires a contract but names no kind")
            for kind in kinds:
                if kind not in CONTRACT_KINDS:
                    errs.append(f"p3 row {key} names invented contract kind {kind!r}")
        else:
            reason_count += 1
            if kinds:
                errs.append(
                    f"invented contract for project {key}: plan path records no contract required "
                    f"but required_contract_kinds names {kinds}"
                )
            reason = row.get("proposed_reason")
            if not isinstance(reason, str) or len(reason.strip()) < 10:
                errs.append(f"p3 row {key} records no explicit reason why no contract is required")
            if row.get("reason_status") != "prepared-pending":
                errs.append(f"p3 row {key} explicit reason must be prepared-pending, not recorded")
            if row.get("status") == "active" and row.get("adm_phase") is None:
                low = (reason or "").lower()
                if "not evidence" not in low or ("null" not in low and "not recorded" not in low):
                    errs.append(
                        f"p3 row {key}: active null adm_phase must be recorded as a measurement "
                        "gap (not evidence no contract is required)"
                    )
                if "no live contract is required at this phase" in low:
                    errs.append(
                        f"p3 row {key}: active null adm_phase claimed no live contract is required"
                    )
    missing = set(p1_by_key) - seen
    if missing:
        errs.append(f"p3 plan missing {len(missing)} projects (e.g. {sorted(missing)[:2]})")
    if cov.get("request_and_approve_count") != req_count:
        errs.append("p3 coverage.request_and_approve_count does not match the rows")
    if cov.get("record_explicit_reason_count") != reason_count:
        errs.append("p3 coverage.record_explicit_reason_count does not match the rows")
    return errs


def check_readme_p3(text):
    errs = []
    for token in (
        "architecture.contracts_request",
        "architecture.contracts_approve",
        "explicit reason",
        "live-pending",
        "architecture_contract_disposition",
    ):
        if token not in text:
            errs.append(f"README P3 plan missing {token!r}")
    if "no contract" not in text.lower() and "invented" not in text.lower():
        errs.append("README P3 plan does not refuse an invented contract")
    return errs


def check_acts_p3(text, ev):
    errs = []
    if "live-pending" not in text:
        errs.append("prepared-live-acts.md does not mark the P3 acts live-pending")
    for token in (
        "architecture.contracts_request",
        "architecture.contracts_approve",
        "architecture_contract_disposition",
        "explicit reason",
    ):
        if token not in text:
            errs.append(f"prepared-live-acts.md missing {token!r}")
    if "no live write" not in text.lower():
        errs.append("prepared-live-acts.md does not state that no live write ran")
    p1 = ev.get("p1_measurement") or {}
    missing = []
    for row in p1.get("named_projects_without_live_contract") or []:
        key = row.get("project_key")
        if isinstance(key, str) and key not in text:
            missing.append(key)
    if missing:
        errs.append(f"prepared-live-acts.md omits {len(missing)} projects (e.g. {missing[0]})")
    return errs


def run_pt2gov3():
    ev = load_evidence()
    errs = check_p3_obj(ev)
    readme = read_text(README_PATH)
    if readme.startswith("__unreadable__"):
        errs.append(f"README.md unreadable: {readme}")
    else:
        errs.extend(check_readme_p3(readme))
    acts = read_text(ACTS_PATH)
    if acts.startswith("__unreadable__"):
        errs.append(f"prepared-live-acts.md unreadable: {acts}")
    else:
        errs.extend(check_acts_p3(acts, ev))
    if errs:
        for err in errs:
            bad(f"PT2GOV.3 {err}")
        return
    fixtures = [
        (
            "invented contract for a project that needs none",
            lambda d: _mutate_reason_row(
                d,
                lambda r: r.update({
                    "contract_id": "01a00000-0000-7000-8000-000000000000",
                    "required_contract_kinds": ["statement_of_architecture_work"],
                }),
            ),
            "invented contract",
        ),
        (
            "missing contracts_request action",
            lambda d: d["p3_project_contract_plan"].__setitem__(
                "actions",
                [
                    a for a in d["p3_project_contract_plan"]["actions"]
                    if a.get("action") != "architecture.contracts_request"
                ],
            ),
            "contracts_request",
        ),
        (
            "missing contracts_approve action",
            lambda d: d["p3_project_contract_plan"].__setitem__(
                "actions",
                [
                    a for a in d["p3_project_contract_plan"]["actions"]
                    if a.get("action") != "architecture.contracts_approve"
                ],
            ),
            "contracts_approve",
        ),
        (
            "missing explicit reason path",
            lambda d: d["p3_project_contract_plan"].pop("explicit_reason_path"),
            "explicit reason",
        ),
        (
            "live-write claimed",
            lambda d: d["p3_project_contract_plan"].__setitem__("live_actions_written", True),
            "live",
        ),
        (
            "project needing none marked for a contract",
            lambda d: _mutate_reason_row(
                d, lambda r: r.__setitem__("required_contract_kinds", ["delivery_contract"])
            ),
            "invented contract",
        ),
        (
            "missing project coverage row",
            lambda d: d["p3_project_contract_plan"]["coverage"]["rows"].pop(0),
            "p3 plan covers",
        ),
        (
            "null adm_phase claimed no contract required",
            lambda d: next(
                r for r in d["p3_project_contract_plan"]["coverage"]["rows"]
                if r.get("status") == "active" and r.get("adm_phase") is None
            ).__setitem__(
                "proposed_reason",
                "Phase no adm_phase recorded is not mapped; no live contract is required at this phase.",
            ),
            "null adm_phase",
        ),
    ]
    for name, mutate, needle in fixtures:
        problem = fixture_fails(ev, mutate, needle, check_p3_obj)
        if problem:
            bad(f"PT2GOV.3 {problem}")
            return
    ok(
        "PT2GOV.3 prepared project contract-gap plan names architecture.contracts_request and "
        "architecture.contracts_approve plus the explicit-reason path, covers all 73 projects "
        "without a live contract, and invents no contract or status; negative fixtures fail; "
        "live acts remain live-pending"
    )


def _mutate_reason_row(ev, fn):
    rows = ev["p3_project_contract_plan"]["coverage"]["rows"]
    for row in rows:
        if row.get("plan_path") == "record_explicit_reason_no_live_contract_required":
            fn(row)
            return
    fn(rows[0])


if scenario == "PT2GOV.1":
    run_pt2gov1()
elif scenario == "PT2GOV.2":
    run_pt2gov2()
elif scenario == "PT2GOV.3":
    run_pt2gov3()
else:
    run_pt2gov1()
    run_pt2gov2()
    run_pt2gov3()

sys.exit(1 if fail else 0)
PY
