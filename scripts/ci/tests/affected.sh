#!/usr/bin/env bash
# Fixture matrix for scripts/ci/affected.sh. No compilation, no network.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

A="bash scripts/ci/affected.sh"
fail=0

check_has() { # name, haystack, needle
  case " $2 " in
    *" $3 "*) echo "ok: $1" ;;
    *) echo "FAIL: $1 (missing '$3' in: $2)"; fail=1 ;;
  esac
}

check_lacks() { # name, haystack, needle
  case " $2 " in
    *" $3 "*) echo "FAIL: $1 (unexpected '$3' in: $2)"; fail=1 ;;
    *) echo "ok: $1" ;;
  esac
}

check_eq() { # name, got, want
  if [ "$2" = "$3" ]; then
    echo "ok: $1"
  else
    echo "FAIL: $1 (got '$2', want '$3')"
    fail=1
  fi
}

total=$($A --files "Cargo.lock" --json | python3 -c 'import json,sys; print(len(json.load(sys.stdin)))')

out=$($A --files "apps/server/src/lib.rs")
check_has "apps/server selects conveyor-server" "$out" "conveyor-server"

out=$($A --files "crates/domain/src/lib.rs")
check_has "crates/domain selects conveyor-domain" "$out" "conveyor-domain"
check_has "crates/domain selects conveyor-store" "$out" "conveyor-store"
check_has "crates/domain selects conveyor-server" "$out" "conveyor-server"

out=$($A --files "crates/platform/src/lib.rs")
check_has "crates/platform selects itself" "$out" "conveyor-platform"

out=$($A --files "")
check_eq "an empty diff selects nothing" "$out" ""

out=$($A --files "Cargo.lock")
n=$($A --files "Cargo.lock" --json | python3 -c 'import json,sys; print(len(json.load(sys.stdin)))')
check_eq "Cargo.lock selects every package" "$n" "$total"

out=$($A --files "scripts/ci/gate.sh")
n=$($A --files "scripts/ci/gate.sh" --json | python3 -c 'import json,sys; print(len(json.load(sys.stdin)))')
check_eq "scripts/ci selects every package" "$n" "$total"

out=$($A --files "README.md")
check_eq "an unrelated file selects nothing" "$out" ""

out=$($A --files "Cargo.lock" --apps)
check_has "--apps keeps apps packages" "$out" "conveyor-server"
check_lacks "--apps drops crates packages" "$out" "conveyor-domain"

# ── #2805 fail-closed selection ──────────────────────────────────────────────────────────────
# @verify=ci-flow.affected-shards.1
# @verify=ci-flow.affected-shards.2
python3 - "$total" <<'PY'
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

root = Path.cwd()
total = int(sys.argv[1])
failures = []


def ok(name):
    print(f"ok: {name}")


def bad(name, detail):
    failures.append(name)
    print(f"FAIL: {name}: {detail}")


def run(args, script=None):
    cmd = [sys.executable, str(script or "scripts/ci/affected.py"), *args]
    cp = subprocess.run(cmd, cwd=root, capture_output=True, text=True, check=False)
    if cp.returncode != 0:
        raise RuntimeError(f"{cmd} exited {cp.returncode}: {cp.stderr.strip()[:300]}")
    return json.loads(cp.stdout)


def expect_full(name, args):
    plan = run(["--fail-closed", *args])
    if plan.get("mode") == "full" and len(plan.get("packages") or []) == total:
        ok(f"ci-flow.affected-shards.1 {name}")
    else:
        bad(name, f"expected full/{total} packages, got mode={plan.get('mode')!r} "
                   f"count={len(plan.get('packages') or [])} reasons={plan.get('reasons')}")


# .1 empty, unreadable, global/CI and unowned paths select every package.
expect_full("fail-closed empty diff selects every package", ["--files", ""])
expect_full("fail-closed unreadable diff selects every package",
            ["--base", "refs/heads/does-not-exist-2805", "--head", "HEAD"])
for path in (
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    "Dockerfile",
    ".dockerignore",
    ".cargo/config.toml",
    "docker/Dockerfile.service",
    ".github/workflows/ci-public.yml",
    "scripts/ci/classify_paths.py",
    "crates/platform/src/lib.rs",
):
    expect_full(f"fail-closed global/CI path {path} selects every package",
                ["--files", path])
for path in ("seed/programme.json", "README.md", "contract/example.json"):
    expect_full(f"fail-closed unowned path {path} selects every package",
                ["--files", path])

# .2 a crate change selects its reverse-dependency closure only.
domain = run(["--fail-closed", "--files", "crates/domain/src/lib.rs"])
packages = set(domain.get("packages") or [])
expect = {"conveyor-domain", "conveyor-store", "conveyor-server"}
if domain.get("mode") == "affected" and expect <= packages:
    ok("ci-flow.affected-shards.2 crates/domain selects domain, store and server")
