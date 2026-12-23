#!/usr/bin/env bash
# #1364 (retiring #1318's group tolerance): the v2 gap ledger is a build output, not a branch
# artefact. The checker derives it from the materialised pack at check time, so no merge group,
# no push and no branch can carry a stale hash row into the queue.
#
# This test proves the acceptance scenarios without a 104 MB pack copy:
#   P1.1  a fresh checkout with no ledger builds the ledger and passes
#   P1.2  a tree that tracks the path is refused by the guard (seeded-index self-test, both ways)
#   P1.3  a stale written ledger at the default path cannot affect the bare check
#   P2.1  two `--build --ledger` outputs of the same pack are byte-identical
#   P2.2  a zero-open ledger's self-test still exercises a ledger control (CA.2)
#
# @verify=GATEFIX.6.1 — gap_ledger test resolves a working python3 instead of a broken homebrew symlink
#
# Run: bash scripts/ci/tests/gap_ledger_group_test.sh [GATEFIX.6.1]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

WANT="${1:-}"
case "$WANT" in
  ""|GATEFIX.6.1) ;;
  *) echo "gap_ledger_group_test: unknown argument: $WANT" >&2; exit 2 ;;
esac

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

pass=0
fail=0
ok() { pass=$((pass + 1)); echo "ok: $1"; }
bad() { fail=$((fail + 1)); echo "FAIL: $1"; }

# GATEFIX.6.1: exercise the interpreter-resolution block above against a fake root where
# /opt/homebrew/bin/python3 is a dangling symlink and /usr/bin/python3 is a working Python 3.11+.
# The block is extracted from this script and its absolute candidate paths are rewritten under
# the fake root, exactly as the gate_remote_env fixture rewrites gate_init_env.
resolver_ok=1
pyroot="$tmp/pyroot"
BASH_BIN="$(command -v bash)"
mkdir -p "$pyroot/opt/homebrew/bin" "$pyroot/usr/local/bin" "$pyroot/usr/bin"
pyblock="$tmp/pyresolve-block.sh"
sed -n '/^PY=""$/,/^done$/p' "${BASH_SOURCE[0]}" > "$pyblock"
if [ ! -s "$pyblock" ]; then
  bad "GATEFIX.6.1 could not extract the interpreter-resolution block"
  resolver_ok=0
else
  sed -e "s#/opt/homebrew/bin#$pyroot/opt/homebrew/bin#g" \
      -e "s#/usr/local/bin#$pyroot/usr/local/bin#g" \
      -e "s#/usr/bin#$pyroot/usr/bin#g" "$pyblock" > "$tmp/pyresolve.sh"
  cat > "$tmp/pyprobe.sh" <<'PROBE'
#!/usr/bin/env bash
set -uo pipefail
. "$1"
printf 'PY=%s\n' "${PY:-}"
printf 'TRIED=%s\n' "${tried:-}"
PROBE
  cat > "$pyroot/usr/bin/python3" <<'STUB'
#!/bin/sh
exit 0
STUB
  chmod +x "$pyroot/usr/bin/python3"
  # (a) dangling /opt/homebrew/bin/python3 symlink; working /usr/bin/python3 (3.11+) is chosen.
  ln -s "$pyroot/does-not-exist-python" "$pyroot/opt/homebrew/bin/python3"
  out="$(PATH="$pyroot/opt/homebrew/bin" "$BASH_BIN" "$tmp/pyprobe.sh" "$tmp/pyresolve.sh")"
  got="$(printf '%s\n' "$out" | sed -n 's/^PY=//p')"
  tried="$(printf '%s\n' "$out" | sed -n 's/^TRIED=//p')"
  if [ "$got" = "$pyroot/usr/bin/python3" ] \
     && printf '%s\n' "$tried" | grep -qF "$pyroot/opt/homebrew/bin/python3"; then
    ok "GATEFIX.6.1 skips a dangling /opt/homebrew/bin/python3 symlink and selects the working 3.11+ interpreter"
  else
    bad "GATEFIX.6.1 resolver selected '$got' (tried: $tried) instead of $pyroot/usr/bin/python3"
    resolver_ok=0
  fi
  # (b) an old interpreter fails the >=3.11 probe; the first working 3.11+ candidate wins.
  rm -f "$pyroot/opt/homebrew/bin/python3"
  cat > "$pyroot/usr/bin/python3" <<'STUB'
