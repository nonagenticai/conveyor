#!/usr/bin/env bash
# Fixture matrix for scripts/ci/lane_truth.py — local worktree/claim truth, no network.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

python3 scripts/ci/lane_truth.py --self-test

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

mkdir -p "$tmp/repo/docs/design/data"
cat > "$tmp/repo/docs/design/data/issues.json" <<'JSON'
{"issues":[
 {"number":10,"title":"ready work","state":"OPEN","labels":[{"name":"unit"},{"name":"status:ready"}],"body":"## Claim\n| Branch | `lane/a` |\n"},
 {"number":11,"title":"claimed reservation","state":"OPEN","labels":[{"name":"unit"},{"name":"status:claimed"}],"body":""},
 {"number":12,"title":"package: duplicate","state":"OPEN","labels":[{"name":"unit"}],"body":"absorbed #20 and #21"},
 {"number":20,"title":"one","state":"OPEN","labels":[{"name":"unit"}],"body":""},
 {"number":21,"title":"two","state":"OPEN","labels":[{"name":"unit"}],"body":""}
]}
JSON

python3 scripts/ci/lane_truth.py --repo "$tmp/repo" --json > "$tmp/report.json"
python3 - "$tmp/report.json" <<'PY'
import json, sys
report = json.load(open(sys.argv[1]))
by_kind = {}
for finding in report["findings"]:
    by_kind.setdefault(finding["kind"], []).append(finding)
assert any(f["issue"] == 10 for f in by_kind.get("ready_with_local_work", [])), report
assert any(f["issue"] == 11 for f in by_kind.get("claimed_without_work", [])), report
assert any(f["issue"] == 12 for f in by_kind.get("duplicate_package_candidate", [])), report
assert by_kind.get("lane_without_issue"), report
assert report["contradictions"], report
print("ok: lane_truth fixture matrix")
PY

if python3 scripts/ci/lane_truth.py --repo "$tmp/repo" --check >/dev/null 2>&1; then
  echo "FAIL: --check exited 0 with contradictions present"
  exit 1
fi
echo "ok: lane_truth --check exits 1 on contradictions"
