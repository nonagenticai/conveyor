#!/usr/bin/env bash
# tranche17_activation.sh — conveyor#3184 scenarios T17ACT.1–T17ACT.3.
#
# The scenarios are live-record acts: the governed `tranches.review` continue review of tranche 16
# that authorised tranche 17 — Architecture buildout, and the `projects.activate` calls that moved
# the five ARCH projects from draft to active. The live act inputs, outputs and read-backs are
# committed under docs/evidence/architecture-buildout/t17-activation/; this check is offline
# (no network, database, browser or cargo): it asserts the recorded evidence and the refusal
# paths' source.
#
#   @verify=T17ACT.1 — tranche 17 becomes authorised with its approved review recorded; an
#                      unapproved or self-approved request is refused
#   @verify=T17ACT.2 — the five draft architecture projects activate once tranche 17 is
#                      authorised; activation before authorisation is refused
#   @verify=T17ACT.3 — the plan under the five projects is intact after activation (11
#                      milestones, 28 work packages, none unparented)
#
# Usage: bash scripts/ci/tests/tranche17_activation.sh [T17ACT.1|T17ACT.2|T17ACT.3]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

EV="docs/evidence/architecture-buildout/t17-activation"
only="${1:-}"

[ -d "$EV" ] || { echo "FAIL: evidence directory $EV is missing" >&2; exit 1; }

python3 -I - "$EV" "$only" <<'PY'
import datetime
import json
import pathlib
import sys

ev = pathlib.Path(sys.argv[1])
only = sys.argv[2]
fail = 0


def ok(msg):
    print(f"ok: {msg}")


def bad(msg):
    global fail
    print(f"FAIL: {msg}")
    fail = 1


def load(name):
    path = ev / name
    if not path.is_file():
        raise SystemExit(f"FAIL: missing evidence file {path}")
    return json.loads(path.read_text(encoding="utf-8"))


def text(path):
    return pathlib.Path(path).read_text(encoding="utf-8")


TRANCHE16 = "01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6"
TRANCHE17 = "01a29281-cf55-7e8a-82bb-903f1b6a28e5"
PROGRAMME = "01a1d039-0d24-7d16-ae52-4841e96ccfac"
P0 = "01a1dcb8-d24b-76de-b901-56fd56e001bc"
APPROVER = "01a1e8a7-8b23-76a9-9114-aafb95f7a545"
DOC = "01a29a56-7c1e-765f-a5d1-26d1741f3d59"
PROJECTS = {
    "ARCH-PRELIM": "01a29281-ea0a-765f-8ef6-2b5f0d015b7e",
    "ARCH-PRINCIPLES": "01a29282-42d1-725f-b781-b520b50b6b6b",
    "ARCH-DATA": "01a29282-637c-76e6-8ce2-c2f8c39a71f4",
    "ARCH-MODEL": "01a29282-86e1-788b-8aaf-0b0dae1aa37d",
    "ARCH-BIZ": "01a29282-a9f9-7212-8798-0311e8be4fc7",
}
PLAN = {
    "ARCH-PRELIM": (2, 6),
    "ARCH-PRINCIPLES": (2, 3),
    "ARCH-DATA": (2, 5),
    "ARCH-MODEL": (3, 7),
    "ARCH-BIZ": (2, 7),
}


def items(value):
    if isinstance(value, list):
        return value
    for key in ("items", "rows", "tranches", "reviews", "results"):
        if isinstance(value.get(key), list):
            return value[key]
    return []


def tranches_after():
    return {row.get("number"): row for row in items(load("13-tranches-list-after.json"))}


def reviews_after():
    return items(load("14-tranches-review-list-after.json"))


def review_row():
    t17 = tranches_after().get(17) or {}
    rid = t17.get("authorisation_review_id")
    for row in reviews_after():
        if row.get("id") == rid:
            return row
    return None


