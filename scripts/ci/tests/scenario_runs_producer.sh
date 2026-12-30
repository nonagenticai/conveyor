#!/usr/bin/env bash
# Behavioural fixture for scripts/ci/scenario_runs.py — the scenario runner and the
# `scenario-runs/v1` receipt producer (conveyor#4289, B1 / close plan P1.1).
#
# @verify=SRP.1 each declared scenario runs its command at HEAD and records the executed outcome
# @verify=SRP.2 a scenario without a runnable repository command is refused before a receipt is written
# @verify=SRP.3 the emitted receipt passes verify-project's scenario_runs check at HEAD
# @verify=SRP.4 a mutated scenario script, a stale snapshot sha or a failed run is refused by the verifier
# @verify=SRP.6 a helper a proof script starts without declaring is refused, and a receipt that omits a declared one is refused outside the shrinking list
# @verify=SRP.5 the producer fixture runs offline, emits its declared ids and is wired into the CI fixture roll-up
#
# Offline: builds temporary git repositories (a copy of the producer and the verifier), runs the
# real producer and the real verifier; no network, no database, no compile.
# Usage: bash scripts/ci/tests/scenario_runs_producer.sh [SRP.1|SRP.2|SRP.3|SRP.4|SRP.5|SRP.6]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
case "$only" in
  ""|SRP.1|SRP.2|SRP.3|SRP.4|SRP.5|SRP.6) ;;
  *) echo "scenario_runs_producer: unknown scenario $only" >&2; exit 2 ;;
esac

python3 -I - "$only" <<'PY'
from __future__ import annotations

import hashlib
import importlib.util
import json
import pathlib
import shutil
import subprocess
import sys
import tempfile
import tomllib

ROOT = pathlib.Path.cwd()
ONLY = sys.argv[1] if len(sys.argv) > 1 else ""
SNAPSHOT_SHA = "a" * 40
OTHER_SHA = "b" * 40
KEY = "FIXTURE"
MANIFEST_REL = f"acceptance/programme/{KEY}.toml"
RECEIPT_REL = f"docs/evidence/rework/{KEY}/scenario-runs.json"
HARNESS_REL = "scripts/ci/tests/fixture_harness.sh"
CHECK_REL = "scripts/fixture_check.py"
GATE_REL = "scripts/fixture_gate.py"
# The producer imports scenario_attest (and its imports); the verifier imports rework_register
# and loads gate_evidence. The fixture repo carries its own copy of all of them, so the run is
# self-contained and the copy is the file under test.
PRODUCER_FILES = [
    "scripts/ci/scenario_runs.py",
    "scripts/ci/scenario_attest.py",
    "scripts/ci/harness_kinds.py",
    "scripts/ci/issue_contract.py",
    "scripts/ci/ready_repair.py",
    "scripts/ci/verify_route_rules.py",
    "scripts/ci/gate_evidence.py",
    "scripts/verify-project.py",
    "scripts/rework_register.py",
]
HARNESS_BODY = """#!/usr/bin/env bash
set -uo pipefail
want="${1:-all}"
case "$want" in
  all|FIX.1|FIX.2|FIX.3) ;;
  *) echo "fixture_harness: unknown $want" >&2; exit 2 ;;
esac
fail=0
if [ "$want" = "all" ] || [ "$want" = "FIX.1" ]; then echo "ok: FIX.1 the fixture harness passes this scenario"; fi
if [ "$want" = "all" ] || [ "$want" = "FIX.2" ]; then echo "ok: FIX.2 the fixture harness passes this scenario"; fi
if [ "$want" = "all" ] || [ "$want" = "FIX.3" ]; then echo "FAIL: FIX.3 the fixture harness fails this scenario"; fail=1; fi
exit "$fail"
"""
CHECK_BODY = """#!/usr/bin/env python3
\"\"\"The fixture's script-route scenario: a repository script whose exit code is the proof.\"\"\"
print("fixture check script ok")
raise SystemExit(0)
"""
GATE_BODY = """#!/usr/bin/env python3
\"\"\"The fixture's manifest [[check]] command script (bound in scenario_files).\"\"\"
print("fixture gate ok")
raise SystemExit(0)
"""


def ok(identifier: str, reason: str) -> None:
    print(f"ok: {identifier} {reason}")


def fail(message: str) -> None:
    print(f"FAIL: {message}")
    raise SystemExit(1)


def write_json(path: pathlib.Path, document) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")


