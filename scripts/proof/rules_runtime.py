#!/usr/bin/env python3
"""Runtime for generated decision tables (conveyor#2912), stdlib only.

A decision table under `proof/rules/<name>.toml` is compiled by
`cargo run -p conveyor-spec-ir -- rules --write` into three checked artefacts:

  * `proof/rules/<name>.json`          — canonical runtime table (`conveyor.rules-runtime/v1`);
  * `proof/rules/<name>.vectors.json`   — every input combination + outcome, canonical order;
  * `scripts/ci/<name>_rules.py`        — pure-Python `TABLE` + generated total `decide(...)`.

This module loads the canonical runtime table and vectors, evaluates a fact assignment with
the documented first-match-wins semantics, and `--check <name>` verifies that the three
artefacts agree on every input combination:

    python3 scripts/proof/rules_runtime.py --check verify_route

Exit 0 when they agree, 1 when any check fails.
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import sys
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[2]
RUNTIME_SCHEMA = "conveyor.rules-runtime/v1"
VECTORS_SCHEMA = "conveyor.rules-vectors/v1"


def load_runtime(name: str, root: Path = REPO_ROOT) -> dict[str, Any]:
    """Load `proof/rules/<name>.json`."""
    path = root / "proof" / "rules" / f"{name}.json"
    return json.loads(path.read_text(encoding="utf-8"))


def load_vectors(name: str, root: Path = REPO_ROOT) -> dict[str, Any]:
    """Load `proof/rules/<name>.vectors.json`."""
    path = root / "proof" / "rules" / f"{name}.vectors.json"
    return json.loads(path.read_text(encoding="utf-8"))


def _inputs_by_name(table: dict[str, Any]) -> dict[str, dict[str, Any]]:
    return {
        spec["name"]: spec
        for spec in table.get("inputs", [])
        if isinstance(spec, dict) and isinstance(spec.get("name"), str)
    }


def _matches(
    rule: dict[str, Any], facts: dict[str, Any], inputs: dict[str, dict[str, Any]]
) -> bool:
    when = rule.get("when", {})
    if not isinstance(when, dict):
        return False
    for fact, condition in when.items():
        if condition == "*":
            continue
        if fact not in facts:
            return False
        actual = facts[fact]
        spec = inputs.get(fact, {})
        if spec.get("kind") == "bool":
            if not isinstance(actual, bool):
                return False
            if actual != (condition == "true"):
                return False
        elif spec.get("kind") == "enum":
            if actual != condition:
                return False
        else:
            return False
    return True


def evaluate(table: dict[str, Any], facts: dict[str, Any]) -> str:
    """First matching rule's outcome in table order, else the required default."""
    inputs = _inputs_by_name(table)
    for rule in table.get("rules", []):
        if isinstance(rule, dict) and _matches(rule, facts, inputs):
            return str(rule["outcome"])
    return str(table["default"])


def combinations(table: dict[str, Any]) -> list[dict[str, Any]]:
    """Canonical input combinations: input order as stored, bool `[false, true]`, enum declared
    order, last input varying fastest."""
    rows: list[dict[str, Any]] = [{}]
    for spec in table["inputs"]:
        name = spec["name"]
        if spec["kind"] == "bool":
            domain: list[Any] = [False, True]
        else:
            domain = list(spec["values"])
        rows = [{**prefix, name: value} for prefix in rows for value in domain]
    return rows


