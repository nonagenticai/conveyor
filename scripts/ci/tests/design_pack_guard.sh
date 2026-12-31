#!/usr/bin/env bash
# #3463 — a branch adding an ADR source carries its governed_asset row into the pinned snapshot
# under the pack carry flag. The conformance-audit outrun-register fixture (#1494 P1.1/P3.1) was
# cut with the audit in conveyor#4369.
#
# Run after scripts/ci/build-design-pack.sh (design-pack.sh --build builds the pack first):
#   bash scripts/ci/tests/design_pack_guard.sh
#
# @verify=adrcarry.1 — a branch adding an ADR source derives its governed_asset row in the pinned
# snapshot under the carry flag.
# @verify=adrcarry.2 — a branch editing an ADR source refreshes the pinned row's content hash.
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
if [ ! -f "$repo/docs/design/data/manifest.json" ] || [ ! -f "$repo/docs/design/docs/outputs.js" ]; then
  echo "design_pack_guard: no built pack; run scripts/ci/build-design-pack.sh first" >&2
  exit 1
fi

tmp="$(mktemp -d "${TMPDIR:-/tmp}/design-pack-guard.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/docs/design/scripts" "$tmp/docs/design/docs" "$tmp/docs/evidence/record-w3" \
  "$tmp/docs/evidence/record-w4" "$tmp/docs/evidence/record-w5"

cp -a "$repo/scripts" "$repo/governance" "$repo/seed" "$tmp/"
cp -a "$repo/docs/design/data" "$tmp/docs/design/data"

# Pin the drift the refused pack derived: set S06's fixture seed status away from its snapshot
# status. The audit's seed_live_drift rule then names S06, so the refusal below names a derived
# package key deterministically rather than relying on the live estate to drift.
python3 - "$tmp/seed/programme.json" "$repo/docs/design/data/programme.json" <<'PY'
import json
import sys

seed_path, live_path = sys.argv[1], sys.argv[2]
seed = json.load(open(seed_path, encoding="utf-8"))
live = {
    row.get("key"): row.get("status")
    for row in json.load(open(live_path, encoding="utf-8")).get("projects", [])
}
rows = [row for row in seed.get("projects", []) if row.get("key") == "S06"]
if not rows or live.get("S06") is None:
    sys.exit("design_pack_guard: no S06 project in the fixture seed/snapshot to pin drift on")
rows[0]["status"] = "active" if live["S06"] != "active" else "closed"
with open(seed_path, "w", encoding="utf-8") as handle:
    json.dump(seed, handle, indent=2, sort_keys=True)
PY
cp "$repo/docs/design/scripts/publish-standards.sh" "$tmp/docs/design/scripts/"
# The carry case (#2000) reaches the manifest rehash, which the refusal case never did.
cp "$repo/docs/design/scripts/repin-manifest.py" "$tmp/docs/design/scripts/"
# The fixture consumes the pack build-design-pack.sh produces, so it copies the whole
# rendered docs tree — the manifest lists every page it carries, and a partial copy makes
# repin-manifest refuse pages that are present in the pack the test claims to consume.
cp -a "$repo/docs/design/docs/." "$tmp/docs/design/docs/"
for f in outputs.js documents.json documents.js; do
  [ -f "$repo/docs/design/docs/$f" ] && cp "$repo/docs/design/docs/$f" "$tmp/docs/design/docs/"
done
# The v1-pack-3 manifest lists every rendered page (`../docs/<name>`, #2190), and the rehash
# resolves each entry relative to the data dir. Carry every listed page the fetched pack holds;
# a page the manifest lists and the pack lacks still refuses, which is the guard's purpose.
python3 - "$tmp/docs/design/data/manifest.json" > "$tmp/.pinned-pages" <<'PY'
import json
import sys

manifest = json.load(open(sys.argv[1], encoding="utf-8"))
for entry in manifest.get("files", []):
    path = entry.get("path", "")
    if path.startswith("../docs/"):
        print(path[len("../docs/"):])
PY
while IFS= read -r page; do
  [ -n "$page" ] || continue
  [ -f "$repo/docs/design/docs/$page" ] || continue
  mkdir -p "$tmp/docs/design/docs/$(dirname "$page")"
  cp "$repo/docs/design/docs/$page" "$tmp/docs/design/docs/$page"
done < "$tmp/.pinned-pages"
# The standards pages are the refused publish's own output; the fixture starts without them so
# "wrote artefact pages" stays a real assertion (the manifest does not list them).
rm -rf "$tmp/docs/design/docs/standards"
cp "$repo/docs/evidence/v1-conformance-findings.json" "$tmp/docs/evidence/"
for d in 3 4 5; do
  cp "$repo/docs/evidence/record-w$d/deep-review-findings.json" "$tmp/docs/evidence/record-w$d/"
done
# A carried ADR changes the register's inputs, so the builder derives the register again. The rest
# of what it reads comes from the producer's own list; docs/decisions stays the fixture's own.
python3 - "$repo" "$tmp" <<'PY'
import shutil
import sys
from pathlib import Path

