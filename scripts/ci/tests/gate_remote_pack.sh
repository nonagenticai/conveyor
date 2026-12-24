#!/usr/bin/env bash
# Fixture for the design-pack ref resolution in scripts/ci/gate-remote.sh (#3104 part P1).
# The wrapper must push the CURRENT origin tip of design-pack-live as
# refs/heads/design-pack-live, never a stale local branch; it falls back to a local-only branch
# when origin has none, and pushes no pack ref when neither exists.
# gatefix.3 (#3570): both wrappers also push the immutable design-pack-data-at/* pin tags so
# resolve-design-pack-data.sh can resolve PACK_BASE_SHA on a gate host with no origin.
#
# Offline: a fake ssh and a local bare "remote" repo stand in; no network, no cargo, no
# Postgres. The fixture repo has no origin remote configured, so the wrapper's best-effort
# `git fetch origin` fails harmlessly without touching the network (gatefix.3 adds a throwaway
# local bare origin temporarily to prove the origin-only pin-tag fetch before the clone). Runs
# under bash 3.2 too.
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

# 2e. @verify=gatefix.3 (#3570) — both wrappers push the immutable design-pack-data-at/*
#     pin tags to the gate host (which has no origin), and only those tags.
git -C "$REPO" checkout -q -b pin-bundle-tmp main
printf 'bundle one\n' > "$REPO/bundle-one.txt"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m bundle-one
PIN_BUNDLE_ONE="$(git -C "$REPO" rev-parse HEAD)"
printf 'bundle two\n' > "$REPO/bundle-two.txt"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m bundle-two
PIN_BUNDLE_TWO="$(git -C "$REPO" rev-parse HEAD)"
git -C "$REPO" checkout -q main
git -C "$REPO" branch -q -D pin-bundle-tmp
git -C "$REPO" tag -a "design-pack-data-at/$BASE_SHA" "$PIN_BUNDLE_ONE" -m "pin base snapshot"
git -C "$REPO" tag -a "design-pack-data-at/$HEAD_SHA" "$PIN_BUNDLE_TWO" -m "pin head snapshot"
git -C "$REPO" tag unrelated "$BASE_SHA"
# Keep a design-pack-data staging ref resolvable so the wrapper still pushes it alongside the pins.
git -C "$REPO" update-ref refs/heads/design-pack-data "$DATA_NEW_SHA"
out="$(run_wrapper 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "gatefix.3 wrapper exits 0 with pin tags present" || bad "gatefix.3 wrapper exit $rc: $out"
out="$(run_full_wrapper 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "gatefix.3 full wrapper exits 0 with pin tags present" || bad "gatefix.3 full wrapper exit $rc: $out"
for _r in "$REMOTE" "$FULL_REMOTE"; do
  _label="wrapper"
  [ "$_r" = "$FULL_REMOTE" ] && _label="full wrapper"
  got_base="$(git --git-dir="$_r" rev-parse --verify "refs/tags/design-pack-data-at/$BASE_SHA^{commit}" 2>/dev/null || true)"
  [ "$got_base" = "$PIN_BUNDLE_ONE" ] \
    && ok "gatefix.3 $_label pushed design-pack-data-at/$BASE_SHA -> bundle one" \
    || bad "gatefix.3 $_label design-pack-data-at/$BASE_SHA=$got_base (want $PIN_BUNDLE_ONE)"
  got_head="$(git --git-dir="$_r" rev-parse --verify "refs/tags/design-pack-data-at/$HEAD_SHA^{commit}" 2>/dev/null || true)"
  [ "$got_head" = "$PIN_BUNDLE_TWO" ] \
    && ok "gatefix.3 $_label pushed design-pack-data-at/$HEAD_SHA -> bundle two" \
    || bad "gatefix.3 $_label design-pack-data-at/$HEAD_SHA=$got_head (want $PIN_BUNDLE_TWO)"
  [ "$(git --git-dir="$_r" cat-file -t "refs/tags/design-pack-data-at/$BASE_SHA" 2>/dev/null || true)" = "tag" ] \
    && ok "gatefix.3 $_label kept the annotated pin tag object a tag" \
    || bad "gatefix.3 $_label pin tag is not an annotated tag object"
  [ -z "$(git --git-dir="$_r" rev-parse --verify --quiet refs/tags/unrelated 2>/dev/null || true)" ] \
    && ok "gatefix.3 $_label did not push the unrelated tag" \
    || bad "gatefix.3 $_label pushed unrelated tag"
  [ "$(git --git-dir="$_r" rev-parse --verify refs/gate/head 2>/dev/null || true)" = "$HEAD_SHA" ] \
    && ok "gatefix.3 $_label still pushed exact HEAD" \
    || bad "gatefix.3 $_label refs/gate/head mismatch"
  [ "$(git --git-dir="$_r" rev-parse --verify refs/heads/design-pack-data 2>/dev/null || true)" = "$DATA_NEW_SHA" ] \
    && ok "gatefix.3 $_label still pushed design-pack-data" \
    || bad "gatefix.3 $_label refs/heads/design-pack-data mismatch"
