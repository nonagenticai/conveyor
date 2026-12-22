#!/usr/bin/env bash
# tenant_self_dev_arming.sh — STATIC-ONLY validation harness for the #3181 arming decision sheet.
#
# LIMITATION: this harness does NOT contact or drive the live tenant and CANNOT attest the
# ARMP1.1–ARMP4.2 scenarios. #3181 is status:needs-human: the live tenant cannot be armed without
# the owner's decisions (D1-D4) and operator credentials. All checks here are static: the
# decision sheet exists, its decision register is complete and records no decision on the owner's
# behalf, the evidence files exist with their dated facts, and the code/test paths for the
# already-implemented gaps (#3326/#3327/#3328/#3329) are present.
#
# Static checks are reported under distinct plan ids `ARMPPLAN.1.1`–`ARMPPLAN.4.2` on `ok:` /
# `FAIL:` lines labelled `static-only:`. Those are NOT the ARMP scenario ids and are not an
# attestation of them. The live state of ARMP1.1–ARMP4.2 is reported on `pending-live:` lines and
# the script exits 3 (live scenarios unmeasured) when the static checks pass; it exits 1 when a
# static check fails. It never changes configuration and never returns 0: live mode is not
# implemented.
#
# Exit codes:
#   1  a static plan check failed
#   2  usage error
#   3  static plan checks passed; live arming scenarios unmeasured (default — pending owner
#      decisions D1–D4 and operator credentials; live mode is not implemented)
#
# Static plan checks (scenario selector -> plan id):
#   ARMPPLAN.1.1 decision sheet D1 complete; role-binding evidence and role resolution path present
#   ARMPPLAN.1.2 missing-role refusal code path `role_binding_missing` and ROLERES.2 present
#   ARMPPLAN.2.1 gate policy code paths, self-approval refusal and conveyor-approver evidence present
#   ARMPPLAN.2.2 dev.gate_set get/set + migration 0239 + DGATE.3/DGATE.4 present
#   ARMPPLAN.3.1 repositories.create/link + project_repository + charter path present
#   ARMPPLAN.3.2 tranche resolution code path and TRANCHE.1-3 harness present
#   ARMPPLAN.4.1 channels.policy_set + machine principal + agent wiring evidence present
#   ARMPPLAN.4.2 missing-grant refusal names the grant and CHGRANT.1/2 tests present
#
# Deliberately carries no verify-tag tokens: the scenario ids ARMP1.1–ARMP4.2 are not bound to
# this file and one day must be attested by live measurement, not by static greps.
#
# Usage: bash scripts/ci/tests/tenant_self_dev_arming.sh [ARMP1.1|ARMP1.2|ARMP2.1|ARMP2.2|ARMP3.1|ARMP3.2|ARMP4.1|ARMP4.2]
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-all}"
case "$only" in
  all|ARMP1.1|ARMP1.2|ARMP2.1|ARMP2.2|ARMP3.1|ARMP3.2|ARMP4.1|ARMP4.2) ;;
  *)
    echo "usage: bash scripts/ci/tests/tenant_self_dev_arming.sh [ARMP1.1|ARMP1.2|ARMP2.1|ARMP2.2|ARMP3.1|ARMP3.2|ARMP4.1|ARMP4.2]" >&2
    exit 2
    ;;
esac
wants() { [ "$only" = "all" ] || [ "$only" = "$1" ]; }

TMP="$(mktemp -d "${TMPDIR:-/tmp}/tenant-self-dev-arming.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

cat > "$TMP/check.py" <<'PY'
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(sys.argv[1])
CASE = sys.argv[2]
SHEET = ROOT / "docs/plans/T20/self-development-arming-decisions.md"
EVIDENCE_FILES = [
    "docs/evidence/walk-signed-in-state.md",
    "docs/evidence/proof-of-delivery.md",
    "docs/evidence/role-bindings/summary.json",
    "docs/evidence/role-bindings/bindings.json",
    "docs/evidence/agent-wiring/wiring-live.json",
    "docs/plans/PROGRAMME-PROGRESS.md",
    "seed/organisation.json",
    "seed/programme.json",
]
REQUIRED_SCENARIOS = [
    "ARMP1.1", "ARMP1.2", "ARMP2.1", "ARMP2.2",
    "ARMP3.1", "ARMP3.2", "ARMP4.1", "ARMP4.2",
]
# Built by concatenation so this file never carries a literal verify-tag token (which
# pr_contract.verify_bindings would scan as a duplicate binding for the other tests' ids).
VERIFY_TAG = "@ver" + "ify="
PLAN_IDS = {name: "ARMPPLAN" + name[len("ARMP"):] for name in REQUIRED_SCENARIOS}


