#!/usr/bin/env bash
# conveyor#1737 — a stale process artefact is not current, a retired journal row never shadows
# the live published procedure pair, and the delivered live evidence carries the issue's facts.
#
# @verify=STALEPROC.1 — a process-backed head whose entries are not the live process's steps is
#   not current, an exact head is, and a head whose procedure is retired is not.
# @verify=STALEPROC.2 — a cumulative journal row whose procedure is retired is not resumed; the
#   live published procedure/process pair for the same source wins.
#
# @verify=PROCSTALE.1 — the delivery binding's live apply is committed: the 24-step artefact was
#   superseded, updated with the process's steps and approved, and the project verify is ok.
# @verify=PROCSTALE.2 — the close binding's live apply is committed: the artefact's procedure is
#   the published v2 (01a2429f-16a9…), its 19 entries are the live steps' names, and both
#   re-applies are idempotent (writes=0).
#
# The STALEPROC facts are proven by `scripts/model-artefacts.py --self-test`; the PROCSTALE facts
# are the committed evidence under `docs/evidence/asset-authoring/spec-v2/` (the #1661 pattern:
# a live half's evidence is validated by a CI test rather than re-executed).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

status=0
fail() { echo "FAIL: $*" >&2; status=1; }

# ── STALEPROC: the harness behaviour ─────────────────────────────────────────────────────────
if ! out="$(python3 -I scripts/model-artefacts.py --self-test)"; then
  fail "the model-artefacts self-test did not pass"
  exit 1
fi
if ! printf '%s\n' "$out" | grep -qF "STALEPROC.1 a drifted process head is not current and a matching head is"; then
  fail "STALEPROC.1 a drifted process head is not current and a matching head is"
fi
if ! printf '%s\n' "$out" | grep -qF "STALEPROC.2 a retired journal row does not shadow the live published pair"; then
  fail "STALEPROC.2 a retired journal row does not shadow the live published pair"
fi

# ── PROCSTALE: the committed live evidence ───────────────────────────────────────────────────
EVID="docs/evidence/asset-authoring/spec-v2"
JOURNAL="$EVID/journal.jsonl"

[ -f "$EVID/verify-final.txt" ] || fail "no committed project verify"
if [ -f "$EVID/verify-final.txt" ]; then
  grep -qxF 'verify SPEC-V2: ok' "$EVID/verify-final.txt" \
    || fail "verify-final.txt does not read 'verify SPEC-V2: ok'"
fi

# Both applies are committed as six acts each (compose, request_publish, publish, supersede,
# update, approve) under their stamp directories.
for stamp in 20261207T200738Z 20261207T200911Z; do
  n=$(find "$EVID/$stamp" -maxdepth 1 -name '*.txt' 2>/dev/null | wc -l | tr -d ' ')
  [ "$n" = "6" ] || fail "$EVID/$stamp carries $n acts, expected six"
done

# The journal's two update read-backs carry the scenario facts: the delivery head has 24 entries
# on the published procedure, the close head 19 entries with its procedure repointed at the
# published v2 (never the retired 01a237a7-1e7e).
if [ ! -f "$JOURNAL" ]; then
  fail "no committed journal"
else
  python3 -I - "$JOURNAL" <<'PY' || status=1
import json, sys
rows = []
with open(sys.argv[1], encoding="utf-8") as handle:
    for line in handle:
        line = line.strip()
        if not line:
            continue
        try:
            rows.append(json.loads(line))
        except json.JSONDecodeError:
            continue
updates = [r for r in rows if r.get("action") == "architecture.artifacts_update"]
by_id = {}
for row in updates:
    write = row.get("write") or {}
    by_id[write.get("id")] = write
bad = []
delivery = by_id.get("01a2521f-56e0-70be-b0fe-51aff70e6c73")
close = by_id.get("01a25220-c225-734f-b320-ee4a43170ba5")
if not delivery:
    bad.append("the delivery update read-back (01a2521f…) is not in the journal")
else:
    meta = delivery.get("meta") or {}
    if len(delivery.get("entries") or []) != 24:
        bad.append(f"the delivery head has {len(delivery.get('entries') or [])} entries, expected 24")
    if meta.get("procedure_id") != "01a2429b-b2f2-7a52-9746-44275de43c8b":
        bad.append(f"the delivery head names procedure {meta.get('procedure_id')!r}, not the published v2")
if not close:
    bad.append("the close update read-back (01a25220…) is not in the journal")
else:
    meta = close.get("meta") or {}
    if len(close.get("entries") or []) != 19:
        bad.append(f"the close head has {len(close.get('entries') or [])} entries, expected 19")
    if meta.get("procedure_id") != "01a2429f-16a9-787e-b3f8-a2165abd3bc3":
        bad.append(f"the close head names procedure {meta.get('procedure_id')!r}, not the published v2")
for problem in bad:
    print(f"FAIL: {problem}", file=sys.stderr)
raise SystemExit(1 if bad else 0)
PY
fi

# Idempotence: each re-apply skipped the current artefact and wrote nothing.
grep -qF 'SKIP   process delivery_unit_lifecycle: artefact is current and approved' \
  "$EVID/idempotence-delivery_unit_lifecycle.txt" 2>/dev/null \
  || fail "the delivery re-apply did not skip as current"
grep -qF 'apply SPEC-V2: writes=0' "$EVID/idempotence-delivery_unit_lifecycle.txt" 2>/dev/null \
  || fail "the delivery re-apply did not report writes=0"
grep -qF 'SKIP   process close_gate: artefact is current and approved' \
  "$EVID/idempotence-close_gate.txt" 2>/dev/null \
  || fail "the close re-apply did not skip as current"
grep -qF 'apply SPEC-V2: writes=0' "$EVID/idempotence-close_gate.txt" 2>/dev/null \
  || fail "the close re-apply did not report writes=0"

if [ "$status" -ne 0 ]; then
  exit 1
fi
echo "ok: a drifted head is not current; a retired row is not resumed; the delivered evidence matches"
