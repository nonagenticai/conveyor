#!/usr/bin/env bash
# Offline shape test for scripts/ci/preflight-affected-tests.sh:
#   - an infrastructure timeout is reported as TIMEOUT (not a compile/test verdict), not as
#     FAILED, and exits 124;
#   - CI-parity CARGO_PROFILE_*_DEBUG defaults are exported by the preflight script and both
#     local gates (gate-affected.sh, gate.sh), preserving a caller-supplied value;
#   - ensure_media_tools installs ffmpeg only for media-affected packages when missing;
#   - the timeout handler and the end-to-end timeout path print the distinct line and keep rc 124.
# No compile, no network, no database.
#
# @verify=GATEFIX.7.1 — a preflight timeout is reported as TIMEOUT, not a verdict
# @verify=GATEFIX.7.2 — ffmpeg is installed for media-affected packages when missing
# @verify=GATEFIX.7.3 — local gate and preflight builds default to CI's debug-off profile
#
# Usage: bash scripts/ci/tests/preflight_timeout_shape.sh [GATEFIX.7.1|GATEFIX.7.2|GATEFIX.7.3]
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"

WANT="${1:-}"
case "$WANT" in
  ""|GATEFIX.7.1|GATEFIX.7.2|GATEFIX.7.3) ;;
  *) echo "preflight_timeout_shape: unknown argument: $WANT" >&2; exit 2 ;;
esac
want() { [ -z "$WANT" ] || [ "$WANT" = "$1" ]; }

SCRIPT=scripts/ci/preflight-affected-tests.sh
pass=0
fail=0
ok() { pass=$((pass + 1)); echo "ok: $1"; }
bad() { fail=$((fail + 1)); echo "FAIL: $1"; }

# 1. Syntax.
if bash -n "$SCRIPT"; then
  ok "preflight-affected-tests.sh passes bash -n"
else
  bad "preflight-affected-tests.sh fails bash -n"
fi
for f in scripts/ci/gate-affected.sh scripts/ci/gate.sh; do
  if bash -n "$f"; then
    ok "$f passes bash -n"
  else
    bad "$f fails bash -n"
  fi
done

tmp="$(mktemp -d "${TMPDIR:-/tmp}/preflight-timeout-shape.XXXXXX")"
cleanup() { cd /; rm -rf "$tmp"; }
trap cleanup EXIT
BASH_BIN="$(command -v bash)"

if want GATEFIX.7.1; then
pre71="$fail"
# 2. Static shape: the distinct TIMEOUT line exists; the old FAILED timeout wording is gone.
if grep -qF 'preflight-affected-tests: TIMEOUT (not a compile/test verdict): affected tests exceeded %ss and were terminated (rc=124, affected_packages=%s, split_bound=%s)' "$SCRIPT"; then
  ok "script prints the distinct TIMEOUT (not a compile/test verdict) line"
else
  bad "script lacks the TIMEOUT (not a compile/test verdict) message"
fi
if grep -qF 'FAILED — affected tests exceeded' "$SCRIPT"; then
  bad "script still reuses the old FAILED timeout wording"
else
  ok "old FAILED — affected tests exceeded wording is gone"
fi

# 3. The extracted timeout handler reports the timeout verdict naming timeout/rc/packages.
handler="$(sed -n '/^timeout_notice() {/,/^}/p' "$SCRIPT")"
if [ -z "$handler" ]; then
  bad "could not extract timeout_notice from $SCRIPT"
else
  out="$(TIMEOUT_SECONDS=3600 COUNT=7 "$BASH_BIN" -c "$handler"'
timeout_notice none' 2>&1)" || true
  expected='preflight-affected-tests: TIMEOUT (not a compile/test verdict): affected tests exceeded 3600s and were terminated (rc=124, affected_packages=7, split_bound=none)'
  if [ "$out" = "$expected" ]; then
    ok "timeout_notice prints the exact TIMEOUT (not a compile/test verdict) line"
  else
    bad "timeout_notice out=$out"
  fi