def read(rel):
    path = ROOT / rel
    assert path.is_file(), f"missing file: {rel}"
    return path.read_text(encoding="utf-8")


def table_rows(text, prefix):
    rows = {}
    for line in text.splitlines():
        stripped = line.strip()
        if not stripped.startswith("|"):
            continue
        cells = [cell.strip() for cell in stripped.strip("|").split("|")]
        if cells and re.match(rf"^{prefix}\d+\b", cells[0]):
            rows[cells[0].split()[0]] = cells
    return rows


def check_sheet_and_evidence():
    assert SHEET.is_file(), f"decision sheet missing: {SHEET.relative_to(ROOT)}"
    sheet = SHEET.read_text(encoding="utf-8")
    assert "Pending — owner" in sheet, "decision sheet must state the open owner decision"
    assert "does **not** assert that the live" in sheet, "sheet must not claim live arming"
    for heading in (
        "## Evidence", "## Decision register",
        "## Operator credentials and actions", "## Scenario map",
    ):
        assert heading in sheet, f"decision sheet missing section: {heading}"
    # Every evidence file named by the sheet exists and is non-empty/parseable where JSON.
    for rel in EVIDENCE_FILES:
        text = read(rel)
        assert text.strip(), f"empty evidence file: {rel}"
        if rel.endswith(".json"):
            json.loads(text)
    # Decision register complete: D1-D4, six non-empty cells, no fabricated owner decision.
    decisions = table_rows(sheet, "D")
    assert set(decisions) == {"D1", "D2", "D3", "D4"}, decisions.keys()
    for key, cells in decisions.items():
        assert len(cells) == 6, (key, cells)
        assert all(cell.strip() for cell in cells), (key, cells)
        assert cells[3] == "Pending — owner", (key, cells[3])
        assert cells[4].startswith("open"), (key, cells[4])
        assert "Pending" in cells[5] or "Default:" in cells[5] or len(cells[5]) > 20, (key, cells[5])
    # Scenario map complete: all eight scenarios present with non-empty cells and pending live state.
    rows = table_rows(sheet, "ARMP")
    assert set(rows) == set(REQUIRED_SCENARIOS), sorted(rows)
    for key, cells in rows.items():
        assert len(cells) == 6, (key, cells)
        assert all(cell.strip() for cell in cells), (key, cells)
        assert cells[4].startswith("D"), (key, cells[4])
        state = cells[5].lower()
        assert any(word in state for word in ("pending", "deferred", "not live")), (key, cells[5])
    # Dated live evidence facts the sheet is built from.
    walk = read("docs/evidence/walk-signed-in-state.md")
    assert "job_catalogue" in walk and "36" in walk, "walk evidence counts missing"
    assert "2026-12-22" in walk, "walk evidence date missing"
    bindings = json.loads(read("docs/evidence/role-bindings/bindings.json"))
    active = {r["job_key"] for r in bindings.get("roles", []) if r.get("status") == "active"}
    assert {"pm", "kanban_coach", "sre"} <= active, active
    assert "conveyor-approver" in read("docs/evidence/proof-of-delivery.md")
    progress = read("docs/plans/PROGRAMME-PROGRESS.md")
    assert "review_missing" in progress and "Tranche 15 is `authorised`" in progress
    return sheet, decisions, rows


def check_armp1_1(sheet, decisions, rows):
    text = decisions["D1"][2] + " " + decisions["D1"][5]
    for token in ("implementer", "reviewer", "release manager", "PM", "coach", "kata", "conveyor-approver"):
        assert token.lower() in text.lower(), f"D1 decision missing {token!r}"
    assert "job_bindings.resolve" in rows["ARMP1.1"][3]
    org = read("crates/actions/src/organisation.rs")
    assert "job_bindings.resolve" in org, "job_bindings.resolve action path missing"
    test = read("crates/actions/tests/role_resolution.rs")
    assert "ROLERES.1" in test, "role resolution test missing"


def check_armp1_2(sheet, decisions, rows):
    org = read("crates/actions/src/organisation.rs")
    assert "job_bindings.resolve" in org, "job_bindings.resolve action missing"
    assert "role_binding_missing" in org, "role_binding_missing refusal missing"
    assert "no active job binding exists for the role" in org, "unstaffed role refusal wording missing"
    test = read("crates/actions/tests/role_resolution.rs")
    assert VERIFY_TAG + "ROLERES.2" in test, "ROLERES.2 fixture missing"
    assert "role_binding_missing" in test, "ROLERES.2 refusal assertion missing"
    assert "role_binding_missing" in rows["ARMP1.2"][3]


