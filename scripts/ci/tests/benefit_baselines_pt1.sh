#!/usr/bin/env bash
# benefit_baselines_pt1.sh — conveyor#3186 scenarios PT1BASE.1 and PT1BASE.2.
#
# Phase 0 prepared decision/evidence pack for the PT-1 benefit baselines BL-01…BL-05
# (docs/plans/merqi/M1/benefit-baselines.md §1, §3; issue #3186). Offline and static: reads
# committed files only (docs/evidence/architecture-buildout/pt1-benefit-baselines/*.json|md,
# the source protocol and crates/actions/src/spine/mod.rs). No network, database, browser, clock
# or cargo compile; no live write is performed or claimed.
#
# @verify=PT1BASE.1 each candidate BL-01…BL-05 is accounted for: measured (numeric value,
#                 measured_at, measurement-kind evidence with query + result) or explicitly
#                 unavailable with a reason and owner-disposition pending; negative fixtures
#                 (missing/tampered baseline, invented zero, silent unmeasured, measured without
#                 measurement provenance) fail.
# @verify=PT1BASE.2 the prepared recording plan names the existing benefits.* actions and
#                 live-read-back steps, marks live rows live-pending, and refuses an unmeasured
#                 baseline claimed as realized; negative fixtures fail. The harness is honest
#                 about live-pending clauses and does not claim live recording passed.
#
# Usage: bash scripts/ci/tests/benefit_baselines_pt1.sh [PT1BASE.1|PT1BASE.2]
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
case "$scenario" in
  ""|PT1BASE.1|PT1BASE.2) ;;
  *)
    echo "usage: $0 [PT1BASE.1|PT1BASE.2]" >&2
    exit 2
    ;;
esac

python3 -I - "$scenario" <<'PY'
import copy
import json
import pathlib
import re
import sys

scenario = sys.argv[1]
ROOT = pathlib.Path.cwd()
EV_DIR = ROOT / "docs/evidence/architecture-buildout/pt1-benefit-baselines"
EVIDENCE_PATH = EV_DIR / "evidence.json"
README_PATH = EV_DIR / "README.md"
SPINE_PATH = ROOT / "crates/actions/src/spine/mod.rs"

REQUIRED = {
    "BL-01": "Lead response time",
    "BL-02": "Campaign-to-lead conversion",
    "BL-03": "Manual touches per closed deal",
    "BL-04": "Cost per produced asset",
    "BL-05": "Incident rate on marketing/sales flows",
}
REQUIRED_ACTIONS = [
    "benefits.create",
    "benefits.baseline",
    "benefits.measure",
    "benefits.transition_upsert",
    "benefits.update",
]
REQUIRED_READBACK = [
    "benefits.get",
    "benefits.measurement_list",
    "benefits.list",
]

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


def evidence_entry_errors(entry, label):
    errs = []
    if not isinstance(entry, dict):
        return [f"{label}: evidence entry is not an object"]
    kind = entry.get("kind")
    if not isinstance(kind, str) or not kind.strip():
        errs.append(f"{label}: evidence entry has no kind")
    path = entry.get("path")
    if not isinstance(path, str) or not path.strip():
        errs.append(f"{label}: evidence entry has no path (path + line or query + result required)")
        return errs
    full = ROOT / path
    if not full.is_file():
        errs.append(f"{label}: cited evidence path does not exist: {path}")
        return errs
    lines = full.read_text(encoding="utf-8").splitlines()
    if "line" in entry and entry["line"] is not None:
        line = entry["line"]
        if not isinstance(line, int) or isinstance(line, bool) or line < 1 or line > len(lines):
            errs.append(f"{label}: cited line {line!r} out of range in {path} ({len(lines)} lines)")
        elif entry.get("quote_contains"):
            if str(entry["quote_contains"]) not in lines[line - 1]:
                errs.append(
                    f"{label}: cited line {path}:{line} does not contain {entry['quote_contains']!r}"
                )
    if not entry.get("query") and not ("line" in entry and entry["line"] is not None):
        errs.append(f"{label}: evidence entry needs a line or a query + result")
    if entry.get("query") and not entry.get("result"):
        errs.append(f"{label}: query evidence has no result")
    return errs


