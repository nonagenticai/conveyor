#!/usr/bin/env bash
# Fixture for scripts/ci/gate-remote-prune.sh and the gate-runner cache hygiene fix.
# Offline: no network, no cargo, no Postgres/Redis. Runs under bash 3.2 too.
# @verify=gatefix.2
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
TOP="$PWD"

SB="$(mktemp -d "${TMPDIR:-/tmp}/gate-remote-cache-test.XXXXXX")"
trap 'rm -rf "$SB"' EXIT

fail=0
ok() { echo "ok: gatefix.2 $1"; }
bad() { echo "FAIL: gatefix.2 $1"; fail=1; }

PRUNE="$TOP/scripts/ci/gate-remote-prune.sh"
RUNNER="$TOP/scripts/ci/gate-remote-runner.sh"
FULL_RUNNER="$TOP/scripts/ci/gate-remote-full-runner.sh"

# ── 1. prune behaviour ────────────────────────────────────────────────────────────────────────
TARGET="$SB/target/claude"
BUILD="$TARGET/debug/build"
CRATE_A="$BUILD/crateA"
CRATE_B="$BUILD/crateB"
mkdir -p "$CRATE_A/h1" "$CRATE_A/h2" "$CRATE_A/h3" "$CRATE_A/h4" \
  "$CRATE_B/h1" "$CRATE_B/h2" "$CRATE_B/h3" \
  "$SB/outside/precious"

# content inside each hash dir (created before mtimes are pinned)
for d in h1 h2 h3 h4; do printf 'a%s\n' "$d" > "$CRATE_A/$d/out.rlib"; done
for d in h1 h2 h3; do printf 'b%s\n' "$d" > "$CRATE_B/$d/out.rlib"; done

# loose files and symlinks inside the tree must be ignored and left untouched
printf 'loose\n' > "$BUILD/loose.txt"
printf 'notes\n' > "$CRATE_A/notes.txt"
printf 'readme\n' > "$TARGET/README.txt"
printf 'precious\n' > "$SB/outside/precious/data.txt"
ln -s "$SB/outside/precious" "$CRATE_A/h0-symlink"
ln -s crateA "$BUILD/crateSym"

# distinct mtimes, oldest first per crate
touch -t 202501010101.01 "$CRATE_A/h1"
touch -t 202501010102.01 "$CRATE_A/h2"
touch -t 202501010103.01 "$CRATE_A/h3"
touch -t 202501010104.01 "$CRATE_A/h4"
touch -t 202501010201.01 "$CRATE_B/h1"
touch -t 202501010202.01 "$CRATE_B/h2"
touch -t 202501010203.01 "$CRATE_B/h3"

out="$(bash "$PRUNE" "$TARGET" 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "prune exits 0" || bad "prune exit $rc: $out"
expected="gate-remote-prune: removed 3 stale build-hash dir(s) under $TARGET"
[ "$out" = "$expected" ] && ok "prune reports 3 removed" || bad "prune output '$out' (expected '$expected')"

for d in h1 h2; do
  [ ! -e "$CRATE_A/$d" ] && ok "crateA stale $d removed" || bad "crateA stale $d still present"
done
for d in h3 h4; do
  [ -d "$CRATE_A/$d" ] && ok "crateA newest $d kept" || bad "crateA newest $d missing"
done
[ ! -e "$CRATE_B/h1" ] && ok "crateB stale h1 removed" || bad "crateB stale h1 still present"
for d in h2 h3; do
  [ -d "$CRATE_B/$d" ] && ok "crateB newest $d kept" || bad "crateB newest $d missing"
done

[ -f "$BUILD/loose.txt" ] && ok "build loose file untouched" || bad "build loose file removed"
[ -f "$CRATE_A/notes.txt" ] && ok "crate loose file untouched" || bad "crate loose file removed"
[ -f "$TARGET/README.txt" ] && ok "target loose file untouched" || bad "target loose file removed"
[ -L "$CRATE_A/h0-symlink" ] && ok "symlink inside crate untouched" || bad "symlink inside crate removed"
[ -L "$BUILD/crateSym" ] && ok "symlinked crate entry untouched" || bad "symlinked crate entry removed"
[ -f "$SB/outside/precious/data.txt" ] && ok "symlink target outside tree untouched" || bad "symlink target outside tree damaged"

