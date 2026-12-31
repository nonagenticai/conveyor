#!/usr/bin/env bash
# Fixture matrix for scripts/ci/lane_truth.py — local worktree/claim truth, no network.
# @verify=LTR.1 — local worktree work is reported against the committed issue registry: a ready
# issue with local work, a claimed issue with none, a pushed-only claim, a package duplicating
# locally-carried issues and a lane naming no issue are each reported; --reconcile prints the
# read-only repair (worktree path, branch and commit SHA for ready-to-claimed) and the manual
# decisions (pushed-only claim as its own category) and never writes; a clean repository passes
# --check.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

if out=$(python3 scripts/ci/lane_truth.py --self-test 2>&1); then
  case "$out" in
    *"ok: lane_truth self-test"*) echo "ok: LTR.1 lane_truth self-test" ;;
    *) echo "FAIL: LTR.1 lane_truth self-test printed: $out"; exit 1 ;;
  esac
else
  echo "FAIL: LTR.1 lane_truth self-test exited non-zero: $out"
  exit 1
fi

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

git init -q -b main "$tmp/repo"
git -C "$tmp/repo" config user.email test@example.invalid
git -C "$tmp/repo" config user.name test
printf 'base\n' > "$tmp/repo/README.md"
git -C "$tmp/repo" add README.md
git -C "$tmp/repo" commit -q -m 'base'
git -C "$tmp/repo" update-ref refs/remotes/origin/main HEAD

git -C "$tmp/repo" worktree add -q -b lane/a "$tmp/wt-a" HEAD
printf 'a\n' > "$tmp/wt-a/a.txt"
git -C "$tmp/wt-a" add a.txt
git -C "$tmp/wt-a" commit -q -m 'work (#20)'
git -C "$tmp/wt-a" commit -q --allow-empty -m 'work (#21)'

git -C "$tmp/repo" worktree add -q -b lane/orphan "$tmp/wt-b" HEAD
printf 'b\n' > "$tmp/wt-b/b.txt"
git -C "$tmp/wt-b" add b.txt
git -C "$tmp/wt-b" commit -q -m 'no issue here'

# A pushed-only claim: status:claimed with a remote issue branch and no local worktree.
git -C "$tmp/repo" update-ref refs/remotes/origin/issue/13-pushed HEAD

wt_a_path="$(cd "$tmp/wt-a" && pwd -P)"
wt_a_sha="$(git -C "$tmp/wt-a" rev-parse HEAD)"

mkdir -p "$tmp/repo/docs/design/data"
cat > "$tmp/repo/docs/design/data/programme.json" <<'JSON'
{"issue_registry":{"issues":[
 {"number":10,"title":"ready work","state":"OPEN","labels":[{"name":"unit"},{"name":"status:ready"}],"body":"## Claim\n| Branch | `lane/a` |\n"},
 {"number":11,"title":"claimed reservation","state":"OPEN","labels":[{"name":"unit"},{"name":"status:claimed"}],"body":""},
 {"number":12,"title":"package: duplicate","state":"OPEN","labels":[{"name":"unit"}],"body":"absorbed #20 and #21"},
 {"number":13,"title":"pushed only claim","state":"OPEN","labels":[{"name":"unit"},{"name":"status:claimed"}],"body":""},
 {"number":20,"title":"one","state":"OPEN","labels":[{"name":"unit"}],"body":""},
 {"number":21,"title":"two","state":"OPEN","labels":[{"name":"unit"}],"body":""}
]}}
JSON
before="$(git -C "$tmp/repo" status --porcelain; git -C "$tmp/repo" log -1 --format=%H)"

python3 scripts/ci/lane_truth.py --repo "$tmp/repo" --json > "$tmp/report.json"
python3 - "$tmp/report.json" <<'PY'
import json, sys
report = json.load(open(sys.argv[1]))
by_kind = {}
for finding in report["findings"]:
    by_kind.setdefault(finding["kind"], []).append(finding)
assert any(f["issue"] == 10 for f in by_kind.get("ready_with_local_work", [])), report
assert any(f["issue"] == 11 for f in by_kind.get("claimed_without_work", [])), report
assert any(f["issue"] == 13 for f in by_kind.get("pushed_only_claim", [])), report
assert any(f["issue"] == 12 for f in by_kind.get("duplicate_package_candidate", [])), report
assert by_kind.get("lane_without_issue"), report
assert report["contradictions"], report
print("ok: LTR.1 fixture matrix reports every contradiction kind")
PY

