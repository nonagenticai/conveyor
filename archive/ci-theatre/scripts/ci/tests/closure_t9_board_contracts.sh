#!/usr/bin/env bash
# conveyor#3067 — CLOWN.T9.1–T9.4: the four T9 board/contracts P1 findings are delivered, and
# the closure ledger records each one as delivered instead of pointing at the open unit #3067.
#
#   bash scripts/ci/tests/closure_t9_board_contracts.sh
#   bash scripts/ci/tests/closure_t9_board_contracts.sh CLOWN.T9.1
#
# Reads committed files only: no network, no clock, no database, no cargo compile. The Rust
# test targets named below run under preflight/CI; this harness proves the code guards, the
# regression tests and the ledger record are in place. A run with no argument also checks the
# ledger record of the two P2 findings of the same review (v1-p81-6, v1-w2a-6), and refuses
# broken copies of the ledger and the findings register.
#
# Exit codes: 0 pass, 1 check failed, 2 usage.
#
# @verify=CLOWN.T9.1 v1-p81-4 (draft Board with an empty charter): the ledger item is recorded
#                 as delivered with its commit and test; `decide_board_tx` refuses a stub board
#                 (`governance_body_stub_fields`, empty charter/authority/members/limits) and
#                 the regression test `a_draft_board_refuses_an_empty_charter` exists.
# @verify=CLOWN.T9.2 v1-p81-5 (untyped/unprojected artefacts and links): the ledger item is
#                 recorded as delivered with its commit and test; `architecture_artifacts_create` requires
#                 project_id and artifact_type_id, `link_artifacts_tx` requires same-project
#                 artefacts, and the regression tests exist.
# @verify=CLOWN.T9.3 v1-w2a-3 (profile adoption accepts any UUID): the ledger item is recorded
#                 as delivered with its commit and test; `adopt_profile_tx` validates the board decision
#                 with `approved_subject_board_decision_tx`, and
#                 `profile_adoption_refuses_an_unknown_board_decision` exists.
# @verify=CLOWN.T9.4 v1-w2a-4 (contracts_request can retire another project's contract): the
#                 ledger item is recorded as delivered with its commit and test; `request_contract_tx`
#                 refuses a supersede across projects, kinds or phases before writing, and
#                 `a_contract_request_cannot_retire_another_projects_contract` exists.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-all}"
case "$scenario" in
  all|CLOWN.T9.1|CLOWN.T9.2|CLOWN.T9.3|CLOWN.T9.4) ;;
  *)
    echo "usage: bash scripts/ci/tests/closure_t9_board_contracts.sh [CLOWN.T9.1|CLOWN.T9.2|CLOWN.T9.3|CLOWN.T9.4]" >&2
    exit 2
    ;;
esac

if ! python3 -I - "$scenario" <<'PY'
import copy
import json
import re
import sys
from pathlib import Path

want = sys.argv[1]
ROOT = Path.cwd()
ERRORS = []

LEDGER = "docs/evidence/closure-open-items.json"
FINDINGS = "docs/evidence/v1-conformance-findings.json"
STORE = "crates/store/src/architecture.rs"
ACTIONS = "crates/actions/src/architecture.rs"
ARTIFACTS_TEST = "crates/api/tests/architecture_artifacts.rs"
PHASES_TEST = "crates/api/tests/togaf_architecture_phases.rs"
CAPABILITY_TEST = "crates/api/tests/architecture_capability.rs"
COMPLIANCE_TEST = "crates/api/tests/architecture_compliance.rs"


def error(message):
    ERRORS.append(message)


def read(rel):
    try:
        return (Path(ROOT) / rel).read_text(encoding="utf-8")
    except OSError as exc:
        error(f"{rel} is unreadable: {exc}")
        return ""


def ledger_problems(ledger, findings, finding):
    """Why the ledger does not record `finding` as delivered; empty when it does.

    Every ledger item naming the finding must carry `historical:` text that names the finding,
    the commit and the test in the register's `resolved_by`, and that test must exist.
    """
    resolved = next(
        (row.get("resolved_by") or {} for row in findings.get("findings", [])
         if row.get("id") == finding),
        {},
    )
    commit, test = resolved.get("commit"), resolved.get("test")
    if not commit or not test:
        return [f"{finding} has no resolved_by commit and test in {FINDINGS}"]
    path, _, function = test.partition("::")
    problems = []
    source = Path(ROOT) / path
    if not source.is_file():
        problems.append(f"{finding}: the test file {path} does not exist")
    elif function and f"async fn {function}(" not in source.read_text(encoding="utf-8"):
        problems.append(f"{finding}: {path} has no test {function}")
    items = [
        (review.get("review"), str(item.get("carrier") or ""))
        for review in ledger.get("reviews", [])
        for item in review.get("items", [])
        if re.search(rf"{re.escape(finding)}(?!\d)", str(item.get("text", "")))
    ]
    if not items:
        problems.append(f"closure ledger carries no item naming {finding}")
    for review, carrier in items:
        if not carrier.startswith("historical:"):
            problems.append(f"{review} :: {finding} carrier is {carrier!r}, not a delivered record")
            continue
        for part in (finding, commit, test):
            if part not in carrier:
                problems.append(f"{review} :: {finding} carrier does not name {part}")
    return problems


