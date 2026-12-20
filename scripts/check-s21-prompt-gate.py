#!/usr/bin/env python3
"""The S21 message-construction gate as an executable instrument.

`acceptance/programme/S21.toml` declares the gate:

    S21 is accepted when a step whose recipe requires `procedure` and whose run has none fails
    by name before a model call, the same recipe and the same facts compile byte-identically,
    changing the card changes the hash while changing an unrelated tenant's card does not, an
    over-budget section refuses with the measured size and never truncates, and the prompt
    audit can name the compiled text it audited by `(prompt_ref, prompt_sha256)`.

This script binds every clause of that gate to the named tests in the repository that prove
it, asserts the source-level invariants those tests exercise (the seeded `agent@1` recipe's
required `process` section and named refusal, tenant-scoped card reads under FORCE RLS, the
audit's compiled-prompt identity), and can validate the recorded fresh-evidence receipt.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named
               test exists in its named file, the structural invariants hold and the manifest
               binds this check (no cargo)
  --check      validate the fresh-evidence receipt `docs/evidence/rework/S21.json` records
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
MANIFEST = ROOT / "acceptance" / "programme" / "S21.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "S21.json"
CHECK_ID = "S21-prompt-gate"

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    (
        "S21 is accepted when a step whose recipe requires `procedure` and whose run has none "
        "fails by name before a model call"
    ): (
        ("crates/domain/src/prompt.rs", "a_required_source_the_run_lacks_is_a_named_refusal"),
        (
            "crates/store/tests/prompt_catalogue.rs",
            "the_builtin_catalogue_is_idempotent_and_a_pin_is_exact",
        ),
        (
            "crates/actions/tests/agent_run_resolved.rs",
            "a_run_with_no_compiled_prompt_makes_no_call",
        ),
        (
            "crates/actions/tests/agent_run_resolved.rs",
            "a_run_with_no_compiled_prompt_is_refused_at_start",
        ),
        (
            "crates/actions/tests/prompt_compile.rs",
            "a_pin_resolves_by_name_and_every_refusal_names_its_reason",
        ),
    ),
    "the same recipe and the same facts compile byte-identically": (
        (
            "crates/domain/tests/prompt_memory.rs",
            "the_same_recipe_and_facts_compile_byte_identically_and_a_changed_selection_changes_the_hash",
        ),
        (
            "crates/actions/tests/prompt_compile.rs",
            "the_same_recipe_and_facts_compile_byte_identically_through_the_seam",
        ),
        ("crates/domain/tests/prompt_memory.rs", "prior_steps_are_deterministic_and_hashed"),
        (
            "crates/actions/tests/process_agent_resolved.rs",
            "a_process_step_resolves_its_executor_and_compiles_the_prompt_from_the_run",
        ),
    ),
    "changing the card changes the hash while changing an unrelated tenant's card does not": (
        ("crates/domain/src/prompt.rs", "the_same_recipe_and_facts_hash_identically"),
        (
            "crates/actions/tests/process_agent_resolved.rs",
            "a_process_step_resolves_its_executor_and_compiles_the_prompt_from_the_run",
        ),
        (
            "crates/store/tests/prompt_catalogue.rs",
            "a_prompt_is_invisible_to_another_tenant",
        ),
        (
            "crates/store/tests/s07_store.rs",
            "trace_links_read_both_directions_and_resolve_both_ends_in_tenant",
        ),
    ),
    "an over-budget section refuses with the measured size and never truncates": (
        (
            "crates/domain/src/prompt.rs",
            "an_over_budget_section_refuses_with_its_measured_size_never_truncates",
        ),
        (
            "crates/domain/src/prompt.rs",
            "an_over_budget_prompt_refuses_with_the_measured_total_never_truncates",
        ),
        (
            "crates/domain/tests/prompt_memory.rs",
            "a_prior_step_over_budget_refuses_with_the_measurement",
        ),
        (
            "crates/domain/tests/prompt_request.rs",
            "an_over_budget_request_refuses_with_the_measurement",
        ),
        (
            "crates/actions/tests/prompt_compile.rs",
            "an_over_budget_recipe_refuses_with_the_measured_size_through_the_action_seam",
        ),
        (
            "crates/actions/tests/prompt_compile.rs",
            "a_section_budget_names_the_section_through_the_action_seam",
        ),
        ("crates/actions/tests/prompt_compile.rs", "an_action_set_budget_refuses_over_budget"),
        (
            "crates/actions/tests/prompt_recipes.rs",
            "a_recipe_budget_is_written_and_refuses_measured",
        ),
    ),
    (
        "and the prompt audit can name the compiled text it audited by "
        "`(prompt_ref, prompt_sha256)`."
    ): (
        (
            "crates/actions/tests/prompt_audit_identity.rs",
            "the_scan_names_the_resolved_prompt_identity",
        ),
        (
            "crates/api/tests/copilot_identity.rs",
            "the_copilot_records_the_compiled_recipe_identity",
        ),
        (
            "crates/actions/tests/prompt_audit_executed.rs",
            "a_fact_bearing_recipe_is_audited_as_executed",
        ),
        (
            "crates/actions/tests/prompt_audits.rs",
            "start_queues_one_audit_and_get_and_list_read_it_back",
        ),
        (
            "crates/actions/tests/prompt_identity.rs",
            "the_compiled_hash_is_the_prompt_identity_not_the_full_request",
        ),
        (
            "crates/actions/tests/prompt_compile.rs",
            "the_compiled_audit_prompt_matches_the_pinned_golden",
        ),
    ),
}

#: the file-qualified test filters a recorded run must carry, in order.
TESTS: tuple[str, ...] = tuple(
    dict.fromkeys(f"{path}::{name}" for clause in CLAUSES.values() for path, name in clause)
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"s21-prompt-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"s21-prompt-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    """Split the declared gate on top-level commas, respecting backticks and parentheses."""
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    parts: list[str] = []
    current: list[str] = []
    depth = 0
    in_code = False
    for char in gate:
        if char == "`":
            in_code = not in_code
        elif not in_code and char == "(":
            depth += 1
        elif not in_code and char == ")":
            depth -= 1
        if char == "," and depth == 0 and not in_code:
            parts.append("".join(current).strip())
            current = []
        else:
            current.append(char)
    if current:
        parts.append("".join(current).strip())
    return [part for part in parts if part]


def defined_tests(source: str) -> set[str]:
    """Every top-level `fn` or `async fn` name in a Rust source or test file."""
    return set(re.findall(r"(?m)^\s*(?:async\s+)?fn\s+(\w+)\s*\(", source))


def source_requires_process_problems() -> list[str]:
    """The seeded agent@1 recipe requires `process` and the compiler refuses by name."""
    problems: list[str] = []
    seed = ROOT / "crates" / "store" / "src" / "seed.rs"
    if not seed.is_file():
        problems.append("crates/store/src/seed.rs is missing")
    elif not re.search(r'\(2,\s*"process",\s*true,\s*""\)', read_text(seed)):
        problems.append("the seeded agent@1 recipe does not declare its process section required")
    domain = ROOT / "crates" / "domain" / "src" / "prompt.rs"
    if not domain.is_file():
        problems.append("crates/domain/src/prompt.rs is missing")
    else:
        text = read_text(domain)
        if "PromptCompileError::MissingRequired" not in text:
            problems.append("the compiler carries no named MissingRequired refusal")
        if "SectionOverBudget" not in text:
            problems.append("the compiler carries no SectionOverBudget refusal")
    agent = ROOT / "crates" / "actions" / "src" / "workflow" / "agent.rs"
    if not agent.is_file():
        problems.append("crates/actions/src/workflow/agent.rs is missing")
    else:
        text = read_text(agent)
        if (
            "compile_for_run_with_pins(" not in text
            and "compile_for_run_with_manifest(" not in text
        ) or 'into_action_error("agent.run")' not in text:
            problems.append("the agent run seam does not map the compiler refusal before the call")
    return problems


def tenant_card_problems() -> list[str]:
    """A card read and the card table are tenant-scoped under FORCE RLS."""
    problems: list[str] = []
    prompt_store = ROOT / "crates" / "store" / "src" / "prompt.rs"
    if not prompt_store.is_file():
        problems.append("crates/store/src/prompt.rs is missing")
    else:
        text = read_text(prompt_store)
        match = re.search(r"async fn read_card\(.*?\n\}\n", text, re.S)
        if match is None:
            problems.append("crates/store/src/prompt.rs carries no read_card")
        elif "WHERE tenant_id = $1 AND id = $2" not in match.group(0):
            problems.append("read_card reads a card without its tenant predicate")
    migrations = sorted((ROOT / "migrations").glob("*.sql"))
    combined = "\n".join(read_text(path) for path in migrations)
    if not re.search(r"ALTER TABLE card\s+FORCE ROW LEVEL SECURITY", combined):
        problems.append("the card table is not FORCE ROW LEVEL SECURITY")
    if not re.search(r"CREATE POLICY tenant_isolation ON card\b", combined):
        problems.append("the card table carries no tenant_isolation policy")
    return problems


def audit_identity_problems() -> list[str]:
    """The audit's surface item carries the compiled recipe identity."""
    problems: list[str] = []
    scan = ROOT / "crates" / "actions" / "src" / "prompt_audit" / "scan.rs"
    if not scan.is_file():
        problems.append("crates/actions/src/prompt_audit/scan.rs is missing")
        return problems
    text = read_text(scan)
    if "pub identity: Option<String>" not in text:
        problems.append("the audit surface item carries no identity field")
    if "key@version sha256:<compiled sha>" not in text:
        problems.append("the audit identity is not documented as key@version sha256:<compiled sha>")
    if "identity: Some(identity.to_owned())" not in text:
        problems.append("the copilot audit item does not record its resolved identity")
    return problems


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
    problems.extend(source_requires_process_problems())
    problems.extend(tenant_card_problems())
    problems.extend(audit_identity_problems())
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
    elif "check-s21-prompt-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-s21-prompt-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"s21-prompt-gate: {problem}", file=sys.stderr)
        return 1
    print(f"s21-prompt-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound")
    return 0


def check() -> int:
    """The fresh-evidence receipt must record this capability check as passing."""
    if not EVIDENCE.is_file():
        print(
            f"s21-prompt-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; run "
            "verify-project.py --project S21",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"s21-prompt-gate: the evidence is not JSON: {error}", file=sys.stderr)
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
            print(f"s21-prompt-gate: {problem}", file=sys.stderr)
        return 1
    print(f"s21-prompt-gate: the receipt records {CHECK_ID} passing over all {len(TESTS)} tests")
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
