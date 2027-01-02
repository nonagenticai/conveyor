#!/usr/bin/env bash
# Offline fixture for .github/workflows/preflight.yml and scripts/ci/preflight-affected-tests.sh:
# pins the ci-workflows rust-preflight SHA + lint/compile-only wiring (#3332), and drives the
# affected-test
# script with a fake cargo in throwaway git repositories (no compile, no network, no database).
#
# Usage: bash scripts/ci/tests/preflight_affected_tests.sh [@verify-id]
# With an id, runs only that scenario's checks and emits an attester-readable `ok: <id>` /
# `FAIL: <id>` line; with no id, runs the whole fixture.
#
# @verify=CI-PREFLIGHT-AFFECTED.1 preflight is manual workflow_dispatch only, pins the merged rust-preflight SHA and runs lint/compile only (no test_after_lint)
# @verify=CI-PREFLIGHT-AFFECTED.2 docs/scripts-only diffs exit 0 without invoking cargo
# @verify=CI-PREFLIGHT-AFFECTED.3 crate diffs run their affected packages in parallel under a timeout
# @verify=PFAFF.1 a timed-out affected-test run is labelled timeout-not-compile-verdict and exits 124
# @verify=PFAFF.2 a cargo compile failure exits cargo's rc without the timeout notice
# @verify=PFAFF.3 a 35-package affected set runs in one --test-threads=4 invocation within its CPU budget, independent of host load
# @verify=LGFIX.1 PFAFF.3 records CPU seconds and asserts the CPU/thread budget without a wall-clock budget (conveyor#3564)
# @verify=PFAFF.4 the affected package count and applied parallel bound are logged
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"

only="${1:-}"
case "$only" in
  ""|CI-PREFLIGHT-AFFECTED.1|CI-PREFLIGHT-AFFECTED.2|CI-PREFLIGHT-AFFECTED.3|PFAFF.1|PFAFF.2|PFAFF.3|PFAFF.4|LGFIX.1) ;;
  *) echo "preflight_affected_tests: unknown scenario $only" >&2; exit 2 ;;
esac
# LGFIX.1 (conveyor#3564) runs the PFAFF.3 block as its own verify id.
runs() { [ -z "$only" ] || [ "$only" = "$1" ] || { [ "$1" = "PFAFF.3" ] && [ "$only" = "LGFIX.1" ]; }; }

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
  # #3332: preflight is lint/compile only; the test_after_lint phase duplicated the ci shards.
  # The reusable workflow defaults test_after_lint to false; passing it true (or passing the
  # test command/services) re-introduces the duplicate test run and is refused here.
  grep -qE '^[[:space:]]+test_after_lint:[[:space:]]*(true|"true"|'\''true'\'')[[:space:]]*$' "$f" \
    && out+="test_after_lint is still enabled (preflight is lint/compile only, #3332)"$'\n'
  grep -qE '^[[:space:]]+test_command:' "$f" \
    && out+="test_command is still passed (preflight runs no tests, #3332)"$'\n'
  grep -qE '^[[:space:]]+needs_redis:[[:space:]]*true[[:space:]]*$' "$f" \
    && out+="needs_redis is still true (no tests need services, #3332)"$'\n'
  grep -qE '^[[:space:]]+timeout_minutes:[[:space:]]*75[[:space:]]*$' "$f" \
    || out+="timeout_minutes is not bounded to 75"$'\n'
  # 2027-01-02: branch pushes must not trigger the heavy compile; manual dispatch only.
  awk '/^on:/{inside=1;next} inside && /^[^[:space:]#]/{inside=0} inside{print}' "$f" \
    | grep -qE '^  push:' && out+="preflight still has a push trigger (branch pushes must not run compile)"$'\n'
  awk '/^on:/{inside=1;next} inside && /^[^[:space:]#]/{inside=0} inside{print}' "$f" \
    | grep -qE '^  workflow_dispatch:' || out+="workflow_dispatch trigger is missing"$'\n'
  printf '%s' "$out"
}

if runs CI-PREFLIGHT-AFFECTED.1; then
  gaps="$(pin_gaps "$WF")"
  if [ -z "$gaps" ]; then
    ok "CI-PREFLIGHT-AFFECTED.1 preflight is manual workflow_dispatch only, pins ${NEW_SHA} and keeps the 75-minute lint/compile budget with no test_after_lint phase"
  else
    bad "CI-PREFLIGHT-AFFECTED.1 preflight wiring: $gaps"
  fi
  mut="$(mktemp "${TMPDIR:-/tmp}/preflight-wf-mutant.XXXXXX")"
  sed 's/^      timeout_minutes:/      test_after_lint: true\n      timeout_minutes:/' "$WF" > "$mut"
  if [ -n "$(pin_gaps "$mut")" ]; then
    ok "CI-PREFLIGHT-AFFECTED.1 mutation control refuses a re-enabled test_after_lint"
  else
    bad "CI-PREFLIGHT-AFFECTED.1 mutation control accepted a workflow with test_after_lint enabled"
  fi
  rm -f "$mut"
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
printf '%s\n' "${TEST_DATABASE_URL:-}" > "$state/test-db.log"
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
cpu_used="0.000"
if [ -n "${FAKE_CARGO_SLEEP:-}" ]; then
  sleep "$FAKE_CARGO_SLEEP"
