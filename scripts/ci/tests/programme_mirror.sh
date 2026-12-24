#!/usr/bin/env bash
# Offline conformance fixture for the committed programme/ mirror (conveyor#151 re-audit,
# 2026-12-24): every manifest row matches its committed file sha256 and the tree has the
# expected shape.
#   @verify=u151.mirror the committed programme/ tree matches its manifest (2083 rows, 2085 files)
# Offline: no network, no gh, no clock.
# Usage: bash scripts/ci/tests/programme_mirror.sh [u151.mirror]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|u151.mirror) ;;
  *) echo "programme_mirror.sh: unknown scenario $only (want u151.mirror)" >&2; exit 2 ;;
esac

python3 - <<'PY'
import hashlib
import json
import os
import sys

root = "programme"
manifest = json.load(open(os.path.join(root, "manifest.json")))
rows = manifest["files"]
bad, missing = [], []
for row in rows:
    path = row["path"]
    if not os.path.isfile(path):
        missing.append(path)
        continue
    digest = hashlib.sha256(open(path, "rb").read()).hexdigest()
    if digest != row["sha256"]:
        bad.append(path)
count = sum(len(files) for _, _, files in os.walk(root))
problems = []
if len(rows) != 2083:
    problems.append(f"manifest rows {len(rows)} != 2083")
if count != 2085:
    problems.append(f"files {count} != 2085")
if bad:
    problems.append(f"{len(bad)} sha256 mismatches")
if missing:
    problems.append(f"{len(missing)} missing files")
if problems:
    for problem in problems:
        print(f"FAIL: u151.mirror {problem}")
    sys.exit(1)
print(f"ok: u151.mirror programme/ matches manifest ({len(rows)} rows, {count} files, 0 mismatches)")
PY
