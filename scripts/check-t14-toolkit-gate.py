#!/usr/bin/env python3
"""The T14 estate-toolkits gate as an executable instrument.

`acceptance/programme/T14.toml` declares the gate:

    each published toolkit has a probe and one live call; `scientific_processor` is scaled up
    for its probe and one live call, then scaled back; a zero-use report exists; a backend
    outage unbinds new runs and in-flight runs finish

This script binds every clause of that gate to the named tests in the repository that prove it
and to the checked-in live receipts under `docs/evidence/t14/live/`. It can also prove that a
recorded test run belongs to the current HEAD and the current test files.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named test
               exists in its named file, the live receipts the gate relies on are present and
               non-empty, and the manifest binds this check (no cargo)
  --check      validate the sha-bound recorded run under
               docs/evidence/rework/T14-toolkit-gate.json against HEAD and the current test files

Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path
import importlib.util


def _load_gate_evidence():
    spec = importlib.util.spec_from_file_location(
        "gate_evidence", Path(__file__).resolve().parent / "ci" / "gate_evidence.py"
    )
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


gate_evidence = _load_gate_evidence()


def _gate_prefix() -> str:
    return str(globals().get("CHECK_ID") or Path(__file__).name)


def _gate_binding_payload() -> dict:
    return gate_evidence.binding_payload(
        globals().get("ROOT", Path(__file__).resolve().parent.parent), globals()
    )


def _emit_gate_binding() -> int:
    try:
        payload = _gate_binding_payload()
    except Exception as error:
        print(f"{_gate_prefix()}: cannot compute binding: {error}", file=sys.stderr)
        return 1
    print(json.dumps(payload, indent=2, sort_keys=True))
    return 0

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "acceptance" / "programme" / "T14.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T14-toolkit-gate.json"
LIVE = ROOT / "docs" / "evidence" / "t14" / "live"
TOOLKITS = ROOT / "seed" / "toolkits"
CHECK_ID = "T14-toolkit-gate"

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "each published toolkit has a probe and one live call": (
        (
            "crates/actions/tests/t14_live_receipts.rs",
            "every_published_toolkit_carries_a_live_probe_and_one_live_call",
        ),
        (
            "crates/actions/tests/t14_live_receipts.rs",
            "every_internal_published_toolkit_carries_a_serve_route_receipt",
        ),
        (
            "crates/actions/tests/t14_live_receipts.rs",
            "the_lean4_toolkit_carries_its_2026_12_07_receipts",
        ),
        (
            "crates/actions/tests/t14_live_receipts.rs",
            "the_discovery_toolkit_is_published_with_its_dated_receipts",
        ),
        (
            "crates/actions/tests/t14_live_receipts.rs",
            "the_unlimited_svg_toolkit_carries_its_2026_12_13_receipts",
        ),
        (
            "crates/actions/tests/t14_live_receipts.rs",
            "the_recorded_ops_receipt_is_the_serve_routes_own_answer",
        ),
        (
            "crates/actions/tests/estate_toolkits.rs",
            "the_scientific_toolkit_publishes_published_and_calls",
        ),
        (
            "crates/actions/tests/estate_toolkits.rs",
            "a_probe_green_toolkit_is_callable",
        ),
    ),
    (
        "`scientific_processor` is scaled up for its probe and one live call, then scaled back"
    ): (
        (
            "crates/actions/tests/t14_live_receipts.rs",
            "the_scale_zero_use_and_outage_receipts_exist",
        ),
        (
            "crates/actions/tests/t14_live_receipts.rs",
            "the_scale_receipt_checker_refuses_a_hollow_one_line_receipt",
        ),
    ),
    "a zero-use report exists": (
        (
            "crates/actions/tests/estate_toolkits.rs",
            "the_zero_use_report_flags_only_uncalled_tools",
        ),
    ),
    "a backend outage unbinds new runs and in-flight runs finish": (
        (
            "crates/actions/tests/estate_toolkits.rs",
            "a_failed_probe_unbinds_and_the_call_is_409",
        ),
        (
            "crates/actions/tests/estate_toolkits.rs",
            "an_in_flight_run_finishes_after_the_unbind",
        ),
    ),
}

#: the file-qualified test filters a recorded run must carry, in order.
TESTS: tuple[str, ...] = tuple(
    f"{path}::{name}"
    for clause in CLAUSES.values()
    for path, name in clause
)

#: every test file the gate names, in first-seen order.
TEST_FILES: tuple[str, ...] = tuple(dict.fromkeys(path for path, _ in sum(CLAUSES.values(), ())))

#: the scientific scale receipts and the direction each proves (OPSP1.1).
SCALE_RECEIPTS: tuple[tuple[str, str], ...] = (
    ("23-scale-zero.log", "scale-down"),
    ("24-scale-up.log", "scale-up"),
    ("29-scale-restore.log", "scale-restore"),
    ("34-scale-restore-2.log", "scale-restore"),
)

#: the scientific scale/outage drill receipts the manifest test asserts exist.
REQUIRED_RECEIPTS: tuple[str, ...] = tuple(name for name, _ in SCALE_RECEIPTS) + (
    "32-probe-outage-2.json",
    "33-call-outage-2.json",
)


def parse_scale_receipt(text: str, direction: str) -> tuple[dict[str, str], list[str]]:
    """Parse one structured scale receipt and validate its content (OPSP1.1).

    Required fields: `deployment`, `replicas_before`, `replicas_after`, `command`. A hollow
    one-line `deployment.apps/scientific-processor scaled` log is refused and the problems
    name the missing replica counts and command. A scale-down moves to zero; a scale-up or
    scale-restore moves back above zero.
    """
    fields: dict[str, str] = {}
    for line in text.splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        if ":" in line:
            key, value = line.split(":", 1)
            fields[key.strip().lower()] = value.strip()
    problems: list[str] = []
    deployment = fields.get("deployment", "")
    if not deployment:
        problems.append("missing deployment (the deployment name)")
    elif "scientific-processor" not in deployment:
        problems.append(f"deployment {deployment!r} does not name scientific-processor")
    before = fields.get("replicas_before")
    after = fields.get("replicas_after")
    before_count = int(before) if before and before.isdigit() else None
    after_count = int(after) if after and after.isdigit() else None
    if before_count is None:
        problems.append("missing replicas_before (replica count before)")
    if after_count is None:
        problems.append("missing replicas_after (replica count after)")
    command = fields.get("command", "")
    if not command:
        problems.append("missing command (the exact command executed)")
    else:
        if "scale" not in command or "scientific-processor" not in command:
            problems.append(
                f"command {command!r} does not name the scientific-processor scale operation"
            )
        if after_count is not None and not (
            f"--replicas={after_count}" in command
            or f"--replicas {after_count}" in command
        ):
            problems.append(
                f"command {command!r} does not carry the recorded replicas_after {after_count}"
            )
    if before_count is not None and after_count is not None:
        if direction == "scale-down":
            if not (before_count > 0 and after_count == 0):
                problems.append(
                    f"scale-down must move replicas to zero (before {before_count}, after {after_count})"
                )
        elif direction in ("scale-up", "scale-restore"):
            if not (before_count == 0 and after_count > 0):
                problems.append(
                    f"{direction} must move replicas back above zero (before {before_count}, after {after_count})"
                )
        else:
            problems.append(f"unknown scale direction {direction!r}")
    return fields, problems


def scale_receipt_self_test() -> list[str]:
    """Fixture: a hollow one-line receipt is refused naming the counts and command (OPSP1.2)."""
    problems: list[str] = []
    _, hollow = parse_scale_receipt("deployment.apps/scientific-processor scaled\n", "scale-down")
    joined = "; ".join(hollow)
    for needle in ("missing replicas_before", "missing replicas_after", "missing command"):
        if needle not in joined:
            problems.append(f"scale-receipt fixture: the hollow refusal does not name {needle!r}")
    _, empty = parse_scale_receipt("", "scale-down")
    if not any("missing replicas_before" in item for item in empty):
        problems.append("scale-receipt fixture: an empty receipt is not refused")
    good = (
        "deployment: deployment.apps/scientific-processor\n"
        "replicas_before: 1\n"
        "replicas_after: 0\n"
        "command: kubectl -n scientific-processor scale deployment/scientific-processor --replicas=0\n"
    )
    _, good_problems = parse_scale_receipt(good, "scale-down")
    if good_problems:
        problems.append(f"scale-receipt fixture: a valid scale-down receipt was refused: {good_problems}")
    _, wrong = parse_scale_receipt(good, "scale-up")
    if not wrong:
        problems.append("scale-receipt fixture: a scale-down receipt was accepted as a scale-up")
    restore = (
        "deployment: deployment.apps/scientific-processor\n"
        "replicas_before: 0\n"
        "replicas_after: 1\n"
        "command: kubectl -n scientific-processor scale deployment/scientific-processor --replicas=1\n"
    )
    _, restore_problems = parse_scale_receipt(restore, "scale-restore")
    if restore_problems:
        problems.append(f"scale-receipt fixture: a valid restore receipt was refused: {restore_problems}")
    return problems


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def read_json(path: Path) -> object:
    return json.loads(read_text(path))


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"t14-toolkit-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"t14-toolkit-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [part.strip() for part in gate.split(";") if part.strip()]


def defined_tests(source: str) -> set[str]:
    """Every function directly preceded by a `#[test]` / `#[tokio::test…]` attribute."""
    return set(
        re.findall(
            r"#\[(?:tokio::test|test)(?:\([^)]*\))?\]\s*(?:#\[[^\]]*\]\s*)*"
            r"(?:pub\s+)?(?:async\s+)?fn\s+(\w+)\s*\(",
            source,
        )
    )


def digest(blob: bytes) -> str:
    return hashlib.sha256(blob).hexdigest()


def current_head() -> str:
    completed = subprocess.run(
        ["git", "rev-parse", "HEAD"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    if completed.returncode != 0:
        raise SystemExit(f"t14-toolkit-gate: git rev-parse HEAD failed: {completed.stderr.strip()}")
    return completed.stdout.strip()


def mapping_problems() -> list[str]:
    """The gate's shape: every manifest clause mapped, every named test defined in its file."""
    problems: list[str] = []
    declared = manifest_clauses()
    if not declared:
        problems.append("the manifest declares no gate")
    for clause in declared:
        if clause not in CLAUSES:
            problems.append(f"manifest gate clause {clause!r} maps to no test")
    for clause in CLAUSES:
        if clause not in declared:
            problems.append(f"clause {clause!r} is not a clause of the manifest gate")
    seen: dict[str, str] = {}
    sources: dict[str, set[str]] = {}
    for clause, entries in CLAUSES.items():
        if not entries:
            problems.append(f"clause {clause!r} maps to no test")
        for path, name in entries:
            if path not in sources:
                file_path = ROOT / path
                if not file_path.is_file():
                    problems.append(f"{path} is missing")
                    sources[path] = set()
                else:
                    sources[path] = defined_tests(read_text(file_path))
            if name not in sources[path]:
                problems.append(f"{name} is not defined in {path}")
            if name in seen:
                problems.append(f"{name} is mapped to both {seen[name]!r} and {clause!r}")
            seen[name] = clause
    return problems


