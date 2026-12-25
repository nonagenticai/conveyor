#!/usr/bin/env bash
# conveyor#3341 — RPUB.1–RPUB.2: `documents.request_publish` enforces the M8 strategy/brand
# publishability gate (`strategy::require_publishable_tx`) before any publish request is written;
# an unapproved claim or brand identity refuses with `claim_unapproved` /
# `brand_identity_unapproved` and writes no request or event, and a fully approved strategy set
# records its request.
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_request_publish_gate.sh RPUB.1
#   bash scripts/ci/tests/merqi_request_publish_gate.sh RPUB.2
#   bash scripts/ci/tests/merqi_request_publish_gate.sh        # both scenarios
#
# Reads committed source/test files only: no network, no clock, no database, no cargo compile.
# No local Rust compile is allowed (owner rule): the Rust tests
# `request_publish_refused_while_claim_or_identity_unapproved` and
# `request_publish_succeeds_when_approved` in crates/actions/tests/strategy_capability.rs run
# under preflight/CI; their runtime verdict is pending preflight. This harness proves the
# source-level facts (gate call placement, refusal codes, test bindings and assertions) and
# checks its own negative fixtures.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=RPUB.1 in `documents_request_publish` the gate call
#                 `crate::strategy::require_publishable_tx(&mut *tx, ctx.tenant, input.id, action)`
#                 runs after the document load and before `request_publish_tx` / any event;
#                 `require_publishable_tx` refuses 409 `claim_unapproved` and
#                 `brand_identity_unapproved`;
#                 `strategy_capability.rs::request_publish_refused_while_claim_or_identity_unapproved`
#                 covers both refusals and asserts publish request state and events unchanged.
# @verify=RPUB.2 `documents.request_publish` records the request and returns the updated document
#                 once every claim and the brand identity are approved;
#                 `strategy_capability.rs::request_publish_succeeds_when_approved` covers it.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import re
import sys
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
ERRORS = []

ACTION_REL = "crates/actions/src/documents/revisions.rs"
STRATEGY_REL = "crates/actions/src/strategy.rs"
TEST_REL = "crates/actions/tests/strategy_capability.rs"
GATE_CALL = (
    "crate::strategy::require_publishable_tx(&mut *tx, ctx.tenant, input.id, action).await?;"
)


def error(message):
    ERRORS.append(f"{tag} {message}")


def read(rel):
    try:
        return (ROOT / rel).read_text(encoding="utf-8")
    except OSError as exc:
        error(f"{rel} is unreadable: {exc}")
        return ""


def fn_body(src, name):
    match = re.search(rf"\b(?:async\s+)?fn\s+{re.escape(name)}\s*\(", src)
    if not match:
        return None
    start = src.find("{", match.end())
    if start < 0:
        return None
    depth = 1
    position = start + 1
    while position < len(src) and depth:
        if src[position] == "{":
            depth += 1
        elif src[position] == "}":
            depth -= 1
        position += 1
    return src[start + 1 : position - 1] if depth == 0 else None


def action_problems(body):
    """Problems with the `documents_request_publish` source body (pure, reusable for fixtures)."""
    if body is None:
        return ["documents_request_publish is absent"]
    problems = []
    load = body.find("get_document_tx(")
    gate = body.find(GATE_CALL)
    precond = body.find("require_precondition_with(")
    write = body.find("request_publish_tx(")
    event = body.find("emit_document_event(")
    if "already_published" not in body:
        problems.append("the already_published precondition is missing")
    if load < 0:
        problems.append("the document load (get_document_tx) is missing")
    if gate < 0:
        problems.append("crate::strategy::require_publishable_tx is not called")
    if precond < 0:
        problems.append("require_precondition_with is missing")
    if write < 0:
        problems.append("request_publish_tx is missing")
    if event < 0:
        problems.append("emit_document_event is missing")
    if load >= 0 and gate >= 0 and gate < load:
        problems.append("the gate runs before the document load")
    if gate >= 0 and write >= 0 and gate > write:
        problems.append("the gate runs after request_publish_tx (a refused write)")
    if gate >= 0 and event >= 0 and gate > event:
        problems.append("the gate runs after emit_document_event (a refused event)")
    if write >= 0 and event >= 0 and event < write:
        problems.append("emit_document_event runs before request_publish_tx")
    return problems


def rpub1_problems(body):
    if body is None:
        return ["request_publish_refused_while_claim_or_identity_unapproved is absent"]
    problems = []
    for needle, label in [
        ("documents.request_publish", "the action call"),
        ("documents.get", "the document state read"),
        ("claim_unapproved", "the claim_unapproved refusal assertion"),
        ("brand_identity_unapproved", "the brand_identity_unapproved refusal assertion"),
        ("publish_requested_at", "the publish_requested_at state assertion"),
        ("FROM event", "the event-table assertion"),
        ("events_after", "the unchanged-events assertion (claim)"),
        ("identity_events_after", "the unchanged-events assertion (identity)"),
        ("strategy.claim_add", "an unapproved claim fixture"),
        ("strategy.brand_identity_set", "an unapproved identity fixture"),
        ("assert_eq!(status, 409", "the 409 refusal assertion"),
    ]:
        if needle not in body:
            problems.append(f"lacks {label} ({needle!r})")
    return problems


