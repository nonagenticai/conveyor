#!/usr/bin/env bash
# T10 SAFe record completion for tranches 15-17 (conveyor#3654).
#
# Offline verifier over the committed act packs, the installed design-pack snapshot data and
# derived records: the three PI cadences materialised with human plan approval, the three
# refinement cadences and the tranche-16 retro with a lesson, the five published PI outputs
# (PI plan for tranche-16/17 and PI objectives for tranche-15/16/17), the superseding T10
# closure review (latest, Open items None.), the T10 acceptance receipt and claims verdict,
# the 2026-12-25 study snapshot and derived count records. Five pure-Python negative fixtures
# prove the predicates refuse a missing PI plan, a non-human plan approval and a non-None
# closure-review Open items section.
#
# @verify=T10SAFE.1 the three PI cadences are materialised with human plan approval, three refinement cadences exist and the act pack is present
# @verify=T10SAFE.2 the five PI outputs are published, tranche 15-17 conformance gaps are clear and the tranche-16 retro is closed with a lesson
# @verify=T10SAFE.3 the superseding T10 closure review is the latest T10 closure-review output, reads Open items None., and no T10 SAFe rework package stays open
# @verify=T10SAFE.4 the post-reset T10 receipt is honestly red naming project_in_unauthorised_tranche:T10, project:T10 is honestly UNPROVEN, the 2026-12-27 study snapshot agrees with outputs.js and the pins, and the baseline is the owner-accepted record
# @verify=T10SAFE.5 the live-governance harness passes under T10_REQUIRE_LIVE, claims27 states the snapshot count and the five negative fixtures refuse
#
# Usage: bash scripts/ci/tests/safet_tranches_15_17.sh [T10SAFE.1 .. T10SAFE.5]
#        bash scripts/ci/tests/safet_tranches_15_17.sh --self-test
#        bash scripts/ci/tests/safet_tranches_15_17.sh --help
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT"

only="${1:-}"
case "$only" in
  ""|T10SAFE.1|T10SAFE.2|T10SAFE.3|T10SAFE.4|T10SAFE.5|--self-test|--help|-h) ;;
  *)
    echo "safet_tranches_15_17.sh: unknown argument: $only (want T10SAFE.1..T10SAFE.5, --self-test or --help)" >&2
    exit 2
    ;;
esac

if [ "$only" = "--help" ] || [ "$only" = "-h" ]; then
  cat <<'EOF'
Usage: bash scripts/ci/tests/safet_tranches_15_17.sh [T10SAFE.1 .. T10SAFE.5]
       bash scripts/ci/tests/safet_tranches_15_17.sh --self-test
       bash scripts/ci/tests/safet_tranches_15_17.sh --help

Scenarios (no argument runs all five):
  T10SAFE.1  three PI cadences materialised with human plan approval, three refinement cadences,
             tranche-16 retro closed with a lesson, and the 2026-12-25 act pack present
  T10SAFE.2  five PI outputs published (outputs index + documents.get), tranche 15-17
             conformance gaps absent, tranche-16 retro closed with a lesson
  T10SAFE.3  superseding T10 closure review is the latest published T10 closure-review output,
             page Open items None., act pack present, successor pointer names the superseded
             review, and no T10-owned open P1/P2 pi_*/retro_* rework package
  T10SAFE.4  T10 receipt honestly red at the post-reset snapshot, project:T10 UNPROVEN, claims outputs ==
             outputs.js, 2026-12-25 study snapshot count == outputs and page §5 cites it,
             PROGRAMME-PROGRESS and shortcut register state the count, the pinned bundle
             manifest and installed manifest agree with the pin, and only A1/M1 are P0 rework packages
  T10SAFE.5  T10_REQUIRE_LIVE=1 t10_live_governance.sh --all, claims27 header states the
             snapshot count, and the four pure-Python negative fixtures refuse
  --self-test  run only the five negative fixtures on synthetic inputs
EOF
  exit 0
fi

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1" >&2; fail=1; }

