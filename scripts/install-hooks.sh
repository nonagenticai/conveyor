#!/usr/bin/env bash
# install-hooks.sh — point this clone's git hooks at the checked-in `.githooks/` directory.
#
# The hooks are version-controlled, so a clone opts in once instead of copying files by hand:
#   bash scripts/install-hooks.sh
#
# It sets `core.hooksPath=.githooks`, checks the hooks the repo ships are executable, links the
# shared local-CI hook libraries installed in `<git-common-dir>/hooks/` into `.githooks/` (a
# linked worktree does not share the main clone's working tree, and the shared pre-commit resolves
# its libraries through `git rev-parse --git-path hooks`, which honours core.hooksPath), verifies
# a required library is present, and reads the setting back so a silent failure (a typo, an unset
# repo) is impossible. Idempotent.
#
# It verifies every entry of `.githooks/` against the blob this repository tracks before it changes
# anything, and REFUSES rather than activating content the repository does not carry. Git runs any
# executable hook name under `core.hooksPath`, not only the three names this repository ships, so
# the set that is verified is the directory and not a list of names. See the verification block
# below for what it can and cannot tell apart.
set -euo pipefail

# Resolve the top level and the common git directory in one `git rev-parse`: a linked worktree
# does not share the main clone's working tree, and the shared hooks live in the common dir.
# Fall back for git versions without --path-format.
root=""
common_dir=""
rev_out=""
if rev_out="$(git rev-parse --show-toplevel --path-format=absolute --git-common-dir 2>/dev/null)"; then
  root="${rev_out%%$'\n'*}"
  case "$rev_out" in
    *$'\n'*) common_dir="${rev_out#*$'\n'}" ;;
  esac
fi
if [ -z "$root" ]; then
  root="$(git rev-parse --show-toplevel 2>/dev/null)" || {
    echo "install-hooks: not inside a git repository" >&2
    exit 1
  }
fi
cd "$root"

# --- Verify before mutating ---------------------------------------------------------------
# A hook whose working-tree content is not the blob this repository tracks at HEAD is not this
# repository's hook. Git records no provenance: the very same difference is produced by a
# developer mid-edit and by an external tool overwriting the file, and `git status` /
# `git diff --cached` only say WHERE a change lives (unstaged, staged), never WHOSE it is. So
# the difference is reported as a fact and no cause is ever claimed.
#
# While any hook is unverified this script changes nothing and does not set core.hooksPath.
# Activating the directory would make unverified content run on every commit and every push,
# which is the one outcome this script must never produce: a warning printed next to a hook that
# is then blessed is not a control.
#
# A repository with no commits has no reference to compare against. That case proceeds — it is
# the documented first install into a fresh repository — and verifies nothing; the hooks are then
# whatever the operator placed there, and nothing here claims otherwise.

# The hooks this repository ships. An install run from anywhere other than a conveyor checkout
# cannot proceed without them, so a missing one is an error, not something to verify.
required_hooks=".githooks/commit-msg .githooks/pre-commit .githooks/pre-push"
for hook in $required_hooks; do
  if [ ! -f "$hook" ]; then
    echo "install-hooks: $hook is missing; run this from the conveyor checkout" >&2
    exit 1
  fi
done

# Shared hook libraries this script links into .githooks/ itself. They are untracked by design, so
# the enumeration below skips them by name; without that skip a second run would refuse the output
# of the first. The skip's own limit is stated rather than hidden: a library swapped for a regular
# file of the same name is not checked here. pre-commit and pre-push *source* those libraries, so
# that path is a separate concern from the hooks git executes.
shared_libs="lib-secret-scan.sh lib-rust-gate.sh lib-prepush-remote.sh prepush-remote-runner.sh"

