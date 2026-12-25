#!/usr/bin/env python3
"""Check the standards-coverage map (WP11): every audit rule and output category is covered.

`governance/standards-coverage.json` is the chain between a governance rule and the thing that
proves it: the output-standard category its artefact is rendered in, the snapshot collection (or
live action) the rule reads, and the check that refuses a gap — a **registry** name (a
`scripts/verify-project.py` CHECKS entry or a `governance/conformance.json` rule) or a
**manifest clause** (the `<project>-<clause>` id every `acceptance/programme/<key>.toml` check
carries).

The file's `categories` object carries the same chain for every output-standard **category**, so
the "all standards are covered" claim holds for the whole output standard and not only where a
rule happens to name a category. Each template declares its own verifier,
`generate-standards.py --check-category <category>`, and the checker executes it: exit 0, or an
exit 2 that reports no instance row, is covered; any other verdict is a gap.

The checker refuses exactly what the map exists to prevent:

  - an **orphan rule**: a rule in the matrix with no coverage entry, or an entry for no rule;
  - an **unmapped category**: an output-standard category with no `categories` entry, an entry
    for no category, a standard/spec that differs from its template, or a template verifier that
    is not `generate-standards.py --check-category <category>` or does not verify cleanly;
  - an **unknown verifier**: a registry name in neither registry, or a clause no manifest carries;
  - a **source absent from the schema it claims**: a committed snapshot pointer that does not
    resolve, an action the registry dump does not serve, a live-only projection that is marked
    so but already resolves (the flag must not outlive its absence), or a live-only source with
    no stated reason;
  - a standard/spec mismatch against the matrix, and a category the output standard does not
    define (a non-SPEC rule must name at least one).

The snapshot under `docs/design/data` (and the published pack under `docs/design/docs`) is a
gitignored build product produced from the live database (`scripts/snapshot-live.sh <dir>`).
The map checks that need only tracked inputs — rule/category parity, standard/spec, verifier
names and manifest clauses, live actions, declared category verifiers, live-only reasons — run
without it. The source-pointer checks and the per-category published-document verifiers need a
materialised snapshot: when it is absent `--check` names the snapshot as the missing input
(exit 2, input unavailable) instead of blaming each pointer or emitting one traceback per
category, while still reporting every tracked-input defect it found. `--static-only` runs the
tracked-input checks alone and says explicitly that the snapshot-dependent checks did not run;
it is never a full-coverage verdict.

Usage:
    python3 scripts/check-standards-coverage.py [--check]
    python3 scripts/check-standards-coverage.py --static-only
    python3 scripts/check-standards-coverage.py --self-test

Exit codes: 0 full coverage verified (or the static-only subset verified); 1 a map or coverage
defect; 2 the snapshot is not materialised and no tracked-input defect was found.
"""

from __future__ import annotations

import argparse
import ast
import atexit
import copy
import json
import shutil
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path
from typing import Any, Callable

ROOT = Path(__file__).resolve().parents[1]
COVERAGE = ROOT / "governance" / "standards-coverage.json"
STANDARD = ROOT / "governance" / "conformance.json"
OUTPUT_STANDARD = ROOT / "seed" / "output-standard.json"
SNAPSHOT = ROOT / "docs" / "design" / "data"
OUTPUTS = ROOT / "docs" / "design" / "docs"
ACTIONS = ROOT / "docs" / "design" / "data" / "actions.json"
MANIFESTS = ROOT / "acceptance" / "programme"
VERIFY_PROJECT = ROOT / "scripts" / "verify-project.py"
GENERATE_STANDARDS = ROOT / "scripts" / "generate-standards.py"

# The files a materialised product snapshot carries: manifest.json identifies the pack and the
# rest are the records the coverage map's pointers and the category verifiers read. They are
# produced together by `conveyor snapshot` (scripts/snapshot-live.sh), never committed.
SNAPSHOT_FILES = (
    "manifest.json",
    "programme.json",
    "artefacts.json",
    "msp.json",
    "architecture.json",
)


def read_json(path: Path) -> Any:
    return json.loads(path.read_text(encoding="utf-8"))


