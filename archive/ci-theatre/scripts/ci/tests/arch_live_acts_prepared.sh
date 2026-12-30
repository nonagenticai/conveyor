#!/usr/bin/env bash
# conveyor — prepared live-act payload pack (WP-4; 2026-12-23).
#
# Static harness over docs/evidence/architecture-buildout/live-acts-prepared-2026-12-23/:
# every JSON payload parses, is a `conveyor.live-act-prepared/v1` envelope with status
# `live-pending`, names an action declared in docs/design/data/actions.json and a gap row; no
# approval/owner field carries a fabricated value; the README covers the 21 gap ids and lists every
# payload file. Reads committed/static files only: no network, no clock, no database, no cargo
# compile, no action is invoked.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_live_acts_prepared.sh LIVEACT.1
#   bash scripts/ci/tests/arch_live_acts_prepared.sh LIVEACT.2
#   bash scripts/ci/tests/arch_live_acts_prepared.sh LIVEACT.3
#
# @verify=LIVEACT.1 the prepared live-act pack parses, is live-pending throughout, every action is
#                 declared, no fabricated approval/owner field is present, and the README covers
#                 the 21 gap ids and every payload file
# @verify=LIVEACT.2 tampered copies of the pack (unknown action, non-live status, fabricated
#                 approval/owner field, missing gap in README, malformed JSON) are refused
# @verify=LIVEACT.3 the 14 PR-ARCH-01..PR-ARCH-14 entries exist in
#                 ADM-G-GAP-05-procedures-create-pr-arch-01-14.json, each carrying a
#                 procedures.create request with non-empty definitions, non-empty
#                 acceptance_criteria, a valid inspection judge and whitespace-free outputs;
#                 tampered copies (empty criteria, bad inspection, whitespace output, empty
#                 definition, missing entry) are refused fail-closed
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import copy
import json
import re
import shutil
import sys
import tempfile
import uuid
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
PACK_REL = "docs/evidence/architecture-buildout/live-acts-prepared-2026-12-23"
ACTIONS_REL = "docs/design/data/actions.json"
README_NAME = "README.md"
SCHEMA = "conveyor.live-act-prepared/v1"
GAPS = [
    "ADM-D-GAP-04", "ADM-E-GAP-09", "ADM-H-GAP-01", "ADM-H-GAP-02", "ADM-H-GAP-04",
    "ADM-A-GAP-01", "ADM-A-GAP-06", "ADM-F-GAP-03", "ADM-F-GAP-04",
    "ADM-G-GAP-05", "ADM-G-GAP-06", "ADM-G-GAP-07",
    "ADM-P-GAP-04", "ADM-P-GAP-05", "ADM-P-GAP-06", "ADM-P-GAP-07",
    "ADM-C-GAP-05", "ADM-C-GAP-06", "ADM-C-GAP-07",
    "ADM-B-GAP-02", "ADM-B-GAP-04",
]
HARD_FORBIDDEN = {
    "approved_by", "approved_at", "approval_id", "approval", "owner_user_id",
    "decided_by", "sro", "content_hash",
}
GAP_RE = re.compile(r"^ADM-[A-HP]-GAP-\d\d$")

actions = set(json.loads((ROOT / ACTIONS_REL).read_text(encoding="utf-8"))["actions"])


def forbidden(node, path, errors, name, allow_entries_owner=False):
    if isinstance(node, dict):
        for key, value in node.items():
            here = f"{path}.{key}"
            if key in HARD_FORBIDDEN and value not in (None, "", [], {}):
                errors.append(f"{name}: fabricated approval/owner field {here} is set")
            if key == "owner" and value not in (None, "", [], {}):
                if not (allow_entries_owner and path.startswith(".request.entries")):
                    errors.append(f"{name}: fabricated owner field {here} is set")
            forbidden(value, here, errors, name, allow_entries_owner)
    elif isinstance(node, list):
        for i, value in enumerate(node):
            forbidden(value, f"{path}[{i}]", errors, name, allow_entries_owner)


