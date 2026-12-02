#!/usr/bin/env bash
# #1215 P2.2 and P2.1's transport, proved without the committed pack:
#
#   1. a seeded regression in SOURCE (an action v2.js invokes that no registry carries) still
#      fails the source-derived coverage check, by name, when the pack is a build output — the
#      gate regenerates coverage from the seeded tree before checking it;
#   2. build-design-pack-ref.sh carries the pack and never the source scripts, so a fetch of the
#      rolling ref cannot overwrite a branch's source with main's.
#
# The test runs in a detached worktree: it seeds source, and the checked-out tree's pack is
# replaced by the pack the parent gate just regenerated (no second 40 s render).
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

# build-design-pack-ref.sh's `git commit-tree` needs an identity, and the caller owns it. A
# GitHub runner has none: `fatal: empty ident name` (measured 2026-12-02, PR #1273). Same
# pattern as record_ref.sh.
export GIT_AUTHOR_NAME="design-pack-ref test"
export GIT_AUTHOR_EMAIL="design-pack-ref@example.invalid"
export GIT_COMMITTER_NAME="design-pack-ref test"
export GIT_COMMITTER_EMAIL="design-pack-ref@example.invalid"

tmp="$(mktemp -d "${TMPDIR:-/tmp}/design-pack-test.XXXXXX")"
wt="$tmp/wt"
cleanup() {
  git worktree remove --force "$wt" >/dev/null 2>&1 || true
  rm -rf "$tmp"
}
trap cleanup EXIT

git worktree add -q --detach "$wt" HEAD

# Carry the build output the gate regenerated in the parent tree. The tracked inputs
# (actions.json, issues.json) already come from the worktree's checkout.
mkdir -p "$wt/docs/design/data" "$wt/docs/design/docs" "$wt/docs/evidence"
rsync -a --delete "$root/docs/design/data/" "$wt/docs/design/data/"
rsync -a --delete "$root/docs/design/docs/" "$wt/docs/design/docs/"
for f in \
  conformance-gap-register.json \
  conformance-gap-register.md \
  rework-register.json \
  standards-findings.json; do
  [ -f "$root/docs/evidence/$f" ] && cp "$root/docs/evidence/$f" "$wt/docs/evidence/$f"
done

# 1. Seed the regression in source. The coverage check derives actions_invoked from v2.js and
#    refuses any name the registry (actions.json) does not carry.
printf '\n// seeded regression: an action no registry carries\nC.action("seeded.bogus_action");\n' \
  >> "$wt/docs/design/v2.js"
(
  cd "$wt"
  python3 scripts/build-coverage.py >/dev/null
)
if (cd "$wt" && node docs/design/scripts/check-coverage.cjs) >"$tmp/check.out" 2>&1; then
  echo "FAIL: the coverage check accepted a seeded unknown action without a committed pack" >&2
  cat "$tmp/check.out" >&2
  exit 1
fi
if ! grep -q 'seeded\.bogus_action' "$tmp/check.out"; then
  echo "FAIL: the refusal did not name the seeded action" >&2
  cat "$tmp/check.out" >&2
  exit 1
fi
echo "design_pack_ref: a seeded unknown action is refused by name (no committed pack)"

# 2. The ref carries the build output and nothing of the source scripts.
commit="$(bash scripts/ci/build-design-pack-ref.sh "test: design-pack-live ref")"
git cat-file -e "$commit:docs/design/data/coverage.json"
git cat-file -e "$commit:docs/design/docs/documents.json"
if git ls-tree -r --name-only "$commit" | grep -qx 'docs/design/scripts/build-docs.py'; then
  echo "FAIL: the ref carries a source script; a fetch would overwrite the branch's copy" >&2
  exit 1
fi
if git ls-tree -r --name-only "$commit" | grep -qx 'docs/design/v2.js'; then
  echo "FAIL: the ref carries authored source; a fetch would overwrite the branch's copy" >&2
  exit 1
fi
echo "design_pack_ref: the ref carries the pack, never the source"
