#!/usr/bin/env bash
# Offline fixture for .github/workflows/preflight.yml and scripts/ci/preflight-affected-tests.sh:
# pins the ci-workflows rust-preflight SHA + test_after_lint wiring, and drives the affected-test
# script with fake cargo metadata and a fake pinned nextest in throwaway git repositories (no
# compile, no network, no database).
#
# Usage: bash scripts/ci/tests/preflight_affected_tests.sh [@verify-id]
# With an id, runs only that scenario's checks and emits an attester-readable `ok: <id>` /
# `FAIL: <id>` line; with no id, runs the whole fixture.
#
# @verify=CI-PREFLIGHT-AFFECTED.1 preflight pins the merged rust-preflight SHA and opt-in tests
# @verify=CI-PREFLIGHT-AFFECTED.2 docs/scripts-only diffs exit 0 without invoking cargo
# @verify=CI-PREFLIGHT-AFFECTED.3 crate diffs run their affected packages in parallel under a timeout
# @verify=PFAFF.1 a timed-out affected-test run is labelled timeout-not-compile-verdict and exits 124
# @verify=PFAFF.2 a nextest failure exits nextest's rc without the timeout notice
# @verify=PFAFF.3 a 35-package affected set runs in one nextest invocation (--test-threads=4) within a short budget
# @verify=PFAFF.4 the affected package count and applied parallel bound are logged
# @verify=PFAFF.5 missing ffmpeg/ffprobe are installed for conveyor-actions before nextest runs
# @verify=PFAFF.6 an affected set without conveyor-actions/conveyor-media attempts no media install
# @verify=PFAFF.7 conveyor-actions gets RustFS S3 env, private Redis env and teardown; others start no service
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"

only="${1:-}"
case "$only" in
  ""|CI-PREFLIGHT-AFFECTED.1|CI-PREFLIGHT-AFFECTED.2|CI-PREFLIGHT-AFFECTED.3|PFAFF.1|PFAFF.2|PFAFF.3|PFAFF.4|PFAFF.5|PFAFF.6|PFAFF.7) ;;
  *) echo "preflight_affected_tests: unknown scenario $only" >&2; exit 2 ;;
esac
runs() { [ -z "$only" ] || [ "$only" = "$1" ]; }

pass=0
fail=0
ok() { pass=$((pass + 1)); echo "ok: $1"; }
bad() { fail=$((fail + 1)); echo "FAIL: $1"; }

WF=.github/workflows/preflight.yml
NEW_SHA=8a486b5a65243882d96d9f84772597016b87f927
OLD_SHA=d2ae87a417b00013838ba18841cdd1642b83fb89

pin_gaps() { # <workflow-file> -> missing assertions, one per line
  local f="$1" out=""
  grep -qF "nonagenticai/ci-workflows/.github/workflows/rust-preflight.yml@${NEW_SHA}" "$f" \
    || out+="rust-preflight is not pinned to ${NEW_SHA}"$'\n'
  grep -qF "$OLD_SHA" "$f" && out+="old ci-workflows SHA is still pinned"$'\n'
  grep -qE '^[[:space:]]+test_after_lint:[[:space:]]*true[[:space:]]*$' "$f" \
    || out+="test_after_lint is not true"$'\n'
  grep -qE '^[[:space:]]+needs_redis:[[:space:]]*true[[:space:]]*$' "$f" \
    || out+="needs_redis is not true"$'\n'
  grep -qE '^[[:space:]]+test_command:[[:space:]]*bash scripts/ci/preflight-affected-tests\.sh[[:space:]]*$' "$f" \
    || out+="test_command does not call scripts/ci/preflight-affected-tests.sh"$'\n'
  grep -qE '^[[:space:]]+timeout_minutes:[[:space:]]*150[[:space:]]*$' "$f" \
    || out+="timeout_minutes is not 150"$'\n'
  local wf_timeout="" script_default=""
  wf_timeout="$(grep -oE '^[[:space:]]+timeout_minutes:[[:space:]]*[0-9]+' "$f" | grep -oE '[0-9]+' | head -1 || true)"
  script_default="$(grep -oE 'PREFLIGHT_TEST_TIMEOUT_SECONDS:-[0-9]+' scripts/ci/preflight-affected-tests.sh | head -1 | sed 's/.*:-//' || true)"
  if [ -z "$wf_timeout" ] || [ -z "$script_default" ]; then
    out+="timeout budget could not be read (workflow=${wf_timeout:-none} script=${script_default:-none})"$'\n'
  elif [ $((wf_timeout * 60)) -lt $((script_default + 600)) ]; then
    out+="workflow timeout ${wf_timeout}m leaves less than 600s over the script budget ${script_default}s"$'\n'
  fi
  printf '%s' "$out"
}

