#!/usr/bin/env bash
# resolve-design-pack-data.sh — resolve the immutable design-pack data snapshot for a PR
# (#3463, #3590).
#
# Two pin sources, in order:
#   1. Snapshot-refresh pin: when the worktree carries docs/evidence/design-pack-snapshot-pin.json
#      (schema design-pack-snapshot-pin/v1), resolve its bundle_commit after validating the file
#      and its bundle manifest sha256. The pin names one immutable bundle commit, so a PR that
#      regenerated records from a refreshed snapshot is validated against exactly that bundle and
#      a concurrent publish cannot change it (#3463). A malformed pin, a manifest sha mismatch, or
#      a commit that is not a data+docs bundle is refused (exit 1); an unreachable pin commit warns
#      and falls through to the base-tag resolution below.
#   2. Base pin: the design-pack publisher (archived in conveyor#4578; existing tags remain)
#      tagged every
#      snapshot it publishes as refs/tags/design-pack-data-at/<main-sha>, pointing at the
#      published pack commit. A PR gate resolves its base — PACK_BASE_SHA (the
#      pull_request/merge_group base, or github.sha on a main push) or, locally, the merge-base
#      of HEAD and origin/main — to the tag at that commit, or, when the base commit itself has
#      no tag yet, to the nearest first-parent ancestor tag. A tag never moves: a later publish
#      creates a new tag and cannot change what an older base resolves to. That is what stops a
#      concurrent session's publish from changing the snapshot every other PR is validated
#      against (measured 2026-12-23: PR #3435's design-data gate went red when
#      refs/heads/design-pack-data moved to a bundle carrying ADR 0041 and 2,209 outputs that
#      main did not have).
#
# The staging branch refs/heads/design-pack-data is publisher INPUT only and is never resolved
# here: PR gates must not read it. A pin's bundle_ref is fetched only to make its immutable
# bundle_commit object reachable, and only that exact commit is accepted.
#
# Prints the bundle commit SHA on stdout and exits 0 when a pinned or tagged snapshot is found.
# Exits 3 when no design-pack-data-at tag exists at or below the base; the caller then carries
# the workflow-published design-pack-live data half (the pre-rollout bootstrap path).
# Exits 1 on a usage, pin or repository error.
#
# Usage: scripts/ci/resolve-design-pack-data.sh [--base <commit>] [--offline]
#   --base <commit>  the base commit to pin to (default: $PACK_BASE_SHA, else merge-base with
#                    origin/main, else HEAD)
#   --offline        never fetch tags or the pin commit from origin (hermetic tests; local only)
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
      sed -n '2,/^set -euo pipefail/p' "$0"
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

# #3590: the snapshot-refresh pin takes precedence over the base tag. It names the exact immutable
# bundle commit the refresh PR's records were generated from, so the branch's gates validate
# against that bundle and a concurrent publish cannot change it (#3463 preserved). A malformed
# pin, a manifest sha mismatch, or a non-bundle commit is refused; an unreachable pin commit
# warns and falls through to the base-tag resolution below.
pin_file="docs/evidence/design-pack-snapshot-pin.json"
if [ -f "$pin_file" ]; then
  pin_values="$(python3 -I - "$pin_file" <<'PY'
import json
import re
import sys
from pathlib import Path

path = sys.argv[1]


def refuse(reason: str) -> None:
    print(f"resolve-design-pack-data: {path}: {reason}", file=sys.stderr)
    sys.exit(1)


try:
    raw = Path(path).read_text(encoding="utf-8")
except (OSError, UnicodeDecodeError) as error:
    refuse(f"cannot be read: {error}")
try:
    pin = json.loads(raw)
except json.JSONDecodeError as error:
    refuse(f"does not parse as JSON: {error}")
if not isinstance(pin, dict):
    refuse("must be a JSON object")
if pin.get("schema") != "design-pack-snapshot-pin/v1":
    refuse(f"schema is {pin.get('schema')!r}, expected 'design-pack-snapshot-pin/v1'")
commit = pin.get("bundle_commit")
if not isinstance(commit, str) or not re.fullmatch(r"[0-9a-fA-F]{40}", commit):
    refuse(f"bundle_commit must be a 40-hex commit sha, got {commit!r}")
sha = pin.get("bundle_manifest_sha256")
if not isinstance(sha, str) or not re.fullmatch(r"[0-9a-fA-F]{64}", sha):
    refuse(f"bundle_manifest_sha256 must be a 64-hex sha256, got {sha!r}")
ref = pin.get("bundle_ref")
if ref is not None and (not isinstance(ref, str) or not ref.startswith("refs/heads/")):
    refuse(f"bundle_ref must be a refs/heads/ ref, got {ref!r}")
outputs = pin.get("outputs")
if outputs is not None and (isinstance(outputs, bool) or not isinstance(outputs, int)):
    refuse(f"outputs must be an integer, got {outputs!r}")
print(commit.lower())
print(sha.lower())
print(ref or "")
PY
)" || exit 1
  bundle_commit=""
  bundle_sha=""
  bundle_ref=""
  {
    IFS= read -r bundle_commit
    IFS= read -r bundle_sha
    IFS= read -r bundle_ref
  } <<<"$pin_values"

  if ! git cat-file -e "${bundle_commit}^{commit}" 2>/dev/null; then
    if [ "$offline" = 0 ] && git remote get-url origin >/dev/null 2>&1; then
      if [ -n "$bundle_ref" ]; then
        # Fetch the staging ref so the immutable pin commit object becomes reachable. The ref tip
        # may have moved on; only the exact bundle_commit is accepted below.
        git fetch -q origin "+${bundle_ref}:refs/remotes/origin/design-pack-snapshot" 2>/dev/null || true
      fi
      if ! git cat-file -e "${bundle_commit}^{commit}" 2>/dev/null; then
        git fetch -q origin "$bundle_commit" 2>/dev/null || true
      fi
    fi
  fi

  if ! git cat-file -e "${bundle_commit}^{commit}" 2>/dev/null; then
    echo "resolve-design-pack-data: warning: $pin_file pins bundle commit $bundle_commit, which is not reachable locally or from origin; falling back to design-pack-data-at tag resolution" >&2
  else
    if ! git cat-file -e "${bundle_commit}:docs/design/data/manifest.json" 2>/dev/null; then
      echo "resolve-design-pack-data: $pin_file: bundle commit $bundle_commit carries no docs/design/data/manifest.json" >&2
      exit 1
    fi
    if ! git cat-file -e "${bundle_commit}:docs/design/docs" 2>/dev/null; then
      echo "resolve-design-pack-data: $pin_file: bundle commit $bundle_commit carries no docs/design/docs" >&2
      exit 1
    fi
    actual_sha="$(git show "${bundle_commit}:docs/design/data/manifest.json" | python3 -I -c 'import hashlib, sys; print(hashlib.sha256(sys.stdin.buffer.read()).hexdigest())')"
    if [ "$actual_sha" != "$bundle_sha" ]; then
      echo "resolve-design-pack-data: $pin_file: bundle_manifest_sha256 $bundle_sha does not match $bundle_commit docs/design/data/manifest.json ($actual_sha)" >&2
      exit 1
    fi
    printf '%s\n' "$bundle_commit"
    exit 0
  fi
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
