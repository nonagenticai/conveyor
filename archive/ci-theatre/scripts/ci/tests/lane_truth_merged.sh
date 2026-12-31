#!/usr/bin/env bash
# lane_truth_merged.sh — #3548 P1: PR-aware lane truth (LTRM.1, LTRM.2), offline.
#
# @verify=LTRM.1 a merged PR worktree is delivered (no local work) and an open PR branch is a live lane
# @verify=LTRM.2 a merge commit attributes no issue and a commit past the merged PR head still counts
#
# Usage: bash scripts/ci/tests/lane_truth_merged.sh [LTRM.1|LTRM.2]   (no argument = both)
# Offline: throwaway git repository + a --prs-json fixture; no gh, no network.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
ONLY="${1:-}"
case "$ONLY" in
  ""|LTRM.1|LTRM.2) ;;
  *) echo "lane_truth_merged: unknown scenario: $ONLY" >&2; exit 2 ;;
esac

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

repo="$tmp/repo"
git init -q -b main "$repo"
git -C "$repo" config user.email test@example.invalid
git -C "$repo" config user.name test
printf 'base\n' > "$repo/README.md"
git -C "$repo" add README.md
git -C "$repo" commit -q -m 'base'
base="$(git -C "$repo" rev-parse HEAD)"
git -C "$repo" update-ref refs/remotes/origin/main HEAD

# Issue #40: the merged PR worktree sits exactly on the merged PR head.
git -C "$repo" worktree add -q -b issue/40-merged "$tmp/wt-merged" "$base"
printf 'merged\n' > "$tmp/wt-merged/m.txt"
git -C "$tmp/wt-merged" add m.txt
git -C "$tmp/wt-merged" commit -q -m 'merged work (#40)'
merged_head="$(git -C "$tmp/wt-merged" rev-parse HEAD)"

# Issue #41: an open PR whose branch is pushed (no local worktree for it), claimed issue.
git -C "$repo" worktree add -q -b issue/41-live "$tmp/wt-open" "$base"
printf 'open\n' > "$tmp/wt-open/o.txt"
git -C "$tmp/wt-open" add o.txt
git -C "$tmp/wt-open" commit -q -m 'open work (#41)'
open_head="$(git -C "$tmp/wt-open" rev-parse HEAD)"
git -C "$repo" update-ref refs/remotes/origin/issue/41-live "$open_head"

# origin/main moves so a branch that merges it gets a merge commit whose subject names #50/#51.
git -C "$repo" commit -q --allow-empty -m 'main move (#60)'
git -C "$repo" update-ref refs/remotes/origin/main HEAD

# Issue #42: real commit plus a merge commit from origin/main naming other issues.
git -C "$repo" worktree add -q -b issue/42-merge "$tmp/wt-merge" "$base"
printf 'real\n' > "$tmp/wt-merge/r.txt"
git -C "$tmp/wt-merge" add r.txt
git -C "$tmp/wt-merge" commit -q -m 'real work (#42)'
git -C "$tmp/wt-merge" merge -q --no-ff --no-edit -m 'Merge origin/main (#50, #51)' origin/main

# Issue #43: PR merged at merged_head_43, then a new commit #44 past that head.
git -C "$repo" worktree add -q -b issue/43-merged-then-new "$tmp/wt-adv" "$base"
printf 'part\n' > "$tmp/wt-adv/p.txt"
git -C "$tmp/wt-adv" add p.txt
git -C "$tmp/wt-adv" commit -q -m 'merged part (#43)'
head_43="$(git -C "$tmp/wt-adv" rev-parse HEAD)"
printf 'after\n' > "$tmp/wt-adv/a.txt"
git -C "$tmp/wt-adv" add a.txt
git -C "$tmp/wt-adv" commit -q -m 'after merge work (#44)'

mkdir -p "$repo/docs/design/data"
cat > "$repo/docs/design/data/programme.json" <<'JSON'
{"issue_registry":{"issues":[
 {"number":40,"title":"merged ready","state":"OPEN","labels":[{"name":"unit"},{"name":"status:ready"}],"body":""},
 {"number":41,"title":"open live","state":"OPEN","labels":[{"name":"unit"},{"name":"status:claimed"}],"body":""},
 {"number":42,"title":"merge cfg","state":"OPEN","labels":[{"name":"unit"},{"name":"status:claimed"}],"body":""},
 {"number":43,"title":"merged then new","state":"OPEN","labels":[{"name":"unit"},{"name":"status:claimed"}],"body":""},
 {"number":44,"title":"post merge ready","state":"OPEN","labels":[{"name":"unit"},{"name":"status:ready"}],"body":""},
 {"number":50,"title":"merge subject a","state":"OPEN","labels":[{"name":"unit"}],"body":""},
 {"number":51,"title":"merge subject b","state":"OPEN","labels":[{"name":"unit"}],"body":""},
 {"number":60,"title":"main move","state":"OPEN","labels":[{"name":"unit"}],"body":""}
]}}
JSON

cat > "$tmp/prs.json" <<JSON
{"prs":[
 {"number":9001,"headRefName":"issue/40-merged","headRefOid":"$merged_head","state":"MERGED"},
 {"number":9002,"headRefName":"issue/41-live","headRefOid":"$open_head","state":"OPEN"},
 {"number":9003,"headRefName":"issue/43-merged-then-new","headRefOid":"$head_43","state":"MERGED"}
]}
JSON

python3 "$ROOT/scripts/ci/lane_truth.py" --repo "$repo" --prs-json "$tmp/prs.json" --json > "$tmp/report.json"

check_1() {
  python3 - "$tmp/report.json" <<'PY'
import json, os, sys
report = json.load(open(sys.argv[1]))
by_name = {os.path.basename(w["path"]): w for w in report["worktrees"]}
merged_wt = by_name.get("wt-merged")
open_wt = by_name.get("wt-open")
assert merged_wt is not None and merged_wt.get("delivered") is True, merged_wt
assert merged_wt.get("merged_pr") == 9001, merged_wt
assert not merged_wt.get("issue_refs"), merged_wt
assert open_wt is not None and open_wt.get("open_pr") == 9002, open_wt
bad = [f for f in report["findings"] if f.get("issue") in (40, 41)]
assert not bad, bad
PY
}

check_2() {
  python3 - "$tmp/report.json" <<'PY'
import json, os, sys
report = json.load(open(sys.argv[1]))
by_name = {os.path.basename(w["path"]): w for w in report["worktrees"]}
merge_wt = by_name["wt-merge"]
adv_wt = by_name["wt-adv"]
refs = merge_wt.get("issue_refs") or {}
assert "42" in refs, merge_wt
assert "50" not in refs and "51" not in refs, refs
assert adv_wt.get("delivered") is False, adv_wt
assert "44" in (adv_wt.get("issue_refs") or {}), adv_wt
assert any(f["kind"] == "ready_with_local_work" and f.get("issue") == 44 for f in report["findings"]), report["findings"]
PY
}

fail=0
if [ -z "$ONLY" ] || [ "$ONLY" = "LTRM.1" ]; then
  if check_1; then
    echo "ok: LTRM.1 merged PR worktree is delivered and an open PR branch is a live lane"
  else
    echo "FAIL: LTRM.1 merged/open PR lane truth"
    fail=1
  fi
fi
if [ -z "$ONLY" ] || [ "$ONLY" = "LTRM.2" ]; then
  if check_2; then
    echo "ok: LTRM.2 merge commit attributes no issue and a post-merge commit is live local work"
  else
    echo "FAIL: LTRM.2 merge-commit attribution and post-merge work"
    fail=1
  fi
fi
exit "$fail"
