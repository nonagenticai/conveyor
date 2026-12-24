#!/usr/bin/env bash
# gate_evidence_truth.sh — rework gate pin and P0 output-provenance truth (conveyor#3330).
#
# Proves the four rework gate test pins match the files they certify and that the P0
# output-provenance record matches the materialised design pack. Every scenario runs the real
# gate/audit command and exits 0 only when it exits 0:
#
#   @verify=PINREFRESH.1 the BLOG-PROGRAMME pin matches blog_seam_variable.rs and its gate passes
#   @verify=PINREFRESH.2 the CODING-DRILL pin matches coding_jobs.rs and its gate passes
#   @verify=PINREFRESH.3 the P0 pin matches seed_programme_definition.rs and its gate passes
#   @verify=PINREFRESH.4 the PLATFORM pin matches ci_shard_contract.sh and its gate passes
#   @verify=PINREFRESH.5 the P0 output-provenance record matches the live pack
#
# Usage: bash scripts/ci/tests/gate_evidence_truth.sh PINREFRESH.1|...|PINREFRESH.5|all
#
# Static/offline where possible: no Rust compile, no services. When the design pack is not
# materialised in the checkout (it is a build output), it installs the published
# design-pack-data bundle exactly as the audit tests' ensure_design_pack does.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || true)"
if [ -z "$ROOT" ]; then
  ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
fi
cd "$ROOT" || exit 1

ID="${1:-all}"
case "$ID" in
  PINREFRESH.1|PINREFRESH.2|PINREFRESH.3|PINREFRESH.4|PINREFRESH.5|all) ;;
  *) echo "usage: $0 PINREFRESH.1..PINREFRESH.5|all" >&2; exit 2 ;;
esac

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

RUN_ERR=""
run() {
  local label="$1"; shift
  local out rc
  out=$("$@" 2>&1)
  rc=$?
  if [ "$rc" -eq 0 ]; then
    return 0
  fi
  RUN_ERR="$label exited $rc: $(printf '%s\n' "$out" | tail -n 3 | tr '\n' ' ' | cut -c1-300)"
  return 1
}

pack_ready=0
if [ -f docs/design/docs/outputs.js ] \
   && [ -f docs/design/data/manifest.json ] \
   && [ -f docs/design/data/programme.json ]; then
  pack_ready=1
fi

want_1=0; want_2=0; want_3=0; want_4=0; want_5=0
case "$ID" in
  PINREFRESH.1) want_1=1 ;;
  PINREFRESH.2) want_2=1 ;;
  PINREFRESH.3) want_3=1 ;;
  PINREFRESH.4) want_4=1 ;;
  PINREFRESH.5) want_5=1 ;;
  all) want_1=1; want_2=1; want_3=1; want_4=1; want_5=1 ;;
esac

# Materialise the design pack once when any selected scenario needs it.
if [ "$((want_1 + want_2 + want_3 + want_4 + want_5))" -gt 0 ] && [ "$pack_ready" -ne 1 ]; then
  if run "install design pack" bash scripts/ci/install-design-pack-data.sh refs/heads/design-pack-data; then
    pack_ready=1
  fi
fi

if [ "$want_1" -eq 1 ]; then
  rc=0
  if [ "$pack_ready" -ne 1 ]; then
    rc=1
  else
    run "BLOG-PROGRAMME gate" python3 -I scripts/check-blog-programme-gate.py --self-test || rc=1
    run "BLOG-PROGRAMME audit" python3 -I scripts/ci/tests/test_audit_blog_programme.py || rc=1
  fi
  if [ "$rc" -eq 0 ]; then
    ok "PINREFRESH.1 BLOG-PROGRAMME pin matches blog_seam_variable.rs and both gate and audit exit 0"
  else
    bad "PINREFRESH.1 $RUN_ERR"
  fi
fi

if [ "$want_2" -eq 1 ]; then
  rc=0
  if [ "$pack_ready" -ne 1 ]; then
    rc=1
  else
    run "CODING-DRILL gate" python3 -I scripts/check-coding-drill-gate.py --self-test || rc=1
    run "coding live presence" bash scripts/ci/tests/coding_live_presence.sh || rc=1
  fi
  if [ "$rc" -eq 0 ]; then
    ok "PINREFRESH.2 CODING-DRILL pin matches coding_jobs.rs and both gate and presence check exit 0"
  else
    bad "PINREFRESH.2 $RUN_ERR"
  fi
fi

if [ "$want_3" -eq 1 ]; then
  rc=0
  if [ "$pack_ready" -ne 1 ]; then
    rc=1
  else
    run "P0 definition-set gate" python3 -I scripts/check-p0-definition-set-gate.py --self-test || rc=1
  fi
  if [ "$rc" -eq 0 ]; then
    ok "PINREFRESH.3 P0 pin matches seed_programme_definition.rs and the gate self-test exits 0"
  else
    bad "PINREFRESH.3 $RUN_ERR"
  fi
fi

if [ "$want_4" -eq 1 ]; then
  rc=0
  if [ "$pack_ready" -ne 1 ]; then
    rc=1
  else
    run "PLATFORM standing gate" python3 -I scripts/check-platform-standing-gate.py --self-test || rc=1
  fi
  if [ "$rc" -eq 0 ]; then
    ok "PINREFRESH.4 PLATFORM pin matches ci_shard_contract.sh and the gate self-test exits 0"
  else
    bad "PINREFRESH.4 $RUN_ERR"
  fi
fi

if [ "$want_5" -eq 1 ]; then
  rc=0
  if [ "$pack_ready" -ne 1 ]; then
    rc=1
  else
    run "P0 audit" python3 -I scripts/ci/tests/test_audit_p0.py || rc=1
  fi
  if [ "$rc" -eq 0 ]; then
    ok "PINREFRESH.5 P0 output-provenance record matches the live pack with no placeholder, test-identity owner or thin prose"
  else
    bad "PINREFRESH.5 $RUN_ERR"
  fi
fi

exit "$fail"