def snapshot_problem(snapshot: Path) -> str | None:
    """Why the snapshot is not a materialised product snapshot, or None when it is."""
    if not snapshot.is_dir():
        missing = f"{snapshot} is not a directory"
    else:
        absent = [name for name in SNAPSHOT_FILES if not (snapshot / name).is_file()]
        if absent:
            missing = "missing " + ", ".join(absent)
        else:
            for name in SNAPSHOT_FILES:
                try:
                    read_json(snapshot / name)
                except (OSError, ValueError) as error:
                    return (
                        f"snapshot at {snapshot} is not usable: {name} is unreadable: {error}; "
                        "the source-pointer and category-verifier checks did not run"
                    )
            return None
    return (
        f"snapshot not materialised at {snapshot}: {missing}; it is a gitignored build product "
        "produced from the live database (scripts/snapshot-live.sh <dir>); the source-pointer "
        "and category-verifier checks did not run"
    )


def snapshot_provenance(snapshot: Path) -> str:
    """Identify a materialised snapshot by its manifest's schema, git sha and generation time."""
    try:
        manifest = read_json(snapshot / "manifest.json")
    except (OSError, ValueError):
        return f"{snapshot} (manifest unreadable)"
    if not isinstance(manifest, dict):
        return f"{snapshot} (manifest is not an object)"
    return (
        f"{snapshot} (schema {manifest.get('schema') or 'unknown'}, "
        f"git {manifest.get('git_sha') or 'unknown'}, "
        f"generated {manifest.get('generated_at') or 'unknown'})"
    )


def pointer(document: Any, path: str) -> Any:
    """Resolve a JSON pointer; a missing member resolves to `None`."""
    if not path or path == "/":
        return document
    if not path.startswith("/"):
        raise ValueError(f"{path!r} is not a JSON pointer")
    value = document
    for part in path[1:].split("/"):
        part = part.replace("~1", "/").replace("~0", "~")
        if isinstance(value, list):
            try:
                value = value[int(part)]
            except (ValueError, IndexError):
                return None
        elif isinstance(value, dict):
            if part not in value:
                return None
            value = value[part]
        else:
            return None
    return value


def registry_names(standard: dict[str, Any]) -> set[str]:
    """The two registries a verifier may name: verify-project's CHECKS and the rule matrix."""
    names = set((standard.get("rules") or {}).keys())
    tree = ast.parse(VERIFY_PROJECT.read_text(encoding="utf-8"))
    for node in ast.walk(tree):
        target = None
        if isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name):
            target = node.target.id
        elif isinstance(node, ast.Assign) and len(node.targets) == 1 and isinstance(node.targets[0], ast.Name):
            target = node.targets[0].id
        if target != "CHECKS":
            continue
        value = node.value
        if not isinstance(value, ast.Dict):
            raise ValueError("scripts/verify-project.py CHECKS is not a literal dict")
        for key in value.keys:
            if not isinstance(key, ast.Constant) or not isinstance(key.value, str):
                raise ValueError("scripts/verify-project.py CHECKS has a non-string key")
            names.add(key.value)
    return names


def manifest_clauses(directory: Path = MANIFESTS) -> set[str]:
    """The clause suffixes the project manifests carry (`<project>-<clause>`)."""
    clauses: set[str] = set()
    for path in sorted(directory.glob("*.toml")):
        stem = path.stem
        document = tomllib.loads(path.read_text(encoding="utf-8"))
        for entry in document.get("check") or []:
            identifier = str(entry.get("id") or "")
            if identifier.startswith(f"{stem}-"):
                clauses.add(identifier[len(stem) + 1:])
    return clauses


def action_names(path: Path = ACTIONS) -> set[str]:
    document = read_json(path)
    rows = document.get("actions") if isinstance(document, dict) else document
    return {str(row) for row in rows or []}


def run_category(
    name: str,
    snapshot: Path = SNAPSHOT,
    outputs_dir: Path = OUTPUTS,
) -> tuple[int, str]:
    """Execute a category's declared verifier; return its exit code and combined output."""
    completed = subprocess.run(
        [
            sys.executable,
            str(GENERATE_STANDARDS),
            "--check-category",
            name,
            "--snapshot",
            str(snapshot),
            "--outputs-dir",
            str(outputs_dir),
        ],
        capture_output=True,
        text=True,
    )
    return completed.returncode, (completed.stdout or "") + (completed.stderr or "")


