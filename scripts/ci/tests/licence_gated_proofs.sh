#!/usr/bin/env bash
# The S21 verdict gate and the v1-p66-1 lane-refusal marker (#2094 REL.4).
#
# @verify=REL.4 — S21's verdict has one reproducing command and the v1-p66-1 lane-refusal marker
# exists.
#
# This is the executable test. It proves:
#   * the S21 plan carries a `## Gate` section with exactly one fenced command — the reproducing
#     command for the slice verdict;
#   * that command is this script;
#   * the marker the v1-p66-1 lane-refusal clause names is `card_unassigned`, and it appears both in
#     the S21 Gate and in the v1-p66-1 resolution in the conformance findings;
#   * the four S21 evidence receipts exist.
# The live read of the S21 delivery card (that it carries the marker back from the deployed API)
# needs a bearer the CI gate does not hold; the script prints it as NEEDS-LIVE rather than faking it.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
# ── main's merged standalone receipts gate (#2094) ──
( cd "$(git rev-parse --show-toplevel)" && python3 -I scripts/ci/receipts_check.py licence )
PLAN="$ROOT/docs/plans/slices/S21-message-construction.md"
FINDINGS="$ROOT/docs/evidence/v1-conformance-findings.json"
MARKER="card_unassigned"

fail() { printf 'FAIL: %s\n' "$*" >&2; exit 1; }
ok() { printf 'ok: %s\n' "$*"; }

[ -f "$PLAN" ] || fail "missing $PLAN"

# ── the Gate section and its one command ──────────────────────────────────────────────────────
gate="$(awk '/^## Gate$/{f=1;next} f&&/^## /{exit} f' "$PLAN")"
[ -n "$gate" ] || fail "S21 has no '## Gate' section"

commands="$(printf '%s\n' "$gate" | grep -cE '^```sh$' || true)"
[ "$commands" -eq 1 ] || fail "S21's '## Gate' must carry exactly one fenced sh command, found $commands"
printf '%s' "$gate" | grep -Fq 'bash scripts/ci/tests/licence_gated_proofs.sh' \
  || fail "S21's Gate command is not this reproducing script"
ok "S21 Gate carries one reproducing command"

# ── the v1-p66-1 lane-refusal marker ──────────────────────────────────────────────────────────
printf '%s' "$gate" | grep -Fq "$MARKER" \
  || fail "S21's Gate does not name the v1-p66-1 marker '$MARKER'"
ok "S21 Gate names the lane-refusal marker '$MARKER'"

python3 - "$FINDINGS" "$MARKER" <<'PY' || fail "v1-p66-1 resolution does not carry the marker"
import json, sys
path, marker = sys.argv[1], sys.argv[2]
data = json.load(open(path))
rows = data if isinstance(data, list) else data.get("findings", data.get("rows", []))
row = next((r for r in rows if isinstance(r, dict) and r.get("id") == "v1-p66-1"), None)
assert row is not None, "v1-p66-1 absent from the findings"
resolved = json.dumps(row.get("resolved_by", {}))
assert marker in resolved, f"v1-p66-1 resolved_by does not name {marker}: {resolved[:200]}"
PY
ok "v1-p66-1 resolution carries the marker '$MARKER'"

# ── the four evidence receipts exist ─────────────────────────────────────────────────────────
for receipt in S21-EXECUTION.md S21-RUN.md S21-HANDOFF.md T0-RELEASE-LAYERS.md; do
  [ -f "$ROOT/docs/evidence/$receipt" ] || fail "missing S21 receipt docs/evidence/$receipt"
done
ok "the four S21 evidence receipts exist"

# ── the live card read needs the operator's bearer ───────────────────────────────────────────
printf 'NEEDS-LIVE: the S21 delivery card read (the marker returned from the deployed API) runs under the operator bearer:\n'
printf '  CONVEYOR_SSH_KEY=$HOME/.ssh/strato-vps CONVEYOR_HOST=admin@100.81.177.99 scripts/ops-live-proof.sh receipt\n'

printf '\nlicence-gated proofs: pass (tree; live card read NEEDS-LIVE)\n'
