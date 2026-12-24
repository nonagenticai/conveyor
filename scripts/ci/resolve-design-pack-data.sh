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
# here as a bundle to install. Its tip is read in ONE case only: to verify that the bundle commit
# a PR explicitly pins in docs/evidence/design-pack/pin.json is reachable from (or equal to) it.
#
# Tracked pin file — docs/evidence/design-pack/pin.json (checked BEFORE the base-tag walk):
#   {"schema": "design-pack-pin/v1", "bundle": "<40-hex lowercase commit sha>", "reason": "..."}
# A register-advancing PR may commit a bundle built for its new register that is newer than any
# tag at its base. It names that immutable bundle commit in the pin file; the resolver prints the
# pinned commit when it is a commit in this repository AND is reachable from (or equal to) the
# staging tip refs/remotes/origin/design-pack-data (offline: remote-tracking then refs/heads;
# online: fetched first, falling back to refs/heads when origin is unreachable). A malformed pin
# file, a pinned commit that is absent from the object store, an unresolved staging ref, or a
# pinned commit not reachable from the staging tip each fail closed with exit 1 — never a silent
# fall back to a tag or an arbitrary sha.
#
# When the pin file is absent the behaviour is unchanged: the highest-priority snapshot is the
# refs/tags/design-pack-data-at/<main-sha> tag at the base commit, or the nearest first-parent
# ancestor tag. The staging branch is never installed as a ref; the bootstrap caller resolves its
# tip to a commit itself.
#
# Prints the bundle commit SHA on stdout and exits 0 when a pinned or tagged snapshot is found.
# Exits 3 when no pin file exists and no design-pack-data-at tag exists at or below the base; the
# caller then carries the workflow-published design-pack-live data half (the pre-rollout
# bootstrap path).
# Exits 1 on a usage, malformed-pin, unreachable-pin or repository error.
#
# Usage: scripts/ci/resolve-design-pack-data.sh [--base <commit>] [--offline]
#   --base <commit>  the base commit to pin to (default: $PACK_BASE_SHA, else merge-base with
#                    origin/main, else HEAD)
#   --offline        never fetch tags or refs from origin (hermetic tests; local refs only)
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
      sed -n '2,45p' "$0"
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

# Tracked PR pin file: an immutable bundle commit a register-advancing PR pins explicitly.
pin_file="$root/docs/evidence/design-pack/pin.json"
if [ -e "$pin_file" ]; then
  # Strict parse: JSON object, exact schema, full 40-hex lowercase bundle sha, known keys only.
  # Any defect fails closed (exit 1) — never fall through to the base-tag walk.
  pin_sha="$(python3 -I - "$pin_file" <<'PY'
import json
import re
import sys
from pathlib import Path

path = Path(sys.argv[1])


def refuse(message: str) -> None:
    print(f"resolve-design-pack-data: pin file {path}: {message}", file=sys.stderr)
    sys.exit(1)


try:
    raw = path.read_text(encoding="utf-8")
except OSError as error:
    refuse(f"cannot be read: {error}")
try:
    data = json.loads(raw)
except json.JSONDecodeError as error:
    refuse(f"is not valid JSON: {error}")
if not isinstance(data, dict):
    refuse("must be a JSON object")
allowed = {"schema", "bundle", "reason"}
unknown = sorted(set(data) - allowed)
if unknown:
    refuse(f"has unknown key(s): {', '.join(unknown)}")
missing = sorted(allowed - set(data))
if missing:
    refuse(f"is missing required key(s): {', '.join(missing)}")
if data["schema"] != "design-pack-pin/v1":
    refuse(f"schema is {data['schema']!r}, expected 'design-pack-pin/v1'")
bundle = data["bundle"]
if not isinstance(bundle, str) or re.fullmatch(r"[0-9a-f]{40}", bundle) is None:
    refuse(f"bundle is {bundle!r}, expected a full 40-hex lowercase commit sha")
reason = data["reason"]
if not isinstance(reason, str) or not reason.strip():
    refuse("reason must be a non-empty string")
print(bundle)
PY
)" || exit 1

  # Resolve the staging tip: offline uses the local remote-tracking ref then the local head;
  # online fetches the remote-tracking ref first and, if origin is unreachable, prefers the
  # local refs/heads staging tip over a stale remote-tracking ref.
  staging_candidates="refs/remotes/origin/design-pack-data refs/heads/design-pack-data"
  if [ "$offline" = 0 ] && git remote get-url origin >/dev/null 2>&1; then
    if git fetch -q --no-tags origin "+refs/heads/design-pack-data:refs/remotes/origin/design-pack-data" 2>/dev/null; then
      staging_candidates="refs/remotes/origin/design-pack-data refs/heads/design-pack-data"
    else
      staging_candidates="refs/heads/design-pack-data refs/remotes/origin/design-pack-data"
    fi
  fi
  staging_ref=""
  for candidate in $staging_candidates; do
    if git rev-parse --verify --quiet "${candidate}^{commit}" >/dev/null 2>&1; then
      staging_ref="$candidate"
      break
    fi
  done
  if [ -z "$staging_ref" ]; then
    echo "resolve-design-pack-data: pin file $pin_file names $pin_sha, but neither refs/remotes/origin/design-pack-data nor refs/heads/design-pack-data resolves" >&2
    exit 1
  fi
  staging_tip="$(git rev-parse --verify "${staging_ref}^{commit}")"

  # The pinned commit must be a local commit object; fetch it by sha when online and missing.
  if ! git cat-file -e "${pin_sha}^{commit}" 2>/dev/null; then
    if [ "$offline" = 0 ] && git remote get-url origin >/dev/null 2>&1; then
      git fetch -q --no-tags origin "$pin_sha" 2>/dev/null || true
    fi
    if ! git cat-file -e "${pin_sha}^{commit}" 2>/dev/null; then
      echo "resolve-design-pack-data: pin file $pin_file names $pin_sha, which is not a commit in this repository" >&2
      exit 1
    fi
  fi

  # Reachability rule: the pinned bundle commit must be reachable from (or equal to) the
  # staging tip; otherwise the pin names a bundle no publish has carried. Fail closed.
  if ! git merge-base --is-ancestor "$pin_sha" "$staging_tip" 2>/dev/null; then
    echo "resolve-design-pack-data: pin file $pin_file names $pin_sha, which is not reachable from $staging_ref ($staging_tip); push the pinned bundle commit to refs/heads/design-pack-data first" >&2
    exit 1
  fi
  printf '%s\n' "$pin_sha"
  exit 0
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