def manifest_text(rows, *, check_command=None) -> str:
    keys = ", ".join(json.dumps(identifier) for identifier, _command in rows)
    lines = [
        "[project]",
        f'key = "{KEY}"',
        'name = "Scenario runner fixture"',
        'gate = "the fixture behaviour is delivered and proved"',
        'evidence_class = "behavioural"',
        f'gate_checks = ["{KEY}-runs"]',
        "",
        "[[check]]",
        f'id = "{KEY}-runs"',
        'check = "scenario_runs"',
        f"scenario_keys = [{keys}]",
        'severity = "P0"',
    ]
    if check_command:
        lines += ['kind = "command"', f"command = '{check_command}'"]
    for identifier, command in rows:
        lines += ["", "[[scenario]]", f'id = "{identifier}"', 'surface = "code"']
        if command:
            lines.append(f"command = '{command}'")
    return "\n".join(lines) + "\n"


def git(base: pathlib.Path, *args: str) -> subprocess.CompletedProcess:
    return subprocess.run(
        [
            "git",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "user.name=Fixture",
            "-c",
            "core.hooksPath=/nonexistent-hooks",
            *args,
        ],
        cwd=base,
        capture_output=True,
        text=True,
        check=False,
    )


def build_repo(base: pathlib.Path, manifest: str, *, issue_body: str | None = None) -> str:
    """A temp git repository carrying the producer, the verifier and the fixture manifest."""
    init = git(base, "init", "-q")
    if init.returncode != 0:
        fail(f"SRP fixture could not git init: {init.stderr.strip()}")
    for relative in PRODUCER_FILES:
        source = ROOT / relative
        target = base / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, target)
    (base / HARNESS_REL).parent.mkdir(parents=True, exist_ok=True)
    (base / HARNESS_REL).write_text(HARNESS_BODY, encoding="utf-8")
    (base / HARNESS_REL).chmod(0o755)
    (base / CHECK_REL).write_text(CHECK_BODY, encoding="utf-8")
    (base / GATE_REL).write_text(GATE_BODY, encoding="utf-8")
    data = base / "docs" / "design" / "data"
    data.mkdir(parents=True, exist_ok=True)
    write_json(
        data / "programme.json",
        {
            "projects": [
                {
                    "key": KEY,
                    "id": "project-1",
                    "programme_id": "prog-1",
                    "status": "active",
                    "meta": {"tranche": 0},
                }
            ]
        },
    )
    write_json(data / "architecture.json", {"contracts": [], "compliance_reviews": [], "waivers": []})
    write_json(data / "work.json", {"approvals": [], "approval_decisions": []})
    write_json(data / "msp.json", {"project_baselines": []})
    write_json(data / "artefacts.json", {"documents": []})
    write_json(
        data / "manifest.json",
        {"git_sha": SNAPSHOT_SHA, "generated_at": "2026-12-27T00:00:00Z"},
    )
    design_docs = base / "docs" / "design" / "docs"
    design_docs.mkdir(parents=True, exist_ok=True)
    (design_docs / "outputs.js").write_text(
        'window.CONVEYOR_OUTPUTS = {"outputs": []};\n', encoding="utf-8"
    )
    manifest_path = base / MANIFEST_REL
    manifest_path.parent.mkdir(parents=True, exist_ok=True)
    manifest_path.write_text(manifest, encoding="utf-8")
    if issue_body is not None:
        (base / "issue.md").write_text(issue_body, encoding="utf-8")
    added = git(base, "add", "-A")
    if added.returncode != 0:
        fail(f"SRP fixture could not stage the tree: {added.stderr.strip()}")
    committed = git(base, "commit", "-q", "-m", "fixture: scenario runner tree")
    if committed.returncode != 0:
        fail(f"SRP fixture could not commit the tree: {committed.stderr.strip()}")
    head = git(base, "rev-parse", "HEAD")
    if head.returncode != 0:
        fail(f"SRP fixture could not read HEAD: {head.stderr.strip()}")
    return head.stdout.strip()


def run_producer(base: pathlib.Path, *extra: str) -> subprocess.CompletedProcess:
    return subprocess.run(
        [
            sys.executable,
            "-I",
            "scripts/ci/scenario_runs.py",
            "--project",
            KEY,
            "--root",
            str(base),
            *extra,
        ],
        cwd=base,
        capture_output=True,
        text=True,
        timeout=300,
        check=False,
    )


