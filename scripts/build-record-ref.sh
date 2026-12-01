#!/usr/bin/env bash
# Build the commit `record-live` points at, from two record files. The tree must carry the nested
# paths the app's raw URL reads (`docs/design/data/standards.{json,js}`). `git mktree` refuses a
# path containing a slash — it does not build subtrees — so the one call that can write this tree
# is a temporary index (#1022 audit, measured 2026-11-30).
#
# Usage: build-record-ref.sh <standards.json> <standards.js> <commit message>
# Prints the commit sha. The caller owns the ref update and the identity env.
set -euo pipefail
[ "$#" -eq 3 ] || { echo "usage: $0 <standards.json> <standards.js> <commit message>" >&2; exit 2; }
json_path=$1
js_path=$2
message=$3
json=$(git hash-object -w "$json_path")
js=$(git hash-object -w "$js_path")
index=$(mktemp "${TMPDIR:-/tmp}/record-index.XXXXXX")
trap 'rm -f "$index"' EXIT
GIT_INDEX_FILE="$index" git read-tree --empty
GIT_INDEX_FILE="$index" git update-index --add --cacheinfo "100644,$json,docs/design/data/standards.json"
GIT_INDEX_FILE="$index" git update-index --add --cacheinfo "100644,$js,docs/design/data/standards.js"
tree=$(GIT_INDEX_FILE="$index" git write-tree)
git commit-tree "$tree" -m "$message"