fi
fi

if want GATEFIX.7.2; then
pre72="$fail"
# 4. ensure_media_tools: installs on apt runners for conveyor-media, skips non-media packages,
#    and warns (but does not fail) when tools are still missing.
if grep -qF 'conveyor-media' "$SCRIPT" \
   && grep -qF 'apt-get install -y -qq ffmpeg' "$SCRIPT"; then
  ok "media package predicate and apt ffmpeg install are present"
else
  bad "ensure_media_tools shape is missing"
fi
media_fn="$(sed -n '/^ensure_media_tools() {/,/^}/p' "$SCRIPT")"
fakebin="$tmp/fakebin"
emptybin="$tmp/emptybin"
failbin="$tmp/failbin"
mkdir -p "$fakebin" "$emptybin" "$failbin"
cat > "$fakebin/sudo" <<'SH'
#!/bin/bash
printf 'sudo %s\n' "$*" >> "${MEDIA_TOOL_LOG:?}"
exit 0
SH
cat > "$fakebin/env" <<'SH'
#!/bin/bash
printf 'env %s\n' "$*" >> "${MEDIA_TOOL_LOG:?}"
exit 0
SH
cat > "$fakebin/id" <<'SH'
#!/bin/bash
echo 1000
SH
cat > "$fakebin/apt-get" <<'SH'
#!/bin/bash
printf 'apt-get %s\n' "$*" >> "${MEDIA_TOOL_LOG:?}"
exit 0
SH
chmod +x "$fakebin/sudo" "$fakebin/env" "$fakebin/id" "$fakebin/apt-get"
cat > "$failbin/sudo" <<'SH'
#!/bin/bash
printf 'sudo %s\n' "$*" >> "${MEDIA_TOOL_LOG:?}"
exit 1
SH
cat > "$failbin/env" <<'SH'
#!/bin/bash
printf 'env %s\n' "$*" >> "${MEDIA_TOOL_LOG:?}"
exit 1
SH
cat > "$failbin/id" <<'SH'
#!/bin/bash
echo 1000
SH
cat > "$failbin/apt-get" <<'SH'
#!/bin/bash
printf 'apt-get %s\n' "$*" >> "${MEDIA_TOOL_LOG:?}"
exit 1
SH
chmod +x "$failbin/sudo" "$failbin/env" "$failbin/id" "$failbin/apt-get"
log="$tmp/media.log"
: > "$log"
out="$(PATH="$fakebin" MEDIA_TOOL_LOG="$log" PACKAGES="conveyor-media conveyor-foo" \
  "$BASH_BIN" -c "$media_fn"'
ensure_media_tools' 2>&1)" || {
  bad "ensure_media_tools failed for conveyor-media on an apt runner"
  out=""
}
if grep -qF 'apt-get update -qq' "$log" \
   && grep -qF 'apt-get install -y -qq ffmpeg' "$log"; then
  ok "ensure_media_tools installs ffmpeg when conveyor-media is affected and ffmpeg is absent"
else
  bad "ensure_media_tools did not install ffmpeg: log=$(tr '\n' ' ' < "$log") out=$out"
fi
: > "$log"
PATH="$fakebin" MEDIA_TOOL_LOG="$log" PACKAGES="conveyor-foo" \
  "$BASH_BIN" -c "$media_fn"'
ensure_media_tools' >/dev/null 2>&1 || true
if [ ! -s "$log" ]; then
  ok "ensure_media_tools does nothing for non-media packages"
else
  bad "ensure_media_tools installed tools for a non-media package: $(tr '\n' ' ' < "$log")"
fi
rc=0
out="$(PATH="$emptybin" PACKAGES="conveyor-media" "$BASH_BIN" -c "$media_fn"'
ensure_media_tools' 2>&1)" || rc=$?
if [ "$rc" -eq 0 ] && printf '%s' "$out" | grep -q 'WARNING:.*still missing'; then
  ok "ensure_media_tools warns without failing when tools are still missing"
