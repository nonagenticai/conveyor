#!/usr/bin/env bash
# Offline re-audit contract for conveyor#1921 (2026-12-25): the AGWIRE keys are literal @verify
# tags bound to executed tests/harnesses.
#
# @verify=R1921.P1 all 11 AGWIRE keys are literal @verify tags in the repository sources
# @verify=R1921.P2 the offline agent-wiring harnesses execute and pass
# @verify=R1921.P3 the recorded Rust and web e2e executed receipts are present
#
# Offline: sources, three offline harnesses and the recorded evidence README; no network.
# Usage: bash scripts/ci/tests/agent_wiring_reaudit_1921.sh [R1921.P1|R1921.P2|R1921.P3]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|R1921.P1|R1921.P2|R1921.P3) ;;
  *) echo "agent_wiring_reaudit_1921.sh: unknown scenario $only (want R1921.P1|R1921.P2|R1921.P3)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

README="docs/evidence/agent-wiring-reaudit/2026-12-25/README.md"

if wants R1921.P1; then
  missing=""
  while IFS='|' read -r key file; do
    [ -n "$key" ] || continue
    grep -qF "@verify=$key" "$file" || missing="$missing $key:$file"
  done <<'KEYS'
AGWIRE.1.1|crates/actions/tests/keybind_gap_coding_toolkit.rs
AGWIRE.1.2|scripts/ci/tests/agent_wiring_check.sh
AGWIRE.2.1|crates/store/tests/process_seed.rs
AGWIRE.2.2|crates/actions/tests/job_binding_gate.rs
AGWIRE.3.1|crates/actions/tests/agent_tool_grant.rs
AGWIRE.3.2|scripts/ci/tests/agent_wiring.sh
AGWIRE.3.3|scripts/ci/tests/agent_wiring.sh
AGWIRE.4.1|scripts/ci/tests/agent_wiring_check.sh
AGWIRE.4.2|scripts/ci/tests/agent_wiring.sh
AGWIRE.5.1|apps/web/e2e/agents.spec.ts
AGWIRE.5.2|apps/web/e2e/jobs.spec.ts
KEYS
  if [ -z "$missing" ]; then
    ok "R1921.P1 all 11 AGWIRE keys are literal @verify tags in the repository sources"
  else
    bad "R1921.P1 AGWIRE literal tags missing:$missing"
  fi
fi

if wants R1921.P2; then
  missing=""
  bash scripts/ci/tests/agent_wiring_check.sh >/dev/null 2>&1 || missing="$missing agent_wiring_check.sh"
  bash scripts/ci/tests/agent_wiring.sh >/dev/null 2>&1 || missing="$missing agent_wiring.sh"
  python3 -I scripts/ci/tests/test_apply_agent_wiring.py >/dev/null 2>&1 || missing="$missing test_apply_agent_wiring.py"
  if [ -z "$missing" ]; then
    ok "R1921.P2 the offline agent-wiring harnesses execute and pass"
  else
    bad "R1921.P2 offline agent-wiring harnesses failed:$missing"
  fi
fi

if wants R1921.P3; then
  missing=""
  if [ -s "$README" ]; then
    for line in \
      'PASS [   0.018s] ( 271/1172) conveyor-actions::integration keybind_gap_coding_toolkit::agwire_1_1_state_document_reproduces_from_the_stated_queries' \
      'PASS [   3.725s] ( 265/1172) conveyor-actions::integration job_binding_gate::an_authority_bearing_binding_without_role_text_is_refused' \
      'PASS [   5.102s] ( 266/1173) conveyor-actions::integration job_binding_gate::an_authority_bearing_binding_with_role_text_activates' \
      'PASS [   6.460s] (  87/1160) conveyor-actions::integration agent_tool_grant::the_shipped_sre_grant_projects_its_reads_and_not_its_writes' \
      'PASS [   9.300s] (1048/1172) conveyor-store::integration process_seed::applying_the_catalogue_twice_inserts_nothing_and_creates_no_version_two' \
      '✓   32 e2e/agents.spec.ts:18:1 › the agents screen reports each agent'"'"'s use (1.1s)' \
      '✓  238 e2e/jobs.spec.ts:72:1 › a stale binding refuses with the server code (1.8s)'; do
      grep -qF "$line" "$README" || missing="$missing receipt"
    done
    grep -qF 'run 51706624323' "$README" || missing="$missing rust-run"
    grep -qF 'run 51700810928' "$README" || missing="$missing web-run"
  else
    missing="$missing README"
  fi
  if [ -z "$missing" ]; then
    ok "R1921.P3 the recorded Rust and web e2e executed receipts are present"
  else
    bad "R1921.P3 AGWIRE executed receipts missing:$missing"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
