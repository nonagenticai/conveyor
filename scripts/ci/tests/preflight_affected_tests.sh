#!/usr/bin/env bash
# Offline fixture for .github/workflows/preflight.yml and scripts/ci/preflight-affected-tests.sh:
# pins the ci-workflows rust-preflight SHA + lint/compile-only wiring (#3332), and drives the affected-test
# script with a fake cargo in throwaway git repositories (no compile, no network, no database).
#
# @verify=CI-PREFLIGHT-AFFECTED.1 preflight pins the merged rust-preflight SHA and runs lint/compile only (no test_after_lint)
# @verify=CI-PREFLIGHT-AFFECTED.2 docs/scripts-only diffs exit 0 without invoking cargo
# @verify=CI-PREFLIGHT-AFFECTED.3 crate diffs run their affected packages in parallel under a timeout
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"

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
  printf '%s' "$out"
}

gaps="$(pin_gaps "$WF")"
if [ -z "$gaps" ]; then
  ok "CI-PREFLIGHT-AFFECTED.1 preflight pins ${NEW_SHA} and keeps the 75-minute lint/compile budget with no test_after_lint phase"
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
if [ -n "${FAKE_CARGO_SLEEP:-}" ]; then
  sleep "$FAKE_CARGO_SLEEP"
fi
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
)

run_script() { # <state-dir> <extra env...> -- <script args...>
  : > "$1/argv.log"
  shift
  env PATH="$fakebin:$PATH" FAKE_CARGO_STATE="$state" "$@"
}

# Docs/scripts-only diff: exits 0 fast with no cargo invocation and no TEST_DATABASE_URL.
(
  cd "$repo"
  git checkout -qb issue/docs main
  mkdir -p docs scripts/ci
  echo "docs" > docs/note.md
  echo "#!/usr/bin/env bash" > scripts/ci/helper.sh
  git add -A
  git commit -qm "docs and scripts only"
)
out="$tmp/docs.out"
rc=0
(cd "$repo" && env -u TEST_DATABASE_URL PATH="$fakebin:$PATH" FAKE_CARGO_STATE="$state" \
  bash scripts/ci/preflight-affected-tests.sh) > "$out" 2>&1 || rc=$?
if [ "$rc" -eq 0 ] && [ ! -s "$state/argv.log" ] && grep -q 'docs/scripts-only diff' "$out"; then
  ok "CI-PREFLIGHT-AFFECTED.2 docs/scripts-only diff exits 0 fast without invoking cargo or needing TEST_DATABASE_URL"
else
  bad "CI-PREFLIGHT-AFFECTED.2 docs/scripts-only diff rc=$rc cargo_invoked=$(wc -l < "$state/argv.log") out=$(tr '\n' ' ' < "$out")"
fi

# Crate change: affected closure (foo + dependent bar) runs non-serial with the database URL.
(
  cd "$repo"
  git checkout -qb issue/code main
  echo 'pub fn changed() {}' >> crates/foo/src/lib.rs
  git add -A
  git commit -qm "change foo"
)
out="$tmp/code.out"
rc=0
(cd "$repo" && PATH="$fakebin:$PATH" FAKE_CARGO_STATE="$state" \
  TEST_DATABASE_URL="postgres://postgres:postgres@127.0.0.1:5432/postgres" \
  bash scripts/ci/preflight-affected-tests.sh) > "$out" 2>&1 || rc=$?
test_line="$(grep '^test ' "$state/argv.log" || true)"
if [ "$rc" -eq 0 ] \
   && [ "$(grep -c '^metadata ' "$state/argv.log")" -ge 1 ] \
   && [ "$test_line" = "test --locked -p conveyor-bar -p conveyor-foo --lib --tests -- --test-threads=4" ] \
   && [ -f "$state/test-db.log" ] \
   && [ "$(cat "$state/test-db.log")" = "postgres://postgres:postgres@127.0.0.1:5432/postgres" ] \
   && ! grep -q -- '--test-threads=1' "$state/argv.log"; then
  ok "CI-PREFLIGHT-AFFECTED.3 crate diff runs the affected closure non-serially under timeout against TEST_DATABASE_URL"
else
  db_val="$(cat "$state/test-db.log" 2>/dev/null || true)"
  bad "CI-PREFLIGHT-AFFECTED.3 crate diff rc=$rc args='$test_line' db='$db_val' out=$(tr '\n' ' ' < "$out")"
fi

# Missing TEST_DATABASE_URL on a crate diff refuses instead of silently starting a container.
rc=0
(cd "$repo" && env -u TEST_DATABASE_URL PATH="$fakebin:$PATH" FAKE_CARGO_STATE="$state" \
  bash scripts/ci/preflight-affected-tests.sh) > "$tmp/nodb.out" 2>&1 || rc=$?
if [ "$rc" -ne 0 ] && grep -q 'TEST_DATABASE_URL is not set' "$tmp/nodb.out"; then
  ok "CI-PREFLIGHT-AFFECTED.3 missing TEST_DATABASE_URL refuses a crate diff"
else
  bad "CI-PREFLIGHT-AFFECTED.3 missing TEST_DATABASE_URL rc=$rc out=$(tr '\n' ' ' < "$tmp/nodb.out")"
fi

# Failure and timeout propagate cleanly.
rc=0
(cd "$repo" && PATH="$fakebin:$PATH" FAKE_CARGO_STATE="$state" FAKE_CARGO_RC=7 \
  TEST_DATABASE_URL="postgres://postgres:postgres@127.0.0.1:5432/postgres" \
  bash scripts/ci/preflight-affected-tests.sh) > "$tmp/red.out" 2>&1 || rc=$?
if [ "$rc" -eq 7 ]; then
  ok "CI-PREFLIGHT-AFFECTED.3 cargo test failure propagates its exit code"
else
  bad "CI-PREFLIGHT-AFFECTED.3 cargo test failure rc=$rc (want 7)"
fi
rc=0
(cd "$repo" && PATH="$fakebin:$PATH" FAKE_CARGO_STATE="$state" FAKE_CARGO_SLEEP=5 \
  PREFLIGHT_TEST_TIMEOUT_SECONDS=1 \
  TEST_DATABASE_URL="postgres://postgres:postgres@127.0.0.1:5432/postgres" \
  bash scripts/ci/preflight-affected-tests.sh) > "$tmp/timeout.out" 2>&1 || rc=$?
if [ "$rc" -eq 124 ] && grep -q 'exceeded 1s and were terminated' "$tmp/timeout.out"; then
  ok "CI-PREFLIGHT-AFFECTED.3 bounded timeout terminates the test run cleanly (rc 124)"
else
  bad "CI-PREFLIGHT-AFFECTED.3 timeout rc=$rc out=$(tr '\n' ' ' < "$tmp/timeout.out")"
fi

echo "preflight_affected_tests: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
