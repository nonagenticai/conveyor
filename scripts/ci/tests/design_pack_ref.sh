#!/usr/bin/env bash
# #1215 P2.2 and P2.1's transport, proved without the committed pack:
#
#   1. a seeded regression in SOURCE (an action the app shell invokes that no registry carries) still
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

# Mirror the tested tree's tracked changes over the detached HEAD checkout: a local gate can
# run while the branch's changes are still uncommitted, and HEAD alone would test the old
# commit instead of the tree being validated. In CI (clean checkout) the diff is empty.
while IFS= read -r -d '' path; do
  mkdir -p "$wt/$(dirname "$path")"
  cp "$root/$path" "$wt/$path"
done < <(git diff --no-renames --name-only --diff-filter=ACMR -z HEAD)
while IFS= read -r -d '' path; do
  rm -f "$wt/$path"
done < <(git diff --no-renames --name-only --diff-filter=D -z HEAD)

# Carry the build output the gate regenerated in the parent tree. The tracked input
# actions.json already comes from the worktree's checkout.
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

# 1. Seed the regression in source. The coverage check derives actions_invoked from the app
#    shell and refuses any name the registry (actions.json) does not carry.
printf '\n// seeded regression: an action no registry carries\nlet _seeded = ctx.has_action("seeded.bogus_action");\n' \
  >> "$wt/apps/web/src/app.rs"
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
git cat-file -e "$commit:docs/design/docs/standards/index.html"
if git ls-tree -r --name-only "$commit" | grep -qx 'docs/design/scripts/publish-standards.sh'; then
  echo "FAIL: the ref carries a source script; a fetch would overwrite the branch's copy" >&2
  exit 1
fi
if git ls-tree -r --name-only "$commit" | grep -qx 'docs/design/scope.js'; then
  echo "FAIL: the ref carries authored source; a fetch would overwrite the branch's copy" >&2
  exit 1
fi
echo "design_pack_ref: the ref carries the pack, never the source"

# 3. A stale lease never clobbers the ref (#1446). The rolling ref has two writers — the
#    main-push workflow and publish-data.sh — so each push leases the value its pack was built
#    on. A ref moved after that read must be refused, and the mover's content must survive.
#    Binds #1494-P4.1: the test runs in the shallow checkout the publish workflow uses.
#
# @verify=P1510.1 — the seed is a root commit, not HEAD, so this passes in the publish
# workflow's shallow checkout (fetch-depth: 2); a shallow HEAD is refused on push.
bare="$tmp/remote.git"
pref=refs/heads/design-pack-live
# Pushes here target a throwaway bare repo, never a forge: the repository's pre-push hook is not
# part of this transport test. An empty hooks directory keeps it out of the way.
mkdir -p "$tmp/no-hooks"
git init -q --bare "$bare"
# The seed is a root commit, not HEAD: the publish workflow checks out shallow
# (`fetch-depth: 2`), and git refuses to push a shallow HEAD into an empty remote
# ("shallow update not allowed", measured on main 251640e2b). A root commit has no missing
# parents, so it pushes from any checkout depth; the lease case only needs a base with content.
blob_seed="$(printf 'seed\n' | git hash-object -w --stdin)"
tree_seed="$(printf '100644 blob %s\tmarker.txt\n' "$blob_seed" | git mktree)"
a="$(git commit-tree "$tree_seed" -m "test: the ref's seed")"
git -c core.hooksPath="$tmp/no-hooks" push -q "$bare" "$a:$pref"

# B: the concurrent writer's pack, built on A, carrying its own content.
blob_b="$(printf 'writer-b\n' | git hash-object -w --stdin)"
tree_b="$(printf '100644 blob %s\tmarker.txt\n' "$blob_b" | git mktree)"
b="$(git commit-tree "$tree_b" -p "$a" -m "test: the concurrent writer moved the ref")"
git -c core.hooksPath="$tmp/no-hooks" push -q "$bare" "$b:$pref"

# The pack built on A, pushed with a lease on A: B owns the ref now, so it is refused.
# @verify=P1510.2 — the shallow-safe seed did not weaken the refusal.
blob_stale="$(printf 'writer-a\n' | git hash-object -w --stdin)"
tree_stale="$(printf '100644 blob %s\tmarker.txt\n' "$blob_stale" | git mktree)"
stale="$(git commit-tree "$tree_stale" -p "$a" -m "test: stale-lease attempt")"
if git -c core.hooksPath="$tmp/no-hooks" push -q --force-with-lease="$pref:$a" "$bare" "$stale:$pref" 2>"$tmp/lease.out"; then
  echo "FAIL: a lease on the old value clobbered the moved ref" >&2
  cat "$tmp/lease.out" >&2
  exit 1
fi
if [ "$(git ls-remote "$bare" "$pref" | cut -f1)" != "$b" ]; then
  echo "FAIL: the refused push moved the ref" >&2
  exit 1
fi
echo "design_pack_ref: a stale lease is refused and the moved ref survives"

# Rebuilt on B and leased on B: the push lands and B's content survives.
rebuilt="$(git commit-tree "$tree_b" -p "$b" -m "test: rebuilt on the moved base")"
git -c core.hooksPath="$tmp/no-hooks" push -q --force-with-lease="$pref:$b" "$bare" "$rebuilt:$pref"
if [ "$(git ls-remote "$bare" "$pref" | cut -f1)" != "$rebuilt" ]; then
  echo "FAIL: a leased push on the current value did not land" >&2
  exit 1
fi
if [ "$(git --git-dir="$bare" cat-file -p "$rebuilt:marker.txt")" != "writer-b" ]; then
  echo "FAIL: the concurrent writer's content did not survive the rebuild" >&2
  exit 1
fi
echo "design_pack_ref: a lease on the moved base lands and its content survives"

# 3b. The primitive is not enough: the ONE writer must actually use it (#1446, #1675). Since
#     #1675 publish-data.sh prints the publisher dispatch instead of a working-tree push, so the
#     workflow is the only call site; a revert to a bare `git push --force` would leave the
#     transport test above green while the race returned.
writer=.github/workflows/design-pack-publish.yml
if ! grep -q -- '--force-with-lease' "$root/$writer"; then
  echo "FAIL: $writer pushes without --force-with-lease (#1446)" >&2
  exit 1
fi
if grep -Eq -- '--force([^-]|$)' "$root/$writer"; then
  echo "FAIL: $writer carries a bare --force push (#1446)" >&2
  exit 1
fi
if grep -q -- 'git push --force' "$root/docs/design/scripts/publish-data.sh"; then
  echo "FAIL: publish-data.sh still prints a direct ref push (#1675)" >&2
  exit 1
fi
if ! grep -qF 'gh workflow run design-pack-publish.yml' "$root/docs/design/scripts/publish-data.sh"; then
  echo "FAIL: publish-data.sh does not name the sanctioned publisher dispatch (#1675)" >&2
  exit 1
fi
echo "design_pack_ref: the one writer leases, and publish-data.sh names the dispatch"