def check_t17act_1():
    review_out = load("12-tranches-review.json")
    if review_out.get("id") != TRANCHE16:
        bad(f"T17ACT.1 review output is tranche {review_out.get('id')!r}, not tranche 16")
    if review_out.get("state") != "closed":
        bad(f"T17ACT.1 tranche 16 state is {review_out.get('state')!r}, not closed")
    if not review_out.get("review_at"):
        bad("T17ACT.1 tranche 16 review_at is empty")

    by_num = tranches_after()
    t17 = by_num.get(17) or {}
    if t17.get("state") != "authorised":
        bad(f"T17ACT.1 tranche 17 state is {t17.get('state')!r}, not authorised")
    if not t17.get("authorised_at"):
        bad("T17ACT.1 tranche 17 authorised_at is empty")
    if not t17.get("authorisation_review_id"):
        bad("T17ACT.1 tranche 17 has no authorisation_review_id")
    if int(t17.get("version") or 0) < 2:
        bad("T17ACT.1 tranche 17 version did not advance on authorisation")
    if (by_num.get(16) or {}).get("state") != "closed":
        bad("T17ACT.1 tranche 16 does not read closed in the read-back")

    row = review_row()
    if row is None:
        bad("T17ACT.1 the review named by tranche 17's authorisation_review_id is not in tranches.review_list")
    else:
        if row.get("tranche_id") != TRANCHE16:
            bad("T17ACT.1 the authorisation review does not name tranche 16")
        if row.get("decision") != "continue":
            bad(f"T17ACT.1 review decision is {row.get('decision')!r}, not continue")
        if row.get("reviewed_by") != APPROVER:
            bad(f"T17ACT.1 review reviewed_by is {row.get('reviewed_by')!r}, not the designated approver")
        if row.get("document_id") != DOC:
            bad(f"T17ACT.1 review document is {row.get('document_id')!r}, not {DOC}")

    compose = load("02-documents-compose.json")
    if compose.get("id") != DOC or compose.get("category") != "tranche-review":
        bad("T17ACT.1 the composed review document id/category is not the tranche-review document")
    if compose.get("project_id") != P0 or compose.get("unit") != "tranche-16":
        bad("T17ACT.1 the composed review document is not on P0 / unit tranche-16")
    body = compose.get("body") or ""
    for heading in ("## Evidence", "## Benefit status", "## Risk and issue register", "## Decision"):
        if heading not in body:
            bad(f"T17ACT.1 the review document lacks the heading {heading!r}")

    publish = load("07-documents-publish.json")
    if publish.get("id") != DOC or publish.get("status") != "active" or not publish.get("publishable"):
        bad("T17ACT.1 the review document is not active and publishable after publish")
    if not publish.get("published_at"):
        bad("T17ACT.1 the review document has no published_at")

    req = load("10-approval-request-review.json")
    if req.get("gate") != "tranches.review":
        bad(f"T17ACT.1 approval gate is {req.get('gate')!r}, not tranches.review")
    if req.get("target") != f"tranche/{TRANCHE16}/review":
        bad(f"T17ACT.1 approval target is {req.get('target')!r}")
    if req.get("requested_by") == APPROVER:
        bad("T17ACT.1 the requester is the approver — the gate is not independent")
    decision = load("11-approval-decide-review.json")
    result = decision.get("result") or {}
    if decision.get("http_status") != 200 or result.get("status") != "approved":
        bad("T17ACT.1 the tranches.review gate is not approved by the designated approver")
    if result.get("id") != req.get("id"):
        bad("T17ACT.1 the decided approval is not the requested gate")

    # Refusal paths: an unapproved request and a self-approved request are refused in source.
    spine_mod = text("crates/actions/src/spine/mod.rs")
    for needle in ("tranche_review_not_approved", "tranche_review_document_required", "tranche_review_document_not_published"):
        if needle not in spine_mod:
            bad(f"T17ACT.1 source lacks the refusal {needle}")
    if "TrancheReviewEvidenceUnresolved" not in text("crates/store/src/spine.rs"):
        bad("T17ACT.1 source lacks the unresolved-evidence refusal")
    if "the requester cannot decide their own gate" not in text("crates/actions/tests/approval_standalone.rs"):
        bad("T17ACT.1 no test pins the requester-cannot-decide refusal")
    if "tranches.review" not in spine_mod:
        bad("T17ACT.1 source lacks the tranches.review action")

    if fail == 0:
        ok("T17ACT.1 tranche 17 authorised (authorised_at, authorisation_review_id) by the approved, distinct-approver "
           "tranches.review continue review of tranche 16; published tranche-review document; unapproved and "
           "self-approved requests refused")


