#!/usr/bin/env bash
# PROMPT-PARTS: the approved baseline and delivery contract against the four work packages.
# @verify=PPARC.4 the latest approved scope baseline lists all four packages, and the delivery contract is live and board-approved
#
# PPARC.4 judges the exported record in docs/design/data and fails when a row is missing. It uses the
# checks in scripts/verify-project.py; the baseline half is `scope_covers_open_packages`, whose
# own fixtures are test_ctr4.py (#4451). Until that check is merged, PPARC.4 fails and says so.
# A contract row names its project, not its packages, so the two are joined by project id.
#
# Usage: bash scripts/ci/tests/prompt_parts_scope.sh PPARC.4 [data dir]
#        bash scripts/ci/tests/prompt_parts_scope.sh --self-test
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

python3 -I - "$@" <<'PY'
import copy
import importlib.util
import json
import sys
import tempfile
from pathlib import Path

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("verify_project", "scripts/verify-project.py")
vp = importlib.util.module_from_spec(spec)
spec.loader.exec_module(vp)

KEY = "PROMPT-PARTS"
SCOPE = "scope_covers_open_packages"
PACKAGES = {
    "01a2c51a-6ce7-771b-a835-09de8b8d0e52": "architecture contract and scope baseline",
    "01a2c51a-8682-7b27-b4f2-bb70efcba4c2": "delivery-item standard",
    "01a2c51a-9ba6-7346-a13c-ebb99e7f7f00": "decision ladder",
    "01a2c51a-b3ce-70ff-9ce5-9627ad55d34f": "three interaction surfaces",
}


def judge(data, scope_check):
    """Every reason the record at `data` does not prove PPARC.4."""
    snapshot = vp.Snapshot(Path(data))
    if KEY not in snapshot.projects:
        return [f"the record has no project {KEY}"]
    project = snapshot.project(KEY)["id"]
    nodes = {
        row.get("id"): row
        for row in snapshot.msp.get("wbs_nodes") or []
        if row.get("project_id") == project and row.get("kind") == "work_package"
    }
    errors = [
        f"work package {identifier} ({name}) is missing or cancelled"
        for identifier, name in PACKAGES.items()
        if nodes.get(identifier, {}).get("status") in (None, "cancelled")
    ]
    if scope_check is None:
        errors.append(f"verify-project.py has no `{SCOPE}` check yet (#4451)")
    else:
        passed, detail = scope_check(snapshot, KEY, {})
        if not passed:
            errors.append(f"baseline: {detail}")
    passed, detail = vp.check_contract(snapshot, KEY, {})
    if not passed:
        errors.append(f"contract: {detail}")
    return errors


def self_test():
    good = {
        "programme": {"projects": [{"key": KEY, "id": "p", "status": "active"}]},
        "architecture": {"contracts": [{
            "id": "c", "project_id": "p", "kind": "delivery_contract", "status": "live",
            "approval_id": "a", "requested_by": "r", "approved_by": "b"}]},
        "work": {"approvals": [{
            "id": "a", "gate": "architecture_board", "status": "approved",
            "meta": {"subject_kind": "contract", "subject_id": "c"}}]},
        "msp": {
            "wbs_nodes": [{"id": i, "project_id": "p", "kind": "work_package", "status": "open", "title": t}
                          for i, t in PACKAGES.items()],
            "project_baselines": [{
                "id": "s", "project_id": "p", "kind": "scope", "approved_by": "b", "taken_by": "r",
                "taken_at": "2026-12-30T00:00:00+00:00",
                "snapshot": {"frozen": True, "wbs": [{"id": i} for i in PACKAGES]}}]},
        "artefacts": {},
        "manifest": {},
    }
    real = vp.CHECKS.get(SCOPE)

    def errors(change=None, check=real or (lambda *_: (True, "stand-in"))):
        record = copy.deepcopy(good)
        if change:
            change(record)
        with tempfile.TemporaryDirectory() as folder:
            data, docs = Path(folder, "data"), Path(folder, "docs")
            data.mkdir()
            docs.mkdir()
            for name, document in record.items():
                (data / f"{name}.json").write_text(json.dumps(document), encoding="utf-8")
            (docs / "outputs.js").write_text('{"outputs": []}', encoding="utf-8")
            return judge(data, check)

    def refused(label, needle, *args, **kwargs):
        found = errors(*args, **kwargs)
        assert len(found) == 1 and needle in found[0], f"{label}: {found}"

    contract = lambda r: r["architecture"]["contracts"][0]
    board = lambda r: r["work"]["approvals"][0]
    assert errors() == [], errors()
    refused("no project", "no project", lambda r: r["programme"].update(projects=[]))
    refused("a cancelled package", "missing or cancelled", lambda r: r["msp"]["wbs_nodes"][3].update(status="cancelled"))
    refused("no contract", "no live", lambda r: r["architecture"].update(contracts=[]))
    refused("a superseded contract", "no live", lambda r: contract(r).update(status="superseded"))
    refused("no board decision", "no approved board decision", lambda r: r["work"].update(approvals=[]))
    refused("another contract's decision", "no approved board decision", lambda r: board(r)["meta"].update(subject_id="x"))
    refused("a self-approved contract", "no approved board decision", lambda r: contract(r).update(approved_by="r"))
    refused("the scope check is not merged", "#4451", check=None)
    refused("an uncovered package", "baseline: gap", check=lambda *_: (False, "gap"))
    if real:
        refused("a package outside the baseline", "baseline:", lambda r: r["msp"]["project_baselines"][0]["snapshot"]["wbs"].pop())
        refused("no baseline", "baseline:", lambda r: r["msp"].update(project_baselines=[]))
    used = "the real" if real else "a stand-in for the"
    print(f"ok: self-test with {used} scope check")


args = sys.argv[1:]
if args == ["--self-test"]:
    self_test()
elif args and args[0] == "PPARC.4" and len(args) <= 2:
    problems = judge(args[1] if len(args) == 2 else "docs/design/data", vp.CHECKS.get(SCOPE))
    for problem in problems:
        print(f"FAIL: PPARC.4 {problem}")
    if problems:
        raise SystemExit(1)
    print("ok: PPARC.4")
else:
    print("usage: prompt_parts_scope.sh PPARC.4 [data dir] | --self-test", file=sys.stderr)
    raise SystemExit(2)
PY
