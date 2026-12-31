#!/usr/bin/env bash
# conveyor — acceptance proof harness of project 2013-THE-RESEARCHER-TOOL-SCHEMAS (#4583).
#
# An offline consistency check, not proof that a CI run happened. An `ok` line means: the committed
# CI-evidence pin names a numeric run id and a head commit in this branch's history, records this
# scenario's Rust test as passed with that test's own PASS line, and neither the test file nor the
# files it covers have changed since. Nothing here asks GitHub whether the run exists, runs a Rust
# test or compiles. A scenario whose test has no such record FAILS here.
#
# @verify=TOOLSCHEMA.1 every researcher tool carries its registered action's input schema
# @verify=TOOLSCHEMA.2 the seven schemas are closed objects
# TOOLSCHEMA.3, TOOLSCHEMA.4 and BOARDREPAIR.1 carry their @verify tag on the Rust test itself: a
# changed scenario binds exactly one tagged file.
#
# Usage: bash scripts/ci/tests/researcher_tool_schemas_acceptance_proof.sh [<scenario-id>]
#        bash scripts/ci/tests/researcher_tool_schemas_acceptance_proof.sh --controls
#   --controls builds a fixture tree whose pin covers every scenario, then forges the pin and edits
#   the bound files in turn and requires the check to fail. The edits show only that ANY change to
#   a bound file voids the pin; they say nothing about how the Rust tests or the code behave.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

python3 -I - "$@" <<'PY'
from __future__ import annotations

import importlib.util
import json
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path.cwd()
KEY = "2013-THE-RESEARCHER-TOOL-SCHEMAS"
CHECK = "2013-ci-evidence"
PIN = f"docs/evidence/rework/{KEY}/ci-evidence.json"
NAME = "researcher_tool_schemas_acceptance_proof"

TESTS = "crates/actions/tests/"
TOOLS = "crates/workflow/src/blog_research.rs"
INPUTS = "crates/domain/src/research_evidence.rs"
ACTIONS = "crates/actions/src/integrations/research_evidence.rs"
EXECUTOR = "crates/actions/src/workflow/agent.rs"
CHARTER = "crates/actions/src/development.rs"
SCHEMA_TEST = TESTS + "blog_evidence.rs::researcher_tool_schemas_are_the_registered_input_schemas"

# id -> (the Rust test that exercises it, the files it covers, what it shows)
SCENARIOS = {
    "TOOLSCHEMA.1": (
        SCHEMA_TEST,
        [TOOLS, INPUTS],
        "every researcher tool carries its registered action's input schema",
    ),
    "TOOLSCHEMA.2": (SCHEMA_TEST, [TOOLS, INPUTS], "the seven schemas are closed objects"),
    "TOOLSCHEMA.3": (
        TESTS + "agent_run.rs::the_executor_refuses_a_tool_outside_the_research_surface",
        [EXECUTOR, TOOLS],
        "the executor refuses a tool outside the surface and dispatches nothing",
    ),
    "TOOLSCHEMA.4": (
        TESTS
        + "research_evidence.rs::"
        + "every_researcher_action_accepts_a_valid_input_and_refuses_a_malformed_one",
        [ACTIONS, INPUTS],
        "every research action accepts a valid input and refuses a malformed one",
    ),
    "BOARDREPAIR.1": (
        TESTS
        + "development_project.rs::"
        + "charter_replay_repairs_a_missing_board_for_a_derived_uppercase_key",
        [CHARTER],
        "a charter replay on a derived uppercase key heals the missing board",
    ),
}


def load(name: str, relative: str):
    spec = importlib.util.spec_from_file_location(name, ROOT / relative)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


verifier = load("verify_project", "scripts/verify-project.py")
producer = load("ci_evidence_pin", "scripts/ci/ci_evidence_pin.py")


def git(*arguments: str) -> subprocess.CompletedProcess:
    return subprocess.run(["git", *arguments], cwd=ROOT, capture_output=True, text=True, check=False)


def identity_problems(pin: dict) -> list[str]:
    """Whether the pin names a plausible run: a numeric id at a commit this branch contains."""
    found = []
    if not re.fullmatch(r"[1-9][0-9]*", str(pin.get("run_id") or "")):
        found.append(f"the pin's run id {pin.get('run_id')!r} is not a number")
    head = str(pin.get("head_sha") or "")
    if not re.fullmatch(r"[0-9a-f]{40}", head):
        found.append(f"the pin's head {head!r} is not a full commit id")
    elif git("merge-base", "--is-ancestor", head, "HEAD").returncode != 0:
        found.append(f"the pin's head {head} is not an ancestor of HEAD")
    return found


def problems(identifier: str, root: Path) -> list[str]:
    """Why the pin in `root` does not cover the scenario; empty when it does."""
    test, subjects, _ = SCENARIOS[identifier]
    path = root / PIN
    if not path.is_file():
        return [f"no CI run is recorded at {PIN}"]
    pin = json.loads(path.read_text(encoding="utf-8"))
    if test not in (pin.get("filters") or []):
        return [f"not proved: no recorded CI run covers {test}"]
    found = verifier.ci_evidence_pin_problems(
        pin, path, root=root, required_filters=[test], project_key=KEY, check_id=CHECK
    )
    found += identity_problems(pin)
    if producer.passed_filters(str(pin.get("stdout") or ""), [test], root) != [test]:
        found.append("the recorded output holds no PASS line for the test")
    unbound = [item for item in subjects if item not in (pin.get("source_files") or {})]
    if unbound:
        found.append("the pin does not bind " + ", ".join(unbound))
    return found


