#!/usr/bin/env bash
# wave2_acceptance_truth.sh — wave-2 acceptance truth for T1 (#3723), T2 (#3724) and T20 (#3725).
#
# Offline verifier over the committed live-act packs, the installed design-pack snapshot and the
# committed derived records. No network, no database, no compile. Each scenario prints one
# `ok: <id>` / `FAIL: <id>: ...` line and exits non-zero on any failure; unknown arguments exit 2.
#
#   bash scripts/ci/tests/wave2_acceptance_truth.sh W2CLOSE.T1.1
#   bash scripts/ci/tests/wave2_acceptance_truth.sh W2CLOSE.T1.2
#   bash scripts/ci/tests/wave2_acceptance_truth.sh W2CLOSE.T2.1
#   bash scripts/ci/tests/wave2_acceptance_truth.sh W2CLOSE.T2.2
#   bash scripts/ci/tests/wave2_acceptance_truth.sh W2CLOSE.T20.1
#   bash scripts/ci/tests/wave2_acceptance_truth.sh W2CLOSE.T20.2
#   bash scripts/ci/tests/wave2_acceptance_truth.sh W2BEH.1
#   bash scripts/ci/tests/wave2_acceptance_truth.sh W2BEH.2
#   bash scripts/ci/tests/wave2_acceptance_truth.sh W2BEH.3
#   bash scripts/ci/tests/wave2_acceptance_truth.sh W2BEH.4
#   bash scripts/ci/tests/wave2_acceptance_truth.sh --self-test
#   bash scripts/ci/tests/wave2_acceptance_truth.sh --help
#
# @verify=W2CLOSE.T1.1 — the superseding T1 closure review is the latest published T1 closure
#                   review, active and publishable with `## Open items` None., its act pack holds
#                   the inputs, outputs, publish gate read-back and documents.get, the historical
#                   lineage carries a successor pointer, and claim truth reports no open item.
# @verify=W2CLOSE.T1.2 — the T1 acceptance receipt is honestly red at the post-reset snapshot with its expected failing checks, the claims
#                   ledger records project:T1 UNPROVEN on the U3.3 behavioural proof rule, the 2026-12-25 study snapshot, study page,
#                   PROGRAMME-PROGRESS, shortcut register, claims27 pin and the snapshot pin's bundle
#                   manifest agree with the installed manifest, and a falsely PROVEN claim refuses.
# @verify=W2CLOSE.T2.1 — the superseding T2 closure review is the latest published T2 closure
#                   review, active and publishable with `## Open items` None. discharging the
#                   v1-t2-* items, its act pack holds the inputs, outputs, publish gate read-back
#                   and documents.get, the historical lineage carries a successor pointer, and
#                   claim truth reports no open item.
# @verify=W2CLOSE.T2.2 — the T2 acceptance receipt is honestly red at the post-reset snapshot with its expected failing checks, the claims
#                   ledger records project:T2 UNPROVEN on the U3.3 behavioural proof rule, the 2026-12-25 study snapshot, study page,
#                   PROGRAMME-PROGRESS, shortcut register, claims27 pin and the snapshot pin's bundle
#                   manifest agree with the installed manifest, and a falsely PROVEN claim refuses.
# @verify=W2CLOSE.T20.1 — the T20 closure gate is approved by the distinct human approver
#                   conveyor-approver under the standing delegation, the closure asset is approved,
#                   the live project row stays active, acceptance/programme/T20.toml pins the
#                   active row, the act pack holds the close request, decision, read-backs and
#                   closure asset, and a pending gate, same requester/approver, rule decision,
#                   draft asset or changed project/manifest pin is refused.
# @verify=W2CLOSE.T20.2 — the T20 acceptance receipt is green at the post-reset snapshot (approved frozen scope baseline, #4158), the claims
#                   ledger records project:T20 UNPROVEN on the U3.3 behavioural proof rule, the 2026-12-25 study snapshot, study page,
#                   PROGRAMME-PROGRESS, shortcut register, claims27 pin and the snapshot pin's bundle
#                   manifest agree with the installed manifest, and a falsely PROVEN claim refuses.
# @verify=W2BEH.1 — the T1, T2 and T10 acceptance receipts are honestly red at the post-reset snapshot
#                   with their expected failing checks; the T2 manifest declares behavioural scenarios
#                   and scope coverage, and the keyed scenario-runs receipts for T2/T13/T16/T20 bind the
#                   post-reset snapshot 8d5494d8dd, source_sha and scenario_files digests matching HEAD
#                   with every declared scenario passing
# @verify=W2BEH.2 — the claims ledger records project:T1/T2/T10 UNPROVEN on the U3.3 behavioural proof
#                   rule (T1/T2 naming the missing behavioural evidence, T10 its red receipt; 0 PROVEN
#                   projects) and project:T20 UNPROVEN on the U3.3 missing scenario run;
#                   verify-claims --check exits 0
# @verify=W2BEH.3 — the post-reset snapshot pin d93d77a9e1 (2,716 outputs), study figures, page §5, PROGRAMME-PROGRESS, shortcut register,
#                   claims27 and the pinned bundle manifest agree with the installed manifest;
#                   closure-open-items --check exits 0
# @verify=W2BEH.4 — verify-project resolves the repository evidence root past the design-pack pages and
#                   refuses a scenario-run receipt missing source_sha/scenario_files or with a changed
#                   scenario file (VPB.1-5 and the verifier self-test exit 0)
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-}"
case "$only" in
  ""|W2CLOSE.T1.1|W2CLOSE.T1.2|W2CLOSE.T2.1|W2CLOSE.T2.2|W2CLOSE.T20.1|W2CLOSE.T20.2|W2BEH.1|W2BEH.2|W2BEH.3|W2BEH.4|--self-test|--help|-h) ;;
  *)
    echo "wave2_acceptance_truth.sh: unknown argument: $only" >&2
    echo "usage: bash scripts/ci/tests/wave2_acceptance_truth.sh [W2CLOSE.T1.1|W2CLOSE.T1.2|W2CLOSE.T2.1|W2CLOSE.T2.2|W2CLOSE.T20.1|W2CLOSE.T20.2|W2BEH.1|W2BEH.2|W2BEH.3|W2BEH.4|--self-test]" >&2
    exit 2
    ;;
esac

if [ "$only" = "--help" ] || [ "$only" = "-h" ]; then
  cat <<'EOF'
Usage: bash scripts/ci/tests/wave2_acceptance_truth.sh [SCENARIO ...]
       bash scripts/ci/tests/wave2_acceptance_truth.sh --self-test
       bash scripts/ci/tests/wave2_acceptance_truth.sh --help

Scenarios (no argument runs all ten):
  W2CLOSE.T1.1   superseding T1 closure review latest, active/publishable, Open items None.,
                 act pack complete, successor pointer, claim truth reports no open item
  W2CLOSE.T1.2   T1 receipt honestly red at the post-reset snapshot, project:T1 UNPROVEN (U3.3), 2026-12-27 study/progress/register/pin/
                 claims27 records agree with the installed manifest, falsely PROVEN claim refused
  W2CLOSE.T2.1   superseding T2 closure review latest, active/publishable, Open items None.,
                 act pack complete, successor pointer, claim truth reports no open item
  W2CLOSE.T2.2   T2 receipt honestly red at the post-reset snapshot, project:T2 UNPROVEN (U3.3), 2026-12-27 study/progress/register/pin/
                 claims27 records agree with the installed manifest, falsely PROVEN claim refused
  W2CLOSE.T20.1  T20 closure gate approved by the distinct human approver under the standing
                 delegation, closure asset approved, project row stays active, T20.toml pins
                 active, act pack complete, pending/same-requester/rule/draft-pin-refusal
  W2CLOSE.T20.2  T20 receipt green at the post-reset snapshot (approved scope baseline), project:T20 UNPROVEN (U3.3), 2026-12-27 study/progress/register/pin/
                 claims27 records agree with the installed manifest, falsely PROVEN claim refused
  W2BEH.1       T1/T2/T10 receipts honestly red at the post-reset snapshot; T2/T13/T16/T20 keyed scenario-runs receipts bind snapshot/source_sha/scenario_files
  W2BEH.2       claims ledger: project:T1/T2/T10 UNPROVEN (T1/T2 missing behavioural evidence, T10 red receipt), project:T20 UNPROVEN on the missing scenario run; verify-claims --check
  W2BEH.3       snapshot pin d93d77a9e1/2,716 outputs, study figures, page §5, PROGRAMME-PROGRESS, shortcut register, claims27 and the pinned bundle manifest agree; closure-open-items --check
  W2BEH.4       verify-project evidence root + source_sha/scenario_files refusals (VPB.1-5, self-test)
  --self-test    run only the pure negative fixtures on synthetic inputs
EOF
  exit 0
fi

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1" >&2; fail=1; }