if runs CI-PREFLIGHT-AFFECTED.1; then
  gaps="$(pin_gaps "$WF")"
  if [ -z "$gaps" ]; then
    ok "CI-PREFLIGHT-AFFECTED.1 preflight pins ${NEW_SHA} and wires test_after_lint/needs_redis/test_command/timeout"
  else
    bad "CI-PREFLIGHT-AFFECTED.1 preflight wiring: $gaps"
  fi
  mut="$(mktemp "${TMPDIR:-/tmp}/preflight-wf-mutant.XXXXXX")"
  grep -vF 'test_after_lint: true' "$WF" > "$mut" || true
  if [ -n "$(pin_gaps "$mut")" ]; then
    ok "CI-PREFLIGHT-AFFECTED.1 mutation control refuses a missing test_after_lint"
  else
    bad "CI-PREFLIGHT-AFFECTED.1 mutation control accepted a workflow without test_after_lint"
  fi
  rm -f "$mut"
  mut_to="$(mktemp "${TMPDIR:-/tmp}/preflight-wf-timeout-mutant.XXXXXX")"
  sed -E 's/^([[:space:]]+timeout_minutes:[[:space:]]*)150([[:space:]]*)$/\175\2/' "$WF" > "$mut_to"
  if [ -n "$(pin_gaps "$mut_to")" ]; then
    ok "CI-PREFLIGHT-AFFECTED.1 mutation control refuses a 75-minute job timeout under the script budget"
  else
    bad "CI-PREFLIGHT-AFFECTED.1 mutation control accepted a 75-minute job timeout under the script budget"
  fi
  rm -f "$mut_to"
fi

tmp="$(mktemp -d "${TMPDIR:-/tmp}/preflight-affected-fixture.XXXXXX")"
cleanup() { cd /; rm -rf "$tmp"; }
trap cleanup EXIT

repo="$tmp/repo"
state="$tmp/state"
fakebin="$tmp/bin"
mkdir -p "$repo/scripts/ci" "$repo/crates/foo/src" "$repo/crates/bar/src" \
  "$repo/crates/baz/src" "$repo/crates/qux/src" "$state" "$fakebin"
cp scripts/ci/preflight-affected-tests.sh scripts/ci/affected.sh scripts/ci/affected.py "$repo/scripts/ci/"
chmod +x "$repo/scripts/ci/preflight-affected-tests.sh" "$repo/scripts/ci/affected.sh"

python3 - "$repo" > "$state/metadata.json" <<'PY'
import json, os, sys
repo = os.path.realpath(sys.argv[1])
def info(name, crate, deps=()):
    return {
        "name": name,
        "manifest_path": os.path.join(repo, "crates", crate, "Cargo.toml"),
        "dependencies": [
            {"name": d, "path": os.path.join(repo, "crates", d.removeprefix("conveyor-"), "Cargo.toml")}
            for d in deps
        ],
    }
print(json.dumps({"packages": [
    info("conveyor-foo", "foo"),
    info("conveyor-bar", "bar", ["conveyor-foo"]),
    info("conveyor-baz", "baz"),
    info("conveyor-qux", "qux"),
]}))
PY

# A 35-package workspace for the broad-selection scenarios (PFAFF.3/PFAFF.4).
repo35="$tmp/repo35"
state35="$tmp/state35"
mkdir -p "$repo35/scripts/ci" "$state35"
cp scripts/ci/preflight-affected-tests.sh scripts/ci/affected.sh scripts/ci/affected.py "$repo35/scripts/ci/"
chmod +x "$repo35/scripts/ci/preflight-affected-tests.sh" "$repo35/scripts/ci/affected.sh"
p=0
while [ "$p" -lt 35 ]; do
  n="$(printf '%02d' "$p")"
  mkdir -p "$repo35/crates/p$n/src"
  p=$((p + 1))
done
python3 - "$repo35" > "$state35/metadata.json" <<'PY'
import json, os, sys
repo = os.path.realpath(sys.argv[1])
packages = []
for p in range(35):
    n = f"{p:02d}"
    packages.append({
        "name": f"conveyor-p{n}",
        "manifest_path": os.path.join(repo, "crates", f"p{n}", "Cargo.toml"),
        "dependencies": [],
    })
print(json.dumps({"packages": packages}))
PY

cat > "$fakebin/cargo" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
state="${FAKE_CARGO_STATE:?}"
printf '%s\n' "$*" >> "$state/argv.log"
if [ "${1:-}" = "metadata" ]; then
  cat "$state/metadata.json"
  exit 0
