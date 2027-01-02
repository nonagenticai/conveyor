#!/usr/bin/env bash
# Fixture for the gate host pool (#2755): scripts/ci/gate-remote.sh and scripts/ci/gate-remote-full.sh
# accept a comma-separated host list, run the runner on the first host with a free lock (WAIT=0),
# fall through a busy/unreachable/dropped host, propagate a gate verdict without retrying it on
# another host, exit 75 when every host is busy at the budget, and exit 69 when no host is reachable.
#
# Offline: a fake ssh keyed by host and a local bare "remote" repo stand in; no network, no cargo,
# no Postgres, no Redis. Runs under bash 3.2 too.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
TOP="$PWD"

unset BASE HEAD GATE_REMOTE_INNER GATE_AFFECTED_REMOTE GATE_FULL_REMOTE
unset GATE_REMOTE_HOST GATE_REMOTE_URL GATE_REMOTE_SSH GATE_REMOTE_QUEUE
unset GATE_REMOTE_POLL_INTERVAL GATE_REMOTE_TASK

SB="$(mktemp -d "${TMPDIR:-/tmp}/gate-remote-pool-test.XXXXXX")"
trap 'rm -rf "$SB"' EXIT
REPO="$SB/repo"
BIN="$SB/bin"
REMOTE="$SB/remote.git"
FAKE="$SB/fake"
mkdir -p "$REPO/scripts/ci" "$BIN" "$FAKE"
cp scripts/ci/gate-remote.sh scripts/ci/gate-remote-runner.sh \
  scripts/ci/gate-remote-full.sh scripts/ci/gate-remote-full-runner.sh "$REPO/scripts/ci/"
