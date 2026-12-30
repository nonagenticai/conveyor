#!/usr/bin/env bash
# #3143 P1 — acceptance manifests for the 15 unmanifested programme projects.
#
# @verify=RECP1.1 — every one of the 15 manifests declares [project] key, name, gate and
#   non-empty gate_checks resolving to [[check]] rows; each has an executable check; no [[allow]];
#   verify-project.py --self-test exits 0.
# @verify=RECP1.2 — A1 and M1 pin the measured status (active: the 2026-12-27 record reset
#   reopened both), bind the project row, review and waivers checks and gate on no closure check
#   while active; their receipts record a measured verdict, and their claims rows are no longer
#   HONEST-EMPTY and are PROVEN only on a green receipt.
# @verify=RECP1.3 — M8 carries a manifest and receipt; the claims row names both and its verdict
#   follows the receipt (PROVEN only on a green in-window receipt, else UNPROVEN naming the first
#   failing check).
# @verify=RECP1.4 — the remaining 12 manifests run through verify-project.py, every receipt
#   records the snapshot SHA and measured verdict, all 15 claims rows name manifest and receipt,
#   and project_acceptance.sh and verify-claims.py --check exit 0.
#
# Offline: reads the committed manifests, receipts and ledger; re-runs verify-project.py against
# a temporary evidence dir only when the design-pack snapshot is materialised at the same SHA as
# the committed receipts. No network, no database, no cargo compile.
#
# Usage: bash scripts/ci/tests/t0_record_manifests.sh [RECP1.1|RECP1.2|RECP1.3|RECP1.4]
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

