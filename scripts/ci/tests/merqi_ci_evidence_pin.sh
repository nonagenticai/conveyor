#!/usr/bin/env bash
# conveyor#3336 — merqi: CI-evidence pin path in acceptance manifests (offline static harness).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_ci_evidence_pin.sh PIN.1
#   bash scripts/ci/tests/merqi_ci_evidence_pin.sh PIN.2
#   bash scripts/ci/tests/merqi_ci_evidence_pin.sh        # runs both scenarios
#
# Proves the shared manifest CI-evidence pin path through a synthetic fixture tree in a
# temporary directory (no real pin is fabricated for any committed manifest):
# @verify=PIN.1 a manifest check whose Rust target has a valid recorded CI evidence pin
#                 (gate-evidence/v1 shape: run_id, head sha, test/source file digests,
#                 output_digest) passes `scripts/verify-project.py --project <KEY>` with
#                 CONVEYOR_ALLOW_LOCAL_COMPILE=0 and the receipt records the pinned evidence
#                 instead of "no CI evidence pin is recorded", including both pin lines when
#                 a check consults the pin twice; the eight wired manifests consult
#                 `--ci-evidence-pin <KEY>`; a real manifest (M4) with no pin stays honestly
#                 red without writing a tracked file.
# @verify=PIN.2 a stale or wrong-hash pin (changed test/source digest, changed tree file,
#                 wrong or mismatched content/output hash, missing output content, missing
#                 run_id/head sha, absolute or tree-escaping path, or a deleted file with an
#                 all-zero recorded digest) fails verify-project naming the drift, and the
#                 receipt stays red.
#
# Reads committed source and docs only — no network, no clock, no database, no compile. Each
# scenario prints one `ok: <id>` / `FAIL: <id>` line and exits non-zero on failure; unknown scenario exits 2.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import hashlib
import json
import os
import shlex
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path.cwd()
TAG = sys.argv[1] if len(sys.argv) > 1 else ""
VERIFY = ROOT / "scripts" / "verify-project.py"
KEY = "FIXTURE"
TEST_REL = "crates/actions/tests/pin_fixture.rs"
SOURCE_REL = "crates/actions/src/pin_fixture.rs"
FILTER = TEST_REL + "::fixture_test_passes"
RUN_ID = "3141592653"
HEAD_SHA = "0123456789abcdef0123456789abcdef01234567"
WIRED_MANIFESTS = ("CONTENT", "M4", "M5A", "M5B", "M5T", "M5V", "M8", "W1")

TEST_SOURCE = """#[test]
fn fixture_test_passes() {
    assert_eq!(2 + 2, 4);
}
"""
APP_SOURCE = """pub fn fixture_value() -> i32 {
    42
}
"""
SCENARIO_BODY = "#!/bin/sh\necho fixture scenario ok\n"


def sha256_digest(text: str) -> str:
    return "sha256:" + hashlib.sha256(text.encode("utf-8")).hexdigest()