def validate(pack: Path) -> list:
    errors = []
    if not pack.is_dir():
        return [f"pack directory {pack} is missing"]
    readme_path = pack / README_NAME
    if not readme_path.is_file():
        return [f"{README_NAME} is missing"]
    readme = readme_path.read_text(encoding="utf-8")
    payloads = sorted(pack.glob("*.json"))
    if not payloads:
        errors.append("no JSON payload files found")
    for gap in GAPS:
        if gap not in readme:
            errors.append(f"{README_NAME} does not cover gap {gap}")
    if "live-pending" not in readme:
        errors.append(f"{README_NAME} does not state live-pending")
    low = readme.lower()
    if "nothing in this pack was executed" not in low and "nothing was executed" not in low:
        errors.append(f"{README_NAME} does not state that nothing was executed")
    seen_names = set()
    for path in payloads:
        name = path.name
        seen_names.add(name)
        if name not in readme:
            errors.append(f"{README_NAME} does not list payload {name}")
        try:
            data = json.loads(path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as exc:
            errors.append(f"{name}: invalid JSON: {exc}")
            continue
        if not isinstance(data, dict):
            errors.append(f"{name}: payload is not an object")
            continue
        if data.get("schema") != SCHEMA:
            errors.append(f"{name}: schema is {data.get('schema')!r}, expected {SCHEMA!r}")
        if data.get("status") != "live-pending":
            errors.append(f"{name}: status is {data.get('status')!r}, expected 'live-pending'")
        action = data.get("action")
        if not isinstance(action, str) or action not in actions:
            errors.append(f"{name}: action {action!r} is not declared in {ACTIONS_REL}")
        gap = data.get("subject_gap")
        if not isinstance(gap, str) or not (GAP_RE.fullmatch(gap) or gap == "PROGRAMME-MODEL"):
            errors.append(f"{name}: subject_gap {gap!r} is not an ADM-<phase>-GAP-NN id or PROGRAMME-MODEL")
        if not isinstance(data.get("request"), dict):
            errors.append(f"{name}: request must be an object")
        if not isinstance(data.get("notes"), str) or not data["notes"].strip():
            errors.append(f"{name}: notes must be a non-empty string")
        if "proposed" in data and not isinstance(data["proposed"], list):
            errors.append(f"{name}: proposed must be a list")
        forbidden(data, "", errors, name, allow_entries_owner=True)
    return errors


PROC_PAYLOAD = "ADM-G-GAP-05-procedures-create-pr-arch-01-14.json"
PROC_KEYS = [f"pr-arch-{n:02d}" for n in range(1, 15)]
INSPECTION_KINDS = {"laya", "eval", "checker", "action"}
CHECKER_RULES = {"always", "non_empty"}


def non_empty_definition(value) -> bool:
    if isinstance(value, str):
        return bool(value.strip())
    if isinstance(value, (list, dict)):
        return len(value) > 0
    return value is not None


def validate_procedures(pack: Path) -> list:
    """Mirror procedures.create / procedures.publish validation over the 14 PR-ARCH entries.

    The payload is the prepared list of 14 procedures.create calls; each entry's `request` is the
    ProcedureCreateIn input. The rules mirror conveyor_domain::procedure::validate_publish and
    validate_inspection: definitions present and non-empty, acceptance_criteria a non-empty array,
    inspection one of laya|eval|checker|action with a legal rule / threshold / registered action
    (docs/design/data/actions.json), max_rejects within 1..=10, and outputs non-empty strings with no
    whitespace.
    """
    errors = []
    path = pack / PROC_PAYLOAD
    if not path.is_file():
        return [f"{PROC_PAYLOAD} is missing"]
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        return [f"{PROC_PAYLOAD}: invalid JSON: {exc}"]
    if not isinstance(data, dict):
        return [f"{PROC_PAYLOAD}: payload is not an object"]
    if data.get("schema") != SCHEMA:
        errors.append(f"{PROC_PAYLOAD}: schema is {data.get('schema')!r}, expected {SCHEMA!r}")
    if data.get("status") != "live-pending":
        errors.append(f"{PROC_PAYLOAD}: status is {data.get('status')!r}, expected 'live-pending'")
    proposed = data.get("proposed")
    if not isinstance(proposed, list):
        errors.append(f"{PROC_PAYLOAD}: proposed must be a list")
        return errors
    seen = {}
    for index, entry in enumerate(proposed):
        if not isinstance(entry, dict):
            errors.append(f"{PROC_PAYLOAD}: proposed[{index}] is not an object")
            continue
        key = entry.get("key")
        if not isinstance(key, str) or not key:
            errors.append(f"{PROC_PAYLOAD}: proposed[{index}] has no key")
            continue
        if key in seen:
            errors.append(f"{PROC_PAYLOAD}: duplicate entry for {key!r}")
            continue
        seen[key] = entry
        where = key
        procedure = entry.get("procedure")
        expected_proc = "PR-ARCH-" + key.split("-")[-1] if key.startswith("pr-arch-") else None
        if expected_proc != procedure:
            errors.append(f"{where}: procedure {procedure!r} does not match key {key!r}")
        req = entry.get("request")
        if not isinstance(req, dict):
            errors.append(f"{where}: request object (the ProcedureCreateIn input) is missing")
            continue
        if req.get("key") != key:
            errors.append(f"{where}: request.key {req.get('key')!r} does not match entry key {key!r}")
        for field in ("title", "description"):
            value = req.get(field)
            if not isinstance(value, str) or not value.strip():
                errors.append(f"{where}: {field} must be a non-empty string")
        for field in ("definition_of_ready", "definition_of_done"):
            if not non_empty_definition(req.get(field)):
                errors.append(f"{where}: {field} must be non-empty")
        criteria = req.get("acceptance_criteria")
        if not isinstance(criteria, list) or not criteria:
            errors.append(f"{where}: acceptance_criteria must be a non-empty array")
        else:
            for j, item in enumerate(criteria):
                if not isinstance(item, str) or not item.strip():
                    errors.append(f"{where}: acceptance_criteria[{j}] must be a non-empty string")
        inspection = req.get("inspection")
        if not isinstance(inspection, dict):
            errors.append(f"{where}: inspection must be an object naming a judge")
        else:
            kind = inspection.get("kind")
            if kind not in INSPECTION_KINDS:
                errors.append(
                    f"{where}: inspection kind {kind!r} is not one of {sorted(INSPECTION_KINDS)}"
                )
            max_rejects = inspection.get("max_rejects")
            if max_rejects is not None and (
                not isinstance(max_rejects, int)
                or isinstance(max_rejects, bool)
                or not 1 <= max_rejects <= 10
            ):
                errors.append(f"{where}: inspection.max_rejects must be an integer in 1..=10")
            threshold = inspection.get("threshold")
            if kind in ("laya", "eval") and threshold is not None:
                if (
                    isinstance(threshold, bool)
                    or not isinstance(threshold, (int, float))
                    or not 0.0 <= float(threshold) <= 1.0
                ):
                    errors.append(f"{where}: inspection.threshold must be a number in 0..1")
            if kind == "eval":
                eval_id = inspection.get("eval_id")
                try:
                    uuid.UUID(str(eval_id))
                except (ValueError, TypeError, AttributeError):
                    errors.append(f"{where}: eval inspection needs a UUID eval_id")
                if threshold is None:
                    errors.append(f"{where}: eval inspection needs a threshold in 0..1")
            if kind == "checker":
                rule = inspection.get("rule")
                if rule not in CHECKER_RULES:
                    errors.append(
                        f"{where}: checker inspection rule {rule!r} is not one of {sorted(CHECKER_RULES)}"
                    )
            if kind == "action":
                action = inspection.get("action")
                if not isinstance(action, str) or not action.strip() or any(c.isspace() for c in action):
                    errors.append(f"{where}: action inspection names no action")
                elif action not in actions:
                    errors.append(
                        f"{where}: action inspection {action!r} is not a registered action"
                    )
        outputs = req.get("outputs")
        if not isinstance(outputs, list) or not outputs:
            errors.append(f"{where}: outputs must be a non-empty array of names")
        else:
            for j, item in enumerate(outputs):
                if not isinstance(item, str) or not item.strip() or any(c.isspace() for c in item):
                    errors.append(
                        f"{where}: outputs[{j}] {item!r} is not a non-empty string without whitespace"
                    )
    for key in PROC_KEYS:
        if key not in seen:
            errors.append(f"{PROC_PAYLOAD}: missing procedure entry {key!r}")
    for key in seen:
        if key not in PROC_KEYS:
            errors.append(f"{PROC_PAYLOAD}: unexpected procedure entry {key!r}")
    return errors


def run(tag: str) -> int:
    pack = ROOT / PACK_REL
    if tag == "LIVEACT.1":
        errors = validate(pack)
        if errors:
            for e in errors[:40]:
                print(f"FAIL: LIVEACT.1 {e}")
            return 1
        count = len(list(pack.glob("*.json")))
        print(
            "ok: LIVEACT.1 prepared live-act pack: "
            f"{count} JSON payloads parse, schema {SCHEMA}, all status live-pending, every action "
            "declared in docs/design/data/actions.json, no fabricated approval/owner field, README "
            "covers the 21 gap ids and every payload file; nothing executed"
        )
        return 0
    if tag == "LIVEACT.3":
        errors = validate_procedures(pack)
        if errors:
            for e in errors[:40]:
                print(f"FAIL: LIVEACT.3 {e}")
            return 1
        failures = []

        def proc_negative(label, mutate, expect):
            tmp_root = Path(tempfile.mkdtemp(prefix="liveact3-"))
            try:
                target = tmp_root / "pack"
                shutil.copytree(pack, target)
                payload = target / PROC_PAYLOAD
                data = json.loads(payload.read_text(encoding="utf-8"))
                mutate(data)
                payload.write_text(
                    json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
                )
                tampered = validate_procedures(target)
                if not tampered:
                    failures.append(
                        f"tampered copy accepted: {label} (expected refusal naming {expect!r})"
                    )
                elif not any(expect in e for e in tampered):
                    failures.append(
                        f"tampered copy refused without naming {expect!r}: {label} "
                        f"({tampered[0][:120]})"
                    )
            finally:
                shutil.rmtree(tmp_root, ignore_errors=True)

        def first_request(d):
            return d["proposed"][0]["request"]

        proc_negative(
            "empty acceptance_criteria",
            lambda d: first_request(d).__setitem__("acceptance_criteria", []),
            "acceptance_criteria",
        )
        proc_negative(
            "bad checker rule",
            lambda d: first_request(d).__setitem__(
                "inspection", {"kind": "checker", "rule": "run_shell"}
            ),
            "checker inspection rule",
        )
        proc_negative(
            "unknown inspection kind",
            lambda d: first_request(d).__setitem__("inspection", {"kind": "mystery"}),
            "inspection kind",
        )
        proc_negative(
            "unregistered action judge",
            lambda d: first_request(d).__setitem__(
                "inspection", {"kind": "action", "action": "architecture.not_a_real_action"}
            ),
            "not a registered action",
        )
        proc_negative(
            "whitespace output",
            lambda d: first_request(d).__setitem__("outputs", ["gap matrix"]),
            "without whitespace",
        )
        proc_negative(
            "empty definition_of_done",
            lambda d: first_request(d).__setitem__("definition_of_done", {}),
            "definition_of_done",
        )
        proc_negative(
            "missing procedure entry",
            lambda d: d.__setitem__("proposed", d["proposed"][:-1]),
            "missing procedure entry",
        )
        if failures:
            for f in failures:
                print(f"FAIL: LIVEACT.3 {f}")
            return 1
        print(
            "ok: LIVEACT.3 PR-ARCH-01..PR-ARCH-14 structured procedure payload: all 14 entries "
            "carry a procedures.create request (ProcedureCreateIn) with non-empty "
            "definition_of_ready/definition_of_done, non-empty acceptance_criteria, a valid "
            "inspection judge (checker rule / laya / eval / registered action) and whitespace-free "
            "outputs; tampered copies (empty criteria, bad checker rule, unknown kind, unregistered "
            "action, whitespace output, empty definition, missing entry) refused fail-closed"
        )
        return 0
    if tag != "LIVEACT.2":
        print(f"FAIL: {tag} unknown scenario")
        return 2

    failures = []
    pristine = pack

    def negative(label, mutate, expect):
        tmp_root = Path(tempfile.mkdtemp(prefix="liveact-"))
        try:
            target = tmp_root / "pack"
            shutil.copytree(pristine, target)
            mutate(target)
            errors = validate(target)
            if not errors:
                failures.append(f"tampered copy accepted: {label} (expected refusal naming {expect!r})")
            elif not any(expect in e for e in errors):
                failures.append(f"tampered copy refused without naming {expect!r}: {label} ({errors[0][:120]})")
        finally:
            shutil.rmtree(tmp_root, ignore_errors=True)

    def first_payload(root: Path) -> Path:
        return sorted(root.glob("*.json"))[0]

    def edit_json(path: Path, fn):
        data = json.loads(path.read_text(encoding="utf-8"))
        fn(data)
        path.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")

    def unknown_action(root):
        edit_json(first_payload(root), lambda d: d.__setitem__("action", "architecture.not_a_real_action"))

    def status_live(root):
        edit_json(first_payload(root), lambda d: d.__setitem__("status", "live"))

    def status_approved(root):
        edit_json(first_payload(root), lambda d: d.__setitem__("status", "approved"))

    def fabricated_approved_by(root):
        edit_json(first_payload(root), lambda d: d.__setitem__("approved_by", "someone-else"))

    def fabricated_request_approval_id(root):
        edit_json(first_payload(root), lambda d: d["request"].__setitem__("approval_id", "not-a-real-decision"))

    def fabricated_owner(root):
        edit_json(first_payload(root), lambda d: d["request"].__setitem__("owner_user_id", "not-a-real-owner"))

    def fabricated_top_owner(root):
        edit_json(first_payload(root), lambda d: d.__setitem__("owner", "not-a-real-owner"))

    def missing_gap(root):
        p = root / README_NAME
        p.write_text(p.read_text(encoding="utf-8").replace("ADM-D-GAP-04", "ADM-X-GAP-00"), encoding="utf-8")

    def missing_file_listing(root):
        p = root / README_NAME
        victim = first_payload(pristine).name
        p.write_text(p.read_text(encoding="utf-8").replace(victim, "missing-payload.json"), encoding="utf-8")

    def malformed_json(root):
        first_payload(root).write_text("{ not json", encoding="utf-8")

    negative("unknown action", unknown_action, "is not declared")
    negative("status live", status_live, "status")
    negative("status approved", status_approved, "status")
    negative("fabricated approved_by", fabricated_approved_by, "fabricated approval/owner field")
    negative("fabricated approval_id", fabricated_request_approval_id, "fabricated approval/owner field")
    negative("fabricated owner_user_id", fabricated_owner, "fabricated approval/owner field")
    negative("fabricated owner", fabricated_top_owner, "fabricated owner field")
    negative("README missing gap id", missing_gap, "does not cover gap")
    negative("README missing payload file", missing_file_listing, "does not list payload")
    negative("malformed JSON", malformed_json, "invalid JSON")

    if failures:
        for f in failures:
            print(f"FAIL: LIVEACT.2 {f}")
        return 1
    print(
        "ok: LIVEACT.2 tampered copies refused fail-closed: unknown action, status live/approved, "
        "fabricated approval_id/approved_by/owner/owner_user_id fields, README missing a gap id or "
        "payload listing, and malformed JSON"
    )
    return 0


sys.exit(run(tag))
PY
  then
    fail=1
  fi
}

case "$scenario" in
  LIVEACT.1 | LIVEACT.2 | LIVEACT.3) run_check "$scenario" ;;
  *)
    echo "usage: bash scripts/ci/tests/arch_live_acts_prepared.sh LIVEACT.1|LIVEACT.2|LIVEACT.3" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "arch_live_acts_prepared: FAIL" >&2
  exit 1
fi
