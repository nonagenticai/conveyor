#!/usr/bin/env bash
# Regenerate the design pack from source into the working tree. No database, no wall clock:
# every writer here is deterministic (proved in #1215 — the committed pack reproduced byte for
# byte), so a PR validates the pack it would publish, not a snapshot a branch happened to commit.
#
# Stage 2 of the derived-state kata (#1215): the pack is a build output. The database-derived
# snapshot is produced by `docs/design/scripts/publish-data.sh` and installed into the live ref
# only through the publish workflow's dispatch (#2285, PACK_DATA_REF); this script owns the
# source-derived half and is what the PR gate and the image build run.
#
# Order is load-bearing: the coverage fixpoint first (it rehashes the action registry into
# coverage.json), then the rendered pages and the record's analysis page, then the standards
# record — whose manifest rehash must be last, so the index describes the final bytes.
#
# Usage: scripts/ci/build-design-pack.sh [--no-fetch] [--data-only]
#   --no-fetch   use the pack already in the tree (a previous build/fetch); do not touch origin
#   --data-only  skip the pandoc-rendered pages and analysis HTML; materialise only the data
#                (coverage fixpoint, asset register, output standard, extraction index and the
#                standards record + manifest rehash). The pages come from the fetched pack. Used
#                by checks whose inputs are data only (e.g. the gap-ledger scenario harness on a
#                runner without pandoc).
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

fetch=1
data_only=0
for arg in "$@"; do
  case "$arg" in
    --no-fetch) fetch=0 ;;
    --data-only) data_only=1 ;;
    -h|--help) sed -n '2,21p' "$0"; exit 0 ;;
    *) echo "build-design-pack: unknown argument: $arg" >&2; exit 2 ;;
  esac
done

if ! command -v python3 >/dev/null 2>&1; then
  echo "build-design-pack: python3 is required" >&2
  exit 1
fi
if [ "$data_only" = 0 ] && ! command -v pandoc >/dev/null 2>&1; then
  echo "build-design-pack: pandoc is required — the pages are rendered from source, not committed" >&2
  exit 1
fi

if [ "$fetch" = 1 ]; then
  bash scripts/ci/fetch-design-pack.sh
fi

# 0. Self-heal the output claim set (#3523): an output published in the installed database bundle
#    can reach docs/design/docs/outputs.js before its claim row is merged on main (measured
#    2026-12-23: six closure-review outputs, 2,215 published against 2,209 rows, reding
#    design-pack-publish). Record the derived UNPROVEN row for any output the ledger lacks before
#    the coverage fixpoint reads docs/evidence/claims.json; existing rows are never rewritten.
python3 -I scripts/verify-claims.py --intake-missing-outputs

# 1. The measured coverage, to a fixpoint (the loop publish-data.sh uses: the registry refresh and
#    the coverage derivation read each other).
for _ in 1 2 3; do
  python3 scripts/build-coverage.py >/dev/null
  if python3 scripts/build-coverage.py --check >/dev/null 2>&1; then break; fi
done
python3 scripts/build-coverage.py --check >/dev/null
# #2495: the coverage document carries the claim feed; hold it to the ledger and the registry.
python3 -I scripts/ci/check-claims-feed.py >/dev/null
python3 scripts/build-v2-coverage.py >/dev/null
python3 scripts/build-v2-coverage.py --check >/dev/null

# 1b. The asset-authoring register (#1451): a build output from the record pack, never committed.
#     The hand-written lane prose and the generator marker are the tracked template
#     (scripts/templates/asset-authoring-register.md); the table below the marker is generated.
#     Generated BEFORE the documents step so build-docs renders and hashes it as a source — the
#     published page (docs/design/docs/plans/asset-authoring.html) depends on the file existing.
mkdir -p docs/plans
cp scripts/templates/asset-authoring-register.md docs/plans/asset-authoring.md
python3 -I scripts/model-artefacts.py --coverage --report --format md \
  --out docs/plans/asset-authoring.md >/dev/null

if [ "$data_only" = 0 ]; then
  # 2. The pages, rendered from the source Markdown (build-docs hashes the SOURCE documents).
  python3 docs/design/scripts/build-docs.py >/dev/null

  # 2a. Output provenance (#2857): a pack rendered before the output write path carried commit
  #     provenance has `commit: null` in outputs.js and `unrecorded` on the page. Fill it from the
  #     snapshot manifest's `git_sha` — the commit the snapshot renders its outputs from — and keep
  #     the page attribute in step. The script is idempotent and the final manifest re-pin in
  #     step 5 covers the changed bytes.
  python3 -I scripts/normalize-outputs-provenance.py >/dev/null

  # 3. The record's analysis page (#1405), generated from the materialised pack — never committed.
  #    Its only inputs are docs/design/data/{architecture,programme}.json, and `generated_at` comes
  #    from the pack, so two builds of one pack are byte-identical. The image build copies
  #    docs/design/*.html, so the served page follows the pack at every build.
  python3 -I scripts/model-artefacts.py --coverage --report --format html \
    --out docs/design/output-retrofit-analysis.html >/dev/null
fi

# 4. The output standard's data file, byte-identical to the seed the pack was generated from (the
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

# 4a. The A3 plan projection: `docs/design/programme-plan.js` is the studio's programme view
#     (work packages with their Ready/Blocked needs-graph state, tranches 0-13 and retired 14-17,
#     the owner decisions and the Projects board link). It is derived from the tracked
#     `docs/plans/architecture/a3-remediation-plan.json` and deterministic (no clock, no network),
#     so every pack build follows the plan at main instead of a committed copy that can lag it.
python3 scripts/build-programme-plan.py >/dev/null

# 4b. The proof extraction index (#2423 P2): a build output derived from the committed
#     `proof/generated/**/manifest.json` files, written BEFORE the final manifest rehash so the
#     rehash names it. It depends on no database and no clock: two runs are byte-identical.
python3 -I scripts/proof/extraction-index.py >/dev/null

# 5. The standards record, its pages and the register global; its manifest rehash is the last
#    write, so the index names every data file's final bytes. CONVEYOR_BIN is deliberately unset:
#    the build path never requires a compiled binary (repin-manifest.py attests the same bytes).
#    #2000: the builder is the publisher and carries the register its own audit derives, so a
#    moved seed advances the pack instead of deadlocking on the register the fetched ref can only
#    carry from the previous publish.
PACK_CARRY_REGISTER=1 docs/design/scripts/publish-standards.sh >/dev/null

if [ "$data_only" = 1 ]; then
  echo "build-design-pack: pack data regenerated from source (coverage, register, standards, manifest; pages kept from the fetched pack)"
else
  echo "build-design-pack: pack regenerated from source (coverage, pages, record analysis, standards, manifest)"
fi