#!/bin/sh
exit 1
STUB
  chmod +x "$pyroot/usr/bin/python3"
  cat > "$pyroot/opt/homebrew/bin/python3.13" <<'STUB'
#!/bin/sh
exit 0
STUB
  chmod +x "$pyroot/opt/homebrew/bin/python3.13"
  out="$(PATH="$pyroot/opt/homebrew/bin" "$BASH_BIN" "$tmp/pyprobe.sh" "$tmp/pyresolve.sh")"
  got="$(printf '%s\n' "$out" | sed -n 's/^PY=//p')"
  if [ "$got" = "$pyroot/opt/homebrew/bin/python3.13" ]; then
    ok "GATEFIX.6.1 rejects a pre-3.11 interpreter and selects the first working Python 3.11+ candidate"
  else
    bad "GATEFIX.6.1 resolver selected '$got' instead of the working python3.13"
    resolver_ok=0
  fi
fi

# Resolve a working Python >= 3.11 once. On m4 a transiently broken Homebrew symlink at
# /opt/homebrew/bin/python3 can shadow a working interpreter in the gate PATH, and a bare
# `python3` then fails with exit 127. Keep the first candidate that actually runs.
PY=""
tried=""
last=""
for c in "$(command -v python3 2>/dev/null || true)" \
         /opt/homebrew/bin/python3 \
         /usr/local/bin/python3 \
         /usr/bin/python3 \
         /opt/homebrew/bin/python3.13 \
         /opt/homebrew/bin/python3.12; do
  [ -n "$c" ] || continue
  [ "$c" = "$last" ] && continue
  last="$c"
  tried="${tried:+$tried, }$c"
  if "$c" -c 'import sys; sys.exit(0 if sys.version_info >= (3,11) else 1)' >/dev/null 2>&1; then
    PY="$c"
    break
  fi
done
if [ -z "$PY" ]; then
  bad "no working Python >= 3.11 interpreter found (tried: $tried)"
  echo "gap_ledger_group_test: passed=$pass failed=$fail"
  exit 1
fi

# The pack is a build output (#1273). design-pack.sh --data builds it before this test; a
# standalone run on a fresh checkout materialises it here. The gap-ledger checker reads snapshot
# data and the standards record, never a rendered page, so when pandoc is absent (the Scenario
# attestation runner on a fresh checkout) build the data-only half and keep the fetched pages.
if [ ! -f docs/design/data/manifest.json ]; then
  if command -v pandoc >/dev/null 2>&1; then
    bash scripts/ci/build-design-pack.sh
  else
    bash scripts/ci/build-design-pack.sh --data-only
  fi
fi

ledger=docs/evidence/v2-gap-ledger.json

# P1.1: no ledger on disk at all — the bare check builds from sources and passes.
saved=""
if [ -e "$ledger" ]; then
  saved="$tmp/saved.json"
  mv "$ledger" "$saved"
fi
set +e
out=$("$PY" -I scripts/check-v2-gap-ledger.py 2>&1)
rc=$?
set -e
if [ "$rc" = 0 ] && printf '%s' "$out" | grep -qF "v2-gap-ledger: PASS"; then
  ok "P1.1 a fresh checkout with no ledger builds and passes"
else
  bad "P1.1 a fresh checkout with no ledger failed: exit $rc"
  printf '%s\n' "$out" | tail -5
fi
[ -z "$saved" ] || mv "$saved" "$ledger"

