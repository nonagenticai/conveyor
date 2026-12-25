#!/usr/bin/env bash
# conveyor#3067 — CLOWN.T9.1–T9.4: the four T9 board/contracts P1 findings are delivered and
# carried by the open T9 unit #3067.
#
#   bash scripts/ci/tests/closure_t9_board_contracts.sh
#   bash scripts/ci/tests/closure_t9_board_contracts.sh CLOWN.T9.1
#
# Reads committed files only: no network, no clock, no database, no cargo compile. The Rust
# test targets named below run under preflight/CI; this harness proves the code guards, the
# regression tests and the open ledger carrier are in place.
#
# Exit codes: 0 pass, 1 check failed, 2 usage.
#
# @verify=CLOWN.T9.1 v1-p81-4 (draft Board with an empty charter): the ledger item is carried
#                 by OPEN T9 unit issue:3067; `decide_board_tx` refuses a stub board
#                 (`governance_body_stub_fields`, empty charter/authority/members/limits) and
#                 the regression test `a_draft_board_refuses_an_empty_charter` exists.
# @verify=CLOWN.T9.2 v1-p81-5 (untyped/unprojected artefacts and links): the ledger item is
#                 carried by OPEN T9 unit issue:3067; `architecture_artifacts_create` requires
#                 project_id and artifact_type_id, `link_artifacts_tx` requires same-project
#                 artefacts, and the regression tests exist.
# @verify=CLOWN.T9.3 v1-w2a-3 (profile adoption accepts any UUID): the ledger item is carried
#                 by OPEN T9 unit issue:3067; `adopt_profile_tx` validates the board decision
#                 with `approved_subject_board_decision_tx`, and
#                 `profile_adoption_refuses_an_unknown_board_decision` exists.
# @verify=CLOWN.T9.4 v1-w2a-4 (contracts_request can retire another project's contract): the
#                 ledger item is carried by OPEN T9 unit issue:3067; `request_contract_tx`
#                 refuses a cross-project supersede before writing, and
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
import json
import sys
from pathlib import Path

want = sys.argv[1]
ROOT = Path.cwd()
ERRORS = []

LEDGER = "docs/evidence/closure-open-items.json"
REGISTRY = "docs/design/data/issues.json"
OWNERS = "docs/evidence/closure-open-owners.json"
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


def carrier_state(number):
    for rel in (REGISTRY, OWNERS):
        try:
            data = json.loads((Path(ROOT) / rel).read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            continue
        for row in data.get("issues", []):
            if row.get("number") == number:
                return row
    return None


def check_carrier(finding):
    ledger = json.loads((Path(ROOT) / LEDGER).read_text(encoding="utf-8"))
    rows = [
        (review.get("review"), item)
        for review in ledger.get("reviews", [])
        for item in review.get("items", [])
        if finding in str(item.get("text", ""))
    ]
    if not rows:
        error(f"closure ledger carries no item naming {finding}")
        return
    for review, item in rows:
        carrier = str(item.get("carrier", ""))
        if carrier != "issue:3067":
            error(f"{review} :: {finding} carrier is {carrier!r}, expected issue:3067")
    row = carrier_state(3067)
    if row is None:
        error("issue 3067 is absent from the issue registry and owners supplement")
    else:
        if str(row.get("state", "")).strip().upper() != "OPEN":
            error(f"issue 3067 is {row.get('state')!r}, not OPEN")
        labels = {label.get("name") for label in row.get("labels", []) if isinstance(label, dict)}
        if "unit" not in labels:
            error(f"issue 3067 is not a unit issue: {sorted(labels)}")
        # Issue #3067 was opened under T9 and moved to tranche T17 with the tranche-17
        # relabel (measured 2026-12-22); either tranche label keeps it the same open carrier.
        if not ({"T9", "T17"} & labels):
            error(f"issue 3067 is labelled neither T9 nor T17: {sorted(labels)}")


def require(rel, needles):
    text = read(rel)
    for needle in needles:
        if needle not in text:
            error(f"{rel} lacks {needle!r}")


store = read(STORE)
actions = read(ACTIONS)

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
        "Some(project) if project != new.project_id",
        "the two-row chain can never straddle a project boundary",
    ])
    require(COMPLIANCE_TEST, [
        "async fn a_contract_request_cannot_retire_another_projects_contract",
        "@verify=ART.11",
        "a cross-project supersede was accepted",
    ])

if ERRORS:
    for message in ERRORS:
        print(f"FAIL: {message}")
    raise SystemExit(1)
# A no-argument (all) run still names every scenario, so scenario_attest can harvest one
# `ok: <@verify id>` line per scenario without an argument-invocation rewrite (#2472).
for sid in (("CLOWN.T9.1", "CLOWN.T9.2", "CLOWN.T9.3", "CLOWN.T9.4") if want == "all" else (want,)):
    print(f"ok: {sid} T9 board/contracts finding delivered and carried by open T9 issue 3067")
PY
then
  echo "closure_t9_board_contracts: FAIL" >&2
  exit 1
fi
