#!/usr/bin/env bash
# pr_body_check.sh — run the PR body contract against a PR's LIVE body, locally, with the same
# flags the `pr-contract` CI job uses (conveyor#3561).
#
#   scripts/ci/pr_body_check.sh <pr> [owner/name]
#   scripts/ci/pr_body_check.sh            # offline fixture self-test (no network)
#
# `<pr>` mode fetches the pull request body, the linked issue's body and creation date, the
# PR's commits and changed files through `gh api`, then runs scripts/ci/pr_contract.py with the
# same arguments as the `pr-contract` job in .github/workflows/ci-public.yml. Its exit code is
# the checker's: 0 carry, 1 gaps named, 2 unreadable input.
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
  gh api "repos/${REPO}/pulls/${PR}" --jq .body > "$work/pr.md"
  body_sha=$(sha256sum "$work/pr.md" | cut -c1-12)
  echo "pr_body_check: live body ${body_sha} ($(wc -c < "$work/pr.md") bytes) from PR #${PR}" >&2
  issue=$(sed -nE 's/.*[Cc]loses[[:space:]]+#([0-9]+).*/\1/p' "$work/pr.md" | head -1 || true)
  if [ -z "$issue" ]; then
    echo "no Closes #N in the PR body: the PR contract covers unit work; not applicable"
    exit 0
  fi
  gh api "repos/${REPO}/issues/${issue}" --jq .body > "$work/issue.md"
  created=$(gh api "repos/${REPO}/issues/${issue}" --jq .created_at | cut -c1-10)
  gh api --paginate "repos/${REPO}/pulls/${PR}/commits" --jq '.[].sha' > "$work/commits.txt"
  gh api --paginate "repos/${REPO}/pulls/${PR}/files" --jq '.[].filename' > "$work/changed.txt"
  head_sha=$(gh api "repos/${REPO}/pulls/${PR}" --jq .head.sha)
  tree="${PR_BODY_CHECK_TREE:-$(git rev-parse --show-toplevel)}"
  rc=0
  python3 scripts/ci/pr_contract.py \
    --pr-body "$work/pr.md" \
    --issue-body "$work/issue.md" \
    --issue-number "$issue" \
    --issue-created "$created" \
    --tree "$tree" \
    --changed-files "$work/changed.txt" \
    --head-sha "$head_sha" \
    --commit-shas "$work/commits.txt" || rc=$?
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
#!/usr/bin/env bash
# Fixture stub for the gh api calls scripts/ci/pr_body_check.sh makes.
args="$*"
case "$args" in
  *pulls/*--jq\ .head.sha*) cat "$FIX/head_sha" ;;
  *pulls/*--jq\ .body*) cat "$FIX/pr_body.md" ;;
  *issues/*--jq\ .body*) cat "$FIX/issue_body.md" ;;
  *issues/*--jq\ .created_at*) cat "$FIX/created_at" ;;
  *pulls/*commits*) cat "$FIX/commits.txt" ;;
  *pulls/*files*) cat "$FIX/changed.txt" ;;
  *) echo "stub gh: unhandled args: $args" >&2; exit 2 ;;
esac
STUB
chmod +x "$tmp/bin/gh"
printf '%s\n' '2026-12-02' > "$fix/created_at"
printf '%s\n' 'abc1234' > "$fix/head_sha"
printf '%s\n' 'abc1234' > "$fix/commits.txt"
printf '%s\n' 'scripts/ci/tests/wrap_fixture.sh' > "$fix/changed.txt"

cat > "$fix/issue_body.md" <<'EOF'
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
