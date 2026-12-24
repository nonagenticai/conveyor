# link-shared-libs.sh — shared-library repair for conveyor's tracked git hooks.
#
# SOURCED, never executed: .githooks/pre-commit and .githooks/pre-push source this file before
# chaining the machine-wide hook. It is not a git hook name, so git never runs it, and it carries
# no executable bit on purpose (an executable file in a hooks directory invites running it
# directly, where the hooks' logging functions are undefined).
#
# THE GAP THIS CLOSES (measured 2026-12-21: four agent sessions blocked in fresh worktrees)
# ------------------------------------------------------------------------------------------
# The machine-wide hook installer (gitops-production/scripts/hooks/install.sh) puts the shared
# secret-scan and rust-gate libraries into the hook directory it installs into. This repo sets
# core.hooksPath=.githooks, and the installed hooks resolve lib-secret-scan.sh through
# `git rev-parse --git-path hooks` — which honours core.hooksPath and is therefore resolved PER
# WORK TREE. The libraries are untracked (machine-installed, versioned by gitops-production), so
# a fresh `git worktree add` checks out the three tracked hooks but NOT the libraries. The
# chained shared hook then fails closed — this repo ships .betterleaks.toml, so a missing
# library is a refusal, not a warning — and no work tree can commit until somebody discovers the
# hidden per-work-tree step. The refusal's own advice ("Re-run
# gitops-production/scripts/hooks/install.sh") points at the machine-wide installer, which
# honours core.hooksPath and installs into the effective hook dir — .githooks when
# core.hooksPath is set, as it is here — where it would clobber the tracked hooks. It is
# not a per-work-tree repair.
#
# scripts/install-hooks.sh closes the same gap with symlinks from <git-common-dir>/hooks/ when an
# operator runs it in a work tree. This helper performs the identical, idempotent linking at hook
# time — no per-work-tree step to remember — and REFUSES when a required library is missing from
# every directory the chained hook will look in, because a secret scan that did not run must
# never read as a clean scan. The shared root, whose .githooks/ already holds the libraries as
# regular files, is a no-op: regular files are never replaced.
#
# The library list and the link rule mirror scripts/install-hooks.sh. The two are kept in sync by
# comment, not by code: the hook must not depend on a script another lane may be mid-edit on.
# Regression test: scripts/ci/tests/hook_lib_link.sh.

# hg_link_shared_libs <absolute-git-common-dir>
#
# Runs with cwd = the repository root (both hooks cd there first) and:
#   1. links every shared library present in <common-dir>/hooks/ into the directory
#      core.hooksPath resolves to (a work tree's .githooks/), as a symlink — never replacing a
#      regular file, refreshing a dangling symlink;
#   2. returns 1, setting HG_MISSING to a description of each library the chained hook will need
#      but cannot find, when a required library is absent from every directory it resolves from.
# Returns 0 when there is nothing to repair (no shared hook installed — a fresh clone keeps its
# current no-op behaviour) or when every required library resolves.
hg_link_shared_libs() {
  local common_dir="$1"
  local shared_hooks="$common_dir/hooks"
  # The set scripts/install-hooks.sh links.
  local libs="lib-secret-scan.sh lib-rust-gate.sh lib-prepush-remote.sh prepush-remote-runner.sh"
  local lib src dst eff_hook_dir

  # No shared hook installed in the common dir => no chain target => nothing the chained hook
  # will fail on. Do nothing (fresh clone: the tracked hooks chain to nothing and stay no-ops).
  [ -f "$shared_hooks/pre-commit" ] || [ -f "$shared_hooks/pre-push" ] || return 0

  # The directory the chained hook resolves its secret-scan library through: exactly
  # `git rev-parse --git-path hooks`, which honours core.hooksPath.
  eff_hook_dir="$(git rev-parse --git-path hooks 2>/dev/null || true)"
  if [ -z "$eff_hook_dir" ] || [ ! -d "$eff_hook_dir" ]; then
    eff_hook_dir=".githooks"
  fi

  for lib in $libs; do
    src="$shared_hooks/$lib"
    dst="$eff_hook_dir/$lib"
    [ -e "$src" ] || continue
    if [ -L "$dst" ]; then
      # Fast path (stat/readlink only): symlink already points at the source and the source
      # exists (checked above), so there is nothing to repair — skip the rm+ln rewrite so a
      # correctly linked work tree pays no syscall churn on every commit and push.
      if [ "$(readlink "$dst" 2>/dev/null || true)" = "$src" ]; then
        continue
      fi
      # A symlink pointing elsewhere or dangling (e.g. after the repository moved): refresh it.
      rm -f "$dst"
      ln -s "$src" "$dst"
    elif [ ! -e "$dst" ]; then
      ln -s "$src" "$dst"
    fi
    # A regular file is kept as-is: it is the machine installer's copy (the shared root
    # case) or something an operator placed there. Never replaced.
  done

  # Required set — mirrors what the chained hooks actually resolve, and from where:
  #  - lib-secret-scan.sh is resolved through core.hooksPath, so it must be present in the
  #    effective hook directory after linking. This repo ships .betterleaks.toml, so the
  #    chained hook refuses the commit/push when it is missing (tier A).
  #  - lib-rust-gate.sh is resolved next to the hook script itself (the common dir), and is
  #    required only in a Rust repository — the exact rule the chained hooks apply.
  HG_MISSING=""
  if [ ! -e "$eff_hook_dir/lib-secret-scan.sh" ]; then
    HG_MISSING="$HG_MISSING
  - lib-secret-scan.sh: not in $eff_hook_dir/ (where core.hooksPath resolves) nor in $shared_hooks/"
  fi
  if [ -f Cargo.toml ] && [ ! -e "$shared_hooks/lib-rust-gate.sh" ]; then
    HG_MISSING="$HG_MISSING
  - lib-rust-gate.sh: not in $shared_hooks/ (where the chained hook resolves it), and this is a Rust repository"
  fi

  [ -z "$HG_MISSING" ] || return 1
  return 0
}