done

# Resolution proof: a host repo with no origin resolves PACK_BASE_SHA to the base tag's bundle
# commit by first-parent ancestry, even though HEAD_SHA carries a later tag.
RESOLVE_DIR="$SB/resolve-proof"
git init -q "$RESOLVE_DIR"
git -C "$RESOLVE_DIR" fetch -q "$REMOTE" \
  "+refs/tags/design-pack-data-at/*:refs/tags/design-pack-data-at/*" \
  "+refs/gate/base:refs/gate/base" "+refs/gate/head:refs/gate/head"
mkdir -p "$RESOLVE_DIR/scripts/ci"
cp "$TOP/scripts/ci/resolve-design-pack-data.sh" "$RESOLVE_DIR/scripts/ci/"
resolve_out="$( cd "$RESOLVE_DIR" && PACK_BASE_SHA="$BASE_SHA" bash scripts/ci/resolve-design-pack-data.sh --offline 2>&1 )" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "gatefix.3 resolve-design-pack-data.sh exits 0 offline" || bad "gatefix.3 resolve exit $rc: $resolve_out"
[ "$resolve_out" = "$PIN_BUNDLE_ONE" ] \
  && ok "gatefix.3 resolve-design-pack-data.sh resolves the base tag's bundle commit" \
  || bad "gatefix.3 resolve returned $resolve_out (want $PIN_BUNDLE_ONE)"

# Origin-only pin tags (the scenario's Given): the tags exist only on origin and the shared
# checkout carries none. The wrapper must fetch them BEFORE the transfer clone, so the first
# run pushes them; a fetch after the clone leaves the clone without the tag refs and exits 69.
PIN_ORIGIN="$SB/pin-origin.git"
git init -q --bare "$PIN_ORIGIN"
git -C "$REPO" push -q "$PIN_ORIGIN" \
  "refs/tags/design-pack-data-at/$BASE_SHA" "refs/tags/design-pack-data-at/$HEAD_SHA" refs/tags/unrelated
git -C "$REPO" update-ref -d "refs/tags/design-pack-data-at/$BASE_SHA"
git -C "$REPO" update-ref -d "refs/tags/design-pack-data-at/$HEAD_SHA"
git -C "$REPO" remote add origin "$PIN_ORIGIN"
for _r in "$REMOTE" "$FULL_REMOTE"; do
  for _ref in $(git --git-dir="$_r" for-each-ref --format='%(refname)' 'refs/tags/design-pack-data-at/*'); do
    git --git-dir="$_r" update-ref -d "$_ref"
  done
done
out="$(run_wrapper 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "gatefix.3 wrapper exits 0 with origin-only pin tags" || bad "gatefix.3 origin-only wrapper exit $rc: $out"
git -C "$REPO" update-ref -d "refs/tags/design-pack-data-at/$BASE_SHA"
git -C "$REPO" update-ref -d "refs/tags/design-pack-data-at/$HEAD_SHA"
for _ref in $(git --git-dir="$FULL_REMOTE" for-each-ref --format='%(refname)' 'refs/tags/design-pack-data-at/*'); do
  git --git-dir="$FULL_REMOTE" update-ref -d "$_ref"
