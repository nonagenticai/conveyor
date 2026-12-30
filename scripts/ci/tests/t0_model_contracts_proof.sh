#!/usr/bin/env bash
# T0 (#4299, #4451) — does each scenario of acceptance/programme/T0.toml have a passing test?
#
# The manifest's [[scenario]] rows name the tests (`test`); this script holds no list of its own.
#   Rust test    passes only when the CI evidence pin docs/evidence/rework/T0/ci-evidence.json
#                records that the test passed, at the merge SHA the manifest's T0-ci-evidence-pin
#                check names, and the files the pin lists still have the recorded digests. A test
#                that is only defined fails here with "not proven": nothing executed it.
#   Python test  runs here, offline.
# It never compiles and never uses the network. Only the files a pin lists are bound; a change to
# any other file a test depends on is not detected here.
#
# Usage: bash scripts/ci/tests/t0_model_contracts_proof.sh [<scenario-id> ...]   (default: all)
#   Prints `ok: <id> ...` or `FAIL: <id> ...` for each scenario. Exits 0 when all pass, 1 when one
#   fails, 2 for an id the manifest does not declare.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

python3 -I - "$@" <<'PY'
import importlib.util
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


def rust_test_ignored(source: str, name: str) -> bool:
    spec = importlib.util.spec_from_file_location(
        "gate_evidence", Path("scripts/ci/gate_evidence.py").resolve()
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.rust_test_ignored(source, name)


def pin_merge_sha() -> str:
    for row in MANIFEST.get("check") or []:
        if row.get("id") == CHECK_ID:
            tokens = shlex.split(str(row.get("command") or ""))
            if "--merge-sha" in tokens[:-1]:
                return tokens[tokens.index("--merge-sha") + 1]
    return ""


def rust_problem(test: str) -> str:
    path, name = test.split("::", 1)
    if not Path(path).is_file():
        return f"missing {path}"
    source = Path(path).read_text(encoding="utf-8")
    if not re.search(rf"\bfn {re.escape(name)}\(", source):
        return f"{path} does not define {name}"
    if rust_test_ignored(source, name):
        return f"{test} is #[ignore]d"
    sha = pin_merge_sha()
    if not re.fullmatch(r"[0-9a-f]{40}", sha):
        return f"not proven: {CHECK_ID} names no 40-hex merge SHA"
    run = subprocess.run(
        [sys.executable, "-I", "scripts/verify-project.py", "--ci-evidence-pin", "T0",
         "--check-id", CHECK_ID, "--filter", test, "--merge-sha", sha],
        capture_output=True, text=True,
    )
    if run.returncode == 0:
        return ""
    if run.returncode == 3:
        return f"not proven: no CI evidence pin is recorded, and nothing here executes {test}"
    if "does not cover the check's filter" in run.stderr:
        return f"not proven: the CI evidence pin at {sha[:12]} does not list {test}, and nothing here executes it"
    detail = (run.stderr.strip() or run.stdout.strip() or "no output").splitlines()[-1]
    return f"not proven: the CI evidence pin check exited {run.returncode}: {detail}"


def python_problem(test: str) -> str:
    path, name = test.split("::", 1)
    if not Path(path).is_file():
        return f"missing {path}"
    run = subprocess.run([sys.executable, "-I", path, name], capture_output=True, text=True)
    if run.returncode != 0:
        return f"{test} exited {run.returncode}: {(run.stderr.strip() or 'no output').splitlines()[-1]}"
    ran = re.search(r"^Ran (\d+) tests? in ", run.stderr, re.M)
    if not ran or int(ran.group(1)) == 0:
        return f"{test} ran no test"
    if not re.search(r"^OK$", run.stderr, re.M):
        return f"{test} skipped a test or expected a failure"
    return ""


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
        problem, how = rust_problem(test), "passed in the pinned CI run"
    elif re.fullmatch(r"scripts/ci/tests/\w+\.py::\w+", test):
        problem, how = python_problem(test), "passed here"
    else:
        problem, how = f"names no test this script can prove: {test!r}", ""
    if problem:
        failed += 1
        print(f"FAIL: {row['id']} {problem}")
    else:
        print(f"ok: {row['id']} {test} {how}")
raise SystemExit(1 if failed else 0)
PY
