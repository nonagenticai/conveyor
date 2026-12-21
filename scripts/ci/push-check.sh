#!/usr/bin/env bash
# Offline pre-push gate: refuses a push that carries unfinished commits.
#
# Outgoing commits are measured against the branch upstream when it resolves, else
# against the recorded default branch of a configured remote (origin first, then
# alphabetical), else — when no ref at all is recorded for a remote — against the whole
# history, which is what a first push is. A push is denied when an outgoing commit
# subject is a WIP-style marker (wip/tmp/temp/partial/checkpoint) or an auto-squash
# subject (fixup!/amend!), or when the index still holds unmerged paths. A branch whose
# outgoing commits are ALL empty or claim/lane markers is allowed through: the lane
# workflow pushes an empty claim marker before the work, and that is not a checkpoint.
#
# This is the same base discovery as .claude/hooks/block-unfinished-push.py, the live
# PreToolUse enforcement the refusals here cite. The two used to disagree exactly where
# it mattered: the hook discovered the base while this script hard-coded origin/main, so
# a master-default repo that the hook CHECKED was refused here with `git fetch origin
# main` — a command that fails with "fatal: couldn't find remote ref main" (measured
# 2026-12-21). This script sees no command line, so it has no push target to prefer and
# falls back to origin-first ordering; the hook prefers the remote the push names.
#
# No network. Deterministic. Exit 0 = push allowed, exit 1 = refused.
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
branch="$(git -C "$root" rev-parse --abbrev-ref HEAD)"
sha="$(git -C "$root" rev-parse HEAD)"

rev_ok() {
  git -C "$root" rev-parse --verify --quiet "$1" >/dev/null 2>&1
}

# A fetched remote-tracking ref for a remote's default branch, on stdout, or nothing.
# `git clone` records it in refs/remotes/<remote>/HEAD; a remote added by hand has no
# such record, so the two common default names are tried among the fetched refs.
default_base() {
  remote="$1"
  ref="$(git -C "$root" symbolic-ref --quiet "refs/remotes/$remote/HEAD" 2>/dev/null || true)"
  if [ -n "$ref" ] && rev_ok "$ref"; then
    printf '%s\n' "$ref"
    return 0
  fi
  for candidate in main master; do
    if rev_ok "refs/remotes/$remote/$candidate"; then
      printf 'refs/remotes/%s/%s\n' "$remote" "$candidate"
      return 0
    fi
  done
  return 1
}

# A push off the end of a half-resolved merge is never right, whatever the
# commit subjects say — this is checked before the range, so an unresolved
# index refuses even when no range resolves (the hook does the same).
unmerged="$(git -C "$root" ls-files -u)"
if [ -n "$unmerged" ]; then
  printf '%s\n' 'Refused: the index has unmerged paths — resolve the merge before pushing.' >&2
  exit 1
fi

remotes=()
while IFS= read -r remote_name; do
  if [ -n "$remote_name" ]; then
    remotes+=("$remote_name")
  fi
done < <(git -C "$root" remote)

outgoing_range=""
range_kind=""
if rev_ok '@{u}'; then
  outgoing_range='@{u}..HEAD'
  range_kind='upstream'
elif [ "${#remotes[@]}" -eq 0 ]; then
  # No range means this gate checked nothing, so it must not report a pass. The repair
  # names what exists: a repository with no remote is never told to fetch one.
  printf '%s\n' 'Refused: cannot verify this push — this repository has no git remote, so no outgoing range can be resolved and this gate checked nothing.' >&2
  printf '%s\n' 'Repair: git remote add origin <url> && git fetch origin, then re-run.' >&2
  exit 1
else
  # origin first when several remotes exist, then alphabetical — the hook's order for a
  # push that names no remote.
  ordered=()
  for remote_name in "${remotes[@]}"; do
    if [ "$remote_name" = origin ]; then
      ordered+=("$remote_name")
    fi
  done
  while IFS= read -r remote_name; do
    if [ "$remote_name" != origin ]; then
      ordered+=("$remote_name")
    fi
  done < <(printf '%s\n' "${remotes[@]}" | sort)

  for remote_name in "${ordered[@]}"; do
    if base="$(default_base "$remote_name")"; then
      outgoing_range="$base..HEAD"
      range_kind='remote-default'
      break
    fi
  done

  if [ -z "$outgoing_range" ]; then
    # No default resolved. Two states, and only one of them is a fetch away: a remote
    # with no recorded ref at all is a FIRST PUSH — nothing exists there to compare
    # against, so every commit reachable from HEAD is the outgoing set. A remote that
    # HAS refs but no resolvable default is genuinely unverifiable, and `git fetch
    # <remote>` is the repair that fixes it.
    for remote_name in "${ordered[@]}"; do
      if [ -z "$(git -C "$root" for-each-ref --format='%(refname)' "refs/remotes/$remote_name/")" ]; then
        outgoing_range='HEAD'
        range_kind='first-push'
        break
      fi
    done
  fi

  if [ -z "$outgoing_range" ]; then
    printf '%s\n' "Refused: cannot verify this push — the branch has no upstream and no remote default branch resolves from the recorded refs (remotes: ${remotes[*]}), so this gate checked nothing." >&2
    printf '%s\n' 'Repair: git fetch <remote>, then re-run.' >&2
    exit 1
  fi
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
  if [ "$range_kind" = first-push ]; then
    printf '%s\n' 'The outgoing set was assumed, not measured: no ref is recorded for a remote, so every commit reachable from HEAD was checked. If the remote already holds history, it has never been fetched here.' >&2
  fi
  printf '%s\n' 'Finish or squash the slice, then run: bash scripts/ci/push-check.sh' >&2
  exit 1
fi

printf 'PUSH OK %s %s\n' "$branch" "$sha"
exit 0