fi
exit 0
SH
chmod +x "$fakebin/cargo"

cat > "$fakebin/cargo-nextest" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
state="${FAKE_CARGO_STATE:?}"
printf '%s\n' "$*" >> "$state/argv.log"
printf '%s\n' "${TEST_DATABASE_URL:-}" > "$state/test-db.log"
{
  for var in TEST_DATABASE_URL CONVEYOR_S3_ENDPOINT CONVEYOR_S3_ACCESS_KEY CONVEYOR_S3_SECRET_KEY CONVEYOR_S3_BUCKET TEST_REDIS_PRIVATE_URL CHROME_BIN REDIS_URL; do
    eval "val=\${$var:-}"
    printf '%s=%s\n' "$var" "$val"
  done
} > "$state/env.log"
pkg_count=0
prev_is_p=0
test_threads=1
for a in "$@"; do
  if [ "$prev_is_p" = "1" ]; then
    pkg_count=$((pkg_count + 1))
    : > "$state/ran-${a}"
    prev_is_p=0
  elif [ "$a" = "-p" ]; then
    prev_is_p=1
  fi
  case "$a" in
    --test-threads=*) test_threads="${a#--test-threads=}" ;;
  esac
done
case "$test_threads" in ''|*[!0-9]*|0) test_threads=1 ;; esac
inv_start="$(python3 -c 'import time; print(time.monotonic_ns())')"
if [ -n "${FAKE_CARGO_SLEEP:-}" ]; then
  sleep "$FAKE_CARGO_SLEEP"
fi
if [ -n "${FAKE_CARGO_CPU_PER_PKG:-}" ] && [ "$pkg_count" -gt 0 ]; then
  # Model CPU-bound test work (not sleep): the wall/CPU time is the per-package work divided
  # across the invocation's --test-threads, so the fixture actually burns CPU and catches a
  # shard that silently drops back to one thread.
  cpu_seconds="$(awk -v w="$FAKE_CARGO_CPU_PER_PKG" -v n="$pkg_count" -v t="$test_threads" \
    'BEGIN { printf "%.3f", (w * n) / t }')"
  python3 - "$cpu_seconds" <<'PY'
import sys
import time

budget = float(sys.argv[1])
end = time.process_time() + budget
state = 0
while time.process_time() < end:
    state = (state * 1103515245 + 12345) & 0x7FFFFFFF
PY
fi
if [ -n "${FAKE_CARGO_ERROR:-}" ]; then
  printf '%s\n' "$FAKE_CARGO_ERROR" >&2
fi
inv_end="$(python3 -c 'import time; print(time.monotonic_ns())')"
printf '%s %s %s %s\n' "$inv_start" "$inv_end" "$pkg_count" "$test_threads" >> "$state/invocations.log"
exit "${FAKE_CARGO_RC:-0}"
SH
chmod +x "$fakebin/cargo-nextest"
nextest_bin="$fakebin/cargo-nextest"

(
  cd "$repo"
  git init -q
  git config user.email fixture@example.invalid
  git config user.name fixture
  git config commit.gpgsign false
  for c in foo bar baz qux; do
    printf '[package]\nname = "conveyor-%s"\nversion = "0.0.0"\nedition = "2021"\n' "$c" > "crates/$c/Cargo.toml"
    echo 'pub fn x() {}' > "crates/$c/src/lib.rs"
  done
  git add -A
  git commit -qm "main"
  git branch -M main
  git update-ref refs/remotes/origin/main refs/heads/main
  # Docs/scripts-only branch.
  git checkout -qb issue/docs main
  mkdir -p docs scripts/ci
  echo "docs" > docs/note.md
  echo "#!/usr/bin/env bash" > scripts/ci/helper.sh
  git add -A
  git commit -qm "docs and scripts only"
  # Crate-change branch.
  git checkout -qb issue/code main
  echo 'pub fn changed() {}' >> crates/foo/src/lib.rs
  git add -A
  git commit -qm "change foo"
  git checkout -q main
)

(
  cd "$repo35"
  git init -q
  git config user.email fixture@example.invalid
  git config user.name fixture
  git config commit.gpgsign false
  p=0
  while [ "$p" -lt 35 ]; do
    n="$(printf '%02d' "$p")"
    printf '[package]\nname = "conveyor-p%s"\nversion = "0.0.0"\nedition = "2021"\n' "$n" > "crates/p$n/Cargo.toml"
    echo 'pub fn x() {}' > "crates/p$n/src/lib.rs"
    p=$((p + 1))
  done
  printf '# lockfile for the broad fixture\n' > Cargo.lock
  git add -A
  git commit -qm "main"
  git branch -M main
  git update-ref refs/remotes/origin/main refs/heads/main
  git checkout -qb issue/broad main
  printf '# touched lockfile\n' >> Cargo.lock
  git add -A
  git commit -qm "broad change"
  git checkout -q main
)