def check_evidence_obj(ev):
    """PT1BASE.1 validation over one evidence object (positive or mutated fixture)."""
    errs = []
    if not isinstance(ev, dict):
        return ["evidence root is not a JSON object"]
    if ev.get("__error__"):
        return [ev["__error__"]]
    if ev.get("issue") != 3186:
        errs.append("evidence.json does not name issue 3186")
    live = ev.get("live_record")
    if not isinstance(live, dict):
        errs.append("evidence.json has no live_record block")
    else:
        if live.get("written") is not False:
            errs.append("live_record.written must be false (pack must not claim a live write)")
        if "live-pending" not in str(live.get("status", "")):
            errs.append("live_record.status must be live-pending")
    owner = ev.get("owner_disposition")
    owner_recorded = False
    owner_accepted = False
    if not isinstance(owner, dict):
        errs.append("evidence.json has no owner_disposition block")
    else:
        ostatus = owner.get("status")
        if ostatus == "pending":
            if owner.get("written") is not False:
                errs.append("owner_disposition.written must be false while pending (no owner signature is written)")
        elif ostatus == "recorded":
            owner_recorded = True
            if owner.get("written") is not True:
                errs.append("owner_disposition.written must be true when status is recorded")
            for field in ("recorded_by", "recorded_at", "reference"):
                if not isinstance(owner.get(field), str) or not owner[field].strip():
                    errs.append(
                        f"owner_disposition.{field} is required when status is recorded "
                        "(owner act; a session cannot sign the disposition)"
                    )
        elif ostatus == "owner-accepted":
            owner_accepted = True
            if owner.get("written") is not False:
                errs.append(
                    "owner_disposition.written must be false for owner-accepted "
                    "(no DB approval row is written)"
                )
            if owner.get("approval_row_written") is not False:
                errs.append(
                    "owner_disposition.approval_row_written must be false "
                    "(no DB approval row or approval record)"
                )
            if owner.get("answered_at") != "2026-12-22":
                errs.append(
                    "owner_disposition.answered_at must be 2026-12-22 "
                    "(the owner's session-question answer date)"
                )
            source_text = " ".join(str(owner.get(k, "")) for k in ("answer_source", "note")).lower()
            if "session question" not in source_text:
                errs.append(
                    "owner_disposition.answer_source/note must state the answer came via session question"
                )
        else:
            errs.append("owner_disposition.status must be pending, recorded or owner-accepted")
    expected_disposition = (
        "recorded" if owner_recorded else ("owner-accepted" if owner_accepted else "pending")
    )

    baselines = ev.get("baselines")
    if not isinstance(baselines, list):
        return errs + ["evidence.json baselines is not a list"]
    seen = {}
    for index, b in enumerate(baselines):
        label = f"baselines[{index}]"
        if not isinstance(b, dict):
            errs.append(f"{label}: entry is not an object")
            continue
        bid = b.get("id")
        if bid not in REQUIRED:
            errs.append(f"{label}: unknown baseline id {bid!r}")
            continue
        label = str(bid)
        if bid in seen:
            errs.append(f"{label}: duplicate baseline id")
            continue
        seen[bid] = b
        for field in (
            "name",
            "definition",
            "method",
            "named_source",
            "window",
            "owner_disposition_required",
            "owner_disposition_status",
            "live_pending",
            "live_record_status",
        ):
            if field not in b:
                errs.append(f"{label}: missing required field {field}")
        if b.get("name") != REQUIRED[bid]:
            errs.append(f"{label}: tampered name {b.get('name')!r} (expected {REQUIRED[bid]!r})")
        for field in ("definition", "method", "named_source", "window"):
            if not isinstance(b.get(field), str) or not b[field].strip():
                errs.append(f"{label}: {field} is empty")
        if b.get("status") == "realized" or b.get("realized") is True or b.get("claimed_realized") is True:
            errs.append(f"{label}: baseline must not be claimed realized")
        if not isinstance(b.get("owner_disposition_required"), bool):
            errs.append(f"{label}: owner_disposition_required must be a boolean flag")
        status = b.get("status")
        if status == "unavailable":
            if b.get("owner_disposition_required") is not True:
                errs.append(f"{label}: unavailable baseline requires owner_disposition_required true")
            if b.get("owner_disposition_status") != expected_disposition:
                errs.append(
                    f"{label}: owner_disposition_status must be {expected_disposition} "
                    "(matching the owner_disposition block; not signed by a session)"
                )
            if owner_recorded:
                ref = b.get("disposition_reference")
                if not isinstance(ref, str) or not ref.strip():
                    errs.append(f"{label}: recorded disposition requires a non-empty disposition_reference")
        elif b.get("owner_disposition_required") is True and b.get("owner_disposition_status") != expected_disposition:
            errs.append(
                f"{label}: owner_disposition_status must be {expected_disposition} "
                "(matching the owner_disposition block; not signed by a session)"
            )
        if b.get("live_pending") is not True:
            errs.append(f"{label}: live_pending must be true")
        if b.get("live_record_status") != "not-written":
            errs.append(f"{label}: live_record_status must be not-written")

        evidence = b.get("evidence")
        if not isinstance(evidence, list) or not evidence:
            errs.append(f"{label}: no evidence rows (must cite path+line or query+result)")
        else:
            for idx, entry in enumerate(evidence):
                errs.extend(evidence_entry_errors(entry, f"{label}.evidence[{idx}]"))
            if not any(isinstance(e, dict) and e.get("kind") == "protocol-row" for e in evidence):
                errs.append(f"{label}: evidence has no protocol-row citation")

        value = b.get("value")
        if status == "unavailable":
            if value != "unavailable":
                errs.append(f"{label}: unavailable baseline value must be 'unavailable', got {value!r}")
            reason = b.get("unavailable_reason")
            if not isinstance(reason, str) or len(reason.strip()) < 20:
                errs.append(f"{label}: unavailable baseline has no specific reason")
        elif status == "measured":
            if isinstance(value, bool) or not isinstance(value, (int, float)):
                if str(value).strip() in ("0", "0.0"):
                    errs.append(f"{label}: invented zero is not a measured baseline value")
                else:
                    errs.append(f"{label}: measured baseline needs a numeric value")
            elif value == 0:
                errs.append(f"{label}: invented zero is not a measured baseline value")
            if not b.get("measured_at"):
                errs.append(f"{label}: measured baseline has no measured_at")
            if not isinstance(evidence, list) or not evidence:
                errs.append(f"{label}: measured baseline has no evidence")
            elif not any(isinstance(e, dict) and e.get("kind") == "measurement" for e in evidence):
                errs.append(f"{label}: measured baseline has no measurement provenance (kind=measurement)")
        else:
            errs.append(
                f"{label}: silently unmeasured or invalid status {status!r} "
                "(must be 'measured' or 'unavailable' with reason + owner disposition)"
            )

        target = b.get("target")
        if not isinstance(target, dict):
            errs.append(f"{label}: missing owner-accepted target block")
        else:
            if target.get("accepted_at") != "2026-12-22":
                errs.append(f"{label}: target.accepted_at must be 2026-12-22")
            if "session question" not in str(target.get("accepted_via", "")).lower():
                errs.append(f"{label}: target.accepted_via must name the session question")
            if "accepted" not in str(target.get("status", "")).lower():
                errs.append(f"{label}: target.status must record owner acceptance")
            if status == "unavailable":
                if target.get("value") != "unset":
                    errs.append(
                        f"{label}: unavailable baseline target value must be 'unset' "
                        "(no target is invented)"
                    )
            elif status == "measured":
                tv = target.get("value")
                if isinstance(tv, bool) or not isinstance(tv, (int, float)) or tv <= 0:
                    errs.append(f"{label}: measured baseline target must be a positive numeric value")
                elif isinstance(value, (int, float)) and not isinstance(value, bool) and tv > value:
                    errs.append(
                        f"{label}: target {tv} is above the measured baseline {value} "
                        "(target must be an improvement)"
                    )
                if target.get("comparator") not in ("<=", "<"):
                    errs.append(f"{label}: target.comparator must be '<=' (or '<')")

    missing = [bid for bid in REQUIRED if bid not in seen]
    for bid in missing:
        errs.append(f"missing baseline {bid} (all five BL-01…BL-05 must be accounted for)")

    forbidden = {
        "approved_by", "approver", "owner_signature", "signed_by", "sro",
        "approval_id", "approval_rows", "approvals",
    }

    def walk_forbidden(node, prefix=""):
        if isinstance(node, dict):
            for key, value in node.items():
                if str(key).lower() in forbidden and value not in (None, False, "", [], {}):
                    errs.append(f"forged owner/approval field {prefix}{key}={value!r}")
                walk_forbidden(value, f"{prefix}{key}.")
        elif isinstance(node, list):
            for idx, item in enumerate(node):
                walk_forbidden(item, f"{prefix}{idx}.")

    walk_forbidden(ev)
    return errs
    for bid in missing:
        errs.append(f"missing baseline {bid} (all five BL-01…BL-05 must be accounted for)")
    return errs