def check(
    coverage: dict[str, Any],
    standard: dict[str, Any],
    output_standard: dict[str, Any],
    snapshot: Path = SNAPSHOT,
    actions: set[str] | None = None,
    registry: set[str] | None = None,
    clauses: set[str] | None = None,
    runner: Callable[[str], tuple[int, str]] = run_category,
    static_only: bool = False,
) -> list[str]:
    problems: list[str] = []
    rules = standard.get("rules") or {}
    templates = output_standard.get("templates") or {}
    template_categories = set(templates)
    actions = actions if actions is not None else action_names()
    registry = registry if registry is not None else registry_names(standard)
    clauses = clauses if clauses is not None else manifest_clauses()
    snapshot_gap = None if static_only else snapshot_problem(snapshot)
    skip_snapshot = static_only or snapshot_gap is not None

    if coverage.get("version") != 1:
        problems.append("coverage version must be 1")
    entries = coverage.get("entries")
    if not isinstance(entries, dict) or not entries:
        problems.append("coverage.entries must be a non-empty object")
        if snapshot_gap is not None:
            problems.append(snapshot_gap)
        return problems
    missing = sorted(set(rules) - set(entries))
    unknown = sorted(set(entries) - set(rules))
    if missing:
        problems.append(f"rule(s) with no coverage entry: {missing}")
    if unknown:
        problems.append(f"coverage entr(y/ies) for no rule: {unknown}")

    for name in sorted(set(entries) & set(rules)):
        entry = entries[name]
        rule = rules[name]
        if not isinstance(entry, dict):
            problems.append(f"{name}: the entry is not an object")
            continue
        if entry.get("standard") != rule.get("standard"):
            problems.append(
                f"{name}: standard {entry.get('standard')!r} != matrix {rule.get('standard')!r}"
            )
        if entry.get("spec") != rule.get("spec"):
            problems.append(f"{name}: spec {entry.get('spec')!r} != matrix {rule.get('spec')!r}")
        categories = entry.get("categories")
        if not isinstance(categories, list):
            problems.append(f"{name}: categories must be a list")
        else:
            for category in categories:
                if category not in template_categories:
                    problems.append(f"{name}: unknown category {category!r}")
            if not categories and rule.get("standard") != "SPEC":
                problems.append(f"{name}: a non-SPEC rule must name at least one category")
        source = entry.get("source")
        if not isinstance(source, dict):
            problems.append(f"{name}: source must be an object")
        elif "action" in source:
            if str(source["action"]) not in actions:
                problems.append(f"{name}: unknown live action {source['action']!r}")
        elif "file" in source:
            file = str(source.get("file") or "")
            path = str(source.get("pointer") or "/")
            if not file:
                problems.append(f"{name}: source file is empty")
            if source.get("available") == "live" and not str(source.get("reason") or "").strip():
                problems.append(f"{name}: a live-only source must state its reason")
            if not skip_snapshot:
                document = None
                target = snapshot / file
                if not file or not target.is_file():
                    problems.append(f"{name}: snapshot file {file!r} does not exist")
                else:
                    try:
                        document = pointer(read_json(target), path)
                    except (ValueError, json.JSONDecodeError) as error:
                        problems.append(f"{name}: source {file}#{path} is unreadable: {error}")
                if source.get("available") == "live":
                    if document is not None:
                        problems.append(
                            f"{name}: {file}#{path} is marked live-only but resolves in the "
                            "committed pack; remove the flag"
                        )
                elif document is None:
                    problems.append(f"{name}: source {file}#{path} does not resolve in the snapshot")
        else:
            problems.append(f"{name}: source names neither a file+pointer nor an action")
        verifier = entry.get("verifier")
        if not isinstance(verifier, dict):
            problems.append(f"{name}: verifier must be an object")
            continue
        kind = verifier.get("kind")
        if kind == "registry":
            if str(verifier.get("name")) not in registry:
                problems.append(f"{name}: unknown registry check {verifier.get('name')!r}")
        elif kind == "manifest":
            if str(verifier.get("clause")) not in clauses:
                problems.append(f"{name}: unknown manifest clause {verifier.get('clause')!r}")
        else:
            problems.append(f"{name}: verifier kind must be registry or manifest")

    # Every output-standard category is covered in its own right; the rule map above only proves
    # the categories some rule happens to name.
    category_map = coverage.get("categories")
    if not isinstance(category_map, dict) or not category_map:
        problems.append("coverage.categories must be a non-empty object")
        category_map = {}
    unmapped = sorted(template_categories - set(category_map))
    unknown_categories = sorted(set(category_map) - template_categories)
    if unmapped:
        problems.append(f"output-standard categor(y/ies) with no coverage entry: {unmapped}")
    if unknown_categories:
        problems.append(
            f"category coverage entr(y/ies) for no output-standard category: {unknown_categories}"
        )
    for name in sorted(set(category_map) & template_categories):
        entry = category_map[name]
        template = templates[name] if isinstance(templates[name], dict) else {}
        if not isinstance(entry, dict):
            problems.append(f"category {name}: the entry is not an object")
            continue
        if entry.get("standard") != template.get("standard"):
            problems.append(
                f"category {name}: standard {entry.get('standard')!r} "
                f"!= template {template.get('standard')!r}"
            )
        if entry.get("spec") != template.get("spec"):
            problems.append(
                f"category {name}: spec {entry.get('spec')!r} != template {template.get('spec')!r}"
            )
        declared = template.get("verifier")
        expected = f"generate-standards.py --check-category {name}"
        if declared != expected:
            problems.append(
                f"category {name}: verifier {declared!r} != {expected!r} "
                "(the existing verifier)"
            )
            continue
        if skip_snapshot:
            continue
        code, output = runner(name)
        detail = " ".join(output.split()) or "no output"
        if code == 0 or (code == 2 and "no instance row or trigger exists" in output):
            continue
        if code == 1:
            problems.append(f"category {name}: verifier reports problem(s): {detail}")
        else:
            problems.append(f"category {name}: verifier cannot check the category: {detail}")
    if snapshot_gap is not None:
        problems.append(snapshot_gap)
    return problems