def binding_problems() -> list[str]:
    """The manifest must bind this check into its gate_checks."""
    problems: list[str] = []
    data = manifest()
    project = data.get("project", {})
    gate_checks = project.get("gate_checks")
    if not isinstance(gate_checks, list) or CHECK_ID not in gate_checks:
        problems.append(f"{CHECK_ID} is not in the manifest gate_checks")
    rows = [check for check in data.get("check", []) if str(check.get("id")) == CHECK_ID]
    if len(rows) != 1:
        problems.append(f"the manifest carries {len(rows)} check row(s) with id {CHECK_ID}")
    elif str(rows[0].get("kind")) != "command":
        problems.append(f"{CHECK_ID} is not a command check")
    elif "check-t14-toolkit-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-t14-toolkit-gate.py --self-test")
    return problems


def dated_dirs() -> list[Path]:
    """Every dated gate run carrying a probe or a recorded call, newest first."""
    if not LIVE.is_dir():
        return []
    dirs = []
    for path in LIVE.iterdir():
        if not path.is_dir():
            continue
        has_probe = (path / "01-probe.json").is_file()
        has_call = any(
            entry.name.startswith("14-call-")
            and entry.name.endswith(".json")
            and entry.is_file()
            for entry in path.iterdir()
        )
        if has_probe or has_call:
            dirs.append(path)
    return sorted(dirs, reverse=True)


