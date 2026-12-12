#!/usr/bin/env bash
# Acceptance (#2101): @verify=RIVER.2
# Tests for scripts/ci/apt-install.sh. Runnable on macOS with no root:
# apt-get and dpkg-query are stubbed on a temporary PATH.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
SCRIPT="$ROOT/scripts/ci/apt-install.sh"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/bin"

cat >"$work/bin/apt-get" <<'STUB'
#!/usr/bin/env bash
printf 'apt-get %s\n' "$*" >>"$STUB_LOG"
# The script passes -o options first, so find the subcommand, not $1.
sub=""
for a in "$@"; do
  case "$a" in update | install) sub="$a"; break ;; esac
done
case "$sub" in
  update)
    n=0
    if [ -f "$STUB_COUNTER" ]; then n="$(cat "$STUB_COUNTER")"; fi
    n=$((n + 1))
    printf '%s' "$n" >"$STUB_COUNTER"
    if [ "$n" -le "${STUB_UPDATE_FAILS:-0}" ]; then
      printf '%s\n' "${STUB_UPDATE_MSG:-E: Could not get lock /var/lib/dpkg/lock-frontend}" >&2
      exit 100
    fi
    exit 0 ;;
  install)
    if [ "${STUB_INSTALL_FAILS:-0}" -ge 1 ]; then
      printf '%s\n' "${STUB_INSTALL_MSG:-E: Unable to locate package pandoc}" >&2
      exit 100
    fi
    exit 0 ;;
esac
exit 0
STUB

cat >"$work/bin/dpkg-query" <<'STUB'
#!/usr/bin/env bash
printf 'dpkg-query %s\n' "$*" >>"$STUB_LOG"
pkg=""
for p; do pkg="$p"; done
case " ${STUB_INSTALLED:-} " in
  *" $pkg "*)
    printf 'install ok installed'
    exit 0 ;;
esac
printf 'dpkg-query: no packages found matching %s\n' "$pkg" >&2
exit 1
STUB
chmod +x "$work/bin/apt-get" "$work/bin/dpkg-query"

# A stub `sudo` that records the call and then execs its arguments, so the script's real
# `sudo -n apt-get …` path is exercised (run 48576713486 failed with EACCES on the apt lock because
# the call had no privilege prefix). It drops the `-n` it is given, so the stub `apt-get` runs.
cat >"$work/bin/sudo" <<'STUB'
#!/usr/bin/env bash
printf 'sudo %s\n' "$*" >>"$STUB_LOG"
[ "${1:-}" = "-n" ] && shift
exec "$@"
STUB
chmod +x "$work/bin/sudo"

fails=0
pass() { echo "PASS $1"; }
fail() { echo "FAIL $1"; fails=$((fails + 1)); }

reset() {
  : >"$work/calls.log"
  rm -f "$work/counter"
  unset STUB_UPDATE_FAILS STUB_UPDATE_MSG STUB_INSTALL_FAILS STUB_INSTALL_MSG STUB_INSTALLED
}

# Run the script with the stub PATH. Scenario env vars are set as prefix
# assignments on the call (e.g. `STUB_UPDATE_FAILS=1 run`); a prefix assignment
# on a shell function is not exported, so export them here.
run() {
  export PATH="$work/bin:$PATH"
  export STUB_LOG="$work/calls.log" STUB_COUNTER="$work/counter" APT_INSTALL_BACKOFF="0 0"
  export STUB_UPDATE_FAILS STUB_UPDATE_MSG STUB_INSTALL_FAILS STUB_INSTALL_MSG STUB_INSTALLED
  export APT_SOURCES_DIR
  bash "$SCRIPT" pandoc
}

# Every recorded apt-get call must carry both -o options.
check_opts() {
  local label="$1" n=0 bad=0 line
  while IFS= read -r line; do
    case "$line" in
      apt-get\ *)
        n=$((n + 1))
        case "$line" in *"-o DPkg::Lock::Timeout=180"*) ;; *) bad=1 ;; esac
        case "$line" in *"-o Acquire::Retries=3"*) ;; *) bad=1 ;; esac ;;
    esac
  done <"$work/calls.log"
  if [ "$n" -gt 0 ] && [ "$bad" -eq 0 ]; then
    pass "$label: both -o options on all $n apt-get calls"
  else
    fail "$label: -o options missing or no apt-get call (calls=$n bad=$bad)"
  fi
}