def receipt_path(base: pathlib.Path) -> pathlib.Path:
    return base / RECEIPT_REL


def digest(path: pathlib.Path) -> str:
    return "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()


def load_verifier(base: pathlib.Path):
    spec = importlib.util.spec_from_file_location("verify_project_srp", base / "scripts" / "verify-project.py")
    if spec is None or spec.loader is None:
        fail("SRP fixture could not load the verifier from the fixture repo")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def check_scenario_runs(base: pathlib.Path, params=None):
    verifier = load_verifier(base)
    snapshot = verifier.Snapshot(base / "docs" / "design" / "data")
    return verifier.check_scenario_runs(snapshot, KEY, params or {})


def scenario_srp1() -> None:
    manifest = manifest_text(
        [
            ("FIX.1", f"bash {HARNESS_REL} FIX.1"),
            ("FIX.2", None),
            ("FIX.3", f"bash {HARNESS_REL} FIX.3"),
        ]
    )
    issue_body = (
        "### P1 — fixture part\n\n"
        "```gherkin\n"
        "@verify=FIX.2\n"
        "Scenario: the issue body names the command for a row that has none\n"
        "```\n\n"
        f"Verify: `bash {HARNESS_REL} FIX.2` — FIX.2\n"
    )
    with tempfile.TemporaryDirectory(prefix="srp1-") as tmp:
        base = pathlib.Path(tmp)
        head = build_repo(base, manifest, issue_body=issue_body)

        # A filtered run writes only the selected scenario's run.
        filtered = run_producer(base, "--scenario", "FIX.1", "--issue-body", str(base / "issue.md"))
        if filtered.returncode != 0:
            fail(
                "SRP.1 a filtered run of a passing scenario exited "
                f"{filtered.returncode}: {filtered.stderr.strip()}"
            )
        partial = json.loads(receipt_path(base).read_text(encoding="utf-8"))
        if [run["id"] for run in partial["runs"]] != ["FIX.1"]:
            fail(f"SRP.1 --scenario FIX.1 did not restrict the receipt to one run: {partial['runs']}")

        # The full run executes every declared scenario: two pass, one fails.
        proc = run_producer(base, "--issue-body", str(base / "issue.md"))
        if proc.returncode != 1:
            fail(
                "SRP.1 a run with one failing scenario must exit 1, got "
                f"{proc.returncode}: {proc.stderr.strip()}"
            )
        receipt = json.loads(receipt_path(base).read_text(encoding="utf-8"))
        if receipt.get("schema") != "scenario-runs/v1":
            fail(f"SRP.1 receipt schema is {receipt.get('schema')!r}")
        if receipt.get("project") != KEY:
            fail(f"SRP.1 receipt project is {receipt.get('project')!r}")
        if receipt.get("snapshot", {}).get("git_sha") != SNAPSHOT_SHA:
            fail(f"SRP.1 snapshot.git_sha is {receipt.get('snapshot')!r}, not the installed manifest's")
        if receipt.get("source_sha") != head:
            fail(f"SRP.1 source_sha is {receipt.get('source_sha')!r}, not HEAD {head}")
        runs = receipt.get("runs") or []
        if [run.get("id") for run in runs] != ["FIX.1", "FIX.2", "FIX.3"]:
            fail(f"SRP.1 runs are not one per declared scenario in order: {[r.get('id') for r in runs]}")
        by_id = {run["id"]: run for run in runs}
        for identifier in ("FIX.1", "FIX.2"):
            run = by_id[identifier]
            if run.get("status") != "passed" or run.get("exit") != 0:
                fail(f"SRP.1 {identifier} should be passed with exit 0: {run}")
            if run.get("scenario_keys") != [identifier]:
                fail(f"SRP.1 {identifier} scenario_keys is {run.get('scenario_keys')!r}")
            if run.get("command") != f"bash {HARNESS_REL} {identifier}":
                fail(f"SRP.1 {identifier} command is {run.get('command')!r}")
        failing = by_id["FIX.3"]
        if failing.get("status") != "failed" or not isinstance(failing.get("exit"), int) or failing["exit"] == 0:
            fail(f"SRP.1 FIX.3 should be failed with its non-zero exit code: {failing}")
        if "FAIL: FIX.3" not in str(failing.get("detail") or ""):
            fail(f"SRP.1 FIX.3 detail does not carry the harness's FAIL line: {failing}")
        files = receipt.get("scenario_files") or {}
        for relative in (MANIFEST_REL, HARNESS_REL):
            if files.get(relative) != digest(base / relative):
                fail(f"SRP.1 scenario_files[{relative!r}] is {files.get(relative)!r}, not the HEAD digest")
    ok(
        "SRP.1",
        "each declared scenario runs its command at HEAD (manifest command, issue-body fallback) "
        "and the receipt records the executed exit code and status",
    )