def published_toolkits() -> list[dict]:
    rows = []
    for path in sorted(TOOLKITS.glob("*.json")):
        data = read_json(path)
        if isinstance(data, dict) and data.get("status") == "published":
            rows.append(data)
    return rows


def receipt_problems() -> list[str]:
    """The live receipts the declared gate relies on: probe, call, scale, zero-use, outage."""
    problems: list[str] = []
    days = dated_dirs()
    if not days:
        try:
            label = LIVE.relative_to(ROOT)
        except ValueError:
            label = LIVE
        return [f"no dated gate run under {label}"]

    # Clause 1: each published toolkit has a live probe and one live call. An internal toolkit
    # has no HTTP destination; its "live" is the serve route's tools.call answer.
    toolkits = published_toolkits()
    if not toolkits:
        problems.append("seed/toolkits declares no published toolkit")
    for toolkit in toolkits:
        key = str(toolkit.get("key"))
        if toolkit.get("destination") == "internal":
            proved = False
            for day in days:
                receipt_path = day / f"14-call-{key}.json"
                input_path = day / f"14-call-{key}-input.json"
                if not receipt_path.is_file() or receipt_path.stat().st_size == 0:
                    continue
                if not input_path.is_file():
                    continue
                try:
                    receipt = read_json(receipt_path)
                    request = read_json(input_path)
                except json.JSONDecodeError:
                    continue
                if not isinstance(receipt, dict) or not isinstance(request, dict):
                    continue
                # `tools.call` addresses a tool by `<toolkit>.<tool key>`; the action it
                # dispatches can be a different family name (e.g. ops.pods -> ops.k8s_pods).
                tool_names = {
                    f"{key}.{tool.get('key')}"
                    for tool in toolkit.get("tools") or []
                    if isinstance(tool, dict)
                    and isinstance(tool.get("key"), str)
                    and bool(tool.get("key"))
                }
                envelope = (
                    receipt.get("route") == "serve"
                    and receipt.get("action") == "tools.call"
                    and isinstance(receipt.get("request_id"), str)
                    and bool(receipt.get("request_id"))
                    and isinstance(receipt.get("duration_ms"), int)
                    and isinstance(receipt.get("output"), dict)
                    and bool(receipt.get("output"))
                )
                asked = (
                    str(request.get("input", {}).get("tool")) in tool_names
                    and isinstance(request.get("input", {}).get("run_id"), str)
                    and bool(request.get("input", {}).get("run_id"))
                )
                if envelope and asked:
                    proved = True
                    break
            if not proved:
                problems.append(
                    f"published internal toolkit {key!r} has no serve-route receipt "
                    f"(14-call-{key}.json and -input.json)"
                )
            continue

        live = False
        for day in days:
            probe_path = day / "01-probe.json"
            if not probe_path.is_file():
                continue
            try:
                probe = read_json(probe_path)
            except json.JSONDecodeError:
                continue
            rows = probe.get("toolkits") if isinstance(probe, dict) else None
            if isinstance(rows, list) and any(
                isinstance(row, dict)
                and row.get("key") == key
                and row.get("probe") == "live"
                for row in rows
            ):
                live = True
                break
        if not live:
            problems.append(f"published toolkit {key!r} has no live probe in a dated gate run")

        called = False
        for day in days:
            call_path = day / f"14-call-{key}.json"
            if not call_path.is_file() or call_path.stat().st_size == 0:
                continue
            try:
                call = read_json(call_path)
            except json.JSONDecodeError:
                continue
            if isinstance(call, dict) and call:
                called = True
                break
        if not called:
            problems.append(f"published toolkit {key!r} has no non-empty live-call receipt")

    # Clause 2: scientific_processor scaled up for its probe and call, then scaled back.
    # Each scale receipt records the deployment, replicas before and after and the exact
    # command; a hollow one-line "scaled" log is refused naming the missing counts and command.
    for name, direction in SCALE_RECEIPTS:
        path = LIVE / name
        if not path.is_file():
            problems.append(f"missing receipt docs/evidence/t14/live/{name}")
            continue
        try:
            content = read_text(path)
        except OSError as error:
            problems.append(f"receipt docs/evidence/t14/live/{name} is unreadable: {error}")
            continue
        _, receipt_problems = parse_scale_receipt(content, direction)
        for problem in receipt_problems:
            problems.append(f"receipt docs/evidence/t14/live/{name}: {problem}")
    for name in ("32-probe-outage-2.json", "33-call-outage-2.json"):
        path = LIVE / name
        if not path.is_file():
            problems.append(f"missing receipt docs/evidence/t14/live/{name}")
        elif path.stat().st_size == 0:
            problems.append(f"receipt docs/evidence/t14/live/{name} is empty")
    scientific_call = LIVE / "2026-11-26" / "14-call-scientific.json"
    try:
        call = read_json(scientific_call)
    except (FileNotFoundError, json.JSONDecodeError):
        call = None
    if not isinstance(call, dict) or call.get("pooled_effect") is None:
        problems.append("the scientific live-call receipt carries no pooled effect answer")

    # Clause 3: a zero-use report exists and lists rows.
    usage_path = LIVE / "2026-11-26" / "02b-zero-use-after.json"
    try:
        usage = read_json(usage_path)
    except (FileNotFoundError, json.JSONDecodeError):
        usage = None
    rows = usage.get("rows") if isinstance(usage, dict) else None
    if not isinstance(rows, list) or not rows:
        problems.append("the zero-use report carries no rows")

    # Clause 4: a backend outage unbinds new runs (in-flight finish is the Rust test).
    outage_probe = LIVE / "32-probe-outage-2.json"
    try:
        probe = read_json(outage_probe)
    except (FileNotFoundError, json.JSONDecodeError):
        probe = None
    unreachable = False
    if isinstance(probe, dict):
        for row in probe.get("toolkits") or []:
            if (
                isinstance(row, dict)
                and row.get("probe") == "unreachable"
                and isinstance(row.get("bindings_disabled"), int)
                and row.get("bindings_disabled") >= 1
            ):
                unreachable = True
                break
    if not unreachable:
        problems.append("the outage probe receipt records no unreachable toolkit whose bindings were disabled")
    if not (LIVE / "33-call-outage-2.json").is_file() or (
        LIVE / "33-call-outage-2.json"
    ).stat().st_size == 0:
        problems.append("the outage call receipt is missing or empty")
    return problems