def prove(identifiers: list[str]) -> int:
    failed = 0
    for identifier in identifiers:
        test, _, shows = SCENARIOS[identifier]
        found = problems(identifier, ROOT)
        if found:
            failed += 1
            print(f"FAIL: {identifier} {'; '.join(found)}")
        else:
            run = json.loads((ROOT / PIN).read_text(encoding="utf-8"))["run_id"]
            print(f"ok: {identifier} {shows} — the pin records {test} as passed in run {run}")
    if failed:
        print(f"{NAME}: {failed} of {len(identifiers)} not proved", file=sys.stderr)
        return 1
    print(f"{NAME}: {len(identifiers)} ok")
    return 0


GATE = "if tool_permitted(&allowed, &call.name) {"
HEAL = "if boards.is_empty() && takes_work {"
# Edits to bound files. Each fails through the pin's file digest, whatever the edit means.
# (the scenario that must fail, what is edited, the file, the text, its replacement)
MUTATIONS = [
    ("TOOLSCHEMA.3", "the gate is negated", EXECUTOR, GATE, GATE.replace("if ", "if !")),
    ("TOOLSCHEMA.3", "the gate is bypassed", EXECUTOR, GATE, GATE.replace("if ", "if true || ")),
    ("TOOLSCHEMA.3", "the gate is commented out", EXECUTOR, GATE, "if true { // " + GATE),
    (
        "TOOLSCHEMA.1",
        "a tool's parameters are a permissive object",
        TOOLS,
        '"parameters": tool_parameters(name)',
        '"parameters": {"type": "object", "properties": {}}',
    ),
    (
        "TOOLSCHEMA.2",
        "the inputs accept unknown fields",
        INPUTS,
        "#[serde(deny_unknown_fields)]\n",
        "",
    ),
    (
        "TOOLSCHEMA.4",
        "an action ignores its input type",
        ACTIONS,
        "input: PapersSearchIn",
        "input: serde_json::Value",
    ),
    ("BOARDREPAIR.1", "board repair is disabled", CHARTER, HEAL, "if false {"),
]


def controls() -> int:
    tests = sorted({row[0] for row in SCENARIOS.values()})
    subjects = sorted({item for row in SCENARIOS.values() for item in row[1]})
    sha = git("rev-parse", "HEAD").stdout.strip()
    log = "\n".join(
        f"PASS [   0.1s] ( {index}/{len(tests)}) fixture::integration "
        f"{Path(test.split('::')[0]).stem}::{test.split('::')[1]}"
        for index, test in enumerate(tests, start=1)
    )
    failed = 0
    with tempfile.TemporaryDirectory(prefix="toolschema-controls-") as scratch:
        base = Path(scratch) / "base"
        for relative in {test.split("::")[0] for test in tests} | set(subjects):
            (base / relative).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / relative, base / relative)

        def pin(stdout: str) -> dict:
            run = {
                "run_id": "1",
                "head_sha": sha,
                "conclusion": "success",
                "tests_passed": tests,
                "stdout": stdout,
            }
            document, refused = producer.build_pin(
                project=KEY,
                check_id=CHECK,
                merge_sha=sha,
                filters=tests,
                run=run,
                tree_root=base,
                source_files=subjects,
                ran_at="",
            )
            if document is None:
                raise SystemExit(f"{NAME}: the fixture pin was refused: {refused}")
            return document

        def write(document: dict) -> None:
            (base / PIN).parent.mkdir(parents=True, exist_ok=True)
            (base / PIN).write_text(json.dumps(document), encoding="utf-8")

        def expect(label: str, identifier: str, must_fail: bool) -> None:
            nonlocal failed
            found = problems(identifier, base)
            good = bool(found) is must_fail
            failed += 0 if good else 1
            print(f"{'control ok' if good else 'CONTROL FAILED'}: {identifier} {label}: "
                  f"{found[0] if found else 'proved'}")

        for identifier, (test, _, _) in SCENARIOS.items():
            write(pin(log))
            expect("the unbroken subject", identifier, False)
            write(pin("\n".join(line for line in log.splitlines() if test.split("::")[1] not in line)))
            expect("the PASS line is missing", identifier, True)
            for label, forged in (
                ("the run id is not a number", {"run_id": "fixture"}),
                ("the head is no commit of this branch", {"head_sha": "f" * 40, "commit": "f" * 40}),
            ):
                write({**pin(log), **forged})
                expect(label, identifier, True)
        write(pin(log))
        for identifier, label, relative, text, broken in MUTATIONS:
            target = base / relative
            original = target.read_text(encoding="utf-8")
            if text not in original:
                failed += 1
                print(f"CONTROL FAILED: {identifier} {label}: {relative} has no {text!r}")
                continue
            target.write_text(original.replace(text, broken), encoding="utf-8")
            expect(label, identifier, True)
            target.write_text(original, encoding="utf-8")
    print(f"{NAME}: controls {'FAILED' if failed else 'ok'}")
    return 1 if failed else 0


arguments = sys.argv[1:]
if arguments == ["--controls"]:
    raise SystemExit(controls())
if len(arguments) > 1 or (arguments and arguments[0] not in SCENARIOS):
    print(f"{NAME}: unknown scenario: {' '.join(arguments)}", file=sys.stderr)
    raise SystemExit(2)
raise SystemExit(prove(arguments or list(SCENARIOS)))
PY
