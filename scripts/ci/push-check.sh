#!/usr/bin/env bash
# Offline pre-push gate: refuses a push that carries unfinished commits.
#
# Outgoing commits are measured against the branch upstream when it resolves,
# else against origin/main. A push is denied when an outgoing commit subject is
# a WIP-style marker (wip/tmp/temp/partial/checkpoint) or an auto-squash subject
# (fixup!/amend!), or when the index still holds unmerged paths. A branch whose
# outgoing commits are ALL empty or claim/lane markers is allowed through: the
# lane workflow pushes an empty claim marker before the work, and that is not a
# checkpoint.
#
# No network. Deterministic. Exit 0 = push allowed, exit 1 = refused.
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
branch="$(git -C "$root" rev-parse --abbrev-ref HEAD)"
sha="$(git -C "$root" rev-parse HEAD)"

# A push off the end of a half-resolved merge is never right, whatever the
# commit subjects say — this is checked before the range, so an unresolved
# index refuses even when no range resolves (the hook does the same).
unmerged="$(git -C "$root" ls-files -u)"
if [ -n "$unmerged" ]; then
  printf '%s\n' 'Refused: the index has unmerged paths — resolve the merge before pushing.' >&2
  exit 1
fi

outgoing_range=""
if git -C "$root" rev-parse --verify --quiet '@{u}' >/dev/null 2>&1; then
  outgoing_range='@{u}..HEAD'
elif git -C "$root" rev-parse --verify --quiet 'origin/main' >/dev/null 2>&1; then
  outgoing_range='origin/main..HEAD'
else
  printf 'PUSH OK %s %s (no range resolved)\n' "$branch" "$sha"
  exit 0
fi

# Word boundaries are spelled ([^[:alnum:]_]|$) rather than \b so the patterns
# behave identically on BSD grep (macOS) and GNU grep.
unfinished_pattern='^(wip|tmp|temp|partial|checkpoint)([^[:alnum:]_]|$)'
autosquash_pattern='^(fixup!|amend!)'
marker_pattern='^(claim|lane: start)([^[:alnum:]_]|$)'

offenders="$(mktemp "${TMPDIR:-/tmp}/push-check.XXXXXX")"
trap 'rm -f "$offenders"' EXIT

total=0
all_markers_or_empty=1

while IFS= read -r commit; do
  [ -z "$commit" ] && continue
  total=$((total + 1))

  subject="$(git -C "$root" log -1 --format=%s "$commit")"
  changes="$(git -C "$root" diff-tree --no-commit-id --name-only -r --root "$commit")"

  # Exempt only if this commit is empty or its subject is a claim/lane marker.
  if [ -n "$changes" ]; then
    if ! printf '%s\n' "$subject" | grep -Eqi "$marker_pattern"; then
      all_markers_or_empty=0
    fi
  fi

  if printf '%s\n' "$subject" | grep -Eqi "$unfinished_pattern" \
     || printf '%s\n' "$subject" | grep -Eqi "$autosquash_pattern"; then
    printf '%s %s\n' "$commit" "$subject" >> "$offenders"
  fi
done < <(git -C "$root" rev-list "$outgoing_range")

if [ "$total" -eq 0 ]; then
  printf 'PUSH OK %s %s\n' "$branch" "$sha"
  exit 0
fi

if [ "$all_markers_or_empty" -eq 1 ]; then
  printf 'PUSH OK %s %s (claim marker)\n' "$branch" "$sha"
  exit 0
fi

if [ -s "$offenders" ]; then
  printf '%s\n' 'Refused: git push carries unfinished commits — a push is not a checkpoint.' >&2
  cat "$offenders" >&2
  printf '%s\n' 'Finish or squash the slice, then run: bash scripts/ci/push-check.sh' >&2
  exit 1
fi

printf 'PUSH OK %s %s\n' "$branch" "$sha"
exit 0
