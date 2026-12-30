#!/usr/bin/env bash
# T7 WP2 (conveyor#4127, wp:f639bea9) — no local Rust compilation (CON-08), for Operations.
#
# @verify=t7-wp2.1 — T7's acceptance commands and the commit gate over T7's Rust source start no local compiler
#
# Scenario t7-wp2.2 (a T7 push compiles on GitHub) is proved by the recorded preflight runs of the
# T7 branches, not here. Two supporting text guards live here and prove no behaviour:
#   t7-wp2.2-text — preflight.yml's push triggers match the T7 branch names
#   t7-wp2.3-text — no T7 source or contract sends a reader to a local compile route
#
# t7-wp2.1 RUNS the commands with trapped `cargo`, `rustc`, `cargo-nextest` and `cargo-guard` first
# on PATH. The trap passes the non-compiling subcommands (fmt, metadata, --version) through and
# records and refuses everything else. Every check carries a control that must be caught.
#
# Out of scope: scripts/ci/gate-affected.sh, the repository-wide half of CON-08. conveyor#4588
# removes its local compile route (gate-hosted-verdict.1 to .4 in gate_affected_scope.sh).
#
# Offline; no network, database or compile.
# Usage: bash scripts/ci/tests/t7_no_local_compile.sh [t7-wp2.1|t7-wp2.2-text|t7-wp2.3-text]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

python3 -I - "$@" <<'PY'
import fnmatch
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

MANIFEST = Path("acceptance/programme/T7.toml")
PREFLIGHT = Path(".github/workflows/preflight.yml")
CONTRACT = Path("docs/plans/architecture/services/AS-30-operations.md")
# The branch names of the three anchor issues (#4125, #4126, #4127).
BRANCHES = (
    "wp/T7-ee8087e1-architecture-contract-and-scope-baseline",
    "wp/T7-87cca2a4-one-service-one-database-one-database-user-con-0",
    "wp/T7-f639bea9-no-local-rust-compilation-con-08",
)
T7_RUST = ("crates/actions/src/ops", "crates/ops", "crates/host")
T7_TESTS = ("crates/actions/tests", "crates/api/tests")
TRAP = """#!/usr/bin/env bash
tool="$(basename "$0")"
case "$tool:${1:-}" in
  cargo:fmt|cargo:metadata|cargo:--version|cargo:-V) exec "$T7_REAL_CARGO" "$@" ;;
  rustc:-vV|rustc:-V|rustc:--version|rustc:--print) exec "$T7_REAL_RUSTC" "$@" ;;
esac
echo "$tool $*" >> "$T7_TRAP_LOG"
echo "t7 trap: refused a local compile: $tool $*" >&2
exit 97
"""


def fail(identifier, errors):
    for e in errors:
        print(f"FAIL: {identifier} {e}")
    if errors:
        raise SystemExit(1)


