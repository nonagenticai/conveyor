#!/usr/bin/env bash
# install-hooks.sh — point this clone's git hooks at the checked-in `.githooks/` directory.
#
# The hooks are version-controlled, so a clone opts in once instead of copying files by hand:
#   python3 scripts/install-hooks.sh
#
# It sets `core.hooksPath=.githooks`, checks the hooks the repo ships are executable, links the
# shared local-CI hook libraries installed in `<git-common-dir>/hooks/` into `.githooks/` (a
# linked worktree does not share the main clone's working tree, and the shared pre-commit resolves
# its libraries through `git rev-parse --git-path hooks`, which honours core.hooksPath), verifies
# a required library is present, and reads the setting back so a silent failure (a typo, an unset
# repo) is impossible. Idempotent.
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

# The shared local-CI hooks live in the common git directory's hooks/ folder (for a linked
# worktree that is the main clone's .git/hooks). Resolve it absolutely so the symlink targets are
# valid from any worktree; fall back for git versions without --path-format.
common_dir="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null || true)"
if [ -z "$common_dir" ]; then
  raw_common="$(git rev-parse --git-common-dir 2>/dev/null || true)"
  if [ -n "$raw_common" ]; then
    common_dir="$(cd "$raw_common" 2>/dev/null && pwd || true)"
  fi
fi
if [ -z "$common_dir" ] || [ ! -d "$common_dir" ]; then
  common_dir="$(cd "$(git rev-parse --git-dir 2>/dev/null || echo .git)" 2>/dev/null && pwd || true)"
fi

shared_hooks="$common_dir/hooks"
shared_libs="lib-secret-scan.sh lib-rust-gate.sh lib-prepush-remote.sh prepush-remote-runner.sh"

# Fail loudly when a shared hook is installed but the library it needs is absent from the common
# hooks directory: a partial install must never look like a working secret scan.
required_libs=""
if [ -f "$shared_hooks/pre-commit" ] || [ -f "$shared_hooks/pre-push" ]; then
  required_libs="lib-secret-scan.sh"
fi
if [ -f "$shared_hooks/pre-commit" ] && [ -f "$root/Cargo.toml" ]; then
  required_libs="$required_libs lib-rust-gate.sh"
fi

missing=""
for lib in $required_libs; do
  if [ ! -f "$shared_hooks/$lib" ]; then
    missing="$missing $lib"
  fi
done
if [ -n "$missing" ]; then
  for lib in $missing; do
    echo "install-hooks: required shared hook library missing: $lib (expected at $shared_hooks/$lib)" >&2
  done
  echo "install-hooks: hook install INCOMPLETE — link or reinstall the shared hooks, then re-run" >&2
  exit 1
fi

linked=""
for lib in $shared_libs; do
  src="$shared_hooks/$lib"
  if [ ! -e "$src" ]; then
    continue
  fi
  dst=".githooks/$lib"
  if [ -L "$dst" ]; then
    rm -f "$dst"
    ln -s "$src" "$dst"
    linked="$linked $lib"
  elif [ -e "$dst" ]; then
    # Never overwrite a tracked/regular file that happens to have the same name.
    echo "install-hooks: keeping existing .githooks/$lib (not replacing a regular file)" >&2
  else
    ln -s "$src" "$dst"
    linked="$linked $lib"
  fi
done

git config --local core.hooksPath .githooks

configured="$(git config --local --get core.hooksPath || true)"
if [ "$configured" != ".githooks" ]; then
  echo "install-hooks: core.hooksPath is '${configured:-unset}', expected '.githooks'" >&2
  exit 1
fi

if [ -n "$linked" ]; then
  echo "install-hooks: linked shared hook libraries:$linked"
else
  echo "install-hooks: no shared hook libraries installed in $shared_hooks"
fi

echo "install-hooks: core.hooksPath=.githooks (.githooks/commit-msg, .githooks/pre-commit and .githooks/pre-push installed)"