done
out="$(run_full_wrapper 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "gatefix.3 full wrapper exits 0 with origin-only pin tags" || bad "gatefix.3 origin-only full wrapper exit $rc: $out"
for _r in "$REMOTE" "$FULL_REMOTE"; do
  _label="wrapper"
  [ "$_r" = "$FULL_REMOTE" ] && _label="full wrapper"
  [ "$(git --git-dir="$_r" rev-parse --verify "refs/tags/design-pack-data-at/$BASE_SHA^{commit}" 2>/dev/null || true)" = "$PIN_BUNDLE_ONE" ] \
    && ok "gatefix.3 origin-only $_label pushed design-pack-data-at/$BASE_SHA -> bundle one" \
    || bad "gatefix.3 origin-only $_label missing design-pack-data-at/$BASE_SHA"
  [ "$(git --git-dir="$_r" rev-parse --verify "refs/tags/design-pack-data-at/$HEAD_SHA^{commit}" 2>/dev/null || true)" = "$PIN_BUNDLE_TWO" ] \
    && ok "gatefix.3 origin-only $_label pushed design-pack-data-at/$HEAD_SHA -> bundle two" \
    || bad "gatefix.3 origin-only $_label missing design-pack-data-at/$HEAD_SHA"
  [ -z "$(git --git-dir="$_r" rev-parse --verify --quiet refs/tags/unrelated 2>/dev/null || true)" ] \
    && ok "gatefix.3 origin-only $_label did not push the unrelated tag" \
    || bad "gatefix.3 origin-only $_label pushed unrelated tag"
done
# Restore the no-origin fixture for the absent-tag case (removing the remote also drops its
# remote-tracking refs, so restore origin/main as the fixture sets it up at the top).
git -C "$REPO" remote remove origin
git -C "$REPO" update-ref refs/remotes/origin/main "$BASE_SHA"

# Absent-tag case: no pin tags locally or on the remotes; both wrappers still exit 0 and push none.
git -C "$REPO" update-ref -d "refs/tags/design-pack-data-at/$BASE_SHA"
git -C "$REPO" update-ref -d "refs/tags/design-pack-data-at/$HEAD_SHA"
for _r in "$REMOTE" "$FULL_REMOTE"; do
  for _ref in $(git --git-dir="$_r" for-each-ref --format='%(refname)' 'refs/tags/design-pack-data-at/*'); do
    git --git-dir="$_r" update-ref -d "$_ref"
  done
done
out="$(run_wrapper 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "gatefix.3 wrapper exits 0 with no pin tags" || bad "gatefix.3 absent wrapper exit $rc: $out"
out="$(run_full_wrapper 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "gatefix.3 full wrapper exits 0 with no pin tags" || bad "gatefix.3 absent full wrapper exit $rc: $out"
for _r in "$REMOTE" "$FULL_REMOTE"; do
  _label="wrapper"
  [ "$_r" = "$FULL_REMOTE" ] && _label="full wrapper"
  [ -z "$(git --git-dir="$_r" for-each-ref --format='%(refname)' 'refs/tags/design-pack-data-at/*')" ] \
    && ok "gatefix.3 $_label pushed no pin tags when none exist" \
    || bad "gatefix.3 $_label unexpectedly has design-pack-data-at refs"
done

# 3. @verify=gatefix.1 — the pack fixture is registered in the design-pack gate list.
if grep -Fq 'bash scripts/ci/tests/gate_remote_pack.sh' "$TOP/scripts/ci/design-pack.sh"; then
  ok "gatefix.1 gate_remote_pack.sh is registered in design-pack.sh DATA"
else
  bad "gatefix.1 gate_remote_pack.sh is not registered in scripts/ci/design-pack.sh"
fi

[ "$fail" -eq 0 ] && echo "gate_remote_pack: all checks passed" || echo "gate_remote_pack: FAILED"
exit "$fail"
