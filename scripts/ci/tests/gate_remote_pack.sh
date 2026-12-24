#!/usr/bin/env bash
# Fixture for the design-pack ref resolution in scripts/ci/gate-remote.sh (#3104 part P1).
# The wrapper must push the CURRENT origin tip of design-pack-live as
# refs/heads/design-pack-live, never a stale local branch; it falls back to a local-only branch
# when origin has none, and pushes no pack ref when neither exists.
#
# Offline: a fake ssh and a local bare "remote" repo stand in; no network, no cargo, no
# Postgres. The fixture repo has no origin remote configured, so the wrapper's best-effort
# `git fetch origin` fails harmlessly without touching the network. Runs under bash 3.2 too.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
TOP="$PWD"

unset BASE HEAD GATE_REMOTE_INNER GATE_AFFECTED_REMOTE GATE_REMOTE_HOST GATE_REMOTE_URL
unset GATE_REMOTE_SSH GATE_REMOTE_QUEUE GATE_REMOTE_POLL_INTERVAL

SB="$(mktemp -d "${TMPDIR:-/tmp}/gate-remote-pack-test.XXXXXX")"
trap 'rm -rf "$SB"' EXIT
REPO="$SB/repo"
BIN="$SB/bin"
REMOTE="$SB/remote.git"
mkdir -p "$REPO/scripts/ci" "$BIN"
cp scripts/ci/gate-remote.sh scripts/ci/gate-remote-runner.sh \
  scripts/ci/gate-remote-full.sh scripts/ci/gate-remote-full-runner.sh "$REPO/scripts/ci/"