def load_inputs() -> tuple[dict[str, Any], dict[str, Any], dict[str, Any], Path]:
    return (
        read_json(COVERAGE),
        read_json(STANDARD),
        read_json(OUTPUT_STANDARD),
        SNAPSHOT,
    )


def write_fixture_snapshot(directory: Path, coverage: dict[str, Any]) -> Path:
    """A small synthetic snapshot that resolves every pointer the committed map names.

    The self-test must prove the offline mechanism without reading the gitignored published
    snapshot, so it materialises only the files and pointers the coverage map itself declares.
    """
    documents: dict[str, dict[str, Any]] = {name: {} for name in SNAPSHOT_FILES}
    for entry in (coverage.get("entries") or {}).values():
        source = entry.get("source") if isinstance(entry, dict) else None
        if not isinstance(source, dict) or "file" not in source:
            continue
        name = str(source.get("file") or "")
        if not name:
            continue
        node = documents.setdefault(name, {})
        path = str(source.get("pointer") or "/")
        parts = [
            part.replace("~1", "/").replace("~0", "~")
            for part in path.lstrip("/").split("/")
            if part
        ]
        for part in parts[:-1]:
            child = node.get(part)
            if not isinstance(child, dict):
                child = {}
                node[part] = child
            node = child
        if parts:
            node.setdefault(parts[-1], [])
    directory.mkdir(parents=True, exist_ok=True)
    for name, document in documents.items():
        (directory / name).write_text(json.dumps(document), encoding="utf-8")
    return directory


