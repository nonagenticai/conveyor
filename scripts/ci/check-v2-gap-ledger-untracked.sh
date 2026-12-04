#!/usr/bin/env bash
# #1364: `docs/evidence/v2-gap-ledger.json` is derived at check time
# (scripts/check-v2-gap-ledger.py), never a branch artefact. A local `--build` is .gitignore'd;
# this check fails the one-source gate if the path is ever tracked on a branch again, or if the
# ignore rule is removed.
#
# The self-test proves the tracked predicate both ways on temporary indexes: a seeded index
# reports the path, an empty index reports nothing. A check that cannot see its subject fails here.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

path=docs/evidence/v2-gap-ledger.json

tracked_in() { # $1 = an index file; empty = this checkout's own index
  if [ -n "${1:-}" ]; then
    GIT_INDEX_FILE=$1 git ls-files -- "$path"
  else
    git ls-files -- "$path"
  fi
}

check() {
  if [ -n "$(tracked_in "")" ]; then
    echo "FAIL: $path is tracked; it is a build output derived at check time, never a branch artefact (#1364)" >&2
    echo "remove it from the index with: git rm --cached $path" >&2
    return 1
  fi
  if ! git check-ignore -q -- "$path"; then
    echo "FAIL: $path is not ignored; .gitignore must name it (#1364)" >&2
    return 1
  fi
  echo "ok: $path is not tracked and is ignored"
}

self_test() {
  local tmp with_index without_index blob fail=0
  tmp=$(mktemp -d "${TMPDIR:-/tmp}/gap-ledger-index.XXXXXX")
  with_index=$tmp/with
  without_index=$tmp/without
  blob=$(git hash-object -w --stdin </dev/null)
  GIT_INDEX_FILE=$with_index git read-tree --empty
  GIT_INDEX_FILE=$with_index git update-index --add --cacheinfo "100644,$blob,$path"
  GIT_INDEX_FILE=$without_index git read-tree --empty
  if [ -n "$(tracked_in "$with_index")" ]; then
    echo "ok: a tracked path is detected"
  else
    echo "FAIL: a tracked path was not detected"
    fail=1
  fi
  if [ -z "$(tracked_in "$without_index")" ]; then
    echo "ok: an untracked path is not reported"
  else
    echo "FAIL: an untracked path was reported"
    fail=1
  fi
  rm -rf "$tmp"
  return "$fail"
}

case "${1:-}" in
  --self-test) self_test ;;
  "") check ;;
  *)
    echo "usage: $0 [--self-test]" >&2
    exit 2
    ;;
esac