def write_fixture(base: Path, mutate_pin=None, mutate_tree=None, pin_calls: int = 1) -> dict:
    (base / ".git").mkdir(exist_ok=True)
    (base / "scenario-proof.sh").write_text(SCENARIO_BODY, encoding="utf-8")
    verify_text = VERIFY.read_text(encoding="utf-8")
    verify_digest = sha256_digest(verify_text)
    (base / "scripts").mkdir(parents=True, exist_ok=True)
    (base / "scripts" / "verify-project.py").write_text(verify_text, encoding="utf-8")
    tree = base / "tree"
    test_file = tree / TEST_REL
    source_file = tree / SOURCE_REL
    test_file.parent.mkdir(parents=True, exist_ok=True)
    source_file.parent.mkdir(parents=True, exist_ok=True)
    test_file.write_text(TEST_SOURCE, encoding="utf-8")
    source_file.write_text(APP_SOURCE, encoding="utf-8")

    snapshot = base / "snapshot"
    data = snapshot / "data"
    data.mkdir(parents=True, exist_ok=True)
    (snapshot / "docs").mkdir(parents=True, exist_ok=True)
    (data / "programme.json").write_text(
        json.dumps(
            {
                "projects": [
                    {"key": KEY, "id": "project-1", "status": "active", "meta": {}}
                ]
            }
        ),
        encoding="utf-8",
    )
    for name in ("architecture", "work", "artefacts"):
        (data / f"{name}.json").write_text("{}", encoding="utf-8")
    (data / "msp.json").write_text(
        json.dumps(
            {
                "project_baselines": [
                    {
                        "id": "baseline-1",
                        "project_id": "project-1",
                        "kind": "scope",
                        "approved_by": "approver-1",
                        "snapshot": {
                            "frozen": True,
                            "project_id": "project-1",
                            "register": [
                                {"id": "req-1", "code": "R1", "kind": "requirement", "title": "req"},
                                {"id": "benefit-1", "code": "B1", "kind": "benefit", "title": "benefit"},
                            ],
                            "wbs": [{"id": "out-1", "code": "O1", "title": "output"}],
                        },
                    }
                ]
            }
        ),
        encoding="utf-8",
    )
    evidence_dir = base / "docs" / "evidence" / "rework" / KEY
    evidence_dir.mkdir(parents=True, exist_ok=True)
    (data / "manifest.json").write_text(
        json.dumps({"git_sha": HEAD_SHA, "generated_at": "2026-12-22T00:00:00Z"}),
        encoding="utf-8",
    )
    (snapshot / "docs" / "outputs.js").write_text(
        'window.CONVEYOR_OUTPUTS = {"outputs": []};\n', encoding="utf-8"
    )

    stdout = "fixture_test_passes passed\n"
    stderr = ""
    pin = {
        "schema": "gate-evidence/v1",
        "project": KEY,
        "check_id": "FIXTURE-gate",
        "run_id": RUN_ID,
        "commit": HEAD_SHA,
        "ran_at": "2026-12-22T00:00:00Z",
        "filters": [FILTER],
        "exit": 0,
        "tests_passed": [FILTER],
        "test_files": {TEST_REL: sha256_digest(TEST_SOURCE)},
        "source_files": {SOURCE_REL: sha256_digest(APP_SOURCE)},
        "stdout": stdout,
        "stderr": stderr,
        "output_digest": sha256_digest(stdout + stderr),
    }
    ctx = {
        "tree": tree,
        "test_file": test_file,
        "source_file": source_file,
        "test_rel": TEST_REL,
        "source_rel": SOURCE_REL,
        "pin": pin,
    }
    if mutate_pin is not None:
        mutate_pin(pin, ctx)
    pin_path = tree / "docs" / "evidence" / "rework" / KEY / "ci-evidence.json"
    pin_path.parent.mkdir(parents=True, exist_ok=True)
    pin_path.write_text(json.dumps(pin, indent=2) + "\n", encoding="utf-8")
    if mutate_tree is not None:
        mutate_tree(ctx)

    def helper_call() -> str:
        return (
            f"  python3 -I scripts/verify-project.py --ci-evidence-pin {KEY} --check-id FIXTURE-gate "
            f"--tree-root {shlex.quote(str(tree))} --filter '{FILTER}' || {{\n"
            "    rc=$?\n"
            f'    if [ "$rc" -eq 3 ]; then echo "FIXTURE-gate {FILTER}: not executed — local Rust '
            'compilation is withheld (owner direction 2026-11-20) and no CI evidence pin is '
            f'recorded for {KEY}"; fi\n'
            "    exit 1\n"
            "  }\n"
        )

    command = (
        "set -e\n"
        'if [ "${CONVEYOR_ALLOW_LOCAL_COMPILE:-0}" = 1 ]; then\n'
        '  echo "local compile path was taken" >&2\n'
        "  exit 1\n"
        "else\n"
        + "".join(helper_call() for _ in range(pin_calls))
        + "fi"
    )
    manifest_path = base / f"{KEY}.toml"
    manifest_path.write_text(
        "[project]\n"
        f'key = "{KEY}"\n'
        'name = "CI evidence pin fixture"\n'
        'gate = "the fixture gate is discharged by a recorded CI evidence pin"\n'
        'gate_checks = ["FIXTURE-gate", "FIXTURE-scope"]\n\n'
        "[[check]]\n"
        'id = "FIXTURE-gate"\n'
        'kind = "command"\n'
        'severity = "P0"\n'
        'description = "a valid recorded CI evidence pin discharges the check without '
        'local compilation"\n'
        "command = '''" + command + "'''\n\n"
        "[[check]]\n"
        'id = "FIXTURE-scope"\n'
        'check = "scope_coverage"\n'
        'severity = "P0"\n\n'
        "[[scenario]]\n"
        'verify = "FIXTURE.1"\n\n'
        "[[scope]]\n"
        'kind = "requirement"\n'
        'id = "R1"\n'
        'scenarios = ["FIXTURE.1"]\n\n'
        "[[scope]]\n"
        'kind = "output"\n'
        'id = "O1"\n'
        'scenarios = ["FIXTURE.1"]\n\n'
        "[[scope]]\n"
        'kind = "benefit"\n'
        'id = "B1"\n'
        'scenarios = ["FIXTURE.1"]\n',
        encoding="utf-8",
    )
    (evidence_dir / "scenario-runs.json").write_text(
        json.dumps(
            {
                "schema": "scenario-runs/v1",
                "project": KEY,
                "snapshot": {"git_sha": HEAD_SHA},
                "source_sha": HEAD_SHA,
                "scenario_files": {
                    "scenario-proof.sh": sha256_digest(SCENARIO_BODY),
                    f"{KEY}.toml": sha256_digest(manifest_path.read_text(encoding="utf-8")),
                    "scripts/verify-project.py": verify_digest,
                },
                "runs": [
                    {
                        "id": "run-1",
                        "command": "bash scenario-proof.sh",
                        "status": "passed",
                        "exit": 0,
                        "scenario_keys": ["FIXTURE.1"],
                    }
                ],
            }
        ),
        encoding="utf-8",
    )
    return {
        "base": base,
        "tree": tree,
        "data": data,
        "manifest": manifest_path,
        "pin": pin,
        "pin_path": pin_path,
    }


