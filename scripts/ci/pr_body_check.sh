#!/usr/bin/env bash
# pr_body_check.sh — run the PR body contract against a PR's LIVE body, locally, with the same
# flags the `pr-contract` CI job uses (conveyor#3561).
#
#   scripts/ci/pr_body_check.sh <pr> [owner/name]
#   scripts/ci/pr_body_check.sh            # offline fixture self-test (no network)
#
# `<pr>` mode reads the live pull request once with scripts/ci/pr_facts.py, then judges every issue
# it closes and its branch, as the `pr-contract` job in .github/workflows/ci-public.yml does. Exit
# 0 carried and admitted, 1 gaps named, 2 unreadable input.
#
# No arguments runs the offline self-test: a stub `gh` serves a defective fixture and a clean
# one; the wrapper must exit non-zero on the defective body and print the same
# `not carried — missing:` list as a direct `pr_contract.py` run, and exit 0 on the clean one.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

if [ "$#" -ge 1 ] && [ -n "${1:-}" ]; then
  PR="$1"
  REPO="${2:-nonagenticai/conveyor}"
  work="$(mktemp -d)"
  trap 'rm -rf "$work"' EXIT
  python3 scripts/ci/pr_facts.py --repo "$REPO" --pr "$PR" --out "$work/facts.json" >&2
  tree="${PR_BODY_CHECK_TREE:-$(git rev-parse --show-toplevel)}"
  rc=0
  python3 scripts/ci/pr_contract.py --facts "$work/facts.json" --tree "$tree" || rc=$?
  python3 scripts/ci/pr_route.py --facts "$work/facts.json" >&2 || { code=$?; [ "$rc" -ne 0 ] || rc=$code; }
  exit "$rc"
fi

# ── offline self-test (no network) ───────────────────────────────────────────────────────────
# The checker reads the Actions event payload (GITHUB_EVENT_PATH) in CI for the live PR metadata
# and the open-PR list; this self-test is a fixture and must not inherit the runner's event.
unset GITHUB_EVENT_PATH
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

fix="$tmp/fix"
tree="$tmp/tree"
mkdir -p "$fix" "$tmp/bin" "$tree/scripts/ci/tests"
printf '%s\n' '#!/usr/bin/env bash' '# @verify=WRAP.1' > "$tree/scripts/ci/tests/wrap_fixture.sh"

cat > "$tmp/bin/gh" <<'STUB'
#!/usr/bin/env python3
# Fixture stub for the reads scripts/ci/pr_facts.py makes.
import json, os, sys
fix = os.environ["FIX"]
text = lambda name: open(f"{fix}/{name}", encoding="utf-8").read()
args = " ".join(sys.argv[1:])
sha = "abc1234" + "0" * 33
if "graphql" in args:
    refs = {"totalCount": 0, "nodes": []}
    print(json.dumps({"data": {"repository": {"pullRequest": {"closingIssuesReferences": refs}}}}))
elif "/pulls/4185/files" in args:
    print(json.dumps(text("changed.txt").strip()))
elif "/pulls/4185/commits" in args:
    print(json.dumps({"sha": sha, "commit": {"message": "x"}}))
elif "/pulls/4185" in args:
    print(json.dumps({"number": 4185, "state": "open", "draft": False, "labels": [], "changed_files": 1, "commits": 1,
                      "created_at": "2026-12-02T00:00:00Z", "merged_at": None, "body": text("pr_body.md"),
                      "user": {"login": "someone", "type": "User"}, "base": {"ref": "main"},
                      "head": {"ref": "issue/4185-x", "sha": sha, "repo": {"full_name": "nonagenticai/conveyor"}}}))
elif "/collaborators/reviewer/permission" in args:
    print(json.dumps({"permission": "write"}))
elif "/issues/comments/7" in args:
    print(json.dumps({"user": {"login": "reviewer", "type": "User"}, "author_association": "CONTRIBUTOR", "performed_via_github_app": None,
                      "issue_url": "https://api.github.com/repos/nonagenticai/conveyor/issues/4185",
                      "body": f"Urgent-review: agreed {sha}\nReviewed-by: fixture-reviewer, session 0000\nChecked: that this fixture is whole"}))
elif "/issues/4185" in args:
    print(json.dumps({"number": 4185, "state": "open", "labels": [], "created_at": "2026-12-02T00:00:00Z",
                      "body": text("issue_body.md")}))
elif "/pulls" in args:
    print("[]")
