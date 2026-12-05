#!/usr/bin/env bash
# #1440-P1.1: the reaper's fixture matrix — merged-PR, squash-merged, unique, dirty, open-PR,
# detached ancestor, failed lookup and mismatched tree — runs without a network.
# #1569-P1: the matrix adds a squash merge onto a moved base (the queue's actual shape) and a
# post-merge unique commit that must stay UNPROVEN; #1569-P2 adds a temporary-directory apply
# that removes only the proven trees and reports the before/after counts.
# The ids are namespaced (#1569): the bare `P1.1` form is already carried by dozens of unrelated
# test files, so the PR contract's one-test-per-id binding cannot resolve it.
# @verify=reaper-P1.1 the moved-base fixture is SQUASH_MERGED with the mergeCommit named
# @verify=reaper-P1.2 the unique branch stays UNIQUE and is never a removal candidate
# @verify=reaper-P1.3 the dirty worktree stays DIRTY and is never a removal candidate
# @verify=reaper-P2.1 the apply fixture removes only the proven trees, keeping unique/dirty/open-PR
# @verify=reaper-P2.2 the applied report carries the before and after counts
# #1440-P1.2: the live report's JSON is the instrument's readable half: the verdict counts, the
# merged-candidates total and the report-mode `removed: 0` must agree. It exits 1 when a reap is
# pending (the report is the default), so both 0 and 1 are valid outcomes here.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

python3 scripts/ci/reap-worktrees.py --self-test

# A PR checkout is shallow and carries no `origin/main`, while a full checkout does. The
# schema is what this fixture checks, so report against the main ref the checkout actually
# has: origin/main where it exists, HEAD (the PR merge commit) in a shallow CI checkout.
main_ref=origin/main
git rev-parse --verify --quiet "$main_ref" >/dev/null || main_ref=HEAD

out="$(mktemp "${TMPDIR:-/tmp}/reap-json.XXXXXX")"
trap 'rm -f "$out"' EXIT
set +e
python3 scripts/ci/reap-worktrees.py --repo . --main-ref "$main_ref" --json > "$out"
code=$?
set -e
case "$code" in
  0|1) ;;
  *) echo "FAIL: the report exited $code (only 0 or 1 are valid)" >&2; exit 1 ;;
esac

python3 - "$out" <<'PY'
import json
import sys

report = json.load(open(sys.argv[1], encoding="utf-8"))
counts = report["counts"]
expected = {
    "MERGED",
    "SQUASH_MERGED",
    "UNIQUE",
    "UNPROVEN",
    "DIRTY",
    "OPEN_PR",
    "CURRENT",
    "ROOT",
    "LOCKED",
}
missing = sorted(expected - set(counts))
assert not missing, f"the report omits verdicts: {missing}"
assert report["worktrees"] == sum(counts.values()), "the worktree total is not the verdict sum"
assert report["merged_candidates"] == counts["MERGED"] + counts["SQUASH_MERGED"], (
    "merged_candidates is not the MERGED + SQUASH_MERGED count"
)
assert report["removed"] == 0, "a report-only run removed a worktree"
assert report["remaining"] == report["worktrees"] - report["removed"], (
    "remaining is not worktrees - removed"
)
for row in report["rows"]:
    assert "proof" in row, f"a row omits the proof field: {row['path']}"
    if row["verdict"] == "SQUASH_MERGED":
        assert row["proof"].startswith("tree identity on "), row["proof"]
        assert "merge commit" in row["reason"], row["reason"]
print(
    "reap_worktrees: the report is consistent — "
    f"{report['worktrees']} worktrees, {report['merged_candidates']} reap candidates, "
    f"{report['remaining']} remaining"
)
PY
