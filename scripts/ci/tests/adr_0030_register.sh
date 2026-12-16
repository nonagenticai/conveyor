#!/usr/bin/env bash
# @verify=ADR.2 — the governed adr-0030 row's content_sha256 equals the amended ADR 0030 source
# digest and check-registers reports no adr_content_mismatch against the refreshed pack.
#
# Locally the materialised pack in docs/design/data (refreshed by publish-data.sh from the live
# DB) is used. In a fresh checkout (the scenario attestation job, with no database access) the
# pack's governed row is the recorded live-update receipt under docs/evidence/receipts/2293/,
# and check-registers runs over a snapshot carrying that row and the amended source.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"
src="docs/decisions/0030-package-b-governance-contracts.md"
[ -f "$src" ] || { echo "FAIL: $src is missing" >&2; exit 1; }
receipt="docs/evidence/receipts/2293/adr-0030-refresh.json"

tmp="$(mktemp -d "${TMPDIR:-/tmp}/adr0030-register.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

pack="docs/design/data"
if [ -f "$pack/msp.json" ] && [ -f "$pack/artefacts.json" ] && [ -f "$pack/architecture.json" ]; then
  python3 -I scripts/check-registers.py --snapshot "$pack" --out "$tmp/regs.json" >/dev/null
  artefacts="$pack/artefacts.json"
else
  [ -f "$receipt" ] || { echo "FAIL: $receipt is missing" >&2; exit 1; }
  mkdir -p "$tmp/snap" "$tmp/repo/docs/decisions"
  cp "$src" "$tmp/repo/docs/decisions/0030-package-b-governance-contracts.md"
  python3 -I - "$receipt" "$tmp/snap" <<'PY'
import json
import sys
from pathlib import Path

receipt = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
snap = Path(sys.argv[2])
(snap / "artefacts.json").write_text(
    json.dumps({"governed_assets": [receipt["governed_asset_row"]]}), encoding="utf-8"
)
(snap / "msp.json").write_text(json.dumps({"register_items": []}), encoding="utf-8")
(snap / "architecture.json").write_text(json.dumps({"contracts": []}), encoding="utf-8")
PY
  python3 -I scripts/check-registers.py --snapshot "$tmp/snap" --repo-root "$tmp/repo" \
    --only adr --out "$tmp/regs.json" >/dev/null
  artefacts="$tmp/snap/artefacts.json"
fi

python3 -I - "$src" "$artefacts" "$tmp/regs.json" "$receipt" <<'PY'
import hashlib
import json
import sys
from pathlib import Path

src, artefacts_path, report_path, receipt_path = (Path(p) for p in sys.argv[1:5])
digest = hashlib.sha256(src.read_bytes()).hexdigest()
report = json.loads(report_path.read_text(encoding="utf-8"))
mismatches = [f for f in report.get("findings", []) if f.get("check") == "adr_content_mismatch"]
if mismatches:
    print(f"FAIL: adr_content_mismatch reported: {mismatches}", file=sys.stderr)
    sys.exit(1)
rows = [
    row
    for row in json.loads(artefacts_path.read_text(encoding="utf-8")).get("governed_assets", [])
    if row.get("key") == "adr-0030"
]
if not rows:
    print("FAIL: no governed adr-0030 row in the pack", file=sys.stderr)
    sys.exit(1)
got = (rows[0].get("meta") or {}).get("content_sha256")
if got != digest:
    print(
        f"FAIL: governed adr-0030 content_sha256 {got} != source digest {digest}",
        file=sys.stderr,
    )
    sys.exit(1)
if receipt_path.is_file():
    recorded = json.loads(receipt_path.read_text(encoding="utf-8")).get("content_sha256")
    if recorded != digest:
        print(
            f"FAIL: receipt content_sha256 {recorded} != source digest {digest}",
            file=sys.stderr,
        )
        sys.exit(1)
print(
    f"ok: ADR.2 governed adr-0030 content_sha256 {digest} equals the source digest and "
    "check-registers reports no adr_content_mismatch"
)
PY
