#!/usr/bin/env bash
# closure_followup_11.sh — S17-CORE carries the live sandbox and final gold/empty control
# receipts recorded on closed #11 (follow-up issue #3360).
#
# @verify=CF-11.1 — docs/evidence/S17-CORE.md records the live sandbox lifecycle proof, the gold
#   control run 01a207fe-ad91-7ffb-91f7-a931a3fb265b (n=50, n_graded=50, n_resolved=50,
#   control_ok=true), the empty control run 01a207fe-be5d-7ae6-8921-13252a9fb0ba (n=50,
#   n_graded=50, n_resolved=0, control_ok=true), the relay image sha256:4548be62 /
#   main@87de8e2e, the relay gold probe 3/3, and the workspace-suite result (run 45021016396).
#
# Offline, read-only: reads docs/evidence/S17-CORE.md only; no network, no git writes.
#
# Usage:
#   bash scripts/ci/tests/closure_followup_11.sh            # run CF-11.1
#   bash scripts/ci/tests/closure_followup_11.sh CF-11.1    # run the one scenario
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
want="${1:-all}"
case "$want" in
  all | CF-11.1) ;;
  *)
    echo "usage: bash scripts/ci/tests/closure_followup_11.sh [CF-11.1|all]" >&2
    exit 2
    ;;
esac

FILE="$ROOT/docs/evidence/S17-CORE.md"
fail=0
ok() { echo "ok: CF-11.1 $1"; }
bad() { echo "FAIL: CF-11.1 $1" >&2; fail=1; }

if [ ! -s "$FILE" ]; then
  echo "FAIL: CF-11.1 missing evidence file docs/evidence/S17-CORE.md" >&2
  exit 1
fi

need() { # exact text, label
  if grep -Fq -- "$1" "$FILE"; then ok "$2"; else bad "$2 (missing '$1')"; fi
}

need_line() { # anchor text, label, then required tokens on the captured line(s)
  local anchor="$1" label="$2"
  shift 2
  local line
  line="$(grep -F -- "$anchor" "$FILE" || true)"
  if [ -z "$line" ]; then
    bad "$label (no line names '$anchor')"
    return
  fi
  local tok
  for tok in "$@"; do
    if ! printf '%s\n' "$line" | grep -Fq -- "$tok"; then
      bad "$label (line naming '$anchor' lacks '$tok')"
      return
    fi
  done
  ok "$label"
}

# P1 — the live sandbox lifecycle proof is recorded.
need 'the_live_sandbox_lifecycle_creates_runs_reads_logs_and_deletes' 'live sandbox lifecycle test receipt'
need '1 passed, 0 failed' 'live sandbox lifecycle pass count'
need 'sandbox_live.rs' 'live sandbox lifecycle test source'

# P2/P3 — the final post-fix gold/empty controls on the relay image.
need_line '01a207fe-ad91-7ffb-91f7-a931a3fb265b' 'gold control run id with 50/50 and control_ok=true' \
  'control-gold-relay' 'n=50' 'n_graded=50' 'n_resolved=50' 'control_ok=true'
need_line '01a207fe-be5d-7ae6-8921-13252a9fb0ba' 'empty control run id with 0/50 and control_ok=true' \
  'control-empty-relay' 'n=50' 'n_graded=50' 'n_resolved=0' 'control_ok=true'
need_line '01a207fb-5501-7756-bc84-b38e9d082e32' 'relay gold probe 3/3 resolved' \
  'gold-probe-relay' '3/3 resolved' '23412' '23476' '24627'

# The deployed relay image, git sha and deployment identifiers.
need 'sha256:4548be62cdb8437a0c6cdf17b7fb3dcc3484fa4d85c9294510f9e96cd7321521' 'deployed relay image digest'
need 'sha-87de8e2' 'relay image sha tag'
need 'main-001531' 'relay image main tag'
need '87de8e2e334b168336513870c7a7356b76c88c49' 'deployed git sha'
need 'c9eb17d1' 'Flux gitops reconciliation revision'
need 'SANDBOX_NODE_SELECTOR=conveyor.ai/grading=<grading-node>' 'relay deployment grading selector'
need 'deploy/conveyor` 2/2 and `deploy/conveyor-worker` 1/1' 'rollout 2/2 and worker 1/1'
need_line 'PR #614' 'relay merge receipt (PR #614, 87de8e2e)' '87de8e2e' 'merged'
need_line 'PR #584' 'pre-relay merge receipt (PR #584, bf2bb4c6, probe 0/3)' 'bf2bb4c6' '0/3'

# The workspace-suite result (P4).
need_line '45021016396' 'workspace suite run 45021016396 with both shard counts' \
  '1914 passed' '1705 passed'

if [ "$fail" -eq 0 ]; then
  echo "ok: CF-11.1 S17-CORE carries the live sandbox lifecycle proof, the final gold 50/50 and empty 0/50 controls (control_ok=true) on relay image sha256:4548be62 / main@87de8e2e, and the workspace-suite result"
else
  echo "FAIL: CF-11.1 S17-CORE is missing one or more #11 final receipts" >&2
fi
exit "$fail"