# second run is a no-op
out2="$(bash "$PRUNE" "$TARGET" 2>&1)" && rc=0 || rc=$?
expected2="gate-remote-prune: removed 0 stale build-hash dir(s) under $TARGET"
[ "$rc" -eq 0 ] && [ "$out2" = "$expected2" ] && ok "second run removes 0" || bad "second run rc=$rc out='$out2'"

# absent target dir and absent debug/build exit 0 silently
out3="$(bash "$PRUNE" "$SB/does-not-exist" 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && [ -z "$out3" ] && ok "missing target dir exits 0 silently" || bad "missing target dir rc=$rc out='$out3'"

mkdir -p "$SB/empty-target"
out4="$(bash "$PRUNE" "$SB/empty-target" 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && [ -z "$out4" ] && ok "missing debug/build exits 0 silently" || bad "missing debug/build rc=$rc out='$out4'"

# symlinked debug/build must be refused: nothing outside the target may be deleted
OUTSIDE_LINK="$SB/outside-link/debug/build"
mkdir -p "$OUTSIDE_LINK/c/h1" "$OUTSIDE_LINK/c/h2" "$OUTSIDE_LINK/c/h3"
for d in h1 h2 h3; do printf 'o%s\n' "$d" > "$OUTSIDE_LINK/c/$d/out.rlib"; done
touch -t 202501010101.01 "$OUTSIDE_LINK/c/h1"
touch -t 202501010102.01 "$OUTSIDE_LINK/c/h2"
touch -t 202501010103.01 "$OUTSIDE_LINK/c/h3"
TARGET_LINKBUILD="$SB/link-build-target"
mkdir -p "$TARGET_LINKBUILD/debug"
ln -s "$OUTSIDE_LINK" "$TARGET_LINKBUILD/debug/build"
out5="$(bash "$PRUNE" "$TARGET_LINKBUILD" 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "symlinked debug/build exits 0" || bad "symlinked debug/build rc=$rc out='$out5'"
for d in h1 h2 h3; do
  [ -d "$OUTSIDE_LINK/c/$d" ] && ok "symlinked debug/build outside $d untouched" || bad "symlinked debug/build outside $d deleted"
done
case "$out5" in
  ""|*"removed 0 "*) ok "symlinked debug/build reports nothing removed" ;;
  *) bad "symlinked debug/build reports removal: '$out5'" ;;
esac

# symlinked debug must also be refused: nothing outside the target may be deleted
OUTSIDE_LINK2="$SB/outside-link2/debug/build"
mkdir -p "$OUTSIDE_LINK2/c/h1" "$OUTSIDE_LINK2/c/h2" "$OUTSIDE_LINK2/c/h3"
for d in h1 h2 h3; do printf 'p%s\n' "$d" > "$OUTSIDE_LINK2/c/$d/out.rlib"; done
touch -t 202501010101.01 "$OUTSIDE_LINK2/c/h1"
touch -t 202501010102.01 "$OUTSIDE_LINK2/c/h2"
touch -t 202501010103.01 "$OUTSIDE_LINK2/c/h3"
TARGET_LINKDEBUG="$SB/link-debug-target"
mkdir -p "$TARGET_LINKDEBUG"
ln -s "$SB/outside-link2/debug" "$TARGET_LINKDEBUG/debug"
out6="$(bash "$PRUNE" "$TARGET_LINKDEBUG" 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "symlinked debug exits 0" || bad "symlinked debug rc=$rc out='$out6'"
for d in h1 h2 h3; do
  [ -d "$OUTSIDE_LINK2/c/$d" ] && ok "symlinked debug outside $d untouched" || bad "symlinked debug outside $d deleted"