fi
if [ -n "${FAKE_CARGO_CPU_PER_PKG:-}" ] && [ "$pkg_count" -gt 0 ]; then
  # Model CPU-bound test work (not sleep): the CPU work is the per-package work divided across
  # the invocation's --test-threads, so the fixture actually burns CPU and catches a shard that
  # silently drops back to one thread. The consumed CPU seconds are recorded so the budget check
  # is independent of host load (wall time under contention is not the contract).
  cpu_seconds="$(awk -v w="$FAKE_CARGO_CPU_PER_PKG" -v n="$pkg_count" -v t="$test_threads" \
    'BEGIN { printf "%.3f", (w * n) / t }')"
  cpu_used="$(python3 - "$cpu_seconds" <<'PY'
import sys
import time

budget = float(sys.argv[1])
start = time.process_time()
end = start + budget
state = 0
while time.process_time() < end:
    state = (state * 1103515245 + 12345) & 0x7FFFFFFF
print(f"{time.process_time() - start:.3f}")
PY
)"
fi
if [ -n "${FAKE_CARGO_ERROR:-}" ]; then
  printf '%s\n' "$FAKE_CARGO_ERROR" >&2
fi
inv_end="$(python3 -c 'import time; print(time.monotonic_ns())')"
printf '%s %s %s %s %s\n' "$inv_start" "$inv_end" "$pkg_count" "$test_threads" "$cpu_used" >> "$state/invocations.log"
exit "${FAKE_CARGO_RC:-0}"
SH
chmod +x "$fakebin/cargo"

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
    TEST_DATABASE_URL="$db_url" \
    bash scripts/ci/preflight-affected-tests.sh) > "$out" 2>&1 || rc=$?
  test_line="$(grep '^test ' "$state/argv.log" || true)"
  if [ "$rc" -eq 0 ] \
     && [ "$(grep -c '^metadata ' "$state/argv.log")" -ge 1 ] \
     && [ "$test_line" = "test --locked -p conveyor-bar -p conveyor-foo --lib --tests -- --test-threads=4" ] \
     && [ -f "$state/test-db.log" ] \
     && [ "$(cat "$state/test-db.log")" = "$db_url" ] \
     && ! grep -q -- '--test-threads=1' "$state/argv.log"; then
    ok "CI-PREFLIGHT-AFFECTED.3 crate diff runs the affected closure non-serially under timeout against TEST_DATABASE_URL"
  else
    db_val="$(cat "$state/test-db.log" 2>/dev/null || true)"
    bad "CI-PREFLIGHT-AFFECTED.3 crate diff rc=$rc args='$test_line' db='$db_val' out=$(tr '\n' ' ' < "$out")"
  fi

  # Missing TEST_DATABASE_URL on a crate diff refuses instead of silently starting a container.
  rc=0
  (cd "$repo" && git checkout -q issue/code && env -u TEST_DATABASE_URL PATH="$fakebin:$PATH" FAKE_CARGO_STATE="$state" \
    bash scripts/ci/preflight-affected-tests.sh) > "$tmp/nodb.out" 2>&1 || rc=$?
  if [ "$rc" -ne 0 ] && grep -q 'TEST_DATABASE_URL is not set' "$tmp/nodb.out"; then
    ok "CI-PREFLIGHT-AFFECTED.3 missing TEST_DATABASE_URL refuses a crate diff"
  else
    bad "CI-PREFLIGHT-AFFECTED.3 missing TEST_DATABASE_URL rc=$rc out=$(tr '\n' ' ' < "$tmp/nodb.out")"
  fi

  # Failure and timeout propagate cleanly.
  rc=0
  (cd "$repo" && git checkout -q issue/code && PATH="$fakebin:$PATH" FAKE_CARGO_STATE="$state" FAKE_CARGO_RC=7 \
    TEST_DATABASE_URL="$db_url" \
    bash scripts/ci/preflight-affected-tests.sh) > "$tmp/red.out" 2>&1 || rc=$?
  if [ "$rc" -eq 7 ]; then
    ok "CI-PREFLIGHT-AFFECTED.3 cargo test failure propagates its exit code"
  else
    bad "CI-PREFLIGHT-AFFECTED.3 cargo test failure rc=$rc (want 7)"
  fi
  rc=0
  (cd "$repo" && git checkout -q issue/code && PATH="$fakebin:$PATH" FAKE_CARGO_STATE="$state" FAKE_CARGO_SLEEP=5 \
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
    TEST_DATABASE_URL="$db_url" \
    bash scripts/ci/preflight-affected-tests.sh) > "$out" 2>&1 || rc=$?
  if [ "$rc" -eq 101 ] \
     && grep -q 'could not compile' "$out" \
     && grep -q 'cargo test verdict: failed (rc=101)' "$out" \
     && ! grep -q 'TIMEOUT (not a compile/test verdict)' "$out" \
     && ! grep -q 'and were terminated' "$out"; then
    ok "PFAFF.2 cargo compile failure exits cargo's rc (101) with no timeout notice"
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
  # A generous wall timeout so CPU contention on a busy host cannot turn a correct parallel run
  # into a spurious timeout; timeout behaviour is covered by PFAFF.1 (sleep vs a 1 s budget).
  (cd "$repo35" && git checkout -q issue/broad && PATH="$fakebin:$PATH" FAKE_CARGO_STATE="$state35" \
    FAKE_CARGO_CPU_PER_PKG=0.5 \
    PREFLIGHT_TEST_TIMEOUT_SECONDS=120 PREFLIGHT_TEST_THREADS=4 \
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
  test_invocations="$(grep -c '^test ' "$state35/argv.log" 2>/dev/null || true)"
  test_lines="$(grep '^test ' "$state35/argv.log" 2>/dev/null || true)"
  if [ -n "$test_lines" ]; then
    bad_thread_lines="$(printf '%s\n' "$test_lines" | awk '$0 !~ /--test-threads=4$/ {n++} END {print n+0}')"
  else
    bad_thread_lines=999
  fi
  # Total thread and CPU budgets: the single invocation runs with 4 test threads (<= budget 4).
  # The fake cargo models CPU work divided by --test-threads: 35 packages x 0.5 s = 17.5 CPU-s
  # at 1 thread vs ~4.4 CPU-s at 4 threads. CPU seconds are the assertion because wall time
  # under host contention is not the contract; elapsed wall time is logged informationally.
  thread_budget_check="$(python3 -I - "$state35/invocations.log" <<'PY'
import sys

thread_budget = 4
cpu_budget = 8.0
try:
    with open(sys.argv[1], encoding="utf-8") as handle:
        rows = [line.split() for line in handle if len(line.split()) >= 5]
except OSError as exc:
    print(f"cannot read invocations: {exc}")
    raise SystemExit(0)
threads = [int(parts[3]) for parts in rows]
total = sum(threads)
cpus = [float(parts[4]) for parts in rows]
cpu_total = sum(cpus)
if (len(rows) == 1 and 1 <= total <= thread_budget and all(value >= 1 for value in threads)
        and 0.0 < cpu_total <= cpu_budget):
    print(f"OK total={total} budget={thread_budget} cpu={cpu_total:.2f}/{cpu_budget:.1f}")
else:
    print(
        f"invocations={len(rows)} threads={threads} total={total} budget={thread_budget} "
        f"cpu={cpu_total:.2f}/{cpu_budget:.1f}"
    )
PY
)"
  scenario_id="PFAFF.3"
  [ "$only" = "LGFIX.1" ] && scenario_id="LGFIX.1"
  if [ "$broad_rc" -eq 0 ] \
     && [ "$markers" -eq 35 ] \
     && [ "${test_invocations:-0}" -eq 1 ] \
     && [ "$bad_thread_lines" -eq 0 ] \
     && [[ "$thread_budget_check" == OK* ]]; then
    ok "$scenario_id 35-package affected set runs in one --test-threads=4 invocation, every package runs, rc=0 (elapsed=${broad_elapsed}s logged) ($thread_budget_check)"
  else
    bad "$scenario_id rc=$broad_rc elapsed=${broad_elapsed}s markers=$markers test_invocations=${test_invocations:-0} bad_thread_lines=${bad_thread_lines:-?} thread_budget='$thread_budget_check' out=$(tr '\n' ' ' < "$out")"
  fi
fi

if runs PFAFF.4; then
  out="$tmp/pfaff4.out"
  run_broad "$out"
  if [ "$broad_rc" -eq 0 ] \
     && grep -q 'affected package count: 35' "$out" \
     && grep -q 'parallel bound: single cargo invocation' "$out" \
     && grep -q -- '--test-threads=4' "$out" \
     && grep -q 'thread budget=4' "$out"; then
    ok "PFAFF.4 output names the affected package count (35), the parallel bound (single invocation, --test-threads=4) and the thread budget (4)"
  else
    bad "PFAFF.4 rc=$broad_rc out=$(tr '\n' ' ' < "$out")"
  fi
fi

echo "preflight_affected_tests: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
