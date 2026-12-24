#!/usr/bin/env bash
# Fixture matrix for scripts/ci/affected.sh. No compilation, no network.
#
# @verify=GATEFIX.14.1 a scripts/ci harness change selects no Rust packages
# @verify=GATEFIX.14.2 a mixed crate and scripts/ci harness diff closes over the same packages as the crate diff alone
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

for arg in "$@"; do
  case "$arg" in
    GATEFIX.14.1|GATEFIX.14.2) ;;
    *) echo "affected.sh: unknown argument: $arg" >&2; exit 2 ;;
  esac
done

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
check_eq "scripts/ci tooling selects nothing" "$out" ""

out=$($A --files "scripts/ci/tests/foo.sh")
check_eq "a scripts/ci/tests harness selects nothing" "$out" ""

out=$($A --files "scripts/ci/tests/foo.sh docs/plan.md")
check_eq "a harness plus docs diff selects nothing" "$out" ""

# #3488/#3495: a new shell harness beside a small Rust diff must not select the whole workspace.
walk_only=$($A --files "crates/walk-game/src/shell/map.rs")
walk_plus=$($A --files "crates/walk-game/src/shell/map.rs scripts/ci/tests/bevy_game_map_guide.sh")
check_has "crates/walk-game selects walk-game" "$walk_only" "walk-game"
check_eq "a scripts/ci/tests harness does not widen a crate diff" "$walk_plus" "$walk_only"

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
    "crates/platform/src/lib.rs",
):
    expect_full(f"fail-closed global/CI path {path} selects every package",
                ["--files", path])
for path in ("seed/programme.json", "README.md", "contract/example.json"):
    expect_full(f"fail-closed unowned path {path} selects every package",
                ["--files", path])


def expect_none(name, files):
    plan = run(["--fail-closed", "--files", files])
    pkgs = plan.get("packages") or []
    if plan.get("mode") == "affected" and not pkgs:
        ok(f"ci-flow.affected-shards.1 {name}")
    else:
        bad(name, f"expected affected/0 packages, got mode={plan.get('mode')!r} "
                  f"count={len(pkgs)} reasons={plan.get('reasons')}")


# #3488/#3495: scripts/ci/ is package-less — its test harnesses and tooling select no package
# in fail-closed CI mode (never the full workspace, never "unowned").
for path in (
    "scripts/ci/classify_paths.py",
    "scripts/ci/gate.sh",
    "scripts/ci/tests/foo.sh",
    "scripts/ci/tests/bevy_game_map_guide.sh",
):
    expect_none(f"fail-closed scripts/ci path {path} selects no package", path)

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
mixed = run(["--fail-closed", "--files",
             "crates/domain/src/lib.rs scripts/ci/tests/bevy_game_map_guide.sh"])
mixed_packages = set(mixed.get("packages") or [])
if mixed.get("mode") == "affected" and mixed_packages == packages:
    ok("ci-flow.affected-shards.2 a scripts/ci/tests harness does not widen a crate diff")
else:
    bad("a scripts/ci/tests harness does not widen a crate diff",
        f"mode={mixed.get('mode')!r} packages={sorted(mixed_packages)}")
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
    mutant_ci = tmp / "affected_ci.py"
    mutated = source.replace('    "scripts/ci/",\n', "", 1)
    if mutated == source:
        bad("mutation control: scripts/ci ignore prefix is present", "prefix line not found")
    else:
        mutant_ci.write_text(mutated, encoding="utf-8")
        result = run(["--fail-closed", "--files", "scripts/ci/tests/foo.sh"], mutant_ci)
        if result.get("mode") == "full" and len(result.get("packages") or []) == total:
            ok("mutation control: removing the scripts/ci ignore restores the unowned full selection")
        else:
            bad("mutation control: removing the scripts/ci ignore restores the unowned full selection",
                f"mutant mode={result.get('mode')!r} count={len(result.get('packages') or [])}")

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

# ── #3332 GATEFIX.14.1/14.2: scripts/ci harnesses are package-less in both selection modes ───
g14_harness_default=$($A --files "scripts/ci/tests/foo.sh")
g14_harness_fc=$($A --fail-closed --files "scripts/ci/tests/foo.sh" --json \
  | python3 -c 'import json,sys; d=json.load(sys.stdin); print(d.get("mode"), len(d.get("packages") or []))')
if [ -z "$g14_harness_default" ] && [ "$g14_harness_fc" = "affected 0" ]; then
  echo "ok: GATEFIX.14.1 a scripts/ci harness change selects no Rust packages"
else
  echo "FAIL: GATEFIX.14.1 a scripts/ci harness change selected packages (default='$g14_harness_default' fail-closed='$g14_harness_fc')"
  fail=1
fi

g14_crate_default=$($A --files "crates/walk-game/src/shell/map.rs")
g14_mixed_default=$($A --files "crates/walk-game/src/shell/map.rs scripts/ci/tests/bevy_game_map_guide.sh")
g14_crate_fc=$($A --fail-closed --files "crates/walk-game/src/shell/map.rs" --json \
  | python3 -c 'import json,sys; d=json.load(sys.stdin); print(",".join(sorted(d.get("packages") or [])))')
g14_mixed_fc=$($A --fail-closed --files "crates/walk-game/src/shell/map.rs scripts/ci/tests/bevy_game_map_guide.sh" --json \
  | python3 -c 'import json,sys; d=json.load(sys.stdin); print(",".join(sorted(d.get("packages") or [])))')
if [ -n "$g14_crate_default" ] && [ "$g14_mixed_default" = "$g14_crate_default" ] \
   && [ -n "$g14_crate_fc" ] && [ "$g14_mixed_fc" = "$g14_crate_fc" ]; then
  echo "ok: GATEFIX.14.2 a mixed crate and scripts/ci harness diff closes over the same packages as the crate diff alone"
else
  echo "FAIL: GATEFIX.14.2 mixed diff closure differs from crate-only (default '$g14_mixed_default' vs '$g14_crate_default'; fail-closed '$g14_mixed_fc' vs '$g14_crate_fc')"
  fail=1
fi

exit "$fail"