else
  bad "ensure_media_tools missing-tools rc=$rc out=$out"
fi
rc=0
out="$(PATH="$failbin" MEDIA_TOOL_LOG="$log" PACKAGES="conveyor-media" "$BASH_BIN" -c "$media_fn"'
ensure_media_tools' 2>&1)" || rc=$?
if [ "$rc" -eq 0 ] && printf '%s' "$out" | grep -q 'WARNING:.*still missing'; then
  ok "ensure_media_tools warns without failing when the ffmpeg install fails"
else
  bad "ensure_media_tools failed-install rc=$rc out=$out"
fi
if [ "$fail" = "$pre72" ]; then
  echo "ok: GATEFIX.7.2 ffmpeg is installed for media-affected packages when missing and only warns when tools remain missing or the install fails; non-media packages install nothing"
else
  echo "FAIL: GATEFIX.7.2 ensure_media_tools behaviour does not match the scenario"
fi
fi

# ── shared end-to-end fixture for the timeout and debug-profile scenarios ───────────────────
repo="$tmp/repo"
state="$tmp/state"
mkdir -p "$repo/scripts/ci" "$repo/crates/foo/src" "$state" "$tmp/e2ebin"
cp scripts/ci/preflight-affected-tests.sh scripts/ci/affected.sh scripts/ci/affected.py "$repo/scripts/ci/"
chmod +x "$repo/scripts/ci/preflight-affected-tests.sh" "$repo/scripts/ci/affected.sh"
python3 - "$repo" > "$state/metadata.json" <<'PY'
import json, os, sys
repo = os.path.realpath(sys.argv[1])
print(json.dumps({"packages": [{
    "name": "conveyor-foo",
    "manifest_path": os.path.join(repo, "crates", "foo", "Cargo.toml"),
    "dependencies": [],
}]}))
PY
cat > "$tmp/e2ebin/cargo" <<'SH'
#!/bin/bash
if [ "${1:-}" = "metadata" ]; then
  cat "${FAKE_CARGO_STATE:?}/metadata.json"
  exit 0
fi
printf '%s\n' "$*" >> "${FAKE_CARGO_STATE:?}/argv.log"
printf 'dev=%s test=%s\n' "${CARGO_PROFILE_DEV_DEBUG:-unset}" "${CARGO_PROFILE_TEST_DEBUG:-unset}" \
  >> "${FAKE_CARGO_STATE:?}/profile.log"
exit "${FAKE_CARGO_RC:-0}"
SH
cat > "$tmp/e2ebin/timeout" <<'SH'
#!/bin/bash
printf '%s\n' "$*" >> "${FAKE_TIMEOUT_LOG:?}"
while [ "$#" -gt 0 ] && [ "$1" != "cargo" ]; do shift; done
if [ "${FAKE_TIMEOUT_RUN_CARGO:-0}" = "1" ] && [ "$#" -gt 0 ]; then
  "$@" || true
fi
exit "${FAKE_TIMEOUT_RC:-124}"
SH
chmod +x "$tmp/e2ebin/cargo" "$tmp/e2ebin/timeout"
(
  cd "$repo"
  git init -q
  git config user.email fixture@example.invalid
  git config user.name fixture
  git config commit.gpgsign false
  printf '[package]\nname = "conveyor-foo"\nversion = "0.0.0"\nedition = "2021"\n' > crates/foo/Cargo.toml
  echo 'pub fn x() {}' > crates/foo/src/lib.rs
  git add -A
  git commit -qm main
  git branch -M main
  git update-ref refs/remotes/origin/main refs/heads/main
  git checkout -qb issue/shape main
  echo 'pub fn changed() {}' >> crates/foo/src/lib.rs
  git add -A
  git commit -qm change
)

