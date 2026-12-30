#!/usr/bin/env bash
# Guard: a workflow that runs on a merge to main (`push` to main) or in the merge queue
# (`merge_group`) must never cancel an in-flight run. publish-record.yml has one fixed, repo-wide
# concurrency group; with `cancel-in-progress: true` a second merge that landed while a
# publication was in flight cancelled it mid-flight — run 48971497084 carries the annotation
# "Canceling since a higher priority waiting request for publish-record exists" — and a publish
# must complete. It now queues, as does every other publication workflow.
# @verify=WFCANCEL.1
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
true_re="^[[:space:]]*cancel-in-progress:[[:space:]]*(\"true\"|'true'|true)[[:space:]]*(#.*)?\$"

# Guarded: the workflow triggers on a push to main or on merge_group.
runs_on_main_or_merge_group() {
  local wf=$1
  if grep -qE '^[[:space:]]*merge_group:[[:space:]]*$' "$wf"; then
    return 0
  fi
  awk '
    /^[[:space:]]*push:[[:space:]]*$/ {
      match($0, /^[[:space:]]*/); indent = RLENGTH; inp = 1; next
    }
    inp {
      if ($0 ~ /^[[:space:]]*$/ || $0 ~ /^[[:space:]]*#/) next
      match($0, /^[[:space:]]*/)
      if (RLENGTH <= indent) { inp = 0; next }
      if (($0 ~ /branches:/ &&
           ($0 ~ /(^|[^[:alnum:]_.-])main([^[:alnum:]_.-]|$)/ || $0 ~ /-[[:space:]]*main[[:space:]]*$/)) ||
          $0 ~ /^[[:space:]]*-[[:space:]]*["\047]?main["\047]?[[:space:]]*$/) { found = 1; exit }
    }
    END { exit found ? 0 : 1 }
  ' "$wf"
}

failed=0
for wf in "$root"/.github/workflows/*.yml; do
  [ -e "$wf" ] || continue
  runs_on_main_or_merge_group "$wf" || continue
  while IFS= read -r hit; do
    [ -n "$hit" ] || continue
    echo "FAIL ${wf#"$root"/}:${hit} — a push-to-main or merge_group workflow must not set cancel-in-progress: true" >&2
    failed=1
  done < <(grep -nE "$true_re" "$wf" || true)
done

if [ "$failed" -ne 0 ]; then
  exit 1
fi
echo "ok: no push-to-main or merge_group workflow cancels an in-flight run"