done
case "$out6" in
  ""|*"removed 0 "*) ok "symlinked debug reports nothing removed" ;;
  *) bad "symlinked debug reports removal: '$out6'" ;;
esac

# ── 2. runner static/behavioural checks ───────────────────────────────────────────────────────
if grep -Eq '^export CARGO_PROFILE_DEV_DEBUG="\$\{CARGO_PROFILE_DEV_DEBUG:-0\}"$' "$RUNNER"; then
  ok "runner exports CARGO_PROFILE_DEV_DEBUG defaulting to 0"
else
  bad "runner missing CARGO_PROFILE_DEV_DEBUG default 0 export"
fi
if grep -Eq '^export CARGO_PROFILE_TEST_DEBUG="\$\{CARGO_PROFILE_TEST_DEBUG:-0\}"$' "$RUNNER"; then
  ok "runner exports CARGO_PROFILE_TEST_DEBUG defaulting to 0"
else
  bad "runner missing CARGO_PROFILE_TEST_DEBUG default 0 export"
fi

prune_line="$(grep -nF 'scripts/ci/gate-remote-prune.sh' "$RUNNER" | grep -v '^[0-9]*:#' | head -1 | cut -d: -f1)"
gate_line="$(grep -nF 'bash scripts/ci/gate-affected.sh --no-fetch' "$RUNNER" | head -1 | cut -d: -f1)"
if [ -n "$prune_line" ] && [ -n "$gate_line" ] && [ "$prune_line" -lt "$gate_line" ]; then
  ok "runner invokes prune ($prune_line) before gate-affected.sh ($gate_line)"
else
  bad "runner prune/gate order wrong (prune='$prune_line' gate='$gate_line')"
fi

# ── 3. full-gate runner: same cache hygiene as the affected runner ────────────────────────────
if grep -Eq '^export CARGO_PROFILE_DEV_DEBUG="\$\{CARGO_PROFILE_DEV_DEBUG:-0\}"$' "$FULL_RUNNER"; then
  ok "full runner exports CARGO_PROFILE_DEV_DEBUG defaulting to 0"
else
  bad "full runner missing CARGO_PROFILE_DEV_DEBUG default 0 export"
fi
if grep -Eq '^export CARGO_PROFILE_TEST_DEBUG="\$\{CARGO_PROFILE_TEST_DEBUG:-0\}"$' "$FULL_RUNNER"; then
  ok "full runner exports CARGO_PROFILE_TEST_DEBUG defaulting to 0"
else
  bad "full runner missing CARGO_PROFILE_TEST_DEBUG default 0 export"
fi

full_prune_line="$(grep -nF 'scripts/ci/gate-remote-prune.sh' "$FULL_RUNNER" | grep -v '^[0-9]*:#' | head -1 | cut -d: -f1)"
full_gate_line="$(grep -nF 'bash scripts/ci/gate.sh --native-services --no-fetch' "$FULL_RUNNER" | head -1 | cut -d: -f1)"
if [ -n "$full_prune_line" ] && [ -n "$full_gate_line" ] && [ "$full_prune_line" -lt "$full_gate_line" ]; then
  ok "full runner invokes prune ($full_prune_line) before gate.sh ($full_gate_line)"
else
  bad "full runner prune/gate order wrong (prune='$full_prune_line' gate='$full_gate_line')"
fi

# ── 4. registration ───────────────────────────────────────────────────────────────────────────
if grep -Fq 'bash scripts/ci/tests/gate_remote_cache.sh' "$TOP/scripts/ci/design-pack.sh"; then
  ok "gate_remote_cache.sh is registered in design-pack.sh DATA"
else
  bad "gate_remote_cache.sh is not registered in scripts/ci/design-pack.sh"
fi

if [ "$fail" -eq 0 ]; then
  echo "gate_remote_cache: all checks passed"
else
  echo "gate_remote_cache: FAILED"
fi
exit "$fail"