def check_readme_text(text, labels=False):
    errs = []
    for bid, name in REQUIRED.items():
        if bid not in text:
            errs.append(f"README missing {bid}")
        if name not in text:
            errs.append(f"README missing baseline name {name!r}")
    for token in ("unavailable", "owner", "pending", "live-pending"):
        if token not in text:
            errs.append(f"README missing required statement {token!r}")
    for token in ("1.8", "0.0016", "2.75", "session question", "owner-accepted"):
        if token not in text:
            errs.append(f"README missing owner disposition/target statement {token!r}")
    if labels:
        for action in REQUIRED_ACTIONS + REQUIRED_READBACK:
            if action not in text:
                errs.append(f"README recording plan missing action {action}")
        if "cannot be claimed as realized" not in text and "cannot be claimed" not in text:
            errs.append("README recording plan does not refuse an unmeasured baseline claimed realized")
        if "live-pending" not in text:
            errs.append("README does not mark live clauses live-pending")
    return errs


def fixture_fails(ev, mutate, needle, base_check):
    """Run one negative fixture; it passes the test only if it fails validation for `needle`."""
    mutated = copy.deepcopy(ev)
    mutate(mutated)
    errs = base_check(mutated)
    joined = " | ".join(errs).lower()
    if not errs:
        return f"negative fixture {needle!r} unexpectedly passed validation"
    if needle.lower() not in joined:
        return f"negative fixture {needle!r} failed for the wrong reason: {joined[:240]}"
    return None


