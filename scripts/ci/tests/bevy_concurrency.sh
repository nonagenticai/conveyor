#!/usr/bin/env bash
# Guard for the bevy workflow's concurrency. Measured 2026-12-11: push runs 48775570264,
# 48770878563, 48765253864 and 48764619574 were all CANCELLED within seconds of a
# workflow_dispatch bevy run on the same ref, because both shared `bevy-${{ github.ref }}`.
# A 20-40 minute measurement must never be lost to an unrelated push, so the group keys on the
# event name and only a branch push may cancel.
# @verify=BEVYCANCEL.1
# @verify=BEVYCANCEL.2
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
workflow="$root/.github/workflows/bevy.yml"

group="$(grep -m1 -E '^[[:space:]]*group: bevy-' "$workflow" || true)"
cancel="$(grep -m1 -E '^[[:space:]]*cancel-in-progress:' "$workflow" || true)"

test -n "$group" || { echo "missing the bevy concurrency group"; exit 1; }
test -n "$cancel" || { echo "missing the bevy cancel-in-progress rule"; exit 1; }

case "$group" in
  *'bevy-${{ github.ref }}-${{ github.event_name }}'*) ;;
  *) echo "the bevy concurrency group does not key on the event name: $group"; exit 1 ;;
esac

case "$cancel" in
  *"github.event_name == 'push' && github.ref != 'refs/heads/main'"*) ;;
  *) echo "the bevy cancel-in-progress does not cancel pushes only: $cancel"; exit 1 ;;
esac

# The comment above the block names the measured cancelled runs, so the rule keeps its evidence.
grep -q '48775570264' "$workflow" || { echo "the concurrency comment does not name run 48775570264"; exit 1; }
grep -q '48764619574' "$workflow" || { echo "the concurrency comment does not name run 48764619574"; exit 1; }

echo "ok: the bevy concurrency cancels pushes only; a dispatched run is never cancelled by a push"
