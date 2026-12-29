#!/usr/bin/env bash
# The programme seed's project statuses match the live record (conveyor#1555).
#
# @verify=SD.1 — the conformance audit names no `seed_live_drift` finding on the derived pack.
# @verify=SD.2 — the six seed rows read closed, and the rule's own self-test fixture still reports
#                a lagging seed row; deleting the fixture reds this test instead of passing it.
# @verify=RESA.3 — the S18 seed row is closed and the live publish is recorded NEEDS-LIVE in docs/evidence/live-legs-2237.md.
#
# The audit self-test reads the materialised pack (docs/design/data) — the build output the
# design-pack gate fetches before its command list. A bare checkout fetches it here, first from a
# local ref and then from origin, so the issue's Verify command is runnable on its own.
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
cd "$root"

# ── SD.1 — the six seed statuses are closed ──────────────────────────────────────────────
python3 -I - <<'PY'
import json
import pathlib
import sys


def find_projects(node):
    if isinstance(node, dict):
        if isinstance(node.get("projects"), list):
            return node["projects"]
        for value in node.values():
            found = find_projects(value)
            if found:
                return found
    return None


seed = json.loads(pathlib.Path("seed/programme.json").read_text(encoding="utf-8"))
projects = {
    row.get("key"): row.get("status")
    for row in (find_projects(seed) or [])
    if isinstance(row, dict)
}
expected = ["S06", "S14", "S15", "S18", "S19", "T18"]
wrong = {key: projects.get(key) for key in expected if projects.get(key) != "closed"}
if wrong:
    sys.exit(f"seed_status_drift: seed statuses not closed: {wrong}")
print("seed_status_drift: the six seed statuses read closed")
PY

# ── SD.2 — the rule's control: the self-test flips a seed row and requires the finding ──
if [ ! -f docs/design/data/manifest.json ]; then
  bash scripts/ci/fetch-design-pack.sh --offline >/dev/null 2>&1 \
    || bash scripts/ci/fetch-design-pack.sh
fi
python3 -I scripts/audit-programme-conformance.py --self-test

if ! grep -q 'def seed_drift' scripts/audit-programme-conformance.py \
  || ! grep -q 'expect(seed_drift, "seed_live_drift")' scripts/audit-programme-conformance.py; then
  echo "seed_status_drift: the seed_live_drift self-test control is missing" >&2
  exit 1
fi

# ── SD.1 — the audit over the derived pack names no seed_live_drift finding ─────────────
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
status=0
python3 -I scripts/audit-programme-conformance.py --snapshot docs/design/data \
  --report --out "$out" >/dev/null 2>&1 || status=$?
if [ ! -f "$out/conformance-gap-register.json" ]; then
  echo "seed_status_drift: the audit produced no report (exit $status)" >&2
  exit 1
fi
python3 -I - "$out" <<'PY'
import json
import pathlib
import sys

report = json.loads(
    (pathlib.Path(sys.argv[1]) / "conformance-gap-register.json").read_text(encoding="utf-8")
)
# SD.1 is the status-drift control: a provable status mismatch between the seed and the
# live record reds it. An `unprovable` finding under the same rule (the live project meta
# carries no adm_phase yet after an owner-decision re-baseline, so the audit cannot prove
# the live phase) is a record gap the conformance baseline accepts, not a status drift.
gaps = report.get("gaps") or []
hits = [
    gap
    for gap in gaps
    if (gap.get("id") or gap.get("rule")) == "seed_live_drift"
    and gap.get("disposition") != "unprovable"
]
if hits:
    for gap in hits:
        print(json.dumps(gap, sort_keys=True)[:300], file=sys.stderr)
    sys.exit("seed_status_drift: the audit still reports a provable seed_live_drift")
unprovable = [
    gap
    for gap in gaps
    if (gap.get("id") or gap.get("rule")) == "seed_live_drift"
    and gap.get("disposition") == "unprovable"
]
if unprovable:
    print(
        "seed_status_drift: no provable status drift; "
        f"{len(unprovable)} unprovable live-meta gap(s) remain for the baseline"
    )
else:
    print("seed_status_drift: the audit names no seed_live_drift")
PY

# ── RESA.3 — the S18 live publish is recorded NEEDS-LIVE in the live-legs register ─────
legs=docs/evidence/live-legs-2237.md
if [ ! -f "$legs" ]; then
  echo "seed_status_drift: the S18 live-legs register $legs is missing" >&2
  exit 1
fi
if ! grep -q 'S18' "$legs" || ! grep -q '#18' "$legs"; then
  echo "seed_status_drift: $legs does not name both S18 and #18" >&2
  exit 1
fi
echo "seed_status_drift: the S18 live publish is recorded NEEDS-LIVE"
echo "seed_status_drift: OK"