def self_test() -> int:
    coverage, standard, output_standard, _ = load_inputs()
    actions = action_names()
    registry = registry_names(standard)
    clauses = manifest_clauses()
    fixture = tempfile.TemporaryDirectory(prefix="standards-coverage-")
    snapshot = write_fixture_snapshot(Path(fixture.name) / "snapshot", coverage)

    def fake_runner(name: str) -> tuple[int, str]:
        return 0, f"check-category {name}: ok (1 instance(s))"

    def mutate(change) -> list[str]:
        variant = copy.deepcopy(coverage)
        change(variant)
        return check(
            variant, standard, output_standard, snapshot, actions, registry, clauses,
            runner=fake_runner,
        )

    baseline = check(
        coverage, standard, output_standard, snapshot, actions, registry, clauses,
        runner=fake_runner,
    )
    assert not baseline, f"the committed coverage must pass: {baseline}"

    def refuse_runner(name: str) -> tuple[int, str]:
        raise AssertionError(f"category verifier ran without a materialised snapshot: {name}")

    absent = Path(fixture.name) / "absent"
    problems = check(
        coverage, standard, output_standard, absent, actions, registry, clauses,
        runner=refuse_runner,
    )
    assert problems, "self-test: an absent snapshot was accepted"
    assert len(problems) == 1 and "snapshot not materialised" in problems[0], (
        f"self-test: an absent snapshot produced {problems}, expected one snapshot diagnostic"
    )
    print("standards-coverage: self-test case an absent snapshot fails with one diagnostic OK")

    corrupt = write_fixture_snapshot(Path(fixture.name) / "corrupt", coverage)
    (corrupt / "msp.json").write_text("{not json", encoding="utf-8")
    problems = check(
        coverage, standard, output_standard, corrupt, actions, registry, clauses,
        runner=refuse_runner,
    )
    assert problems, "self-test: a corrupt snapshot was accepted"
    assert len(problems) == 1 and "is not usable" in problems[0], (
        f"self-test: a corrupt snapshot produced {problems}, expected one diagnostic"
    )
    print("standards-coverage: self-test case a corrupt snapshot fails with one diagnostic OK")

    variant = copy.deepcopy(coverage)
    variant["entries"].pop(sorted(variant["entries"])[0])
    problems = check(
        variant, standard, output_standard, absent, actions, registry, clauses,
        runner=refuse_runner,
    )
    assert any("no coverage entry" in problem for problem in problems), (
        f"self-test: an absent snapshot hid a tracked-input defect: {problems}"
    )
    assert any("snapshot not materialised" in problem for problem in problems), (
        f"self-test: an absent snapshot lost its diagnostic: {problems}"
    )
    print("standards-coverage: self-test case tracked-input defect still fails without a snapshot OK")

    problems = check(
        coverage, standard, output_standard, absent, actions, registry, clauses,
        runner=refuse_runner, static_only=True,
    )
    assert not problems, f"self-test: static-only on tracked inputs must pass: {problems}"
    print("standards-coverage: self-test case static-only passes on tracked inputs OK")

    broken_verifier = copy.deepcopy(coverage)
    for entry in broken_verifier["entries"].values():
        verifier = entry.get("verifier")
        if isinstance(verifier, dict) and verifier.get("kind") == "registry":
            verifier["name"] = "NO_SUCH_CHECK"
            break
    problems = check(
        broken_verifier, standard, output_standard, absent, actions, registry, clauses,
        runner=refuse_runner, static_only=True,
    )
    assert any("unknown registry check" in problem for problem in problems), (
        f"self-test: static-only skipped verifier-name validation: {problems}"
    )
    print("standards-coverage: self-test case static-only still validates verifier names OK")

    tampered = write_fixture_snapshot(Path(fixture.name) / "tampered", coverage)
    msp = read_json(tampered / "msp.json")
    msp.pop("cadences", None)
    (tampered / "msp.json").write_text(json.dumps(msp), encoding="utf-8")
    problems = check(
        coverage, standard, output_standard, tampered, actions, registry, clauses,
        runner=fake_runner,
    )
    assert any("does not resolve in the snapshot" in problem for problem in problems), (
        f"self-test: a tampered snapshot source was accepted: {problems}"
    )
    print("standards-coverage: self-test case a tampered snapshot pointer fails closed OK")

    def failing_runner(name: str) -> tuple[int, str]:
        return 1, f"check-category {name}: missing document for instance x"

    problems = check(
        coverage, standard, output_standard, snapshot, actions, registry, clauses,
        runner=failing_runner,
    )
    assert any("verifier reports problem" in problem for problem in problems), (
        f"self-test: a failing category verifier was accepted: {problems}"
    )
    print("standards-coverage: self-test case a failing category verifier fails closed OK")

    def drop(variant):
        variant["entries"].pop(sorted(variant["entries"])[0])

    def add_unknown(variant):
        variant["entries"]["not_a_rule"] = copy.deepcopy(
            next(iter(variant["entries"].values()))
        )

    def unknown_registry(variant):
        variant["entries"]["programme_outputs"]["verifier"] = {
            "kind": "registry", "name": "nope_nope",
        }

    def unknown_clause(variant):
        variant["entries"]["wsjf_inputs_missing"]["verifier"] = {
            "kind": "manifest", "clause": "nope-clause",
        }

    def absent_source(variant):
        variant["entries"]["programme_outputs"]["source"] = {
            "file": "programme.json", "pointer": "/nope",
        }

    def stale_live(variant):
        variant["entries"]["demo_credit_missing"]["source"] = {
            "file": "msp.json", "pointer": "/cadences", "available": "live", "reason": "test",
        }

    def unknown_action(variant):
        variant["entries"]["programme_outputs"]["source"] = {"action": "nope.nope"}

    def unknown_category(variant):
        variant["entries"]["programme_outputs"]["categories"] = ["nope-category"]

    def standard_mismatch(variant):
        variant["entries"]["programme_outputs"]["standard"] = "PMP"

    def spec_mismatch(variant):
        variant["entries"]["programme_outputs"]["spec"] = "§9.9"

    def drop_category(variant):
        variant["categories"].pop("mandate")

    def add_unknown_category(variant):
        variant["categories"]["not-a-category"] = {
            "standard": "SPEC",
            "spec": "§5",
            "check": "generate-standards.py --check#not-a-category",
        }

    def category_standard_mismatch(variant):
        variant["categories"]["mandate"]["standard"] = "PMP"

    def category_spec_mismatch(variant):
        variant["categories"]["mandate"]["spec"] = "§9.9"

    def absent_category_map(variant):
        variant.pop("categories")

    cases = {
        "an orphan rule fails": (drop, "no coverage entry"),
        "an entry for no rule fails": (add_unknown, "for no rule"),
        "an unknown registry check fails": (unknown_registry, "unknown registry check"),
        "an unknown manifest clause fails": (unknown_clause, "unknown manifest clause"),
        "an absent snapshot source fails": (absent_source, "does not resolve"),
        "a stale live-only flag fails": (stale_live, "marked live-only but resolves"),
        "an unknown live action fails": (unknown_action, "unknown live action"),
        "an unknown category fails": (unknown_category, "unknown category"),
        "a standard mismatch fails": (standard_mismatch, "!= matrix"),
        "a spec mismatch fails": (spec_mismatch, "!= matrix"),
        "a missing category fails": (drop_category, "'mandate'"),
        "a category entry for no template fails": (add_unknown_category, "for no output-standard"),
        "a category standard mismatch fails": (category_standard_mismatch, "!= template"),
        "a category spec mismatch fails": (category_spec_mismatch, "!= template"),
        "a missing category map fails": (absent_category_map, "coverage.categories"),
    }
    for label, (change, needle) in cases.items():
        problems = mutate(change)
        assert problems, f"self-test: {label} was accepted"
        assert any(needle in problem for problem in problems), (
            f"self-test: {label} produced {problems}, expected one naming {needle!r}"
        )
        print(f"standards-coverage: self-test case {label} OK")

    def mutate_template(change) -> list[str]:
        variant = copy.deepcopy(output_standard)
        change(variant)
        return check(
            coverage, standard, variant, snapshot, actions, registry, clauses,
            runner=fake_runner,
        )

    def invented_category_verifier(variant):
        variant["templates"]["mandate"]["verifier"] = "scripts/invented-linter.py --all"

    problems = mutate_template(invented_category_verifier)
    assert problems, "self-test: an invented category verifier was accepted"
    assert any("--check-category mandate" in problem for problem in problems), (
        f"self-test: an invented category verifier produced {problems}"
    )
    print("standards-coverage: self-test case an invented category verifier fails OK")

    def undeclared_category_verifier(variant):
        variant["templates"]["mandate"].pop("verifier")

    problems = mutate_template(undeclared_category_verifier)
    assert problems, "self-test: an undeclared category verifier was accepted"
    assert any("category mandate: verifier None" in problem for problem in problems), (
        f"self-test: an undeclared category verifier produced {problems}"
    )
    print("standards-coverage: self-test case an undeclared category verifier fails OK")

    def unknown_category_runner(name: str) -> tuple[int, str]:
        return 2, f"check-category {name}: unknown category"

    problems = check(
        coverage, standard, output_standard, snapshot, actions, registry, clauses,
        runner=unknown_category_runner,
    )
    assert problems, "self-test: an unknown-category verifier exit was accepted"
    assert any("unknown category" in problem for problem in problems), (
        f"self-test: an unknown-category verifier exit produced {problems}"
    )
    print("standards-coverage: self-test case an unknown-category verifier exit fails OK")

    def no_instance_runner(name: str) -> tuple[int, str]:
        return 2, f"check-category {name}: no instance row or trigger exists"

    problems = check(
        coverage, standard, output_standard, snapshot, actions, registry, clauses,
        runner=no_instance_runner,
    )
    assert not problems, f"self-test: a no-instance verifier exit must be covered: {problems}"
    print("standards-coverage: self-test case a no-instance verifier exit is covered OK")

    fixture.cleanup()
    print(
        f"standards-coverage: self-test OK ({len(coverage['entries'])} rules, "
        f"{len(coverage['categories'])} categories, {len(clauses)} manifest clauses, "
        f"{len(registry)} registry checks)"
    )
    return 0


