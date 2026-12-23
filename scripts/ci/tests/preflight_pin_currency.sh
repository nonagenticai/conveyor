#!/usr/bin/env bash
# Offline fixture for the preflight reusable-workflow pin currency check (#3261):
# drives scripts/ci/check-workflow-pins.py against throwaway fixture roots and proves the
# early-gate wiring fails on a stale pin. No network, no compile, no database.
#
# Usage: bash scripts/ci/tests/preflight_pin_currency.sh [PFPIN.1|PFPIN.2|PFPIN.3|all]
#
# @verify=PFPIN.1 a stale preflight archetype pin fails naming the stale pin and the current SHA
# @verify=PFPIN.2 a current pin passes the check
# @verify=PFPIN.3 the offline wiring gate runs the pin check and fails naming it on a stale pin
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
CHECK="$ROOT/scripts/ci/check-workflow-pins.py"
MANIFEST="$ROOT/scripts/ci/workflow-pins.json"
EARLY_GATE="$ROOT/scripts/ci/early-gate.sh"

only="${1:-all}"
case "$only" in
  all|PFPIN.1|PFPIN.2|PFPIN.3) ;;
  *) echo "preflight_pin_currency: unknown scenario $only" >&2; exit 2 ;;
esac
runs() { [ "$only" = "all" ] || [ "$only" = "$1" ]; }

pass=0
fail=0
ok() { pass=$((pass + 1)); echo "ok: $1"; }
bad() { fail=$((fail + 1)); echo "FAIL: $1"; }

CURRENT_SHA="$(python3 -I -c '
import json, sys
data = json.load(open(sys.argv[1], encoding="utf-8"))
print(data["pins"]["nonagenticai/ci-workflows/.github/workflows/rust-preflight.yml"]["current_sha"])
' "$MANIFEST")"
STALE_SHA="d2ae87a417b00013838ba18841cdd1642b83fb89"
TARGET="nonagenticai/ci-workflows/.github/workflows/rust-preflight.yml"

tmp="$(mktemp -d "${TMPDIR:-/tmp}/preflight-pin-currency.XXXXXX")"
cleanup() { cd /; rm -rf "$tmp"; }
trap cleanup EXIT

write_workflow() { # <root> <sha>
  mkdir -p "$1/.github/workflows"
  cat >"$1/.github/workflows/preflight.yml" <<YML
name: preflight
on:
  workflow_dispatch:
  push:
    branches: ['issue/**', 'lane/**', 'slice/**']
permissions:
  contents: read
jobs:
  preflight:
    uses: ${TARGET}@${2}
    with:
      cache_shared_key: checks
YML
}

write_manifest() { # <root>
  mkdir -p "$1/scripts/ci"
  cp "$MANIFEST" "$1/scripts/ci/workflow-pins.json"
}

# ── PFPIN.1 — stale pin fails non-zero naming stale SHA and current SHA ─────────────────────
if runs PFPIN.1; then
  fx="$tmp/stale"
  mkdir -p "$fx/scripts/ci"
  write_manifest "$fx"
  write_workflow "$fx" "$STALE_SHA"
  rc=0
  out="$(python3 -I "$CHECK" --root "$fx" 2>&1)" || rc=$?
  if [ "$rc" -ne 0 ] \
     && printf '%s\n' "$out" | grep -qF "$STALE_SHA" \
     && printf '%s\n' "$out" | grep -qF "$CURRENT_SHA"; then
    ok "PFPIN.1 stale pin ${STALE_SHA} exits ${rc} naming stale pin and current SHA ${CURRENT_SHA}"
  else
    bad "PFPIN.1 stale pin fixture: rc=${rc} out=${out}"
  fi

  # Mutation controls: absent workflow path, unrecorded pin, and unpinned reference all fail.
  fx_abs="$tmp/absent"
  mkdir -p "$fx_abs/scripts/ci"
  write_manifest "$fx_abs"
  rc=0
  out="$(python3 -I "$CHECK" --root "$fx_abs" 2>&1)" || rc=$?
  if [ "$rc" -ne 0 ] && printf '%s\n' "$out" | grep -q 'workflow path absent'; then
    ok "PFPIN.1 mutation control refuses an absent preflight workflow path"
  else
    bad "PFPIN.1 absent workflow fixture: rc=${rc} out=${out}"
  fi

  fx_unrec="$tmp/unrecorded"
  mkdir -p "$fx_unrec/scripts/ci"
  write_manifest "$fx_unrec"
  write_workflow "$fx_unrec" "$CURRENT_SHA"
  python3 -I - "$fx_unrec/.github/workflows/preflight.yml" <<'PY'