# What must be verified is the directory, not a list of hook names. Git consults
# <core.hooksPath>/<name> for every hook name it knows -- githooks(5) documents 28 of them
# (applypatch-msg, commit-msg, post-commit, pre-push, reference-transaction, ...) and gains more
# between releases -- and runs the one that carries the executable bit. Measured against git
# 2.56.1: an untracked executable .githooks/post-commit RUNS on the next commit; a non-executable
# one is skipped with a hint; a directory named post-commit makes git print `fatal: cannot exec`
# and skip it, but the commit still completes (rc=0) -- only a directory named pre-commit aborts
# the commit (rc=1); a file under a name git does not know is never run. A loop over the three
# names this repository happens to ship therefore leaves a planted .githooks/post-commit
# unchecked: it returns 0, sets core.hooksPath, and the foreign hook runs.
#
# Enumerating the directory is deliberately stricter than git's execution set -- it also refuses a
# stray file git would never run -- because .githooks/ is a directory about to become git's hook
# path, and content there that this repository does not track has no business being blessed.
#
# Two exclusions, both deliberate:
#   - $shared_libs, by name, for the idempotency reason above.
#   - hidden entries. No git hook name begins with ".", so none of them can be executed, and
#     skipping them keeps a macOS .DS_Store from failing an otherwise clean install.
unverified=""
untracked=""

# Batch the verification: one `git ls-tree` reads every tracked blob hash under .githooks and
# one `git hash-object --stdin-paths` hashes the working-tree entries, instead of two git
# processes per entry. Unusual entry names or non-regular entries fall back to the per-entry
# checks so the verdict and its wording are unchanged.
batch=1
for entry in .githooks/*; do
  [ -e "$entry" ] || [ -L "$entry" ] || continue
  base="${entry##*/}"
  case "$base" in
    *[!A-Za-z0-9._-]*) batch=0 ;;
  esac
  if [ -L "$entry" ] || [ ! -f "$entry" ]; then
    batch=0
  fi
done

head_exists=0
tracked_map=""
if [ "$batch" -eq 1 ]; then
  # `git ls-tree` fails when HEAD does not resolve (unborn/absent branch), which is the
  # no-reference case; an existing HEAD with no `.githooks` entries succeeds with no output.
  if tracked_raw="$(git ls-tree -r HEAD -- .githooks 2>/dev/null)"; then
    head_exists=1
    while IFS= read -r line; do
      [ -n "$line" ] || continue
      meta="${line%%$'\t'*}"
      path="${line#*$'\t'}"
      oid="${meta##* }"
      tracked_map="${tracked_map}${path}"$'\t'"${oid}"$'\n'
    done <<EOF
$tracked_raw
EOF
  fi
fi

if [ "$batch" -eq 1 ]; then
  verify_entries=()
  verify_expected=()
  verify_paths=""
  if [ "$head_exists" -eq 1 ]; then
    for entry in .githooks/*; do
      # An unmatched glob stays literal, and -e/-L reject it, so an empty directory needs no nullglob.
      [ -e "$entry" ] || [ -L "$entry" ] || continue
      base="${entry##*/}"
      is_managed=0
      for lib in $shared_libs; do
        if [ "$base" = "$lib" ]; then
          is_managed=1
          break
        fi
      done
      if [ "$is_managed" -eq 1 ]; then
        continue
      fi
      tracked=""
      while IFS= read -r line; do
        case "$line" in
          "$entry"$'\t'*) tracked="${line#*$'\t'}"; break ;;
        esac
      done <<EOF
$tracked_map
EOF
      if [ -z "$tracked" ]; then
        untracked="$untracked $entry"
      else
        n=${#verify_entries[@]}
        verify_entries[$n]="$entry"
        verify_expected[$n]="$tracked"
        if [ -z "$verify_paths" ]; then
          verify_paths="$entry"
        else
          verify_paths="${verify_paths}"$'\n'"$entry"
        fi
      fi
    done
  fi
  if [ "${#verify_entries[@]}" -gt 0 ]; then
    batch_ok=0
    if hashes="$(git hash-object --stdin-paths 2>/dev/null <<EOF
$verify_paths
EOF
)"; then
      batch_ok=1
    fi
    h_idx=0
    if [ "$batch_ok" -eq 1 ]; then
      while IFS= read -r hline; do
        if [ "$h_idx" -ge "${#verify_entries[@]}" ]; then
          batch_ok=0
          break
        fi
        if [ "$hline" != "${verify_expected[$h_idx]}" ]; then
          unverified="$unverified ${verify_entries[$h_idx]}"
        fi
        h_idx=$((h_idx + 1))
      done <<EOF