# A conveyor-actions workspace for the prerequisite scenarios (PFAFF.5/PFAFF.7).
repo_actions="$tmp/repo-actions"
state_actions="$tmp/state-actions"
mkdir -p "$repo_actions/scripts/ci" "$repo_actions/crates/actions/src" "$state_actions"
cp scripts/ci/preflight-affected-tests.sh scripts/ci/affected.sh scripts/ci/affected.py "$repo_actions/scripts/ci/"
chmod +x "$repo_actions/scripts/ci/preflight-affected-tests.sh" "$repo_actions/scripts/ci/affected.sh"
python3 - "$repo_actions" > "$state_actions/metadata.json" <<'PY'
import json, os, sys
repo = os.path.realpath(sys.argv[1])
print(json.dumps({"packages": [{
    "name": "conveyor-actions",
    "manifest_path": os.path.join(repo, "crates", "actions", "Cargo.toml"),
    "dependencies": [],
}]}))
PY
(
  cd "$repo_actions"
  git init -q
  git config user.email fixture@example.invalid
  git config user.name fixture
  git config commit.gpgsign false
  printf '[package]\nname = "conveyor-actions"\nversion = "0.0.0"\nedition = "2021"\n' > crates/actions/Cargo.toml
  echo 'pub fn x() {}' > crates/actions/src/lib.rs
  git add -A
  git commit -qm "main"
  git branch -M main
  git update-ref refs/remotes/origin/main refs/heads/main
  git checkout -qb issue/actions main
  echo 'pub fn changed() {}' >> crates/actions/src/lib.rs
  git add -A
  git commit -qm "change actions"
  git checkout -q main
)

# A minimal PATH for the prerequisite scenarios: no host ffmpeg/ffprobe can leak in, so the
# install branch is exercised wherever the gate runs.
corebin="$tmp/corebin"
mkdir -p "$corebin"
for tool in bash sh git grep sed awk wc tr date env id rm mkdir cat sleep timeout gtimeout python3 dirname basename mktemp chmod; do
  tool_path="$(command -v "$tool" 2>/dev/null || true)"
  if [ -n "$tool_path" ]; then ln -sf "$tool_path" "$corebin/$tool"; fi
done

setup_envbin() { # <dir>
  local dir="$1"
  mkdir -p "$dir"
  cp "$fakebin/cargo" "$fakebin/cargo-nextest" "$dir/"
  cat > "$dir/sudo" <<'SH'
#!/usr/bin/env bash
exec "$@"
SH
  cat > "$dir/apt-get" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
printf '%s\n' "$*" >> "${FAKE_CARGO_STATE:?}/apt.log"
case " $* " in
  *" install "*)
    for tool in ffmpeg ffprobe; do
      printf '#!/bin/sh\nexit 0\n' > "${FAKE_BIN_DIR:?}/$tool"
      chmod +x "${FAKE_BIN_DIR:?}/$tool"
    done
    ;;
esac
exit 0
SH
  cat > "$dir/docker" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
printf '%s\n' "$*" >> "${FAKE_CARGO_STATE:?}/docker.log"
exit 0
SH
  cat > "$dir/curl" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
