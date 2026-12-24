#!/usr/bin/env bash
# End-to-end fixture for gate-affected.sh's bounded slot wait (#2032).
#
# A fake cargo-guard reports the real guard's slot-timeout death -- `cargo-guard: no build slot
# freed within Ns` on stderr, exit 1 -- and the gate must report GATE BUSY and exit 75, not a
# failed check. The default bound is asserted (600s), and an explicit CARGO_GUARD_TIMEOUT is
# echoed in the message so the wait a session actually paid is named.
#
# The guard's exit code cannot carry this: `die()` exits 1, and a rustc failure can also exit 1.
# No network, no compilation, no container.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

SB="$(mktemp -d "${TMPDIR:-/tmp}/gate-busy.XXXXXX")"
trap 'rm -rf "$SB"' EXIT
REPO="$SB/repo"
BIN="$SB/bin"
mkdir -p "$REPO/scripts/ci/tests" "$REPO/scripts/proof" "$REPO/docs/design/scripts" \
  "$REPO/crates/demo/src" "$BIN"
cp scripts/ci/gate-affected.sh "$REPO/scripts/ci/gate-affected.sh"
cp scripts/ci/shard_s3_profile.py "$REPO/scripts/ci/shard_s3_profile.py"
cp scripts/ci/classify_paths.py "$REPO/scripts/ci/classify_paths.py"

printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/scripts/ci/design-pack.sh"
printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/scripts/ci/tests/release_fetch_retry.sh"
printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/scripts/ci/check-signoff.sh"
printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/scripts/ci/tests/signoff.sh"
printf 'import sys\nsys.exit(0)\n' > "$REPO/scripts/check-migration-ledger.py"
printf 'process.exit(0);\n' > "$REPO/docs/design/scripts/check-docs.cjs"
printf 'import sys\nsys.exit(0)\n' > "$REPO/scripts/proof/collect_units.py"
printf 'import sys\nsys.exit(0)\n' > "$REPO/scripts/ci/check-release-fetch.py"
printf '#!/usr/bin/env bash\ncat "%s/affected.txt" 2>/dev/null || true\n' "$SB" \
  > "$REPO/scripts/ci/affected.sh"
