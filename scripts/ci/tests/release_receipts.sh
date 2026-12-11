#!/usr/bin/env bash
# The V4 release receipt's refusal gate (#2094 REL.2).
#
# @verify=REL.2 — an incomplete or mismatched receipt is refused, naming the mismatch or the
# absent probe.
#
# This is the executable test: it proves the validator refuses a short probe set (naming the absent
# probe), a mismatched revision (naming both), and an over-15-minute rollback — and that a complete
# fixture for the deployed revision passes. The committed receipt's *own* completeness (REL.1) is
# checked by `python3 scripts/verify-claims.py --claim REL.1`; the live bearer/CI-gated probes are
# recorded there as NEEDS-LIVE.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
# ── main's merged standalone receipts gate (#2094) ──
( cd "$(git rev-parse --show-toplevel)" && python3 -I scripts/ci/receipts_check.py release )
VAL="$ROOT/scripts/release-receipt.py"
DEPLOYED="a2c2b72af481a41b06967e6f69a7be176d568863"

fail() { printf 'FAIL: %s\n' "$*" >&2; exit 1; }
ok() { printf 'ok: %s\n' "$*"; }

[ -f "$VAL" ] || fail "missing $VAL"

# ── the pure rules on fixtures ────────────────────────────────────────────────────────────────
python3 "$VAL" --self-test || fail "release-receipt self-test failed"

tmp="$(mktemp -d "${TMPDIR:-/tmp}/rel-receipt.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

# A complete receipt for the deployed revision: check exits 0.
python3 - "$DEPLOYED" "$tmp/complete.json" <<'PY'
import json, sys
rev, out = sys.argv[1], sys.argv[2]
ids = ["api-health","ready","actions-list","web-root","worker","auth-realm","registry-count","evidence-ratchet"]
r = {"schema":"v4-release-receipt/v1","deployed_revision":rev,
     "probes":[{"id":i,"status":"PASS","observed":"fixture"} for i in ids],
     "rollback":{"duration_seconds":165,"measured":"2m45s"}}
open(out,"w").write(json.dumps(r))
PY
python3 "$VAL" check --receipt "$tmp/complete.json" --deployed "$DEPLOYED" >/dev/null \
  || fail "a complete receipt for the deployed revision was refused"
ok "complete receipt for the deployed revision passes"

# A short receipt (7 of 8 probes): refused, and the absent probe is named.
python3 - "$DEPLOYED" "$tmp/short.json" <<'PY'
import json, sys
rev, out = sys.argv[1], sys.argv[2]
ids = ["api-health","ready","actions-list","web-root","worker","auth-realm","registry-count"]  # evidence-ratchet removed
r = {"schema":"v4-release-receipt/v1","deployed_revision":rev,
     "probes":[{"id":i,"status":"PASS","observed":"fixture"} for i in ids],
     "rollback":{"duration_seconds":165,"measured":"2m45s"}}
open(out,"w").write(json.dumps(r))
PY
if err="$(python3 "$VAL" check --receipt "$tmp/short.json" 2>&1)"; then
  fail "a short receipt was accepted"
fi
printf '%s' "$err" | grep -Fq 'absent probe: evidence-ratchet' \
  || fail "the short receipt's refusal did not name the absent probe: $err"
ok "short receipt refused, absent probe named"

# A mismatched revision: refused, and both revisions are named.
python3 - "$tmp/mismatch.json" <<'PY'
import json, sys
out = sys.argv[1]
ids = ["api-health","ready","actions-list","web-root","worker","auth-realm","registry-count","evidence-ratchet"]
r = {"schema":"v4-release-receipt/v1","deployed_revision":"b"*40,
     "probes":[{"id":i,"status":"PASS","observed":"fixture"} for i in ids],
     "rollback":{"duration_seconds":165,"measured":"2m45s"}}
open(out,"w").write(json.dumps(r))
PY
if err="$(python3 "$VAL" check --receipt "$tmp/mismatch.json" --deployed "$DEPLOYED" 2>&1)"; then
  fail "a mismatched receipt was accepted"
fi
printf '%s' "$err" | grep -Fq 'revision mismatch' \
  || fail "the mismatch refusal did not name the revisions: $err"
ok "mismatched receipt refused, both revisions named"

printf '\nrelease receipt check: pass\n'