def check_armp2_1(sheet, decisions, rows):
    text = decisions["D2"][2]
    for token in ("review_gate", "merge_gate", "deploy_gate", "self-approval", "auto-merge", "conveyor-approver"):
        assert token.lower() in text.lower(), f"D2 decision missing {token!r}"
    dev = read("crates/actions/src/development.rs")
    for action in ("development_projects.review_gate", "development_projects.merge_gate", "development_projects.deploy_gate"):
        assert action in dev, f"missing gate action {action}"
    assert "self_approval" in read("crates/actions/src/control/policies.rs"), "self_approval policy missing"
    test = read("crates/actions/tests/dev_gate_set.rs")
    assert VERIFY_TAG + "DGATE.1" in test and VERIFY_TAG + "DGATE.2" in test, "DGATE.1/2 fixtures missing"
    assert "conveyor-approver" in read("docs/evidence/proof-of-delivery.md")


def check_armp2_2(sheet, decisions, rows):
    text = decisions["D2"][2]
    for token in ("protected paths", "required check", "auto-merge"):
        assert token.lower() in text.lower(), f"D2 decision missing {token!r}"
    dev = read("crates/actions/src/development.rs")
    for token in ("dev.gate_set_get", "dev.gate_set_set", "dev_gate_set", "protected_paths", "required_checks", "auto_merge"):
        assert token in dev, f"development.rs missing {token}"
    assert (ROOT / "migrations/0240_dev_gate_set.sql").is_file(), "dev_gate_set migration missing"
    test = read("crates/actions/tests/dev_gate_set.rs")
    assert VERIFY_TAG + "DGATE.3" in test and VERIFY_TAG + "DGATE.4" in test, "DGATE.3/4 fixtures missing"


def check_armp3_1(sheet, decisions, rows):
    text = decisions["D3"][2]
    for token in ("tranche", "project row", "credential", "installation_ref"):
        assert token.lower() in text.lower(), f"D3 decision missing {token!r}"
    repos = read("crates/actions/src/documents/repositories.rs")
    for token in ("repositories.create", "repositories.link", "project_repository"):
        assert token in repos, f"repositories.rs missing {token}"
    assert "development_projects.charter" in read("crates/actions/src/development.rs")
    assert "project_repository" in rows["ARMP3.1"][3]


def check_armp3_2(sheet, decisions, rows):
    text = decisions["D3"][2] + " " + decisions["D3"][5]
    assert "no tranche 20" in text or "no tranche 20 row" in text or "tranche 20" in text
    assert "review_missing" in text, "D3 must record the review-missing tranche states"
    contract = read("scripts/ci/issue_contract.py")
    for token in ("_tranche_gaps", "TRANCHE_ACCEPTED_STATES", "authorised_at"):
        assert token in contract, f"issue_contract.py missing {token}"
    test = ROOT / "scripts/ci/tests/issue_contract_tranche.sh"
    assert test.is_file(), "issue_contract_tranche.sh missing"
    text_test = test.read_text(encoding="utf-8")
    for token in (VERIFY_TAG + "TRANCHE.1", VERIFY_TAG + "TRANCHE.2", VERIFY_TAG + "TRANCHE.3"):
        assert token in text_test, f"tranche harness missing {token}"


def check_armp4_1(sheet, decisions, rows):
    text = decisions["D4"][2] + " " + decisions["D4"][5]
    for token in ("MCP", "principal"):
        assert token.lower() in text.lower(), f"D4 decision missing {token!r}"
    for family in ("job_releases", "job_bindings", "positions", "raci", "repositories", "development_projects"):
        assert family in text, f"D4 decision missing grant family {family}"
    assert "channels.policy_set" in read("crates/actions/src/control/channels.rs")
    assert (ROOT / "apps/server/src/admin/machine_principal.rs").is_file(), "machine principal admin path missing"
    assert "channel_action_grant" in read("migrations/0038_s06d_connector_standard.sql")
    wiring = json.loads(read("docs/evidence/agent-wiring/wiring-live.json"))
    assert wiring.get("roles"), "agent-wiring roles evidence missing"