else:
    sys.exit(f"stub gh: unhandled args: {args}")
STUB
chmod +x "$tmp/bin/gh"
printf '%s\n' 'abc1234' > "$fix/commits.txt"
printf '%s\n' 'scripts/ci/tests/wrap_fixture.sh' > "$fix/changed.txt"

cat > "$fix/issue_body.md" <<'EOF'
Urgent-fix: this fixture must pass on any date

## User story
As a wrapper tester, I want the local wrapper, so that the gaps are visible.

## Parts and acceptance criteria

### P1 — one scenario

@verify=WRAP.1
Scenario: the wrapper names the gap
  Given a body missing the story
  When the wrapper runs
  Then it exits non-zero naming it

## Definition of done
| Scenario | Evidence at completion | Verify: |
|---|---|---|
| WRAP.1 | `bash scripts/ci/tests/wrap_fixture.sh` | `bash scripts/ci/tests/wrap_fixture.sh` |
EOF

cat > "$fix/pr_body.md" <<'EOF'
Closes #4185

Urgent-fix: this fixture must pass on any date
Made-by: fixture-maker, session 1111
Urgent-review: abc1234000000000000000000000000000000000 https://github.com/nonagenticai/conveyor/issues/4185#issuecomment-7

## Undo
Revert the merge commit; the fixture holds no data.

## User story
As a wrapper tester, I want a different story, so that the gap is visible.

## Acceptance criteria

@verify=WRAP.1
Scenario: the wrapper names the gap
  Given a body missing the story
  When the wrapper runs
  Then it exits non-zero naming it

## Definition of ready
- [x] **Independent** — fixture only
- [x] **Negotiable** — fixture outcome fixed
- [x] **Valuable** — fixture benefit
- [x] **Estimable** — fixture baseline
- [x] **Small** — fixture unit
- [x] **Testable** — fixture test

## Definition of done
| Scenario | Command / test | Result | SHA | Verify |
|---|---|---|---|---|
| WRAP.1 | `bash scripts/ci/tests/wrap_fixture.sh` | pass | abc1234 | `bash scripts/ci/tests/wrap_fixture.sh` |
EOF

set +e
direct_defect=$(python3 scripts/ci/pr_contract.py --pr-body "$fix/pr_body.md" \
  --issue-body "$fix/issue_body.md" --issue-number 4185 --issue-created 2026-12-02 \
  --tree "$tree" --changed-files "$fix/changed.txt" --head-sha abc1234 \
  --commit-shas "$fix/commits.txt" 2>&1)
direct_rc=$?
set -e
if [ "$direct_rc" -ne 1 ] || [[ "$direct_defect" != *"not carried — missing:"* ]]; then
  bad "PRC.4.2 fixture sanity: the direct checker did not name the story gap: $direct_defect"
fi

rc=0
out=$(PATH="$tmp/bin:$PATH" FIX="$fix" PR_BODY_CHECK_TREE="$tree" "$0" 4185 nonagenticai/conveyor 2>/dev/null) || rc=$?
if [ "$rc" -eq 1 ] && [[ "$out" == *"not carried — missing:"* ]] && [ "$out" = "$direct_defect" ]; then
  ok "PRC.4.2 the local wrapper exits non-zero and prints the same missing list as the checker"
else
  bad "PRC.4.2 wrapper exit=$rc output did not equal the checker's: out=[$out] direct=[$direct_defect]"
fi

# The same fixture with the story corrected must pass (exit 0), so the wrapper is not simply
# always failing.
python3 - "$fix/pr_body.md" <<'PY'
import sys
p = sys.argv[1]
s = open(p, encoding="utf-8").read()
s = s.replace(
    "As a wrapper tester, I want a different story, so that the gap is visible.",
    "As a wrapper tester, I want the local wrapper, so that the gaps are visible.",
)
open(p, "w", encoding="utf-8").write(s)
PY
rc=0
out=$(PATH="$tmp/bin:$PATH" FIX="$fix" PR_BODY_CHECK_TREE="$tree" "$0" 4185 nonagenticai/conveyor 2>/dev/null) || rc=$?
if [ "$rc" -eq 0 ]; then
  ok "PRC.4.2 the local wrapper exits 0 on the corrected body"
else
  bad "PRC.4.2 the local wrapper refused the corrected body (exit $rc): $out"
fi

if [ "$fail" -ne 0 ]; then
  echo "pr_body_check: FAILED"
  exit 1
fi
echo "pr_body_check: all fixtures passed"
