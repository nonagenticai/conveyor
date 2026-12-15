#!/usr/bin/env bash
# S09's properties a–g and its MinIO backing proven on a recorded run (#2094 REL.6).
#
# @verify=REL.6 — S09's properties a–g and its MinIO backing are proven, and the nine linked issues
# re-verify.
#
# The check over S09's acceptance receipt. The run needs a clean conveyor-e2e environment against
# acceptance/programme/S09.toml and the deployed MinIO — a live leg. Absent receipt => NEEDS-LIVE
# (exit 3, not 1).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
# ── main's merged standalone receipts gate (#2094) ──
( cd "$(git rev-parse --show-toplevel)" && python3 -I scripts/ci/receipts_check.py s09 )
RECEIPT="$ROOT/docs/evidence/rel6-s09-acceptance.json"

if [ ! -f "$RECEIPT" ]; then
  cat >&2 <<'EOF'
NEEDS-LIVE: no S09 acceptance receipt recorded (docs/evidence/rel6-s09-acceptance.json).
Produce it on a clean conveyor-e2e environment:
  * the recorded conveyor-e2e run against acceptance/programme/S09.toml (properties a–g)
  * the deployed MinIO endpoint, credentials and bucket policy
  * re-verify the nine linked S09 issues
Then record docs/evidence/rel6-s09-acceptance.json with properties a–g, the MinIO facts and the
nine issue numbers, and re-run this script.
EOF
  exit 3
fi

python3 - "$RECEIPT" <<'PY' || { echo "FAIL: the S09 receipt does not satisfy REL.6" >&2; exit 1; }
import json, sys
r = json.load(open(sys.argv[1]))
assert r.get("project") == "S09", r.get("project")
props = r.get("properties", {})
missing = [p for p in "abcdefg" if props.get(p) is not True]
assert not missing, f"properties not proven: {missing}"
minio = r.get("minio", {})
for key in ("endpoint", "credentials", "bucket_policy"):
    assert minio.get(key), f"MinIO {key} not recorded"
issues = r.get("linked_issues_reverified", [])
assert len(issues) >= 9, f"only {len(issues)} linked issues re-verified, need nine"
PY
echo "S09 acceptance: properties a-g, MinIO backing and the nine issues hold"