import sys
p = sys.argv[1]
s = open(p, encoding="utf-8").read()
s = s.replace("rust-preflight.yml@", "other-workflow.yml@", 1)
open(p, "w", encoding="utf-8").write(s)
PY
  rc=0
  out="$(python3 -I "$CHECK" --root "$fx_unrec" 2>&1)" || rc=$?
  if [ "$rc" -ne 0 ] && printf '%s\n' "$out" | grep -q 'unrecorded workflow pin'; then
    ok "PFPIN.1 mutation control refuses an unrecorded workflow pin"
  else
    bad "PFPIN.1 unrecorded pin fixture: rc=${rc} out=${out}"
  fi

  fx_unpinned="$tmp/unpinned"
  mkdir -p "$fx_unpinned/scripts/ci"
  write_manifest "$fx_unpinned"
  write_workflow "$fx_unpinned" "$CURRENT_SHA"
  python3 -I - "$fx_unpinned/.github/workflows/preflight.yml" <<'PY'
import sys
p = sys.argv[1]
s = open(p, encoding="utf-8").read()
s = s.replace("rust-preflight.yml@" + s.split("rust-preflight.yml@", 1)[1].split("\n", 1)[0], "rust-preflight.yml", 1)
open(p, "w", encoding="utf-8").write(s)
PY
  rc=0
  out="$(python3 -I "$CHECK" --root "$fx_unpinned" 2>&1)" || rc=$?
  if [ "$rc" -ne 0 ] \
     && printf '%s\n' "$out" | grep -q 'absent workflow pin' \
     && printf '%s\n' "$out" | grep -qF "$CURRENT_SHA"; then
    ok "PFPIN.1 mutation control refuses a pin with no @SHA naming the current SHA"
  else
    bad "PFPIN.1 unpinned fixture: rc=${rc} out=${out}"
  fi
fi

# ── PFPIN.2 — current pin exits 0 ───────────────────────────────────────────────────────────
if runs PFPIN.2; then
  fx="$tmp/current"
  mkdir -p "$fx/scripts/ci"
  write_manifest "$fx"
  write_workflow "$fx" "$CURRENT_SHA"
  rc=0
  out="$(python3 -I "$CHECK" --root "$fx" 2>&1)" || rc=$?
  if [ "$rc" -eq 0 ] && printf '%s\n' "$out" | grep -q '^ok:'; then
    ok "PFPIN.2 current pin ${CURRENT_SHA} exits 0"
  else
    bad "PFPIN.2 current pin fixture: rc=${rc} out=${out}"
  fi
fi

# ── PFPIN.3 — offline wiring gate runs the pin check and fails naming it on a stale pin ─────
if runs PFPIN.3; then
  if ! grep -qF 'scripts/ci/check-workflow-pins.py' "$EARLY_GATE"; then
    bad "PFPIN.3 $EARLY_GATE does not invoke scripts/ci/check-workflow-pins.py"
  else
    wire="$tmp/wired"
    mkdir -p "$wire/scripts/ci/tests" "$wire/.github/workflows" "$wire/.claude/hooks/tests"
    env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE -u GIT_COMMON_DIR -u GIT_OBJECT_DIRECTORY \
      git -C "$wire" init -q
    cp "$CHECK" "$wire/scripts/ci/check-workflow-pins.py"
    write_manifest "$wire"
    write_workflow "$wire" "$STALE_SHA"
    for fx in merge_proven commit_msg_signoff board install_hooks hook_lib_link \
              install_hooks_libs push_check gate_remediation_wiring; do
      cat >"$wire/scripts/ci/tests/$fx.sh" <<'SH'
#!/usr/bin/env bash
echo "ok: fixture stub"
SH
    done
    for py in test-unfinished-push-range.py test-foreign-claim.py; do
      cat >"$wire/.claude/hooks/tests/$py" <<'PY'
print("ok")
PY
    done
    rc=0
    out="$(cd "$wire" && env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE \
      -u GIT_COMMON_DIR -u GIT_PREFIX -u GIT_OBJECT_DIRECTORY \
      bash "$EARLY_GATE" 2>&1)" || rc=$?
    if [ "$rc" -ne 0 ] \
       && printf '%s\n' "$out" | grep -qF 'FAIL: workflow pin' \
       && printf '%s\n' "$out" | grep -qF "$STALE_SHA" \
       && printf '%s\n' "$out" | grep -qF "$CURRENT_SHA"; then
      ok "PFPIN.3 offline wiring gate exits ${rc} naming the workflow pin check on a stale pin"
    else
      bad "PFPIN.3 wiring gate stale fixture: rc=${rc} out=$(printf '%s' "$out" | tail -20)"
    fi
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
exit 0