def scenario_srp2() -> None:
    # (a) a scenario row with no command and no issue body.
    manifest = manifest_text(
        [("FIX.1", f"bash {HARNESS_REL} FIX.1"), ("FIX.9", None)]
    )
    with tempfile.TemporaryDirectory(prefix="srp2-nocommand-") as tmp:
        base = pathlib.Path(tmp)
        build_repo(base, manifest)
        proc = run_producer(base)
        if proc.returncode != 2:
            fail(f"SRP.2 a scenario with no command must be refused with exit 2, got {proc.returncode}")
        if "FIX.9" not in proc.stderr or MANIFEST_REL not in proc.stderr:
            fail(f"SRP.2 the refusal does not name the scenario id and manifest: {proc.stderr.strip()}")
        if receipt_path(base).exists():
            fail("SRP.2 a refused run wrote a receipt")
    # (b) a command that is not a repository scenario command.
    manifest = manifest_text([("FIX.1", "echo not-a-repository-script")])
    with tempfile.TemporaryDirectory(prefix="srp2-nonrepo-") as tmp:
        base = pathlib.Path(tmp)
        build_repo(base, manifest)
        proc = run_producer(base)
        if proc.returncode != 2:
            fail(f"SRP.2 a non-repository command must be refused with exit 2, got {proc.returncode}")
        if "FIX.1" not in proc.stderr or MANIFEST_REL not in proc.stderr:
            fail(f"SRP.2 the non-repository refusal does not name the scenario and manifest: {proc.stderr.strip()}")
        if receipt_path(base).exists():
            fail("SRP.2 a refused non-repository command wrote a receipt")
    # (c) an unknown --scenario filter.
    manifest = manifest_text([("FIX.1", f"bash {HARNESS_REL} FIX.1")])
    with tempfile.TemporaryDirectory(prefix="srp2-unknown-") as tmp:
        base = pathlib.Path(tmp)
        build_repo(base, manifest)
        proc = run_producer(base, "--scenario", "NOPE.1")
        if proc.returncode != 2:
            fail(f"SRP.2 an unknown --scenario filter must be refused with exit 2, got {proc.returncode}")
        if "NOPE.1" not in proc.stderr:
            fail(f"SRP.2 the unknown-filter refusal does not name the id: {proc.stderr.strip()}")
        if receipt_path(base).exists():
            fail("SRP.2 a refused unknown filter wrote a receipt")
    ok(
        "SRP.2",
        "a scenario with no command, a non-repository command and an unknown --scenario filter "
        "are refused (exit 2) naming the scenario and manifest, and no receipt is written",
    )


def srp3_fixture(base: pathlib.Path) -> str:
    manifest = manifest_text(
        [
            ("FIX.1", f"bash {HARNESS_REL} FIX.1"),
            ("FIX.2", f"bash {HARNESS_REL} FIX.2"),
            ("FIX.4", f"python3 -I {CHECK_REL} --self-test"),
        ],
        check_command=f"python3 -I {GATE_REL} --check",
    )
    return build_repo(base, manifest)


