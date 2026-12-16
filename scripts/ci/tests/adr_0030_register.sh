#!/usr/bin/env bash
# @verify=ADR.2 — the governed adr-0030 row's content_sha256 equals the amended ADR 0030 source
# digest and check-registers reports no adr_content_mismatch against the refreshed pack.
#
# Locally the materialised pack in docs/design/data is used. In a fresh checkout (the scenario
# attestation job) the database-derived half of the design pack comes from the live bundle ref
# (refs/heads/design-pack-data, the ref the CI design-pack checks materialise, #2414) or the
# published refs/heads/design-pack-live, which the owner-gated publisher writes (#1675, #2285).
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"
src="docs/decisions/0030-package-b-governance-contracts.md"
[ -f "$src" ] || { echo "FAIL: $src is missing" >&2; exit 1; }

tmp="$(mktemp -d "${TMPDIR:-/tmp}/adr0030-register.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

pack="docs/design/data"
if [ ! -f "$pack/msp.json" ] || [ ! -f "$pack/artefacts.json" ] || [ ! -f "$pack/architecture.json" ]; then
  pack="$tmp/data"
  mkdir -p "$pack"
  sha="$(git ls-remote origin refs/heads/design-pack-data 2>/dev/null | cut -f1 | head -1)"
  if [ -z "$sha" ]; then
    sha="$(git ls-remote origin refs/heads/design-pack-live 2>/dev/null | cut -f1 | head -1)"
  fi
  [ -n "$sha" ] || { echo "FAIL: cannot resolve the design pack data ref" >&2; exit 1; }
  for f in msp.json artefacts.json architecture.json; do
    if git cat-file -e "$sha:docs/design/data/$f" 2>/dev/null; then
      git show "$sha:docs/design/data/$f" > "$pack/$f"
    else
      curl -fsSL "https://raw.githubusercontent.com/nonagenticai/conveyor/$sha/docs/design/data/$f" \
        -o "$pack/$f"
    fi
  done
fi

python3 -I scripts/check-registers.py --snapshot "$pack" --out "$tmp/regs.json" >/dev/null

python3 -I - "$src" "$pack/artefacts.json" "$tmp/regs.json" <<'PY'
import hashlib
import json
import sys
from pathlib import Path

src, artefacts_path, report_path = (Path(p) for p in sys.argv[1:4])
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
print(
    f"ok: ADR.2 governed adr-0030 content_sha256 {digest} equals the source digest and "
    "check-registers reports no adr_content_mismatch"
)
PY