def run_pt1base1():
    ev = load_evidence()
    errs = check_evidence_obj(ev)
    try:
        readme = README_PATH.read_text(encoding="utf-8")
    except OSError as exc:
        readme = ""
        errs.append(f"README.md unreadable: {exc}")
    errs.extend(check_readme_text(readme))
    if errs:
        for err in errs:
            bad(f"PT1BASE.1 {err}")
        return
    # Negative fixtures: tampered/missing baseline, invented zero, silent unmeasured,
    # measured value without evidence.
    fixtures = [
        (
            "missing baseline",
            lambda d: d["baselines"].pop(2),
            "missing baseline",
        ),
        (
            "tampered baseline",
            lambda d: d["baselines"][0].__setitem__("name", "Tampered name"),
            "tampered name",
        ),
        (
            "invented zero",
            lambda d: d["baselines"][1].update(
                {"status": "measured", "value": 0, "measured_at": "2026-12-22"}
            ),
            "zero",
        ),
        (
            "silent unmeasured",
            lambda d: d["baselines"][3].update(
                {
                    "status": "unmeasured",
                    "value": "unmeasured",
                    "unavailable_reason": "",
                    "owner_disposition_required": False,
                    "owner_disposition_status": "",
                    "live_record_status": "",
                }
            ),
            "silently unmeasured",
        ),
        (
            "measured without evidence",
            lambda d: d["baselines"][4].update(
                {"status": "measured", "value": 12.5, "measured_at": "2026-12-22", "evidence": []}
            ),
            "evidence",
        ),
        (
            "measured without measurement provenance",
            lambda d: d["baselines"][0].update(
                {
                    "status": "measured",
                    "value": 3.5,
                    "measured_at": "2026-12-22",
                    "evidence": [
                        {
                            "kind": "protocol-row",
                            "path": "docs/plans/merqi/M1/benefit-baselines.md",
                            "line": 1,
                        }
                    ],
                }
            ),
            "measurement provenance",
        ),
        (
            "session-signed recorded disposition",
            lambda d: d["owner_disposition"].update(
                {"status": "recorded", "written": True}
            ),
            "owner_disposition",
        ),
        (
            "forged owner/approval field",
            lambda d: d["owner_disposition"].__setitem__("approved_by", "claude-session-22"),
            "forged owner/approval",
        ),
        (
            "target above baseline",
            lambda d: d["baselines"][0]["target"].__setitem__("value", 10.0),
            "above the measured baseline",
        ),
        (
            "missing target",
            lambda d: d["baselines"][2].pop("target", None),
            "missing owner-accepted target",
        ),
        (
            "unavailable with invented target",
            lambda d: d["baselines"][1]["target"].__setitem__("value", 0.5),
            "no target is invented",
        ),
    ]
    for name, mutate, needle in fixtures:
        problem = fixture_fails(ev, mutate, needle, check_evidence_obj)
        if problem:
            bad(f"PT1BASE.1 {problem}")
            return
    ok(
        "PT1BASE.1 all five baselines BL-01…BL-05 are accounted for with evidence or "
        "explicit unavailable + reason, the owner's 2026-12-22 session-question disposition and "
        "targets are recorded with no approval row; negative fixtures fail"
    )


