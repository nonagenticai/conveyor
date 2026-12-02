#!/usr/bin/env bash
# Regenerate the design pack from source into the working tree. No database, no wall clock:
# every writer here is deterministic (proved in #1215 — the committed pack reproduced byte for
# byte), so a PR validates the pack it would publish, not a snapshot a branch happened to commit.
#
# Stage 2 of the derived-state kata (#1215): the pack is a build output. The live publish
# (`docs/design/scripts/publish-data.sh`) still owns the database-derived snapshot and pushes the
# result to refs/heads/design-pack-live; this script owns the source-derived half and is what the
# PR gate and the image build run.
#
# Order is load-bearing: the coverage fixpoint first (it rehashes the action registry into
# coverage.json), then the rendered pages, then the standards record — whose manifest rehash must
# be last, so the index describes the final bytes.
#
# Usage: scripts/ci/build-design-pack.sh [--no-fetch]
#   --no-fetch  use the pack already in the tree (a previous build/fetch); do not touch origin
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

fetch=1
for arg in "$@"; do
  case "$arg" in
    --no-fetch) fetch=0 ;;
    -h|--help) sed -n '2,20p' "$0"; exit 0 ;;
    *) echo "build-design-pack: unknown argument: $arg" >&2; exit 2 ;;
  esac
done

if ! command -v python3 >/dev/null 2>&1; then
  echo "build-design-pack: python3 is required" >&2
  exit 1
fi
if ! command -v pandoc >/dev/null 2>&1; then
  echo "build-design-pack: pandoc is required — the pages are rendered from source, not committed" >&2
  exit 1
fi

if [ "$fetch" = 1 ]; then
  bash scripts/ci/fetch-design-pack.sh
fi

# 1. The measured coverage, to a fixpoint (the loop publish-data.sh uses: the registry refresh and
#    the coverage derivation read each other).
for _ in 1 2 3; do
  python3 scripts/build-coverage.py >/dev/null
  if python3 scripts/build-coverage.py --check >/dev/null 2>&1; then break; fi
done
python3 scripts/build-coverage.py --check >/dev/null
python3 scripts/build-v2-coverage.py >/dev/null
python3 scripts/build-v2-coverage.py --check >/dev/null

# 2. The pages, rendered from the source Markdown (build-docs hashes the SOURCE documents).
python3 docs/design/scripts/build-docs.py >/dev/null

# 3. The output standard's data file, byte-identical to the seed the pack was generated from (the
#    publish path does the same; it is not a snapshot output and the ref's copy may predate a seed
#    change on this branch).
python3 - "$root" <<'PY'
import json, sys
from pathlib import Path

root = Path(sys.argv[1])
seed = json.loads((root / "seed/output-standard.json").read_text(encoding="utf-8"))
target = root / "docs/design/data/output-standard.js"
target.write_text(
    "window.CONVEYOR_OUTPUT_STANDARD = "
    + json.dumps(seed, indent=2, ensure_ascii=False)
    + ";\n",
    encoding="utf-8",
)
PY

# 4. The standards record, its pages and the register global; its manifest rehash is the last
#    write, so the index names every data file's final bytes. CONVEYOR_BIN is deliberately unset:
#    the build path never requires a compiled binary (repin-manifest.py attests the same bytes).
docs/design/scripts/publish-standards.sh >/dev/null

echo "build-design-pack: pack regenerated from source (coverage, pages, standards, manifest)"
