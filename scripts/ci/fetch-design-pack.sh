#!/usr/bin/env bash
# Materialise the design pack — a build output, published to refs/heads/design-pack-live — at the
# paths its readers use. Stage 2 of the derived-state kata (#1215): branches carry source only, so
# a fresh checkout has the tracked inputs and none of the generated pack.
#
# Source, in order (the first that carries docs/design/data/manifest.json):
#   1. $PACK_REF (default refs/heads/design-pack-live), fetched from origin unless --offline;
#   2. origin/main — before the change merged, the pack is still in main's tree;
#   3. origin/main^ — after the change merged, the parent still carries it;
#   4. HEAD^ — a local checkout whose parent carries it.
#
# PACK_REQUIRE_REF=1 is strict mode, for the publish workflow's leased push: the fetch of
# $PACK_REF (unless --offline) must succeed and that ref must carry the pack, or the script exits
# 1. There is no origin/main~N or HEAD^ fallback — the rebuild must consume exactly the ref the
# lease names, never a bootstrap base the lease cannot see.
#
# Usage: scripts/ci/fetch-design-pack.sh [--offline] [--check]
#   --offline  never touch the network; use a local ref only
#   --check    print the source that would be used; write nothing
#
# What it replaces: docs/design/docs wholesale, every generated docs/design/data file, and the
# four published evidence files. The tracked input actions.json is never touched — it is the
# branch's, and build-design-pack.sh rehashes the manifest over it.
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

ref="${PACK_REF:-refs/heads/design-pack-live}"
offline=0
check=0
for arg in "$@"; do
  case "$arg" in
    --offline) offline=1 ;;
    --check) check=1 ;;
    -h|--help) sed -n '2,23p' "$0"; exit 0 ;;
    *) echo "fetch-design-pack: unknown argument: $arg" >&2; exit 2 ;;
  esac
done

has_pack() { git cat-file -e "$1:docs/design/data/manifest.json" 2>/dev/null; }

require_ref="${PACK_REQUIRE_REF:-0}"

if [ "$offline" = 0 ]; then
  if [ "$require_ref" = 1 ]; then
    if ! git fetch -q origin "+$ref:$ref"; then
      echo "fetch-design-pack: PACK_REQUIRE_REF=1 but fetching $ref from origin failed" >&2
      exit 1
    fi
  else
    git fetch -q origin "+$ref:$ref" 2>/dev/null || true
  fi
fi

# Pin the ref to the commit it names NOW (#1675): the fetch above moved it, and a later read
# of the branch name can move it again. The archive below reads this SHA, so the pack a run
# validates and the pack it would publish are one immutable tree, and the log names it.
ref_sha=""
if git rev-parse --verify --quiet "$ref^{commit}" >/dev/null; then
  ref_sha="$(git rev-parse "$ref^{commit}")"
fi

if [ "$require_ref" = 1 ]; then
  # Strict: the leased base only. A fallback here would let the publish job build a pack from
  # one commit and lease the push on another. The SHA was resolved from the fetch above.
  if [ -z "$ref_sha" ] || ! has_pack "$ref_sha"; then
    echo "fetch-design-pack: PACK_REQUIRE_REF=1 but $ref is absent locally or carries no docs/design/data/manifest.json" >&2
    exit 1
  fi
  candidates=("$ref_sha")
else
  # origin/main~N: the merge that removed the pack from main is not always the tip when a later
  # push reached the publish job first — walk back to the commit that still carries it.
  candidates=("${ref_sha:-$ref}" refs/remotes/origin/main)
  for n in 1 2 3 4 5; do candidates+=("refs/remotes/origin/main~$n"); done
  candidates+=("HEAD^")
fi

source=""
for candidate in "${candidates[@]}"; do
  if git rev-parse --verify --quiet "$candidate^{commit}" >/dev/null && has_pack "$candidate"; then
    source="$candidate"
    break
  fi
done
if [ -z "$source" ]; then
  echo "fetch-design-pack: no pack source — tried $ref, origin/main~0..5, HEAD^" >&2
  echo "  fetch the ref (git fetch origin $ref:$ref) or seed it from a commit that carries the pack" >&2
  exit 1
fi
if [ "$check" = 1 ]; then
  echo "fetch-design-pack: source $source ($(git rev-parse "$source^{commit}"))"
  exit 0
fi

# Replace only the build output; the tracked inputs are the branch's.
rm -rf docs/design/docs
find docs/design/data -maxdepth 1 -type f ! -name actions.json -delete
for f in \
  docs/evidence/conformance-gap-register.json \
  docs/evidence/conformance-gap-register.md \
  docs/evidence/rework-register.json \
  docs/evidence/standards-findings.json; do
  rm -f "$f"
done

mkdir -p docs/design/data docs/design/docs docs/evidence
paths=(docs/design/data docs/design/docs)
for f in \
  docs/evidence/conformance-gap-register.json \
  docs/evidence/conformance-gap-register.md \
  docs/evidence/rework-register.json \
  docs/evidence/standards-findings.json; do
  if git cat-file -e "$source:$f" 2>/dev/null; then paths+=("$f"); fi
done

git archive --format=tar "$source" -- "${paths[@]}" \
  ':(exclude)docs/design/data/actions.json' \
  ':(exclude)*/issues.json' \
  ':(exclude)docs/design/data/assessment.json' \
  | tar -x -C "$root"

# #4366: the studio's rendered Markdown document site was removed with the mock UI. An older
# pack ref still carries those rendered pages under docs/design/docs; the data path the app
# serves is only the standards pages, the top-level published output pages and the generated
# indexes. Drop the legacy rendered HTML pages after extraction so the build output matches
# check-docs.cjs and the served design path.
find docs/design/docs -type f -name '*.html' \
  ! -path 'docs/design/docs/standards/*' \
  ! -path 'docs/design/docs/output-*.html' -delete
find docs/design/docs -mindepth 1 -type d -empty -delete

# The standalone issue registry is retired (conveyor#4369); an older ref's manifest still lists
# it, and check-data/repin-manifest refuse a listed file that is absent. Drop that entry, and the
# delivery assessment that no screen reads and nothing generates since conveyor#4578.
python3 -I - "$root/docs/design/data/manifest.json" <<'PY'
import json
import os
import sys

path = sys.argv[1]
if os.path.exists(path):
    with open(path, encoding="utf-8") as handle:
        manifest = json.load(handle)
    files = manifest.get("files") or []
    kept = [entry for entry in files if entry.get("path") not in ("issues.json", "assessment.json")]
    if len(kept) != len(files):
        manifest["files"] = kept
        with open(path, "w", encoding="utf-8") as handle:
            handle.write(json.dumps(manifest, indent=2, sort_keys=True, ensure_ascii=False) + "\n")
        print(f"fetch-design-pack: dropped retired registry manifest entry ({len(files) - len(kept)})")
PY

echo "fetch-design-pack: pack from $source ($(git rev-parse "$source^{commit}"))"