printf '%s\n' "$*" >> "${FAKE_CARGO_STATE:?}/curl.log"
exit 0
SH
  chmod +x "$dir"/*
}

db_url="postgres://postgres:postgres@127.0.0.1:5432/postgres"

# Docs/scripts-only diff: exits 0 fast with no cargo invocation and no TEST_DATABASE_URL.
if runs CI-PREFLIGHT-AFFECTED.2; then
  out="$tmp/docs.out"
  rc=0
  : > "$state/argv.log"
  (cd "$repo" && git checkout -q issue/docs && env -u TEST_DATABASE_URL PATH="$fakebin:$PATH" FAKE_CARGO_STATE="$state" \
    bash scripts/ci/preflight-affected-tests.sh) > "$out" 2>&1 || rc=$?
  if [ "$rc" -eq 0 ] && [ ! -s "$state/argv.log" ] && grep -q 'docs/scripts-only diff' "$out"; then
    ok "CI-PREFLIGHT-AFFECTED.2 docs/scripts-only diff exits 0 fast without invoking cargo or needing TEST_DATABASE_URL"
  else
    bad "CI-PREFLIGHT-AFFECTED.2 docs/scripts-only diff rc=$rc cargo_invoked=$(wc -l < "$state/argv.log") out=$(tr '\n' ' ' < "$out")"
  fi
fi

if runs CI-PREFLIGHT-AFFECTED.3; then
  # Crate change: affected closure (foo + dependent bar) runs non-serial with the database URL.
  out="$tmp/code.out"
  rc=0
  : > "$state/argv.log"
  (cd "$repo" && git checkout -q issue/code && PATH="$fakebin:$PATH" FAKE_CARGO_STATE="$state" \
    PREFLIGHT_NEXTEST_BIN="$nextest_bin" \
    TEST_DATABASE_URL="$db_url" \
    bash scripts/ci/preflight-affected-tests.sh) > "$out" 2>&1 || rc=$?
  test_line="$(grep '^nextest ' "$state/argv.log" || true)"
  if [ "$rc" -eq 0 ] \
     && [ "$(grep -c '^metadata ' "$state/argv.log")" -ge 1 ] \
     && [ "$test_line" = "nextest run --locked --color never --no-tests=pass --test-threads=4 -p conveyor-bar -p conveyor-foo --lib --tests" ] \
     && [ -f "$state/test-db.log" ] \
     && [ "$(cat "$state/test-db.log")" = "$db_url" ] \
     && ! grep -q -- '--test-threads=1' "$state/argv.log"; then
    ok "CI-PREFLIGHT-AFFECTED.3 crate diff runs the affected closure under one pinned nextest invocation against TEST_DATABASE_URL"
  else
    db_val="$(cat "$state/test-db.log" 2>/dev/null || true)"
    bad "CI-PREFLIGHT-AFFECTED.3 crate diff rc=$rc args='$test_line' db='$db_val' out=$(tr '\n' ' ' < "$out")"
  fi

  # Missing TEST_DATABASE_URL on a crate diff refuses instead of silently starting a container.
  rc=0
  (cd "$repo" && git checkout -q issue/code && env -u TEST_DATABASE_URL PATH="$fakebin:$PATH" FAKE_CARGO_STATE="$state" \
    PREFLIGHT_NEXTEST_BIN="$nextest_bin" \
    bash scripts/ci/preflight-affected-tests.sh) > "$tmp/nodb.out" 2>&1 || rc=$?
  if [ "$rc" -ne 0 ] && grep -q 'TEST_DATABASE_URL is not set' "$tmp/nodb.out"; then
    ok "CI-PREFLIGHT-AFFECTED.3 missing TEST_DATABASE_URL refuses a crate diff"
  else
    bad "CI-PREFLIGHT-AFFECTED.3 missing TEST_DATABASE_URL rc=$rc out=$(tr '\n' ' ' < "$tmp/nodb.out")"
  fi

  # Failure and timeout propagate cleanly.
  rc=0
  (cd "$repo" && git checkout -q issue/code && PATH="$fakebin:$PATH" FAKE_CARGO_STATE="$state" FAKE_CARGO_RC=7 \
    PREFLIGHT_NEXTEST_BIN="$nextest_bin" \
    TEST_DATABASE_URL="$db_url" \
    bash scripts/ci/preflight-affected-tests.sh) > "$tmp/red.out" 2>&1 || rc=$?
  if [ "$rc" -eq 7 ]; then
    ok "CI-PREFLIGHT-AFFECTED.3 nextest failure propagates its exit code"
  else
    bad "CI-PREFLIGHT-AFFECTED.3 nextest failure rc=$rc (want 7)"
  fi
  rc=0
  (cd "$repo" && git checkout -q issue/code && PATH="$fakebin:$PATH" FAKE_CARGO_STATE="$state" FAKE_CARGO_SLEEP=5 \
    PREFLIGHT_NEXTEST_BIN="$nextest_bin" \
    PREFLIGHT_TEST_TIMEOUT_SECONDS=1 \
    TEST_DATABASE_URL="$db_url" \
    bash scripts/ci/preflight-affected-tests.sh) > "$tmp/timeout.out" 2>&1 || rc=$?
  if [ "$rc" -eq 124 ] && grep -q 'exceeded 1s and were terminated' "$tmp/timeout.out"; then
    ok "CI-PREFLIGHT-AFFECTED.3 bounded timeout terminates the test run cleanly (rc 124)"
  else
    bad "CI-PREFLIGHT-AFFECTED.3 timeout rc=$rc out=$(tr '\n' ' ' < "$tmp/timeout.out")"
  fi
fi

if runs PFAFF.1; then
  out="$tmp/pfaff1.out"
  rc=0
  : > "$state/argv.log"
  (cd "$repo" && git checkout -q issue/code && PATH="$fakebin:$PATH" FAKE_CARGO_STATE="$state" FAKE_CARGO_SLEEP=5 \
    PREFLIGHT_NEXTEST_BIN="$nextest_bin" \
    PREFLIGHT_TEST_TIMEOUT_SECONDS=1 \
    TEST_DATABASE_URL="$db_url" \
    bash scripts/ci/preflight-affected-tests.sh) > "$out" 2>&1 || rc=$?
  if [ "$rc" -eq 124 ] \
     && grep -q 'TIMEOUT (not a compile/test verdict)' "$out" \
     && grep -q 'exceeded 1s and were terminated' "$out" \
     && grep -q 'rc=124' "$out" \
     && grep -q 'affected_packages=2' "$out"; then
    ok "PFAFF.1 timed-out affected-test run is labelled timeout-not-compile-verdict naming timeout/rc=124/packages and exits 124"
  else
    bad "PFAFF.1 rc=$rc out=$(tr '\n' ' ' < "$out")"
  fi
fi

if runs PFAFF.2; then
  out="$tmp/pfaff2.out"
  rc=0
  : > "$state/argv.log"
  (cd "$repo" && git checkout -q issue/code && PATH="$fakebin:$PATH" FAKE_CARGO_STATE="$state" \
    FAKE_CARGO_RC=101 FAKE_CARGO_ERROR='error: could not compile conveyor-foo' \
    PREFLIGHT_NEXTEST_BIN="$nextest_bin" \
    TEST_DATABASE_URL="$db_url" \
    bash scripts/ci/preflight-affected-tests.sh) > "$out" 2>&1 || rc=$?
  if [ "$rc" -eq 101 ] \
     && grep -q 'could not compile' "$out" \
     && grep -q 'nextest verdict: failed (rc=101)' "$out" \
     && ! grep -q 'TIMEOUT (not a compile/test verdict)' "$out" \
     && ! grep -q 'and were terminated' "$out"; then
    ok "PFAFF.2 nextest failure exits nextest's rc (101) with no timeout notice"
  else
    bad "PFAFF.2 rc=$rc out=$(tr '\n' ' ' < "$out")"
  fi
fi

run_broad() { # <outfile>
  local out="$1" t0 t1
  broad_rc=0
  : > "$state35/argv.log"
  : > "$state35/invocations.log"
  rm -f "$state35"/ran-*
  t0="$(date +%s)"
  (cd "$repo35" && git checkout -q issue/broad && PATH="$fakebin:$PATH" FAKE_CARGO_STATE="$state35" \
    FAKE_CARGO_CPU_PER_PKG=0.5 \
    PREFLIGHT_NEXTEST_BIN="$nextest_bin" \
    PREFLIGHT_TEST_TIMEOUT_SECONDS=15 PREFLIGHT_TEST_THREADS=4 \
    TEST_DATABASE_URL="$db_url" \
    bash scripts/ci/preflight-affected-tests.sh) > "$out" 2>&1 || broad_rc=$?
  t1="$(date +%s)"
  broad_elapsed=$((t1 - t0))
}

if runs PFAFF.3; then
  out="$tmp/pfaff3.out"
  run_broad "$out"
  markers=0
  for m in "$state35"/ran-conveyor-p[0-9][0-9]; do
    if [ -e "$m" ]; then
      markers=$((markers + 1))
    fi
  done
  test_invocations="$(grep -c '^nextest ' "$state35/argv.log" 2>/dev/null || true)"
  test_lines="$(grep '^nextest ' "$state35/argv.log" 2>/dev/null || true)"
  if [ -n "$test_lines" ]; then
    bad_thread_lines="$(printf '%s\n' "$test_lines" | awk '$0 !~ /(^| )--test-threads=4( |$)/ {n++} END {print n+0}')"
  else
    bad_thread_lines=999
  fi
  # Total thread budget: the single invocation runs with 4 test threads (<= budget 4).
  # The fake cargo models CPU work divided by --test-threads: 35 packages x 0.5 s = 17.5 s at
  # 1 thread would exceed the 15 s budget and time out; at 4 threads it takes ~4.4 s.
  thread_budget_check="$(python3 -I - "$state35/invocations.log" <<'PY'
import sys

budget = 4
try:
    with open(sys.argv[1], encoding="utf-8") as handle:
        rows = [line.split() for line in handle if len(line.split()) >= 4]
except OSError as exc:
    print(f"cannot read invocations: {exc}")
    raise SystemExit(0)
threads = [int(parts[3]) for parts in rows]
total = sum(threads)
if len(rows) == 1 and 1 <= total <= budget and all(value >= 1 for value in threads):
    print(f"OK total={total} budget={budget}")
else:
    print(f"invocations={len(rows)} threads={threads} total={total} budget={budget}")
PY
)"
  if [ "$broad_rc" -eq 0 ] \
     && [ "$broad_elapsed" -le 12 ] \
     && [ "$markers" -eq 35 ] \
     && [ "${test_invocations:-0}" -eq 1 ] \
     && [ "$bad_thread_lines" -eq 0 ] \
     && [[ "$thread_budget_check" == OK* ]]; then
    ok "PFAFF.3 35-package affected set runs in one nextest invocation (--test-threads=4), every package runs, rc=0 in ${broad_elapsed}s <= 12s budget ($thread_budget_check)"
  else
    bad "PFAFF.3 rc=$broad_rc elapsed=${broad_elapsed}s markers=$markers test_invocations=${test_invocations:-0} bad_thread_lines=${bad_thread_lines:-?} thread_budget='$thread_budget_check' out=$(tr '\n' ' ' < "$out")"
  fi
fi

if runs PFAFF.4; then
  out="$tmp/pfaff4.out"
  run_broad "$out"
  if [ "$broad_rc" -eq 0 ] \
     && grep -q 'affected package count: 35' "$out" \
     && grep -q 'parallel bound: single pinned nextest invocation' "$out" \
     && grep -q -- '--test-threads=4' "$out" \
     && grep -q 'thread budget=4' "$out"; then
    ok "PFAFF.4 output names the affected package count (35), the parallel bound (single pinned nextest invocation, --test-threads=4) and the thread budget (4)"
  else
    bad "PFAFF.4 rc=$broad_rc out=$(tr '\n' ' ' < "$out")"
  fi
fi

if runs PFAFF.5; then
  env5="$tmp/env-pfaff5"
  setup_envbin "$env5"
  rm -f "$state_actions"/apt.log "$state_actions"/docker.log "$state_actions"/curl.log \
    "$state_actions"/argv.log "$state_actions"/env.log "$state_actions"/invocations.log
  out="$tmp/pfaff5.out"
  rc=0
  (cd "$repo_actions" && git checkout -q issue/actions && \
    env -u CONVEYOR_S3_ENDPOINT -u CONVEYOR_S3_BACKEND -u TEST_REDIS_PRIVATE_URL -u CHROME_BIN \
    PATH="$env5:$corebin" FAKE_CARGO_STATE="$state_actions" FAKE_BIN_DIR="$env5" \
    PREFLIGHT_NEXTEST_BIN="$env5/cargo-nextest" TEST_DATABASE_URL="$db_url" \
    bash scripts/ci/preflight-affected-tests.sh) > "$out" 2>&1 || rc=$?
  if [ "$rc" -eq 0 ] \
     && grep -q 'install .*ffmpeg' "$state_actions/apt.log" 2>/dev/null \
     && [ -x "$env5/ffmpeg" ] && [ -x "$env5/ffprobe" ] \
     && grep -q '^nextest run ' "$state_actions/argv.log" 2>/dev/null \
     && grep -q 'installing missing media tools' "$out"; then
    ok "PFAFF.5 conveyor-actions affected with missing ffmpeg/ffprobe installs ffmpeg before running nextest"
  else
    bad "PFAFF.5 rc=$rc apt=$(tr '\n' ' ' < "$state_actions/apt.log" 2>/dev/null) out=$(tr '\n' ' ' < "$out")"
  fi
fi

if runs PFAFF.6; then
  env6="$tmp/env-pfaff6"
  setup_envbin "$env6"
  rm -f "$state/apt.log"
  out="$tmp/pfaff6.out"
  rc=0
  (cd "$repo" && git checkout -q issue/code && \
    env -u CONVEYOR_S3_ENDPOINT -u TEST_REDIS_PRIVATE_URL \
    PATH="$env6:$corebin" FAKE_CARGO_STATE="$state" FAKE_BIN_DIR="$env6" \
    PREFLIGHT_NEXTEST_BIN="$env6/cargo-nextest" TEST_DATABASE_URL="$db_url" \
    bash scripts/ci/preflight-affected-tests.sh) > "$out" 2>&1 || rc=$?
  if [ "$rc" -eq 0 ] \
     && [ ! -e "$state/apt.log" ] \
     && ! grep -q 'installing missing media tools' "$out"; then
    ok "PFAFF.6 an affected set without conveyor-actions/conveyor-media attempts no media tool install"
  else
    bad "PFAFF.6 rc=$rc apt=$(tr '\n' ' ' < "$state/apt.log" 2>/dev/null) out=$(tr '\n' ' ' < "$out")"
  fi
fi

if runs PFAFF.7; then
  env7="$tmp/env-pfaff7"
  setup_envbin "$env7"
  rm -f "$state_actions"/apt.log "$state_actions"/docker.log "$state_actions"/curl.log \
    "$state_actions"/argv.log "$state_actions"/env.log "$state_actions"/invocations.log
  out="$tmp/pfaff7.out"
  rc=0
  (cd "$repo_actions" && git checkout -q issue/actions && \
    env -u CONVEYOR_S3_ENDPOINT -u CONVEYOR_S3_BACKEND -u TEST_REDIS_PRIVATE_URL -u CHROME_BIN \
    PATH="$env7:$corebin" FAKE_CARGO_STATE="$state_actions" FAKE_BIN_DIR="$env7" \
    PREFLIGHT_NEXTEST_BIN="$env7/cargo-nextest" TEST_DATABASE_URL="$db_url" \
    bash scripts/ci/preflight-affected-tests.sh) > "$out" 2>&1 || rc=$?
  ok7a=0
  if [ "$rc" -eq 0 ] \
     && grep -qx 'CONVEYOR_S3_ENDPOINT=http://127.0.0.1:9000' "$state_actions/env.log" 2>/dev/null \
     && grep -qx 'CONVEYOR_S3_ACCESS_KEY=conveyor' "$state_actions/env.log" \
     && grep -qx 'CONVEYOR_S3_SECRET_KEY=conveyor-dev-secret' "$state_actions/env.log" \
     && grep -qx 'CONVEYOR_S3_BUCKET=conveyor-documents' "$state_actions/env.log" \
     && grep -qx 'TEST_REDIS_PRIVATE_URL=redis://127.0.0.1:6380/' "$state_actions/env.log" \
     && grep -q 'pull mirror.gcr.io/rustfs/rustfs:1.1.0' "$state_actions/docker.log" \
     && grep -q 'run -d --rm --name preflight-rustfs-' "$state_actions/docker.log" \
     && grep -q 'rc alias set ci-proof http://127.0.0.1:9000 conveyor conveyor-dev-secret' "$state_actions/docker.log" \
     && grep -q 'rc bucket create ci-proof/conveyor-documents' "$state_actions/docker.log" \
     && grep -q '6380:6379' "$state_actions/docker.log" \
     && grep -q 'rm -f preflight-rustfs-' "$state_actions/docker.log" \
     && grep -q 'rm -f preflight-redis-private-' "$state_actions/docker.log"; then
    ok7a=1
  fi

  state_other="$tmp/state-other"
  rm -rf "$state_other"
  mkdir -p "$state_other"
  cp "$state/metadata.json" "$state_other/metadata.json"
  env7b="$tmp/env-pfaff7b"
  setup_envbin "$env7b"
  outb="$tmp/pfaff7b.out"
  rcb=0
  (cd "$repo" && git checkout -q issue/code && \
    env -u CONVEYOR_S3_ENDPOINT -u CONVEYOR_S3_BACKEND -u TEST_REDIS_PRIVATE_URL -u CHROME_BIN \
    PATH="$env7b:$corebin" FAKE_CARGO_STATE="$state_other" FAKE_BIN_DIR="$env7b" \
    PREFLIGHT_NEXTEST_BIN="$env7b/cargo-nextest" TEST_DATABASE_URL="$db_url" \
    bash scripts/ci/preflight-affected-tests.sh) > "$outb" 2>&1 || rcb=$?
  ok7b=0
  if [ "$rcb" -eq 0 ] \
     && [ ! -e "$state_other/docker.log" ] \
     && [ -f "$state_other/env.log" ] \
     && grep -qx 'CONVEYOR_S3_ENDPOINT=' "$state_other/env.log" \
     && grep -qx 'TEST_REDIS_PRIVATE_URL=' "$state_other/env.log"; then
    ok7b=1
  fi
  if [ "$ok7a" -eq 1 ] && [ "$ok7b" -eq 1 ]; then
    ok "PFAFF.7 conveyor-actions gets RustFS S3 env + bucket + private Redis, torn down on exit; others start no service"
  else
    bad "PFAFF.7 actions_ok=$ok7a other_ok=$ok7b rc=$rc rc_other=$rcb docker=$(tr '\n' ' ' < "$state_actions/docker.log" 2>/dev/null) env=$(tr '\n' ' ' < "$state_actions/env.log" 2>/dev/null) out=$(tr '\n' ' ' < "$out")"
  fi
fi

echo "preflight_affected_tests: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
