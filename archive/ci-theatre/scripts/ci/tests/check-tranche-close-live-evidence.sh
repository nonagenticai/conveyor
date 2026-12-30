#!/usr/bin/env bash
# check-tranche-close-live-evidence.sh — conveyor#1666's live scenario binds here: the live
# approved tranche-review and programme-cadence artefact heads carry the four-decision wording
# and derive no process. The scenario needs the live tenant and cannot run in CI, so the
# read-backs and the command outputs are committed under
# docs/evidence/asset-authoring/tranche-close-live/ and asserted by this check.
#
# @verify=TCRL.1 — the superseded artefacts carry the four decisions, the post-apply plan
#   reports no pending writes, and the live heads' purpose names close.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

EV="docs/evidence/asset-authoring/tranche-close-live/20261206T224111Z"
fail() { echo "FAIL: $*" >&2; exit 1; }
[ -d "$EV" ] || fail "the committed evidence directory $EV is missing"

python3 -I - "$EV" <<'PY'
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[1])


def load(name):
    text = (root / name).read_text(encoding="utf-8")
    return json.loads(text[text.index("{"):])


def head(name, phrase):
    row = load(name)
    if row.get("status") != "approved":
        raise SystemExit(f"FAIL: {name} is {row.get('status')!r}, not approved")
    meta = row.get("meta") or {}
    if "process_id" in meta:
        raise SystemExit(f"FAIL: {name} still names a process")
    if not str(meta.get("procedure_id") or "").strip():
        raise SystemExit(f"FAIL: {name} names no procedure")
    if phrase not in (row.get("purpose") or ""):
        raise SystemExit(f"FAIL: {name}'s purpose does not name the four decisions: "
                         f"{row.get('purpose')!r}")
    return row


spec = head("spec-v2-head.json", "continue, pause, stop or close")
cadence = head("t10-head.json", "continues, pauses, stops or closes")
entries = load("t10-entries.json").get("items") or []
if len(entries) != 15:
    raise SystemExit(f"FAIL: the cadence head has {len(entries)} entries, not the 15 derived steps")
print(f"ok: both live heads are approved, procedure-backed and name close "
      f"({spec.get('id')}, {cadence.get('id')})")
PY

grep -qF "verify SPEC-V2: ok" "$EV/verify-spec-v2.txt" \
  || fail "the SPEC-V2 tranche-review binding did not verify"
grep -qF "verify T10: ok" "$EV/verify-t10.txt" \
  || fail "the T10 binding did not verify"
for project in SPEC-V2 T10 P0; do
  grep -qF "plan $project: no writes" "$EV/plans.txt" \
    || fail "plan $project reported pending writes"
done
echo "ok: both bindings verify and every plan reports no pending writes"