def action_line_exists(action):
    lines = source_lines("crates/actions/src/spine/mod.rs")
    pat = re.compile(r'\bname\s*=\s*"' + re.escape(action) + r'"')
    for idx, line in enumerate(lines, 1):
        if pat.search(line):
            return idx
    return None


def check_action_entry(entry, label):
    errs = []
    if not isinstance(entry, dict):
        return [f"{label}: action entry is not an object"]
    action = entry.get("action")
    if not isinstance(action, str) or not action.startswith("benefits."):
        return [f"{label}: action name {action!r} is not a benefits.* action"]
    actual = action_line_exists(action)
    if actual is None:
        return [f"{label}: action {action} is not registered in crates/actions/src/spine/mod.rs"]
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
            elif actual != line_no:
                errs.append(f"{label}: {action} exists_in line {line_no} != registered line {actual}")
    purpose = entry.get("purpose")
    if not isinstance(purpose, str) or not purpose.strip():
        errs.append(f"{label}: action {action} has no purpose")
    return errs


def check_recording_plan_obj(ev):
    """PT1BASE.2 validation over one evidence object (positive or mutated fixture)."""
    errs = []
    if not isinstance(ev, dict):
        return ["evidence root is not a JSON object"]
    if ev.get("__error__"):
        return [ev["__error__"]]
    # Live honesty: this pack is prepared only; live rows must remain live-pending.
    live = ev.get("live_record")
    if not isinstance(live, dict) or live.get("written") is not False:
        errs.append("live_record.written must be false; no live benefit row is written")
    if not isinstance(live, dict) or "live-pending" not in str(live.get("status", "")):
        errs.append("live_record.status must be live-pending")
    if ev.get("realisation_claimed") is True or ev.get("live_recording_passed") is True:
        errs.append("pack claims realization or live recording passed")
    if "live-pending" not in str(ev.get("status", "")):
        errs.append("pack status must be live-pending")
    plan = ev.get("recording_plan")
    if not isinstance(plan, dict):
        return errs + ["evidence.json has no recording_plan block"]
    if plan.get("live_actions_written") is not False:
        errs.append("recording_plan.live_actions_written must be false (live-pending)")
    if plan.get("realisation_claimed") is True or plan.get("live_recording_passed") is True:
        errs.append("recording_plan claims realization or live recording passed")
    if "live-pending" not in str(plan.get("status", "")):
        errs.append("recording_plan.status must be live-pending")

    actions = plan.get("actions")
    if not isinstance(actions, list) or not actions:
        return errs + ["recording_plan.actions is missing or empty"]
    action_names = []
    for idx, entry in enumerate(actions):
        errs.extend(check_action_entry(entry, f"recording_plan.actions[{idx}]"))
        if isinstance(entry, dict) and isinstance(entry.get("action"), str):
            action_names.append(entry["action"])
    for action in REQUIRED_ACTIONS:
        if action not in action_names:
            errs.append(f"recording_plan.actions missing existing action {action}")

    readback = plan.get("live_read_back")
    if not isinstance(readback, list) or not readback:
        errs.append("recording_plan.live_read_back is missing or empty")
        readback_names = []
    else:
        readback_names = []
        for idx, entry in enumerate(readback):
            errs.extend(check_action_entry(entry, f"recording_plan.live_read_back[{idx}]"))
            if isinstance(entry, dict) and isinstance(entry.get("action"), str):
                readback_names.append(entry["action"])
    for action in REQUIRED_READBACK:
        if action not in readback_names:
            errs.append(f"recording_plan.live_read_back missing step {action}")
    steps = plan.get("live_read_back_steps")
    if not isinstance(steps, list) or not steps:
        errs.append("recording_plan.live_read_back_steps is missing or empty")

    rules = plan.get("refusal_rules")
    if not isinstance(rules, list) or not rules:
        errs.append("recording_plan.refusal_rules is missing or empty")
    else:
        joined_rules = " ".join(str(rule) for rule in rules).lower()
        if not (("unmeasured" in joined_rules or "unavailable" in joined_rules)
                and ("realized" in joined_rules or "realised" in joined_rules)):
            errs.append("refusal_rules do not refuse an unmeasured baseline claimed as realized")

    spine = "\n".join(source_lines("crates/actions/src/spine/mod.rs"))
    for code in (
        "benefit_baseline_missing",
        "benefit_post_measurement_missing",
        "benefit_measurement_evidence_missing",
    ):
        if code not in spine:
            errs.append(f"source does not carry the refusal {code}")

    for index, b in enumerate(ev.get("baselines", [])):
        if not isinstance(b, dict):
            errs.append(f"baselines[{index}]: not an object")
            continue
        bid = b.get("id")
        if b.get("status") == "realized" or b.get("claimed_realized") is True or b.get("realized") is True:
            errs.append(f"{bid}: unavailable/unmeasured baseline claimed as realized")
        if b.get("value") == "unavailable":
            if b.get("live_record_status") != "not-written":
                errs.append(f"{bid}: unavailable baseline live_record_status must be not-written")
            if b.get("live_pending") is not True:
                errs.append(f"{bid}: unavailable baseline must remain live-pending")
    return errs