def trapped(command, extra=None):
    """Run `command` under the trap; return (exit, output, the compiler calls it made)."""
    with tempfile.TemporaryDirectory() as tmp:
        bin_dir, log = Path(tmp) / "bin", Path(tmp) / "calls"
        bin_dir.mkdir()
        log.touch()
        for tool in ("cargo", "rustc", "cargo-nextest", "cargo-guard"):
            (bin_dir / tool).write_text(TRAP, encoding="utf-8")
            (bin_dir / tool).chmod(0o755)
        env = dict(os.environ)
        env.update(
            PATH=f"{bin_dir}{os.pathsep}{env['PATH']}",
            CARGO_GUARD=str(bin_dir / "cargo-guard"),
            T7_TRAP_LOG=str(log),
            T7_REAL_CARGO=shutil.which("cargo") or "/nonexistent/cargo",
            T7_REAL_RUSTC=shutil.which("rustc") or "/nonexistent/rustc",
        )
        env.update(extra or {})
        run = subprocess.run(["bash", "-c", command], env=env, text=True,
                             stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        return run.returncode, run.stdout, log.read_text(encoding="utf-8").splitlines()


def wp21():
    for command in ("cargo test -p conveyor-actions --test integration ops",
                    "cargo nextest run -p conveyor-ops",
                    '"$CARGO_GUARD" clippy -p conveyor-actions'):
        if len(trapped(command)[2]) != 1:
            fail("t7-wp2.1", [f"control: {command!r} was not caught"])
    manifest = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
    commands = {row["command"]: {} for row in manifest["scenario"]}
    commands.update({row["command"]: {} for row in manifest["check"] if row["id"] == "T7-ops-gate"})
    commands["bash scripts/ci/tests/t7_architecture_contract.sh"] = {}
    commands["bash scripts/ci/tests/t7_db_ownership.sh t7-wp1.2-text"] = {}
    commands["bash scripts/ci/early-gate.sh"] = {
        "EARLY_GATE_FILES": " ".join(str(p) for p in sorted(Path(T7_RUST[0]).glob("*.rs")))}
    errors = []
    for command, extra in commands.items():
        code, output, calls = trapped(command, extra)
        errors += [f"{command!r} started a local compiler: {c}" for c in calls]
        if code != 0:
            errors.append(f"{command!r} exited {code}: {output.strip()[-400:]}")
    fail("t7-wp2.1", errors)
    print(f"ok: t7-wp2.1 {len(commands)} T7 acceptance and commit-gate commands passed and started no compiler")


def push_patterns(text):
    found = re.search(r"^  push:\n    branches: \[([^\]]*)\]", text, re.M)
    return re.findall(r"'([^']+)'", found.group(1)) if found else []


def route_errors(text):
    patterns = push_patterns(text)
    errors = [f"{b} starts no preflight run" for b in BRANCHES
              if not any(fnmatch.fnmatchcase(b, p.replace("**", "*")) for p in patterns)]
    if not re.search(r"^    uses: nonagenticai/ci-workflows/\.github/workflows/rust-preflight\.yml@[0-9a-f]{40}$", text, re.M):
        errors.append("preflight.yml does not call the pinned GitHub-hosted compile workflow")
    return errors


def wp22():
    text = PREFLIGHT.read_text(encoding="utf-8")
    if len(route_errors(text.replace(", 'wp/**'", ""))) != len(BRANCHES):
        fail("t7-wp2.2-text", ["control: a removed wp/** trigger was not caught"])
    fail("t7-wp2.2-text", route_errors(text))
    print(f"ok: t7-wp2.2-text a push of each of the {len(BRANCHES)} T7 branches starts the hosted preflight compile")


def local_routes(sources):
    return [f"{p}:{n}: {l.strip()}" for p, t in sources.items() for n, l in enumerate(t.splitlines(), 1)
            if re.search(r"\brbuild\b|\bcargo-guard|\bcargo (?:\+\S+ )?(?:test|build|check|clippy|run|nextest)\b", l)]


def wp23():
    if len(local_routes({"x": "//! `rbuild -- test -p x`\n/// cargo test -p x\n// cargo fmt"})) != 2:
        fail("t7-wp2.3-text", ["control: a local compile instruction was not caught"])
    paths = [p for root in T7_RUST for p in sorted(Path(root).rglob("*.rs"))]
    paths += [p for root in T7_TESTS for p in sorted(Path(root).glob("ops*.rs"))]
    errors = local_routes({str(p): p.read_text(encoding="utf-8") for p in paths})
    # The contract's Verify cells name the test target in cargo syntax (SVCBDD.1 requires it), so
    # the contract must say where those targets run.
    text = " ".join(CONTRACT.read_text(encoding="utf-8").split())
    if "The commands name test targets; they run in `ci-public.yml`, never on a local machine (CON-08)." not in text:
        errors.append(f"{CONTRACT} does not say where its Verify commands run")
    fail("t7-wp2.3-text", errors)
    print(f"ok: t7-wp2.3-text {len(paths)} T7 Rust files and the contract name no local compile route")


SCENARIOS = {"t7-wp2.1": wp21, "t7-wp2.2-text": wp22, "t7-wp2.3-text": wp23}
args = sys.argv[1:]
if args and args[0] not in SCENARIOS:
    print(f"t7_no_local_compile: unknown scenario: {args[0]}", file=sys.stderr)
    raise SystemExit(2)
for name in args or SCENARIOS:
    SCENARIOS[name]()
PY