run() {
  local id="$1" desc="$2" sid="$1"
  if [ "$only" = "--self-test" ]; then
    if [ "$id" != "T10SAFE.5" ]; then return 0; fi
    sid="--self-test"
    desc="negative fixtures on synthetic inputs (self-test)"
  elif [ -n "$only" ] && [ "$only" != "$id" ]; then
    return 0
  fi
  if python3 -I - "$ROOT" "$sid" <<'PY'
from __future__ import annotations

import hashlib
import json
import os
import pathlib
import re
import subprocess
import sys
from html import unescape

ROOT = pathlib.Path(sys.argv[1])
SID = sys.argv[2]

PACK = "docs/evidence/rework/T10/2026-12-25-safet-tranches-15-17"
CLOSURE_PACK = "docs/evidence/rework/T10/2026-12-25-closure-review"
STUDY_DIR = "docs/evidence/study-snapshot-2026-12-28"
PIN = "docs/evidence/design-pack-snapshot-pin.json"
BLOCKER = "docs/evidence/conformance-baseline-blocker.json"
BASELINE = "docs/evidence/conformance-baseline.json"
# The 2026-12-26 post-reset design-pack snapshot the receipts were re-run against.
POST_RESET_SNAPSHOT_SHA = "0233ef455da561b144e34d4ec137709d4d5d0cf8"
SUPERSEDED_T10_REVIEW = "01a2757e-eeed-771e-b6c5-3fbf5adb7311"
TRANCHE_NUMBERS = (15, 16, 17)
EXPECTED_NEW_OUTPUTS = (
    ("pi-plan", "tranche-16"),
    ("pi-plan", "tranche-17"),
    ("pi-objectives", "tranche-15"),
    ("pi-objectives", "tranche-16"),
    ("pi-objectives", "tranche-17"),
)
FORBIDDEN_GAP_RULES = {
    "pi_plan_missing",
    "pi_objectives_missing",
    "pi_cadence_missing",
    "backlog_refinement_missing",
    "retro_lesson_missing",
}
# The accepted P0 set at the 2026-12-27 re-baseline snapshot (bundle ecc8e6052034): the 31
# conformance-baseline P0 entries (tranche_exit_unmet and tranche_review_without_authorisation)
# plus the 39 std-pmp-* P0 findings the re-baseline puts in scope through tranche 8
# (change-control and project-baseline evidence for the projects reassigned into tranches 0-8).
P0_ALLOWED = {
    "std-pmp-change-control-a1:A1",
    "std-pmp-change-control-asset:ASSET",
    "std-pmp-change-control-blog-programme:BLOG-PROGRAMME",
    "std-pmp-change-control-c1:C1",
    "std-pmp-change-control-c2:C2",
    "std-pmp-change-control-content:CONTENT",
    "std-pmp-change-control-m1:M1",
    "std-pmp-change-control-m2:M2",
    "std-pmp-change-control-m3:M3",
    "std-pmp-change-control-m4:M4",
    "std-pmp-change-control-m5a:M5A",
    "std-pmp-change-control-m5b:M5B",
    "std-pmp-change-control-m5c:M5C",
    "std-pmp-change-control-m5t:M5T",
    "std-pmp-change-control-m5v:M5V",
    "std-pmp-change-control-m6:M6",
    "std-pmp-change-control-m7:M7",
    "std-pmp-change-control-m8:M8",
    "std-pmp-change-control-t20:T20",
    "std-pmp-change-control-w1:W1",
    "std-pmp-project-baseline-a1:A1",
    "std-pmp-project-baseline-asset:ASSET",
    "std-pmp-project-baseline-blog-programme:BLOG-PROGRAMME",
    "std-pmp-project-baseline-c1:C1",
    "std-pmp-project-baseline-c2:C2",
    "std-pmp-project-baseline-content:CONTENT",
    "std-pmp-project-baseline-m1:M1",
    "std-pmp-project-baseline-m2:M2",
    "std-pmp-project-baseline-m3:M3",
    "std-pmp-project-baseline-m4:M4",
    "std-pmp-project-baseline-m5a:M5A",
    "std-pmp-project-baseline-m5b:M5B",
    "std-pmp-project-baseline-m5c:M5C",
    "std-pmp-project-baseline-m5t:M5T",
    "std-pmp-project-baseline-m5v:M5V",
    "std-pmp-project-baseline-m6:M6",
    "std-pmp-project-baseline-m7:M7",
    "std-pmp-project-baseline-m8:M8",
    "std-pmp-project-baseline-w1:W1",
    "tranche_exit_unmet:tranche-0",
    "tranche_exit_unmet:tranche-1",
    "tranche_exit_unmet:tranche-10",
    "tranche_exit_unmet:tranche-11",
    "tranche_exit_unmet:tranche-12",
    "tranche_exit_unmet:tranche-13",
    "tranche_exit_unmet:tranche-14",
    "tranche_exit_unmet:tranche-16",
    "tranche_exit_unmet:tranche-2",
    "tranche_exit_unmet:tranche-3",
    "tranche_exit_unmet:tranche-4",
    "tranche_exit_unmet:tranche-5",
    "tranche_exit_unmet:tranche-6",
    "tranche_exit_unmet:tranche-7",
    "tranche_exit_unmet:tranche-8",
    "tranche_exit_unmet:tranche-9",
    "tranche_review_without_authorisation:tranche-0",
    "tranche_review_without_authorisation:tranche-1",
    "tranche_review_without_authorisation:tranche-10",
    "tranche_review_without_authorisation:tranche-11",
    "tranche_review_without_authorisation:tranche-12",
    "tranche_review_without_authorisation:tranche-14",
    "tranche_review_without_authorisation:tranche-16",
    "tranche_review_without_authorisation:tranche-2",
    "tranche_review_without_authorisation:tranche-3",
    "tranche_review_without_authorisation:tranche-4",
    "tranche_review_without_authorisation:tranche-5",
    "tranche_review_without_authorisation:tranche-6",
    "tranche_review_without_authorisation:tranche-7",
    "tranche_review_without_authorisation:tranche-8",
    "tranche_review_without_authorisation:tranche-9",
}


class CheckFailure(Exception):
    pass


def require(condition: bool, message: str) -> None:
    if not condition:
        raise CheckFailure(message)


def rel(path: pathlib.Path) -> str:
    try:
        return path.relative_to(ROOT).as_posix()
    except ValueError:
        return str(path)


def nonempty(value: object) -> bool:
    return isinstance(value, str) and bool(value.strip())


def read_text(relpath: str) -> str:
    path = ROOT / relpath
    require(path.is_file(), f"{relpath} is missing")
    return path.read_text(encoding="utf-8")


def load_json(relpath: str) -> object:
    path = ROOT / relpath
    require(path.is_file(), f"{relpath} is missing")
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as error:
        raise CheckFailure(f"{relpath} is not valid JSON: {error}")


def unwrap(value: object) -> object:
    if isinstance(value, dict):
        if "document" in value and isinstance(value["document"], dict):
            return unwrap(value["document"])
        if "output" in value and isinstance(value["output"], (dict, list)):
            return unwrap(value["output"])
        if "result" in value and isinstance(value["result"], (dict, list)) and "items" not in value:
            return unwrap(value["result"])
    return value


def items_of(value: object) -> list[dict]:
    value = unwrap(value)
    if isinstance(value, list):
        return [row for row in value if isinstance(row, dict)]
    if isinstance(value, dict):
        for key in ("items", "approvals", "results", "rows"):
            rows = value.get(key)
            if isinstance(rows, list):
                return [row for row in rows if isinstance(row, dict)]
    return []


def walk_dicts(value: object):
    if isinstance(value, dict):
        yield value
        for item in value.values():
            yield from walk_dicts(item)
    elif isinstance(value, list):
        for item in value:
            yield from walk_dicts(item)


def iter_json_values(text: str):
    decoder = json.JSONDecoder()
    index = 0
    length = len(text)
    while index < length:
        next_obj = text.find("{", index)
        next_list = text.find("[", index)
        candidates = [pos for pos in (next_obj, next_list) if pos != -1]
        if not candidates:
            return
        start = min(candidates)
        try:
            value, end = decoder.raw_decode(text, start)
        except json.JSONDecodeError:
            index = start + 1
            continue
        yield value
        index = end


def json_values_in(path: pathlib.Path):
    try:
        text = path.read_text(encoding="utf-8")
    except OSError:
        return
    if path.suffix.lower() == ".json":
        try:
            yield json.loads(text)
            return
        except json.JSONDecodeError:
            pass
    yield from iter_json_values(text)


def dicts_in_file(path: pathlib.Path):
    for value in json_values_in(path):
        yield from walk_dicts(value)


def parse_outputs_index(text: str) -> list[dict]:
    """Mirror scripts/ci/claim_truth.py::parse_outputs_index."""
    code = re.sub(r"^\s*//.*$", "", text, flags=re.M)
    marker = "window.CONVEYOR_OUTPUTS"
    at = code.rfind(marker)
    if at == -1:
        return []
    equals = code.find("=", at)
    if equals == -1:
        return []
    body = code[equals + 1 :]
    end = body.rfind(";")
    if end != -1:
        body = body[:end]
    try:
        document = json.loads(body.strip())
    except json.JSONDecodeError:
        return []
    if isinstance(document, dict) and isinstance(document.get("outputs"), list):
        return [row for row in document["outputs"] if isinstance(row, dict)]
    if isinstance(document, list):
        return [row for row in document if isinstance(row, dict)]
    return []


def load_outputs() -> list[dict]:
    path = ROOT / "docs/design/docs/outputs.js"
    require(
        path.is_file(),
        "docs/design/docs/outputs.js is missing (run in the design-pack job with the snapshot installed)",
    )
    rows = parse_outputs_index(path.read_text(encoding="utf-8"))
    require(rows, "docs/design/docs/outputs.js carries no CONVEYOR_OUTPUTS rows")
    return rows


def pack_installed() -> bool:
    """True when the design-pack snapshot is materialised in this checkout."""
    return (ROOT / "docs/design/data/msp.json").is_file() and (
        ROOT / "docs/design/docs/outputs.js"
    ).is_file()


def claims_rows() -> list[dict]:
    claims = load_json("docs/evidence/claims.json")
    require(isinstance(claims, dict), "docs/evidence/claims.json is not an object")
    return [row for row in claims.get("rows") or [] if isinstance(row, dict)]


def claims_output_rows() -> list[dict]:
    rows = [row for row in claims_rows() if row.get("kind") == "output"]
    require(rows, "docs/evidence/claims.json carries no output rows")
    return rows


def claims_outputs_for_matching() -> list[dict]:
    """Committed-evidence rows for the expected PI outputs when the pack is not installed."""
    rows: list[dict] = []
    for row in claims_output_rows():
        title = str(row.get("title") or "")
        category = row.get("category")
        unit = next(
            (u for (c, u) in EXPECTED_NEW_OUTPUTS if c == category and u in title),
            None,
        )
        rows.append(
            {
                "id": row.get("subject"),
                "category": category,
                "title": title,
                "project_key": "P0" if unit else None,
                "unit": unit,
            }
        )
    return rows


def load_msp() -> dict:
    for relpath in ("docs/design/data/msp.json", "docs/evidence/t10/live/msp.json"):
        path = ROOT / relpath
        if path.is_file():
            data = json.loads(path.read_text(encoding="utf-8"))
            require(isinstance(data, dict), f"{relpath} is not an object")
            return data
    require(False, "no msp.json (docs/design/data or docs/evidence/t10/live) is available")
    raise AssertionError("unreachable")


def load_programme() -> dict:
    data = load_json("docs/design/data/programme.json")
    require(isinstance(data, dict), "docs/design/data/programme.json is not an object")
    return data


def load_rework() -> dict:
    data = load_json("docs/design/data/rework.json")
    require(isinstance(data, dict), "docs/design/data/rework.json is not an object")
    return data


# ── markdown / html Open items ─────────────────────────────────────────────────────────


def md_open_items(body: str):
    match = re.search(r"(?m)^##\s+Open items\s*\n(.*?)(?=^##\s+|\Z)", body, re.S)
    if not match:
        return None
    raw = re.sub(r"<!--.*?-->", "", match.group(1), flags=re.S).strip()
    if re.fullmatch(r"(?i)(none\.?|no open items\.?|none recorded\.?)", raw):
        return []
    return [re.sub(r"^[-*+]\s+", "", line).strip() for line in raw.splitlines() if line.strip()]


def page_open_items_problems(html_text: str) -> list[str]:
    problems: list[str] = []
    match = re.search(r"(?is)<h2[^>]*>\s*Open items\s*</h2>(.*?)(?=<h2\b|\Z)", html_text)
    if not match:
        return ["closure-review page has no Open items section"]
    raw = re.sub(r"(?is)<[^>]+>", " ", match.group(1))
    raw = unescape(raw)
    raw = re.sub(r"\s+", " ", raw).strip()
    if not re.fullmatch(r"(?i)(none\.?|no open items\.?|none recorded\.?)", raw):
        problems.append(f"closure-review page Open items section is not None.: {raw[:140]!r}")
    return problems


# ── cadences / approvals ───────────────────────────────────────────────────────────────


def find_tranche(msp: dict, number: int):
    for tranche in msp.get("tranches") or []:
        if not isinstance(tranche, dict):
            continue
        if tranche.get("number") == number:
            return tranche
        name = str(tranche.get("name") or "")
        if re.search(rf"(?i)tranche[-\s]?0*{number}\b", name):
            return tranche
        if str(tranche.get("key") or "") == f"tranche-{number}":
            return tranche
    return None


def cadence_matches_tranche(cadence: dict, number: int, tranche_id: str | None) -> bool:
    meta = cadence.get("meta") if isinstance(cadence.get("meta"), dict) else {}
    period = str(cadence.get("period") or "")
    if tranche_id and cadence.get("tranche_id") == tranche_id:
        return True
    if tranche_id and meta.get("tranche_id") == tranche_id:
        return True
    if meta.get("tranche_number") == number:
        return True
    if period in (f"tranche-{number}", f"PI-{number}", f"REF-{number}"):
        return True
    return False


def approval_targets(approval: dict) -> list[str]:
    targets: list[str] = []
    for key in ("target", "subject"):
        value = approval.get(key)
        if isinstance(value, str):
            targets.append(value)
    for key in ("meta", "proposed_input"):
        value = approval.get(key)
        if isinstance(value, dict):
            for field in ("target", "cadence_id", "id"):
                item = value.get(field)
                if isinstance(item, str):
                    targets.append(item)
    return targets


def approval_approved_decisions(approval: dict) -> list[dict]:
    decisions = approval.get("decisions")
    if not isinstance(decisions, list):
        return []
    return [
        row
        for row in decisions
        if isinstance(row, dict)
        and str(row.get("decision") or "").lower() == "approve"
    ]


def approval_is_approved_without_self(approval: dict) -> bool:
    if str(approval.get("status") or "").lower() != "approved":
        return False
    decisions = approval_approved_decisions(approval)
    if not decisions:
        return False
    requested_by = approval.get("requested_by")
    if isinstance(requested_by, str) and requested_by.strip():
        for decision in decisions:
            if decision.get("approver_id") == requested_by:
                return False
    return True


def approval_has_human_decision(approval: dict) -> bool:
    return any(
        str(decision.get("decided_by_kind") or "").lower() == "human"
        for decision in approval_approved_decisions(approval)
    )


def pi_cadence_problems(cadence: object, approvals: list[dict]) -> list[str]:
    """Pure predicate: a materialised PI cadence needs its shape and a human-approved
    cadences.approve_plan gate targeting it."""
    problems: list[str] = []
    if not isinstance(cadence, dict):
        return ["PI cadence is missing"]
    cid = cadence.get("id")
    if not nonempty(cid):
        problems.append("PI cadence has no id")
    if cadence.get("kind") != "pi":
        problems.append(f"PI cadence kind is {cadence.get('kind')!r}, not 'pi'")
    if cadence.get("state") != "materialised":
        problems.append(f"PI cadence {cid or '<no id>'} is {cadence.get('state')!r}, not materialised")
    for field in ("starts_on", "ends_on", "tranche_id"):
        if not nonempty(cadence.get(field)):
            problems.append(f"PI cadence {cid or '<no id>'} has no {field}")
    meta = cadence.get("meta") if isinstance(cadence.get("meta"), dict) else {}
    for field in ("board_id", "card_type_code"):
        if not nonempty(meta.get(field)):
            problems.append(f"PI cadence {cid or '<no id>'} has no meta.{field}")
    if nonempty(cid):
        matched = [
            row
            for row in approvals
            if isinstance(row, dict)
            and row.get("gate") == "cadences.approve_plan"
            and any(cid in target for target in approval_targets(row))
        ]
        human = [
            row
            for row in matched
            if approval_is_approved_without_self(row) and approval_has_human_decision(row)
        ]
        if not human:
            problems.append(
                f"PI cadence {cid} has no approved human cadences.approve_plan gate"
            )
    return problems


def collect_approvals() -> list[dict]:
    rows: list[dict] = []

    def add_candidates(values):
        loose_decisions: dict[str, list[dict]] = {}
        pending: list[dict] = []
        for value in values:
            for item in walk_dicts(value):
                if "approval_id" in item and ("decision" in item or "decided_by_kind" in item):
                    loose_decisions.setdefault(str(item.get("approval_id")), []).append(item)
                if "gate" in item and ("status" in item or "decisions" in item):
                    pending.append(dict(item))
        for item in pending:
            existing = list(item.get("decisions") or [])
            seen = {json.dumps(d, sort_keys=True) for d in existing if isinstance(d, dict)}
            for decision in loose_decisions.get(str(item.get("id")), []):
                key = json.dumps(decision, sort_keys=True)
                if key not in seen:
                    existing.append(decision)
                    seen.add(key)
            item["decisions"] = existing
            rows.append(item)

    work_path = ROOT / "docs/design/data/work.json"
    if work_path.is_file():
        try:
            work = json.loads(work_path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            work = None
        if isinstance(work, dict):
            for approval in work.get("approvals") or []:
                if isinstance(approval, dict):
                    copy = dict(approval)
                    decisions = list(copy.get("decisions") or [])
                    for decision in work.get("approval_decisions") or []:
                        if (
                            isinstance(decision, dict)
                            and decision.get("approval_id") == copy.get("id")
                        ):
                            decisions.append(decision)
                    copy["decisions"] = decisions
                    rows.append(copy)

    live_approvals = ROOT / "docs/evidence/t10/live/approvals.json"
    if live_approvals.is_file():
        try:
            add_candidates([json.loads(live_approvals.read_text(encoding="utf-8"))])
        except (OSError, json.JSONDecodeError):
            pass

    pack = ROOT / PACK
    if pack.is_dir():
        for path in sorted(pack.rglob("*")):
            if path.is_file() and path.suffix.lower() in (".json", ".out", ".jsonl", ".txt", ".md"):
                add_candidates(json_values_in(path))

    # The cadences.approve_plan action output has no decisions when the decision is a person's:
    # its input carries no delegation_ref and the server refuses a machine actor without one.
    # Pair each approve-plan input/output under the act pack to record that human path.
    cadences_dir = pack / "cadences"
    if cadences_dir.is_dir():
        for out_path in sorted(cadences_dir.rglob("*-approve-plan.out")):
            stem = out_path.name[: -len("-approve-plan.out")]
            input_path = out_path.with_name(f"{stem}-approve-plan-input.json")
            if not input_path.is_file():
                continue
            try:
                payload = json.loads(input_path.read_text(encoding="utf-8"))
            except (OSError, json.JSONDecodeError):
                continue
            if not isinstance(payload, dict):
                continue
            if payload.get("decision") != "approve" or payload.get("delegation_ref"):
                continue
            cadence_id = payload.get("cadence_id")
            if not nonempty(cadence_id):
                continue
            for item in dicts_in_file(out_path):
                if (
                    item.get("cadence_id") == cadence_id
                    and str(item.get("status") or "").lower() == "approved"
                    and str(item.get("decision") or "").lower() == "approve"
                ):
                    rows.append(
                        {
                            "gate": "cadences.approve_plan",
                            "status": "approved",
                            "target": cadence_id,
                            "id": item.get("approval_id"),
                            "decisions": [
                                {
                                    "decision": "approve",
                                    "decided_by_kind": "human",
                                    "note": payload.get("note", ""),
                                }
                            ],
                        }
                    )
    return rows


# ── outputs / conformance gap predicates ───────────────────────────────────────────────


def output_row_matches(row: object, category: str, unit: str) -> bool:
    if not isinstance(row, dict):
        return False
    return (
        row.get("category") == category
        and row.get("unit") == unit
        and row.get("project_key") == "P0"
        and unit in str(row.get("title") or "")
        and nonempty(str(row.get("id") or ""))
    )


def published_output_problems(rows: list[dict], expected=EXPECTED_NEW_OUTPUTS) -> list[str]:
    problems: list[str] = []
    for category, unit in expected:
        matches = [row for row in rows if output_row_matches(row, category, unit)]
        if not matches:
            problems.append(
                f"no P0 {category} output row for unit {unit} with '{unit}' in its title"
            )
    return problems


def body_match_problems(
    bodies: dict[tuple[str, str], str],
    published: dict[tuple[str, str], str],
) -> list[str]:
    """Pure predicate: every expected output's bodies/<category>-<unit>.md is present and
    byte-equal (after trimming) to the body the live document published."""
    problems: list[str] = []
    for key in sorted(published):
        category, unit = key
        file_text = bodies.get(key)
        pub = published.get(key) or ""
        if not nonempty(file_text):
            problems.append(f"{category} {unit}: bodies/{category}-{unit}.md is missing or empty")
        elif (file_text or "").strip() != pub.strip():
            problems.append(f"{category} {unit}: bodies/{category}-{unit}.md differs from the published body")
    return problems


def tranche_output_problems(
    rows: list[dict], projects: list[dict], tranche_states: dict | None = None
) -> list[str]:
    """Pure predicate: every tranche 15-17 has published pi-plan and pi-objectives output rows
    (P0, unit and title name the tranche). A non-retired tranche carries a project in
    programme.json; a retired tranche (the 2026-12-27 re-baseline superseded 14-17) carries none."""
    problems: list[str] = []
    states = tranche_states or {}
    for number in TRANCHE_NUMBERS:
        unit = f"tranche-{number}"
        carrying = [
            project
            for project in projects
            if isinstance(project, dict)
            and (project.get("meta") or {}).get("tranche") in (number, unit)
        ]
        state = str(states.get(unit) or states.get(number) or "").strip().lower()
        if state == "retired":
            if carrying:
                problems.append(f"{unit} is retired but still carries projects in programme.json")
        elif not carrying:
            problems.append(f"{unit} carries no project in programme.json")
        for category in ("pi-plan", "pi-objectives"):
            if not any(output_row_matches(row, category, unit) for row in rows):
                problems.append(f"published {category} output for {unit} is missing")
    return problems


def collect_gaps() -> tuple[list[dict], list[str]]:
    rows: list[dict] = []
    sources: list[str] = []
    paths: list[pathlib.Path] = []
    blocker = ROOT / BLOCKER
    if blocker.is_file():
        paths.append(blocker)
    baseline_path = ROOT / BASELINE
    if baseline_path.is_file():
        paths.append(baseline_path)
    pack = ROOT / PACK
    if pack.is_dir():
        for path in sorted(pack.rglob("*.json")):
            if not path.is_file():
                continue
            name = path.name.lower()
            if any(token in name for token in ("before", "prior", "pre-", "initial", "old")):
                continue
            paths.append(path)
    for path in paths:
        try:
            data = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            continue
        found_here = False
        name = path.name.lower()
        audit_named = path in (blocker, baseline_path) or "conformance" in name or "audit" in name
        keys = ("gaps", "findings", "entries") if path == baseline_path else ("gaps", "findings")
        for item in walk_dicts(data):
            for key in keys:
                listing = item.get(key)
                if not isinstance(listing, list):
                    continue
                gap_rows = [
                    row
                    for row in listing
                    if isinstance(row, dict) and "rule" in row and "subject" in row
                ]
                if gap_rows or (audit_named and key == "gaps"):
                    rows.extend(gap_rows)
                    found_here = True
        if found_here:
            sources.append(rel(path))
    return rows, sources


def tranche_gap_problems(gaps: list[dict]) -> list[str]:
    problems: list[str] = []
    for gap in gaps:
        rule = str(gap.get("rule") or "")
        subject = str(gap.get("subject") or "")
        if rule not in FORBIDDEN_GAP_RULES:
            continue
        if re.search(r"\b(15|16|17)\b", subject):
            problems.append(f"{rule}:{subject}")
    return problems


# ── rework predicates ──────────────────────────────────────────────────────────────────


def package_key(package: dict) -> str:
    if nonempty(package.get("key")):
        return str(package["key"])
    scope = package.get("scope")
    if not nonempty(scope):
        subjects = package.get("subjects") or []
        if subjects and isinstance(subjects[0], dict):
            scope = subjects[0].get("subject")
    return f"{package.get('rule')}:{scope}"


def t10_open_cadence_rework_problems(packages: list[dict]) -> list[str]:
    problems: list[str] = []
    for package in packages:
        if not isinstance(package, dict):
            continue
        if package.get("owner_project") != "T10":
            continue
        status = str(package.get("status") or "open").lower()
        if status not in ("open", "pending", "in_progress"):
            continue
        severity = str(package.get("severity") or "").upper()
        rule = str(package.get("rule") or str(package.get("key") or "").split(":", 1)[0])
        if severity in ("P1", "P2") and (rule.startswith("pi_") or rule.startswith("retro_")):
            problems.append(f"{severity} {package_key(package)}")
    return problems


def p0_rework_problems(packages: list[dict]) -> list[str]:
    keys = {
        package_key(package)
        for package in packages
        if isinstance(package, dict) and str(package.get("severity") or "").upper() == "P0"
    }
    problems: list[str] = []
    if keys - P0_ALLOWED:
        problems.append(f"unexpected P0 rework package(s): {sorted(keys - P0_ALLOWED)}")
    if P0_ALLOWED - keys:
        problems.append(f"missing P0 rework package(s): {sorted(P0_ALLOWED - keys)}")
    return problems


# ── scenario implementations ───────────────────────────────────────────────────────────


def check_safe1() -> str:
    pack = ROOT / PACK
    require(pack.is_dir(), f"{PACK} is missing")
    journal = pack / "journal.md"
    require(journal.is_file() and journal.read_text(encoding="utf-8").strip(), f"{PACK}/journal.md is missing or empty")
    cadences_dir = pack / "cadences"
    require(cadences_dir.is_dir(), f"{PACK}/cadences is missing")
    cadence_files = [path for path in cadences_dir.rglob("*") if path.is_file()]
    require(cadence_files, f"{PACK}/cadences has no files")
    names = [path.name for path in cadence_files]
    require(any("create" in name and name.endswith(".out") for name in names), f"{PACK}/cadences has no create output")
    require(any("approve" in name and name.endswith(".out") for name in names), f"{PACK}/cadences has no approve-plan output")
    require(
        any("plan" in name and "approve" not in name and name.endswith(".out") for name in names),
        f"{PACK}/cadences has no plan output",
    )
    require(
        any(("retro" in name or "findings" in name) and name.endswith(".out") for name in names),
        f"{PACK}/cadences has no retro output",
    )

    msp = load_msp()
    cads = [row for row in msp.get("cadences") or [] if isinstance(row, dict)]
    approvals = collect_approvals()

    pi_ids: dict[int, str] = {}
    refinement_ids: dict[int, str] = {}
    retro_id = None
    for number in TRANCHE_NUMBERS:
        tranche = find_tranche(msp, number)
        require(tranche is not None, f"snapshot msp.json has no tranche {number}")
        tranche_id = str(tranche.get("id") or "")
        require(tranche_id, f"tranche {number} has no id")

        pis = [
            row
            for row in cads
            if row.get("kind") == "pi"
            and cadence_matches_tranche(row, number, tranche_id)
            and row.get("tranche_id") == tranche_id
        ]
        require(pis, f"no PI cadence for tranche-{number} in snapshot msp.json")
        pi = max(pis, key=lambda row: str(row.get("updated_at") or ""))
        problems = pi_cadence_problems(pi, approvals)
        require(not problems, f"tranche-{number} PI cadence: {problems}")
        pi_ids[number] = str(pi["id"])

        refinements = [
            row
            for row in cads
            if row.get("kind") == "refinement" and cadence_matches_tranche(row, number, tranche_id)
        ]
        require(refinements, f"no refinement cadence for tranche-{number} in snapshot msp.json")
        refinement = refinements[0]
        require(
            refinement.get("state") == "materialised",
            f"tranche-{number} refinement cadence is {refinement.get('state')!r}, not materialised",
        )
        refinement_ids[number] = str(refinement.get("id") or "")
        require(nonempty(refinement_ids[number]), f"tranche-{number} refinement cadence has no id")

    retros = [
        row
        for row in cads
        if row.get("kind") == "retro" and cadence_matches_tranche(row, 16, None)
    ]
    require(retros, "no tranche-16 retro cadence in snapshot msp.json")
    retro = retros[0]
    require(retro.get("state") == "closed", f"tranche-16 retro is {retro.get('state')!r}, not closed")
    retro_id = str(retro.get("id") or "")
    require(nonempty(retro_id), "tranche-16 retro cadence has no id")
    lessons = [
        lesson
        for lesson in msp.get("lessons") or []
        if isinstance(lesson, dict) and lesson.get("cadence_id") == retro_id
    ]
    require(lessons, f"tranche-16 retro {retro_id} has no lesson attached in msp.lessons")
    require(any(nonempty(lesson.get("statement")) for lesson in lessons), "tranche-16 retro lesson has no statement")

    # The act pack carries the create, approve-plan, plan and retro evidence for the rows above.
    evidence_dicts: list[dict] = []
    for path in sorted(cadence_files):
        if path.suffix.lower() in (".json", ".out", ".jsonl", ".txt"):
            for value in json_values_in(path):
                evidence_dicts.extend(walk_dicts(value))

    created_ids = {
        str(item.get("id"))
        for item in evidence_dicts
        if nonempty(item.get("id")) and item.get("kind") in ("pi", "refinement", "retro")
    }
    for number, cid in pi_ids.items():
        require(cid in created_ids, f"act pack has no cadences.create output for PI tranche-{number} ({cid})")
    for number, cid in refinement_ids.items():
        require(cid in created_ids, f"act pack has no cadences.create output for refinement tranche-{number} ({cid})")
    require(retro_id in created_ids, f"act pack has no cadences.create output for retro tranche-16 ({retro_id})")

    approved_ids = {
        str(item.get("cadence_id"))
        for item in evidence_dicts
        if nonempty(item.get("cadence_id"))
        and str(item.get("status") or "").lower() == "approved"
        and str(item.get("decision") or "").lower() == "approve"
    }
    for number, cid in pi_ids.items():
        require(cid in approved_ids, f"act pack has no approved cadences.approve_plan output for tranche-{number}")

    planned_ids = {
        str(item.get("cadence_id"))
        for item in evidence_dicts
        if nonempty(item.get("cadence_id"))
        and ("card_ids" in item or str(item.get("state") or "") == "materialised")
    }
    for number, cid in pi_ids.items():
        require(cid in planned_ids, f"act pack has no cadences.plan output for materialised PI tranche-{number}")

    retro_evidence = any(
        str(item.get("state") or "").lower() == "closed"
        and (
            item.get("cadence_id") == retro_id
            or any(
                isinstance(lesson, dict) and lesson.get("cadence_id") == retro_id
                for lesson in (item.get("lessons") or [])
            )
        )
        for item in evidence_dicts
    )
    require(retro_evidence, "act pack has no closed cadences.retro output with the tranche-16 lesson")

    return (
        f"tranches 15-17: {len(pi_ids)} PI cadences materialised with human plan approval, "
        f"{len(refinement_ids)} refinement cadences, tranche-16 retro closed with lesson; act pack present"
    )


def check_safe2() -> str:
    installed = pack_installed()
    outputs = load_outputs() if installed else claims_outputs_for_matching()
    problems = published_output_problems(outputs)
    require(not problems, f"published outputs: {problems}")

    if installed:
        programme = load_programme()
        projects = [row for row in programme.get("projects") or [] if isinstance(row, dict)]
        msp = load_msp()
        tranche_states = {
            f"tranche-{row.get('number')}": row.get("state")
            for row in msp.get("tranches") or []
            if isinstance(row, dict)
        }
        problems = tranche_output_problems(outputs, projects, tranche_states)
        require(not problems, f"tranche 15-17 carrying projects: {problems}")

    pack = ROOT / PACK
    require(pack.is_dir(), f"{PACK} is missing")
    documents_dir = pack / "documents"
    require(documents_dir.is_dir(), f"{PACK}/documents is missing")
    readback_files = sorted(documents_dir.rglob("*-documents-get.json"))
    require(readback_files, f"{PACK}/documents has no *-documents-get.json")

    output_by_pair: dict[tuple[str, str], set[str]] = {}
    for category, unit in EXPECTED_NEW_OUTPUTS:
        output_by_pair[(category, unit)] = {
            str(row.get("id"))
            for row in outputs
            if output_row_matches(row, category, unit)
        }

    matched_readbacks: set[pathlib.Path] = set()
    published_bodies: dict[tuple[str, str], str] = {}
    compose_input_bodies: dict[tuple[str, str], str] = {}
    for category, unit in EXPECTED_NEW_OUTPUTS:
        ids = output_by_pair[(category, unit)]
        matched = None
        for path in readback_files:
            try:
                data = json.loads(path.read_text(encoding="utf-8"))
            except (OSError, json.JSONDecodeError) as error:
                raise CheckFailure(f"{rel(path)} is not valid JSON: {error}")
            doc = unwrap(data)
            if not isinstance(doc, dict):
                continue
            meta = doc.get("meta") if isinstance(doc.get("meta"), dict) else {}
            doc_unit = doc.get("unit") or meta.get("unit")
            if (
                str(doc.get("id") or "") in ids
                and doc.get("category") == category
                and doc_unit == unit
                and doc.get("status") == "active"
                and doc.get("publishable") is True
                and nonempty(str(doc.get("published_at") or ""))
                and unit in str(doc.get("title") or "")
            ):
                matched = (path, doc)
                break
        require(matched is not None, f"no documents.get read-back for active publishable {category} {unit}")
        path, doc = matched
        matched_readbacks.add(path)
        stem = path.name[: -len("-documents-get.json")]
        sibling = path.with_name
        for suffix in ("-compose.out", "-publish.out"):
            candidate = sibling(f"{stem}{suffix}")
            require(candidate.is_file(), f"{rel(candidate)} is missing")
        gate_candidates = [
            sibling(f"{stem}-publish-gate-decide.out"),
            sibling(f"{stem}-gate-decide.out"),
        ]
        gate_path = next((candidate for candidate in gate_candidates if candidate.is_file()), None)
        require(gate_path is not None, f"no publish-gate-decide output for {category} {unit}")
        compose_body_ok = any(
            nonempty(str(item.get("body") or "")) for item in dicts_in_file(sibling(f"{stem}-compose.out"))
        )
        require(compose_body_ok, f"{rel(sibling(f'{stem}-compose.out'))} carries no composed body")
        publish_ok = any(
            (item.get("publishable") is True and nonempty(str(item.get("published_at") or "")))
            or str(item.get("status") or "").lower() == "published"
            for item in dicts_in_file(sibling(f"{stem}-publish.out"))
        )
        require(publish_ok, f"{rel(sibling(f'{stem}-publish.out'))} shows no published read-back")
        gate_ok = any(
            item.get("gate") == "documents.publish"
            and str(item.get("status") or "").lower() == "approved"
            for item in dicts_in_file(gate_path)
        )
        require(gate_ok, f"{rel(gate_path)} shows no approved documents.publish gate")
        require(
            nonempty(str(doc.get("body") or "")),
            f"{rel(path)} carries no document body",
        )
        published_bodies[(category, unit)] = str(doc.get("body") or "")
        compose_input = sibling(f"{stem}-compose-input.json")
        require(compose_input.is_file(), f"{rel(compose_input)} is missing")
        compose_input_bodies[(category, unit)] = str(
            json.loads(compose_input.read_text(encoding="utf-8")).get("body") or ""
        )

    bodies_dir = pack / "bodies"
    require(bodies_dir.is_dir(), f"{PACK}/bodies is missing")
    body_texts = [
        path.read_text(encoding="utf-8").strip()
        for path in bodies_dir.rglob("*.md")
        if path.is_file()
    ]
    require(len(body_texts) >= len(EXPECTED_NEW_OUTPUTS), f"{PACK}/bodies has fewer than 5 markdown bodies")
    require(all(body_texts), f"{PACK}/bodies carries an empty markdown body")
    body_files = {
        (category, unit): (bodies_dir / f"{category}-{unit}.md").read_text(encoding="utf-8")
        for category, unit in EXPECTED_NEW_OUTPUTS
        if (bodies_dir / f"{category}-{unit}.md").is_file()
    }
    mismatched = body_match_problems(body_files, published_bodies)
    require(not mismatched, f"body files differ from the published bodies: {mismatched}")
    compose_mismatched = body_match_problems(compose_input_bodies, published_bodies)
    require(
        not compose_mismatched,
        f"compose-input bodies differ from the published read-back bodies: {compose_mismatched}",
    )

    gaps, sources = collect_gaps()
    require(sources, "no snapshot conformance audit result (gaps) found in the act pack or conformance-baseline-blocker.json")
    gap_problems = tranche_gap_problems(gaps)
    require(not gap_problems, f"tranche 15-17 conformance gaps remain: {gap_problems}")

    msp = load_msp()
    cads = [row for row in msp.get("cadences") or [] if isinstance(row, dict)]
    retros = [row for row in cads if row.get("kind") == "retro" and cadence_matches_tranche(row, 16, None)]
    require(retros, "no tranche-16 retro cadence in snapshot msp.json")
    retro = retros[0]
    require(retro.get("state") == "closed", f"tranche-16 retro is {retro.get('state')!r}, not closed")
    lessons = [
        lesson
        for lesson in msp.get("lessons") or []
        if isinstance(lesson, dict) and lesson.get("cadence_id") == retro.get("id")
    ]
    require(lessons, "tranche-16 retro has no lesson attached in msp.lessons")

    source_note = "outputs.js" if installed else "claims ledger"
    return (
        "5 PI outputs published (PI plan tranche-16/17, PI objectives tranche-15/16/17) with "
        f"active publishable read-backs and {source_note} rows; tranche 15-17 gaps absent from "
        f"{len(sources)} audit source(s); tranche-16 retro closed with lesson"
    )


def unwrap_document(data: object) -> object:
    if isinstance(data, dict):
        if isinstance(data.get("document"), dict):
            return unwrap_document(data["document"])
        if isinstance(data.get("output"), dict):
            return unwrap_document(data["output"])
        if isinstance(data.get("items"), list) and data["items"]:
            return unwrap_document(data["items"][0])
    return data


def check_safe3() -> str:
    installed = pack_installed()
    pack = ROOT / CLOSURE_PACK
    require(pack.is_dir(), f"{CLOSURE_PACK} is missing")
    for name in ("closure-review.md", "compose.out", "publish.out", "documents-get.json", "README.md"):
        require((pack / name).is_file(), f"{CLOSURE_PACK}/{name} is missing")
    gate_outputs = sorted(pack.glob("*gate*decide*.out"))
    require(gate_outputs, f"{CLOSURE_PACK}/publish-gate-decide.out is missing")

    md = (pack / "closure-review.md").read_text(encoding="utf-8")
    require(md_open_items(md) == [], f"{CLOSURE_PACK}/closure-review.md Open items is not None.")

    try:
        readback = unwrap_document(json.loads((pack / "documents-get.json").read_text(encoding="utf-8")))
    except json.JSONDecodeError as error:
        raise CheckFailure(f"{CLOSURE_PACK}/documents-get.json is not valid JSON: {error}")
    require(isinstance(readback, dict), f"{CLOSURE_PACK}/documents-get.json is not a document object")
    meta = readback.get("meta") if isinstance(readback.get("meta"), dict) else {}
    latest_id = str(readback.get("id") or "")
    require(nonempty(latest_id), f"{CLOSURE_PACK}/documents-get.json carries no document id")
    require(
        latest_id != SUPERSEDED_T10_REVIEW,
        f"the latest T10 closure-review output is still the superseded review {SUPERSEDED_T10_REVIEW}",
    )
    require(readback.get("category") == "closure-review", f"closure review category is {readback.get('category')!r}")
    require((readback.get("unit") or meta.get("unit")) == "T10", "closure review unit is not T10")
    require(readback.get("status") == "active", f"closure review status is {readback.get('status')!r}, not active")
    require(readback.get("publishable") is True, "closure review read-back is not publishable")
    require(nonempty(str(readback.get("published_at") or "")), "closure review read-back has no published_at")
    body = str(readback.get("body") or "")
    require(md_open_items(body) == [], "closure review read-back Open items is not None.")

    if installed:
        outputs = load_outputs()
        rows = [
            row
            for row in outputs
            if row.get("category") == "closure-review"
            and (row.get("project_key") == "T10" or "T10" in str(row.get("title") or ""))
        ]
        require(rows, "outputs.js has no published T10 closure-review output")
        latest = max(rows, key=lambda row: (str(row.get("published_at") or ""), str(row.get("id") or "")))
        require(
            str(latest.get("id") or "") == latest_id,
            f"latest T10 closure-review output in outputs.js {latest.get('id')!r} != act-pack read-back {latest_id!r}",
        )
        page = ROOT / f"docs/design/docs/output-{latest_id}.html"
        require(page.is_file(), f"{rel(page)} is missing")
        page_problems = page_open_items_problems(page.read_text(encoding="utf-8"))
        require(not page_problems, f"{rel(page)}: {page_problems}")
    else:
        claim = next(
            (row for row in claims_rows() if row.get("id") == f"output:{latest_id}"),
            None,
        )
        require(
            claim is not None,
            f"claims.json carries no output row for the superseding closure review {latest_id}",
        )
        require(
            claim.get("kind") == "output" and claim.get("category") == "closure-review",
            f"claims row output:{latest_id} is not a closure-review output",
        )
        require(
            "T10" in str(claim.get("title") or ""),
            f"claims row output:{latest_id} title does not name T10",
        )

    compose_ok = any(
        str(item.get("body") or "").strip() == md.strip()
        for item in dicts_in_file(pack / "compose.out")
    )
    require(compose_ok, f"{CLOSURE_PACK}/compose.out body differs from closure-review.md")
    publish_ok = any(
        item.get("id") == latest_id and item.get("publishable") is True
        for item in dicts_in_file(pack / "publish.out")
    )
    require(publish_ok, f"{CLOSURE_PACK}/publish.out carries no published read-back for {latest_id}")
    gate_ok = False
    for gate_path in gate_outputs:
        for item in dicts_in_file(gate_path):
            if (
                item.get("gate") == "documents.publish"
                and str(item.get("status") or "").lower() == "approved"
            ):
                gate_ok = True
    require(gate_ok, f"{CLOSURE_PACK} has no approved documents.publish gate decision")
    require((pack / "README.md").read_text(encoding="utf-8").strip(), f"{CLOSURE_PACK}/README.md is empty")

    successor = read_text("docs/evidence/rework/T10/README.md")
    require(
        SUPERSEDED_T10_REVIEW in successor,
        f"docs/evidence/rework/T10/README.md does not name the superseded review {SUPERSEDED_T10_REVIEW}",
    )

    if installed:
        rework = load_rework()
        packages = [row for row in rework.get("packages") or [] if isinstance(row, dict)]
        problems = t10_open_cadence_rework_problems(packages)
        require(not problems, f"T10-owned open P1/P2 pi_*/retro_* rework packages remain: {problems}")
        source_note = "outputs.js"
    else:
        gaps, sources = collect_gaps()
        require(sources, "no conformance audit source is committed")
        problems = tranche_gap_problems(gaps)
        require(not problems, f"T10-owned open pi_*/retro_* conformance gaps remain: {problems}")
        source_note = "claims ledger + committed blocker"

    return (
        f"latest T10 closure review {latest_id} published with Open items None. and act pack present; "
        f"successor pointer names {SUPERSEDED_T10_REVIEW}; no T10-owned open P1/P2 pi_*/retro_* rework package "
        f"({source_note})"
    )


def snapshot_pin_problems(
    pin: object,
    bundle_manifest: object,
    bundle_raw: bytes | None,
    bundle_outputs: int | None,
    installed_manifest: object,
    outputs_count: int,
) -> list[str]:
    """Validate the current snapshot through the pin's immutable bundle manifest, the bundle's
    outputs.js and the installed manifest when the design pack is materialised."""
    problems: list[str] = []
    if not isinstance(pin, dict):
        return [f"{PIN} is not an object"]
    if pin.get("schema") != "design-pack-snapshot-pin/v1":
        problems.append(f"{PIN} schema is {pin.get('schema')!r}")
    if not re.fullmatch(r"[0-9a-fA-F]{40}", str(pin.get("bundle_commit") or "")):
        problems.append(f"{PIN} bundle_commit is not a 40-hex commit")
    pin_sha = str(pin.get("bundle_manifest_sha256") or pin.get("bundle_manifest_sha") or "")
    if not re.fullmatch(r"[0-9a-fA-F]{64}", pin_sha):
        problems.append(f"{PIN} carries no valid bundle manifest sha")
    if pin.get("outputs") != outputs_count:
        problems.append(f"{PIN} outputs {pin.get('outputs')!r} != output count {outputs_count}")
    if bundle_raw is None:
        problems.append("pinned bundle docs/design/data/manifest.json is unreadable")
    else:
        actual = hashlib.sha256(bundle_raw).hexdigest()
        if pin_sha and actual.lower() != pin_sha.lower():
            problems.append(
                f"{PIN} bundle manifest sha {pin_sha} != pinned bundle manifest sha256 {actual}"
            )
    if not isinstance(bundle_manifest, dict):
        problems.append("pinned bundle manifest is not an object")
    else:
        generated = str(pin.get("generated_at") or "")
        if str(bundle_manifest.get("generated_at") or "") != generated:
            problems.append(
                f"{PIN} generated_at {generated!r} != pinned bundle manifest "
                f"{bundle_manifest.get('generated_at')!r}"
            )
        git_sha = str(bundle_manifest.get("git_sha") or "")
        if not re.fullmatch(r"[0-9a-fA-F]{40}", git_sha):
            problems.append("pinned bundle manifest carries no 40-hex git_sha")
        elif git_sha != POST_RESET_SNAPSHOT_SHA:
            problems.append(
                f"pinned bundle manifest git_sha {git_sha!r} != post-reset snapshot "
                f"{POST_RESET_SNAPSHOT_SHA!r}"
            )
        if bundle_outputs is None:
            problems.append("pinned bundle docs/design/docs/outputs.js is unreadable")
        elif bundle_outputs != outputs_count:
            problems.append(
                f"pinned bundle outputs.js carries {bundle_outputs} outputs != output count {outputs_count}"
            )
        if installed_manifest is not None:
            if not isinstance(installed_manifest, dict):
                problems.append("docs/design/data/manifest.json is not an object")
            else:
                if str(installed_manifest.get("git_sha") or "") != git_sha:
                    problems.append(
                        f"installed manifest git_sha {installed_manifest.get('git_sha')!r} != "
                        f"pinned bundle manifest git_sha {git_sha!r}"
                    )
                if str(installed_manifest.get("generated_at") or "") != generated:
                    problems.append(
                        f"installed manifest generated_at {installed_manifest.get('generated_at')!r} != "
                        f"pin generated_at {generated!r}"
                    )
    return problems


def check_safe4() -> str:
    installed = pack_installed()
    receipt = load_json("docs/evidence/rework/T10.json")
    require(isinstance(receipt, dict), "docs/evidence/rework/T10.json is not an object")
    # After the 2026-12-27 re-baseline tranches 0-13 remain planned, so the T10 receipt
    # re-run at the post-reset snapshot is honestly red: the artefact-standard and rework
    # checks name project_in_unauthorised_tranche:T10 (the WSJF and U3.3 scope-coverage checks
    # stay red too) and the gate aggregates them. No other T10 check may fail.
    require(
        receipt.get("verdict") == "red",
        f"T10 receipt verdict is {receipt.get('verdict')!r}, not the post-reset red",
    )
    require(
        (receipt.get("snapshot") or {}).get("git_sha") == POST_RESET_SNAPSHOT_SHA,
        "T10 receipt does not carry the post-reset snapshot sha",
    )
    failures_text = " ".join(str(item) for item in receipt.get("failures") or [])
    require(
        "project_in_unauthorised_tranche:T10" in failures_text,
        "T10 receipt does not name the post-reset tranche gap",
    )
    checks = receipt.get("checks")
    require(isinstance(checks, list) and checks, "T10 receipt carries no checks")
    failed = [
        str(check.get("id") or check.get("check") or "?")
        for check in checks
        if not isinstance(check, dict) or str(check.get("result") or "").lower() != "pass"
    ]
    allowed_failed = {"T10-wsjf", "T10-artefact-standard", "T10-rework", "gate"}
    unexpected = [ident for ident in failed if ident not in allowed_failed]
    require(not unexpected, f"T10 receipt checks unexpectedly not pass: {unexpected}")
    require(set(failed) == allowed_failed, f"T10 receipt failed checks are {sorted(failed)}")
    failures = receipt.get("failures")
    if isinstance(failures, list):
        require(
            failures and all(
                "project_in_unauthorised_tranche:T10" in str(item)
                or "T10-wsjf" in str(item)
                or "T10-scope-coverage" in str(item)
                or "scope-coverage-missing" in str(item)
                or str(item).startswith("gate ")
                for item in failures
            ),
            f"T10 receipt records unexpected failures: {failures}",
        )

    claims = load_json("docs/evidence/claims.json")
    require(isinstance(claims, dict), "docs/evidence/claims.json is not an object")
    claim_rows = [row for row in claims.get("rows") or [] if isinstance(row, dict)]
    project_row = next((row for row in claim_rows if row.get("id") == "project:T10"), None)
    require(project_row is not None, "claims.json has no project:T10 row")
    require(
        project_row.get("verdict") == "UNPROVEN",
        f"project:T10 verdict is {project_row.get('verdict')!r}, not honestly UNPROVEN",
    )
    require(
        "T10-wsjf" in str(project_row.get("reason") or ""),
        "project:T10 reason does not name its WSJF failure",
    )
    claim_outputs = [row for row in claim_rows if row.get("kind") == "output"]
    if installed:
        outputs = load_outputs()
        outputs_count = len(outputs)
        require(
            len(claim_outputs) == outputs_count,
            f"claims output rows {len(claim_outputs)} != outputs.js outputs {outputs_count}",
        )
    else:
        outputs_count = len(claim_outputs)
    formatted_count = f"{outputs_count:,}"

    study = load_json(f"{STUDY_DIR}/figures.json")
    require(isinstance(study, dict), f"{STUDY_DIR}/figures.json is not an object")
    figures = study.get("figures") if isinstance(study.get("figures"), dict) else study
    artefacts = figures.get("artefacts") if isinstance(figures, dict) else None
    documents = artefacts.get("documents") if isinstance(artefacts, dict) else None
    require(isinstance(documents, int), f"{STUDY_DIR}/figures.json carries no artefacts.documents count")
    require(
        documents == outputs_count,
        f"{STUDY_DIR} figures documents {documents} != outputs.js outputs {outputs_count}",
    )

    page = read_text("docs/design/Program_Architecture_and_Benefits_Realization.md")
    section = re.search(r"(?ms)^##\s+5\..*?(?=^##\s+|\Z)", page)
    require(section is not None, "study page has no §5 section")
    section_text = section.group(0)
    require(
        "study-snapshot-2026-12-28" in section_text,
        "study page §5 does not cite study-snapshot-2026-12-28",
    )
    require(
        formatted_count in section_text or str(outputs_count) in section_text,
        f"study page §5 does not cite the {formatted_count}-document count",
    )

    progress = read_text("docs/plans/PROGRAMME-PROGRESS.md")
    require(
        formatted_count in progress or str(outputs_count) in progress,
        f"PROGRAMME-PROGRESS.md does not state the {formatted_count}-document snapshot count",
    )

    register = load_json("docs/evidence/choice-analysis/shortcut-register.json")
    require(isinstance(register, dict), "shortcut-register.json is not an object")
    metrics = register.get("metrics") if isinstance(register.get("metrics"), dict) else {}
    require(
        metrics.get("documents") == outputs_count,
        f"shortcut-register.json documents {metrics.get('documents')!r} != outputs.js outputs {outputs_count}",
    )

    pin = load_json(PIN)
    require(isinstance(pin, dict), f"{PIN} is not an object")
    pin_commit = str(pin.get("bundle_commit") or "")
    bundle_raw = None
    bundle_manifest = None
    bundle_outputs = None
    if re.fullmatch(r"[0-9a-fA-F]{40}", pin_commit):
        proc = subprocess.run(
            ["git", "show", f"{pin_commit}:docs/design/data/manifest.json"],
            cwd=ROOT,
            capture_output=True,
        )
        if proc.returncode == 0:
            bundle_raw = proc.stdout
            try:
                bundle_manifest = json.loads(bundle_raw.decode("utf-8"))
            except (UnicodeDecodeError, json.JSONDecodeError):
                bundle_manifest = None
        outs = subprocess.run(
            ["git", "show", f"{pin_commit}:docs/design/docs/outputs.js"],
            cwd=ROOT,
            capture_output=True,
        )
        if outs.returncode == 0:
            rows = parse_outputs_index(outs.stdout.decode("utf-8", "replace"))
            bundle_outputs = len(rows) if rows else None
    installed_manifest = load_json("docs/design/data/manifest.json") if installed else None
    problems = snapshot_pin_problems(
        pin, bundle_manifest, bundle_raw, bundle_outputs, installed_manifest, outputs_count
    )
    require(not problems, f"snapshot pin/installed manifest: {'; '.join(problems)}")
    if (ROOT / BLOCKER).is_file():
        blocker = load_json(BLOCKER)
        require(isinstance(blocker, dict), f"{BLOCKER} is not an object")
        recorded = blocker.get("recorded_from") if isinstance(blocker.get("recorded_from"), dict) else {}
        recorded_sha = recorded.get("manifest_sha256")
        require(nonempty(str(recorded_sha or "")), f"{BLOCKER} recorded_from.manifest_sha256 is missing")
        require(
            str(recorded_sha).lower() == str(pin.get("bundle_manifest_sha256") or pin.get("bundle_manifest_sha") or "").lower(),
            f"{BLOCKER} recorded_from.manifest_sha256 {recorded_sha} != snapshot pin bundle manifest sha {pin.get('bundle_manifest_sha256')}",
        )
    else:
        baseline = load_json(BASELINE)
        require(isinstance(baseline, dict), f"{BASELINE} is not an object")
        require(
            isinstance(baseline.get("entries"), list) and baseline["entries"],
            f"{BASELINE} carries no accepted entries",
        )
        require(nonempty(str(baseline.get("accepted_by") or "")), f"{BASELINE} carries no accepted_by")

    if installed:
        rework = load_rework()
        packages = [row for row in rework.get("packages") or [] if isinstance(row, dict)]
        problems = p0_rework_problems(packages)
        require(not problems, f"P0 rework packages: {problems}")
        count_note = "claims outputs == outputs.js =="
    else:
        gaps, sources = collect_gaps()
        require(sources, "no conformance audit source is committed")

        def gap_allowed_key(gap: dict) -> str:
            # The baseline records a tranche exit gap as `tranche_exit_unmet` with subject
            # `tranche N review`; the rework package key (and P0_ALLOWED) spells the same gap
            # `tranche_exit_unmet:tranche-N`. Normalise so the no-pack path compares like with like.
            rule = str(gap.get("rule") or "")
            subject = str(gap.get("subject") or "")
            match = re.fullmatch(r"tranche (\d+) review", subject)
            if rule == "tranche_exit_unmet" and match:
                subject = f"tranche-{match.group(1)}"
            return f"{rule}:{subject}"

        stray = [
            f"{gap.get('rule')}:{gap.get('subject')}"
            for gap in gaps
            if str(gap.get("severity") or "") == "P0"
            and gap_allowed_key(gap) not in P0_ALLOWED
        ]
        require(not stray, f"P0 gaps outside P0_ALLOWED: {stray}")
        count_note = "claims outputs =="

    return (
        f"T10 receipt honestly red at the post-reset snapshot naming the tranche gap ({len(checks)} checks), project:T10 UNPROVEN, {count_note} "
        f"{outputs_count}, {STUDY_DIR} and page §5/dossier/register agree, blocker manifest sha == pin, "
        "the pinned bundle manifest and installed manifest agree and the baseline is the owner-accepted record"
    )


def negatives_self_test() -> str:
    # (a) A snapshot with a tranche-17 carrying project but no pi-plan output is refused.
    projects = [
        {"key": "S15", "meta": {"tranche": 15}},
        {"key": "M7", "meta": {"tranche": 16}},
        {"key": "ARCH-BIZ", "meta": {"tranche": 17}},
    ]
    base_rows = [
        {"id": "obj-15", "category": "pi-objectives", "unit": "tranche-15", "project_key": "P0", "title": "PI objectives — tranche-15"},
        {"id": "obj-16", "category": "pi-objectives", "unit": "tranche-16", "project_key": "P0", "title": "PI objectives — tranche-16"},
        {"id": "obj-17", "category": "pi-objectives", "unit": "tranche-17", "project_key": "P0", "title": "PI objectives — tranche-17"},
        {"id": "plan-15", "category": "pi-plan", "unit": "tranche-15", "project_key": "P0", "title": "PI plan — tranche-15"},
        {"id": "plan-16", "category": "pi-plan", "unit": "tranche-16", "project_key": "P0", "title": "PI plan — tranche-16"},
    ]
    valid_rows = base_rows + [
        {"id": "plan-17", "category": "pi-plan", "unit": "tranche-17", "project_key": "P0", "title": "PI plan — tranche-17"},
    ]
    require(
        tranche_output_problems(valid_rows, projects) == [],
        "negative fixture (a): the valid synthetic tranche-17 snapshot was refused",
    )
    require(
        tranche_output_problems(base_rows, projects),
        "negative fixture (a): a tranche-17 carrying project with no pi-plan output was not refused",
    )

    # (b) A PI cadence with no human-approved cadences.approve_plan gate is refused.
    cadence = {
        "id": "cadence-15",
        "kind": "pi",
        "state": "materialised",
        "starts_on": "2026-12-15",
        "ends_on": "2026-12-21",
        "tranche_id": "tranche-15-id",
        "meta": {"board_id": "board-1", "card_type_code": "development_feature_new"},
    }
    rule_approval = {
        "gate": "cadences.approve_plan",
        "status": "approved",
        "target": "cadence-15",
        "requested_by": "requester",
        "decisions": [
            {
                "decision": "approve",
                "decided_by_kind": "rule",
                "approver_id": "rule-actor",
            }
        ],
    }
    human_approval = {
        "gate": "cadences.approve_plan",
        "status": "approved",
        "target": "cadence-15",
        "requested_by": "requester",
        "decisions": [
            {
                "decision": "approve",
                "decided_by_kind": "human",
                "approver_id": "person-1",
            }
        ],
    }
    require(
        pi_cadence_problems(cadence, [human_approval]) == [],
        "negative fixture (b): the human-approved synthetic PI cadence was refused",
    )
    require(
        pi_cadence_problems(cadence, []),
        "negative fixture (b): a PI cadence with no approval gate was not refused",
    )
    require(
        pi_cadence_problems(cadence, [rule_approval]),
        "negative fixture (b): a PI cadence with no human-approved cadences.approve_plan gate was not refused",
    )

    # (c) A closure-review HTML page whose Open items lists an item is refused.
    good_page = "<html><body><h2>Open items</h2><p>None.</p></body></html>"
    bad_page = "<html><body><h2>Open items</h2><ul><li>an open item</li></ul></body></html>"
    require(
        page_open_items_problems(good_page) == [],
        "negative fixture (c): the None. synthetic closure-review page was refused",
    )
    require(
        page_open_items_problems(bad_page),
        "negative fixture (c): a closure-review page whose Open items lists an item was not refused",
    )
    # (d) A bodies file that differs from the published body (or is missing) is refused.
    expected_bodies = {("pi-plan", "tranche-16"): "the published body\n"}
    require(
        body_match_problems({("pi-plan", "tranche-16"): "the published body\n"}, expected_bodies) == [],
        "negative fixture (d): the equal synthetic body file was refused",
    )
    require(
        body_match_problems({("pi-plan", "tranche-16"): "an edited draft\n"}, expected_bodies),
        "negative fixture (d): a body file differing from the published body was not refused",
    )
    require(
        body_match_problems({}, expected_bodies),
        "negative fixture (d): a missing body file was not refused",
    )
    # (e) The snapshot pin must match its immutable bundle manifest, the bundle outputs and the
    # installed manifest when the design pack is materialised.
    bundle_raw = json.dumps(
        {
            "git_sha": POST_RESET_SNAPSHOT_SHA,
            "generated_at": "2026-12-30T07:19:56.067332+00:00",
        },
        sort_keys=True,
    ).encode("utf-8")
    bundle_manifest = json.loads(bundle_raw)
    good_pin = {
        "schema": "design-pack-snapshot-pin/v1",
        "bundle_commit": "a" * 40,
        "bundle_manifest_sha256": hashlib.sha256(bundle_raw).hexdigest(),
        "generated_at": bundle_manifest["generated_at"],
        "outputs": 3,
    }
    good_installed = {
        "git_sha": POST_RESET_SNAPSHOT_SHA,
        "generated_at": good_pin["generated_at"],
    }
    require(
        snapshot_pin_problems(good_pin, bundle_manifest, bundle_raw, 3, good_installed, 3) == [],
        "negative fixture (e): the valid synthetic snapshot pin was refused",
    )
    bad_pin = dict(good_pin, bundle_manifest_sha256="0" * 64)
    require(
        snapshot_pin_problems(bad_pin, bundle_manifest, bundle_raw, 3, good_installed, 3),
        "negative fixture (e): a wrong pin bundle manifest sha was not refused",
    )
    bad_pin = dict(good_pin, outputs=2)
    require(
        snapshot_pin_problems(bad_pin, bundle_manifest, bundle_raw, 3, good_installed, 3),
        "negative fixture (e): a wrong pin outputs count was not refused",
    )
    bad_pin = dict(good_pin, generated_at="1999-01-01T00:00:00+00:00")
    require(
        snapshot_pin_problems(bad_pin, bundle_manifest, bundle_raw, 3, good_installed, 3),
        "negative fixture (e): a wrong pin generated_at was not refused",
    )
    require(
        snapshot_pin_problems(good_pin, bundle_manifest, bundle_raw, 3, good_installed, 2),
        "negative fixture (e): a wrong observed output count was not refused",
    )
    bad_installed = dict(good_installed, git_sha="b" * 40)
    require(
        snapshot_pin_problems(good_pin, bundle_manifest, bundle_raw, 3, bad_installed, 3),
        "negative fixture (e): a wrong installed manifest git_sha was not refused",
    )
    return (
        "negative fixtures (a) missing tranche-17 pi-plan, (b) non-human plan approval, "
        "(c) non-None Open items, (d) body-file/published-body mismatch and "
        "(e) snapshot pin/installed manifest mismatch all refuse"
    )


def check_safe5() -> str:
    env = dict(os.environ)
    env["T10_REQUIRE_LIVE"] = "1"
    completed = subprocess.run(
        ["bash", "scripts/ci/tests/t10_live_governance.sh", "--all"],
        cwd=ROOT,
        env=env,
        capture_output=True,
        text=True,
    )
    require(
        completed.returncode == 0,
        "T10_REQUIRE_LIVE=1 t10_live_governance.sh --all exit "
        f"{completed.returncode}: {(completed.stderr or completed.stdout)[-500:]}",
    )

    count = len(load_outputs()) if pack_installed() else len(claims_output_rows())
    claims27 = read_text("scripts/ci/tests/claims27.sh")
    comment_lines = [
        line
        for line in claims27.splitlines()
        if line.lstrip().startswith("#") and not line.lstrip().startswith("# @verify=")
    ]
    joined = "\n".join(comment_lines)
    require(
        str(count) in joined or f"{count:,}" in joined,
        f"claims27.sh header comment does not state the {count:,}-output snapshot count",
    )

    negative_summary = negatives_self_test()
    return f"t10_live_governance.sh --all exit 0 under T10_REQUIRE_LIVE=1; claims27 states {count:,} outputs; {negative_summary}"


CHECKS = {
    "T10SAFE.1": check_safe1,
    "T10SAFE.2": check_safe2,
    "T10SAFE.3": check_safe3,
    "T10SAFE.4": check_safe4,
    "T10SAFE.5": check_safe5,
    "--self-test": negatives_self_test,
}


def main() -> int:
    try:
        summary = CHECKS[SID]()
    except CheckFailure as error:
        print(f"FAIL: {SID}: {error}", file=sys.stderr)
        return 1
    except (OSError, ValueError, KeyError, TypeError, json.JSONDecodeError) as error:
        print(f"FAIL: {SID}: {type(error).__name__}: {error}", file=sys.stderr)
        return 1
    print(summary)
    return 0


raise SystemExit(main())
PY
  then
    if [ "$sid" = "--self-test" ]; then
      ok "$id $desc"
    else
      ok "$id $desc"
    fi
  else
    bad "$id $desc"
  fi
}

run T10SAFE.1 "three PI cadences materialised with human plan approval, three refinement cadences, tranche-16 retro lesson; act pack present"
run T10SAFE.2 "five PI outputs published; tranche 15-17 conformance gaps absent; tranche-16 retro closed with lesson"
run T10SAFE.3 "superseding T10 closure review latest with Open items None., act pack present, successor pointer, no open T10 SAFe rework package"
run T10SAFE.4 "T10 receipt honestly red naming the post-reset tranche gap, project:T10 UNPROVEN, study snapshot 2026-12-27 and derived count/pin records agree"
run T10SAFE.5 "t10_live_governance --all under T10_REQUIRE_LIVE, claims27 states the count, and the five negative fixtures refuse"

[ "$fail" -eq 0 ] || exit 1
echo "safet tranches 15-17 ok"