else:
    bad("crates/domain selects domain, store and server",
        f"mode={domain.get('mode')!r} missing={sorted(expect - packages)}")
unrelated = {"conveyor-actions-derive", "conveyor-billing-shim"}
if domain.get("mode") == "affected" and not (unrelated & packages):
    ok("ci-flow.affected-shards.2 crates/domain does not select unrelated packages")
else:
    bad("crates/domain does not select unrelated packages",
        f"mode={domain.get('mode')!r} unexpected={sorted(unrelated & packages)}")
if domain.get("mode") == "affected" and "conveyor-render" in packages:
    ok("ci-flow.affected-shards.2 conveyor-render is selected because crates/render path-depends on conveyor-domain")
else:
    bad("conveyor-render is selected because crates/render path-depends on conveyor-domain",
        f"mode={domain.get('mode')!r} packages={sorted(packages)}")
server = run(["--fail-closed", "--files", "apps/server/src/lib.rs"])
server_packages = set(server.get("packages") or [])
if server.get("mode") == "affected" and "conveyor-server" in server_packages \
        and "conveyor-domain" not in server_packages:
    ok("ci-flow.affected-shards.2 apps/server does not select conveyor-domain")
else:
    bad("apps/server does not select conveyor-domain",
        f"mode={server.get('mode')!r} packages={sorted(server_packages)}")

# Default local behavior stays byte-compatible: an empty diff still prints nothing.
legacy = subprocess.run(["bash", "scripts/ci/affected.sh", "--files", ""],
                        cwd=root, capture_output=True, text=True, check=False)
if legacy.returncode == 0 and legacy.stdout.strip() == "":
    ok("default mode keeps the empty-diff contract")
else:
    bad("default mode keeps the empty-diff contract",
        f"rc={legacy.returncode} stdout={legacy.stdout!r}")

# The workspace/metadata failure is fail-closed at the caller: the script exits 2 and names the
# unreadable workspace, so classify keeps its full four-shard defaults instead of trusting a
# partial selection.
with tempfile.TemporaryDirectory() as fake_tmp:
    fake_bin = Path(fake_tmp) / "bin"
    fake_bin.mkdir()
    fake_cargo = fake_bin / "cargo"
    fake_cargo.write_text("#!/bin/sh\nexit 1\n", encoding="utf-8")
    fake_cargo.chmod(0o755)
    env = dict(os.environ)
    env["PATH"] = f"{fake_bin}:{env.get('PATH', '')}"
    failed = subprocess.run(
        [sys.executable, "scripts/ci/affected.py", "--fail-closed",
         "--files", "crates/domain/src/lib.rs"],
        cwd=root, env=env, capture_output=True, text=True, check=False,
    )
    if failed.returncode == 2 and "cannot read the workspace" in failed.stderr:
        ok("ci-flow.affected-shards.1 workspace/metadata failure exits 2 fail-closed")
    else:
        bad("workspace/metadata failure exits 2 fail-closed",
            f"rc={failed.returncode} stderr={failed.stderr.strip()[:200]}")

# Mutation controls: removing the platform global or the empty-diff guard must break a case.
source = (root / "scripts/ci/affected.py").read_text(encoding="utf-8")
with tempfile.TemporaryDirectory() as tmp:
    tmp = Path(tmp)
    mutant_global = tmp / "affected_global.py"
    mutated = source.replace('    "crates/platform/",\n', "")
    if mutated == source:
        bad("mutation control: platform global prefix is present", "prefix line not found")
    else:
        mutant_global.write_text(mutated, encoding="utf-8")
        result = run(["--fail-closed", "--files", "crates/platform/src/lib.rs"], mutant_global)
        if result.get("mode") != "full" or len(result.get("packages") or []) != total:
            ok("mutation control: removing the platform global is refused by the global case")
        else:
            bad("mutation control: removing the platform global is refused by the global case",
                "mutant still selected every package")
    mutant_empty = tmp / "affected_empty.py"
    mutated = source.replace("    if not files:\n", "    if False:\n", 1)
    if mutated == source:
        bad("mutation control: empty-diff guard is present", "guard not found")
    else:
        mutant_empty.write_text(mutated, encoding="utf-8")
        result = run(["--fail-closed", "--files", ""], mutant_empty)
        if result.get("mode") != "full" or len(result.get("packages") or []) != total:
            ok("mutation control: removing the empty-diff guard is refused")
        else:
            bad("mutation control: removing the empty-diff guard is refused",
                "mutant still selected every package")

if failures:
    sys.exit(1)
PY
rc=$?
if [ "$rc" -ne 0 ]; then fail=1; fi

exit "$fail"
