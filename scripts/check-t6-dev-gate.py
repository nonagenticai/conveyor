#!/usr/bin/env python3
"""The T6 development-project gate as an executable instrument.

`acceptance/programme/T6.toml` declares the gate:

    T6 is accepted when `SPEC_V2` §12's T6 acceptance is met: a real feature lands: lane →
    PR → CI → review → merge → deploy → live verify; the project cannot change its own gates;
    rollback tested.

This script binds every clause of that gate to the named tests in the repository that prove
it, content-verifies the committed production deploy/live-verify/rollback receipt
(`docs/evidence/t6/production-deploy-rollback.json`: both digests, migration generation,
/health 200 at each step, and a rollback read-back naming the rollback_exercise step and an
ops.k8s_rollback target with a passing check), and can validate the recorded fresh-evidence
receipt. Reconciled with the #3136 evidence on 2026-12-23 (issue #3479).

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named
               test exists in its named file, and the manifest binds this check (no cargo)
  --check      validate the fresh-evidence receipt `docs/evidence/rework/T6.json` records
               this check as passing

Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
import json
import re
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
MANIFEST = ROOT / "acceptance" / "programme" / "T6.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T6.json"
LIVE_RECEIPT = ROOT / "docs" / "evidence" / "t6" / "production-deploy-rollback.json"
CHECK_ID = "T6-dev-gate"

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "a real feature lands: lane → PR → CI → review → merge → deploy → live verify": (
        (
            "crates/actions/tests/development_project.rs",
            "a_development_project_records_every_step_from_lane_to_live_verify",
        ),
        (
            "crates/actions/tests/development_project.rs",
            "a_red_ci_run_refuses_the_merge_gate",
        ),
        (
            "crates/actions/tests/development_closure_receipt.rs",
            "a_resolved_run_and_merge_close",
        ),
        (
            "crates/actions/tests/development_closure_receipt.rs",
            "the_public_digest_route_confirms_the_closure_without_receipt_sources",
        ),
        (
            "crates/actions/tests/development_closure_receipt.rs",
            "an_unreproducible_live_check_is_refused",
        ),
        (
            "crates/actions/tests/development_project.rs",
            "a_production_deploy_and_live_verify_record_the_digest_and_migration_generation",
        ),
    ),
    "the project cannot change its own gates": (
        (
            "crates/actions/tests/development_project.rs",
            "a_development_project_cannot_change_the_gates_that_judge_it",
        ),
        (
            "crates/actions/tests/development_project.rs",
            "the_implementer_cannot_decide_its_own_merge_gate",
        ),
        (
            "crates/actions/tests/development_project.rs",
            "auto_merge_defaults_off_and_reads_the_tenant_policy_row",
        ),
    ),
    "rollback tested": (
        (
            "crates/actions/tests/development_project.rs",
            "a_deploy_without_a_tested_rollback_is_refused",
        ),
        (
            "crates/actions/tests/development_project.rs",
            "an_exercised_rollback_records_both_digests_and_the_schema_generation",
        ),
        (
            "crates/actions/tests/development_project.rs",
            "an_application_rollback_across_a_non_additive_migration_is_refused",
        ),
        (
            "crates/actions/tests/development_project.rs",
            "a_production_rollback_restores_the_prior_digest_and_observes_200",
        ),
    ),
}

#: The production-path tests mapped by the gate. They must not call the canned GitHub or ops
#: rollback test stubs: the production deploy/live-verify/rollback handlers are exercised.
PRODUCTION_TESTS = (
    "a_production_deploy_and_live_verify_record_the_digest_and_migration_generation",
    "a_production_rollback_restores_the_prior_digest_and_observes_200",
)
STUB_CALLS = ("GitHubStub", "ops_rollback_stub", "close_with_github")

#: the file-qualified test filters a recorded run must carry, in order.
TESTS: tuple[str, ...] = tuple(
    dict.fromkeys(f"{path}::{name}" for clause in CLAUSES.values() for path, name in clause)
)

#: every test file the gate names, in first-seen order.
TEST_FILES: tuple[str, ...] = tuple(
    dict.fromkeys(path for path, _ in sum(CLAUSES.values(), ()))
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"t6-dev-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"t6-dev-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    """The acceptance clauses of the declared gate, split on ';'."""
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    match = re.search(r"acceptance is met:\s*(.+)$", gate)
    body = match.group(1) if match else gate
    return [part.strip().rstrip(".").strip() for part in body.split(";") if part.strip()]


def defined_tests(source: str) -> set[str]:
    """Every top-level `fn` or `async fn` name in a test file."""
    return set(re.findall(r"(?m)^(?:async\s+)?fn\s+(\w+)\s*\(", source))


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
    elif "check-t6-dev-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-t6-dev-gate.py --self-test")
    return problems


def _non_empty_string(value: object) -> bool:
    return isinstance(value, str) and bool(value.strip())


def _function_body(source: str, name: str) -> str | None:
    match = re.search(rf"(?m)^\s*(?:async\s+)?fn\s+{re.escape(name)}\s*\(", source)
    if not match:
        return None
    open_brace = source.find("{", match.end())
    if open_brace < 0:
        return None
    depth = 0
    for index in range(open_brace, len(source)):
        char = source[index]
        if char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
            if depth == 0:
                return source[open_brace : index + 1]
    return None


def stub_path_problems() -> list[str]:
    """The mapped production tests must not call GitHubStub or ops_rollback_stub."""
    path = ROOT / "crates" / "actions" / "tests" / "development_project.rs"
    if not path.is_file():
        return [f"{path.relative_to(ROOT)} is missing"]
    source = read_text(path)
    problems: list[str] = []
    for name in PRODUCTION_TESTS:
        body = _function_body(source, name)
        if body is None:
            problems.append(f"{name} is not defined in {path.relative_to(ROOT)}")
            continue
        for stub in STUB_CALLS:
            if stub in body:
                problems.append(
                    f"{name} calls {stub}: the acceptance path must exercise the production "
                    "deploy/live-verify/rollback path without a GitHub or ops stub"
                )
    return problems


def live_receipt_problems(path: Path | None = None) -> list[str]:
    """OPSP2.1/OPSP2.2 — content-verify the committed production deploy/rollback receipt.

    Required: the deployed digest and migration generation, live verify confirming HTTP 200
    serving that digest, the rollback restoring the prior digest with both digests, the schema
    generation and a 200 health response at the restored digest, and the rollback read-back.
    A missing, empty or hollow receipt is refused.
    """
    target = path or LIVE_RECEIPT
    label = str(target)
    try:
        label = str(target.resolve().relative_to(ROOT.resolve()))
    except ValueError:
        pass
    if not target.is_file():
        return [f"missing T6 production deploy/rollback receipt {label}"]
    try:
        raw = read_text(target)
    except OSError as error:
        return [f"T6 receipt {label} is unreadable: {error}"]
    if not raw.strip():
        return [f"T6 receipt {label} is empty"]
    try:
        receipt = json.loads(raw)
    except json.JSONDecodeError:
        return [f"T6 receipt {label} is not a JSON receipt"]
    if not isinstance(receipt, dict):
        return [f"T6 receipt {label} is not a JSON object"]
    problems: list[str] = []
    deploy = receipt.get("deploy")
    if not isinstance(deploy, dict):
        problems.append(f"{label}: no deploy record")
        deploy = {}
    digest = deploy.get("digest")
    if not _non_empty_string(digest):
        problems.append(f"{label}: deploy.digest is missing")
    generation = deploy.get("migration_generation")
    if not isinstance(generation, int) or isinstance(generation, bool) or generation < 1:
        problems.append(f"{label}: deploy.migration_generation is missing or not positive")
    if deploy.get("stubbed") is True or receipt.get("stubbed") is True:
        problems.append(f"{label}: the receipt records a stub, not the production path")
    for field in ("namespace", "deployment"):
        if not _non_empty_string(deploy.get(field)):
            problems.append(f"{label}: deploy.{field} is missing")

    live = receipt.get("live_verify")
    if not isinstance(live, dict):
        problems.append(f"{label}: no live_verify record")
        live = {}
    if live.get("health_status") != 200 and live.get("status") != 200:
        problems.append(f"{label}: live_verify does not record HTTP 200")
    serving = live.get("serving_digest")
    if not _non_empty_string(serving):
        problems.append(f"{label}: live_verify.serving_digest is missing")
    elif _non_empty_string(digest) and serving != digest:
        problems.append(
            f"{label}: live_verify.serving_digest {serving!r} is not the deployed digest {digest!r}"
        )
    if not _non_empty_string(live.get("check_url")):
        problems.append(f"{label}: live_verify.check_url is missing")

    rollback = receipt.get("rollback")
    if not isinstance(rollback, dict):
        problems.append(f"{label}: no rollback record")
        rollback = {}
    deployed_digest = rollback.get("deployed_digest")
    restored_digest = rollback.get("restored_digest")
    if not _non_empty_string(deployed_digest):
        problems.append(f"{label}: rollback.deployed_digest is missing")
    # OPSP2.2 is exercised on its own disposable workload/release, so its rolled-back digest is
    # not required to equal OPSP2.1's deployed digest; it must be distinct from the restored one.
    if not _non_empty_string(restored_digest):
        problems.append(f"{label}: rollback.restored_digest is missing")
    elif _non_empty_string(deployed_digest) and restored_digest == deployed_digest:
        problems.append(f"{label}: rollback.restored_digest equals the deployed digest")
    rollback_generation = rollback.get("migration_generation")
    if not isinstance(rollback_generation, int) or isinstance(rollback_generation, bool):
        problems.append(f"{label}: rollback.migration_generation is missing")
    elif isinstance(generation, int) and rollback_generation != generation:
        problems.append(
            f"{label}: rollback.migration_generation {rollback_generation} is not the deploy "
            f"generation {generation}"
        )
    if rollback.get("health_status") != 200:
        problems.append(f"{label}: rollback does not record a 200 health response")
    restored_health_digest = rollback.get("serving_digest") or rollback.get("health_digest")
    if not _non_empty_string(restored_health_digest):
        problems.append(f"{label}: rollback health serving digest is missing")
    elif _non_empty_string(restored_digest) and restored_health_digest != restored_digest:
        problems.append(
            f"{label}: rollback health serving digest {restored_health_digest!r} is not the "
            f"restored digest {restored_digest!r}"
        )
    read_back = rollback.get("read_back")
    if not isinstance(read_back, dict) or not read_back:
        problems.append(f"{label}: rollback.read_back is missing")
    else:
        # OPSP2.2 — the read-back must record the rollback exercise and the ops.k8s_rollback
        # target with a passing check (not merely a non-empty object).
        if read_back.get("step") != "rollback_exercise":
            problems.append(
                f"{label}: rollback.read_back.step is {read_back.get('step')!r}, not "
                "'rollback_exercise'"
            )
        ops_rollback = read_back.get("ops_rollback")
        if not isinstance(ops_rollback, dict) or not ops_rollback:
            problems.append(f"{label}: rollback.read_back.ops_rollback is missing")
        else:
            if not _non_empty_string(ops_rollback.get("target")):
                problems.append(f"{label}: rollback.read_back.ops_rollback.target is missing")
            checks = ops_rollback.get("checks")
            if not isinstance(checks, list) or not checks:
                problems.append(
                    f"{label}: rollback.read_back.ops_rollback.checks is missing or empty"
                )
            else:
                if not any(
                    isinstance(check, dict) and check.get("ok") is True for check in checks
                ):
                    problems.append(
                        f"{label}: rollback.read_back.ops_rollback records no passing check"
                    )
                if any(
                    isinstance(check, dict) and check.get("ok") is not True for check in checks
                ):
                    problems.append(
                        f"{label}: rollback.read_back.ops_rollback has a failed check"
                    )
    return problems


def receipt_self_test() -> list[str]:
    """Fixture (OPSP2): a missing, empty, hollow or stub receipt is refused."""
    import tempfile

    problems: list[str] = []
    with tempfile.TemporaryDirectory(prefix="t6-receipt-fixture.") as tmp:
        base = Path(tmp)
        if not live_receipt_problems(base / "missing.json"):
            problems.append("T6 receipt fixture: a missing receipt was accepted")
        empty = base / "empty.json"
        empty.write_text("", encoding="utf-8")
        if not live_receipt_problems(empty):
            problems.append("T6 receipt fixture: an empty receipt was accepted")
        hollow = base / "hollow.json"
        hollow.write_text('{"deploy": {"digest": "sha256:x"}}', encoding="utf-8")
        hollow_problems = " ".join(live_receipt_problems(hollow))
        if "migration_generation" not in hollow_problems or "rollback" not in hollow_problems:
            problems.append(
                "T6 receipt fixture: a hollow receipt did not name its missing generations/rollback"
            )
        valid = base / "valid.json"
        valid.write_text(
            json.dumps(
                {
                    "schema": "conveyor-t6-production-receipt/v1",
                    "deploy": {
                        "digest": "sha256:d",
                        "migration_generation": 70,
                        "namespace": "conveyor",
                        "deployment": "conveyor",
                        "image": "ghcr.io/x/y@sha256:d",
                    },
                    "live_verify": {
                        "health_status": 200,
                        "serving_digest": "sha256:d",
                        "check_url": "https://conveyor.nonagentic.ai/health",
                    },
                    "rollback": {
                        "deployed_digest": "sha256:d",
                        "restored_digest": "sha256:p",
                        "migration_generation": 70,
                        "health_status": 200,
                        "serving_digest": "sha256:p",
                        "read_back": {
                            "step": "rollback_exercise",
                            "ops_rollback": {
                                "target": "conveyor/deployment/x/rollback/previous",
                                "checks": [
                                    {"name": "pod_template_restored", "ok": True}
                                ],
                            },
                        },
                    },
                }
            ),
            encoding="utf-8",
        )
        valid_problems = live_receipt_problems(valid)
        if valid_problems:
            problems.append(f"T6 receipt fixture: a valid receipt was refused: {valid_problems}")
        separate = base / "separate-rollback.json"
        separate_payload = json.loads(valid.read_text(encoding="utf-8"))
        separate_payload["rollback"]["deployed_digest"] = "sha256:bad"
        separate.write_text(json.dumps(separate_payload), encoding="utf-8")
        separate_problems = live_receipt_problems(separate)
        if separate_problems:
            problems.append(
                "T6 receipt fixture: a rollback of a separate drilled release was refused: "
                f"{separate_problems}"
            )
        stub = base / "stub.json"
        payload = json.loads(valid.read_text(encoding="utf-8"))
        payload["deploy"]["stubbed"] = True
        stub.write_text(json.dumps(payload), encoding="utf-8")
        if not live_receipt_problems(stub):
            problems.append("T6 receipt fixture: a stubbed receipt was accepted")
        hollow_readback = base / "hollow-readback.json"
        payload = json.loads(valid.read_text(encoding="utf-8"))
        payload["rollback"]["read_back"] = {"step": "rollback_exercise"}
        hollow_readback.write_text(json.dumps(payload), encoding="utf-8")
        readback_problems = " ".join(live_receipt_problems(hollow_readback))
        if "ops_rollback" not in readback_problems:
            problems.append(
                "T6 receipt fixture: a read-back without the ops.k8s_rollback target was accepted"
            )
    return problems


def self_test() -> int:
    problems = (
        mapping_problems()
        + binding_problems()
        + stub_path_problems()
        + receipt_self_test()
        + live_receipt_problems()
    )
    if problems:
        for problem in problems:
            print(f"t6-dev-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t6-dev-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound"
    )
    return 0


def check() -> int:
    """The fresh-evidence receipt must record this capability check as passing."""
    if not EVIDENCE.is_file():
        print(
            f"t6-dev-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; run "
            "verify-project.py --project T6",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"t6-dev-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    problems: list[str] = []
    rows = [row for row in evidence.get("checks", []) if str(row.get("id")) == CHECK_ID]
    if len(rows) != 1:
        problems.append(f"the receipt carries {len(rows)} {CHECK_ID} check row(s)")
    elif rows[0].get("result") != "pass":
        problems.append(f"the receipt records {CHECK_ID} as {rows[0].get('result')!r}")
    problems.extend(mapping_problems())
    problems.extend(binding_problems())
    if problems:
        for problem in problems:
            print(f"t6-dev-gate: {problem}", file=sys.stderr)
        return 1
    print(f"t6-dev-gate: the receipt records {CHECK_ID} passing over all {len(TESTS)} tests")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--self-test", action="store_true", help="check the mapping without cargo")
    mode.add_argument("--check", action="store_true", help="validate the fresh-evidence receipt")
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

_gate_original_check = check


def check(*args, **kwargs):
    problems = list(
        gate_evidence.project_receipt_problems(
            globals().get("ROOT", Path(__file__).resolve().parent.parent), globals()
        )
    )
    if "mapping_problems" in globals():
        try:
            problems.extend(mapping_problems())
        except Exception as error:
            problems.append(str(error))
    if problems:
        for problem in problems:
            print(f"{_gate_prefix()}: {problem}", file=sys.stderr)
        return 1
    return _gate_original_check(*args, **kwargs)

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
