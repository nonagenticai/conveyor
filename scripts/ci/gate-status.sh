#!/usr/bin/env bash
# Publish this worktree's gate pass as the commit status `conveyor/gate-affected-local` (#4588), so
# a session without this worktree can see it. Runs on request: `bash scripts/ci/gate-status.sh`
# after a pass, or GATE_PUBLISH_STATUS=1 on gate-affected.sh.
#
# Who can write it: any token with `statuses: write` on the repository. What it proves: nothing.
# It repeats what the local stamp says, so no gate, hook or workflow accepts it as evidence. The
# compile/lint verdict belongs to ci-public at integration/merge_group/main (preflight.yml is
# manual dispatch only); if a manual preflight run exists at this commit, its URL is linked.
#
# Best effort: it always exits 0, because the stamp is already written and stays the record.
set -uo pipefail
repo="${GATE_STATUS_REPO:-nonagenticai/conveyor}"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
warn() { echo "WARN: gate status not published: $*"; exit 0; }

gitdir="$(git rev-parse --absolute-git-dir)" || warn "no git directory"
head="$(git rev-parse HEAD)"
stamped="$(cut -d' ' -f1 "$gitdir/conveyor-gate-ok" 2>/dev/null || true)"
[ "$stamped" = "$head" ] || warn "no gate stamp for $head"

# Link a manual preflight run only when one passed for this commit; none is normal now.
fields=(-f state=success -f context=conveyor/gate-affected-local
  -f "description=Self-reported: static checks passed. Rust tests NOT run locally; the PR's checks context proves them")
if verdict="$(python3 -I "$here/preflight_verdict.py" --sha "$head" --repo "$repo" 2>/dev/null)"; then
  url="$(printf '%s\n' "$verdict" | grep -oE 'https://[^ ]+' | head -1 || true)"
  [ -z "$url" ] || fields+=(-f "target_url=$url")
fi
gh api -X POST "repos/$repo/statuses/$head" "${fields[@]}" >/dev/null 2>&1 \
  || warn "$head is not pushed, or gh is missing or not permitted"
echo "gate status: conveyor/gate-affected-local on $head (self-reported)"
