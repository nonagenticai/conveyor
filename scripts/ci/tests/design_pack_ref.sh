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

# 0. The caller's checkout must carry history (#1512). This file is in the shared data list that
#    the required `design-pack` job and the main-push publish both run; the publish workflow
#    checked out `fetch-depth: 2` until 2026-12-04, and part 3's push then failed on every main
#    push with "shallow update not allowed". A shallow caller fails here, by name, instead of at
#    part 3's push. Comment lines are ignored, as in design-pack.sh's workflow-drift check.
#    File-level on purpose: exact for the publish workflow, which has one checkout; the required
#    job's own depth is covered by part 3 running inside it.
#    @verify=DPP.1
matched=0
for wf in .github/workflows/*.yml .github/workflows/*.yaml; do
  [ -f "$wf" ] || continue
  grep -vE '^[[:space:]]*#' "$wf" | grep -qF 'scripts/ci/design-pack.sh --data' || continue
  matched=$((matched + 1))
  if ! grep -qE "^[[:space:]]+fetch-depth:[[:space:]]*['\"]?0['\"]?([[:space:]]|$)" "$wf"; then
    echo "FAIL: $wf runs scripts/ci/design-pack.sh --data without fetch-depth: 0 (#1512)" >&2
    exit 1
  fi
done
if [ "$matched" -eq 0 ]; then
  echo "FAIL: no workflow runs scripts/ci/design-pack.sh --data (#1512)" >&2
  exit 1
fi
echo "design_pack_ref: every workflow running the data list checks out full history"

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

# 3. A stale lease never clobbers the ref (#1446). The rolling ref has two writers — the
#    main-push workflow and publish-data.sh — so each push leases the value its pack was built
#    on. A ref moved after that read must be refused, and the mover's content must survive.
bare="$tmp/remote.git"
pref=refs/heads/design-pack-live
# Pushes here target a throwaway bare repo, never a forge: the repository's pre-push hook is not
# part of this transport test. An empty hooks directory keeps it out of the way.
mkdir -p "$tmp/no-hooks"
git init -q --bare "$bare"
a="$(git rev-parse HEAD)"
git -c core.hooksPath="$tmp/no-hooks" push -q "$bare" "$a:$pref"

# B: the concurrent writer's pack, built on A, carrying its own content.
blob_b="$(printf 'writer-b\n' | git hash-object -w --stdin)"
tree_b="$(printf '100644 blob %s\tmarker.txt\n' "$blob_b" | git mktree)"
b="$(git commit-tree "$tree_b" -p "$a" -m "test: the concurrent writer moved the ref")"
git -c core.hooksPath="$tmp/no-hooks" push -q "$bare" "$b:$pref"

# The pack built on A, pushed with a lease on A: B owns the ref now, so it is refused.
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

# 3b. The primitive is not enough: both call sites must actually use it (#1446). The workflow
#     and publish-data.sh write the same rolling ref, so a revert of either to a bare
#     `git push --force` would leave the transport test above green while the race returned.
for writer in .github/workflows/design-pack-publish.yml docs/design/scripts/publish-data.sh; do
  if ! grep -q -- '--force-with-lease' "$root/$writer"; then
    echo "FAIL: $writer pushes without --force-with-lease (#1446)" >&2
    exit 1
  fi
  if grep -Eq -- '--force([^-]|$)' "$root/$writer"; then
    echo "FAIL: $writer carries a bare --force push (#1446)" >&2
    exit 1
  fi
done
echo "design_pack_ref: both writers push with --force-with-lease, never a bare --force"