def _table_errors(table: Any) -> list[str]:
    errors: list[str] = []
    if not isinstance(table, dict):
        return ["runtime table is not a JSON object"]
    if table.get("schema") != RUNTIME_SCHEMA:
        errors.append(f"runtime table schema is not {RUNTIME_SCHEMA}")
    if not isinstance(table.get("name"), str) or not table.get("name"):
        errors.append("runtime table name is missing")
    inputs = table.get("inputs")
    inputs_ok = isinstance(inputs, list) and bool(inputs)
    if not isinstance(inputs, list):
        errors.append("runtime table inputs is not a list")
    else:
        seen_facts: set[str] = set()
        for index, spec in enumerate(inputs):
            if not isinstance(spec, dict):
                errors.append(f"input {index} is not an object")
                continue
            name = spec.get("name")
            kind = spec.get("kind")
            if not isinstance(name, str) or not name:
                errors.append(f"input {index} has no name")
                continue
            if name in seen_facts:
                errors.append(f"duplicate input fact {name!r}")
            seen_facts.add(name)
            if kind == "bool":
                if "values" in spec:
                    errors.append(f"bool input {name!r} carries values")
            elif kind == "enum":
                values = spec.get("values")
                if not isinstance(values, list) or not values:
                    errors.append(f"enum input {name!r} has no values")
                elif not all(isinstance(value, str) and value for value in values):
                    errors.append(f"enum input {name!r} has a non-string value")
                elif len(set(values)) != len(values):
                    errors.append(f"enum input {name!r} has duplicate values")
            else:
                errors.append(f"input {name!r} has unknown kind {kind!r}")
        if not inputs:
            errors.append("runtime table declares no inputs")
            inputs_ok = False
    outcomes = table.get("outcomes")
    if (
        not isinstance(outcomes, list)
        or not outcomes
        or not all(isinstance(outcome, str) for outcome in outcomes)
    ):
        errors.append("runtime table outcomes is not a non-empty list of strings")
        outcomes = []
    elif len(set(outcomes)) != len(outcomes):
        errors.append("runtime table outcomes has duplicates")
    default = table.get("default")
    if not isinstance(default, str) or default not in outcomes:
        errors.append(f"runtime table default {default!r} is not a declared outcome")
    rules = table.get("rules")
    if not isinstance(rules, list):
        errors.append("runtime table rules is not a list")
        return errors
    facts_spec = _inputs_by_name(table) if isinstance(inputs, list) else {}
    for index, rule in enumerate(rules, start=1):
        if not isinstance(rule, dict):
            errors.append(f"rule {index} is not an object")
            continue
        if rule.get("outcome") not in outcomes:
            errors.append(f"rule {index} has unknown outcome {rule.get('outcome')!r}")
        when = rule.get("when")
        if not isinstance(when, dict):
            errors.append(f"rule {index} has no when object")
            continue
        for fact, condition in when.items():
            spec = facts_spec.get(fact)
            if spec is None:
                errors.append(f"rule {index} names unknown fact {fact!r}")
                continue
            if condition == "*":
                continue
            if spec.get("kind") == "bool":
                if condition not in ("true", "false"):
                    errors.append(f"rule {index} has invalid bool value {condition!r} for {fact!r}")
            elif spec.get("kind") == "enum" and condition not in spec.get("values", []):
                errors.append(f"rule {index} has unknown value {condition!r} for {fact!r}")
    if inputs_ok and not errors:
        # Every rule must fire at least once (not shadowed by earlier rules).
        covered = [False] * len(combinations(table))
        combos = combinations(table)
        for index, rule in enumerate(rules, start=1):
            fired = [
                combo_index
                for combo_index, combo in enumerate(combos)
                if not covered[combo_index] and _matches(rule, combo, facts_spec)
            ]
            if not fired:
                errors.append(f"rule {index} is shadowed by earlier rules")
                break
            for combo_index, combo in enumerate(combos):
                if _matches(rule, combo, facts_spec):
                    covered[combo_index] = True
    return errors


def _type_errors_facts(facts: Any, inputs: dict[str, dict[str, Any]]) -> list[str]:
    if not isinstance(facts, dict):
        return ["vector facts is not an object"]
    errors: list[str] = []
    if set(facts) != set(inputs):
        errors.append(
            f"vector facts keys {sorted(facts)} do not match inputs {sorted(inputs)}"
        )
        return errors
    for name, spec in inputs.items():
        value = facts[name]
        if spec.get("kind") == "bool":
            if not isinstance(value, bool):
                errors.append(f"vector fact {name!r} is not a bool")
        elif spec.get("kind") == "enum" and (
            not isinstance(value, str) or value not in spec.get("values", [])
        ):
            errors.append(f"vector fact {name!r} is not a declared enum value")
    return errors