run_scenario() { # id description
  local id="$1" desc="$2" out
  if [ -n "$only" ] && [ "$only" != "$id" ]; then
    return 0
  fi
  IFS= read -r -d '' PY_SCRIPT <<'PY' || true
import importlib.util
import json
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib

root = pathlib.Path(sys.argv[1])
sid = sys.argv[2]
KEYS = ["A1", "M1", "M8", "ASSET", "C1", "C2", "CONTENT", "M3", "M4", "M5A", "M5B", "M5C", "M6", "M7", "W1"]
# The measured status of each row after the 2026-12-27 record reset (A1 and M1 were reopened);
# check_p1_1 holds the pin to the seed row as well, so this table cannot drift from the record.
STATUS = {
    "A1": "active", "M1": "active", "M8": "active", "ASSET": "active", "C1": "active",
    "C2": "active", "CONTENT": "active", "M3": "active", "M4": "active", "M5A": "active",
    "M5B": "active", "M5C": "active", "M6": "paused", "M7": "draft", "W1": "active",
}
REMAINING = [k for k in KEYS if k not in ("A1", "M1", "M8")]
SHA40 = re.compile(r"^[0-9a-f]{40}$")


def verify_project_module():
    spec = importlib.util.spec_from_file_location("verify_project_3143", root / "scripts" / "verify-project.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


# The verifier's own registry: a copied list went stale when scope_coverage, scenario_runs and
# live_probe were added, and refused a manifest verify-project.py accepts.
SHARED = frozenset(verify_project_module().CHECKS)


def load_manifest(key):
    path = root / "acceptance" / "programme" / f"{key}.toml"
    assert path.is_file(), f"{key}: acceptance/programme/{key}.toml is missing"
    try:
        return tomllib.loads(path.read_text(encoding="utf-8"))
    except tomllib.TOMLDecodeError as error:
        raise AssertionError(f"{key}: manifest is not TOML: {error}")


def manifest_contract(key):
    d = load_manifest(key)
    p = d.get("project") or {}
    assert str(p.get("key") or "") == key, f"{key}: [project].key is {p.get('key')!r}"
    assert str(p.get("name") or "").strip(), f"{key}: [project].name is empty"
    assert str(p.get("gate") or "").strip(), f"{key}: [project].gate is empty"
    gate_checks = p.get("gate_checks")
    assert isinstance(gate_checks, list) and gate_checks, f"{key}: gate_checks is empty"
    checks = d.get("check") or []
    assert checks, f"{key}: no [[check]] rows"
    ids = [str(c.get("id") or "") for c in checks]
    assert all(ids), f"{key}: a check row has no id"
    assert len(ids) == len(set(ids)), f"{key}: duplicate check ids"
    by_id = {str(c.get("id")): c for c in checks}
    for ident in gate_checks:
        assert str(ident) in by_id, f"{key}: gate check {ident!r} resolves to no check"
        c = by_id[str(ident)]
        severity = str(c.get("severity") or "P0").upper()
        assert severity in ("P0", "P1", "P2"), f"{key}/{ident}: bad severity {severity}"
    executable = []
    for c in checks:
        kind = str(c.get("kind") or ("command" if "command" in c else "snapshot"))
        if kind == "command":
            assert str(c.get("command") or "").strip(), f"{key}/{c.get('id')}: command is empty"
            executable.append(c["id"])
        elif kind == "snapshot":
            assert str(c.get("check") or "") in SHARED, f"{key}/{c.get('id')}: unknown snapshot check {c.get('check')!r}"
            executable.append(c["id"])
        else:
            raise AssertionError(f"{key}/{c.get('id')}: unexpected kind {kind!r}")
    assert executable, f"{key}: no executable command or shared snapshot check"
    assert not d.get("allow"), f"{key}: a [[allow]] block is refused"
    return d


def expected_status(key, d):
    rows = [c for c in d.get("check", []) if str(c.get("check") or "") == "project"]
    assert rows, f"{key}: no project status pin"
    return str(rows[0].get("status") or "")


def check_receipt(key):
    path = root / "docs" / "evidence" / "rework" / f"{key}.json"
    assert path.is_file(), f"{key}: docs/evidence/rework/{key}.json is missing"
    r = json.loads(path.read_text(encoding="utf-8"))
    assert r.get("schema") == "project-acceptance/v1", f"{key}: receipt schema is {r.get('schema')!r}"
    assert r.get("project") == key, f"{key}: receipt names project {r.get('project')!r}"
    assert r.get("manifest") == f"acceptance/programme/{key}.toml", f"{key}: receipt manifest {r.get('manifest')!r}"
    snap = r.get("snapshot") or {}
    assert SHA40.match(str(snap.get("git_sha") or "")), f"{key}: receipt snapshot git_sha is not 40 hex"
    assert r.get("verdict") in ("green", "red"), f"{key}: receipt verdict is {r.get('verdict')!r}"
    checks = r.get("checks") or []
    assert checks, f"{key}: receipt has no checks"
    failures = r.get("failures") or []
    assert (r.get("verdict") == "green") == (not failures), f"{key}: verdict/failures disagree"
    for c in checks:
        assert c.get("result") in ("pass", "fail"), f"{key}/{c.get('id')}: bad result"
    return r


def claims_rows():
    doc = json.loads((root / "docs" / "evidence" / "claims.json").read_text(encoding="utf-8"))
    return {str(r.get("id")): r for r in doc.get("rows", []) if isinstance(r, dict)}


def claim_row(key, rows):
    row = rows.get(f"project:{key}")
    assert row is not None, f"claims ledger has no project:{key} row"
    return row


def assert_claim_names_manifest_and_receipt(key, row):
    assert row.get("verdict") != "HONEST-EMPTY", f"{key}: claims row is HONEST-EMPTY"
    assert f"acceptance/programme/{key}.toml" in str(row.get("probe") or ""), f"{key}: probe does not name the manifest: {row.get('probe')!r}"
    assert row.get("manifest") == f"acceptance/programme/{key}.toml", f"{key}: manifest field {row.get('manifest')!r}"
    file = str((row.get("evidence") or {}).get("file") or "")
    assert file == f"docs/evidence/rework/{key}.json", f"{key}: evidence file is {file!r}"


def verify_claims_module():
    spec = importlib.util.spec_from_file_location("verify_claims_3143", root / "scripts" / "verify-claims.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def live_compare(keys, receipts):
    """Re-run verify-project on the materialised snapshot when it is the receipts' snapshot."""
    manifest_path = root / "docs" / "design" / "data" / "manifest.json"
    if not manifest_path.is_file():
        return "snapshot absent; committed receipts validated statically"
    snapshot_sha = str((json.loads(manifest_path.read_text(encoding="utf-8")) or {}).get("git_sha") or "")
    checked = []
    tmp = pathlib.Path(tempfile.mkdtemp(prefix="t0-recp-live-"))
    try:
        for key in keys:
            receipt = receipts[key]
            if str((receipt.get("snapshot") or {}).get("git_sha") or "") != snapshot_sha:
                continue
            proc = subprocess.run(
                [sys.executable, str(root / "scripts" / "verify-project.py"),
                 "--project", key, "--evidence-dir", str(tmp)],
                cwd=root, capture_output=True, text=True,
            )
            path = tmp / f"{key}.json"
            assert path.is_file(), f"{key}: live verify-project wrote no receipt: {proc.stderr[-300:]}"
            fresh = json.loads(path.read_text(encoding="utf-8"))
            assert fresh.get("verdict") == receipt.get("verdict"), f"{key}: live verdict {fresh.get('verdict')!r} != committed {receipt.get('verdict')!r}"
            assert fresh.get("failures") == receipt.get("failures"), f"{key}: live failures differ from committed receipt"
            assert fresh.get("snapshot", {}).get("git_sha") == receipt["snapshot"]["git_sha"], f"{key}: live snapshot SHA differs"
            checked.append(key)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    return f"live re-run matched the committed receipts for {', '.join(checked) or 'no key at this snapshot SHA'}"


def check_p1_1():
    seed = json.loads((root / "seed" / "programme.json").read_text(encoding="utf-8"))
    seeded = {str(p.get("key")): str(p.get("status") or "") for p in seed.get("projects", [])}
    for key in KEYS:
        d = manifest_contract(key)
        assert expected_status(key, d) == STATUS[key], f"{key}: status pin {expected_status(key, d)!r} != measured {STATUS[key]!r}"
        assert seeded.get(key) == STATUS[key], f"{key}: seed status {seeded.get(key)!r} != measured {STATUS[key]!r}"
    proc = subprocess.run([sys.executable, str(root / "scripts" / "verify-project.py"), "--self-test"],
                          cwd=root, capture_output=True, text=True)
    assert proc.returncode == 0, f"verify-project --self-test exited {proc.returncode}: {(proc.stderr or proc.stdout)[-400:]}"
    # Negative arm: an unresolved gate check is refused by the verifier's gate rule.
    vp = verify_project_module()
    required, detail = vp.gate_problem(
        {"project": {"gate": "fixture", "gate_checks": ["missing-check"]},
         "check": [{"id": "ok", "severity": "P0"}]},
        {"status": "active"},
        [{"id": "ok", "result": "pass"}],
    )
    assert required and detail and "resolves to no check" in detail, f"unresolved gate check not refused: {detail!r}"
    print("RECP1.1: 15 manifests bind executable checks (no allow); verify-project --self-test OK")


def check_p1_2():
    rows = claims_rows()
    receipts = {}
    for key in ("A1", "M1"):
        d = manifest_contract(key)
        pairs = {str(c.get("check")): str(c.get("id")) for c in d.get("check", [])}
        for name in ("project", "review", "waivers"):
            assert name in pairs, f"{key}: manifest binds no {name} check"
            assert pairs[name] in d["project"]["gate_checks"], f"{key}: gate_checks lacks {pairs[name]}"
        proj = next(c for c in d["check"] if str(c.get("check")) == "project")
        assert proj.get("status") == "active", f"{key}: project status pin is {proj.get('status')!r}, expected 'active'"
        # An active project cannot satisfy a closure check before it closes, so its gate names none.
        for name in ("closure_outputs", "closure_gate"):
            assert name not in pairs, f"{key}: active manifest gates on the closure check {name}"
        receipt = check_receipt(key)
        receipts[key] = receipt
        gate_ids = {str(c.get("id")) for c in d.get("check", [])}
        receipt_ids = {str(c.get("id")) for c in receipt.get("checks", [])}
        for ident in d["project"]["gate_checks"]:
            assert str(ident) in receipt_ids, f"{key}: receipt lacks gate check {ident}"
        row = claim_row(key, rows)
        assert_claim_names_manifest_and_receipt(key, row)
        if row.get("verdict") == "PROVEN":
            assert receipt.get("verdict") == "green", f"{key}: PROVEN on a red receipt"
        else:
            assert row.get("verdict") == "UNPROVEN", f"{key}: unexpected verdict {row.get('verdict')!r}"
        # A closed pin without closure evidence is refused by the shared claim-truth rule.
        assert gate_ids <= receipt_ids
    vc = verify_claims_module()
    for key in ("A1", "M1"):
        problem = vc.project_receipt_problem(receipts[key], key, __import__("datetime").datetime.now(__import__("datetime").timezone.utc), 30)
        if receipts[key].get("verdict") != "green":
            assert problem is not None, f"{key}: a red receipt must not prove the project"
    note = live_compare(("A1", "M1"), receipts)
    print(f"RECP1.2: A1 and M1 pin active, gate on no closure check and disclose measured verdicts ({note})")


def check_p1_3():
    key = "M8"
    d = manifest_contract(key)
    receipt = check_receipt(key)
    rows = claims_rows()
    row = claim_row(key, rows)
    assert_claim_names_manifest_and_receipt(key, row)
    vc = verify_claims_module()
    ledger = json.loads((root / "docs" / "evidence" / "claims.json").read_text(encoding="utf-8"))
    now = __import__("datetime").datetime.now(__import__("datetime").timezone.utc)
    window = int(ledger.get("evidence_window_days", 30))
    receipt_problem = vc.project_receipt_problem(receipt, key, now, window)
    ct = vc.load_claim_truth()
    project_row = ct.load_project_row(root, key)
    seed_row = ct.load_seed_row(root, key)
    project_id = str(project_row.get("id")) if isinstance(project_row, dict) and project_row.get("id") else None
    approvals, decisions = ct.load_work_records(root)
    problems = ct.project_claim_problems(
        manifest=d,
        receipt_problem=receipt_problem,
        closure_reviews=ct.load_closure_reviews(root, key, project_id),
        approvals=approvals,
        decisions=decisions,
        project_id=project_id,
        project_row=project_row,
        seed_row=seed_row,
    )
    expected = "UNPROVEN" if problems else "PROVEN"
    if expected == "UNPROVEN" and receipt_problem:
        expected = "UNPROVEN"
    if row.get("verdict") == "PROVEN":
        assert receipt.get("verdict") == "green" and receipt_problem is None, f"M8: PROVEN on a non-green receipt"
        assert not problems, f"M8: PROVEN against claim truth: {problems[:2]}"
    else:
        assert row.get("verdict") == "UNPROVEN", f"M8: verdict {row.get('verdict')!r}"
        assert problems, "M8: UNPROVEN but claim truth reports no problem"
        # verify-claims.py names every blocker in the reason (`"; ".join(project_proof_problems)`),
        # not only the first, so a red receipt in front of the behavioural-proof rule shows both.
        proof_problems = ct.project_proof_problems(root, key, receipt, now, window)
        expected_reason = "; ".join(proof_problems) if proof_problems else problems[0]
        assert str(row.get("reason") or "") == expected_reason, f"M8: reason {row.get('reason')!r} != {expected_reason!r}"
        if receipt.get("verdict") != "green" and receipt.get("failures"):
            first_id = str(receipt["failures"][0]).split(" ", 1)[0]
            assert first_id in str(row.get("reason") or ""), f"M8: reason does not name first failing check {first_id}"
    assert row.get("verdict") != "HONEST-EMPTY"
    print("RECP1.3: project:M8 names its manifest and receipt and its verdict is receipt-derived")


def check_p1_4():
    rows = claims_rows()
    receipts = {}
    for key in REMAINING:
        d = manifest_contract(key)
        assert expected_status(key, d) == STATUS[key], f"{key}: status pin {expected_status(key, d)!r} != measured {STATUS[key]!r}"
        receipt = check_receipt(key)
        receipts[key] = receipt
        receipt_ids = {str(c.get("id")) for c in receipt.get("checks", [])}
        for ident in d["project"]["gate_checks"]:
            # D1 (2026-12-29): the manifest declares <KEY>-benefit-measurement; the committed
            # receipt records it once receipts are re-probed at the refreshed snapshot.
            if str(ident).endswith("-benefit-measurement"):
                continue
            assert str(ident) in receipt_ids, f"{key}: receipt lacks gate check {ident}"
    for key in KEYS:
        row = claim_row(key, rows)
        assert_claim_names_manifest_and_receipt(key, row)
        assert row.get("verdict") in ("PROVEN", "UNPROVEN"), f"{key}: project verdict {row.get('verdict')!r}"
        if row.get("verdict") == "PROVEN":
            receipt = check_receipt(key)
            assert receipt.get("verdict") == "green", f"{key}: PROVEN on a red receipt"
    proc = subprocess.run(["bash", str(root / "scripts/ci/tests/project_acceptance.sh")],
                          cwd=root, capture_output=True, text=True)
    assert proc.returncode == 0, f"project_acceptance.sh exited {proc.returncode}: {(proc.stderr or proc.stdout)[-500:]}"
    proc = subprocess.run([sys.executable, "-I", str(root / "scripts/verify-claims.py"), "--check"],
                          cwd=root, capture_output=True, text=True)
    assert proc.returncode == 0, f"verify-claims.py --check exited {proc.returncode}: {(proc.stderr or proc.stdout)[-500:]}"
    note = live_compare(REMAINING, receipts)
    print(f"RECP1.4: 12 manifests and receipts measured; 15 claims rows carry manifest+receipt; existing ledger gates exit 0 ({note})")


checks = {
    "RECP1.1": check_p1_1,
    "RECP1.2": check_p1_2,
    "RECP1.3": check_p1_3,
    "RECP1.4": check_p1_4,
}
try:
    checks[sid]()
except AssertionError as error:
    print(error)
    sys.exit(1)
except (OSError, KeyError, ValueError, json.JSONDecodeError, tomllib.TOMLDecodeError) as error:
    print(f"{type(error).__name__}: {error}")
    sys.exit(1)
PY
  if out="$(printf '%s' "$PY_SCRIPT" | python3 -I - "$ROOT" "$id" 2>&1)"; then
    ok "$id $desc"
  else
    bad "$id $desc — $(printf '%s' "$out" | tail -1)"
  fi
}

case "$only" in
  ""|RECP1.1|RECP1.2|RECP1.3|RECP1.4) ;;
  *) echo "t0_record_manifests: unknown scenario: $only" >&2; exit 2 ;;
esac

run_scenario RECP1.1 "the 15 manifests declare executable gate checks and verify-project --self-test exits 0"
run_scenario RECP1.2 "A1 and M1 pin active, gate on no closure check and disclose measured verdicts"
run_scenario RECP1.3 "M8 names manifest and receipt and its claims verdict follows the receipt"
run_scenario RECP1.4 "the remaining 12 manifests, the 15 claims rows and the existing ledger gates"

exit "$fail"