def self_test() -> int:
    problems = (
        mapping_problems()
        + binding_problems()
        + scale_receipt_self_test()
        + receipt_problems()
    )
    if problems:
        for problem in problems:
            print(f"t14-toolkit-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t14-toolkit-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound"
    )
    return 0


def check() -> int:
    """The evidence must belong to HEAD, the current test files and the named tests."""
    if not EVIDENCE.is_file():
        print(
            f"t14-toolkit-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; record a run at a "
            "declared sha",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"t14-toolkit-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    problems: list[str] = []
    if evidence.get("commit") != current_head():
        problems.append(
            f"the evidence is bound to {evidence.get('commit')!r}, not HEAD {current_head()}"
        )
    if evidence.get("filters") != list(TESTS):
        problems.append("the evidence's filters are not the gate's named tests")
    if evidence.get("exit") != 0:
        problems.append(f"the recorded run exited {evidence.get('exit')!r}, not 0")
    if evidence.get("tests_passed") != list(TESTS):
        problems.append("the recorded run did not pass every named test")
    recorded_files = evidence.get("test_files")
    if not isinstance(recorded_files, dict):
        problems.append("the evidence carries no test file digests")
    else:
        expected = {
            path: f"sha256:{digest((ROOT / path).read_bytes())}" for path in TEST_FILES
        }
        if recorded_files != expected:
            problems.append("a test file has changed since the recorded run")
    if not re.fullmatch(r"sha256:[0-9a-f]{64}", str(evidence.get("output_digest") or "")):
        problems.append("the evidence carries no sha256 output digest")
    problems.extend(mapping_problems())
    problems.extend(receipt_problems())
    if problems:
        for problem in problems:
            print(f"t14-toolkit-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t14-toolkit-gate: evidence at {evidence['commit']} covers all {len(TESTS)} named tests"
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--self-test", action="store_true", help="check the mapping without cargo")
    mode.add_argument("--check", action="store_true", help="validate the recorded evidence")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    return check()




# ── gate integrity wiring (issue #3130): binding, ignored tests, content-bound --check ──────
def _emit_gate_binding_entry():
    return _emit_gate_binding()

_gate_original_mapping_problems = mapping_problems


def mapping_problems(*args, **kwargs):
    problems = list(_gate_original_mapping_problems(*args, **kwargs))
    root = kwargs.get("root") or globals().get("ROOT") or Path(__file__).resolve().parent.parent
    try:
        problems.extend(
            gate_evidence.ignored_test_problems(
                root, gate_evidence.mapped_refs(globals())
            )
        )
    except OSError:
        pass
    return problems

def check(*args, **kwargs):
    root = globals().get("ROOT", Path(__file__).resolve().parent.parent)
    receipt_override = args[0] if args else kwargs.get("receipt_path")
    problems = list(
        gate_evidence.project_receipt_problems(root, globals(), receipt_path=receipt_override)
    )
    if "mapping_problems" in globals():
        try:
            problems.extend(mapping_problems())
        except Exception as error:
            problems.append(str(error))
    if "binding_problems" in globals():
        try:
            problems.extend(binding_problems())
        except Exception as error:
            problems.append(str(error))
    if problems:
        for problem in problems:
            print(f"{_gate_prefix()}: {problem}", file=sys.stderr)
        return 1
    tests = globals().get("TESTS") or gate_evidence.mapped_refs(globals())
    print(
        f"{_gate_prefix()}: the receipt records content-bound evidence over all "
        f"{len(tests)} tests"
    )
    return 0

_gate_original_main = main
_GATE_MAIN_TAKES_ARGV = getattr(main, "__code__", None) is not None and main.__code__.co_argcount >= 1


def main(argv=None):
    args = list(sys.argv[1:] if argv is None else argv)
    if "--binding" in args:
        return _emit_gate_binding_entry()
    if False and "--check" in args:
        return _gate_generic_check()
    evidence_path = None
    if False is False and "--evidence" in args:
        index = args.index("--evidence")
        if index + 1 < len(args):
            evidence_path = args[index + 1]
            args = args[:index] + args[index + 2:]
        else:
            args = args[:index]
    if evidence_path is not None:
        globals()["EVIDENCE"] = Path(evidence_path)
    if _GATE_MAIN_TAKES_ARGV:
        return _gate_original_main(args if argv is not None else args)
    saved_argv = sys.argv
    sys.argv = [saved_argv[0], *args]
    try:
        return _gate_original_main()
    finally:
        sys.argv = saved_argv


if __name__ == "__main__":
    raise SystemExit(main())