def check(name: str, root: Path = REPO_ROOT) -> list[str]:
    """Verify the runtime JSON, vectors and generated Python module for `name` agree."""
    root = Path(root).resolve()
    errors: list[str] = []
    runtime_path = root / "proof" / "rules" / f"{name}.json"
    vectors_path = root / "proof" / "rules" / f"{name}.vectors.json"
    module_path = root / "scripts" / "ci" / f"{name}_rules.py"

    try:
        table = json.loads(runtime_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        return [f"cannot read runtime table {runtime_path}: {error}"]
    table_errors = _table_errors(table)
    errors.extend(f"runtime table: {message}" for message in table_errors)
    if isinstance(table, dict) and table.get("name") != name:
        errors.append(f"runtime table name is {table.get('name')!r}, not {name!r}")
    if table_errors:
        return errors

    try:
        vectors_doc = json.loads(vectors_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        return [*errors, f"cannot read vectors {vectors_path}: {error}"]
    if not isinstance(vectors_doc, dict):
        return [*errors, "vectors document is not a JSON object"]
    if vectors_doc.get("schema") != VECTORS_SCHEMA:
        errors.append(f"vectors schema is not {VECTORS_SCHEMA}")
    if vectors_doc.get("name") != name:
        errors.append(f"vectors name is {vectors_doc.get('name')!r}, not {name!r}")
    if vectors_doc.get("inputs") != table.get("inputs"):
        errors.append("vectors inputs do not match the runtime table inputs")
    vectors = vectors_doc.get("vectors")
    if not isinstance(vectors, list):
        return [*errors, "vectors.vectors is not a list"]

    expected_combos = combinations(table)
    if len(vectors) != len(expected_combos):
        errors.append(
            f"vectors has {len(vectors)} entries, expected {len(expected_combos)}"
        )
    inputs_spec = _inputs_by_name(table)
    seen_outcomes: set[str] = set()
    for index, combo in enumerate(expected_combos):
        if index >= len(vectors):
            break
        vector = vectors[index]
        if not isinstance(vector, dict) or set(vector) != {"facts", "outcome"}:
            errors.append(f"vector {index} is not a facts/outcome object")
            continue
        type_errors = _type_errors_facts(vector["facts"], inputs_spec)
        if type_errors:
            errors.extend(f"vector {index}: {message}" for message in type_errors)
            continue
        if vector["facts"] != combo:
            errors.append(
                f"vector {index} is out of canonical order: "
                f"{vector['facts']!r} != {combo!r}"
            )
        outcome = evaluate(table, combo)
        if vector["outcome"] != outcome:
            errors.append(
                f"vector {index} outcome {vector['outcome']!r} disagrees with "
                f"the table ({outcome!r})"
            )
        seen_outcomes.add(outcome)
    # An outcome no combination reaches is unreachable in the table.
    for outcome in sorted(set(table["outcomes"])):
        if outcome not in seen_outcomes and not any(
            outcome == rule.get("outcome") for rule in table["rules"]
        ):
            errors.append(f"outcome {outcome!r} is declared but never produced")

    if not module_path.is_file():
        errors.append(f"generated Python module is missing: {module_path}")
        return errors
    source = module_path.read_text(encoding="utf-8")
    for line_number, line in enumerate(source.splitlines(), start=1):
        stripped = line.strip()
        if stripped.startswith("import ") or stripped.startswith("from "):
            errors.append(f"generated Python module imports at line {line_number}: {stripped}")
        for token in ("open(", "subprocess", "os.", "sys.", "datetime", "time."):
            if (
                token in stripped
                and not stripped.startswith("#")
                and not stripped.startswith('"')
            ):
                errors.append(
                    f"generated Python module is not pure at line {line_number}: {stripped}"
                )
                break
    spec = importlib.util.spec_from_file_location(f"_generated_{name}_rules", module_path)
    if spec is None or spec.loader is None:
        errors.append(f"cannot load generated Python module {module_path}")
        return errors
    module = importlib.util.module_from_spec(spec)
    try:
        spec.loader.exec_module(module)
    except Exception as error:
        errors.append(f"cannot execute generated Python module: {error}")
        return errors
    module_table = getattr(module, "TABLE", None)
    if module_table != table:
        errors.append("generated Python TABLE does not equal the runtime table JSON")
    decide = getattr(module, "decide", None)
    if not callable(decide):
        errors.append("generated Python module has no callable decide(...)")
        return errors
    for combo in expected_combos:
        expected = evaluate(table, combo)
        try:
            actual = decide(**combo)
        except Exception as error:
            errors.append(f"generated decide failed for {combo!r}: {error}")
            break
        if actual != expected:
            errors.append(
                f"generated decide({combo!r}) returned {actual!r}, expected {expected!r}"
            )
            break
    return errors


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--check",
        metavar="NAME",
        required=True,
        help="verify proof/rules/<NAME>.json, its vectors and scripts/ci/<NAME>_rules.py agree",
    )
    parser.add_argument("--root", type=Path, default=REPO_ROOT, help=argparse.SUPPRESS)
    args = parser.parse_args(argv)
    errors = check(args.check, args.root)
    if errors:
        for error in errors:
            print(f"FAIL: {error}", file=sys.stderr)
        print(f"rules runtime {args.check} does not verify", file=sys.stderr)
        return 1
    print(f"ok: rules runtime {args.check} (runtime table, vectors and generated Python agree)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