chmod +x "$REPO"/scripts/ci/*.sh

git init -q -b main "$REPO"
git -C "$REPO" config user.email fixture@example.invalid
git -C "$REPO" config user.name fixture
printf 'base\n' > "$REPO/tracked.txt"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m base
BASE_SHA="$(git -C "$REPO" rev-parse HEAD)"

# OLD: stale local design-pack-live built from base.
git -C "$REPO" checkout -q -b design-pack-live
printf 'old pack\n' > "$REPO/pack.txt"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m pack-old
OLD_SHA="$(git -C "$REPO" rev-parse HEAD)"

# head on main.
git -C "$REPO" checkout -q main
printf 'head\n' >> "$REPO/tracked.txt"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m head
HEAD_SHA="$(git -C "$REPO" rev-parse HEAD)"
git -C "$REPO" update-ref refs/remotes/origin/main "$BASE_SHA"

# NEW: current origin tip built from head.
git -C "$REPO" checkout -q -b pack-new-tmp
printf 'new pack\n' > "$REPO/pack.txt"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m pack-new
NEW_SHA="$(git -C "$REPO" rev-parse HEAD)"
git -C "$REPO" checkout -q main
git -C "$REPO" branch -q -D pack-new-tmp
git -C "$REPO" update-ref refs/remotes/origin/design-pack-live "$NEW_SHA"

git init -q --bare "$REMOTE"

cat > "$BIN/ssh" <<'EOF'
#!/usr/bin/env bash
cmd="${!#}"
if [ "$cmd" = "true" ]; then exit 0; fi
printf '%s\n' "$cmd" >> "$FAKE_SSH_INVOKED"
cat >/dev/null
echo "fake-remote-pack-gate ran"
exit 0
EOF
chmod +x "$BIN/ssh"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

export FAKE_SSH_INVOKED="$SB/ssh-invoked"
export GATE_REMOTE_SSH="$BIN/ssh"
export GATE_REMOTE_URL="$REMOTE"
export GATE_REMOTE_QUEUE=1
export GATE_REMOTE_POLL_INTERVAL=0

run_wrapper() {
  ( cd "$REPO" && env -u BASE -u HEAD -u GATE_REMOTE_INNER -u GATE_AFFECTED_REMOTE \
      GATE_REMOTE_HOST=stubhost bash scripts/ci/gate-remote.sh )
}

remote_pack_ref() {
  git --git-dir="$REMOTE" rev-parse --verify --quiet refs/heads/design-pack-live 2>/dev/null || true
}

# 1. @verify=gatefix.1 — stale local design-pack-live must not win: the origin tip is pushed.
# (a) both refs exist: local = OLD, origin/design-pack-live = NEW.
[ "$(git -C "$REPO" rev-parse refs/heads/design-pack-live)" = "$OLD_SHA" ] \
  && ok "gatefix.1 fixture local branch is OLD" || bad "gatefix.1 fixture local branch mismatch"
[ "$(git -C "$REPO" rev-parse refs/remotes/origin/design-pack-live)" = "$NEW_SHA" ] \
  && ok "gatefix.1 fixture origin tracking ref is NEW" || bad "gatefix.1 fixture origin ref mismatch"
out="$(run_wrapper 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "gatefix.1 wrapper exits 0 with both refs present" || bad "gatefix.1 wrapper exit $rc: $out"
case "$out" in *"fake-remote-pack-gate ran"*) ok "gatefix.1 remote runner ran" ;; *) bad "gatefix.1 remote output missing: $out" ;; esac
got="$(remote_pack_ref)"
if [ "$got" = "$NEW_SHA" ] && [ "$got" != "$OLD_SHA" ]; then
  ok "gatefix.1 pushed origin design-pack-live tip (NEW), not stale local OLD"
else
  bad "gatefix.1 pushed design-pack-live=$got (want NEW=$NEW_SHA, not OLD=$OLD_SHA)"
fi
[ "$(git --git-dir="$REMOTE" rev-parse refs/gate/head)" = "$HEAD_SHA" ] \
  && ok "gatefix.1 wrapper still pushed exact HEAD" || bad "gatefix.1 refs/gate/head mismatch"

# (b) only local design-pack-live exists (no origin remote-tracking ref, no origin remote).
git --git-dir="$REMOTE" update-ref -d refs/heads/design-pack-live
git -C "$REPO" update-ref -d refs/remotes/origin/design-pack-live
[ -z "$(git -C "$REPO" remote)" ] || bad "gatefix.1 fixture unexpectedly has a git remote"
out="$(run_wrapper 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "gatefix.1 wrapper exits 0 with local-only design-pack-live" || bad "gatefix.1 fallback exit $rc: $out"
got="$(remote_pack_ref)"
[ "$got" = "$OLD_SHA" ] \
  && ok "gatefix.1 local-only fallback still pushes local design-pack-live" \
  || bad "gatefix.1 fallback pushed design-pack-live=$got (want $OLD_SHA)"

# (c) neither exists: no design-pack-live ref is created, push still succeeds.
git --git-dir="$REMOTE" update-ref -d refs/heads/design-pack-live
git -C "$REPO" update-ref -d refs/heads/design-pack-live
out="$(run_wrapper 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "gatefix.1 wrapper exits 0 with no design-pack-live anywhere" || bad "gatefix.1 absent-pack exit $rc: $out"
got="$(remote_pack_ref)"
[ -z "$got" ] && ok "gatefix.1 no design-pack-live ref created when none resolves" \
  || bad "gatefix.1 unexpected design-pack-live=$got"
[ "$(git --git-dir="$REMOTE" rev-parse refs/gate/head)" = "$HEAD_SHA" ] \
  && ok "gatefix.1 wrapper still pushed exact HEAD with no pack ref" || bad "gatefix.1 refs/gate/head mismatch (absent case)"

# 2. @verify=gatefix.1 — the full-gate wrapper resolves design-pack-live the same way:
#    current origin tip over a stale local branch, local fallback, and no ref when neither exists.
FULL_REMOTE="$SB/full-remote.git"
git init -q --bare "$FULL_REMOTE"
run_full_wrapper() {
  ( cd "$REPO" && env -u BASE -u HEAD -u GATE_REMOTE_INNER -u GATE_FULL_REMOTE \
      GATE_REMOTE_HOST=stubhost GATE_REMOTE_URL="$FULL_REMOTE" \
      bash scripts/ci/gate-remote-full.sh --host stubhost )
}
full_pack_ref() {
  git --git-dir="$FULL_REMOTE" rev-parse --verify --quiet refs/heads/design-pack-live 2>/dev/null || true
}

# (a) both refs exist: local = OLD, origin/design-pack-live = NEW.
git -C "$REPO" update-ref refs/heads/design-pack-live "$OLD_SHA"
git -C "$REPO" update-ref refs/remotes/origin/design-pack-live "$NEW_SHA"
out="$(run_full_wrapper 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "gatefix.1 full wrapper exits 0 with both refs present" || bad "gatefix.1 full wrapper exit $rc: $out"
case "$out" in *"fake-remote-pack-gate ran"*) ok "gatefix.1 full remote runner ran" ;; *) bad "gatefix.1 full remote output missing: $out" ;; esac
got="$(full_pack_ref)"
if [ "$got" = "$NEW_SHA" ] && [ "$got" != "$OLD_SHA" ]; then
  ok "gatefix.1 full wrapper pushed origin design-pack-live tip (NEW), not stale local OLD"
else
  bad "gatefix.1 full wrapper pushed design-pack-live=$got (want NEW=$NEW_SHA, not OLD=$OLD_SHA)"
fi
[ "$(git --git-dir="$FULL_REMOTE" rev-parse refs/gate/head)" = "$HEAD_SHA" ] \
  && ok "gatefix.1 full wrapper still pushed exact HEAD" || bad "gatefix.1 full refs/gate/head mismatch"

# (b) only local design-pack-live exists (no origin remote-tracking ref, no origin remote).
git --git-dir="$FULL_REMOTE" update-ref -d refs/heads/design-pack-live
git -C "$REPO" update-ref -d refs/remotes/origin/design-pack-live
out="$(run_full_wrapper 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "gatefix.1 full wrapper exits 0 with local-only design-pack-live" || bad "gatefix.1 full fallback exit $rc: $out"
got="$(full_pack_ref)"
[ "$got" = "$OLD_SHA" ] \
  && ok "gatefix.1 full local-only fallback still pushes local design-pack-live" \
  || bad "gatefix.1 full fallback pushed design-pack-live=$got (want $OLD_SHA)"

# (c) neither exists: no design-pack-live ref is created, push still succeeds.
git --git-dir="$FULL_REMOTE" update-ref -d refs/heads/design-pack-live
git -C "$REPO" update-ref -d refs/heads/design-pack-live
out="$(run_full_wrapper 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "gatefix.1 full wrapper exits 0 with no design-pack-live anywhere" || bad "gatefix.1 full absent-pack exit $rc: $out"
got="$(full_pack_ref)"
[ -z "$got" ] && ok "gatefix.1 full no design-pack-live ref created when none resolves" \
  || bad "gatefix.1 full unexpected design-pack-live=$got"
[ "$(git --git-dir="$FULL_REMOTE" rev-parse refs/gate/head)" = "$HEAD_SHA" ] \
  && ok "gatefix.1 full wrapper still pushed exact HEAD with no pack ref" || bad "gatefix.1 full refs/gate/head mismatch (absent case)"

# 2d. @verify=gatefix.2 (#3479) — the design-pack-data staging ref the bootstrap pin mode installs
#     follows the same origin-first rule: current origin tip over a stale local branch, local
#     fallback, and no ref when neither exists.
full_data_ref() {
  git --git-dir="$FULL_REMOTE" rev-parse --verify --quiet refs/heads/design-pack-data 2>/dev/null || true
}
# (a) both refs exist: stale local design-pack-data = OLD, origin/design-pack-data = a fresh commit.
git -C "$REPO" update-ref refs/heads/design-pack-data "$OLD_SHA"
git -C "$REPO" checkout -q -b dp-new-tmp main
printf 'new data\n' > "$REPO/data.txt"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m data-new
DATA_NEW_SHA="$(git -C "$REPO" rev-parse HEAD)"
git -C "$REPO" checkout -q main
git -C "$REPO" branch -q -D dp-new-tmp
git -C "$REPO" update-ref refs/remotes/origin/design-pack-data "$DATA_NEW_SHA"
git --git-dir="$FULL_REMOTE" update-ref -d refs/heads/design-pack-data 2>/dev/null || true
out="$(run_full_wrapper 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "gatefix.2 full wrapper exits 0 with both design-pack-data refs present" || bad "gatefix.2 full wrapper exit $rc: $out"
got="$(full_data_ref)"
if [ "$got" = "$DATA_NEW_SHA" ] && [ "$got" != "$OLD_SHA" ]; then
  ok "gatefix.2 full wrapper pushed origin design-pack-data tip, not stale local OLD"
else
  bad "gatefix.2 full wrapper pushed design-pack-data=$got (want $DATA_NEW_SHA, not $OLD_SHA)"
fi
# (b) only the local design-pack-data exists (no origin remote-tracking ref, no origin remote).
git --git-dir="$FULL_REMOTE" update-ref -d refs/heads/design-pack-data
git -C "$REPO" update-ref -d refs/remotes/origin/design-pack-data
out="$(run_full_wrapper 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "gatefix.2 full wrapper exits 0 with local-only design-pack-data" || bad "gatefix.2 full fallback exit $rc: $out"
got="$(full_data_ref)"
[ "$got" = "$OLD_SHA" ] \
  && ok "gatefix.2 full local-only fallback still pushes local design-pack-data" \
  || bad "gatefix.2 full fallback pushed design-pack-data=$got (want $OLD_SHA)"
# (c) neither exists: no design-pack-data ref is created, push still succeeds.
git --git-dir="$FULL_REMOTE" update-ref -d refs/heads/design-pack-data
git -C "$REPO" update-ref -d refs/heads/design-pack-data
out="$(run_full_wrapper 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "gatefix.2 full wrapper exits 0 with no design-pack-data anywhere" || bad "gatefix.2 full absent exit $rc: $out"
got="$(full_data_ref)"
[ -z "$got" ] && ok "gatefix.2 full no design-pack-data ref created when none resolves" \
  || bad "gatefix.2 full unexpected design-pack-data=$got"

# 3. @verify=gatefix.1 — the pack fixture is registered in the design-pack gate list.
if grep -Fq 'bash scripts/ci/tests/gate_remote_pack.sh' "$TOP/scripts/ci/design-pack.sh"; then
  ok "gatefix.1 gate_remote_pack.sh is registered in design-pack.sh DATA"
else
  bad "gatefix.1 gate_remote_pack.sh is not registered in scripts/ci/design-pack.sh"
fi

[ "$fail" -eq 0 ] && echo "gate_remote_pack: all checks passed" || echo "gate_remote_pack: FAILED"
exit "$fail"
