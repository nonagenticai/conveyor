#!/usr/bin/env bash
# Fixture for scripts/ci/gate-remote.sh and the gate-affected.sh remote route.
# No network, no cargo, no Postgres: a fake ssh and a local bare "remote" repo stand in, and
# the local gate path runs against stubbed check scripts so the inner-sentinel case completes.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
TOP="$PWD"

SB="$(mktemp -d "${TMPDIR:-/tmp}/gate-remote-test.XXXXXX")"
trap 'rm -rf "$SB"' EXIT
REPO="$SB/repo"
BIN="$SB/bin"
REMOTE="$SB/remote.git"
mkdir -p "$REPO/scripts/ci/tests" "$REPO/docs/design/scripts" "$REPO/scripts/proof" "$BIN"
cp scripts/ci/gate-affected.sh scripts/ci/gate-remote.sh scripts/ci/gate-remote-runner.sh \
  scripts/ci/gate-stamp.sh "$REPO/scripts/ci/"
chmod +x "$REPO"/scripts/ci/*.sh

# ── stubs for the local (inner-sentinel) gate path ──────────────────────────────────────────
printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/scripts/ci/design-pack.sh"
printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/scripts/ci/check-signoff.sh"
printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/scripts/ci/tests/signoff.sh"
printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/scripts/ci/tests/release_fetch_retry.sh"
printf '#!/usr/bin/env bash\n# no affected packages\n' > "$REPO/scripts/ci/affected.sh"
printf 'import sys\nsys.exit(0)\n' > "$REPO/scripts/check-migration-ledger.py"
printf 'import sys\nsys.exit(0)\n' > "$REPO/scripts/proof/collect_units.py"
printf 'import sys\nsys.exit(0)\n' > "$REPO/scripts/ci/check-release-fetch.py"
printf 'process.exit(0);\n' > "$REPO/docs/design/scripts/check-docs.cjs"
chmod +x "$REPO"/scripts/ci/*.sh "$REPO"/scripts/ci/tests/*.sh
cat > "$BIN/cargo" <<'EOF'
#!/usr/bin/env bash
exit 0
EOF
chmod +x "$BIN/cargo"

git init -q -b main "$REPO"
git -C "$REPO" config user.email fixture@example.invalid
git -C "$REPO" config user.name fixture
printf 'one\n' > "$REPO/tracked.txt"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m base
BASE_SHA="$(git -C "$REPO" rev-parse HEAD)"
printf 'two\n' >> "$REPO/tracked.txt"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m head
HEAD_SHA="$(git -C "$REPO" rev-parse HEAD)"
git -C "$REPO" update-ref refs/remotes/origin/main "$BASE_SHA"
git init -q --bare "$REMOTE"

RC_FILE="$SB/ssh-rc"
UNREACH="$SB/unreachable"
printf '0\n' > "$RC_FILE"
cat > "$BIN/ssh" <<'EOF'
#!/usr/bin/env bash
if [ -f "$FAKE_SSH_UNREACHABLE" ]; then exit 255; fi
cmd="${!#}"
if [ "$cmd" = "true" ]; then exit 0; fi
cat >/dev/null
echo "fake-remote-gate ran"
exit "$(cat "$FAKE_SSH_RC" 2>/dev/null || echo 0)"
EOF
chmod +x "$BIN/ssh"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
STAMP="$REPO/.git/conveyor-gate-ok"

export FAKE_SSH_RC="$RC_FILE" FAKE_SSH_UNREACHABLE="$UNREACH"
export GATE_REMOTE_SSH="$BIN/ssh" GATE_REMOTE_URL="$REMOTE" GATE_REMOTE_QUEUE=1

run_wrapper() {
  ( cd "$REPO" && env -u BASE -u HEAD -u GATE_REMOTE_INNER -u GATE_AFFECTED_REMOTE \
      GATE_REMOTE_HOST=stubhost bash scripts/ci/gate-remote.sh "$@" )
}

# 1. @verify=gate-remote.1 @verify=gate-remote.2 @verify=gate-remote.3 @verify=gate-remote.6 — routing, exit codes, stamp.
out="$(cd "$REPO" && env -u BASE -u HEAD -u GATE_REMOTE_INNER GATE_REMOTE_HOST=stubhost GATE_AFFECTED_REMOTE=stubhost bash scripts/ci/gate-affected.sh 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "gate-remote.1 routed gate exits 0" || bad "gate-remote.1 routed gate exit $rc: $out"
case "$out" in *"fake-remote-gate ran"*) ok "gate-remote.1 wrapper streamed remote output" ;; *) bad "gate-remote.1 missing remote output: $out" ;; esac
case "$out" in *"fake-remote-gate ran"*) ok "gate-remote.6 environment routing ran the remote runner" ;; *) bad "gate-remote.6 environment routing did not run the remote runner" ;; esac
[ "$(git --git-dir="$REMOTE" rev-parse refs/gate/head)" = "$HEAD_SHA" ] && ok "gate-remote.1 pushed exact HEAD" || bad "gate-remote.1 refs/gate/head mismatch"
[ "$(git --git-dir="$REMOTE" rev-parse refs/gate/base)" = "$BASE_SHA" ] && ok "gate-remote.1 pushed pinned BASE" || bad "gate-remote.1 refs/gate/base mismatch"
[ "$(git --git-dir="$REMOTE" rev-parse refs/gate/main)" = "$BASE_SHA" ] && ok "gate-remote.1 pushed origin/main sha" || bad "gate-remote.1 refs/gate/main mismatch"
[ -f "$STAMP" ] && ok "gate-remote.3 stamp written on success" || bad "gate-remote.3 stamp missing after success"
if [ -f "$STAMP" ]; then
  read -r s_sha s_epoch < "$STAMP"
  [ "$s_sha" = "$HEAD_SHA" ] && ok "gate-remote.3 stamp names the gated HEAD" || bad "gate-remote.3 stamp sha $s_sha"
fi

# 2. a failing remote gate propagates its exact exit code and writes no stamp.
rm -f "$STAMP"; printf '1\n' > "$RC_FILE"
out="$(run_wrapper 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 1 ] && ok "gate-remote.2 exit 1 propagated" || bad "gate-remote.2 expected exit 1, got $rc"
[ ! -f "$STAMP" ] && ok "gate-remote.2 no stamp on failure" || bad "gate-remote.2 stamp written on failure"
printf '75\n' > "$RC_FILE"
out="$(run_wrapper 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 75 ] && ok "gate-remote.2 GATE BUSY exit 75 propagated" || bad "gate-remote.2 expected exit 75, got $rc"
printf '0\n' > "$RC_FILE"

# 3. dirty tracked tree is refused before any ssh run.
printf 'dirty\n' >> "$REPO/tracked.txt"
out="$(run_wrapper 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 2 ] && ok "gate-remote.4 dirty tracked tree refused (2)" || bad "gate-remote.4 dirty tree exit $rc"
case "$out" in *"tracked changes present"*) ok "gate-remote.4 dirty refusal names the cause" ;; *) bad "gate-remote.4 dirty refusal message: $out" ;; esac
git -C "$REPO" checkout -q -- tracked.txt

# 4. @verify=gate-remote.5 @verify=gate-remote.4 — unreachable host fail-closed; dirty tree refusal in section 3 above.
rm -f "$STAMP"; touch "$UNREACH"
out="$(run_wrapper 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 69 ] && ok "gate-remote.5 unreachable host exits 69" || bad "gate-remote.5 unreachable exit $rc"
case "$out" in *"cannot reach"*) ok "gate-remote.5 unreachable message names the host" ;; *) bad "gate-remote.5 unreachable message: $out" ;; esac
[ ! -f "$STAMP" ] && ok "gate-remote.5 no stamp when unreachable" || bad "gate-remote.5 stamp written when unreachable"
rm -f "$UNREACH"

# 5. @verify=gate-remote.7 @verify=gate-remote.8 — self-test locality, inner sentinel.
out="$(cd "$REPO" && env -u BASE -u HEAD -u GATE_REMOTE_INNER GATE_AFFECTED_REMOTE=stubhost GATE_REMOTE_SSH="$BIN/ssh" bash scripts/ci/gate-affected.sh --self-test 2>&1)" && rc=0 || rc=$?
case "$out" in *"gate-affected self-test:"*) ok "gate-remote.7 --self-test stays local" ;; *) bad "gate-remote.7 self-test did not run locally: $out" ;; esac
case "$out" in *"fake-remote-gate"*) bad "gate-remote.7 self-test was routed" ;; *) ok "gate-remote.7 self-test not routed" ;; esac

# 6. the inner sentinel makes gate-affected run locally (no second route) and succeed.
rm -f "$STAMP"
out="$(cd "$REPO" && env -u BASE -u HEAD PATH="$BIN:$PATH" CARGO_GUARD=/nonexistent GATE_REMOTE_INNER=1 \
  GATE_AFFECTED_REMOTE=stubhost GATE_REMOTE_SSH="$BIN/ssh" GATE_REMOTE_URL="$REMOTE" \
  bash scripts/ci/gate-affected.sh --no-fetch 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "gate-remote.8 inner sentinel runs the gate locally (0)" || bad "gate-remote.8 inner sentinel exit $rc: $out"
case "$out" in *"fake-remote-gate"*) bad "gate-remote.8 inner sentinel routed remotely" ;; *) ok "gate-remote.8 inner sentinel did not route" ;; esac
case "$out" in *"gate-affected: OK"*) ok "gate-remote.8 inner sentinel reached the gate verdict" ;; *) bad "gate-remote.8 inner sentinel output: $out" ;; esac

# 7. @verify=gate-remote.9 — registration in the shared data list; runner clears host stamp.
# (a stamp left in the host repo makes the next run's guard fixture treat that repo as gated).
if grep -Fq 'bash scripts/ci/tests/gate_remote.sh' "$TOP/scripts/ci/design-pack.sh"; then
  ok "gate-remote.9 gate_remote.sh is registered in design-pack.sh DATA"
else
  bad "gate-remote.9 gate_remote.sh is not registered in scripts/ci/design-pack.sh"
fi
if grep -Fq 'rm -f "$GATE_DIR/.git/conveyor-gate-ok"' "$TOP/scripts/ci/gate-remote-runner.sh"; then
  ok "gate-remote.9 runner clears the host-side gate stamp"
else
  bad "gate-remote.9 runner does not clear the host-side gate stamp"
fi

[ "$fail" -eq 0 ] && echo "gate_remote: all checks passed" || echo "gate_remote: FAILED"
exit "$fail"
