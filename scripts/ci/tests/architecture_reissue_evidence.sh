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

# conveyor#3146 — the PF-1 v5 re-issue receipt supersedes v4 without editing it; the v4 assertions
# above stay as history.
V5M="docs/evidence/architecture-links/principles-v5-reissue.measure.json"
V5R="docs/evidence/architecture-links/principles-v5-reissue.md"
[ -f "$V5M" ] && pass "v5 measurement file present" || bad "v5 measurement file missing"
[ -f "$V5R" ] && pass "v5 receipt present" || bad "v5 receipt missing"
grep -q 'AP-01' "$V5R" && grep -q 'AP-33' "$V5R" && pass "v5 receipt names AP-01…AP-33" || bad "v5 receipt does not name AP-01…AP-33"
grep -q '01a26a20-e88e-71d6-87b4-8aaacace8015' "$V5R" && pass "v5 receipt names the superseded v4" || bad "v5 receipt does not name v4"
grep -q '01a1d039-0d39-79ce-84b6-1173b94bc67f' "$V5R" && pass "v5 receipt names PLATFORM" || bad "v5 receipt does not name PLATFORM"
grep -q 'TRUE' "$V5R" && pass "v5 receipt records the verifier's verdict" || bad "v5 verifier verdict missing"

python3 -I - "$V5M" <<'PY' || fail=1
import json
import sys

m = json.load(open(sys.argv[1], encoding="utf-8"))
ok = True


def show(cond, label):
    global ok
    print(("PASS " if cond else "FAIL ") + label)
    ok = ok and cond


V5 = "01a29265-dc42-7a32-9421-fda93f18518e"
V4 = "01a26a20-e88e-71d6-87b4-8aaacace8015"
PLATFORM = "01a1d039-0d39-79ce-84b6-1173b94bc67f"

show(m["v5"]["id"] == V5 and m["v5"]["status"] == "approved", "v5 is approved")
show(m["v5"]["project_id"] == PLATFORM, "v5 belongs to PLATFORM")
show(m["v5"].get("artifact_version") == 1 and m["v5"].get("row_version") == 2,
     "v5 carries the live artifact_version 1 and row version 2")
show(m["v5"].get("document_id") == "01a2757c-9199-7578-9358-31365340f499",
     "v5 names the live published principles document page")
show(m["v5"]["entries"] == 33 and m["v5"]["entries_axis"] == [f"AP-{i:02d}" for i in range(1, 34)],
     "v5 carries entries AP-01…AP-33")
show(m["v4"]["id"] == V4 and m["v4"]["status"] == "superseded" and m["v4"]["superseded_by_id"] == V5,
     "v5 supersedes v4 without editing it")
show(m["v4"].get("version") == 4, "v4 live row version 4 is recorded")
show(m.get("link", {}).get("id") == "01a29266-239f-7392-a020-3f4e66ee4d76"
     and m["link"].get("kind") == "derivation" and m["link"].get("version") == 1
     and m["link"].get("from") == V5,
     "the live derivation link v5 -> requirements catalog is recorded")
snapshot = json.load(open("docs/architecture/principles/catalogue.v5.json", encoding="utf-8"))
show(snapshot["snapshot_sha256"] == m["v5"]["snapshot_sha256"] == m["snapshot"]["sha256"],
     "the measurement pins the committed snapshot hash")
show(snapshot["artifact"]["id"] == V5
     and snapshot["artifact"].get("supersedes_catalogue_id") == V4
     and snapshot["artifact"].get("artifact_version") == 1
     and snapshot["artifact"].get("catalogue_version") == 5,
     "the snapshot names the live v5 artefact (artifact_version 1) superseding v4")
sys.exit(0 if ok else 1)
PY

read_live() {
  printf '{"id":"%s"}' "$1" | ssh -i "$CONVEYOR_SSH_KEY" -o ConnectTimeout=10 "$CONVEYOR_HOST" \
    "sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n ${CONVEYOR_NAMESPACE:-conveyor} exec -i deploy/conveyor -c ${CONVEYOR_CONTAINER:-conveyor} -- conveyor admin action invoke --tenant ${TENANT:-nonagentic} --name architecture.artifacts_get --input /dev/stdin"
}

if [ -n "${CONVEYOR_SSH_KEY:-}" ] && [ -n "${CONVEYOR_HOST:-}" ]; then
  v5_live="$(read_live 01a29265-dc42-7a32-9421-fda93f18518e)"
  v4_live="$(read_live 01a26a20-e88e-71d6-87b4-8aaacace8015)"
  v3_live="$(read_live 01a2618d-3b2b-7f17-a5e9-71499e5278db)"
  if python3 -I - "$v5_live" "$v4_live" "$v3_live" <<'PY'
import json
import sys

v5, v4, v3 = json.loads(sys.argv[1]), json.loads(sys.argv[2]), json.loads(sys.argv[3])
assert v5["status"] == "approved", v5.get("status")
assert v5["project_id"] == "01a1d039-0d39-79ce-84b6-1173b94bc67f", v5.get("project_id")
assert v4["status"] == "superseded", v4.get("status")
assert v4["superseded_by_id"] == v5["id"], v4.get("superseded_by_id")
assert v3["status"] == "superseded", v3.get("status")
assert v3["superseded_by_id"] == v4["id"], v3.get("superseded_by_id")
PY
  then
    pass "live re-read: v5 approved in PLATFORM, v4 superseded by v5, v3 superseded by v4"
  else
    bad "live re-read disagrees with the receipt"
  fi
else
  echo "SKIP live re-read (CONVEYOR_SSH_KEY/CONVEYOR_HOST unset; the committed receipt is asserted)"
fi

exit "$fail"
