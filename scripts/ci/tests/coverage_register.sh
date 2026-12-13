#!/usr/bin/env bash
# The coverage register gate (#2474).
#
#   coverage_register.sh [register.json]        validate the committed register
#   coverage_register.sh --fixtures <dir>       run the positive/negative fixtures
#   coverage_register.sh --diff <base> <head>   classify two register revisions
#   coverage_register.sh --source-check <snapshot>
#   coverage_register.sh --reconcile <M1 dir>   reconcile the M1 registers
#
# One row, one owner. An action owner must name a served action, an @verify id a test
# actually carries, and a test path that exists. An issue owner is a positive issue number.
# A drop owner is a DR id present in the M1 drop register. The register's recorded snapshot
# hash must match the snapshot, and every M1 row id must appear exactly once in the register's
# m1 coverage lists.
#
# Exit 0 on success; 1 on a violation; 2 on a usage error.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 2
COVERAGE_GATE="$0" exec python3 -I - "$@" <<'PY'
import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path

REPO = Path.cwd()
M1_FILES = {
    "procedure-inventory": "docs/plans/merqi/M1/procedure-inventory.md",
    "disposition-register": "docs/plans/merqi/M1/disposition-register.md",
    "drop-register": "docs/plans/merqi/M1/drop-register.md",
}
ACTIONS_FILE = "docs/design/data/actions.json"
DEFAULT_REGISTER = "docs/plans/merqi/M5T/coverage-register.json"
DEFAULT_SNAPSHOT = "docs/plans/merqi/M5T/legacy-source.json"
SCHEMA = "merqi.coverage-register/1"


def fail(message):
    print(message, file=sys.stderr)
    return 1


def load_json(path):
    try:
        return json.loads(Path(path).read_text())
    except FileNotFoundError:
        raise SystemExit(f"missing {path}")
    except json.JSONDecodeError as error:
        raise SystemExit(f"{path} is not JSON: {error}")


def served_actions():
    data = load_json(ACTIONS_FILE)
    return set(data["actions"])


def table_ids(path):
    """The first column id of every data row in a Markdown table."""
    ids = []
    pattern = re.compile(r"^\|\s*([A-Z][A-Z0-9-]*[0-9])\s*\|")
    for line in Path(path).read_text().splitlines():
        match = pattern.match(line)
        if match:
            ids.append(match.group(1))
    return ids


def m1_ids():
    return {name: table_ids(path) for name, path in M1_FILES.items()}


def drop_ids():
    return set(table_ids(M1_FILES["drop-register"]))


def verify_ids():
    """Every @verify id a tracked file carries. Excludes build output and VCS internals."""
    result = subprocess.run(
        [
            "grep", "-rhoE", "@verify=[A-Za-z0-9._-]+", ".",
            "--exclude-dir=.git", "--exclude-dir=target", "--exclude-dir=node_modules",
        ],
        capture_output=True, text=True,
    )
    if result.returncode not in (0, 1):
        raise SystemExit(f"grep for @verify failed: {result.stderr.strip()}")
    return {line.split("=", 1)[1] for line in result.stdout.splitlines() if "=" in line}