$hashes
EOF
    fi
    if [ "$batch_ok" -ne 1 ] || [ "$h_idx" -ne "${#verify_entries[@]}" ]; then
      # A failed or partial batch must not be read as a pass: redo every entry one at a time.
      unverified=""
      untracked=""
      batch=0
    fi
  fi
fi

if [ "$batch" -eq 0 ]; then
  # Per-entry fallback for unusual entry names or non-regular files. git rev-parse echoes the
  # argument back on stdout when a revision does not resolve, so the exit status is the only
  # reliable signal; clear the value on every non-zero exit.
  head_exists=0
  if git rev-parse --verify --quiet HEAD >/dev/null 2>&1; then
    head_exists=1
  fi
  for entry in .githooks/*; do
    [ -e "$entry" ] || [ -L "$entry" ] || continue
    base="${entry##*/}"
    is_managed=0
    for lib in $shared_libs; do
      if [ "$base" = "$lib" ]; then
        is_managed=1
        break
      fi
    done
    if [ "$is_managed" -eq 1 ]; then
      continue
    fi
    if [ "$head_exists" -ne 1 ]; then
      continue
    fi
    tracked=""
    if tracked="$(git rev-parse "HEAD:$entry" 2>/dev/null)"; then
      :
    else
      tracked=""
    fi
    if [ -z "$tracked" ]; then
      untracked="$untracked $entry"
    elif [ "$(git hash-object "$entry")" != "$tracked" ]; then
      unverified="$unverified $entry"
    fi
  done
fi

if [ -n "$unverified$untracked" ]; then
  paths="$unverified$untracked"
  paths="${paths# }"
  {
    echo "install-hooks: REFUSED - a hook is not the content this repository tracks"
    for hook in $unverified; do
      echo "install-hooks:   $hook - working-tree content differs from the blob tracked at HEAD"
    done
    for hook in $untracked; do
      echo "install-hooks:   $hook - not tracked at HEAD"
    done
    echo "install-hooks: git records no provenance, so this script cannot say whether the difference"
    echo "install-hooks: is your own uncommitted work or a file another tool placed here, and it"
    echo "install-hooks: claims no cause. Nothing was changed: no hook file was modified and"
    echo "install-hooks: core.hooksPath was not set, so nothing was activated."
    if [ "$(git config --local --get core.hooksPath 2>/dev/null || true)" = ".githooks" ]; then
      echo "install-hooks: NOTE: core.hooksPath already points at .githooks in this clone, so the"
      echo "install-hooks: file(s) above are already in effect; resolving them is the fix."
    fi
    echo "install-hooks: keep the change, then re-run this script:"
    echo "install-hooks:   git stash push -- $paths"
    echo "install-hooks: or commit it, if it is your change. To see what differs:"
    echo "install-hooks:   git diff -- $paths"
    echo "install-hooks: restoring the tracked version below DISCARDS that change; run it only once"
    echo "install-hooks: you have confirmed it is not work you need:"
    echo "install-hooks:   git restore --source=HEAD --worktree -- $paths"
  } >&2
  exit 1
fi

for hook in $required_hooks; do
  chmod +x "$hook"
done

# The shared local-CI hooks live in the common git directory's hooks/ folder (for a linked
# worktree that is the main clone's .git/hooks). Resolved absolutely above where the git version
# supports --path-format; fall back for older git or an empty/odd result.
if [ -z "$common_dir" ] || [ ! -d "$common_dir" ]; then
  common_dir="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null || true)"
fi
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
# $shared_libs is defined above, before verification, so the enumeration can skip it by name.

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