def check_carrier(finding):
    ERRORS.extend(ledger_problems(LEDGER_DATA, FINDINGS_DATA, finding))


def check_refusals():
    """Broken copies of the ledger and the register must each be refused."""
    finding = "v1-p81-5"

    def items(ledger):
        return [item for review in ledger["reviews"] for item in review["items"]
                if finding in item["text"]]

    def register(findings):
        return next(row for row in findings["findings"] if row["id"] == finding)

    def reopen(ledger, _):
        items(ledger)[-1]["carrier"] = "issue:3067"

    def bare_reason(ledger, _):
        items(ledger)[0]["carrier"] = "historical:done"

    def unresolved(_, findings):
        del register(findings)["resolved_by"]

    def missing_test(_, findings):
        register(findings)["resolved_by"]["test"] += "_absent"

    def dropped(ledger, _):
        for review in ledger["reviews"]:
            review["items"] = [i for i in review["items"] if finding not in i["text"]]

    for mutate in (reopen, bare_reason, unresolved, missing_test, dropped):
        ledger, findings = copy.deepcopy(LEDGER_DATA), copy.deepcopy(FINDINGS_DATA)
        mutate(ledger, findings)
        if not ledger_problems(ledger, findings, finding):
            error(f"a broken copy passed: {mutate.__name__}")


def require(rel, needles):
    text = read(rel)
    for needle in needles:
        if needle not in text:
            error(f"{rel} lacks {needle!r}")


LEDGER_DATA = json.loads(read(LEDGER) or "{}")
FINDINGS_DATA = json.loads(read(FINDINGS) or "{}")

if want in ("all", "CLOWN.T9.1"):
    check_carrier("v1-p81-4")
    require(STORE, [
        "fn governance_body_stub_fields",
        "if !governance_body_stub_fields(&body).is_empty()",
        "a board decision cannot cite a stub board",
    ])
    require(PHASES_TEST, ["async fn a_draft_board_refuses_an_empty_charter", "@verify=ART.6"])
    require(ACTIONS, ["async fn architecture_board_decide", "store::architecture::decide_board_tx"])

if want in ("all", "CLOWN.T9.2"):
    check_carrier("v1-p81-5")
    require(ACTIONS, [
        "an artefact must name the project it belongs to",
        "an artefact must name its artifact_type",
    ])
    require(STORE, [
        "f.project_id = t.project_id",
        "both artefacts must belong to the same project of this tenant",
    ])
    require(ARTIFACTS_TEST, [
        "async fn a_link_across_projects_is_refused",
        "async fn an_unprojected_artefact_refuses_another_tenant",
        "@verify=ART.9",
    ])
    require("crates/actions/tests/architecture_artifact_type.rs",
            ["architecture_artifact_type_required"])

if want in ("all", "CLOWN.T9.3"):
    check_carrier("v1-w2a-3")
    require(STORE, [
        "pub async fn approved_subject_board_decision_tx",
        "pub async fn adopt_profile_tx",
        "approved_subject_board_decision_tx(",
        "real board decision about THIS profile",
    ])
    require(CAPABILITY_TEST, [
        "async fn profile_adoption_refuses_an_unknown_board_decision",
        "@verify=ART.10",
    ])

if want in ("all", "CLOWN.T9.4"):
    check_carrier("v1-w2a-4")
    require(STORE, [
        "a superseded contract must govern the same project as its replacement",
        "Some((project, _, _)) if project != new.project_id",
        "can never straddle a",
        "a superseded contract must have the same kind and phase as its replacement",
    ])
    require("crates/store/tests/architecture_board.rs", [
        "async fn a_supersede_across_kinds_or_phases_is_refused_and_writes_neither_row",
    ])
    require(COMPLIANCE_TEST, [
        "async fn a_contract_request_cannot_retire_another_projects_contract",
        "@verify=ART.11",
        "a cross-project supersede was accepted",
    ])

if want == "all":
    check_carrier("v1-p81-6")
    # The item also says the plan's systemic-finding test is absent; it exists now.
    require("crates/api/tests/togaf_h_change.rs",
            ["async fn a_systemic_finding_produces_a_kata_candidate"])
    check_carrier("v1-w2a-6")
    if not ERRORS:
        check_refusals()

if ERRORS:
    for message in ERRORS:
        print(f"FAIL: {message}")
    raise SystemExit(1)
# A no-argument (all) run still names every scenario, so scenario_attest can harvest one
# `ok: <@verify id>` line per scenario without an argument-invocation rewrite (#2472).
for sid in (("CLOWN.T9.1", "CLOWN.T9.2", "CLOWN.T9.3", "CLOWN.T9.4") if want == "all" else (want,)):
    print(f"ok: {sid} T9 board/contracts finding delivered and recorded in the closure ledger")
PY
then
  echo "closure_t9_board_contracts: FAIL" >&2
  exit 1
fi