def check_t17act_2():
    readback = load("17-wbs-projects-readback.json")
    projects = readback.get("projects") or []
    if len(projects) != 5:
        bad(f"T17ACT.2 read-back carries {len(projects)} projects, not 5")
    seen = {}
    for row in projects:
        seen[row.get("k")] = row
        if row.get("status") != "active":
            bad(f"T17ACT.2 {row.get('k')} status is {row.get('status')!r}, not active")
        if row.get("start_state") != "started":
            bad(f"T17ACT.2 {row.get('k')} start_state is {row.get('start_state')!r}, not started")
        if row.get("start_reason") is not None:
            bad(f"T17ACT.2 {row.get('k')} still carries start_reason {row.get('start_reason')!r}")
        if row.get("tranche_id") != TRANCHE17:
            bad(f"T17ACT.2 {row.get('k')} is not in tranche 17")
    for key, pid in PROJECTS.items():
        row = seen.get(key)
        if row is None:
            bad(f"T17ACT.2 read-back lacks {key}")
        elif row.get("id") != pid:
            bad(f"T17ACT.2 {key} id is {row.get('id')!r}, not {pid}")
        write = load(f"16-activate-{key}.json")
        project = write.get("project") or write
        if project.get("id") != pid or project.get("status") != "active":
            bad(f"T17ACT.2 {key} activate write output is not active for {pid}")

    # Activation before authorisation is refused by the start gate (source + tests).
    projects_rs = text("crates/actions/src/board/projects.rs")
    if "tranche_not_authorised" not in projects_rs:
        bad("T17ACT.2 source lacks the tranche_not_authorised refusal")
    if 'matches!(state.as_str(), "authorised" | "closed")' not in projects_rs:
        bad("T17ACT.2 the start gate does not read the tranche state")
    for path in ("crates/actions/tests/spine_gates.rs", "crates/actions/tests/write_path.rs"):
        if "tranche_not_authorised" not in text(path):
            bad(f"T17ACT.2 {path} carries no tranche_not_authorised refusal test")

    # The review was recorded before the activation read-back.
    row = review_row()
    if row is None or not row.get("reviewed_at") or not readback.get("read_at"):
        bad("T17ACT.2 cannot order the review against the activation read-back")
    else:
        reviewed = datetime.datetime.fromisoformat(row["reviewed_at"].replace("Z", "+00:00"))
        read_at = datetime.datetime.fromisoformat(readback["read_at"])
        if reviewed > read_at:
            bad("T17ACT.2 the activation read-back predates the authorising review")

    if fail == 0:
        ok("T17ACT.2 all five ARCH projects read active under authorised tranche 17 with no "
           "project_not_active reason; the pre-authorisation tranche_not_authorised refusal stays in source and tests")


def check_t17act_3():
    readback = load("17-wbs-projects-readback.json")
    projects = readback.get("projects") or []
    active = [row for row in projects if row.get("status") == "active" and row.get("tranche_id") == TRANCHE17]
    if len(active) != 5:
        bad(f"T17ACT.3 tranche 17 carries {len(active)} active projects, not 5")
    if readback.get("milestones") != 11:
        bad(f"T17ACT.3 milestones is {readback.get('milestones')!r}, not 11")
    if readback.get("work_packages") != 28:
        bad(f"T17ACT.3 work_packages is {readback.get('work_packages')!r}, not 28")
    if readback.get("unparented_work_packages") != 0:
        bad(f"T17ACT.3 unparented_work_packages is {readback.get('unparented_work_packages')!r}, not 0")
    by_project = {row.get("k"): (row.get("milestones"), row.get("work_packages"))
                  for row in readback.get("wbs_by_project") or []}
    if by_project != PLAN:
        bad(f"T17ACT.3 per-project WBS counts are {by_project!r}, not {PLAN!r}")
    t17 = tranches_after().get(17) or {}
    if t17.get("state") != "authorised":
        bad("T17ACT.3 tranche 17 does not read authorised after activation")

    if fail == 0:
        ok("T17ACT.3 tranche 17 still carries the same five active projects with 11 milestones and "
           "28 work packages, none lost, re-parented or unparented")


checks = {"T17ACT.1": check_t17act_1, "T17ACT.2": check_t17act_2, "T17ACT.3": check_t17act_3}
if only:
    if only not in checks:
        raise SystemExit(f"usage: {sys.argv[0]} [T17ACT.1|T17ACT.2|T17ACT.3] (got {only!r})")
    checks[only]()
else:
    for fn in checks.values():
        fn()

sys.exit(1 if fail else 0)
PY
