#!/usr/bin/env bash
# check-signoff.sh — DCO 1.1 before the PR opens.
#
#   bash scripts/ci/check-signoff.sh [base] [head]     # defaults: origin/main, HEAD
#
# ci-public.yml's `dco` job fails a pull request when any NON-MERGE commit in it has no
# `Signed-off-by:` trailer, and `dco` is a required context. That verdict arrives after the PR is
# open and the runner has fired; this is the same test, locally, over the same range and flag.
#
# Measured 2026-12-10 on conveyor#2022: eight signed work commits and one unsigned claim marker —
# the marker was copied from `issue-pickup`'s claim block, which did not pass `--signoff`.
#
# Exit 0 = every commit signed (or the base cannot be resolved, which is not evidence of a
# defect). Exit 1 = the shas below are missing the trailer. Exit 2 = usage.
set -uo pipefail

BASE="${1:-origin/main}"
HEAD="${2:-HEAD}"
# The workflow's own pattern (ci-public.yml, job `dco`): one address, no angle-bracket nesting.
SIGNOFF_RE='^Signed-off-by: .+ <[^<>@ ]+@[^<> ]+>$'

usage() {
  sed -n '2,4p' "$0" | sed 's/^# \{0,1\}//'
  exit 2
}
case "${1:-}" in -h|--help) usage ;; esac

if ! git rev-parse --verify --quiet "$BASE" >/dev/null; then
  # `gate-affected.sh --no-fetch` may run before origin/main exists locally. Say so; do not fail.
  echo "check-signoff: base '$BASE' is not resolvable here — skipped (no verdict)"
  exit 0
fi

missing=0
count=0
while IFS= read -r sha; do
  [ -n "$sha" ] || continue
  count=$((count + 1))
  if ! grep -qE "$SIGNOFF_RE" <<<"$(git log -1 --format=%B "$sha")"; then
    missing=$((missing + 1))
    printf 'UNSIGNED %s %s\n' "${sha:0:10}" "$(git log -1 --format=%s "$sha")"
  fi
done < <(git rev-list --no-merges "$BASE..$HEAD")

if [ "$missing" -ne 0 ]; then
  echo "check-signoff: $missing of $count non-merge commit(s) in $BASE..$HEAD have no Signed-off-by"
  echo "  fix: git rebase --signoff $(printf '%q' "$BASE")     (or git commit -s going forward)"
  exit 1
fi
echo "check-signoff: $count non-merge commit(s) signed off"
exit 0