def scenario_srp3() -> None:
    with tempfile.TemporaryDirectory(prefix="srp3-") as tmp:
        base = pathlib.Path(tmp)
        head = srp3_fixture(base)
        proc = run_producer(base)
        if proc.returncode != 0:
            fail(
                f"SRP.3 the producer exited {proc.returncode} on a passing fixture: {proc.stderr.strip()}"
            )
        receipt = json.loads(receipt_path(base).read_text(encoding="utf-8"))
        if receipt.get("source_sha") != head:
            fail(f"SRP.3 source_sha is {receipt.get('source_sha')!r}, not HEAD {head}")
        files = receipt.get("scenario_files") or {}
        for relative in (MANIFEST_REL, HARNESS_REL, CHECK_REL, GATE_REL):
            if relative not in files:
                fail(f"SRP.3 scenario_files omits {relative}: {sorted(files)}")
            if files[relative] != digest(base / relative):
                fail(f"SRP.3 scenario_files[{relative!r}] does not bind the HEAD bytes")
        by_id = {run["id"]: run for run in receipt["runs"]}
        if set(by_id) != {"FIX.1", "FIX.2", "FIX.4"}:
            fail(f"SRP.3 runs are {sorted(by_id)}, not the three declared scenarios")
        if by_id["FIX.4"].get("command") != f"python3 -I {CHECK_REL} --self-test":
            fail(f"SRP.3 the script-route run command is {by_id['FIX.4'].get('command')!r}")
        passed, message = check_scenario_runs(base)
        if not passed:
            fail(f"SRP.3 check_scenario_runs refused the produced receipt: {message}")
        for identifier in ("FIX.1", "FIX.2", "FIX.4"):
            if identifier not in message:
                fail(f"SRP.3 check_scenario_runs passed but did not name {identifier}: {message}")
        passed_explicit, message_explicit = check_scenario_runs(
            base, {"scenario_keys": ["FIX.1", "FIX.2", "FIX.4"]}
        )
        if not passed_explicit:
            fail(f"SRP.3 check_scenario_runs refused the receipt with explicit keys: {message_explicit}")
    ok(
        "SRP.3",
        "the emitted receipt passes verify-project's check_scenario_runs at HEAD: schema, project, "
        "snapshot git_sha, source_sha and scenario_files sha256 bind the tree, every id has a passing run",
    )


def scenario_srp4() -> None:
    # (a) a scenario script mutated after the receipt.
    with tempfile.TemporaryDirectory(prefix="srp4-mutated-") as tmp:
        base = pathlib.Path(tmp)
        srp3_fixture(base)
        if run_producer(base).returncode != 0:
            fail("SRP.4 the passing fixture did not produce a receipt")
        harness = base / HARNESS_REL
        harness.write_text(harness.read_text(encoding="utf-8") + "# mutated at HEAD\n", encoding="utf-8")
        passed, message = check_scenario_runs(base)
        needle = f"a scenario file has changed since the receipt was recorded: {HARNESS_REL}"
        if passed or needle not in message:
            fail(f"SRP.4 a mutated scenario script was not refused naming it: passed={passed} {message}")
    # (b) a stale snapshot git_sha.
    with tempfile.TemporaryDirectory(prefix="srp4-stale-") as tmp:
        base = pathlib.Path(tmp)
        srp3_fixture(base)
        if run_producer(base).returncode != 0:
            fail("SRP.4 the passing fixture did not produce a receipt")
        write_json(
            base / "docs" / "design" / "data" / "manifest.json",
            {"git_sha": OTHER_SHA, "generated_at": "2026-12-27T00:00:00Z"},
        )
        passed, message = check_scenario_runs(base)
        if passed or "stale" not in message:
            fail(f"SRP.4 a stale snapshot git_sha was not refused as stale: passed={passed} {message}")
    # (c) a run recorded failed.
    with tempfile.TemporaryDirectory(prefix="srp4-failed-") as tmp:
        base = pathlib.Path(tmp)
        srp3_fixture(base)
        if run_producer(base).returncode != 0:
            fail("SRP.4 the passing fixture did not produce a receipt")
        receipt = json.loads(receipt_path(base).read_text(encoding="utf-8"))
        for run in receipt["runs"]:
            if run["id"] == "FIX.1":
                run["status"] = "failed"
                run["exit"] = 1
        write_json(receipt_path(base), receipt)
        passed, message = check_scenario_runs(base)
        if passed or "FIX.1" not in message:
            fail(f"SRP.4 a failed run was not refused naming the scenario key: passed={passed} {message}")
    # (d) a script the proof harness only names (a dispatch-table row, a sourced file, and the
    # helper that file calls) is bound, also when a line only prints it or carries it as a trailing
    # comment; a file named on a comment line, or not at all, is not.
    with tempfile.TemporaryDirectory(prefix="srp4-helper-") as tmp:
        base = pathlib.Path(tmp)
        srp3_fixture(base)
        tests = base / "scripts" / "ci" / "tests"
        harness = base / HARNESS_REL
        harness.write_text(
            HARNESS_BODY.replace(
                "fail=0\n",
                "fail=0\n"
                "# scripts/ci/tests/only_a_comment.sh\n"
                "ROOT=.\n"
                'source "$ROOT/scripts/ci/tests/sourced.sh"\n'
                'rows=("FIX.1|shell|scripts/ci/tests/row_helper.sh|x")\n'
                "true # scripts/ci/tests/trailing_comment.sh\n"
                'echo "usage: bash scripts/ci/tests/only_printed.sh" >&2\n'
                "bash scripts/ci/tests/other_suffix.bash\n"
                "python3 -I .claude/fixture_hook.py\n"
                'cat "$(git rev-parse --show-toplevel)/scripts/ci/tests/substituted.sh" >/dev/null\n',
                1,
            ),
            encoding="utf-8",
        )
        (base / ".claude").mkdir()
        (base / ".claude" / "fixture_hook.py").write_text("# fixture\n", encoding="utf-8")
        (tests / "sourced.sh").write_bytes(
            b"python3 -I scripts/ci/tests/deep.py >/dev/null\n# caf\xe9, not UTF-8\n"
        )
        (base / "scripts" / "ci" / "shared_rule.py").write_text("RULE = 1\n", encoding="utf-8")
        for name in (
            "row_helper.sh", "only_a_comment.sh", "unrelated.sh", "trailing_comment.sh",
            "only_printed.sh", "other_suffix.bash", "substituted.sh",
        ):
            (tests / name).write_text("# fixture\n", encoding="utf-8")
        (tests / "deep.py").write_text(
            "import sys\nsys.path.insert(0, 'scripts/ci')\nimport shared_rule\n", encoding="utf-8"
        )
        if run_producer(base).returncode != 0:
            fail("SRP.4 the fixture with helpers did not produce a receipt")
        for name, bound in (
            ("only_a_comment.sh", False),
            ("unrelated.sh", False),
            ("trailing_comment.sh", True),
            ("only_printed.sh", True),
            ("other_suffix.bash", True),
            ("substituted.sh", True),
            ("../shared_rule.py", True),
            ("../../../.claude/fixture_hook.py", True),
            ("row_helper.sh", True),
            ("sourced.sh", True),
            ("deep.py", True),
        ):
            target = (tests / name).resolve()
            relative = target.relative_to(base.resolve()).as_posix()
            before = target.read_bytes()
            target.write_bytes(before + b"# changed\n")
            passed, message = check_scenario_runs(base)
            target.write_bytes(before)
            if bound and (passed or f"since the receipt was recorded: {relative}" not in message):
                fail(f"SRP.4 the changed helper {name} did not make the receipt stale: {message}")
            if not bound and not passed:
                fail(f"SRP.4 the unrelated file {name} made the receipt stale: {message}")
        if not check_scenario_runs(base)[0]:
            fail("SRP.4 the restored helpers did not make the receipt valid again")
    ok(
        "SRP.4",
        "a mutated scenario script, a changed helper that script names, a stale snapshot git_sha "
        "and a failed run are each refused by check_scenario_runs naming the cause; a file named "
        "only on a comment line, or nowhere, does not make the receipt stale",
    )