def run_verify(base: Path) -> tuple[subprocess.CompletedProcess, dict | None]:
    env = dict(os.environ)
    env["CONVEYOR_ALLOW_LOCAL_COMPILE"] = "0"
    env.pop("CONVEYOR_ALLOW_WEB_E2E", None)
    proc = subprocess.run(
        [
            sys.executable,
            "-I",
            str(VERIFY),
            "--project",
            KEY,
            "--manifest",
            str(base / f"{KEY}.toml"),
            "--snapshot",
            str(base / "snapshot" / "data"),
            "--evidence-dir",
            str(base / "receipts"),
        ],
        cwd=ROOT,
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    receipt_path = base / "receipts" / f"{KEY}.json"
    receipt = None
    if receipt_path.is_file():
        receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
    return proc, receipt


def scenario_pin1() -> list[str]:
    errs: list[str] = []
    with tempfile.TemporaryDirectory(prefix="merqi-ci-pin-") as tmp:
        base = Path(tmp)
        info = write_fixture(base)
        proc, receipt = run_verify(base)
        if proc.returncode != 0:
            errs.append(
                f"verify-project exited {proc.returncode} on a valid CI evidence pin: "
                f"{(proc.stderr or proc.stdout).strip()[:400]}"
            )
        if receipt is None:
            errs.append("verify-project wrote no receipt")
        else:
            if receipt.get("verdict") != "green":
                errs.append(f"receipt verdict is {receipt.get('verdict')!r}, expected 'green'")
            if receipt.get("failures"):
                errs.append(f"receipt records failures: {receipt.get('failures')}")
            rows = [
                row
                for row in receipt.get("checks", [])
                if isinstance(row, dict) and row.get("id") == "FIXTURE-gate"
            ]
            if len(rows) != 1:
                errs.append(f"expected one FIXTURE-gate row, got {len(rows)}")
            else:
                row = rows[0]
                if row.get("result") != "pass":
                    errs.append(f"FIXTURE-gate result is {row.get('result')!r}, expected pass")
                pinned = row.get("ci_evidence_pin")
                if not isinstance(pinned, dict):
                    errs.append("receipt row records no pinned CI evidence (ci_evidence_pin)")
                else:
                    if str(pinned.get("run_id")) != RUN_ID:
                        errs.append(f"pinned run_id is {pinned.get('run_id')!r}, expected {RUN_ID}")
                    if pinned.get("commit") != HEAD_SHA:
                        errs.append(
                            f"pinned head sha is {pinned.get('commit')!r}, expected {HEAD_SHA}"
                        )
                    if pinned.get("output_digest") != info["pin"]["output_digest"]:
                        errs.append("pinned output_digest does not match the recorded pin")
                detail = str(row.get("detail") or "")
                if "pinned CI evidence" not in detail:
                    errs.append("receipt detail does not record the pinned evidence")
                for field in ("detail", "stdout", "stderr"):
                    text = str(row.get(field) or "")
                    if "no CI evidence pin is recorded" in text:
                        errs.append(
                            f"receipt {field} still carries 'no CI evidence pin is recorded' "
                            "on a valid pin"
                        )
            gate_rows = [
                row for row in receipt.get("checks", []) if isinstance(row, dict) and row.get("id") == "gate"
            ]
            if not gate_rows or gate_rows[0].get("result") != "pass":
                errs.append("receipt gate row is not pass")

    # A check that consults the pin twice (M5V.3's Rust + web branches) must record both.
    with tempfile.TemporaryDirectory(prefix="merqi-ci-pin-multi-") as tmp:
        base = Path(tmp)
        write_fixture(base, pin_calls=2)
        proc, receipt = run_verify(base)
        if proc.returncode != 0:
            errs.append(
                f"verify-project exited {proc.returncode} on a two-pin check: "
                f"{(proc.stderr or proc.stdout).strip()[:300]}"
            )
        rows = (
            [
                row
                for row in (receipt or {}).get("checks", [])
                if isinstance(row, dict) and row.get("id") == "FIXTURE-gate"
            ]
            if receipt is not None
            else []
        )
        if len(rows) != 1:
            errs.append("two-pin fixture produced no FIXTURE-gate receipt row")
        else:
            pins = rows[0].get("ci_evidence_pins")
            if not isinstance(pins, list) or len(pins) != 2:
                errs.append(
                    f"receipt records {len(pins) if isinstance(pins, list) else pins!r} pin(s), "
                    "expected both pin lines"
                )
            elif any(str(p.get("run_id")) != RUN_ID for p in pins):
                errs.append("two-pin receipt does not preserve both pinned run ids")
            if str(rows[0].get("detail") or "").count("pinned CI evidence") != 1:
                errs.append("two-pin receipt detail does not name the pinned evidence")

    # A real manifest check with no recorded pin must stay honestly red (no tracked writes).
    m4_pin = ROOT / "docs" / "evidence" / "rework" / "M4" / "ci-evidence.json"
    if not m4_pin.is_file():
        with tempfile.TemporaryDirectory(prefix="merqi-ci-pin-m4-") as tmp:
            env = dict(os.environ)
            env["CONVEYOR_ALLOW_LOCAL_COMPILE"] = "0"
            env.pop("CONVEYOR_ALLOW_WEB_E2E", None)
            proc = subprocess.run(
                [
                    sys.executable,
                    "-I",
                    str(VERIFY),
                    "--project",
                    "M4",
                    "--snapshot",
                    str(ROOT / "docs" / "design" / "data"),
                    "--evidence-dir",
                    tmp,
                ],
                cwd=ROOT,
                env=env,
                capture_output=True,
                text=True,
                check=False,
            )
            if proc.returncode == 0:
                errs.append("M4 verify-project exited 0 without a recorded CI evidence pin")
            receipt_path = Path(tmp) / "M4.json"
            if not receipt_path.is_file():
                errs.append("M4 verify-project wrote no receipt in the temporary directory")
            else:
                receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
                rows = [
                    row
                    for row in receipt.get("checks", [])
                    if isinstance(row, dict) and row.get("id") == "M4.3"
                ]
                if len(rows) != 1:
                    errs.append("M4 receipt has no M4.3 check row")
                else:
                    row = rows[0]
                    if row.get("result") != "fail":
                        errs.append(f"M4.3 result is {row.get('result')!r}, expected fail")
                    detail = str(row.get("detail") or "")
                    if "no CI evidence pin is recorded for M4" not in detail:
                        errs.append(
                            "M4.3 failure no longer states that no CI evidence pin is recorded"
                        )
                    if row.get("ci_evidence_pin") or row.get("ci_evidence_pins"):
                        errs.append("M4.3 without a pin recorded pinned evidence")

    # The eight real manifests carrying the message must consult the shared pin path.
    for key in WIRED_MANIFESTS:
        path = ROOT / "acceptance" / "programme" / f"{key}.toml"
        manifest = tomllib.loads(path.read_text(encoding="utf-8"))
        pin_rows = [
            check
            for check in manifest.get("check", [])
            if "no CI evidence pin is recorded" in str(check.get("command") or "")
            or "no web-gate evidence pin is recorded" in str(check.get("command") or "")
        ]
        if not pin_rows:
            errs.append(f"{key}: no manifest check carries the CI evidence pin message")
        for check in pin_rows:
            command = str(check.get("command") or "")
            if f"--ci-evidence-pin {key}" not in command:
                errs.append(f"{key}/{check.get('id')}: command does not consult --ci-evidence-pin {key}")
            if "--filter" not in command:
                errs.append(f"{key}/{check.get('id')}: command does not bind a --filter target")
            if (
                "CONVEYOR_ALLOW_LOCAL_COMPILE" not in command
                and "CONVEYOR_ALLOW_WEB_E2E" not in command
            ):
                errs.append(f"{key}/{check.get('id')}: command dropped its permission guard")
    return errs


def scenario_pin2() -> list[str]:
    errs: list[str] = []

    def mut_test_digest(pin, ctx):
        pin["test_files"][ctx["test_rel"]] = "sha256:" + "0" * 64

    def mut_source_digest(pin, ctx):
        pin["source_files"][ctx["source_rel"]] = "sha256:" + "1" * 64

    def mut_tree_test(ctx):
        path = ctx["test_file"]
        path.write_text(
            path.read_text(encoding="utf-8") + "\n// changed after the pin was recorded\n",
            encoding="utf-8",
        )

    def mut_stdout(pin, ctx):
        pin["stdout"] = "tampered recorded output\n"

    def mut_output_digest(pin, ctx):
        pin["output_digest"] = "sha256:" + "f" * 64

    def mut_output_invalid(pin, ctx):
        pin["output_digest"] = "not-a-sha256-digest"

    def mut_drop_run_id(pin, ctx):
        pin.pop("run_id", None)

    def mut_bad_head(pin, ctx):
        pin["commit"] = "not-a-40-hex-sha"

    def mut_absolute_path(pin, ctx):
        outside = ctx["tree"].parent / "outside_test.rs"
        outside.write_text("fn outside_test() {}\n", encoding="utf-8")
        pin["test_files"][str(outside)] = sha256_digest(outside.read_text(encoding="utf-8"))

    def mut_escape_path(pin, ctx):
        outside = ctx["tree"].parent / "outside_source.rs"
        outside.write_text("pub fn outside_source() {}\n", encoding="utf-8")
        pin["source_files"]["../outside_source.rs"] = sha256_digest(
            outside.read_text(encoding="utf-8")
        )

    def mut_no_output_content(pin, ctx):
        pin.pop("stdout", None)
        pin.pop("stderr", None)
        pin["output_digest"] = "sha256:" + "a" * 64

    def mut_zero_digest(pin, ctx):
        pin["test_files"][ctx["test_rel"]] = "sha256:" + "0" * 64

    def mut_delete_test(ctx):
        ctx["test_file"].unlink()

    cases = [
        (
            "test file digest mutated in the pin",
            mut_test_digest,
            None,
            ["stale", TEST_REL, "sha256:"],
        ),
        (
            "source file digest mutated in the pin",
            mut_source_digest,
            None,
            ["stale", SOURCE_REL, "sha256:"],
        ),
        (
            "test file changed in the tree",
            None,
            mut_tree_test,
            ["stale", TEST_REL],
        ),
        (
            "recorded output content changed",
            mut_stdout,
            None,
            ["content/output hash", "output_digest", "does not match"],
        ),
        (
            "output digest mutated",
            mut_output_digest,
            None,
            ["content/output hash", "output_digest"],
        ),
        (
            "output digest malformed",
            mut_output_invalid,
            None,
            ["output_digest", "sha256"],
        ),
        (
            "run id missing",
            mut_drop_run_id,
            None,
            ["run_id"],
        ),
        (
            "head sha invalid",
            mut_bad_head,
            None,
            ["head sha"],
        ),
        (
            "absolute pin path outside the tree",
            mut_absolute_path,
            None,
            ["not a valid tree path", "absolute"],
        ),
        (
            "relative pin path escaping the tree",
            mut_escape_path,
            None,
            ["not a valid tree path", "escapes the tree root"],
        ),
        (
            "output digest without recorded output content",
            mut_no_output_content,
            None,
            ["no output content", "output_digest"],
        ),
        (
            "missing file with an all-zero recorded digest",
            mut_zero_digest,
            mut_delete_test,
            ["stale", TEST_REL, "missing from the tree"],
        ),
    ]
    refused = 0
    for name, pin_mut, tree_mut, needles in cases:
        case_errs: list[str] = []
        with tempfile.TemporaryDirectory(prefix="merqi-ci-pin-") as tmp:
            base = Path(tmp)
            write_fixture(base, mutate_pin=pin_mut, mutate_tree=tree_mut)
            proc, receipt = run_verify(base)
            if proc.returncode == 0:
                case_errs.append("verify-project exited 0 on an invalid/stale pin")
            if receipt is None:
                case_errs.append("verify-project wrote no receipt")
            else:
                if receipt.get("verdict") != "red":
                    case_errs.append(
                        f"receipt verdict is {receipt.get('verdict')!r}, expected 'red'"
                    )
                rows = [
                    row
                    for row in receipt.get("checks", [])
                    if isinstance(row, dict) and row.get("id") == "FIXTURE-gate"
                ]
                if len(rows) != 1:
                    case_errs.append(f"expected one FIXTURE-gate row, got {len(rows)}")
                else:
                    row = rows[0]
                    if row.get("result") != "fail":
                        case_errs.append(
                            f"FIXTURE-gate result is {row.get('result')!r}, expected fail"
                        )
                    if row.get("ci_evidence_pin"):
                        case_errs.append("a failed pin row recorded pinned evidence")
                    text = "\n".join(
                        (
                            str(row.get("detail") or ""),
                            str(row.get("stderr") or ""),
                            str(row.get("stdout") or ""),
                            json.dumps(receipt.get("failures") or []),
                        )
                    ).lower()
                    for needle in needles:
                        if needle.lower() not in text:
                            case_errs.append(f"failure does not name {needle!r}")
                failures = json.dumps(receipt.get("failures") or [])
                if "FIXTURE-gate" not in failures:
                    case_errs.append("receipt failures do not record FIXTURE-gate")
        if case_errs:
            for message in case_errs:
                errs.append(f"{name}: {message}")
        else:
            refused += 1
    if refused != len(cases):
        errs.append(f"only {refused} of {len(cases)} stale/wrong-hash pins were refused")
    if errs:
        return errs
    print(
        f"ok: PIN.2 stale or wrong-hash CI evidence pins fail verify-project naming the "
        f"drift and the receipt stays red ({refused} negative fixtures refused)"
    )
    return []


if TAG == "PIN.1":
    errors = scenario_pin1()
    if errors:
        print("FAIL: PIN.1 valid CI evidence pin path check failed")
        for error in errors:
            print(f"  - {error}", file=sys.stderr)
        raise SystemExit(1)
    print(
        "ok: PIN.1 a valid synthetic CI evidence pin passes verify-project through the pin "
        "path with CONVEYOR_ALLOW_LOCAL_COMPILE=0, the receipt records the pinned evidence "
        "(both lines when consulted twice), the eight wired manifests consult "
        "--ci-evidence-pin, and a real M4 run with no pin stays honestly red"
    )
elif TAG == "PIN.2":
    errors = scenario_pin2()
    if errors:
        print("FAIL: PIN.2 stale or wrong-hash CI evidence pin check failed")
        for error in errors:
            print(f"  - {error}", file=sys.stderr)
        raise SystemExit(1)
elif TAG == "":
    print(f"unknown scenario ''", file=sys.stderr)
    raise SystemExit(2)
else:
    print(f"unknown scenario {TAG!r}", file=sys.stderr)
    raise SystemExit(2)
PY
  then
    fail=1
  fi
}

case "$scenario" in
  PIN.1 | PIN.2) run_check "$scenario" ;;
  "")
    run_check PIN.1
    run_check PIN.2
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_ci_evidence_pin.sh PIN.1|PIN.2" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  exit 1
fi
