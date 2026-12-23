#!/usr/bin/env bash
# resolve-design-pack-data.sh — resolve the immutable design-pack data snapshot pinned to a
# PR's base commit (#3463).
#
# The main-only publisher (.github/workflows/design-pack-publish.yml) tags every snapshot it
# publishes as refs/tags/design-pack-data-at/<main-sha>, pointing at the published pack commit.
# A PR gate resolves its base — PACK_BASE_SHA (the pull_request/merge_group base, or
# github.sha on a main push) or, locally, the merge-base of HEAD and origin/main — to the tag
# at that commit, or, when the base commit itself has no tag yet, to the nearest first-parent
# ancestor tag. A tag never moves: a later publish creates a new tag and cannot change what an
# older base resolves to. That is what stops a concurrent session's publish from changing the
# snapshot every other PR is validated against (measured 2026-12-23: PR #3435's design-data gate
# went red when refs/heads/design-pack-data moved to a bundle carrying ADR 0041 and 2,209
# outputs that main did not have).
#
# The staging branch refs/heads/design-pack-data is publisher INPUT only and is never resolved
# here: PR gates must not read it.
#
# Prints the bundle commit SHA on stdout and exits 0 when a tagged snapshot is found.
# Exits 3 when no design-pack-data-at tag exists at or below the base; the caller then carries
# the workflow-published design-pack-live data half (the pre-rollout bootstrap path).
# Exits 1 on a usage or repository error.
#
# Usage: scripts/ci/resolve-design-pack-data.sh [--base <commit>] [--offline]
#   --base <commit>  the base commit to pin to (default: $PACK_BASE_SHA, else merge-base with
#                    origin/main, else HEAD)
#   --offline        never fetch tags from origin (hermetic tests; local tags only)
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

base="${PACK_BASE_SHA:-}"
offline=0
while [ "$#" -gt 0 ]; do
  case "$1" in
    --base)
      [ "$#" -ge 2 ] || { echo "resolve-design-pack-data: --base needs a commit" >&2; exit 2; }
      base="$2"
      shift 2
      ;;
    --offline)
      offline=1
      shift
      ;;
    -h | --help)
      sed -n '2,28p' "$0"
      exit 0
      ;;
    *)
      echo "resolve-design-pack-data: unknown argument: $1" >&2
      exit 2
      ;;
  esac
done

if [ -z "$base" ]; then
  if git rev-parse --verify --quiet refs/remotes/origin/main >/dev/null; then
    base="$(git merge-base HEAD refs/remotes/origin/main)"
  else
    base="$(git rev-parse HEAD)"
  fi
fi
base_sha="$(git rev-parse --verify --quiet "${base}^{commit}" || true)"
if [ -z "$base_sha" ] && [ "$offline" = 0 ] && git remote get-url origin >/dev/null 2>&1; then
  # A shallow clone may not carry the base commit yet; fetch it before giving up.
  git fetch -q --no-tags origin "$base" 2>/dev/null || true
  base_sha="$(git rev-parse --verify --quiet "${base}^{commit}" || true)"
fi
if [ -z "$base_sha" ]; then
  echo "resolve-design-pack-data: base $base does not resolve to a commit" >&2
  exit 1
fi

if [ "$offline" = 0 ] && git remote get-url origin >/dev/null 2>&1; then
  # Best effort: an unreachable origin keeps the local tags already fetched.
  git fetch -q --no-tags origin "+refs/tags/design-pack-data-at/*:refs/tags/design-pack-data-at/*" 2>/dev/null || true
fi

tags_file="$(mktemp "${TMPDIR:-/tmp}/design-pack-pin-tags.XXXXXX")"
trap 'rm -f "$tags_file"' EXIT

# One line per tag: "<main sha from the tag name> <bundle commit the tag points at>".
# The tag name carries the main commit the snapshot was published for; the tag object is the
# published bundle commit (annotated tags dereference via *objectname).
git for-each-ref --format='%(refname) %(objectname) %(*objectname)' 'refs/tags/design-pack-data-at/*' | while IFS=' ' read -r ref object deref; do
  commit="${deref:-$object}"
  if git cat-file -e "${commit}^{commit}" 2>/dev/null; then
    printf '%s %s\n' "${ref#refs/tags/design-pack-data-at/}" "$(git rev-parse "${commit}^{commit}")"
  fi
done >"$tags_file"

if [ ! -s "$tags_file" ]; then
  exit 3
fi

python3 -I - "$base_sha" "$tags_file" <<'PY'
import subprocess
import sys

base, tags_path = sys.argv[1], sys.argv[2]
tagged = {}
with open(tags_path, encoding="utf-8") as handle:
    for line in handle:
        main_sha, bundle = line.split()
        tagged[main_sha] = bundle
history = subprocess.check_output(["git", "rev-list", "--first-parent", base], text=True)
for commit in history.split():
    if commit in tagged:
        print(tagged[commit])
        sys.exit(0)
sys.exit(3)
PY