def scenario_srp6() -> None:
    # (a) a helper whose path is put together at run time is refused, however the proof script
    # builds it; the same helper is recorded when a row carries its whole path.
    for title, rows in {
        "a joined path": 'part=la; bash "scripts/ci/tests/${part}te.sh"',
        "a path from the script's own folder": 'part=la; bash "$(dirname "$0")/${part}te.sh"',
        "a changed directory": "part=la; (cd scripts/ci/tests && bash ${part}te.sh)",
        "a Python helper": 'part=la; python3 -I "scripts/ci/tests/${part}te.py"',
        "a direct start": 'here=scripts/ci/tests/la; "${here}te.sh"',
    }.items():
        with tempfile.TemporaryDirectory(prefix="srp6-started-") as tmp:
            base = pathlib.Path(tmp)
            srp3_fixture(base)
            tests = base / "scripts" / "ci" / "tests"
            for name, line in (("late.sh", "#!/usr/bin/env bash"), ("late.py", "# fixture")):
                (tests / name).write_text(line + "\n", encoding="utf-8")
                (tests / name).chmod(0o755)
            harness = base / HARNESS_REL
            body = HARNESS_BODY.replace("fail=0\n", f"fail=0\n{rows}\n", 1)
            harness.write_text(body, encoding="utf-8")
            proc = run_producer(base)
            if proc.returncode != 2 or "that no scenario script declares" not in proc.stderr:
                fail(f"SRP.6 an undeclared helper ({title}) was recorded: {proc.returncode} {proc.stderr}")
            if receipt_path(base).exists():
                fail(f"SRP.6 a refused run ({title}) wrote a receipt")
            declared = "\nROWS=(scripts/ci/tests/late.sh scripts/ci/tests/late.py)\n"
            harness.write_text(body.replace("\nset -uo pipefail\n", declared, 1), encoding="utf-8")
            proc = run_producer(base)
            if proc.returncode != 0:
                fail(f"SRP.6 a declared helper ({title}) was refused: {proc.stderr}")
            files = json.loads(receipt_path(base).read_text(encoding="utf-8"))["scenario_files"]
            if not {"scripts/ci/tests/late.sh", "scripts/ci/tests/late.py"} <= set(files):
                fail(f"SRP.6 the declared helpers ({title}) are not bound: {sorted(files)}")

    # (b) a receipt without the digest of a declared helper is refused, unless its key and content
    # are on the list; a listed receipt that changes is refused again.
    with tempfile.TemporaryDirectory(prefix="srp6-omitted-") as tmp:
        base = pathlib.Path(tmp)
        srp3_fixture(base)
        helper = "scripts/ci/tests/row_helper.sh"
        (base / helper).write_text("# fixture\n", encoding="utf-8")
        harness = base / HARNESS_REL
        harness.write_text(
            HARNESS_BODY.replace("fail=0\n", f'fail=0\nrows=("FIX.1|{helper}")\n', 1),
            encoding="utf-8",
        )
        if run_producer(base).returncode != 0:
            fail("SRP.6 the fixture with a declared helper did not produce a receipt")
        receipt = json.loads(receipt_path(base).read_text(encoding="utf-8"))
        del receipt["scenario_files"][helper]
        write_json(receipt_path(base), receipt)
        verifier = load_verifier(base)
        snapshot = verifier.Snapshot(base / "docs" / "design" / "data")

        def judge(listed: dict) -> tuple[bool, str]:
            verifier.RUNS_WITHOUT_NAMED_SCRIPTS = listed
            return verifier.check_scenario_runs(snapshot, KEY, {})

        sha = hashlib.sha256(receipt_path(base).read_bytes()).hexdigest()
        passed, message = judge({})
        if passed or f"omits required scenario command file: {helper}" not in message:
            fail(f"SRP.6 a receipt that omits a declared helper was not refused: {message}")
        if not judge({KEY: sha})[0]:
            fail("SRP.6 a listed receipt was refused")
        for title, listed in {"another key": {"OTHER": sha}, "another sha": {KEY: "0" * 64}}.items():
            if judge(listed)[0]:
                fail(f"SRP.6 a receipt listed under {title} was accepted")

    # (c) the list itself: it only shrinks, names no tranche-0 project, and each entry is needed
    # and is for the receipt of the first day.
    listed = load_verifier(ROOT).RUNS_WITHOUT_NAMED_SCRIPTS
    plan = json.loads(
        (ROOT / "docs/plans/architecture/a3-remediation-plan.json").read_text(encoding="utf-8")
    )
    tranche0 = next(t["projects"] for t in plan["tranches"] if t.get("number") == 0)
    if set(listed) & set(tranche0):
        fail(f"SRP.6 a tranche-0 project is on the list: {sorted(set(listed) & set(tranche0))}")
    # The list on its first day. Remove an entry here together with the one in the verifier; never
    # add one or change its sha256: the list covers those exact receipts only.
    first = {
        "S09": "4eaeaa230384dbffa99e1978637893a228d7eef07acc7b23497ba4885bb43906",
        "S17": "09f6806bb5e5543ba1e98cee56f59b6986df74b3ad21966440e90cea44c29282",
        "T10": "766501aafd7a0d7c5bc109987460e4efc35682204e89e493fc4fbf829fcb391e",
        "T13": "2155a9b41b7c3510db97cd6b6b64c39081b195f00b76155a9439a2a327bcba4f",
        "T15": "3937ea3277eab4c533847f642969e9cdd7ebabcd80f67369766d7f131aeefbeb",
        "T16": "38c7b2edf24d6c6da0550a3019601a93cf4cded6ebf47888f0e62b7caca58f34",
        "T19": "772dde9fe92d79938e0e0f19ff9f55aea8ea21ed41733bd96a433c1801d5f769",
        "T3": "8b5ec668e72f534ce387ad3bbd81698e8589e3e7a2399f1c95004ed9deb45b32",
        "T4": "fd3ac4ee2bce6ec7c371011990bdd2029de9158236d36122f55622f5d101fd76",
        "T5": "75f7f94fd106a9f7d07559f694c1bea1c315dac473725db10b2dcef0e95bde11",
        "T6": "3fbf8d9ee9b6e7022bc4b881d421d2d7b9a5c67541441c67a477408c3adfce05",
        "T7": "a4559b591d6c227ef68f8fef24045530e9ebc82db0d5500a9232ada2f0ddb89f",
        "T8": "a9e622726b7005c811697734d47a453523417c783b0fed6030b9641e8a9c7168",
        "T9": "4aa393d735ecb90452669291bc49da724c6059d7245f2ea42c71d7f98b01a31c",
    }
    for key, sha in listed.items():
        if first.get(key) != sha:
            fail(f"SRP.6 the entry of {key} is new or was changed: remove it from RUNS_WITHOUT_NAMED_SCRIPTS")
        body = (ROOT / "docs" / "evidence" / "rework" / key / "scenario-runs.json").read_bytes()
        if hashlib.sha256(body).hexdigest() != sha:
            fail(f"SRP.6 {key} was recorded again: remove its entry from RUNS_WITHOUT_NAMED_SCRIPTS")
        manifest_path = f"acceptance/programme/{key}.toml"
        verifier = load_verifier(ROOT)
        verifier.RUNS_WITHOUT_NAMED_SCRIPTS = {}
        without = verifier._scenario_files_problems(
            json.loads(body), ROOT, manifest=tomllib.loads((ROOT / manifest_path).read_text("utf-8")),
            manifest_relative=manifest_path,
        )
        if not any("named by a scenario command script" in problem for problem in without):
            fail(f"SRP.6 {key} needs no entry: remove it from RUNS_WITHOUT_NAMED_SCRIPTS")
    ok(
        "SRP.6",
        "a repository script a proof script starts without declaring its whole path is refused, and "
        "a receipt that omits a declared one is refused unless its key and sha256 are on the list, "
        "which holds only the unchanged receipts that need it and no tranche-0 project",
    )