def main() -> int:
    global VERIFY_PROJECT, MANIFESTS
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--coverage", type=Path, default=COVERAGE)
    parser.add_argument("--standard", type=Path, default=STANDARD)
    parser.add_argument("--output-standard", type=Path, default=OUTPUT_STANDARD)
    parser.add_argument("--snapshot", type=Path, default=SNAPSHOT)
    parser.add_argument("--outputs-dir", type=Path, default=OUTPUTS)
    parser.add_argument("--actions", type=Path, default=ACTIONS)
    parser.add_argument("--manifests", type=Path, default=MANIFESTS)
    parser.add_argument("--verify-project", type=Path, default=VERIFY_PROJECT)
    parser.add_argument(
        "--check", action="store_true", help="verify the committed map (the default action)"
    )
    parser.add_argument(
        "--static-only",
        action="store_true",
        help="verify only tracked inputs; skip the snapshot pointers and category verifiers "
        "(never a full-coverage verdict)",
    )
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()

    VERIFY_PROJECT = args.verify_project
    MANIFESTS = args.manifests
    if args.self_test:
        return self_test()
    coverage = read_json(args.coverage)
    standard = read_json(args.standard)
    output_standard = read_json(args.output_standard)
    snapshot_gap = None if args.static_only else snapshot_problem(args.snapshot)
    problems = check(
        coverage,
        standard,
        output_standard,
        args.snapshot,
        action_names(args.actions),
        registry_names(standard),
        manifest_clauses(args.manifests),
        runner=lambda name: run_category(name, args.snapshot, args.outputs_dir),
        static_only=args.static_only,
    )
    if problems:
        print("standards-coverage: FAIL", file=sys.stderr)
        if snapshot_gap is None and not args.static_only:
            print(
                f"standards-coverage: snapshot {snapshot_provenance(args.snapshot)}",
                file=sys.stderr,
            )
        for problem in problems:
            print(f"  - {problem}", file=sys.stderr)
        if problems == [snapshot_gap]:
            return 2
        return 1
    if args.static_only:
        print(
            f"standards-coverage: static checks OK ({len(coverage['entries'])} rules; "
            f"{len(coverage['categories'])} output-standard categories mapped); "
            "snapshot-dependent checks NOT RUN (source pointers and category verifiers "
            "skipped by --static-only)"
        )
        return 0
    live = [name for name, entry in (coverage["entries"]).items()
            if (entry.get("source") or {}).get("available") == "live"]
    print(
        f"standards-coverage: {len(coverage['entries'])} rules covered; "
        f"{len(coverage['categories'])} output-standard categories covered; "
        f"{len(live)} live-only source(s){': ' + ', '.join(sorted(live)) if live else ''}"
    )
    print(f"standards-coverage: snapshot {snapshot_provenance(args.snapshot)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
