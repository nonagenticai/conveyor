#!/usr/bin/env bash
# install-hooks.sh — point this clone's git hooks at the checked-in `.githooks/` directory.
#
# The hooks are version-controlled, so a clone opts in once instead of copying files by hand:
#   python3 scripts/install-hooks.sh
#
# It sets `core.hooksPath=.githooks`, checks the hooks the repo ships are executable, and reads
# the setting back so a silent failure (a typo, an unset repo) is impossible. Idempotent.
set -euo pipefail

root="$(git rev-parse --show-toplevel 2>/dev/null)" || {
  echo "install-hooks: not inside a git repository" >&2
  exit 1
}
cd "$root"

for hook in .githooks/commit-msg .githooks/pre-commit .githooks/pre-push; do
  if [ ! -f "$hook" ]; then
    echo "install-hooks: $hook is missing; run this from the conveyor checkout" >&2
    exit 1
  fi
  chmod +x "$hook"
done

git config --local core.hooksPath .githooks

configured="$(git config --local --get core.hooksPath || true)"
if [ "$configured" != ".githooks" ]; then
  echo "install-hooks: core.hooksPath is '${configured:-unset}', expected '.githooks'" >&2
  exit 1
fi

echo "install-hooks: core.hooksPath=.githooks (.githooks/commit-msg, .githooks/pre-commit and .githooks/pre-push installed)"
