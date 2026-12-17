#!/usr/bin/env python3
"""Generated from proof/rules/verify_route.toml by `cargo run -p conveyor-spec-ir -- rules`; do not edit.

Pure decision table: no imports, no file, network or clock access.
"""

TABLE = {
    "schema": "conveyor.rules-runtime/v1",
    "name": "verify_route",
    "inputs": [
        {"name": "cargo_test", "kind": "bool"},
        {"name": "cargo_test_has_target", "kind": "bool"},
        {"name": "empty", "kind": "bool"},
        {"name": "harness", "kind": "bool"},
        {"name": "produced", "kind": "bool"},
        {"name": "script", "kind": "bool"},
        {"name": "test_target", "kind": "enum", "values": ["none", "rs", "ts_js", "other"]},
    ],
    "outcomes": ["RefusedEmpty", "Produced", "TestRustTarget", "TestWebTarget", "RefusedTargetCorpus", "Harness", "CargoTestTarget", "RefusedCargoNoTarget", "Script", "RefusedInline"],
    "default": "RefusedInline",
    "rules": [
        {"when": {"empty": "true"}, "outcome": "RefusedEmpty"},
        {"when": {"produced": "true"}, "outcome": "Produced"},
        {"when": {"test_target": "rs"}, "outcome": "TestRustTarget"},
        {"when": {"test_target": "ts_js"}, "outcome": "TestWebTarget"},
        {"when": {"test_target": "other"}, "outcome": "RefusedTargetCorpus"},
        {"when": {"harness": "true"}, "outcome": "Harness"},
        {"when": {"cargo_test": "true", "cargo_test_has_target": "true"}, "outcome": "CargoTestTarget"},
        {"when": {"cargo_test": "true", "cargo_test_has_target": "false"}, "outcome": "RefusedCargoNoTarget"},
        {"when": {"script": "true"}, "outcome": "Script"},
    ],
}

def decide(
    *,
    cargo_test: bool,
    cargo_test_has_target: bool,
    empty: bool,
    harness: bool,
    produced: bool,
    script: bool,
    test_target: str,
) -> str:
    if empty:
        return "RefusedEmpty"
    if produced:
        return "Produced"
    if test_target == "rs":
        return "TestRustTarget"
    if test_target == "ts_js":
        return "TestWebTarget"
    if test_target == "other":
        return "RefusedTargetCorpus"
    if harness:
        return "Harness"
    if cargo_test and cargo_test_has_target:
        return "CargoTestTarget"
    if cargo_test and not cargo_test_has_target:
        return "RefusedCargoNoTarget"
    if script:
        return "Script"
    return "RefusedInline"