run() {
  local id="$1" desc="$2" sid="$1"
  if [ "$only" = "--self-test" ]; then
    if [ "$id" != "W2CLOSE.T1.1" ]; then return 0; fi
    sid="--self-test"
    desc="negative and positive predicate fixtures on synthetic inputs (self-test)"
  elif [ -n "$only" ] && [ "$only" != "$id" ]; then
    return 0
  fi
  if python3 -I - "$ROOT" "$sid" <<'PY'
from __future__ import annotations

import copy
import hashlib
import importlib.util
import json
import pathlib
import re
import subprocess
import sys
import tomllib
from html import unescape

ROOT = pathlib.Path(sys.argv[1])
SID = sys.argv[2]

UUID_RE = re.compile(r"^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$")
APPROVER_ID = "01a1e8a7-8b23-76a9-9114-aafb95f7a545"
APPROVER_NAME = "conveyor-approver"
DELEGATION_REF = "01a2757d-d272-74c5-ba5e-0c063c799f5b"

T1_PROJECT_ID = "01a1d039-0d32-7c81-8365-371217d16ef7"
T2_PROJECT_ID = "01a1d039-0d33-7282-b7b0-6dde32c38ab1"
T20_PROJECT_ID = "01a249bc-6380-7de8-bf09-8367397aa880"
T20_OLD_REVIEW = "01a29733-6fdb-7671-be32-ff6023267143"
T20_LATEST_REVIEW = "01a2a33d-e184-71f1-915b-ec870b7b4c62"

PROJECT_ID = {"T1": T1_PROJECT_ID, "T2": T2_PROJECT_ID, "T20": T20_PROJECT_ID}
OLD_REVIEW = {
    "T1": "01a2757e-0914-717b-8bab-1b988e862f6a",
    "T2": "01a2757e-3843-73f6-942d-0952b75ec198",
}
REVIEW_PACK = {
    "T1": "docs/evidence/rework/T1/2026-12-25-closure-reconcile",
    "T2": "docs/evidence/rework/T2/2026-12-25-closure-reconcile",
}
T20_PACK = "docs/evidence/rework/T20/2026-12-25-closure-gate"
STUDY_DIR = "docs/evidence/study-snapshot-2026-12-31"
STUDY_PAGE = "docs/design/Program_Architecture_and_Benefits_Realization.md"
PROGRESS = "docs/plans/PROGRAMME-PROGRESS.md"
PIN = "docs/evidence/design-pack-snapshot-pin.json"
CLAIMS27 = "scripts/ci/tests/claims27.sh"

REVIEW_PACK_FILES = (
    "closure-review.md",
    "compose-input.json",
    "compose.out",
    "request-publish-input.json",
    "request-publish.out",
    "gate-request-input.json",
    "gate-request.out",
    "gate-decide-input.json",
    "gate-decide.out",
    "publish-input.json",
    "publish.out",
    "documents-get.json",
    "README.md",
)
T20_PACK_FILES = {
    "close_request_input": ("close-request-input.json",),
    "close_request_out": ("close-request.out",),
    "decide_input": ("approvals-decide-input.json",),
    "decide_out": ("gate-decide.out",),
    "approvals_readback": ("approvals-list-after-decide.json",),
    "projects_get": ("projects-get-after.json",),
    "closure_asset": ("closure-asset-after-decide.json",),
    "readme": ("README.md",),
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


def has_content(value: object) -> bool:
    if value is None:
        return False
    if isinstance(value, str):
        return bool(value.strip())
    if isinstance(value, (list, dict)):
        return bool(value)
    return True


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


def sha256_file(relpath: str) -> str:
    path = ROOT / relpath
    require(path.is_file(), f"{relpath} is missing")
    return hashlib.sha256(path.read_bytes()).hexdigest()


def unwrap(value: object) -> object:
    if isinstance(value, dict):
        for key in ("output", "result", "document", "body"):
            if key in value and isinstance(value[key], (dict, list)):
                return unwrap(value[key])
        if "data" in value and isinstance(value["data"], (dict, list)) and "output" not in value:
            return unwrap(value["data"])
    return value


def project_from(value: object) -> dict | None:
    value = unwrap(value)
    if isinstance(value, dict):
        inner = value.get("project")
        if isinstance(inner, dict):
            return inner
        if "id" in value or "status" in value:
            return value
    return None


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


def walk_dicts(value: object):
    if isinstance(value, dict):
        yield value
        for item in value.values():
            yield from walk_dicts(item)
    elif isinstance(value, list):
        for item in value:
            yield from walk_dicts(item)


def dicts_in_file(path: pathlib.Path):
    try:
        text = path.read_text(encoding="utf-8")
    except OSError:
        return
    if path.suffix.lower() == ".json":
        try:
            yield from walk_dicts(json.loads(text))
            return
        except json.JSONDecodeError:
            pass
    for value in iter_json_values(text):
        yield from walk_dicts(value)


def parse_out(relpath: str) -> object:
    path = ROOT / relpath
    require(path.is_file(), f"{relpath} is missing")
    text = path.read_text(encoding="utf-8")
    try:
        return unwrap(json.loads(text))
    except json.JSONDecodeError:
        pass
    values = list(iter_json_values(text))
    require(values, f"{relpath} carries no JSON value")
    return unwrap(values[0])


def contains_value(value: object, needle: str) -> bool:
    if isinstance(value, str):
        return needle in value
    if isinstance(value, dict):
        return any(needle in str(k) or contains_value(v, needle) for k, v in value.items())
    if isinstance(value, list):
        return any(contains_value(v, needle) for v in value)
    return False


def load_claim_truth():
    path = ROOT / "scripts/ci/claim_truth.py"
    require(path.is_file(), "scripts/ci/claim_truth.py is missing")
    spec = importlib.util.spec_from_file_location("wave2_claim_truth", path)
    if spec is None or spec.loader is None:
        raise CheckFailure("cannot import scripts/ci/claim_truth.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def pack_installed() -> bool:
    """True when the design-pack snapshot is materialised in this checkout."""
    return (ROOT / "docs/design/docs/outputs.js").is_file()


def int_or_none(value: object) -> int | None:
    return value if isinstance(value, int) and not isinstance(value, bool) else None


# ── closure-review parser and predicates (claim_truth is the authority) ─────────────────


def review_open_items_problems(ct, source: str, label: str) -> list[str]:
    try:
        items = ct.closure_review_open_items(source)
    except Exception as error:  # pragma: no cover - defensive
        return [f"{label}: open-items parser failed: {error}"]
    if items is None:
        return [f"{label} has no 'Open items' section"]
    if items:
        return [f"{label} lists an open item: {items[0]}"]
    return []


def review_md_problems(ct, md: str, old_id: str, required_tokens=()) -> list[str]:
    problems = review_open_items_problems(ct, md, "closure-review.md")
    if old_id and old_id not in md:
        problems.append(f"closure-review.md does not name the superseded review {old_id}")
    for token in required_tokens:
        if token not in md:
            problems.append(f"closure-review.md does not name {token}")
    return problems


def readback_problems(
    ct,
    doc: object,
    md: str,
    key: str,
    project_id: str,
    old_id: str,
) -> list[str]:
    if not isinstance(doc, dict):
        return ["documents-get.json does not carry a document object"]
    problems: list[str] = []
    doc_id = str(doc.get("id") or "")
    if not doc_id:
        problems.append("documents-get.json carries no document id")
    elif not UUID_RE.match(doc_id):
        problems.append(f"documents-get.json id {doc_id!r} is not a UUID")
    elif doc_id == old_id:
        problems.append(f"documents-get.json is still the superseded review {old_id}")
    meta = doc.get("meta") if isinstance(doc.get("meta"), dict) else {}
    if doc.get("category") != "closure-review":
        problems.append(f"documents-get.json category is {doc.get('category')!r}, not closure-review")
    unit = doc.get("unit") or meta.get("unit")
    if unit != key:
        problems.append(f"documents-get.json unit is {unit!r}, not {key}")
    if str(doc.get("project_id") or "") != project_id:
        problems.append(
            f"documents-get.json project_id is {doc.get('project_id')!r}, not {project_id}"
        )
    if doc.get("status") != "active":
        problems.append(f"documents-get.json status is {doc.get('status')!r}, not active")
    if doc.get("publishable") is not True:
        problems.append("documents-get.json is not publishable")
    if not nonempty(str(doc.get("published_at") or "")):
        problems.append("documents-get.json carries no published_at")
    title = str(doc.get("title") or "")
    if not nonempty(title):
        problems.append("documents-get.json carries no title")
    elif key not in title:
        problems.append(f"documents-get.json title {title!r} does not name {key}")
    body = str(doc.get("body") or "")
    if not nonempty(body):
        problems.append("documents-get.json carries no document body")
    else:
        problems.extend(review_open_items_problems(ct, body, "documents-get.json body"))
        if body.strip() != md.strip():
            problems.append("documents-get.json body differs from closure-review.md")
    return problems


def page_open_items_problems(ct, html_text: str, label: str) -> list[str]:
    return review_open_items_problems(ct, html_text, label)


def compose_input_problems(compose: object, md: str, key: str, project_id: str) -> list[str]:
    if not isinstance(compose, dict):
        return ["compose-input.json is not an object"]
    problems: list[str] = []
    if str(compose.get("project_id") or "") != project_id:
        problems.append(f"compose-input.json project_id is {compose.get('project_id')!r}, not {project_id}")
    if compose.get("category") != "closure-review":
        problems.append(f"compose-input.json category is {compose.get('category')!r}")
    if compose.get("unit") != key:
        problems.append(f"compose-input.json unit is {compose.get('unit')!r}, not {key}")
    title = str(compose.get("title") or "")
    if not nonempty(title):
        problems.append("compose-input.json has no title")
    elif key not in title:
        problems.append(f"compose-input.json title {title!r} does not name {key}")
    body = str(compose.get("body") or "")
    if body.strip() != md.strip():
        problems.append("compose-input.json body differs from closure-review.md")
    return problems


def decision_approver_id(decision: dict) -> str:
    return str(
        decision.get("approver_id")
        or decision.get("approver_user_id")
        or decision.get("approver")
        or ""
    ).strip()


def decision_approver_problem(
    decision: object,
    approver_id: str = APPROVER_ID,
    approver_name: str = APPROVER_NAME,
) -> str | None:
    if not isinstance(decision, dict):
        return "decision is not an object"
    pid = str(decision.get("approver_id") or decision.get("approver_user_id") or "").strip()
    name = str(decision.get("approver") or decision.get("approver_name") or "").strip()
    if not pid and not name:
        return "decision names no approver"
    if pid and pid != approver_id:
        return f"decision approver_id {pid!r} is not {approver_id}"
    if name and name not in (approver_name, approver_id):
        return f"decision approver {name!r} is not {approver_name}"
    return None


def decision_delegation(decision: dict) -> str:
    via = decision.get("via") if isinstance(decision.get("via"), dict) else {}
    return str(via.get("delegation_ref") or decision.get("delegation_ref") or "")


def find_gate_item(value: object, gate: str, target: str | None = None, gate_id: str | None = None):
    for item in walk_dicts(value):
        if str(item.get("gate") or "") != gate:
            continue
        if target is not None and str(item.get("target") or "") != target:
            continue
        if gate_id is not None and str(item.get("id") or "") != gate_id:
            continue
        if "status" in item or "id" in item or "decisions" in item:
            return item
    return None


def publish_gate_problems(
    latest_id: str,
    project_id: str,
    request_out: object,
    decide_out: object,
    readback: object,
    decide_input: object,
    request_input: object,
    publish_input: object,
    publish_out: object,
) -> list[str]:
    problems: list[str] = []
    target = f"document/{latest_id}"
    req_item = find_gate_item(request_out, "documents.publish", target)
    if req_item is None:
        problems.append(f"gate-request.out has no documents.publish approval for {target}")
    dec_item = find_gate_item(decide_out, "documents.publish", target)
    gate_id = ""
    if dec_item is None:
        problems.append(f"gate-decide.out has no documents.publish approval for {target}")
    else:
        gate_id = str(dec_item.get("id") or "")
        if not nonempty(gate_id):
            problems.append("gate-decide.out approval has no id")
        if str(dec_item.get("status") or "").lower() != "approved":
            problems.append(f"gate-decide.out status is {dec_item.get('status')!r}, not approved")
    if isinstance(request_input, dict):
        if request_input.get("gate") not in (None, "documents.publish"):
            problems.append(f"gate-request-input.json gate is {request_input.get('gate')!r}")
        if request_input.get("target") not in (None, target):
            problems.append(
                f"gate-request-input.json target is {request_input.get('target')!r}, not {target}"
            )
        proposed = request_input.get("proposed_input")
        if isinstance(proposed, dict) and str(proposed.get("id") or "") != latest_id:
            problems.append("gate-request-input.json proposed_input.id is not the published document")
    else:
        problems.append("gate-request-input.json is not an object")
    if isinstance(decide_input, dict):
        if str(decide_input.get("decision") or "").lower() != "approve":
            problems.append("gate-decide-input.json decision is not approve")
        if str(decide_input.get("delegation_ref") or "") != DELEGATION_REF:
            problems.append(
                f"gate-decide-input.json delegation_ref is {decide_input.get('delegation_ref')!r}, "
                f"not {DELEGATION_REF}"
            )
        if gate_id and decide_input.get("approval_id") and str(decide_input.get("approval_id")) != gate_id:
            problems.append("gate-decide-input.json approval_id does not match gate-decide.out")
    else:
        problems.append("gate-decide-input.json is not an object")
    if isinstance(publish_input, dict):
        if str(publish_input.get("id") or "") != latest_id:
            problems.append("publish-input.json id is not the published document")
        if publish_input.get("publish") is not True:
            problems.append("publish-input.json does not set publish: true")
    else:
        problems.append("publish-input.json is not an object")
    if isinstance(publish_out, dict):
        if str(publish_out.get("id") or "") != latest_id:
            problems.append("publish.out id is not the published document")
        if str(publish_out.get("status") or "") != "active":
            problems.append(f"publish.out status is {publish_out.get('status')!r}, not active")
        if publish_out.get("publishable") is not True:
            problems.append("publish.out is not publishable")
        if not nonempty(str(publish_out.get("published_at") or "")):
            problems.append("publish.out carries no published_at")
        if publish_out.get("category") != "closure-review":
            problems.append(f"publish.out category is {publish_out.get('category')!r}")
    else:
        problems.append("publish.out is not a document object")
    items = readback.get("items") if isinstance(readback, dict) else readback
    if not isinstance(items, list):
        items = []
    rb_item = None
    for item in items:
        if not isinstance(item, dict):
            continue
        if gate_id and str(item.get("id") or "") == gate_id:
            rb_item = item
            break
        if item.get("gate") == "documents.publish" and str(item.get("target") or "") == target:
            rb_item = item
            break
    if rb_item is not None:
        if rb_item.get("gate") != "documents.publish":
            problems.append(f"gate-readback.json gate is {rb_item.get('gate')!r}")
        if str(rb_item.get("status") or "").lower() != "approved":
            problems.append(f"gate-readback.json status is {rb_item.get('status')!r}, not approved")
        if str(rb_item.get("target") or "") != target:
            problems.append(f"gate-readback.json target is {rb_item.get('target')!r}, not {target}")
        decisions = [d for d in rb_item.get("decisions") or [] if isinstance(d, dict)]
        approves = [d for d in decisions if str(d.get("decision") or "").lower() == "approve"]
        if not approves:
            problems.append("gate-readback.json carries no approve decision")
        else:
            good = [
                d
                for d in approves
                if decision_approver_problem(d) is None
                and decision_delegation(d) == DELEGATION_REF
            ]
            if not good:
                problems.append(
                    "gate-readback.json has no approve decision by conveyor-approver under "
                    f"delegation {DELEGATION_REF}"
                )
        requested = rb_item.get("requested_by") or rb_item.get("requester")
        for decision in approves:
            aid = decision_approver_id(decision)
            if requested and aid and str(requested) == aid:
                problems.append("the publish gate requester decided their own gate")
    else:
        # No separate approvals.list read-back: accept the decision fields on the decide output.
        decide_dicts = list(walk_dicts(decide_out))
        approving = [
            d
            for d in decide_dicts
            if str(d.get("decision") or "").lower() == "approve"
            and (d.get("approver_id") or d.get("approver") or d.get("approver_name"))
        ]
        good = [
            d
            for d in approving
            if decision_approver_problem(d) is None
            and decision_delegation(d) == DELEGATION_REF
        ]
        if not good:
            problems.append(
                "no gate-readback.json and gate-decide.out carries no approve decision by "
                f"conveyor-approver under delegation {DELEGATION_REF}"
            )
        requested = None
        for candidate in decide_dicts:
            if candidate.get("requested_by"):
                requested = candidate.get("requested_by")
                break
        for decision in approving:
            aid = decision_approver_id(decision)
            if requested and aid and str(requested) == aid:
                problems.append("the publish gate requester decided their own gate")
    return problems


def closure_gate_problems(
    ct,
    project_id: str,
    gate: object,
    decisions: list[dict],
    asset: object,
    *,
    require_human: bool,
    expected_approver: str = APPROVER_ID,
    expected_approver_name: str = APPROVER_NAME,
    delegation_ref: str | None = None,
) -> list[str]:
    """Pure predicate over the closure gate, its decisions and the closure asset.

    Used on the real record and on mutated copies; claim_truth.closure_gate_result is the
    authority for the approved status, project target and distinct approver rule.
    """
    problems: list[str] = []
    if not isinstance(gate, dict):
        return ["closure gate is missing"]
    if gate.get("gate") != "closure":
        problems.append(f"closure gate gate is {gate.get('gate')!r}, not closure")
    if str(gate.get("project_id") or "") != project_id:
        problems.append(f"closure gate project_id is {gate.get('project_id')!r}, not {project_id}")
    gate_id = str(gate.get("id") or "")
    # Decisions nested under an approval row in approvals.list carry no approval_id; bind them
    # to this gate so claim_truth.closure_gate_result reads the same decisions as work.json.
    bound_decisions: list[dict] = []
    for decision in decisions or []:
        if not isinstance(decision, dict):
            continue
        bound = dict(decision)
        if gate_id and not bound.get("approval_id"):
            bound["approval_id"] = gate_id
        bound_decisions.append(bound)
    result = ct.closure_gate_result(project_id, [gate], bound_decisions)
    if not result.ok:
        problems.append(result.problem or "closure gate is not approved by a distinct approver")
    approves = [
        d
        for d in bound_decisions
        if str(d.get("decision") or "").lower() == "approve"
        and (not gate_id or not d.get("approval_id") or str(d.get("approval_id")) == gate_id)
    ]
    requester = gate.get("requested_by") or gate.get("requester") or gate.get("taken_by")
    if not requester and isinstance(gate.get("meta"), dict):
        requester = gate["meta"].get("taken_by")
    if not approves:
        problems.append("closure gate carries no approve decision")
    else:
        good = [d for d in approves if decision_approver_problem(d, expected_approver, expected_approver_name) is None]
        if require_human:
            good = [d for d in good if str(d.get("decided_by_kind") or "").lower() == "human"]
        if not good:
            detail = "human " if require_human else ""
            problems.append(
                f"closure gate has no {detail}approve decision by {expected_approver_name} ({expected_approver})"
            )
        if not nonempty(str(requester or "")):
            problems.append("closure gate names no requester to check distinctness")
        else:
            for decision in approves:
                aid = decision_approver_id(decision)
                if aid and str(aid) == str(requester):
                    problems.append("the closure gate requester approved their own gate")
    if delegation_ref is not None:
        meta = gate.get("meta") if isinstance(gate.get("meta"), dict) else {}
        got = str(gate.get("delegation_ref") or meta.get("delegation_ref") or "")
        if got != delegation_ref:
            problems.append(f"closure gate delegation_ref {got!r} != {delegation_ref!r}")
    if not isinstance(asset, dict):
        problems.append("closure asset read-back is missing")
    else:
        meta = gate.get("meta") if isinstance(gate.get("meta"), dict) else {}
        asset_id = str(meta.get("closure_asset_id") or gate.get("closure_asset_id") or "")
        if not nonempty(asset_id):
            problems.append("closure gate names no closure_asset_id")
        elif str(asset.get("id") or "") != asset_id:
            problems.append(
                f"closure asset id {asset.get('id')!r} != gate closure_asset_id {asset_id!r}"
            )
        if str(asset.get("kind") or "") != "closure":
            problems.append(f"closure asset kind is {asset.get('kind')!r}, not closure")
        if str(asset.get("status") or "").lower() != "approved":
            problems.append(f"closure asset status is {asset.get('status')!r}, not approved")
        if str(asset.get("project_id") or "") != project_id:
            problems.append(f"closure asset project_id is {asset.get('project_id')!r}, not {project_id}")
        owner = str(asset.get("owner_user_id") or asset.get("author_id") or asset.get("owner") or "")
        if owner and owner == expected_approver:
            problems.append("the closure asset owner approved their own closure")
    return problems


def t20_manifest_problems(manifest: object, live_status: str | None = None) -> list[str]:
    """T20 stays active: its manifest pins the active row and does not gate on closure.

    The lead scope correction (2026-12-25) keeps the live T20 row active (version 4); the
    closure gate and approved closure asset are recorded, but no `projects.close` runs and
    `T20.toml` stays on the active row with no closure checks.
    """
    if not isinstance(manifest, dict):
        return ["acceptance/programme/T20.toml is not a TOML object"]
    problems: list[str] = []
    project = manifest.get("project") if isinstance(manifest.get("project"), dict) else {}
    if str(project.get("key") or "") != "T20":
        problems.append(f"T20.toml project.key is {project.get('key')!r}, not T20")
    checks = manifest.get("check") if isinstance(manifest.get("check"), list) else []
    pins = [c for c in checks if isinstance(c, dict) and c.get("check") == "project"]
    pin_states = sorted({str(c.get("status") or "").lower() for c in pins})
    if not pins:
        problems.append("T20.toml has no project check row")
    elif pin_states != ["active"]:
        problems.append(f"T20.toml project check pins status {pin_states}, not active")
    if live_status is not None and str(live_status or "").lower() != "active":
        problems.append(f"T20 live project row is {live_status!r}, not active")
    if pins and live_status is not None:
        if pin_states and pin_states[0] != str(live_status or "").lower():
            problems.append(
                f"T20.toml pins status {pin_states[0]!r} while the project row is {live_status!r}"
            )
    gate_checks = [str(x) for x in (project.get("gate_checks") or [])]
    closure_rows = [
        c
        for c in checks
        if isinstance(c, dict) and c.get("check") in ("closure_outputs", "closure_gate")
    ]
    if closure_rows:
        problems.append(
            "T20.toml stays active and must not gate on closure checks: "
            f"{sorted(str(c.get('id') or c.get('check')) for c in closure_rows)}"
        )
    for cid in gate_checks:
        if cid in ("T20-closure-outputs", "T20-closure-gate"):
            problems.append(f"T20.toml gate_checks names active-forbidden closure check {cid}")
    return problems


POST_RESET_SNAPSHOT_SHA = "8d5494d8dd919e56a472a8fb45180325251dfb4c"
# After the 2026-12-26 programme record reset every tranche is planned and the project
# receipts re-run at the post-reset snapshot are honestly red — except T20, whose approved
# frozen scope baseline and scope-coverage acceptance (#4158) make its receipt green at the
# same snapshot. Each project's expected failing checks and the gap its failures must name
# are recorded here, never left open: a receipt at another snapshot or one failing for
# another reason is refused.
POST_RESET_RECEIPT_FAILURES = {
    "T1": {"T1-wsjf", "T1-demo-credits", "T1-artefact-standard", "T1-rework", "T1-scope-coverage", "gate"},
    "T2": {"T2-wsjf", "T2-artefact-standard", "T2-rework", "gate"},
    "T10": {"T10-wsjf", "T10-demo-credits", "T10-artefact-standard", "T10-rework", "T10-scope-coverage", "gate"},
    "T20": set(),
}
POST_RESET_RECEIPT_GAPS = {
    "T1": "project_in_unauthorised_tranche:T1",
    "T2": "project_in_unauthorised_tranche:T2",
    "T10": "project_in_unauthorised_tranche:T10",
    "T20": "",
}
# T20's approved frozen scope baseline (#4158) makes its receipt green at the post-reset
# snapshot; T1/T2/T10 remain honestly red on the post-reset gaps.
POST_RESET_RECEIPT_GREEN = {"T20"}


def receipt_post_reset_problems(receipt: object, key: str) -> list[str]:
    """The post-reset acceptance receipt: at the post-reset snapshot, honestly red with the
    exact failing-check set the reset records for the key and its failures naming the
    post-reset gap — or, for a key in POST_RESET_RECEIPT_GREEN (T20), green with no failing
    check and no failure. A receipt at another snapshot, a wrong verdict or an unexpected
    failing check is refused."""
    if not isinstance(receipt, dict):
        return [f"docs/evidence/rework/{key}.json is not an object"]
    problems: list[str] = []
    green_expected = key in POST_RESET_RECEIPT_GREEN
    want_verdict = "green" if green_expected else "red"
    if receipt.get("verdict") != want_verdict:
        problems.append(
            f"{key} receipt verdict is {receipt.get('verdict')!r}, not the post-reset {want_verdict}"
        )
    if receipt.get("project") not in (None, key):
        problems.append(f"{key} receipt project is {receipt.get('project')!r}")
    snapshot = receipt.get("snapshot") if isinstance(receipt.get("snapshot"), dict) else {}
    if snapshot.get("git_sha") != POST_RESET_SNAPSHOT_SHA:
        problems.append(
            f"{key} receipt snapshot is {snapshot.get('git_sha')!r}, not the post-reset snapshot"
        )
    checks = receipt.get("checks")
    if not isinstance(checks, list) or not checks:
        problems.append(f"{key} receipt carries no checks")
    else:
        failed = set()
        for check in checks:
            if not isinstance(check, dict):
                problems.append(f"{key} receipt carries a non-object check")
                continue
            identifier = str(check.get("id") or check.get("check") or "?")
            if str(check.get("result") or "").lower() != "pass":
                failed.add(identifier)
            if (
                check.get("kind") == "command"
                and check.get("exit") is not None
                and check.get("exit") != 0
                and str(check.get("result") or "").lower() == "pass"
            ):
                problems.append(f"{key} receipt command check {identifier} exited {check.get('exit')} but is recorded pass")
        expected = set() if green_expected else POST_RESET_RECEIPT_FAILURES.get(key, set())
        if failed != expected:
            problems.append(
                f"{key} receipt failing checks are {sorted(failed)}, expected {sorted(expected)}"
            )
    failures = receipt.get("failures")
    if green_expected:
        if isinstance(failures, list) and failures:
            problems.append(f"{key} green receipt records failures: {failures[:3]!r}")
    elif not isinstance(failures, list) or not failures:
        problems.append(f"{key} receipt records no failures (a post-reset receipt is honestly red)")
    else:
        joined = " ".join(str(item) for item in failures)
        gap = POST_RESET_RECEIPT_GAPS.get(key, "")
        if gap and gap not in joined:
            problems.append(f"{key} receipt failures do not name {gap}")
    return problems


# Under remediation U3.3 (#3737) a project claim is PROVEN only on qualifying behavioural
# evidence. The T1/T2/T20 receipts rest on record reads/self-tests/static gates and T20's
# work-package scenario has no succeeded run in the snapshot, so the honest verdict is
# UNPROVEN while the closure reviews, gates and green receipts stay verified.
BEHAVIOURAL_UNPROVEN_NEEDLES = {
    "T1": "the acceptance receipt is red",
    "T2": "the acceptance receipt is red",
    "T20": "no succeeded scenario run",
}


def project_claim_row_problems(row: object, key: str, receipt_sha: str | None) -> list[str]:
    if not isinstance(row, dict):
        return [f"claims.json has no project:{key} row"]
    problems: list[str] = []
    if row.get("verdict") != "UNPROVEN":
        problems.append(
            f"project:{key} verdict is {row.get('verdict')!r}, not honestly UNPROVEN on the U3.3 behavioural proof rule"
        )
    needle = BEHAVIOURAL_UNPROVEN_NEEDLES.get(key, "no qualifying behavioural evidence")
    if needle not in str(row.get("reason") or ""):
        problems.append(
            f"project:{key} reason does not name the missing behavioural proof: {row.get('reason')!r}"
        )
    evidence = row.get("evidence") if isinstance(row.get("evidence"), dict) else {}
    expected_file = f"docs/evidence/rework/{key}.json"
    if evidence.get("file") != expected_file:
        problems.append(f"project:{key} evidence.file is {evidence.get('file')!r}, not {expected_file}")
    if receipt_sha is not None and str(evidence.get("sha256") or "").lower() != receipt_sha.lower():
        problems.append(f"project:{key} evidence.sha256 does not match {expected_file}")
    return problems


def study_figure_problems(study_doc: object, count: int) -> list[str]:
    problems: list[str] = []
    if not isinstance(study_doc, dict):
        return [f"{STUDY_DIR}/figures.json is not an object"]
    figures = study_doc.get("figures") if isinstance(study_doc.get("figures"), dict) else None
    if figures is None:
        problems.append(f"{STUDY_DIR}/figures.json carries no figures object")
        return problems
    artefacts = figures.get("artefacts") if isinstance(figures.get("artefacts"), dict) else {}
    documents = int_or_none(artefacts.get("documents"))
    published = int_or_none(artefacts.get("documents_published"))
    if documents is None:
        problems.append(f"{STUDY_DIR} figures carry no artefacts.documents count")
    elif documents != count:
        problems.append(f"{STUDY_DIR} figures documents {documents} != output count {count}")
    if published is None:
        problems.append(f"{STUDY_DIR} figures carry no artefacts.documents_published count")
    elif published != count:
        problems.append(f"{STUDY_DIR} figures documents_published {published} != output count {count}")
    return problems


def _outputs_count_from_js(text: str) -> int | None:
    prefix = "window.CONVEYOR_OUTPUTS = "
    raw = text.strip()
    if not raw.startswith(prefix):
        return None
    try:
        document = json.loads(raw[len(prefix):].rstrip().rstrip(";"))
    except (json.JSONDecodeError, ValueError):
        return None
    outputs = document.get("outputs") if isinstance(document, dict) else None
    return len(outputs) if isinstance(outputs, list) else None


def pinned_bundle_manifest(pin: object) -> tuple[dict | None, bytes | None]:
    """The manifest at the pin's immutable bundle commit, read from git.

    Returns `(manifest, raw_bytes)`; `(None, None)` when the pin names no valid 40-hex
    commit or the commit carries no readable docs/design/data/manifest.json.
    """
    if not isinstance(pin, dict):
        return None, None
    commit = str(pin.get("bundle_commit") or "")
    if not re.fullmatch(r"[0-9a-fA-F]{40}", commit):
        return None, None
    proc = subprocess.run(
        ["git", "-C", str(ROOT), "show", f"{commit}:docs/design/data/manifest.json"],
        capture_output=True,
    )
    if proc.returncode != 0:
        return None, None
    raw = proc.stdout
    try:
        return json.loads(raw.decode("utf-8")), raw
    except (UnicodeDecodeError, json.JSONDecodeError):
        return None, raw


def pinned_snapshot_problems(pin: object, count: int, installed_manifest: object) -> list[str]:
    """Verify the current snapshot identity through the pin's bundle manifest.

    The conformance baseline is a historical accepted record for an earlier snapshot and is
    not rewritten when the pin advances; the pin names the immutable bundle commit whose
    docs/design/data/manifest.json carries the current git_sha, generated_at, sha256 and the
    outputs count the installed manifest and receipts must match.
    """
    problems: list[str] = []
    if not isinstance(pin, dict):
        return [f"{PIN} is not an object"]
    if pin.get("schema") != "design-pack-snapshot-pin/v1":
        problems.append(f"{PIN} schema is {pin.get('schema')!r}")
    commit = str(pin.get("bundle_commit") or "")
    pin_sha = str(pin.get("bundle_manifest_sha256") or pin.get("bundle_manifest_sha") or "")
    generated = str(pin.get("generated_at") or "")
    if not re.fullmatch(r"[0-9a-fA-F]{40}", commit):
        problems.append(f"{PIN} bundle_commit is not a 40-hex commit")
        commit = ""
    if not re.fullmatch(r"[0-9a-fA-F]{64}", pin_sha):
        problems.append(f"{PIN} carries no valid bundle_manifest_sha256")
    if pin.get("outputs") != count:
        problems.append(f"{PIN} outputs {pin.get('outputs')!r} != output count {count}")
    if not generated:
        problems.append(f"{PIN} carries no generated_at")
    bundle_manifest = None
    if commit:
        bundle_manifest, bundle_raw = pinned_bundle_manifest(pin)
        if bundle_raw is None:
            problems.append(
                f"{PIN} bundle_commit {commit} carries no readable docs/design/data/manifest.json"
            )
        else:
            actual = hashlib.sha256(bundle_raw).hexdigest()
            if pin_sha and actual.lower() != pin_sha.lower():
                problems.append(
                    f"{PIN} bundle_manifest_sha256 {pin_sha} != pinned bundle manifest sha256 {actual}"
                )
            if bundle_manifest is None:
                problems.append("pinned bundle manifest is not valid JSON")
        if isinstance(bundle_manifest, dict):
            if str(bundle_manifest.get("generated_at") or "") != generated:
                problems.append(
                    f"{PIN} generated_at {generated!r} != pinned bundle manifest "
                    f"{bundle_manifest.get('generated_at')!r}"
                )
            if not re.fullmatch(r"[0-9a-fA-F]{40}", str(bundle_manifest.get("git_sha") or "")):
                problems.append("pinned bundle manifest carries no 40-hex git_sha")
            outs = subprocess.run(
                ["git", "-C", str(ROOT), "show", f"{commit}:docs/design/docs/outputs.js"],
                capture_output=True,
            )
            if outs.returncode != 0:
                problems.append("pinned bundle docs/design/docs/outputs.js is unreadable")
            else:
                bundle_count = _outputs_count_from_js(outs.stdout.decode("utf-8", "replace"))
                if bundle_count is None:
                    problems.append("pinned bundle outputs.js is unreadable")
                elif bundle_count != count:
                    problems.append(
                        f"pinned bundle outputs.js carries {bundle_count} outputs != output count {count}"
                    )
                elif pin.get("outputs") != bundle_count:
                    problems.append(
                        f"{PIN} outputs {pin.get('outputs')!r} != pinned bundle outputs.js {bundle_count}"
                    )
    if installed_manifest is not None:
        if not isinstance(installed_manifest, dict):
            problems.append("docs/design/data/manifest.json is not an object")
        else:
            if str(installed_manifest.get("generated_at") or "") != generated:
                problems.append(
                    f"{PIN} generated_at {generated!r} != installed manifest "
                    f"{installed_manifest.get('generated_at')!r}"
                )
            if not re.fullmatch(r"[0-9a-fA-F]{40}", str(installed_manifest.get("git_sha") or "")):
                problems.append("installed manifest carries no 40-hex git_sha")
            if isinstance(bundle_manifest, dict) and str(
                installed_manifest.get("git_sha") or ""
            ) != str(bundle_manifest.get("git_sha") or ""):
                problems.append(
                    f"installed manifest git_sha {installed_manifest.get('git_sha')!r} != "
                    f"pinned bundle manifest git_sha {bundle_manifest.get('git_sha')!r}"
                )
    return problems


def derived_record_problems(ct, key: str, rows: list[dict], installed: bool) -> list[str]:
    problems: list[str] = []
    claim_outputs = [r for r in rows if isinstance(r, dict) and r.get("kind") == "output"]
    manifest = None
    if installed:
        outputs = ct.load_outputs_index(ROOT)
        if not outputs:
            problems.append("docs/design/docs/outputs.js carries no outputs")
        count = len(outputs) if outputs else 0
        if count and len(claim_outputs) != count:
            problems.append(f"claims output rows {len(claim_outputs)} != outputs.js outputs {count}")
        manifest_path = ROOT / "docs/design/data/manifest.json"
        if manifest_path.is_file():
            try:
                manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
            except json.JSONDecodeError as error:
                problems.append(f"docs/design/data/manifest.json is not valid JSON: {error}")
        else:
            problems.append("docs/design/data/manifest.json is missing")
    else:
        count = len(claim_outputs)
        if count == 0:
            problems.append("claims.json carries no output rows")
    # Current snapshot identity comes from the pin's bundle manifest (and the installed
    # manifest when the pack is materialised), not from the historical conformance-baseline
    # header: the accepted baseline is an earlier snapshot and is not rewritten by a refresh.
    pin_path = ROOT / PIN
    pin = None
    if not pin_path.is_file():
        problems.append(f"{PIN} is missing")
    else:
        try:
            pin = json.loads(pin_path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as error:
            problems.append(f"{PIN} is not valid JSON: {error}")
        if pin is not None and not isinstance(pin, dict):
            problems.append(f"{PIN} is not an object")
            pin = None
    token = str(count)
    formatted = f"{count:,}"

    # Study snapshot 2026-12-27.
    study_path = ROOT / STUDY_DIR / "figures.json"
    study_doc = None
    if not study_path.is_file():
        problems.append(f"{STUDY_DIR}/figures.json is missing")
    else:
        try:
            study_doc = json.loads(study_path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as error:
            problems.append(f"{STUDY_DIR}/figures.json is not valid JSON: {error}")
        if study_doc is not None:
            problems.extend(study_figure_problems(study_doc, count))
            identity_manifest = manifest if installed and isinstance(manifest, dict) else None
            identity_label = "installed manifest"
            if identity_manifest is None and isinstance(pin, dict):
                identity_manifest, _ = pinned_bundle_manifest(pin)
                identity_label = "pinned bundle manifest"
            if isinstance(identity_manifest, dict) and isinstance(study_doc, dict):
                study_manifest = study_doc.get("manifest")
                if not isinstance(study_manifest, dict):
                    figures = study_doc.get("figures") if isinstance(study_doc.get("figures"), dict) else {}
                    study_manifest = figures.get("manifest") if isinstance(figures.get("manifest"), dict) else None
                if not isinstance(study_manifest, dict):
                    problems.append(f"{STUDY_DIR}/figures.json carries no manifest identity")
                else:
                    for field in ("generated_at", "git_sha"):
                        if identity_manifest.get(field) and str(study_manifest.get(field)) != str(identity_manifest.get(field)):
                            problems.append(
                                f"{STUDY_DIR} manifest {field} {study_manifest.get(field)!r} "
                                f"!= {identity_label} {identity_manifest.get(field)!r}"
                            )
                    inst_mig = identity_manifest.get("migration") if isinstance(identity_manifest.get("migration"), dict) else {}
                    study_mig = study_manifest.get("migration") if isinstance(study_manifest.get("migration"), dict) else {}
                    if (
                        inst_mig.get("version") is not None
                        and study_mig.get("version") is not None
                        and inst_mig.get("version") != study_mig.get("version")
                    ):
                        problems.append(
                            f"{STUDY_DIR} migration version {study_mig.get('version')!r} "
                            f"!= {identity_label} {inst_mig.get('version')!r}"
                        )
                    if identity_manifest.get("tenant") and study_manifest.get("tenant") and identity_manifest.get("tenant") != study_manifest.get("tenant"):
                        problems.append(
                            f"{STUDY_DIR} tenant {study_manifest.get('tenant')!r} != {identity_label} {identity_manifest.get('tenant')!r}"
                        )

    # Study page §5 cites the snapshot and the count.
    page_path = ROOT / STUDY_PAGE
    if not page_path.is_file():
        problems.append(f"{STUDY_PAGE} is missing")
    else:
        page = page_path.read_text(encoding="utf-8")
        section = re.search(r"(?ms)^##\s+5\..*?(?=^##\s+|\Z)", page)
        if section is None:
            problems.append(f"{STUDY_PAGE} has no §5 section")
        else:
            section_text = section.group(0)
            if "study-snapshot-2026-12-31" not in section_text:
                problems.append(f"{STUDY_PAGE} §5 does not cite study-snapshot-2026-12-31")
            if formatted not in section_text and token not in section_text:
                problems.append(f"{STUDY_PAGE} §5 does not cite the {formatted}-document count")

    # Programme progress dossier.
    progress_path = ROOT / PROGRESS
    if not progress_path.is_file():
        problems.append(f"{PROGRESS} is missing")
    else:
        progress = progress_path.read_text(encoding="utf-8")
        if formatted not in progress and token not in progress:
            problems.append(f"{PROGRESS} does not state the {formatted}-document snapshot count")

    # Shortcut register.
    register_path = ROOT / "docs/evidence/choice-analysis/shortcut-register.json"
    if not register_path.is_file():
        problems.append("docs/evidence/choice-analysis/shortcut-register.json is missing")
    else:
        try:
            register = json.loads(register_path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as error:
            problems.append(f"shortcut-register.json is not valid JSON: {error}")
            register = None
        if isinstance(register, dict):
            metrics = register.get("metrics") if isinstance(register.get("metrics"), dict) else {}
            if metrics.get("documents") != count:
                problems.append(
                    f"shortcut-register.json documents {metrics.get('documents')!r} != output count {count}"
                )
        elif register is not None:
            problems.append("shortcut-register.json is not an object")

    # claims27 pin.
    claims27_path = ROOT / CLAIMS27
    if not claims27_path.is_file():
        problems.append(f"{CLAIMS27} is missing")
    else:
        claims27 = claims27_path.read_text(encoding="utf-8")
        if token not in claims27 and formatted not in claims27:
            problems.append(f"claims27.sh does not pin the {formatted}-output count")
        literal = re.search(r"len\(\s*outs\s*\)\s*!=\s*(\d+)", claims27)
        if literal and int(literal.group(1)) != count:
            problems.append(
                f"claims27.sh expects {literal.group(1)} output rows; the record carries {count}"
            )
        comments = "\n".join(
            line
            for line in claims27.splitlines()
            if line.lstrip().startswith("#") and "@verify=" not in line
        )
        if token not in comments and formatted not in comments:
            problems.append(f"claims27.sh header comment does not state the {formatted}-output snapshot count")

    if isinstance(pin, dict):
        problems.extend(pinned_snapshot_problems(pin, count, manifest if installed else None))
    baseline_path = ROOT / "docs/evidence/conformance-baseline.json"
    if not baseline_path.is_file():
        problems.append("the accepted conformance baseline docs/evidence/conformance-baseline.json is missing")
    else:
        try:
            baseline_doc = json.loads(baseline_path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as error:
            problems.append(f"{baseline_path.name} is not valid JSON: {error}")
            baseline_doc = None
        if baseline_doc is not None and not isinstance(baseline_doc, dict):
            problems.append("conformance baseline is not an object")
    return problems


# ── T1 / T2 closure review reconciliation ──────────────────────────────────────────────


def installed_review_problems(
    ct,
    key: str,
    project_id: str,
    old_id: str,
    latest_id: str,
    md: str,
) -> list[str]:
    outputs = ct.load_outputs_index(ROOT)
    if not outputs:
        return ["docs/design/docs/outputs.js carries no outputs"]
    rows = [
        row
        for row in outputs
        if isinstance(row, dict)
        and row.get("category") == "closure-review"
        and (row.get("project_key") == key or row.get("project_id") == project_id)
    ]
    if not rows:
        return [f"outputs.js has no published {key} closure-review output"]
    latest = max(rows, key=lambda row: (str(row.get("published_at") or ""), str(row.get("id") or "")))
    problems: list[str] = []
    if str(latest.get("id") or "") != latest_id:
        problems.append(
            f"latest published {key} closure-review output is {latest.get('id')!r}, "
            f"not the act pack read-back {latest_id!r}"
        )
    if latest_id == old_id:
        problems.append(f"the latest {key} closure review is still the superseded review {old_id}")
    if not nonempty(str(latest.get("published_at") or "")):
        problems.append(f"latest {key} closure-review output carries no published_at")
    path = str(latest.get("path") or "")
    page = (ROOT / "docs/design" / path) if path else None
    if page is None or not page.is_file():
        problems.append(f"published page for {latest_id} is missing ({path!r})")
    else:
        problems.extend(page_open_items_problems(ct, page.read_text(encoding="utf-8"), f"page output-{latest_id}.html"))
    reviews = ct.collect_closure_reviews(outputs, key, project_id, ct.root_page_loader(ROOT))
    review_problem = ct.closure_review_problem(reviews)
    if review_problem:
        problems.append(f"claim truth reports a closure-review problem: {review_problem}")
    return problems


def bare_review_claim_problems(key: str, latest_id: str) -> list[str]:
    problems: list[str] = []
    claims = load_json("docs/evidence/claims.json")
    rows = [r for r in (claims.get("rows") if isinstance(claims, dict) else []) or [] if isinstance(r, dict)]
    output_row = next((r for r in rows if r.get("id") == f"output:{latest_id}"), None)
    if output_row is None:
        problems.append(f"claims.json carries no output row for the superseding review {latest_id}")
    else:
        if output_row.get("kind") != "output" or output_row.get("category") != "closure-review":
            problems.append(f"claims row output:{latest_id} is not a closure-review output")
        if key not in str(output_row.get("title") or ""):
            problems.append(f"claims row output:{latest_id} title does not name {key}")
    project_row = next((r for r in rows if r.get("id") == f"project:{key}"), None)
    if project_row is not None:
        reason = str(project_row.get("reason") or "")
        if "closure review lists an open item" in reason or "no published closure review" in reason:
            problems.append(f"claim truth still reports a closure-review refusal for {key}: {reason[:160]}")
    ledger_path = ROOT / "docs/evidence/closure-open-items.json"
    if ledger_path.is_file():
        try:
            ledger = json.loads(ledger_path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as error:
            problems.append(f"docs/evidence/closure-open-items.json is not valid JSON: {error}")
            ledger = {}
        if isinstance(ledger, dict):
            for review in ledger.get("reviews") or []:
                if not isinstance(review, dict):
                    continue
                rid = str(review.get("review") or "")
                if rid in (f"output-{latest_id}", f"output:{latest_id}") and (review.get("items") or []):
                    problems.append(f"closure-open-items.json still lists items for the superseding review {latest_id}")
    return problems


def negative_review_fixtures(ct, md: str, old_id: str, readback: object, key: str, project_id: str) -> str:
    opened = re.sub(
        r"(?ms)^##\s+Open items\s*\n.*?(?=^##\s+|\Z)",
        "## Open items\n\n- an open item\n\n",
        md,
    )
    if opened == md:
        # The section is a trailing section with no following heading.
        opened = re.sub(
            r"(?ms)^##\s+Open items\s*\n.*\Z",
            "## Open items\n\n- an open item\n",
            md,
        )
    require(opened != md, "negative fixture: could not mutate the Open items section")
    require(
        ct.closure_review_open_items(opened),
        "negative fixture: the real open-items parser did not refuse an open item",
    )
    synthetic = {
        "id": str(readback.get("id") or "") if isinstance(readback, dict) else "",
        "title": "mutation",
        "published": True,
        "published_at": "2026-12-25T00:00:00Z",
        "status": "active",
        "html": opened,
    }
    require(
        ct.closure_review_problem([synthetic]),
        "negative fixture: claim_truth.closure_review_problem did not refuse an open item",
    )
    good = dict(synthetic)
    good["html"] = md
    require(
        ct.closure_review_problem([good]) is None,
        "negative fixture: claim_truth.closure_review_problem refused the clean review body",
    )
    require(
        review_md_problems(ct, opened, old_id),
        "negative fixture: review_md_problems did not refuse an open item",
    )
    draft = copy.deepcopy(readback)
    if isinstance(draft, dict):
        draft["status"] = "draft"
        draft["publishable"] = False
        require(
            readback_problems(ct, draft, md, key, project_id, old_id),
            "negative fixture: readback_problems did not refuse a draft read-back",
        )
    return "open-item, draft-readback"


def check_review_reconcile(key: str) -> str:
    ct = load_claim_truth()
    old_id = OLD_REVIEW[key]
    project_id = PROJECT_ID[key]
    pack = REVIEW_PACK[key]
    require((ROOT / pack).is_dir(), f"{pack} is missing")
    for name in REVIEW_PACK_FILES:
        require((ROOT / pack / name).is_file(), f"{pack}/{name} is missing")

    md = read_text(f"{pack}/closure-review.md")
    required_tokens = ("v1-t2-3", "v1-t2-6", "v1-t2-5") if key == "T2" else ()
    problems = review_md_problems(ct, md, old_id, required_tokens)
    require(not problems, f"{key} closure-review.md: {'; '.join(problems)}")

    compose_input = load_json(f"{pack}/compose-input.json")
    problems = compose_input_problems(compose_input, md, key, project_id)
    require(not problems, f"{key} compose-input.json: {'; '.join(problems)}")

    readback = unwrap(load_json(f"{pack}/documents-get.json"))
    problems = readback_problems(ct, readback, md, key, project_id, old_id)
    require(not problems, f"{key} documents-get.json: {'; '.join(problems)}")
    latest_id = str(readback.get("id") or "")

    compose_out = parse_out(f"{pack}/compose.out")
    problems = []
    if not isinstance(compose_out, dict):
        problems.append("compose.out is not a document object")
    else:
        if str(compose_out.get("id") or "") != latest_id:
            problems.append("compose.out id is not the documents-get document")
        if compose_out.get("category") != "closure-review" or (compose_out.get("unit") or (compose_out.get("meta") or {}).get("unit")) != key:
            problems.append("compose.out category/unit is not the closure review")
        if str(compose_out.get("body") or "").strip() != md.strip():
            problems.append("compose.out body differs from closure-review.md")
    require(not problems, f"{key} compose.out: {'; '.join(problems)}")

    request_publish_input = load_json(f"{pack}/request-publish-input.json")
    request_publish_out = parse_out(f"{pack}/request-publish.out")
    problems = []
    if not isinstance(request_publish_input, dict) or str(request_publish_input.get("id") or "") != latest_id:
        problems.append("request-publish-input.json id is not the composed document")
    if not contains_value(request_publish_out, latest_id) and not (
        isinstance(request_publish_out, dict) and nonempty(str(request_publish_out.get("publish_requested_at") or ""))
    ):
        problems.append("request-publish.out is not the publish request for the composed document")
    require(not problems, f"{key} request-publish: {'; '.join(problems)}")

    gate_request_input = load_json(f"{pack}/gate-request-input.json")
    gate_request_out = parse_out(f"{pack}/gate-request.out")
    gate_decide_input = load_json(f"{pack}/gate-decide-input.json")
    gate_decide_out = parse_out(f"{pack}/gate-decide.out")
    gate_readback = load_json(f"{pack}/gate-readback.json") if (ROOT / pack / "gate-readback.json").is_file() else None
    publish_input = load_json(f"{pack}/publish-input.json")
    publish_out = parse_out(f"{pack}/publish.out")
    problems = publish_gate_problems(
        latest_id,
        project_id,
        gate_request_out,
        gate_decide_out,
        gate_readback,
        gate_decide_input,
        gate_request_input,
        publish_input,
        publish_out,
    )
    require(not problems, f"{key} publish gate: {'; '.join(problems)}")

    readme = read_text(f"{pack}/README.md")
    require(nonempty(readme), f"{pack}/README.md is empty")
    require(old_id in readme, f"{pack}/README.md does not name the superseded review {old_id}")

    successor_rel = f"docs/evidence/rework/{key}/README.md"
    successor = read_text(successor_rel)
    require(nonempty(successor), f"{successor_rel} is empty")
    require(old_id in successor, f"{successor_rel} does not name the superseded review {old_id}")
    require(latest_id in successor, f"{successor_rel} does not name the superseding review {latest_id}")
    require(
        re.search(r"(?i)supersed", successor),
        f"{successor_rel} does not record the supersession/successor pointer",
    )

    if pack_installed():
        problems = installed_review_problems(ct, key, project_id, old_id, latest_id, md)
        require(not problems, f"{key} installed outputs index: {'; '.join(problems)}")
        source = "outputs.js"
    else:
        problems = bare_review_claim_problems(key, latest_id)
        require(not problems, f"{key} committed claim truth: {'; '.join(problems)}")
        source = "claims.json + closure-open-items.json"

    negatives = negative_review_fixtures(ct, md, old_id, readback, key, project_id)
    return (
        f"latest published {key} closure review {latest_id} is active/publishable with Open items None., "
        f"act pack complete, successor pointer names {old_id}, claim truth clean ({source}); "
        f"negatives refused: {negatives}"
    )


# ── T20 closure gate ───────────────────────────────────────────────────────────────────


def t20_review_precondition(ct) -> str:
    if pack_installed():
        outputs = ct.load_outputs_index(ROOT)
        rows = [
            r
            for r in outputs
            if isinstance(r, dict)
            and r.get("category") == "closure-review"
            and (r.get("project_key") == "T20" or r.get("project_id") == T20_PROJECT_ID)
        ]
        require(rows, "outputs.js has no published T20 closure-review output")
        latest = max(rows, key=lambda r: (str(r.get("published_at") or ""), str(r.get("id") or "")))
        reviews = ct.collect_closure_reviews(outputs, "T20", T20_PROJECT_ID, ct.root_page_loader(ROOT))
        problem = ct.closure_review_problem(reviews)
        require(not problem, f"T20 latest published closure review is not clean: {problem}")
        require(str(latest.get("id") or "") != T20_OLD_REVIEW, "T20's latest closure review is still the 2026-12-21 review")
        return str(latest.get("id") or "")
    review_rel = "docs/evidence/t20/closure/reconcile-act/documents-get.json"
    doc = unwrap(load_json(review_rel))
    require(isinstance(doc, dict), f"{review_rel} is not a document object")
    require(str(doc.get("id") or "") != T20_OLD_REVIEW, f"{review_rel} is the 2026-12-21 review")
    synthetic = {
        "id": str(doc.get("id") or ""),
        "title": str(doc.get("title") or ""),
        "published": bool(doc.get("published_at")),
        "published_at": str(doc.get("published_at") or ""),
        "status": doc.get("status"),
        "html": str(doc.get("body") or ""),
    }
    problem = ct.closure_review_problem([synthetic])
    require(not problem, f"T20 committed closure review is not clean: {problem}")
    return str(doc.get("id") or "")


def resolve_pack_file(pack: str, names: tuple[str, ...]) -> str:
    for name in names:
        if (ROOT / pack / name).is_file():
            return name
    require(False, f"{pack}/{' or '.join(names)} is missing")
    raise AssertionError("unreachable")


def _asset_from(value: object) -> dict | None:
    value = unwrap(value)
    if isinstance(value, dict):
        for key in ("asset", "governed_asset"):
            if isinstance(value.get(key), dict):
                return value[key]
        if "items" in value and isinstance(value["items"], list):
            rows = [r for r in value["items"] if isinstance(r, dict)]
            if rows:
                if len(rows) == 1:
                    return rows[0]
                for row in rows:
                    if row.get("kind") == "closure":
                        return row
        if "id" in value and "status" in value:
            return value
    if isinstance(value, list):
        rows = [r for r in value if isinstance(r, dict) and r.get("kind") == "closure"]
        if len(rows) == 1:
            return rows[0]
        if rows:
            return rows[0]
    return None


def check_t20_closure_gate() -> str:
    ct = load_claim_truth()
    review_id = t20_review_precondition(ct)
    pack = T20_PACK
    require((ROOT / pack).is_dir(), f"{pack} is missing")
    files = {key: resolve_pack_file(pack, names) for key, names in T20_PACK_FILES.items()}

    close_input = load_json(f"{pack}/{files['close_request_input']}")
    problems: list[str] = []
    if not isinstance(close_input, dict):
        problems.append(f"{files['close_request_input']} is not an object")
    else:
        if str(close_input.get("id") or "") != T20_PROJECT_ID:
            problems.append(f"{files['close_request_input']} id is {close_input.get('id')!r}")
        if not nonempty(str(close_input.get("closure") or "")):
            problems.append(f"{files['close_request_input']} carries no closure narrative")
        if str(close_input.get("delegation_ref") or "") != DELEGATION_REF:
            problems.append(
                f"{files['close_request_input']} delegation_ref is {close_input.get('delegation_ref')!r}, "
                f"not {DELEGATION_REF}"
            )
        if not has_content(close_input.get("evidence")):
            problems.append(f"{files['close_request_input']} carries no acceptance manifest evidence")
    require(not problems, f"T20 close request input: {'; '.join(problems)}")

    close_out = parse_out(f"{pack}/{files['close_request_out']}")
    require(isinstance(close_out, dict), f"{pack}/{files['close_request_out']} is not an object")
    approval_id = str(close_out.get("approval_id") or "")
    closure_asset_id = str(close_out.get("closure_asset_id") or "")
    problems = []
    if str(close_out.get("project_id") or "") != T20_PROJECT_ID:
        problems.append(f"{files['close_request_out']} project_id is not T20")
    if not UUID_RE.match(approval_id):
        problems.append(f"{files['close_request_out']} carries no approval_id")
    if not UUID_RE.match(closure_asset_id):
        problems.append(f"{files['close_request_out']} carries no closure_asset_id")
    if close_out.get("status") not in (None, "requested"):
        problems.append(f"{files['close_request_out']} status is {close_out.get('status')!r}, not requested")
    require(not problems, f"T20 close request output: {'; '.join(problems)}")

    decide_input = load_json(f"{pack}/{files['decide_input']}")
    problems = []
    if not isinstance(decide_input, dict):
        problems.append(f"{files['decide_input']} is not an object")
    else:
        if str(decide_input.get("approval_id") or "") != approval_id:
            problems.append(f"{files['decide_input']} approval_id does not match the closure gate")
        if str(decide_input.get("decision") or "").lower() != "approve":
            problems.append(f"{files['decide_input']} decision is not approve")
        if "delegation_ref" in decide_input:
            problems.append(
                f"{files['decide_input']} carries delegation_ref; the human decision route omits it "
                "so approvals_decide records decided_by_kind=human"
            )
    require(not problems, f"T20 approval decision input: {'; '.join(problems)}")

    decide = parse_out(f"{pack}/{files['decide_out']}")
    require(isinstance(decide, dict), f"{pack}/{files['decide_out']} is not an object")
    problems = []
    decide_id = str(decide.get("approval_id") or decide.get("id") or "")
    if decide_id != approval_id:
        problems.append(f"{files['decide_out']} approval_id does not match the closure gate")
    if decide.get("gate") != "closure":
        problems.append(f"{files['decide_out']} gate is {decide.get('gate')!r}, not closure")
    if str(decide.get("status") or "").lower() != "approved":
        problems.append(f"{files['decide_out']} status is {decide.get('status')!r}, not approved")
    if decide.get("decision") is not None and str(decide.get("decision")).lower() != "approve":
        problems.append(f"{files['decide_out']} decision is {decide.get('decision')!r}, not approve")
    if decide.get("decided_by_kind") is not None and str(decide.get("decided_by_kind")).lower() != "human":
        problems.append(f"{files['decide_out']} decided_by_kind is {decide.get('decided_by_kind')!r}, not human")
    if decide.get("approver_id") or decide.get("approver") or decide.get("approver_name"):
        approver_problem = decision_approver_problem(decide)
        if approver_problem:
            problems.append(f"{files['decide_out']}: {approver_problem}")
    require(not problems, f"T20 approval decision output: {'; '.join(problems)}")

    # approvals.list project-filter read-back: gate closure approved by the human conveyor-approver,
    # distinct from the requester, with the gate meta binding the closure asset and delegation.
    approvals_doc = load_json(f"{pack}/{files['approvals_readback']}")
    gate = None
    for item in walk_dicts(approvals_doc):
        if (
            str(item.get("gate") or "") == "closure"
            and str(item.get("id") or "") == approval_id
            and isinstance(item.get("status"), str)
        ):
            gate = copy.deepcopy(item)
            break
    require(gate is not None, f"{files['approvals_readback']} carries no closure gate {approval_id}")
    problems = []
    if gate.get("gate") != "closure":
        problems.append(f"closure gate gate is {gate.get('gate')!r}")
    if str(gate.get("status") or "").lower() != "approved":
        problems.append(f"closure gate status is {gate.get('status')!r}, not approved")
    if str(gate.get("project_id") or "") != T20_PROJECT_ID:
        problems.append(f"closure gate project_id is {gate.get('project_id')!r}, not T20")
    requester = str(
        gate.get("requested_by") or gate.get("requester") or gate.get("taken_by") or ""
    )
    if not nonempty(requester):
        problems.append("closure gate read-back names no requester")
    decisions = [d for d in gate.get("decisions") or [] if isinstance(d, dict)]
    approves = [d for d in decisions if str(d.get("decision") or "").lower() == "approve"]
    if not approves:
        problems.append("closure gate read-back carries no approve decision")
    else:
        good = [
            d
            for d in approves
            if decision_approver_problem(d) is None
            and str(d.get("decided_by_kind") or "").lower() == "human"
        ]
        if not good:
            problems.append(
                "closure gate read-back carries no human approve decision by conveyor-approver "
                f"({APPROVER_ID})"
            )
        if requester:
            for decision in approves:
                aid = decision_approver_id(decision)
                if aid and str(aid) == requester:
                    problems.append("the closure gate requester approved their own gate")
    meta = gate.get("meta") if isinstance(gate.get("meta"), dict) else {}
    if not meta.get("closure_asset_id"):
        meta["closure_asset_id"] = closure_asset_id
    if not meta.get("delegation_ref"):
        meta["delegation_ref"] = (
            close_input.get("delegation_ref") if isinstance(close_input, dict) else None
        )
    gate["meta"] = meta
    if not gate.get("requested_by"):
        gate["requested_by"] = requester
    require(not problems, f"T20 closure gate read-back: {'; '.join(problems)}")

    asset = _asset_from(load_json(f"{pack}/{files['closure_asset']}"))
    require(asset is not None, f"{pack}/{files['closure_asset']} carries no closure asset object")

    get_proj = project_from(load_json(f"{pack}/{files['projects_get']}"))
    problems = []
    if not isinstance(get_proj, dict):
        problems.append(f"{files['projects_get']} carries no project object")
    else:
        if str(get_proj.get("id") or "") != T20_PROJECT_ID:
            problems.append(f"{files['projects_get']} project id is {get_proj.get('id')!r}")
        if str(get_proj.get("status") or "").lower() != "active":
            problems.append(
                f"{files['projects_get']} project status is {get_proj.get('status')!r}, not active"
            )
    require(not problems, f"T20 projects.get read-back: {'; '.join(problems)}")

    readme = read_text(f"{pack}/{files['readme']}")
    require(nonempty(readme), f"{pack}/{files['readme']} is empty")

    manifest = tomllib.loads(read_text("acceptance/programme/T20.toml"))
    problems = t20_manifest_problems(manifest, live_status=str(get_proj.get("status") or ""))
    require(not problems, f"T20 acceptance manifest: {'; '.join(problems)}")

    problems = closure_gate_problems(
        ct,
        T20_PROJECT_ID,
        gate,
        decisions,
        asset,
        require_human=True,
        delegation_ref=DELEGATION_REF,
    )
    require(not problems, f"T20 closure gate act pack: {'; '.join(problems)}")

    if pack_installed():
        work = load_json("docs/design/data/work.json")
        require(isinstance(work, dict), "docs/design/data/work.json is not an object")
        approvals = [a for a in work.get("approvals") or [] if isinstance(a, dict)]
        work_decisions = [d for d in work.get("approval_decisions") or [] if isinstance(d, dict)]
        result = ct.closure_gate_result(T20_PROJECT_ID, approvals, work_decisions)
        require(
            result.ok,
            f"installed work.json: {result.problem or 'no approved closure gate for T20'}",
        )
        require(
            result.gate_id == approval_id,
            f"installed work.json latest closure gate is {result.gate_id!r}, act pack closed {approval_id!r}",
        )
        gate_row = next((a for a in approvals if str(a.get("id") or "") == approval_id), None)
        require(gate_row is not None, f"installed work.json has no closure gate {approval_id}")
        gate_decisions = [d for d in work_decisions if str(d.get("approval_id") or "") == approval_id]
        for decision in gate_row.get("decisions") or []:
            if isinstance(decision, dict) and decision not in gate_decisions:
                gate_decisions.append(decision)
        artefacts = load_json("docs/design/data/artefacts.json")
        require(isinstance(artefacts, dict), "docs/design/data/artefacts.json is not an object")
        assets = [a for a in artefacts.get("governed_assets") or [] if isinstance(a, dict)]
        meta = gate_row.get("meta") if isinstance(gate_row.get("meta"), dict) else {}
        installed_asset_id = str(meta.get("closure_asset_id") or closure_asset_id)
        require(
            installed_asset_id == closure_asset_id,
            f"installed work.json gate closure_asset_id {installed_asset_id!r} != act pack {closure_asset_id!r}",
        )
        installed_asset = next((a for a in assets if str(a.get("id") or "") == closure_asset_id), None)
        require(installed_asset is not None, f"installed artefacts.json has no closure asset {closure_asset_id}")
        problems = closure_gate_problems(
            ct,
            T20_PROJECT_ID,
            gate_row,
            gate_decisions,
            installed_asset,
            require_human=True,
            delegation_ref=DELEGATION_REF,
        )
        require(not problems, f"T20 installed work.json closure gate: {'; '.join(problems)}")
        programme = load_json("docs/design/data/programme.json")
        require(isinstance(programme, dict), "docs/design/data/programme.json is not an object")
        project_row = next(
            (
                row
                for row in programme.get("projects") or []
                if isinstance(row, dict)
                and (str(row.get("id") or "") == T20_PROJECT_ID or row.get("key") == "T20")
            ),
            None,
        )
        require(project_row is not None, "installed programme.json has no T20 project row")
        require(
            str(project_row.get("status") or "").lower() == "active",
            f"installed programme.json T20 status is {project_row.get('status')!r}, not active",
        )
        problems = t20_manifest_problems(manifest, live_status=str(project_row.get("status") or ""))
        require(not problems, f"T20 acceptance manifest: {'; '.join(problems)}")
        asset_source = "work.json + artefacts.json + programme.json"
    else:
        asset_source = "committed act pack read-backs"

    # Negative fixtures on the same predicates: pending gate, self-approval, rule/non-human
    # decision, draft asset, closed manifest pin, and a changed project/manifest pin.
    pending = copy.deepcopy(gate)
    pending["status"] = "pending"
    require(
        closure_gate_problems(ct, T20_PROJECT_ID, pending, decisions, asset, require_human=True, delegation_ref=DELEGATION_REF),
        "negative fixture: a pending closure gate was not refused",
    )
    self_approved = copy.deepcopy(decisions)
    for decision in self_approved:
        if requester:
            decision["approver_id"] = requester
            decision["approver"] = requester
    require(
        closure_gate_problems(ct, T20_PROJECT_ID, gate, self_approved, asset, require_human=True, delegation_ref=DELEGATION_REF),
        "negative fixture: a same requester/approver closure gate was not refused",
    )
    rule_decision = copy.deepcopy(decisions)
    for decision in rule_decision:
        decision["decided_by_kind"] = "rule"
    require(
        closure_gate_problems(ct, T20_PROJECT_ID, gate, rule_decision, asset, require_human=True, delegation_ref=DELEGATION_REF),
        "negative fixture: a non-human closure decision was not refused",
    )
    draft_asset = copy.deepcopy(asset)
    draft_asset["status"] = "draft"
    require(
        closure_gate_problems(ct, T20_PROJECT_ID, gate, decisions, draft_asset, require_human=True, delegation_ref=DELEGATION_REF),
        "negative fixture: an unapproved closure asset was not refused",
    )
    closed_manifest = copy.deepcopy(manifest)
    for check in closed_manifest.get("check") or []:
        if isinstance(check, dict) and check.get("check") == "project":
            check["status"] = "closed"
    require(
        t20_manifest_problems(closed_manifest, live_status="active"),
        "negative fixture: a closed T20 manifest pin was not refused",
    )
    require(
        t20_manifest_problems(manifest, live_status="closed"),
        "negative fixture: a closed T20 project row against the active manifest pin was not refused",
    )
    closure_manifest = copy.deepcopy(manifest)
    closure_manifest.setdefault("check", []).append(
        {"id": "T20-closure-gate", "check": "closure_gate"}
    )
    require(
        t20_manifest_problems(closure_manifest, live_status="active"),
        "negative fixture: an active T20 manifest gating on closure was not refused",
    )

    return (
        f"T20 closure gate {approval_id} approved by human {APPROVER_NAME} under delegation {DELEGATION_REF}, "
        f"closure asset {closure_asset_id} approved, project row active, T20.toml pins active (no closure checks); "
        f"latest review {review_id} has no open items ({asset_source}); "
        "negatives refused: pending gate, self-approval, rule/non-human, draft asset, closed pin, closed row"
    )


# ── wave-2 behavioural acceptance truth (W2BEH.1–4, post-reset) ────────────────────────


BEH_PROJECTS = ("T1", "T2", "T10")
# The projects whose manifests declare behavioural scenarios and carry a keyed scenario-runs
# receipt at the post-reset snapshot (T2 carries the five decision-ladder scenarios; T13/T16/T20
# carry their own declared scenario plans).
BEH_SCENARIO_PROJECTS = ("T2", "T13", "T16")
# T1/T2 rest on record reads/self-tests/static gates (no qualifying behavioural evidence); T10
# carries the T10-live-governance harness but its post-reset receipt is red, so its reason
# names the red acceptance receipt.
BEH_REASON_NEEDLES = {
    "T1": "the acceptance receipt is red",
    "T2": "the acceptance receipt is red",
    "T10": "the acceptance receipt is red",
}
BEH_POST_RESET_BUNDLE = "d93d77a9e1c328090da903cdc2de3097879631e2"
BEH_POST_RESET_MANIFEST_SHA256 = (
    "60df5797027877b48307f06df172b7fc11d82cbce2831bb36e0583829e478a14"
)
BEH_POST_RESET_GENERATED_AT = "2026-12-30T07:19:56.067332+00:00"
BEH_POST_RESET_OUTPUTS = 2716


def _beh_snapshot_sha() -> str:
    manifest_path = ROOT / "docs/design/data/manifest.json"
    if manifest_path.is_file():
        manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
        if manifest.get("git_sha"):
            return str(manifest["git_sha"])
    pin_path = ROOT / PIN
    if pin_path.is_file():
        try:
            pin = json.loads(pin_path.read_text(encoding="utf-8"))
        except json.JSONDecodeError:
            pin = None
        bundle, _ = pinned_bundle_manifest(pin)
        if isinstance(bundle, dict) and bundle.get("git_sha"):
            return str(bundle["git_sha"])
    study = load_json(f"{STUDY_DIR}/figures.json")
    if isinstance(study, dict):
        for holder in (
            study.get("manifest"),
            (study.get("figures") or {}).get("manifest")
            if isinstance(study.get("figures"), dict)
            else None,
        ):
            if isinstance(holder, dict) and holder.get("git_sha"):
                return str(holder["git_sha"])
    raise CheckFailure(
        "no snapshot git_sha is available from the installed manifest, the pinned bundle manifest or study figures"
    )


def check_beh1() -> str:
    snapshot_sha = _beh_snapshot_sha()
    if snapshot_sha != POST_RESET_SNAPSHOT_SHA:
        raise CheckFailure(
            f"installed snapshot git_sha {snapshot_sha!r} is not the post-reset snapshot"
        )
    detail = []
    for key in BEH_PROJECTS:
        receipt = load_json(f"docs/evidence/rework/{key}.json")
        problems = receipt_post_reset_problems(receipt, key)
        if problems:
            raise CheckFailure(f"{key} receipt: {'; '.join(problems)}")
        receipt_checks = receipt.get("checks") if isinstance(receipt, dict) else []
        detail.append(f"{key}: {len(receipt_checks)} checks red on the post-reset gaps")
    for key in BEH_SCENARIO_PROJECTS:
        manifest = tomllib.loads(read_text(f"acceptance/programme/{key}.toml"))
        project = manifest.get("project") if isinstance(manifest.get("project"), dict) else {}
        checks = manifest.get("check") if isinstance(manifest.get("check"), list) else []
        scenarios = manifest.get("scenario") if isinstance(manifest.get("scenario"), list) else []
        declared = []
        for row in scenarios:
            if not isinstance(row, dict):
                continue
            ident = str(row.get("verify") or row.get("id") or "").strip()
            if ident:
                declared.append(ident)
        if not declared:
            raise CheckFailure(f"{key}.toml declares no behavioural scenario")
        if len(set(declared)) != len(declared):
            raise CheckFailure(f"{key}.toml repeats a declared @verify id")
        if key == "T2":
            if str(project.get("evidence_class") or "") != "behavioural":
                raise CheckFailure("T2.toml does not declare evidence_class = behavioural")
            gate_checks = [str(x) for x in (project.get("gate_checks") or [])]
            scope_ids = [
                c
                for c in checks
                if isinstance(c, dict) and str(c.get("check") or "") == "scope_coverage"
            ]
            if not scope_ids or not any(str(c.get("id") or "") in gate_checks for c in scope_ids):
                raise CheckFailure("T2.toml scope_coverage check is not declared in gate_checks")
        scopes = manifest.get("scope") if isinstance(manifest.get("scope"), list) else []
        mapped = set()
        for row in scopes:
            if isinstance(row, dict):
                mapped.update(str(x) for x in (row.get("scenarios") or []))
        missing_scope = sorted(set(declared) - mapped)
        if missing_scope:
            raise CheckFailure(f"{key}.toml scope rows miss scenario(s): {missing_scope}")
        runs_doc = load_json(f"docs/evidence/rework/{key}/scenario-runs.json")
        if not isinstance(runs_doc, dict):
            raise CheckFailure(f"{key} scenario-runs.json is missing")
        if runs_doc.get("schema") != "scenario-runs/v1" or str(runs_doc.get("project") or "") != key:
            raise CheckFailure(f"{key} scenario-runs.json schema/project is wrong")
        run_snapshot = (
            (runs_doc.get("snapshot") or {}).get("git_sha")
            if isinstance(runs_doc.get("snapshot"), dict)
            else ""
        )
        if str(run_snapshot or "") != snapshot_sha:
            raise CheckFailure(f"{key} scenario-runs snapshot {run_snapshot!r} != {snapshot_sha}")
        source_sha = str(runs_doc.get("source_sha") or "")
        if not re.fullmatch(r"[0-9a-f]{40}", source_sha):
            raise CheckFailure(f"{key} scenario-runs carries no 40-hex source_sha")
        scenario_files = runs_doc.get("scenario_files")
        if not isinstance(scenario_files, dict) or not scenario_files:
            raise CheckFailure(f"{key} scenario-runs carries no scenario_files digests")
        manifest_rel = f"acceptance/programme/{key}.toml"
        if manifest_rel not in scenario_files:
            raise CheckFailure(f"{key} scenario-runs scenario_files omits {manifest_rel}")
        for relative, expected in scenario_files.items():
            path = ROOT / str(relative)
            if not path.is_file():
                raise CheckFailure(f"{key} scenario file {relative} is missing at HEAD")
            actual = "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()
            if actual != expected:
                raise CheckFailure(
                    f"{key} scenario file {relative} changed since the receipt was recorded"
                )
        passed_keys = set()
        runs = runs_doc.get("runs")
        if not isinstance(runs, list) or not runs:
            raise CheckFailure(f"{key} scenario-runs records no runs")
        for run in runs:
            if not isinstance(run, dict):
                raise CheckFailure(f"{key} scenario-runs carries a non-object run")
            status = str(run.get("status") or "").lower()
            if status != "passed" or run.get("exit") not in (0, None):
                raise CheckFailure(
                    f"{key} scenario run {run.get('id')!r} did not pass "
                    f"(status {status!r}, exit {run.get('exit')!r})"
                )
            keys = [str(x) for x in (run.get("scenario_keys") or [])]
            if not keys:
                raise CheckFailure(f"{key} scenario run {run.get('id')!r} carries no scenario_keys")
            passed_keys.update(keys)
        missing_runs = sorted(set(declared) - passed_keys)
        if missing_runs:
            raise CheckFailure(f"{key} scenario-runs has no passing run for {missing_runs}")
        detail.append(f"{key}: {len(declared)} scenarios bound at HEAD")
    return (
        f"W2BEH.1 {', '.join(detail)} at snapshot {snapshot_sha}; scenario files bind HEAD"
    )


def check_beh2() -> str:
    snapshot_sha = _beh_snapshot_sha()
    claims = load_json("docs/evidence/claims.json")
    if not isinstance(claims, dict):
        raise CheckFailure("docs/evidence/claims.json is not an object")
    rows = {str(r.get("id") or ""): r for r in (claims.get("rows") or []) if isinstance(r, dict)}
    summary = []
    for key in BEH_PROJECTS:
        row = rows.get(f"project:{key}")
        if not isinstance(row, dict):
            raise CheckFailure(f"claims.json has no project:{key} row")
        if row.get("verdict") != "UNPROVEN":
            raise CheckFailure(f"project:{key} is {row.get('verdict')!r}, not UNPROVEN")
        reason = str(row.get("reason") or "")
        needle = BEH_REASON_NEEDLES[key]
        if needle not in reason:
            raise CheckFailure(
                f"project:{key} reason does not name {needle!r}: {reason!r}"
            )
        receipt_path = ROOT / f"docs/evidence/rework/{key}.json"
        evidence = row.get("evidence") if isinstance(row.get("evidence"), dict) else {}
        if evidence.get("file") != f"docs/evidence/rework/{key}.json":
            raise CheckFailure(f"project:{key} evidence.file is {evidence.get('file')!r}")
        actual_sha = hashlib.sha256(receipt_path.read_bytes()).hexdigest()
        if str(evidence.get("sha256") or "").lower() != actual_sha:
            raise CheckFailure(f"project:{key} evidence.sha256 does not match the receipt")
        detail = evidence.get("detail") if isinstance(evidence.get("detail"), dict) else {}
        if str(detail.get("snapshot_sha") or "") != snapshot_sha:
            raise CheckFailure(
                f"project:{key} evidence snapshot_sha {detail.get('snapshot_sha')!r} != {snapshot_sha}"
            )
        summary.append(f"{key}=UNPROVEN({BEH_REASON_NEEDLES[key]})")
    proven = sorted(
        str(r.get("id"))
        for r in rows.values()
        if str(r.get("id") or "").startswith("project:") and r.get("verdict") == "PROVEN"
    )
    if proven:
        raise CheckFailure(f"claims records PROVEN projects after the post-reset re-baseline: {proven}")
    t20 = rows.get("project:T20")
    if not isinstance(t20, dict):
        raise CheckFailure("claims.json has no project:T20 row")
    reason20 = str(t20.get("reason") or "")
    if t20.get("verdict") != "UNPROVEN" or "no succeeded scenario run" not in reason20:
        raise CheckFailure(
            f"project:T20 is {t20.get('verdict')!r} on {reason20!r}, not UNPROVEN on the missing work-package scenario run"
        )
    installed = pack_installed()
    cmd = [sys.executable, "-I", "scripts/verify-claims.py", "--check"]
    if not installed:
        cmd.append("--allow-absent-snapshot")
    result = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
    if result.returncode != 0:
        raise CheckFailure(
            f"verify-claims --check exit {result.returncode}: {(result.stdout + result.stderr)[-300:]}"
        )
    return (
        f"W2BEH.2 {', '.join(summary)}; 0 PROVEN projects; T20=UNPROVEN(missing scenario run); "
        "verify-claims --check exit 0"
    )


def check_beh3() -> str:
    installed = pack_installed()
    ct = load_claim_truth()
    pin = load_json(PIN)
    if not isinstance(pin, dict):
        raise CheckFailure("snapshot pin is missing")
    if pin.get("schema") != "design-pack-snapshot-pin/v1":
        raise CheckFailure(f"snapshot pin schema is {pin.get('schema')!r}")
    if pin.get("bundle_commit") != BEH_POST_RESET_BUNDLE or pin.get("outputs") != BEH_POST_RESET_OUTPUTS:
        raise CheckFailure(
            f"snapshot pin is {pin.get('bundle_commit')!r}/{pin.get('outputs')!r}, not the post-reset bundle"
        )
    if pin.get("generated_at") != BEH_POST_RESET_GENERATED_AT:
        raise CheckFailure(f"snapshot pin generated_at is {pin.get('generated_at')!r}")
    if pin.get("issue") != "#4400":
        raise CheckFailure(f"snapshot pin issue is {pin.get('issue')!r}")
    if (
        str(pin.get("bundle_manifest_sha256") or "").lower()
        != BEH_POST_RESET_MANIFEST_SHA256
    ):
        raise CheckFailure("snapshot pin bundle_manifest_sha256 is not the post-reset manifest")
    claims = load_json("docs/evidence/claims.json")
    rows = [r for r in (claims.get("rows") or []) if isinstance(r, dict)]
    outputs = [r for r in rows if r.get("kind") == "output"]
    count = len(outputs)
    if count != BEH_POST_RESET_OUTPUTS:
        raise CheckFailure(f"claims carries {count} output rows, not {BEH_POST_RESET_OUTPUTS}")
    manifest = None
    if installed:
        manifest = json.loads((ROOT / "docs/design/data/manifest.json").read_text(encoding="utf-8"))
        if str(manifest.get("git_sha") or "") != POST_RESET_SNAPSHOT_SHA:
            raise CheckFailure(f"installed manifest git_sha is {manifest.get('git_sha')!r}")
        if str(manifest.get("generated_at") or "") != pin.get("generated_at"):
            raise CheckFailure("installed manifest generated_at != snapshot pin")
        index = ct.load_outputs_index(ROOT)
        if len(index) != count:
            raise CheckFailure(f"outputs.js carries {len(index)} outputs, claims carries {count}")
    study = load_json(f"{STUDY_DIR}/figures.json")
    figures = (
        study.get("figures")
        if isinstance(study, dict) and isinstance(study.get("figures"), dict)
        else {}
    )
    docs_count = (
        (figures.get("artefacts") or {}).get("documents")
        if isinstance(figures.get("artefacts"), dict)
        else None
    )
    if docs_count != count:
        raise CheckFailure(f"study figures documents {docs_count!r} != {count}")
    study_manifest = study.get("manifest") if isinstance(study, dict) else None
    if not isinstance(study_manifest, dict) or str(study_manifest.get("git_sha") or "") != _beh_snapshot_sha():
        raise CheckFailure("study figures manifest git_sha != the snapshot")
    page = read_text(STUDY_PAGE)
    section = re.search(r"(?ms)^##\s+5\..*?(?=^##\s+|\Z)", page)
    if section is None or "study-snapshot-2026-12-31" not in section.group(0) or "2,716" not in section.group(0):
        raise CheckFailure("study page §5 does not cite study-snapshot-2026-12-31 / 2,716")
    progress = read_text(PROGRESS)
    if "2,716" not in progress:
        raise CheckFailure("PROGRAMME-PROGRESS does not state 2,716 outputs")
    register = load_json("docs/evidence/choice-analysis/shortcut-register.json")
    if not isinstance(register, dict) or ((register.get("metrics") or {}).get("documents")) != count:
        raise CheckFailure("shortcut register documents count != claims outputs")
    claims27 = read_text(CLAIMS27)
    literal = re.search(r"len\(\s*outs\s*\)\s*!=\s*(\d+)", claims27)
    if not literal or int(literal.group(1)) != count:
        raise CheckFailure("claims27.sh literal output count != 2716")
    problems = pinned_snapshot_problems(pin, count, manifest if installed else None)
    if problems:
        raise CheckFailure("; ".join(problems))
    result = subprocess.run(
        [sys.executable, "-I", "scripts/closure-open-items.py", "--check"],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        raise CheckFailure(
            f"closure-open-items --check exit {result.returncode}: {(result.stdout + result.stderr)[-300:]}"
        )
    return (
        "W2BEH.3 pin d93d77a9e1/2,716 outputs/8d5494d8dd, study figures, page §5, "
        "PROGRAMME-PROGRESS, shortcut register, claims27 and the pinned bundle manifest agree; "
        "closure-open-items --check exit 0"
    )


def check_beh4() -> str:
    for label, cmd in (
        ("VPB.1-5", ["bash", "scripts/ci/tests/verify_project_behavioural_checks.sh"]),
        ("verify-project self-test", [sys.executable, "-I", "scripts/verify-project.py", "--self-test"]),
    ):
        result = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
        if result.returncode != 0:
            raise CheckFailure(
                f"{label} exit {result.returncode}: {(result.stdout + result.stderr)[-400:]}"
            )
    return (
        "W2BEH.4 verify-project evidence root skips docs/design; missing source_sha/scenario_files "
        "and changed scenario files are refused (VPB.1-5, self-test exit 0)"
    )


# ── derived records (T1.2 / T2.2 / T20.2) ──────────────────────────────────────────────


def check_derived_records(key: str) -> str:
    ct = load_claim_truth()
    installed = pack_installed()
    receipt_rel = f"docs/evidence/rework/{key}.json"
    receipt = load_json(receipt_rel)
    problems = receipt_post_reset_problems(receipt, key)
    require(not problems, f"{key} receipt: {'; '.join(problems)}")
    receipt_sha = sha256_file(receipt_rel)

    claims = load_json("docs/evidence/claims.json")
    require(isinstance(claims, dict), "docs/evidence/claims.json is not an object")
    rows = [r for r in claims.get("rows") or [] if isinstance(r, dict)]
    by_id = {str(r.get("id") or ""): r for r in rows}
    row = by_id.get(f"project:{key}")
    problems = project_claim_row_problems(row, key, receipt_sha)
    require(not problems, f"claims project:{key}: {'; '.join(problems)}")

    problems = derived_record_problems(ct, key, rows, installed)
    require(not problems, f"{key} derived records: {'; '.join(problems)}")

    # Negative fixture: the same claim predicate refuses a falsely PROVEN claim.
    mutated = copy.deepcopy(row)
    mutated["verdict"] = "PROVEN"
    require(
        project_claim_row_problems(mutated, key, receipt_sha),
        "negative fixture: a falsely PROVEN project claim was not refused",
    )
    # Negative fixture: a receipt whose failing set is not the post-reset record (an extra
    # non-passing check, or the wrong verdict) is refused by the same predicate.
    bad_receipt = copy.deepcopy(receipt)
    bad_receipt["verdict"] = "red" if key in POST_RESET_RECEIPT_GREEN else "green"
    require(
        receipt_post_reset_problems(bad_receipt, key),
        "negative fixture: a receipt with the wrong post-reset verdict was not refused",
    )
    bad_checks = copy.deepcopy(receipt)
    if isinstance(bad_checks.get("checks"), list) and bad_checks["checks"]:
        # Flip a PASSING check to fail (an unexpected failing check) when one exists; every
        # post-reset receipt has passing checks, so the mutation always changes the failing set.
        flipped = False
        for check in bad_checks["checks"]:
            if isinstance(check, dict) and str(check.get("result") or "").lower() == "pass":
                check["result"] = "fail"
                flipped = True
                break
        if not flipped:
            first = bad_checks["checks"][0]
            if isinstance(first, dict):
                first["result"] = "pass"
            else:
                bad_checks["checks"][0] = {"id": "fixture", "result": "pass"}
    require(
        receipt_post_reset_problems(bad_checks, key),
        "negative fixture: a receipt check set that is not the post-reset record was not refused",
    )

    checks = receipt.get("checks") if isinstance(receipt, dict) else []
    source = "installed snapshot" if installed else "committed records"
    state = "green (approved scope baseline)" if key in POST_RESET_RECEIPT_GREEN else "honestly red"
    return (
        f"{key} receipt {state} at the post-reset snapshot ({len(checks) if isinstance(checks, list) else 0} checks), "
        f"project:{key} honestly UNPROVEN on the U3.3 behavioural proof rule with receipt sha match, "
        f"study snapshot 2026-12-27 / page §5 / "
        f"PROGRAMME-PROGRESS / shortcut register / snapshot pin's bundle manifest / claims27 agree ({source}); "
        "negatives refused: falsely PROVEN claim, wrong receipt verdict, altered failing check set"
    )


# ── self-test ──────────────────────────────────────────────────────────────────────────


def self_test() -> str:
    ct = load_claim_truth()
    good_md = (
        "# Closure review — X (2026-12-25)\n\n"
        "Supersedes review 01a2757e-0914-717b-8bab-1b988e862f6a.\n\n"
        "## Open items\n\nNone.\n\n"
        "## Decision\n\nClose X.\n"
    )
    old_id = OLD_REVIEW["T1"]
    good_readback = {
        "id": "01a2dead-beef-7000-8000-000000000001",
        "project_id": T1_PROJECT_ID,
        "category": "closure-review",
        "unit": "T1",
        "status": "active",
        "publishable": True,
        "published_at": "2026-12-25T00:00:00Z",
        "title": "Closure review — T1 (2026-12-25)",
        "body": good_md,
    }
    require(review_md_problems(ct, good_md, old_id) == [], "self-test: valid review body refused")
    require(
        readback_problems(ct, good_readback, good_md, "T1", T1_PROJECT_ID, old_id) == [],
        "self-test: valid read-back refused",
    )
    negative_review_fixtures(ct, good_md, old_id, good_readback, "T1", T1_PROJECT_ID)

    latest_id = good_readback["id"]
    gate_id = "01a2dead-beef-7000-8000-000000000002"
    decision = {
        "approval_id": gate_id,
        "decision": "approve",
        "decided_by_kind": "rule",
        "approver_id": APPROVER_ID,
        "approver": APPROVER_NAME,
        "via": {"delegation_ref": DELEGATION_REF},
    }
    gate_item = {
        "id": gate_id,
        "gate": "documents.publish",
        "status": "approved",
        "target": f"document/{latest_id}",
        "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
        "decisions": [decision],
    }
    request_out = {
        "id": gate_id,
        "gate": "documents.publish",
        "status": "pending",
        "target": f"document/{latest_id}",
    }
    decide_out = {
        "id": gate_id,
        "gate": "documents.publish",
        "status": "approved",
        "target": f"document/{latest_id}",
    }
    request_input = {
        "gate": "documents.publish",
        "target": f"document/{latest_id}",
        "proposed_input": {"id": latest_id, "publish": True},
    }
    decide_input = {"approval_id": gate_id, "decision": "approve", "delegation_ref": DELEGATION_REF}
    publish_input = {"id": latest_id, "publish": True}
    publish_out = dict(good_readback)
    good_publish = publish_gate_problems(
        latest_id, T1_PROJECT_ID, request_out, decide_out, {"items": [gate_item]},
        decide_input, request_input, publish_input, publish_out,
    )
    require(good_publish == [], f"self-test: valid publish gate refused: {good_publish}")
    # A read-back decision by rule only is accepted for documents.publish; a wrong delegation,
    # a missing decision and a non-approved gate must refuse.
    bad = copy.deepcopy(gate_item)
    bad["decisions"][0]["via"]["delegation_ref"] = "0" * 36
    require(
        publish_gate_problems(latest_id, T1_PROJECT_ID, request_out, decide_out, {"items": [bad]}, decide_input, request_input, publish_input, publish_out),
        "self-test: wrong publish-gate delegation was not refused",
    )
    bad = copy.deepcopy(gate_item)
    bad["status"] = "pending"
    require(
        publish_gate_problems(latest_id, T1_PROJECT_ID, request_out, decide_out, {"items": [bad]}, decide_input, request_input, publish_input, publish_out),
        "self-test: pending publish gate was not refused",
    )
    bad = copy.deepcopy(gate_item)
    bad["decisions"] = []
    require(
        publish_gate_problems(latest_id, T1_PROJECT_ID, request_out, decide_out, {"items": [bad]}, decide_input, request_input, publish_input, publish_out),
        "self-test: publish gate with no decision was not refused",
    )

    # T20 closure gate predicates.
    requester = "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e"
    asset_id = "01a2dead-beef-7000-8000-000000000003"
    t20_gate = {
        "id": "01a2dead-beef-7000-8000-000000000004",
        "gate": "closure",
        "status": "approved",
        "project_id": T20_PROJECT_ID,
        "requested_by": requester,
        "meta": {"closure_asset_id": asset_id, "delegation_ref": DELEGATION_REF},
    }
    t20_decision = {
        "approval_id": t20_gate["id"],
        "decision": "approve",
        "decided_by_kind": "human",
        "approver_id": APPROVER_ID,
        "approver": APPROVER_NAME,
    }
    t20_asset = {
        "id": asset_id,
        "kind": "closure",
        "status": "approved",
        "project_id": T20_PROJECT_ID,
        "owner_user_id": requester,
    }
    require(
        closure_gate_problems(
            ct, T20_PROJECT_ID, t20_gate, [t20_decision], t20_asset,
            require_human=True, delegation_ref=DELEGATION_REF,
        ) == [],
        "self-test: valid T20 closure gate refused",
    )
    pending_gate = copy.deepcopy(t20_gate)
    pending_gate["status"] = "pending"
    require(
        closure_gate_problems(ct, T20_PROJECT_ID, pending_gate, [t20_decision], t20_asset, require_human=True, delegation_ref=DELEGATION_REF),
        "self-test: pending closure gate was not refused",
    )
    self_dec = copy.deepcopy(t20_decision)
    self_dec["approver_id"] = requester
    self_dec["approver"] = requester
    require(
        closure_gate_problems(ct, T20_PROJECT_ID, t20_gate, [self_dec], t20_asset, require_human=True, delegation_ref=DELEGATION_REF),
        "self-test: same requester/approver closure gate was not refused",
    )
    rule_dec = copy.deepcopy(t20_decision)
    rule_dec["decided_by_kind"] = "rule"
    require(
        closure_gate_problems(ct, T20_PROJECT_ID, t20_gate, [rule_dec], t20_asset, require_human=True, delegation_ref=DELEGATION_REF),
        "self-test: non-human closure decision was not refused",
    )
    draft_asset = copy.deepcopy(t20_asset)
    draft_asset["status"] = "draft"
    require(
        closure_gate_problems(ct, T20_PROJECT_ID, t20_gate, [t20_decision], draft_asset, require_human=True, delegation_ref=DELEGATION_REF),
        "self-test: draft closure asset was not refused",
    )
    wrong_delegation = copy.deepcopy(t20_gate)
    wrong_delegation["meta"]["delegation_ref"] = "0" * 36
    require(
        closure_gate_problems(ct, T20_PROJECT_ID, wrong_delegation, [t20_decision], t20_asset, require_human=True, delegation_ref=DELEGATION_REF),
        "self-test: wrong closure delegation was not refused",
    )
    good_manifest = {
        "project": {"key": "T20", "gate_checks": ["T20-project"]},
        "check": [
            {"id": "T20-project", "check": "project", "status": "active"},
        ],
    }
    require(
        t20_manifest_problems(good_manifest, live_status="active") == [],
        "self-test: valid active T20 manifest refused",
    )
    bad_manifest = copy.deepcopy(good_manifest)
    bad_manifest["check"][0]["status"] = "closed"
    require(
        t20_manifest_problems(bad_manifest, live_status="active"),
        "self-test: closed T20 manifest pin was not refused",
    )
    require(
        t20_manifest_problems(good_manifest, live_status="closed"),
        "self-test: closed T20 project row against the active pin was not refused",
    )
    bad_manifest = copy.deepcopy(good_manifest)
    bad_manifest["check"].append({"id": "T20-closure-gate", "check": "closure_gate"})
    require(
        t20_manifest_problems(bad_manifest, live_status="active"),
        "self-test: active T20 manifest gating on closure was not refused",
    )

    # Derived record predicates.
    row = {
        "id": "project:T1",
        "verdict": "UNPROVEN",
        "reason": "the acceptance receipt is red: fixture",
        "evidence": {"file": "docs/evidence/rework/T1.json", "sha256": "abc"},
    }
    require(project_claim_row_problems(row, "T1", "abc") == [], "self-test: valid UNPROVEN row refused")
    mutated = copy.deepcopy(row)
    mutated["verdict"] = "PROVEN"
    require(project_claim_row_problems(mutated, "T1", "abc"), "self-test: falsely PROVEN row was not refused")
    require(
        project_claim_row_problems(row, "T1", "def"),
        "self-test: receipt sha mismatch was not refused",
    )
    receipt = {
        "verdict": "red",
        "snapshot": {"git_sha": POST_RESET_SNAPSHOT_SHA},
        "checks": [
            {"id": "T1-wsjf", "result": "fail", "kind": "snapshot"},
            {"id": "T1-demo-credits", "result": "fail", "kind": "snapshot"},
            {"id": "T1-artefact-standard", "result": "fail", "kind": "snapshot"},
            {"id": "T1-rework", "result": "fail", "kind": "snapshot"},
            {"id": "T1-scope-coverage", "result": "fail", "kind": "snapshot"},
            {"id": "gate", "result": "fail", "kind": "manifest"},
        ],
        "failures": [
            "T1-artefact-standard (P1): 1 mandatory artefact package(s) open: project_in_unauthorised_tranche:T1"
        ],
    }
    require(receipt_post_reset_problems(receipt, "T1") == [], "self-test: valid post-reset receipt refused")
    bad_receipt = copy.deepcopy(receipt)
    bad_receipt["checks"][0]["result"] = "pass"
    require(receipt_post_reset_problems(bad_receipt, "T1"), "self-test: altered failing check set was not refused")
    bad_receipt = copy.deepcopy(receipt)
    bad_receipt["verdict"] = "green"
    require(receipt_post_reset_problems(bad_receipt, "T1"), "self-test: green receipt was not refused")
    study = {
        "manifest": {"generated_at": "2026-12-25T10:10:40Z", "git_sha": "e1da", "tenant": "nonagentic", "migration": {"version": 289}},
        "figures": {"artefacts": {"documents": 2226, "documents_published": 2226}},
    }
    require(study_figure_problems(study, 2226) == [], "self-test: valid study figures refused")
    bad_study = copy.deepcopy(study)
    bad_study["figures"]["artefacts"]["documents"] = 2225
    require(study_figure_problems(bad_study, 2226), "self-test: mismatched study count was not refused")

    # Snapshot pin identity: the current snapshot is the pin's immutable bundle manifest, and
    # the installed manifest must match when present. Each deliberate wrong-pin fixture refuses.
    pin = json.loads((ROOT / PIN).read_text(encoding="utf-8"))
    bundle, _ = pinned_bundle_manifest(pin)
    require(isinstance(bundle, dict), "self-test: the pinned bundle manifest is unreadable")
    good_count = int(pin["outputs"])
    require(
        pinned_snapshot_problems(pin, good_count, None) == [],
        "self-test: the valid snapshot pin was refused",
    )
    bad_pin = copy.deepcopy(pin)
    bad_pin["bundle_manifest_sha256"] = "0" * 64
    require(
        pinned_snapshot_problems(bad_pin, good_count, None),
        "self-test: a wrong pin bundle_manifest_sha256 was not refused",
    )
    bad_pin = copy.deepcopy(pin)
    bad_pin["outputs"] = good_count - 1
    require(
        pinned_snapshot_problems(bad_pin, good_count, None),
        "self-test: a wrong pin outputs count was not refused",
    )
    bad_pin = copy.deepcopy(pin)
    bad_pin["generated_at"] = "1999-01-01T00:00:00+00:00"
    require(
        pinned_snapshot_problems(bad_pin, good_count, None),
        "self-test: a wrong pin generated_at was not refused",
    )
    require(
        pinned_snapshot_problems(pin, good_count - 1, None),
        "self-test: a wrong observed output count was not refused",
    )
    good_installed = {"git_sha": bundle.get("git_sha"), "generated_at": pin["generated_at"]}
    require(
        pinned_snapshot_problems(pin, good_count, good_installed) == [],
        "self-test: the valid installed manifest was refused",
    )
    bad_installed = copy.deepcopy(good_installed)
    bad_installed["git_sha"] = "1" * 40
    require(
        pinned_snapshot_problems(pin, good_count, bad_installed),
        "self-test: a wrong installed manifest git_sha was not refused",
    )
    bad_installed = copy.deepcopy(good_installed)
    bad_installed["generated_at"] = "1999-01-01T00:00:00+00:00"
    require(
        pinned_snapshot_problems(pin, good_count, bad_installed),
        "self-test: a wrong installed manifest generated_at was not refused",
    )

    return (
        "negative and positive fixtures pass: open item, draft read-back, publish-gate delegation/"
        "pending/no-decision, pending/self-approved/non-human/draft-asset closure gate, closed/"
        "changed manifest pin, falsely PROVEN claim, stale receipt sha, failed receipt check, study count, "
        "wrong pin sha/outputs/generated_at/count and installed manifest mismatch"
    )


CHECKS = {
    "W2CLOSE.T1.1": lambda: check_review_reconcile("T1"),
    "W2CLOSE.T1.2": lambda: check_derived_records("T1"),
    "W2CLOSE.T2.1": lambda: check_review_reconcile("T2"),
    "W2CLOSE.T2.2": lambda: check_derived_records("T2"),
    "W2CLOSE.T20.1": check_t20_closure_gate,
    "W2CLOSE.T20.2": lambda: check_derived_records("T20"),
    "W2BEH.1": check_beh1,
    "W2BEH.2": check_beh2,
    "W2BEH.3": check_beh3,
    "W2BEH.4": check_beh4,
    "--self-test": self_test,
}


def main() -> int:
    try:
        summary = CHECKS[SID]()
    except CheckFailure as error:
        print(f"FAIL: {SID}: {error}", file=sys.stderr)
        return 1
    except (OSError, ValueError, KeyError, TypeError, json.JSONDecodeError, tomllib.TOMLDecodeError) as error:
        print(f"FAIL: {SID}: {type(error).__name__}: {error}", file=sys.stderr)
        return 1
    print(summary)
    return 0


raise SystemExit(main())
PY
  then
    ok "$id $desc"
  else
    bad "$id $desc"
  fi
}

# @verify=W2CLOSE.T1.1 — the superseding T1 closure review is latest, active/publishable, Open items None., act pack present, successor pointer, claim truth clean
run W2CLOSE.T1.1 "superseding T1 closure review latest with Open items None., act pack complete, successor pointer, claim truth clean"
# @verify=W2CLOSE.T1.2 — T1 receipt honestly red at the post-reset snapshot, project:T1 honestly UNPROVEN on the U3.3 behavioural proof rule, 2026-12-27 derived records agree, falsely PROVEN claim refused
run W2CLOSE.T1.2 "T1 receipt honestly red at the post-reset snapshot, project:T1 honestly UNPROVEN (U3.3), 2026-12-27 study/progress/claims27/pins agree"
# @verify=W2CLOSE.T2.1 — the superseding T2 closure review is latest, active/publishable, Open items None., act pack present, successor pointer, claim truth clean
run W2CLOSE.T2.1 "superseding T2 closure review latest with Open items None., act pack complete, successor pointer, claim truth clean"
# @verify=W2CLOSE.T2.2 — T2 receipt honestly red at the post-reset snapshot, project:T2 honestly UNPROVEN on the U3.3 behavioural proof rule, 2026-12-27 derived records agree, falsely PROVEN claim refused
run W2CLOSE.T2.2 "T2 receipt honestly red at the post-reset snapshot, project:T2 honestly UNPROVEN (U3.3), 2026-12-27 study/progress/claims27/pins agree"
# @verify=W2CLOSE.T20.1 — T20 closure gate human distinct approver, closure asset approved, row active, manifest pins active, act pack complete, negatives refused
run W2CLOSE.T20.1 "T20 closure gate approved by distinct human approver, closure asset approved, row active and T20.toml pinned active"
# @verify=W2CLOSE.T20.2 — T20 receipt green at the post-reset snapshot (approved scope baseline), project:T20 honestly UNPROVEN on the U3.3 behavioural proof rule, 2026-12-27 derived records agree, falsely PROVEN claim refused
run W2CLOSE.T20.2 "T20 receipt green at the post-reset snapshot (approved scope baseline), project:T20 honestly UNPROVEN (U3.3), 2026-12-27 study/progress/claims27/pins agree"
# @verify=W2BEH.1 — T1/T2/T10 receipts honestly red at the post-reset snapshot; T2/T13/T16/T20 keyed scenario-runs receipts bind snapshot/source_sha/scenario_files
run W2BEH.1 "T1/T2/T10 receipts honestly red at the post-reset snapshot; T2/T13/T16/T20 keyed scenario-runs receipts bind snapshot/source_sha/scenario_files"
# @verify=W2BEH.2 — claims ledger records project:T1/T2/T10 UNPROVEN (T1/T2 missing behavioural evidence, T10 red receipt) and project:T20 UNPROVEN on the missing scenario run; verify-claims --check
run W2BEH.2 "claims ledger records project:T1/T2/T10 UNPROVEN (T1/T2 missing behavioural evidence, T10 red receipt) and project:T20 UNPROVEN on the missing scenario run; verify-claims --check"
# @verify=W2BEH.3 — snapshot pin d93d77a9e1/2,716 outputs/8d5494d8dd, study figures, page §5, PROGRAMME-PROGRESS, shortcut register, claims27 and the pinned bundle manifest agree; closure-open-items --check
run W2BEH.3 "snapshot pin, study figures, page §5, PROGRAMME-PROGRESS, shortcut register, claims27 and the pinned bundle manifest agree; closure-open-items --check"
# @verify=W2BEH.4 — verify-project evidence root + source_sha/scenario_files refusals (VPB.1-5, self-test)
run W2BEH.4 "verify-project evidence root + source_sha/scenario_files refusals (VPB.1-5, self-test)"

[ "$fail" -eq 0 ] || exit 1
if [ "$only" = "--self-test" ]; then
  echo "wave2 acceptance truth self-test ok"
else
  echo "wave2 acceptance truth ok"
fi
