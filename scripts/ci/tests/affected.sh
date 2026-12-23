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

# ── #3464 check 1b: diff-scoped, base-pinned design-pack data ────────────────────────────────
# Driven through gate-affected.sh's --design-check seam in a throwaway repository: the real
# scripts/ci/classify_paths.py decides, and a stub design-pack.sh records its invocation plus
# the PACK_DATA_PIN/PACK_BASE_SHA environment the gate exported.
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
GATE_ABS="$(pwd)/scripts/ci/gate-affected.sh"
CLS_ABS="$(pwd)/scripts/ci/classify_paths.py"
Dtmp="$(mktemp -d "${TMPDIR:-/tmp}/affected-gate-1b.XXXXXX")"
trap 'rm -rf "$Dtmp"' EXIT
mkdir -p "$Dtmp/repo/scripts/ci"
cp "$CLS_ABS" "$Dtmp/repo/scripts/ci/classify_paths.py"
cat > "$Dtmp/repo/scripts/ci/design-pack.sh" <<EOF
#!/usr/bin/env bash
printf '%s PACK_DATA_PIN=%s PACK_BASE_SHA=%s\n' "\$*" "\${PACK_DATA_PIN:-}" "\${PACK_BASE_SHA:-}" >> "$Dtmp/design-calls"
exit 0
EOF
git -C "$Dtmp/repo" init -q -b main
git -C "$Dtmp/repo" config user.email fixture@example.invalid
git -C "$Dtmp/repo" config user.name fixture
printf '# base\n' > "$Dtmp/repo/README.md"
git -C "$Dtmp/repo" add -A
git -C "$Dtmp/repo" commit -q -m base
base_sha="$(git -C "$Dtmp/repo" rev-parse HEAD)"
git -C "$Dtmp/repo" update-ref refs/remotes/origin/main "$base_sha"

run_design_check() {
  ( cd "$Dtmp/repo" && env -u BASE -u HEAD -u GATE_AFFECTED_REMOTE \
      bash "$GATE_ABS" --no-fetch --design-check ) > "$Dtmp/out.log" 2>&1
}

# @verify=GATEAFF.1 — a non-design diff skips check 1b by name and runs no design-pack command.
git -C "$Dtmp/repo" checkout -q -b non-design
printf '# note\n' > "$Dtmp/repo/NOTES.md"
git -C "$Dtmp/repo" add -A
git -C "$Dtmp/repo" commit -q -m non-design
rm -f "$Dtmp/design-calls"
if run_design_check; then
  ok "GATEAFF.1 a diff with no design input passes check 1b"
else
  bad "GATEAFF.1 a diff with no design input must pass check 1b"; cat "$Dtmp/out.log"
fi
if grep -Fxq 'check 1b: skipped — the diff has no design input' "$Dtmp/out.log"; then
  ok "GATEAFF.1 check 1b prints the named skip line"
else
  bad "GATEAFF.1 check 1b must print the named skip line"
fi
if [ ! -s "$Dtmp/design-calls" ]; then
  ok "GATEAFF.1 no design-pack data command runs"
else
  bad "GATEAFF.1 a design-pack data command ran: $(cat "$Dtmp/design-calls")"
fi

# @verify=GATEAFF.2 — a design-touching diff invokes design-pack.sh --data pinned to the base.
git -C "$Dtmp/repo" checkout -q -b design-change
mkdir -p "$Dtmp/repo/docs/design/data"
printf '{}\n' > "$Dtmp/repo/docs/design/data/fixture.json"
git -C "$Dtmp/repo" add -A
git -C "$Dtmp/repo" commit -q -m design-change
rm -f "$Dtmp/design-calls"
if run_design_check; then
  ok "GATEAFF.2 a design-touching diff passes check 1b"
else
  bad "GATEAFF.2 a design-touching diff must pass check 1b"; cat "$Dtmp/out.log"
fi
if grep -q -- "--data PACK_DATA_PIN=1 PACK_BASE_SHA=$base_sha" "$Dtmp/design-calls" 2>/dev/null; then
  ok "GATEAFF.2 design-pack.sh --data runs with PACK_DATA_PIN=1 and PACK_BASE_SHA at the branch base"
else
  bad "GATEAFF.2 expected --data PACK_DATA_PIN=1 PACK_BASE_SHA=$base_sha (got: $(cat "$Dtmp/design-calls" 2>/dev/null))"
fi
rm -rf "$Dtmp"
trap - EXIT

exit "$fail"