# P1.2: a tracked path is refused. The guard's self-test seeds temporary indexes and proves the
# tracked predicate both ways; the bare guard proves this checkout tracks nothing.
if bash scripts/ci/check-v2-gap-ledger-untracked.sh --self-test >"$tmp/guard.log" 2>&1; then
  ok "P1.2 the guard detects a tracked ledger (seeded index)"
else
  bad "P1.2 the guard self-test failed"
  cat "$tmp/guard.log"
fi
if bash scripts/ci/check-v2-gap-ledger-untracked.sh >"$tmp/guard-bare.log" 2>&1; then
  ok "P1.2 this checkout does not track the ledger"
else
  bad "P1.2 this checkout tracks the ledger"
  cat "$tmp/guard-bare.log"
fi

# P1.3: a stale file at the default path must not influence the bare check — it never reads it.
if [ -e "$ledger" ]; then
  cp "$ledger" "$tmp/keep.json"
fi
printf '{"schema": "tampered", "rows": []}\n' >"$ledger"
set +e
out=$("$PY" -I scripts/check-v2-gap-ledger.py 2>&1)
rc=$?
set -e
if [ "$rc" = 0 ] && printf '%s' "$out" | grep -qF "v2-gap-ledger: PASS"; then
  ok "P1.3 a stale written ledger cannot affect the bare check"
else
  bad "P1.3 the bare check read the stale written ledger: exit $rc"
  printf '%s\n' "$out" | tail -5
fi
if [ -e "$tmp/keep.json" ]; then cp "$tmp/keep.json" "$ledger"; else rm -f "$ledger"; fi

# P2.1: two builds of the same pack are byte-identical (the pack's git_sha pins the build).
if "$PY" -I scripts/check-v2-gap-ledger.py --build --ledger "$tmp/first.json" >"$tmp/first.log" 2>&1 \
  && "$PY" -I scripts/check-v2-gap-ledger.py --build --ledger "$tmp/second.json" >"$tmp/second.log" 2>&1; then
  if cmp -s "$tmp/first.json" "$tmp/second.json"; then
    ok "P2.1 two --build outputs are byte-identical"
  else
    bad "P2.1 two --build outputs differ"
    cmp "$tmp/first.json" "$tmp/second.json" || true
  fi
else
  bad "P2.1 a --build run failed"
  cat "$tmp/first.log" "$tmp/second.log" 2>/dev/null || true
fi

# P2.2 (CA.2): a healthy zero-open ledger's self-test must still exercise a ledger control. The
# control is the one the built ledger's row set selects: the fabricated open finding when the
# ledger carries no open row, the missing-open-finding removal otherwise.
set +e
out=$("$PY" -I scripts/check-v2-gap-ledger.py --self-test 2>&1)
rc=$?
set -e
open_ids=$(printf '%s\n' "$out" | sed -nE 's/.*open ledger ids ([0-9]+).*/\1/p' | head -1)
control="missing open finding"
[ "${open_ids:-1}" = "0" ] && control="fabricated open finding on a zero-open ledger"
if [ "$rc" = 0 ] \
  && printf '%s\n' "$out" | grep -qE 'self-test: [1-9][0-9]* negative controls' \
  && printf '%s\n' "$out" | grep -qF "refused: $control"; then
  ok "P2.2 (CA.2) the self-test exercised its ledger control at open ledger ids ${open_ids:-unknown}"
else
  bad "P2.2 (CA.2) the self-test exercised no ledger control (exit $rc, control '$control')"
  printf '%s\n' "$out" | tail -8
fi

if [ "$fail" -eq 0 ] && [ "$resolver_ok" -eq 1 ]; then
  echo "ok: GATEFIX.6.1 a broken homebrew python3 symlink does not fail the ledger test: the harness selects the first working Python 3.11+ interpreter and all gap ledger checks run with it and pass"
else
  echo "FAIL: GATEFIX.6.1 broken python3 resolution or a gap ledger check failed"
fi

echo "gap_ledger_group_test: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
