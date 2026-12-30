#!/usr/bin/env bash
# T0 (#4299, #4451) — does each scenario of acceptance/programme/T0.toml have a consistent evidence
# file for its test?
#
# The manifest's [[scenario]] rows name the tests (`test`); this script holds no list of its own.
# Each must be a Rust test. It never runs here: `ok` means that one of two evidence files is consistent
# for it:
#     docs/evidence/rework/T0/ci-evidence.json, the CI evidence pin. verify-project.py must accept
#       it for this test at the merge SHA that the manifest's T0-ci-evidence-pin check names. The
#       pin must also record a successful run conclusion and one commit, every digest in it must be
#       that of the file in git at that commit, and its output must hold the PASS line of exactly
#       this test (crate, test binary and full test path).
#     docs/evidence/rework/T0/wp-test-evidence.json, the receipt of the work-package-tests job of
#       gate-evidence.yml. It must name this repository, a ref, a run, an attempt and a commit, and
#       record exactly this test once as `ok` in a cargo run that exited 0.
#     Either way the test file must be the same in git at the run's commit and in the working tree.
#     A test that is only defined fails with "not proven".
# A scenario that names another kind of test is refused. The script never compiles and never uses the network.
#
# So an `ok` shows the format, names and digests of a file. It does not show:
#   - that the run exists on GitHub. Anyone can write either file by hand so that it passes here.
#   - that the code is unchanged since. Only the files that a pin lists are bound, and for a receipt
#     only the test file. The `ok` line says how many files under crates/, apps/, migrations/ and
#     seed/, and Cargo files, differ from the commit in the file.
# The file is a reading aid, and an `ok` proves no scenario. A T0 scenario is proven only once conveyor's
# own record of commits on main holds its pass; on 2026-12-30 that route was not on main (#4596, #4598).
#
# Usage: bash scripts/ci/tests/t0_model_contracts_proof.sh [<scenario-id> ...]   (default: all)
#   Prints `ok: <id> ...` or `FAIL: <id> ...` for each scenario. Exits 0 when all pass, 1 when one
#   fails, 2 for an id the manifest does not declare.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

python3 -I - "$@" <<'PY'
import importlib.util
import json
import re
import shlex
import subprocess
import sys
import tomllib
from pathlib import Path

sys.dont_write_bytecode = True
ONLY = sys.argv[1:]
CHECK_ID = "T0-ci-evidence-pin"
MANIFEST = tomllib.loads(Path("acceptance/programme/T0.toml").read_text(encoding="utf-8"))


# The helpers by whole path, so that a receipt of this script binds them (`_named_scripts` in
# verify-project.py). ci_evidence_pin.py loads the second one by itself.
READER = "scripts/ci/ci_evidence_pin.py"
DIGESTS = "scripts/ci/gate_evidence.py"


def load(path: str):
    spec = importlib.util.spec_from_file_location(Path(path).stem, Path(path).resolve())
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


evidence = load(READER)
if Path(evidence.gate_evidence.__file__).resolve() != Path(DIGESTS).resolve():
    sys.exit(f"{READER} does not load {DIGESTS}")


def pin_merge_sha() -> str:
    for row in MANIFEST.get("check") or []:
        if row.get("id") == CHECK_ID:
            tokens = shlex.split(str(row.get("command") or ""))
            if "--merge-sha" in tokens[:-1]:
                return tokens[tokens.index("--merge-sha") + 1]
    return ""


def recorded(name: str) -> dict | None:
    """The JSON object in T0's evidence directory; None when there is no such file."""
    path = Path("docs/evidence/rework/T0") / name
    if not path.is_file():
        return None
    try:
        document = json.loads(path.read_text(encoding="utf-8"))
    except ValueError:
        document = None
    return document if isinstance(document, dict) else {}


def pin_problem(test: str) -> str:
    pin = recorded("ci-evidence.json")
    if pin is None:
        return "no CI evidence pin is recorded"
    sha = pin_merge_sha()
    if not re.fullmatch(r"[0-9a-f]{40}", sha):
        return f"{CHECK_ID} names no 40-hex merge SHA"
    run = subprocess.run(
        [sys.executable, "-I", "scripts/verify-project.py", "--ci-evidence-pin", "T0",
         "--check-id", CHECK_ID, "--filter", test, "--merge-sha", sha],
        capture_output=True, text=True,
    )
    if "does not cover the check's filter" in run.stderr:
        return f"the CI evidence pin at {sha[:12]} does not list this test"
    if run.returncode != 0:
        detail = (run.stderr.strip() or run.stdout.strip() or "no output").splitlines()[-1]
        return f"the CI evidence pin check exited {run.returncode}: {detail}"
    return "; ".join(evidence.test_proof_problems(pin, test, Path.cwd()))


def receipt_problem(test: str) -> str:
    receipt = recorded("wp-test-evidence.json")
    if receipt is None:
        return "no named-test receipt is recorded"
    return "; ".join(evidence.receipt_problems(receipt, test, Path.cwd()))


def consistent(name: str) -> str:
    """What `ok` means, and how far the code has moved since the commit in the file."""
    commit = recorded(name)["commit"]
    run = subprocess.run(
        ["git", "diff", "--name-only", commit, "--", "crates", "apps", "migrations", "seed",
         ":(glob)**/Cargo.toml", "Cargo.lock"],
        capture_output=True, text=True,
    )
    changed = len(run.stdout.splitlines()) if run.returncode == 0 else "an unknown number of"
    return (
        f"did not run here: the format, names and digests in evidence file {name} are consistent; this does "
        f"not show that the run is genuine; {changed} code files differ from its commit {commit[:12]}"
    )


def rust_result(test: str) -> tuple[str, str]:
    """(why no evidence file is consistent for the Rust test, or empty; what the `ok` line says)."""
    path, name = test.split("::", 1)
    if not Path(path).is_file():
        return f"missing {path}", ""
    source = Path(path).read_text(encoding="utf-8")
    if not re.search(rf"\bfn {re.escape(name)}\(", source):
        return f"{path} does not define {name}", ""
    if evidence.gate_evidence.rust_test_ignored(source, name):
        return f"{test} is #[ignore]d", ""
    pin = pin_problem(test)
    if not pin:
        return "", consistent("ci-evidence.json")
    receipt = receipt_problem(test)
    if not receipt:
        return "", consistent("wp-test-evidence.json")
    return f"not proven: nothing here executes {test}; {pin}; {receipt}", ""


declared = {str(row.get("id")): row for row in MANIFEST.get("scenario") or []}
unknown = [sid for sid in ONLY if sid not in declared]
if unknown or not declared:
    print(f"t0_model_contracts_proof: unknown scenario: {' '.join(unknown) or '(none declared)'}", file=sys.stderr)
    raise SystemExit(2)
rows = [declared[sid] for sid in ONLY or declared]
failed = 0
for row in rows:
    test = str(row.get("test") or "")
    if re.fullmatch(r"crates/[\w./-]+\.rs::\w+", test):
        problem, how = rust_result(test)
    else:
        problem, how = f"names no Rust test of conveyor: {test!r}", ""
    if problem:
        failed += 1
        print(f"FAIL: {row['id']} {problem}")
    else:
        print(f"ok: {row['id']} {test} {how}")
raise SystemExit(1 if failed else 0)
PY