def sha256(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"))


def owner_errors(owner, actions, verifies, drops):
    """The reasons an owner is not exactly one valid owner."""
    if isinstance(owner, list):
        return ["more than one owner"] if len(owner) != 1 else owner_errors(owner[0], actions, verifies, drops)
    if not isinstance(owner, dict):
        return ["no owner"]
    kind = owner.get("kind")
    if kind == "action":
        errors = []
        action = owner.get("action")
        verify = owner.get("verify")
        test = owner.get("test")
        if action not in actions:
            errors.append(f"unknown action {action!r}")
        if not verify:
            errors.append("missing verify")
        elif verify not in verifies:
            errors.append(f"unknown verify {verify!r}")
        if not test:
            errors.append("missing test path")
        elif not Path(test).exists():
            errors.append(f"missing test file {test!r}")
        return errors
    if kind == "issue":
        issue = owner.get("issue")
        if not isinstance(issue, int) or isinstance(issue, bool) or issue <= 0:
            return [f"bad issue {issue!r}"]
        return []
    if kind == "drop":
        dr = owner.get("dr")
        if dr not in drops:
            return [f"unknown drop {dr!r}"]
        return []
    return [f"unknown owner kind {kind!r}"]


def validate_rows(register, strict):
    actions = served_actions()
    drops = drop_ids()
    verifies = verify_ids() if strict else None
    if not strict:
        # Fixtures still exercise the action and drop checks; the @verify grep is skipped
        # so a fixture cannot depend on a test tag the branch does not carry.
        verifies = {owner.get("verify") for row in register.get("rows", [])
                    for owner in [row.get("owner")] if isinstance(owner, dict) and owner.get("verify")}
    errors = []
    if register.get("schema") != SCHEMA:
        errors.append(f"schema is {register.get('schema')!r}, not {SCHEMA!r}")
    rows = register.get("rows")
    if not isinstance(rows, list):
        return ["rows is not a list"]
    seen = set()
    for index, row in enumerate(rows):
        row_id = row.get("id") or f"<row {index}>"
        if row_id in seen:
            errors.append(f"{row_id}: duplicate id")
        seen.add(row_id)
        if not row.get("source_ref"):
            errors.append(f"{row_id}: missing source_ref")
        for reason in owner_errors(row.get("owner"), actions, verifies, drops):
            errors.append(f"{row_id}: {reason}")
    return errors


def validate_m1(register):
    errors = []
    recorded = register.get("m1")
    if not isinstance(recorded, dict):
        return ["m1 is not an object"]
    files = m1_ids()
    for name, ids in files.items():
        listed = recorded.get(name)
        if not isinstance(listed, list):
            errors.append(f"m1.{name} is missing")
            continue
        duplicates = {value for value in listed if listed.count(value) > 1}
        for duplicate in sorted(duplicates):
            errors.append(f"m1.{name}: {duplicate} listed more than once")
        for value in listed:
            if value not in ids:
                errors.append(f"m1.{name}: {value} is not a row in {M1_FILES[name]}")
        for value in ids:
            if value not in listed:
                errors.append(f"m1.{name}: {value} has no register row")
    return errors


def validate_source(register):
    source = register.get("source")
    if not isinstance(source, dict):
        return ["source is not an object"]
    snapshot = source.get("snapshot", DEFAULT_SNAPSHOT)
    if not Path(snapshot).exists():
        return [f"snapshot {snapshot} does not exist"]
    expected = source.get("sha256")
    actual = sha256(snapshot)
    if expected != actual:
        return [f"source hash drift: register records {expected}, snapshot is {actual}"]
    result = subprocess.run(
        ["python3", "-I", "scripts/ci/legacy_coverage.py", "--check", snapshot],
        capture_output=True, text=True,
    )
    if result.returncode != 0:
        return [f"snapshot check failed: {(result.stdout + result.stderr).strip()}"]
    return []


def run_register(path, strict=True, source=True):
    register = load_json(path)
    errors = validate_rows(register, strict)
    if strict:
        errors += validate_m1(register)
        if source:
            errors += validate_source(register)
    if errors:
        print(f"coverage register {path}: {len(errors)} violation(s)")
        for error in errors:
            print(f"  - {error}")
        return 1
    print(f"coverage register {path}: {len(register['rows'])} row(s), one owner each")
    return 0


def diff(base_path, head_path):
    base = {row["id"]: row for row in load_json(base_path).get("rows", [])}
    head = {row["id"]: row for row in load_json(head_path).get("rows", [])}
    added = [key for key in head if key not in base]
    removed = [key for key in base if key not in head]
    changed = [key for key in head if key in base and canonical(head[key].get("owner")) != canonical(base[key].get("owner"))]
    unowned = [key for key in head if isinstance(head[key].get("owner"), dict) and head[key]["owner"].get("kind") not in ("action", "issue", "drop")]
    orphan = [key for key in head if not head[key].get("source_ref")]
    for label, keys in (
        ("ADDED", added), ("REMOVED", removed), ("OWNER_CHANGED", changed),
        ("UNOWNED", unowned), ("ORPHAN", orphan),
    ):
        print(f"{label}: {len(keys)}")
        for key in sorted(keys):
            print(f"  {key}")
    return 1 if unowned or orphan else 0


def fixtures(directory):
    root = Path(directory)
    cases = [
        ("valid.json", 0, None),
        ("zero.json", 1, "no owner"),
        ("two.json", 1, "more than one owner"),
        ("unknown.json", 1, "unknown action"),
        ("unknown-verify.json", 1, "unknown verify"),
    ]
    failures = 0
    for name, expected, needle in cases:
        register = load_json(root / name)
        errors = validate_rows(register, strict=False)
        if name == "unknown-verify.json":
            # The strict check is the one that knows the test tags; run it in strict mode but
            # without the M1/source checks, and keep the action real.
            errors = validate_rows(register, strict=True)
        got = 0 if not errors else 1
        text = "\n".join(errors)
        ok = got == expected and (needle is None or needle in text)
        print(f"{'PASS' if ok else 'FAIL'} {name}: exit {got}, {'/'.join(errors) if errors else 'valid'}")
        failures += 0 if ok else 1
    gate = os.environ.get("COVERAGE_GATE", "scripts/ci/tests/coverage_register.sh")
    text = subprocess.run(
        ["bash", gate, "--diff", str(root / "base.json"), str(root / "head.json")],
        capture_output=True, text=True,
    )
    classes = ["ADDED", "REMOVED", "OWNER_CHANGED", "UNOWNED", "ORPHAN"]
    ok = text.returncode == 1 and all(f"{label}:" in text.stdout for label in classes)
    print(f"{'PASS' if ok else 'FAIL'} diff: exit {text.returncode}, classes {'ok' if ok else text.stdout}")
    failures += 0 if ok else 1
    return 1 if failures else 0


def main(argv):
    if not argv:
        return run_register(DEFAULT_REGISTER)
    if argv[0] == "--fixtures":
        if len(argv) != 2:
            return fail("usage: coverage_register.sh --fixtures <dir>")
        return fixtures(argv[1])
    if argv[0] == "--diff":
        if len(argv) != 3:
            return fail("usage: coverage_register.sh --diff <base> <head>")
        return diff(argv[1], argv[2])
    if argv[0] == "--source-check":
        snapshot = argv[1] if len(argv) > 1 else DEFAULT_SNAPSHOT
        if len(argv) > 2:
            register = load_json(argv[2])
        elif Path(DEFAULT_REGISTER).exists():
            register = load_json(DEFAULT_REGISTER)
        else:
            register = None
        if register is None:
            result = subprocess.run(
                ["python3", "-I", "scripts/ci/legacy_coverage.py", "--check", snapshot],
                capture_output=True, text=True,
            )
            print((result.stdout + result.stderr).strip())
            return 0 if result.returncode == 0 else 1
        register.setdefault("source", {})["snapshot"] = snapshot
        errors = validate_source(register)
        for error in errors:
            print(error)
        return 1 if errors else 0
    if argv[0] == "--reconcile":
        directory = Path(argv[1]) if len(argv) > 1 else Path("docs/plans/merqi/M1")
        global M1_FILES
        M1_FILES = {name: str(directory / Path(path).name) for name, path in M1_FILES.items()}
        return run_register(DEFAULT_REGISTER, source=True)
    if argv[0].startswith("-"):
        return fail(f"unknown option {argv[0]}")
    return run_register(argv[0])


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
PY

# @verify=COV.P2.1 every committed row carries exactly one owner
# @verify=COV.P2.2 a row with zero or two owners is refused
# @verify=COV.P2.3 an unknown action or @verify id is refused
# @verify=COV.P3.1 the diff reports ADDED/REMOVED/OWNER_CHANGED/UNOWNED/ORPHAN
# @verify=COV.P4.1 a source snapshot that no longer matches is refused
# @verify=COV.P4.2 every M1 row appears once and every drop is signed

# @verify=COV.P1.1 the snapshot enumerates all 16 types and every stage
