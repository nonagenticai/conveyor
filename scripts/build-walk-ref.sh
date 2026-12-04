#!/usr/bin/env bash
# Build the commit `walk-live` points at, from the generated coverage file. The tree must carry
# the nested path the instrument reads (`docs/evidence/walk-coverage.json`). `git mktree` refuses
# a path containing a slash — it does not build subtrees — so the one call that can write this
# tree is a temporary index (the build-record-ref.sh pattern, #1195).
#
# Usage: build-walk-ref.sh <walk-coverage.json> <commit message>
# Prints the commit sha. The caller owns the ref update and the identity env.
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: $0 <walk-coverage.json> <commit message>" >&2; exit 2; }
coverage=$1
message=$2
blob=$(git hash-object -w "$coverage")
index=$(mktemp "${TMPDIR:-/tmp}/walk-index.XXXXXX")
trap 'rm -f "$index"' EXIT
GIT_INDEX_FILE="$index" git read-tree --empty
GIT_INDEX_FILE="$index" git update-index --add --cacheinfo "100644,$blob,docs/evidence/walk-coverage.json"
tree=$(GIT_INDEX_FILE="$index" git write-tree)
git commit-tree "$tree" -m "$message"
