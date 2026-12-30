#!/usr/bin/env bash
# The local gate's durable pass: `<full HEAD sha> <epoch> <note>` in the worktree's git dir. The
# note says what the pass does not cover; readers use the first two fields.
# block-ungated-pr.py reads it at `gh pr create`; success-only by construction (called by
# gate-affected.sh only after every check passed).
set -euo pipefail
root="$(git rev-parse --show-toplevel)"
gitdir="$(git -C "$root" rev-parse --absolute-git-dir)"
head="$(git -C "$root" rev-parse HEAD)"
printf '%s %s rust-tests=not-run-locally proven-by=checks\n' "$head" "$(date +%s)" > "$gitdir/conveyor-gate-ok"
