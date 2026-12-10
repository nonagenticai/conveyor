#!/usr/bin/env bash
# Build the commit refs/heads/design-pack-live points at, from the working tree's pack. The caller
# owns the ref update and the identity env (the build-walk-ref.sh / build-record-ref.sh pattern,
# #1195). The tree is built in a temporary index so the repository's own index is never touched.
#
# What the ref carries: the build output only — docs/design/data (the tracked inputs included, so
# the index is complete for a reader), docs/design/docs, and the four published evidence files
# when present. It never carries docs/design/scripts or the pack's Markdown: those are source, and
# a fetch must never overwrite a branch's copy with main's.
#
# Usage: scripts/ci/build-design-pack-ref.sh "<commit message>"
# Prints the commit sha.
set -euo pipefail
[ "$#" -eq 1 ] || { echo "usage: $0 '<commit message>'" >&2; exit 2; }
message=$1

root="$(git rev-parse --show-toplevel)"
cd "$root"
for path in docs/design/data docs/design/docs; do
  [ -d "$path" ] || { echo "build-design-pack-ref: no $path — run build-design-pack.sh" >&2; exit 1; }
done

# #2043: the honest delivery assessment. It reads the materialised pack, the control
# snapshot the publish job writes before this script, and GitHub when a token is present.
# It pins its own manifest entry; the check then attests the whole index, so an unlisted
# data file can never reach the ref. A source it cannot read is NOT MEASURED in the
# output, never fabricated.
# stdout carries the commit sha and nothing else: the caller captures this script's output and
# feeds it to `git cat-file`. Both steps report on stderr.
python3 -I scripts/ci/design-pack-assessment.py \
  --pack docs/design --out docs/design/data/assessment.json --pin-manifest >&2
python3 docs/design/scripts/repin-manifest.py --data-dir docs/design/data --check >&2

index="$(mktemp "${TMPDIR:-/tmp}/design-pack-index.XXXXXX")"
trap 'rm -f "$index"' EXIT
GIT_INDEX_FILE="$index" git read-tree --empty
GIT_INDEX_FILE="$index" git add -f -A docs/design/data docs/design/docs

for f in \
  docs/evidence/conformance-gap-register.json \
  docs/evidence/conformance-gap-register.md \
  docs/evidence/rework-register.json \
  docs/evidence/standards-findings.json; do
  [ -f "$f" ] || continue
  blob="$(git hash-object -w "$f")"
  GIT_INDEX_FILE="$index" git update-index --add --cacheinfo "100644,$blob,$f"
done

tree="$(GIT_INDEX_FILE="$index" git write-tree)"
git commit-tree "$tree" -m "$message"
