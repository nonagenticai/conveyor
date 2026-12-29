#!/usr/bin/env bash
# Acceptance harness for #3352 — the three Python-heredoc harnesses parse under bash 3.2
# and keep executing under bash 5.
#
# @verify=BASH32-T12-PARSE t12_acceptance_closure.sh parses under bash 3.2
# @verify=BASH32-T0-PARSE t0_record_manifests.sh parses under bash 3.2
# @verify=BASH32-T20-PARSE t20_record_reconcile.sh parses under bash 3.2
# @verify=BASH32-RUNTIME the three harnesses still execute under bash 5
#
# Offline and bounded: syntax checks use the system /bin/bash (3.2.57 on macOS) when it is a
# 3.x shell, otherwise the current bash; the runtime check executes each fixed harness.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

sys_major=0
sys_version="absent"
if [ -x /bin/bash ]; then
  sys_version="$(/bin/bash -c 'echo "$BASH_VERSION"' 2>/dev/null || echo unknown)"
  sys_major="$(/bin/bash -c 'echo "${BASH_VERSINFO[0]}"' 2>/dev/null || echo 0)"
  case "$sys_major" in ''|*[!0-9]*) sys_major=0 ;; esac
fi

check_parse() { # id file
  local id="$1" file="$2"
  if [ "$sys_major" -eq 3 ]; then
    if /bin/bash -n "$file" >/dev/null 2>&1; then
      ok "$id $file parses under /bin/bash $sys_version"
    else
      bad "$id $file does not parse under /bin/bash $sys_version"
    fi
  elif bash -n "$file" >/dev/null 2>&1; then
    ok "$id $file parses (system /bin/bash is $sys_version, not 3.2; parsed with $BASH_VERSION)"
  else
    bad "$id $file does not parse with $BASH_VERSION"
  fi
}

check_parse BASH32-T12-PARSE scripts/ci/tests/t12_acceptance_closure.sh
check_parse BASH32-T0-PARSE scripts/ci/tests/t0_record_manifests.sh
check_parse BASH32-T20-PARSE scripts/ci/tests/t20_record_reconcile.sh

run_ok=1
run_detail=""
for pair in \
  "scripts/ci/tests/t12_acceptance_closure.sh|ok: T12P1.1" \
  "scripts/ci/tests/t0_record_manifests.sh|ok: RECP1.1" \
  "scripts/ci/tests/t20_record_reconcile.sh|ok: T20REC.1"; do
  file="${pair%%|*}"
  marker="${pair#*|}"
  out="$(bash "$file" 2>&1)"
  status=$?
  if [ "$status" -ne 0 ]; then
    run_ok=0
    run_detail="$file exited $status: $(printf '%s' "$out" | tail -1)"
  else
    case "$out" in
      *"$marker"*) ;;
      *) run_ok=0; run_detail="$file exited 0 without $marker" ;;
    esac
  fi
done
if [ "$run_ok" -eq 1 ]; then
  ok "BASH32-RUNTIME the three harnesses exit 0 and print their scenario verdicts under bash $BASH_VERSION"
else
  bad "BASH32-RUNTIME $run_detail"
fi

exit "$fail"