if want GATEFIX.7.1; then
# 5a. End-to-end with a fake timeout stub returning 124: rc 124, TIMEOUT line, no FAILED line.
rc=0
(cd "$repo" && PATH="$tmp/e2ebin:$PATH" FAKE_CARGO_STATE="$state" FAKE_TIMEOUT_LOG="$state/timeout.log" \
  FAKE_TIMEOUT_RC=124 FAKE_TIMEOUT_RUN_CARGO=1 PREFLIGHT_TEST_TIMEOUT_SECONDS=3600 \
  TEST_DATABASE_URL="postgres://postgres:postgres@127.0.0.1:5432/postgres" \
  bash scripts/ci/preflight-affected-tests.sh) > "$tmp/e2e.out" 2>&1 || rc=$?
if [ "$rc" -eq 124 ] \
   && grep -qF 'TIMEOUT (not a compile/test verdict): affected tests exceeded 3600s and were terminated (rc=124, affected_packages=1, split_bound=none)' "$tmp/e2e.out" \
   && ! grep -qF 'FAILED' "$tmp/e2e.out"; then
  ok "end-to-end timeout via fake timeout(124) prints TIMEOUT (not a compile/test verdict) and exits 124"
else
  bad "end-to-end timeout rc=$rc out=$(tr '\n' ' ' < "$tmp/e2e.out")"
fi

# 5b. rc 137 (SIGKILL after --kill-after) reports the same timeout verdict and exits 124.
rc=0
(cd "$repo" && PATH="$tmp/e2ebin:$PATH" FAKE_CARGO_STATE="$state" FAKE_TIMEOUT_LOG="$state/timeout.log" \
  FAKE_TIMEOUT_RC=137 FAKE_TIMEOUT_RUN_CARGO=0 PREFLIGHT_TEST_TIMEOUT_SECONDS=3600 \
  TEST_DATABASE_URL="postgres://postgres:postgres@127.0.0.1:5432/postgres" \
  bash scripts/ci/preflight-affected-tests.sh) > "$tmp/e2e137.out" 2>&1 || rc=$?
if [ "$rc" -eq 124 ] \
   && grep -qF 'TIMEOUT (not a compile/test verdict): affected tests exceeded 3600s and were terminated (rc=124, affected_packages=1, split_bound=none)' "$tmp/e2e137.out" \
   && ! grep -qF 'FAILED' "$tmp/e2e137.out"; then
  ok "end-to-end timeout (rc 137) prints TIMEOUT (not a compile/test verdict) and exits 124"
else
  bad "end-to-end timeout 137 rc=$rc out=$(tr '\n' ' ' < "$tmp/e2e137.out")"
fi

# 5c. A normal non-zero test exit is not labelled TIMEOUT (it is a failed verdict).
rc=0
(cd "$repo" && PATH="$tmp/e2ebin:$PATH" FAKE_CARGO_STATE="$state" FAKE_TIMEOUT_LOG="$state/timeout.log" \
  FAKE_TIMEOUT_RC=7 FAKE_TIMEOUT_RUN_CARGO=0 PREFLIGHT_TEST_TIMEOUT_SECONDS=3600 \
  TEST_DATABASE_URL="postgres://postgres:postgres@127.0.0.1:5432/postgres" \
  bash scripts/ci/preflight-affected-tests.sh) > "$tmp/red.out" 2>&1 || rc=$?
if [ "$rc" -eq 7 ] \
   && ! grep -qF 'TIMEOUT (not a compile/test verdict)' "$tmp/red.out" \
   && grep -qF 'cargo test verdict: failed (rc=7)' "$tmp/red.out"; then
  ok "normal non-zero test exit stays a plain non-zero exit (rc 7, no TIMEOUT line)"
else
  bad "normal test failure rc=$rc out=$(tr '\n' ' ' < "$tmp/red.out")"
fi
if [ "$fail" = "$pre71" ]; then
  echo "ok: GATEFIX.7.1 a preflight timeout is reported as TIMEOUT (not a compile/test verdict) with the timeout value and exits 124; a normal non-zero test exit stays a plain non-zero exit without a TIMEOUT line"