def run_pt1base2():
    ev = load_evidence()
    errs = check_recording_plan_obj(ev)
    try:
        readme = README_PATH.read_text(encoding="utf-8")
    except OSError as exc:
        readme = ""
        errs.append(f"README.md unreadable: {exc}")
    errs.extend(check_readme_text(readme, labels=True))
    if errs:
        for err in errs:
            bad(f"PT1BASE.2 {err}")
        return
    fixtures = [
        (
            "live write claimed",
            lambda d: (
                d.__setitem__("live_record", {**d["live_record"], "written": True}),
                d["recording_plan"].__setitem__("live_actions_written", True),
            ),
            "live",
        ),
        (
            "live recording passed claimed",
            lambda d: d["recording_plan"].__setitem__("live_recording_passed", True),
            "live recording passed",
        ),
        (
            "unavailable baseline claimed realized",
            lambda d: d["baselines"][0].update(
                {
                    "status": "realized",
                    "live_record_status": "realized",
                    "claimed_realized": True,
                    "realized": True,
                }
            ),
            "realized",
        ),
        (
            "missing baseline action",
            lambda d: d["recording_plan"].__setitem__(
                "actions",
                [a for a in d["recording_plan"]["actions"] if a.get("action") != "benefits.baseline"],
            ),
            "benefits.baseline",
        ),
        (
            "invented action",
            lambda d: d["recording_plan"]["actions"].append(
                {
                    "action": "benefits.invent",
                    "exists_in": "crates/actions/src/spine/mod.rs:1",
                    "purpose": "invented",
                }
            ),
            "not registered",
        ),
        (
            "missing refusal rule",
            lambda d: d["recording_plan"].__setitem__("refusal_rules", []),
            "refusal_rules",
        ),
    ]
    for name, mutate, needle in fixtures:
        problem = fixture_fails(ev, mutate, needle, check_recording_plan_obj)
        if problem:
            bad(f"PT1BASE.2 {problem}")
            return
    ok(
        "PT1BASE.2 prepared recording plan names existing benefits.* actions and live-read-back "
        "steps, marks live rows live-pending, refuses an unmeasured baseline claimed realized; "
        "negative fixtures fail; live recording remains pending (not passed)"
    )


if scenario == "PT1BASE.1":
    run_pt1base1()
elif scenario == "PT1BASE.2":
    run_pt1base2()
else:
    run_pt1base1()
    run_pt1base2()

sys.exit(1 if fail else 0)
PY
