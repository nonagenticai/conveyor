#!/usr/bin/env bash
# The local gate's durable pass: <full HEAD sha> <epoch> in the worktree's git dir.
# block-ungated-pr.py reads it at `gh pr create`; success-only by construction (called by
# gate-affected.sh only after every check passed).
set -euo pipefail
root="$(git rev-parse --show-toplevel)"
gitdir="$(git -C "$root" rev-parse --absolute-git-dir)"
head="$(git -C "$root" rev-parse HEAD)"
printf '%s %s\n' "$head" "$(date +%s)" > "$gitdir/conveyor-gate-ok"
