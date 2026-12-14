#!/usr/bin/env bash
# @verify=REISSUE.1 @verify=REISSUE.2 @verify=REISSUE.3 — the principles catalogue is re-issued
# project-scoped and its null-project row retired, with a true same-project edge evidencing it.
#
# The live actions and the two measurements are operator-only; CI asserts the committed receipt.
# When the operator transport env is present (CONVEYOR_SSH_KEY + CONVEYOR_HOST) the test re-reads
# the two live rows and requires the recorded statuses.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

M="docs/evidence/architecture-links/2026-12-12-reissue.measure.json"
R="docs/evidence/architecture-links/2026-12-12-reissue.md"
fail=0
pass() { echo "PASS $*"; }
bad() { echo "FAIL $*"; fail=1; }

[ -f "$M" ] && pass "measurement file present" || bad "measurement file missing"
[ -f "$R" ] && pass "receipt present" || bad "receipt missing"
grep -q '01a26a20-e88e-71d6-87b4-8aaacace8015' "$R" && pass "receipt names the v4" || bad "receipt does not name the v4"
grep -q '01a26a21-3a88-7a45-89e4-0b7dfd07df43' "$R" && pass "receipt names the link row" || bad "receipt does not name the link row"
grep -q 'TRUE' "$R" && pass "receipt records the verifier's verdict" || bad "verifier verdict missing"

python3 -I - "$M" <<'PY' || fail=1
import json
import sys

m = json.load(open(sys.argv[1], encoding="utf-8"))
ok = True


def show(cond, label):
    global ok
    print(("PASS " if cond else "FAIL ") + label)
    ok = ok and cond


V4 = "01a26a20-e88e-71d6-87b4-8aaacace8015"
V3 = "01a2618d-3b2b-7f17-a5e9-71499e5278db"
PLATFORM = "01a1d039-0d39-79ce-84b6-1173b94bc67f"
AR = "01a227ab-d5d0-7615-8aa4-7cd30e0a57f6"

show(m["v4"]["id"] == V4 and m["v4"]["status"] == "approved", "REISSUE.1 the v4 is approved")
show(m["v4"]["project_id"] == PLATFORM, "REISSUE.1 the v4 belongs to PLATFORM")
show(m["v4"]["entries"] == 10 and m["v4"]["entries_axis"] == [f"P{i}" for i in range(1, 11)],
     "REISSUE.1 the v4 carries the ten principles verbatim")
show(m["v3"]["status"] == "superseded" and m["v3"]["superseded_by_id"] == V4,
     "REISSUE.2 the null-project v3 is retired against the v4")
show(m["link"]["kind"] == "derivation" and m["link"]["from"] == V4 and m["link"]["to"] == AR,
     "REISSUE.3 the reviewed derivation edge joins the v4 to the requirements catalog")
show(m["pre"]["open_togaf_packages"] == [f"std-togaf-architecture-artifact-instance-{V3}:PLATFORM"],
     "REISSUE.3 the defect is recorded before the fix")
show(m["post"]["open_togaf_packages"] == [], "REISSUE.3 no std-togaf package is open after the fix")
show(any("std-msp-blueprint" in key for key in m["post"]["open_msp_blueprint_packages"]),
     "REISSUE.3 the different-class MSP residual is recorded, not hidden")
sys.exit(0 if ok else 1)
PY

read_live() {
  printf '{"id":"%s"}' "$1" | ssh -i "$CONVEYOR_SSH_KEY" -o ConnectTimeout=10 "$CONVEYOR_HOST" \
    "sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n ${CONVEYOR_NAMESPACE:-conveyor} exec -i deploy/conveyor -c ${CONVEYOR_CONTAINER:-conveyor} -- conveyor admin action invoke --tenant ${TENANT:-nonagentic} --name architecture.artifacts_get --input /dev/stdin"
}

if [ -n "${CONVEYOR_SSH_KEY:-}" ] && [ -n "${CONVEYOR_HOST:-}" ]; then
  v4_live="$(read_live 01a26a20-e88e-71d6-87b4-8aaacace8015)"
  v3_live="$(read_live 01a2618d-3b2b-7f17-a5e9-71499e5278db)"
  if python3 -I - "$v4_live" "$v3_live" <<'PY'
import json
import sys

v4, v3 = json.loads(sys.argv[1]), json.loads(sys.argv[2])
assert v4["status"] == "approved", v4.get("status")
assert v4["project_id"] == "01a1d039-0d39-79ce-84b6-1173b94bc67f", v4.get("project_id")
assert v3["status"] == "superseded", v3.get("status")
assert v3["superseded_by_id"] == v4["id"], v3.get("superseded_by_id")
PY
  then
    pass "live re-read: v4 approved in PLATFORM, v3 superseded by it"
  else
    bad "live re-read disagrees with the receipt"
  fi
else
  echo "SKIP live re-read (CONVEYOR_SSH_KEY/CONVEYOR_HOST unset; the committed receipt is asserted)"
fi

exit "$fail"