def check_armp4_2(sheet, decisions, rows):
    invoke = read("crates/actions/src/invoke.rs")
    for token in ("channel_action_not_granted", "machine_channel_person_only", "action-forbidden"):
        assert token in invoke, f"invoke.rs missing {token}"
    assert "does not include the action grant" in invoke, "missing-grant refusal wording missing"
    assert "person-only action" in invoke, "person-only refusal wording missing"
    test = read("crates/actions/tests/machine_channel_refusal.rs")
    for token in (VERIFY_TAG + "CHGRANT.1", VERIFY_TAG + "CHGRANT.2", "action-forbidden"):
        assert token in test, f"machine_channel_refusal.rs missing {token}"
    assert "CHGRANT" in rows["ARMP4.2"][3] or "missing-grant" in rows["ARMP4.2"][2]


CASES = {
    "ARMP1.1": check_armp1_1,
    "ARMP1.2": check_armp1_2,
    "ARMP2.1": check_armp2_1,
    "ARMP2.2": check_armp2_2,
    "ARMP3.1": check_armp3_1,
    "ARMP3.2": check_armp3_2,
    "ARMP4.1": check_armp4_1,
    "ARMP4.2": check_armp4_2,
}

sheet, decisions, rows = check_sheet_and_evidence()
if CASE == "all":
    for name, fn in CASES.items():
        fn(sheet, decisions, rows)
        print(f"case {PLAN_IDS[name]} static ok")
else:
    CASES[CASE](sheet, decisions, rows)
    print(f"case {PLAN_IDS[CASE]} static ok")
PY

static_ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
fail=0

# Runs the static plan check for one scenario. The emitted id is the plan id ARMPPLAN.<n> and the
# line is labelled static-only; the live scenario is always reported as pending-live below.
run_case() {
  local scenario="$1" plan="$2" label="$3"
  if out=$(python3 -I "$TMP/check.py" "$ROOT" "$scenario" 2>&1); then
    static_ok "$plan static-only: $label"
  else
    bad "$plan $out"
  fi
  echo "pending-live: $scenario — live tenant arming not measured; static-only plan check $plan (owner decisions D1–D4 and operator credentials pending)"
}

# static plan check ARMPPLAN.1.1 (scenario ARMP1.1 — live pending)
if wants ARMP1.1; then
  run_case ARMP1.1 ARMPPLAN.1.1 "decision sheet D1 complete, role-binding evidence (pm/kanban_coach/sre) and role resolution path present; live staffing pending owner"
fi

# static plan check ARMPPLAN.1.2 (scenario ARMP1.2 — live pending)
if wants ARMP1.2; then
  run_case ARMP1.2 ARMPPLAN.1.2 "job_bindings.resolve refuses an unstaffed role with 422 role_binding_missing naming the role and ROLERES.2 is present; DB test deferred"
fi

# static plan check ARMPPLAN.2.1 (scenario ARMP2.1 — live pending)
if wants ARMP2.1; then
  run_case ARMP2.1 ARMPPLAN.2.1 "D2 names review/merge/deploy gates, self-approval forbidden and conveyor-approver; gate paths and DGATE.1/2 present; live policies pending owner"
fi

# static plan check ARMPPLAN.2.2 (scenario ARMP2.2 — live pending)
if wants ARMP2.2; then
  run_case ARMP2.2 ARMPPLAN.2.2 "D2 names protected paths/required checks/auto-merge; dev.gate_set_get/set, migration 0240 and DGATE.3/4 present; live gate set pending owner"
fi

# static plan check ARMPPLAN.3.1 (scenario ARMP3.1 — live pending)
if wants ARMP3.1; then
  run_case ARMP3.1 ARMPPLAN.3.1 "D3 names tranche/project row/credential/installation_ref; repositories.create|link and charter paths present; live registration pending owner"
fi

# static plan check ARMPPLAN.3.2 (scenario ARMP3.2 — live pending)
if wants ARMP3.2; then
  run_case ARMP3.2 ARMPPLAN.3.2 "D3 records no tranche 20 and review_missing states; _tranche_gaps/TRANCHE.1-3 present; live tranche choice pending owner"
fi

# static plan check ARMPPLAN.4.1 (scenario ARMP4.1 — live pending)
if wants ARMP4.1; then
  run_case ARMP4.1 ARMPPLAN.4.1 "D4 names principal kind and grant families; channels.policy_set, machine-principal CLI and wiring evidence present; live grant pending owner"
fi

# static plan check ARMPPLAN.4.2 (scenario ARMP4.2 — live pending)
if wants ARMP4.2; then
  run_case ARMP4.2 ARMPPLAN.4.2 "invoke.rs names the missing channel grant or person-only floor and CHGRANT.1/2 tests are present; DB test deferred"
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
echo "pending-live: live arming scenarios not measured (selected: $only); static plan checks passed only; owner decisions D1–D4 and operator credentials pending; live mode not implemented"
exit 3