repo, tmp = Path(sys.argv[1]), Path(sys.argv[2])
sys.path.insert(0, str(repo / "scripts"))
from derive_rework_register import REPOSITORY_INPUTS

for pattern in REPOSITORY_INPUTS:
    for source in repo.glob(pattern):
        target = tmp / source.relative_to(repo)
        if source.is_file() and not target.exists() and source.parent.name != "decisions":
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(source, target)
PY

# @verify=adrcarry.1 — #3463: a branch adding an ADR source derives its governed_asset row in the
# pinned snapshot under the carry flag; the row carries the file's content hash, the ADR parser's
# metadata and the snapshot label, and it lands in both the artefacts half and snapshot.js.
cd "$tmp"
mkdir -p "$tmp/docs/decisions"
cat > "$tmp/docs/decisions/9999-carry-fixture-adr.md" <<'ADR'
# 9999 — Carry fixture ADR

**Status:** Accepted · Date: 2026-12-23 - **Scope:** the pinned snapshot carry test.

The fixture ADR proves a source file without a snapshot row is carried.
ADR
if ! PACK_CARRY_REGISTER=1 bash docs/design/scripts/publish-standards.sh > "$tmp/adr-carry.log" 2>&1; then
  echo "FAIL: the builder refused the ADR carry" >&2
  cat "$tmp/adr-carry.log" >&2
  exit 1
fi
python3 - "$tmp/docs/design/data/artefacts.json" "$tmp/docs/design/data/snapshot.js" \
  "$tmp/docs/decisions/9999-carry-fixture-adr.md" <<'ADRCHECK'
import hashlib
import json
import sys

artefacts = json.load(open(sys.argv[1], encoding="utf-8"))
text = open(sys.argv[2], encoding="utf-8").read()
prefix = "window.CONVEYOR_SNAPSHOT = "
assert text.startswith(prefix) and text.rstrip().endswith(";")
payload = json.loads(text[len(prefix):].rstrip().rstrip(";"))
expected = hashlib.sha256(open(sys.argv[3], "rb").read()).hexdigest()
for label, rows in (
    ("artefacts.json", artefacts.get("governed_assets") or []),
    ("snapshot.js", (payload.get("artefacts") or {}).get("governed_assets") or []),
):
    row = next((r for r in rows if r.get("key") == "adr-9999"), None)
    assert row is not None, f"{label} lacks the carried adr-9999 row"
    assert row.get("kind") == "adr" and row.get("status") == "approved", row
    meta = row.get("meta") or {}
    assert meta.get("content_sha256") == expected, f"{label} content hash mismatch: {meta}"
    assert meta.get("decided_at") == "2026-12-23", meta
    assert meta.get("deciders") == ["the programme owner"], meta
    assert meta.get("source") == "docs/decisions/9999-carry-fixture-adr.md", meta
ADRCHECK

# @verify=adrcarry.2 — an ADR source the branch EDITS keeps its pinned row's content hash in step:
# the carry refreshes the existing row's meta, status and title in both halves (the pinned base
# snapshot carries the old file's hash, which check-registers refuses as adr_content_mismatch).
cat > "$tmp/docs/decisions/9999-carry-fixture-adr.md" <<'ADR'
# 9999 — Carry fixture ADR (amended)

**Status:** Proposed · Date: 2026-12-24 - **Scope:** the pinned snapshot carry test.

The fixture ADR proves an edited source file refreshes its snapshot row.
ADR
if ! PACK_CARRY_REGISTER=1 bash docs/design/scripts/publish-standards.sh > "$tmp/adr-refresh.log" 2>&1; then
  echo "FAIL: the builder refused the ADR carry refresh" >&2
  cat "$tmp/adr-refresh.log" >&2
  exit 1
fi
python3 - "$tmp/docs/design/data/artefacts.json" "$tmp/docs/design/data/snapshot.js" \
  "$tmp/docs/decisions/9999-carry-fixture-adr.md" <<'ADRCHECK'
import hashlib
import json
import sys

artefacts = json.load(open(sys.argv[1], encoding="utf-8"))
text = open(sys.argv[2], encoding="utf-8").read()
prefix = "window.CONVEYOR_SNAPSHOT = "
assert text.startswith(prefix) and text.rstrip().endswith(";")
payload = json.loads(text[len(prefix):].rstrip().rstrip(";"))
expected = hashlib.sha256(open(sys.argv[3], "rb").read()).hexdigest()
for label, rows in (
    ("artefacts.json", artefacts.get("governed_assets") or []),
    ("snapshot.js", (payload.get("artefacts") or {}).get("governed_assets") or []),
):
    rows = [r for r in rows if r.get("key") == "adr-9999"]
    assert len(rows) == 1, f"{label} carries {len(rows)} adr-9999 rows"
    row = rows[0]
    assert row.get("status") == "draft", row
    assert row.get("title") == "Carry fixture ADR (amended)", row
    meta = row.get("meta") or {}
    assert meta.get("content_sha256") == expected, f"{label} content hash not refreshed: {meta}"
    assert meta.get("decided_at") == "2026-12-24", meta
ADRCHECK
echo "design_pack_guard: the builder carries a new ADR source and refreshes a changed ADR source into the pinned snapshot"