if python3 scripts/ci/lane_truth.py --repo "$tmp/repo" --check >/dev/null 2>&1; then
  echo "FAIL: LTR.1 --check exited 0 with contradictions present"
  exit 1
fi
echo "ok: LTR.1 --check exits 1 on contradictions"

python3 scripts/ci/lane_truth.py --repo "$tmp/repo" --reconcile --json > "$tmp/reconcile.json"
python3 - "$tmp/reconcile.json" "$wt_a_path" "$wt_a_sha" <<'PY'
import json, sys
plan = json.load(open(sys.argv[1]))["reconcile"]
assert plan["reads_only"] is True, plan
auto = {item["issue"]: item for item in plan["auto"]}
assert 10 in auto, plan
assert "--remove-label status:ready --add-label status:claimed" in auto[10]["command"], auto
assert auto[10]["branch"] == "lane/a", auto[10]
assert auto[10]["path"] == sys.argv[2], auto[10]
assert auto[10]["commit"] == sys.argv[3], auto[10]
manual = {item.get("issue"): item for item in plan["manual"]}
assert 11 in manual and "decision" in manual[11], manual
assert 12 in manual and "decision" in manual[12], manual
assert 13 in manual and manual[13]["kind"] == "pushed_only_claim", manual
assert "pushed-only" in manual[13]["decision"], manual
assert 10 not in manual, manual
print("ok: LTR.1 --reconcile names worktree path and commit SHA and a distinct pushed-only decision")
PY

python3 scripts/ci/lane_truth.py --repo "$tmp/repo" --reconcile > "$tmp/reconcile.txt"
expected_apply="  [apply] #10 (lane/a, $wt_a_path, commit $wt_a_sha): gh issue edit 10 --repo nonagenticai/conveyor --remove-label status:ready --add-label status:claimed"
grep -Fqx "$expected_apply" "$tmp/reconcile.txt" \
  && echo "ok: LTR.1 --reconcile text prints the edit command with worktree path, branch and commit SHA" \
  || { echo "FAIL: LTR.1 --reconcile text missing the edit command with worktree path/branch/SHA"; cat "$tmp/reconcile.txt"; exit 1; }
grep -q '^  \[manual\] #11 \[claimed_without_work\]' "$tmp/reconcile.txt" \
  && echo "ok: LTR.1 --reconcile text prints the manual decisions" \
  || { echo "FAIL: LTR.1 --reconcile text missing the manual decision"; cat "$tmp/reconcile.txt"; exit 1; }
grep -q '^  \[manual\] #13 \[pushed_only_claim\] pushed-only claim' "$tmp/reconcile.txt" \
  && echo "ok: LTR.1 --reconcile text surfaces the pushed-only claim as its own manual category" \
  || { echo "FAIL: LTR.1 --reconcile text missing the pushed-only manual category"; cat "$tmp/reconcile.txt"; exit 1; }

after="$(git -C "$tmp/repo" status --porcelain; git -C "$tmp/repo" log -1 --format=%H)"
if [ "$before" != "$after" ]; then
  echo "FAIL: LTR.1 --reconcile changed the fixture repository"
  exit 1
fi
echo "ok: LTR.1 --reconcile is read-only (fixture repository unchanged)"

# A repository with no contradiction passes --check.
git init -q -b main "$tmp/clean"
git -C "$tmp/clean" config user.email test@example.invalid
git -C "$tmp/clean" config user.name test
printf 'base\n' > "$tmp/clean/README.md"
git -C "$tmp/clean" add README.md
git -C "$tmp/clean" commit -q -m 'base'
git -C "$tmp/clean" update-ref refs/remotes/origin/main HEAD
mkdir -p "$tmp/clean/docs/design/data"
printf '{"issue_registry":{"issues":[]}}\n' > "$tmp/clean/docs/design/data/programme.json"
if python3 scripts/ci/lane_truth.py --repo "$tmp/clean" --check >/dev/null 2>&1; then
  echo "ok: LTR.1 --check exits 0 on a clean repository"
else
  echo "FAIL: LTR.1 --check exited non-zero on a clean repository"
  exit 1
fi