def rpub2_problems(body):
    if body is None:
        return ["request_publish_succeeds_when_approved is absent"]
    problems = []
    for needle, label in [
        ("documents.request_publish", "the action call"),
        ("documents.get", "the document read-back"),
        ("assert_eq!(status, 200", "the 200 success assertion"),
        ("publish_requested_at", "the recorded publish request assertion"),
        ("document.publish_requested", "the publish-request event assertion"),
        ("strategy.claim.approve", "the claim approval fixture"),
        ("strategy.brand_identity.approve", "the identity approval fixture"),
    ]:
        if needle not in body:
            problems.append(f"lacks {label} ({needle!r})")
    return problems


action_src = read(ACTION_REL)
strategy_src = read(STRATEGY_REL)
test_src = read(TEST_REL)

action_body = fn_body(action_src, "documents_request_publish")
gate_body = fn_body(strategy_src, "require_publishable_tx")

# P1 — the gate call is in documents_request_publish after the load and before any write/event.
for problem in action_problems(action_body):
    error(f"{ACTION_REL}: {problem}")

# Negative fixtures: the placement checker must reject a missing, late or pre-load gate, and a
# dropped already_published precondition.
if action_body is not None:
    fixtures = [
        ("gate removed", action_body.replace(GATE_CALL, "")),
        ("already_published removed", action_body.replace("already_published", "placeholder")),
    ]
    late = action_body.replace(GATE_CALL, "")
    late_pos = late.find("emit_document_event(")
    if late_pos >= 0:
        late = late[:late_pos] + GATE_CALL + " " + late[late_pos:]
    fixtures.append(("gate after request_publish_tx", late))
    early = action_body.replace(GATE_CALL, "")
    early_pos = early.find("get_document_tx(")
    if early_pos >= 0:
        early = early[:early_pos] + GATE_CALL + " " + early[early_pos:]
    fixtures.append(("gate before the document load", early))
    for name, mutated in fixtures:
        if not action_problems(mutated):
            error(f"negative fixture not refused: {name}")

# The refusal codes come from require_publishable_tx itself.
if gate_body is None:
    error(f"{STRATEGY_REL}: require_publishable_tx is absent")
else:
    for needle in ('"claim_unapproved"', '"brand_identity_unapproved"', "409"):
        if needle not in gate_body:
            error(f"{STRATEGY_REL}: require_publishable_tx lacks {needle}")

# The Rust tests are bound with their @verify tags.
for verify in ("@verify=RPUB.1", "@verify=RPUB.2"):
    if verify not in test_src:
        error(f"{TEST_REL} lacks {verify}")

rpub1_body = fn_body(test_src, "request_publish_refused_while_claim_or_identity_unapproved")
rpub2_body = fn_body(test_src, "request_publish_succeeds_when_approved")

if tag == "RPUB.1":
    for problem in rpub1_problems(rpub1_body):
        error(f"{TEST_REL} RPUB.1: request_publish_refused_while_claim_or_identity_unapproved "
              f"{problem}")
    if rpub1_body is not None:
        fixtures = [
            ("action call removed", rpub1_body.replace("documents.request_publish", "removed")),
            ("claim refusal removed", rpub1_body.replace("claim_unapproved", "removed")),
            ("identity refusal removed", rpub1_body.replace("brand_identity_unapproved", "removed")),
        ]
        for name, mutated in fixtures:
            if not rpub1_problems(mutated):
                error(f"negative test fixture not refused: {name}")
    if ERRORS:
        for message in ERRORS:
            print(f"FAIL: {message}")
        sys.exit(1)
    print(
        "ok: RPUB.1 documents.request_publish calls require_publishable_tx after load and before "
        "request_publish_tx; claim_unapproved/brand_identity_unapproved refuse with no request "
        "or event; strategy_capability.rs covers it (Rust runtime pending preflight)"
    )

elif tag == "RPUB.2":
    for problem in rpub2_problems(rpub2_body):
        error(f"{TEST_REL} RPUB.2: request_publish_succeeds_when_approved {problem}")
    if rpub2_body is not None:
        fixtures = [
            ("action call removed", rpub2_body.replace("documents.request_publish", "removed")),
            ("event assertion removed", rpub2_body.replace("document.publish_requested", "removed")),
            (
                "success status changed",
                rpub2_body.replace("assert_eq!(status, 200", "assert_eq!(status, 409"),
            ),
        ]
        for name, mutated in fixtures:
            if not rpub2_problems(mutated):
                error(f"negative test fixture not refused: {name}")
    if ERRORS:
        for message in ERRORS:
            print(f"FAIL: {message}")
        sys.exit(1)
    print(
        "ok: RPUB.2 documents.request_publish records the request and returns the updated "
        "document once claims and brand identity are approved; strategy_capability.rs covers it "
        "(Rust runtime pending preflight)"
    )

else:
    print(f"FAIL: {tag} unknown scenario")
    sys.exit(2)
PY
  then
    fail=1
  fi
}

case "$scenario" in
  RPUB.1 | RPUB.2) run_check "$scenario" ;;
  "")
    run_check RPUB.1
    run_check RPUB.2
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_request_publish_gate.sh RPUB.1|RPUB.2" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "merqi_request_publish_gate: FAIL" >&2
  exit 1
fi