else
  echo "FAIL: GATEFIX.7.1 preflight timeout reporting does not match the scenario"
fi
fi

if want GATEFIX.7.3; then
pre73="$fail"
# 6. The CI-parity debug-off defaults exist in all three build routes.
if grep -qF 'export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"' "$SCRIPT" \
   && grep -qF 'export CARGO_PROFILE_TEST_DEBUG="${CARGO_PROFILE_TEST_DEBUG:-0}"' "$SCRIPT"; then
  ok "CI-parity CARGO_PROFILE_DEV_DEBUG/CARGO_PROFILE_TEST_DEBUG defaults are exported by preflight-affected-tests.sh"
else
  bad "CI-parity CARGO_PROFILE_*_DEBUG defaults are missing from preflight-affected-tests.sh"
fi

profile_output() { # <file> [env assignments...]
  local file="$1"; shift
  local lines script
  lines="$(grep -E '^export CARGO_PROFILE_(DEV|TEST)_DEBUG=' "$file" || true)"
  if [ -z "$lines" ]; then
    return 1
  fi
  script="$lines"$'\n''printf "%s %s\n" "${CARGO_PROFILE_DEV_DEBUG:-}" "${CARGO_PROFILE_TEST_DEBUG:-}"'
  env -u CARGO_PROFILE_DEV_DEBUG -u CARGO_PROFILE_TEST_DEBUG "$@" "$BASH_BIN" -c "$script"
}

for route in scripts/ci/preflight-affected-tests.sh scripts/ci/gate-affected.sh scripts/ci/gate.sh; do
  if [ "$(profile_output "$route" 2>/dev/null || true)" = "0 0" ]; then
    ok "$route defaults CARGO_PROFILE_DEV_DEBUG=0 and CARGO_PROFILE_TEST_DEBUG=0"
  else
    bad "$route does not default both CARGO_PROFILE_*_DEBUG variables to 0"
  fi
  if [ "$(profile_output "$route" CARGO_PROFILE_DEV_DEBUG=2 CARGO_PROFILE_TEST_DEBUG=1 2>/dev/null || true)" = "2 1" ]; then
    ok "$route preserves a caller-supplied non-zero CARGO_PROFILE_*_DEBUG value"
  else
    bad "$route overrode a caller-supplied non-zero CARGO_PROFILE_*_DEBUG value"
  fi
done

# 6b. The compile the preflight route runs sees the debug-off defaults.
: > "$state/profile.log"
rc=0
(cd "$repo" && PATH="$tmp/e2ebin:$PATH" FAKE_CARGO_STATE="$state" FAKE_TIMEOUT_LOG="$state/timeout.log" \
  FAKE_TIMEOUT_RC=0 FAKE_TIMEOUT_RUN_CARGO=1 \
  TEST_DATABASE_URL="postgres://postgres:postgres@127.0.0.1:5432/postgres" \
  bash scripts/ci/preflight-affected-tests.sh) > "$tmp/profile.out" 2>&1 || rc=$?
if [ "$(cat "$state/profile.log" 2>/dev/null || true)" = "dev=0 test=0" ]; then
  ok "cargo test sees CARGO_PROFILE_DEV_DEBUG=0 and CARGO_PROFILE_TEST_DEBUG=0 by default"
else
  bad "profile defaults not exported: $(cat "$state/profile.log" 2>/dev/null || true) (rc=$rc)"
fi
if [ "$fail" = "$pre73" ]; then
  echo "ok: GATEFIX.7.3 preflight-affected-tests.sh, gate-affected.sh and gate.sh default CARGO_PROFILE_DEV_DEBUG=0 and CARGO_PROFILE_TEST_DEBUG=0 and export them to the compile, preserving a caller-supplied non-zero value"
else
  echo "FAIL: GATEFIX.7.3 debug-off profile defaults do not match the scenario"
fi
fi

echo "preflight_timeout_shape: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