def scenario_srp5() -> None:
    harness = ROOT / "scripts" / "ci" / "tests" / "scenario_runs_producer.sh"
    text = harness.read_text(encoding="utf-8")
    for identifier in ("SRP.1", "SRP.2", "SRP.3", "SRP.4", "SRP.5", "SRP.6"):
        if f"# @verify={identifier} " not in text:
            fail(f"SRP.5 the fixture does not declare @verify={identifier}")
    if 'only="${1:-}"' not in text or '""|SRP.1|SRP.2|SRP.3|SRP.4|SRP.5|SRP.6)' not in text:
        fail("SRP.5 the fixture does not accept the empty argument (runs every scenario)")
    wiring = ROOT / "scripts" / "ci" / "tests" / "ci_wiring.sh"
    if "bash scripts/ci/tests/scenario_runs_producer.sh" not in wiring.read_text(encoding="utf-8"):
        fail("SRP.5 scripts/ci/tests/ci_wiring.sh does not call scenario_runs_producer.sh")
    workflow = (ROOT / ".github" / "workflows" / "ci-public.yml").read_text(encoding="utf-8")
    if "bash scripts/ci/tests/ci_wiring.sh" not in workflow:
        fail("SRP.5 the checks-fast job of ci-public.yml does not run scripts/ci/tests/ci_wiring.sh")
    audit = subprocess.run(
        [
            sys.executable,
            "-I",
            str(ROOT / "scripts" / "ci" / "verify_id_audit.py"),
            "--fail-on",
            "missing-id",
            "--json",
            str(harness),
        ],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    if audit.returncode != 0:
        fail(f"SRP.5 verify_id_audit reported a missing-id in the fixture: {audit.stdout.strip()} {audit.stderr.strip()}")
    ok(
        "SRP.5",
        "the producer fixture declares SRP.1–SRP.6, runs every scenario with no argument, is called "
        "by the checks-fast fixture roll-up ci_wiring.sh and its ids audit clean",
    )


SCENARIOS = {
    "SRP.1": scenario_srp1,
    "SRP.2": scenario_srp2,
    "SRP.3": scenario_srp3,
    "SRP.4": scenario_srp4,
    "SRP.5": scenario_srp5,
    "SRP.6": scenario_srp6,
}

selected = [ONLY] if ONLY else list(SCENARIOS)
for identifier in selected:
    SCENARIOS[identifier]()
PY