# (a) package already installed -> no apt calls, exit 0.
reset
out="$(STUB_INSTALLED="pandoc" run)"; rc=$?
[ "$rc" -eq 0 ] && pass "already-installed: exit 0" || fail "already-installed: exit $rc (want 0)"
if grep -q '^apt-get ' "$work/calls.log" 2>/dev/null; then
  fail "already-installed: apt was invoked"
else
  pass "already-installed: no apt calls"
fi

# (b) first update loses the lock, then succeeds -> exit 0.
reset
out="$(STUB_UPDATE_FAILS=1 run 2>&1)"; rc=$?
[ "$rc" -eq 0 ] && pass "lock-then-success: exit 0" || fail "lock-then-success: exit $rc (want 0)"
updates="$(grep -c '^apt-get .* update$' "$work/calls.log" 2>/dev/null || true)"
[ "${updates:-0}" -eq 2 ] && pass "lock-then-success: two update attempts" \
  || fail "lock-then-success: update attempts=${updates:-0} (want 2)"
check_opts "lock-then-success"
if grep -q '^sudo -n apt-get ' "$work/calls.log"; then
  pass "lock-then-success: apt ran under sudo -n"
else
  fail "lock-then-success: no 'sudo -n' prefix (run 48576713486 EACCES on the apt lock)"
fi

# (c) three failures with a lock error -> non-zero, stdout has INFRA-CLASS lock.
reset
out="$(STUB_UPDATE_FAILS=999 run 2>/dev/null)"; rc=$?
[ "$rc" -ne 0 ] && pass "three-failures: non-zero exit" || fail "three-failures: exit 0 (want non-zero)"
if printf '%s\n' "$out" | grep -qx 'INFRA-CLASS: apt lock'; then
  pass "three-failures: stdout 'INFRA-CLASS: apt lock'"
else
  fail "three-failures: stdout was: $out"
fi
check_opts "three-failures"

# (d) three generic failures -> INFRA-CLASS other.
reset
out="$(STUB_INSTALL_FAILS=999 STUB_INSTALL_MSG='E: something exploded' run 2>/dev/null)"; rc=$?
[ "$rc" -ne 0 ] && pass "generic-failure: non-zero exit" || fail "generic-failure: exit 0 (want non-zero)"
if printf '%s\n' "$out" | grep -qx 'INFRA-CLASS: apt other'; then
  pass "generic-failure: stdout 'INFRA-CLASS: apt other'"
else
  fail "generic-failure: stdout was: $out"
fi

# (f) a 403 from the runner's packages.microsoft.com feed is dropped, and the retry installs.
# Measured in runs 48750403967 and 48828619481: apt-get update aborts on that feed even though
# the package comes from the distro mirrors.
reset
mkdir -p "$work/sources.list.d"
: >"$work/sources.list.d/microsoft-prod.list"
APT_SOURCES_DIR="$work/sources.list.d"
out="$(STUB_UPDATE_FAILS=1 \
  STUB_UPDATE_MSG='E: Failed to fetch https://packages.microsoft.com/ubuntu/26.04/prod/dists/resolute/InRelease  403  Forbidden' \
  run 2>/dev/null)"; rc=$?
unset APT_SOURCES_DIR
[ "$rc" -eq 0 ] && pass "microsoft-feed: exit 0 after the feed is dropped" \
  || fail "microsoft-feed: exit $rc (want 0)"
[ ! -e "$work/sources.list.d/microsoft-prod.list" ] \
  && pass "microsoft-feed: the broken feed was removed" \
  || fail "microsoft-feed: the broken feed survived"

# (e) no arguments -> refuses, non-zero.
PATH="$work/bin:$PATH" STUB_LOG="$work/calls.log" bash "$SCRIPT" >/dev/null 2>&1
rc=$?
[ "$rc" -ne 0 ] && pass "no-args: non-zero exit" || fail "no-args: exit 0 (want non-zero)"

if [ "$fails" -ne 0 ]; then
  echo "$fails test(s) FAILED"
  exit 1
fi
echo "all apt-install tests passed"