chmod +x "$REPO"/scripts/ci/*.sh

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

cat > "$BIN/ssh" <<'EOF'
#!/usr/bin/env bash
host=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    -o|-i|-p|-l|-F) shift 2 ;;
    -*) shift ;;
    *) host="$1"; shift; break ;;
  esac
done
cmd="$*"
if [ -f "$FAKE_DIR/unreachable_$host" ]; then exit 255; fi
if [ "$cmd" = "true" ]; then exit 0; fi
echo "$host" >> "$FAKE_DIR/invoked"
printf '%s\n' "$cmd" > "$FAKE_DIR/args_$host"
cat >/dev/null
rc="$(cat "$FAKE_DIR/rc_$host" 2>/dev/null || echo 0)"
if [ "$rc" = "75" ]; then
  echo "GATE BUSY: repo gate lock held; waited 0s" >&2
fi
echo "fake-runner host=$host rc=$rc"
exit "$rc"
EOF
chmod +x "$BIN/ssh"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
STAMP="$REPO/.git/conveyor-gate-ok"

export FAKE_DIR="$FAKE"
export GATE_REMOTE_SSH="$BIN/ssh"
export GATE_REMOTE_URL="$REMOTE"
export GATE_REMOTE_QUEUE=0
export GATE_REMOTE_POLL_INTERVAL=0

reset_fake() {
  rm -f "$FAKE"/rc_* "$FAKE"/unreachable_* "$FAKE"/invoked "$FAKE"/args_* "$STAMP"
}

run_affected_wrapper() {
  ( cd "$REPO" && env -u BASE -u HEAD -u GATE_REMOTE_INNER -u GATE_REMOTE_HOST \
      -u GATE_FULL_REMOTE GATE_AFFECTED_REMOTE="$1" \
      bash scripts/ci/gate-remote.sh 2>&1 )
}

run_full_wrapper() {
  ( cd "$REPO" && env -u BASE -u HEAD -u GATE_REMOTE_INNER -u GATE_REMOTE_HOST \
      -u GATE_AFFECTED_REMOTE GATE_FULL_REMOTE="$1" \
      bash scripts/ci/gate-remote-full.sh --host "$1" --task gate 2>&1 )
}

# 1. @verify=GATE-POOL.1 — a busy first host falls through to a free second host.
reset_fake
printf '75\n' > "$FAKE/rc_alpha"
printf '0\n' > "$FAKE/rc_beta"
out="$(run_affected_wrapper "alpha,beta")" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "GATE-POOL.1 busy first host falls through and exits 0" || bad "GATE-POOL.1 exit $rc: $out"
case "$out" in *"fake-runner host=beta rc=0"*) ok "GATE-POOL.1 the free host ran the runner" ;; *) bad "GATE-POOL.1 free host output: $out" ;; esac
case "$out" in *"fake-runner host=alpha"*) ok "GATE-POOL.1 the busy first host was tried first" ;; *) bad "GATE-POOL.1 busy host not tried: $out" ;; esac
case "$(cat "$FAKE/args_beta" 2>/dev/null || true)" in
  *"'0'") ok "GATE-POOL.1 the pool attempt passed WAIT=0 to the runner" ;;
  *) bad "GATE-POOL.1 pool did not pass WAIT=0: $(cat "$FAKE/args_beta" 2>/dev/null)" ;;
esac
if [ -f "$STAMP" ]; then
  read -r s_sha _s_epoch < "$STAMP"
  [ "$s_sha" = "$HEAD_SHA" ] && ok "GATE-POOL.1 the stamp names the gated HEAD" || bad "GATE-POOL.1 stamp sha $s_sha"
else
  bad "GATE-POOL.1 no gate stamp written on success"
fi

# 2. @verify=GATE-POOL.2 — a verdict failure is propagated and not retried on another host.
reset_fake
printf '1\n' > "$FAKE/rc_alpha"
printf '0\n' > "$FAKE/rc_beta"
out="$(run_affected_wrapper "alpha,beta")" && rc=0 || rc=$?
[ "$rc" -eq 1 ] && ok "GATE-POOL.2 verdict exit 1 propagated" || bad "GATE-POOL.2 expected exit 1, got $rc: $out"
if [ -f "$FAKE/invoked" ] && grep -qx 'beta' "$FAKE/invoked"; then
  bad "GATE-POOL.2 verdict failure was retried on the second host"
else
  ok "GATE-POOL.2 verdict failure was not retried on the second host"
fi
[ ! -f "$STAMP" ] && ok "GATE-POOL.2 no stamp on a failing verdict" || bad "GATE-POOL.2 stamp written on failure"

# 3. @verify=GATE-POOL.3 — unreachable host skipped; all unreachable fails closed (69).
reset_fake
touch "$FAKE/unreachable_alpha"
printf '0\n' > "$FAKE/rc_beta"
out="$(run_affected_wrapper "alpha,beta")" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "GATE-POOL.3 unreachable host skipped, free host exits 0" || bad "GATE-POOL.3 exit $rc: $out"
if [ -f "$FAKE/invoked" ] && grep -qx 'alpha' "$FAKE/invoked"; then
  bad "GATE-POOL.3 unreachable host was invoked"
else
  ok "GATE-POOL.3 unreachable host was not invoked"
fi
reset_fake
touch "$FAKE/unreachable_alpha" "$FAKE/unreachable_beta"
out="$(run_affected_wrapper "alpha,beta")" && rc=0 || rc=$?
[ "$rc" -eq 69 ] && ok "GATE-POOL.3 all unreachable exits 69" || bad "GATE-POOL.3 all unreachable exit $rc: $out"
case "$out" in
  *"cannot reach any gate host"*alpha*beta*) ok "GATE-POOL.3 all-unreachable message names the hosts" ;;
  *) bad "GATE-POOL.3 all-unreachable message: $out" ;;
esac

# 4. @verify=GATE-POOL.4 — every host busy at the budget exits 75 GATE BUSY naming the pool.
reset_fake
printf '75\n' > "$FAKE/rc_alpha"
printf '75\n' > "$FAKE/rc_beta"
out="$(run_affected_wrapper "alpha,beta")" && rc=0 || rc=$?
[ "$rc" -eq 75 ] && ok "GATE-POOL.4 all hosts busy exits 75" || bad "GATE-POOL.4 expected exit 75, got $rc: $out"
case "$out" in
  *"GATE BUSY"*alpha*beta*) ok "GATE-POOL.4 busy message names the host pool" ;;
  *) bad "GATE-POOL.4 busy message: $out" ;;
esac
if [ -f "$FAKE/invoked" ] && grep -qx 'alpha' "$FAKE/invoked" && grep -qx 'beta' "$FAKE/invoked"; then
  ok "GATE-POOL.4 both hosts were tried once before exiting 75"
else
  bad "GATE-POOL.4 not both hosts were tried: $(cat "$FAKE/invoked" 2>/dev/null)"
fi

# 5. @verify=GATE-POOL.5 — the full gate wrapper falls through from a busy host to a free host.
reset_fake
printf '75\n' > "$FAKE/rc_alpha"
printf '0\n' > "$FAKE/rc_beta"
out="$(run_full_wrapper "alpha,beta")" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "GATE-POOL.5 full wrapper busy first host falls through and exits 0" || bad "GATE-POOL.5 exit $rc: $out"
case "$out" in *"fake-runner host=beta rc=0"*) ok "GATE-POOL.5 full wrapper ran the runner on the free host" ;; *) bad "GATE-POOL.5 free host output: $out" ;; esac
case "$(cat "$FAKE/args_beta" 2>/dev/null || true)" in
  *"'0' 'gate'") ok "GATE-POOL.5 full pool attempt passed WAIT=0 and task gate" ;;
  *) bad "GATE-POOL.5 full pool args: $(cat "$FAKE/args_beta" 2>/dev/null)" ;;
esac

# 6. @verify=GATE-POOL.6 — full wrapper propagates a verdict; 75 at exhaustion; 69 when unreachable.
reset_fake
printf '1\n' > "$FAKE/rc_alpha"
printf '0\n' > "$FAKE/rc_beta"
out="$(run_full_wrapper "alpha,beta")" && rc=0 || rc=$?
[ "$rc" -eq 1 ] && ok "GATE-POOL.6 full wrapper propagates verdict exit 1" || bad "GATE-POOL.6 expected exit 1, got $rc: $out"
if [ -f "$FAKE/invoked" ] && grep -qx 'beta' "$FAKE/invoked"; then
  bad "GATE-POOL.6 full wrapper retried the verdict on the second host"
else
  ok "GATE-POOL.6 full wrapper did not retry the verdict on the second host"
fi
reset_fake
printf '75\n' > "$FAKE/rc_alpha"
printf '75\n' > "$FAKE/rc_beta"
out="$(run_full_wrapper "alpha,beta")" && rc=0 || rc=$?
[ "$rc" -eq 75 ] && ok "GATE-POOL.6 full wrapper all busy exits 75" || bad "GATE-POOL.6 expected exit 75, got $rc: $out"
reset_fake
touch "$FAKE/unreachable_alpha" "$FAKE/unreachable_beta"
out="$(run_full_wrapper "alpha,beta")" && rc=0 || rc=$?
[ "$rc" -eq 69 ] && ok "GATE-POOL.6 full wrapper all unreachable exits 69" || bad "GATE-POOL.6 expected exit 69, got $rc: $out"

# 7. @verify=GATE-POOL.7 — the pool fixture is registered and the contract names both hosts.
if grep -Fq 'bash scripts/ci/tests/gate_remote_pool.sh' "$TOP/scripts/ci/design-pack.sh"; then
  ok "GATE-POOL.7 gate_remote_pool.sh is registered in design-pack.sh DATA"
else
  bad "GATE-POOL.7 gate_remote_pool.sh is not registered in scripts/ci/design-pack.sh"
fi
if grep -Fq 'GATE_AFFECTED_REMOTE=m1,m4' "$TOP/docs/plans/03-DELIVERY.md" \
   && grep -Fq 'GATE_FULL_REMOTE=m1,m4' "$TOP/docs/plans/03-DELIVERY.md"; then
  ok "GATE-POOL.7 03-DELIVERY.md names both host-list commands"
else
  bad "GATE-POOL.7 03-DELIVERY.md does not name GATE_AFFECTED_REMOTE=m1,m4 and GATE_FULL_REMOTE=m1,m4"
fi

[ "$fail" -eq 0 ] && echo "gate_remote_pool: all checks passed" || echo "gate_remote_pool: FAILED"
exit "$fail"