printf 'demo-pkg\n' > "$SB/affected.txt"
chmod +x "$REPO"/scripts/ci/*.sh "$REPO"/scripts/ci/tests/*.sh

# cargo never compiles; the metadata answer is a valid document.
cat > "$BIN/cargo" <<EOF
#!/usr/bin/env bash
case "\${1:-}" in
  metadata) echo '{"packages":[{"name":"demo-pkg","manifest_path":"$REPO/crates/demo/Cargo.toml"}]}' ;;
esac
exit 0
EOF

# The guard the gate will actually call: it grants a target, then every real command dies exactly
# the way the slot timeout does.
cat > "$BIN/cargo-guard" <<'EOF'
#!/usr/bin/env bash
if [ "${1:-}" = "--print-target" ]; then printf '%s\n' "$GATE_BUSY_TARGET"; exit 0; fi
if [ "${1:-}" = "clean" ]; then exit 0; fi
echo "cargo-guard: no build slot freed within ${CARGO_GUARD_TIMEOUT:-3600}s" >&2
exit 1
EOF
chmod +x "$BIN/cargo" "$BIN/cargo-guard"

git -C "$REPO" init -q -b main
git -C "$REPO" config user.email fixture@example.invalid
git -C "$REPO" config user.name fixture
printf 'pub fn count() -> usize { 8 }\n' > "$REPO/crates/demo/src/lib.rs"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m base
git -C "$REPO" update-ref refs/remotes/origin/main "$(git -C "$REPO" rev-parse main)"
git -C "$REPO" checkout -q -b issue
printf 'pub fn count() -> usize { 9 }\n' > "$REPO/crates/demo/src/lib.rs"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m head

run_gate() { # extra env assignments as "$@"
  ( cd "$REPO" && env -u BASE -u HEAD -u MERGE_GATE_NEXTEST -u NEXTEST_BIN \
      -u GATE_LOCAL_NEXTEST -u GATE_AFFECTED_REMOTE -u GATE_FULL_REMOTE -u GATE_REMOTE_INNER \
      PATH="$BIN:$PATH" CARGO_GUARD="$BIN/cargo-guard" \
      GATE_BUSY_TARGET="$SB/target" TEST_DATABASE_URL="postgres://fixture/db" \
      REDIS_URL="redis://fixture/redis" \
      "$@" bash scripts/ci/gate-affected.sh --no-fetch ) > "$SB/out.log" 2>&1
}

# 1. The default bound is 600s, and an exhausted queue is exit 75 with the holder text.
# @verify=gatebusy.1
set +e
run_gate
rc=$?
set -e
[ "$rc" -eq 75 ] && ok "an exhausted slot exits 75" || bad "an exhausted slot must exit 75 (got $rc)"
grep -q 'GATE BUSY: both build slots held; waited 600s' "$SB/out.log" \
  && ok "the BUSY line names the bound it waited (default 600s)" \
  || bad "the BUSY line must name the default 600s bound"
grep -q 'gate-affected: REFUSED' "$SB/out.log" \
  && bad "a busy gate must not report a failed check" \
  || ok "a busy gate does not report a failed check"
grep -q 'cargo-guard: no build slot freed within' "$SB/out.log" \
  && ok "the guard's own timeout line is carried into the output" \
  || bad "the guard's timeout line must be visible"

# 2. An explicit bound is the one named.
# @verify=gatebusy.3
set +e
run_gate CARGO_GUARD_TIMEOUT=30
rc=$?
set -e
[ "$rc" -eq 75 ] && ok "an explicit bound also exits 75" || bad "an explicit bound must exit 75 (got $rc)"
grep -q 'GATE BUSY: both build slots held; waited 30s' "$SB/out.log" \
  && ok "the BUSY line names the bound the caller set" \
  || bad "the BUSY line must name the caller's bound"

# 3. A stacked lane's base is the lane it targets, not origin/main (#2032). main moves past the
#    lane's base; the gate must accept the stacked base and reach the build, not refuse check 1a.
# @verify=gatebusy.4
git -C "$REPO" checkout -q -b base-lane main
printf 'pub fn count() -> usize { 10 }\n' > "$REPO/crates/demo/src/lib.rs"
git -C "$REPO" add -A && git -C "$REPO" commit -q -m base-lane
git -C "$REPO" checkout -q -b stacked base-lane
printf 'pub fn count() -> usize { 11 }\n' > "$REPO/crates/demo/src/lib.rs"
git -C "$REPO" add -A && git -C "$REPO" commit -q -m stacked
git -C "$REPO" checkout -q main
printf 'pub fn other() -> usize { 1 }\n' > "$REPO/crates/demo/src/other.rs"
git -C "$REPO" add -A && git -C "$REPO" commit -q -m main-moves
git -C "$REPO" update-ref refs/remotes/origin/main "$(git -C "$REPO" rev-parse main)"
git -C "$REPO" checkout -q stacked
set +e
run_gate BASE=base-lane
rc=$?
set -e
[ "$rc" -eq 75 ] && ok "a stacked lane passes check 1a and reaches the build" \
  || bad "a stacked lane must pass check 1a (got $rc; see $SB/out.log)"
grep -q 'check 1a: base is current (stacked on base-lane' "$SB/out.log" \
  && ok "check 1a names the stacked base it validated" \
  || bad "check 1a must name the stacked base"
grep -q 'REFUSED check 1a' "$SB/out.log" \
  && bad "a stacked lane must not be refused for lagging origin/main" \
  || ok "a stacked lane is not refused for origin/main's tip"

# 4. The full gate exports the same default (source-level: it is the same one line).
grep -q 'export CARGO_GUARD_TIMEOUT="${CARGO_GUARD_TIMEOUT:-600}"' scripts/ci/gate.sh \
  && ok "gate.sh exports the same 600s default" \
  || bad "gate.sh must export the same 600s default"

exit "$fail"
