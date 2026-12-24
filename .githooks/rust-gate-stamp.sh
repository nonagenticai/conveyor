# shellcheck shell=bash
# rust-gate-stamp.sh — reuse a passing pre-commit Rust gate verdict at pre-push time.
#
# SOURCED by .githooks/pre-commit and .githooks/pre-push. Not a git hook name; carries no
# executable bit on purpose. It has no side effects on source; only the rgs_* functions do work.
#
# WHY
# ---
# Measured on m4: a Rust-touching commit+push runs the shared local Rust gate twice on the
# identical tree — once from the shared pre-commit hook and again from the shared pre-push hook.
# `cargo fmt --all -- --check` measured 10.6–25.3 s under load (3.6–4.0 s idle) and
# `cargo metadata --locked` adds more; the second run judges the same content for the same answer.
#
# WHAT
# ----
# After a successful pre-commit Rust gate, write one line atomically to
#
#     <git-common-dir>/rust-gate-stamp
#
#     <tree-sha> <config-sha>
#
# - <tree-sha> is `git write-tree` at commit time (pre-commit has no commit yet — the staged
#   tree is what the commit will record). pre-push compares it with `git rev-parse HEAD^{tree}`.
#   Both must be equal: any content change, amend that changes content, or a rebase/merge
#   producing a different tree invalidates the stamp.
# - <config-sha> covers the Rust-related configuration outside the tree: the tree's Rust
#   manifest/lock/toolchain/.cargo entries, the shared hook files that own the gate
#   (lib-rust-gate.sh, pre-commit, pre-push from <git-common-dir>/hooks), and the rustup
#   settings file (default toolchain) when present. Anything changed => full gate.
# - The stamp is written only when the working tree matches the index (`git diff --quiet`):
#   the local gate reads the working tree, while the commit records the index, so a partially
#   staged file means the gate judged content the commit will not carry. No stamp then.
#
# pre-push reuses the verdict ONLY when tree-sha and config-sha both match, the repository is a
# Rust repository that the shared pre-push hook would gate (Cargo.toml present, no root Python
# manifest), and the gate is in local mode (`CODING_GATE_RUST` is not remote/1/yes/true — the
# remote gate builds and tests and is never short-circuited). Anything else runs the full gate.
# A missing or malformed stamp is a cache miss, never an error.
#
# HOW pre-push skips the shared hook's local cargo calls without editing the machine-installed
# shared hook: the tracked wrapper puts a tiny `cargo` shim first on PATH for the shared hook's
# process only. The shim answers exit 0 ONLY for the two exact local-gate invocations
# (`cargo fmt --all -- --check`, `cargo metadata --locked --format-version 1`) and execs the real
# cargo for anything else. The shared hook still runs its secret scan, workflow lint (actionlint)
# and every other gate unchanged. If cargo is missing, or mktemp fails, the wrapper falls back
# to executing the shared hook with the normal PATH (full gate).
#
# The stamp lives under the git common dir, so git clean/checkout logic never treats it as a
# work-tree file; the atomic write uses a same-directory temp file that is removed on failure.

#: Private: the stamp filename under the git common directory.
RGS_STAMP_NAME="rust-gate-stamp"

#: The Rust-input path predicate, mirroring lib-rust-gate.sh's coding_gate_rust_staged.
#: Kept as one regex string so the two spots in this file cannot drift.
RGS_RUST_PATH_RE='(^|/)(Cargo\.toml|Cargo\.lock|rust-toolchain[^/]*)$|\.rs$|(^|/)\.cargo/'

# rgs_common_dir — absolute path of the repository's git common dir (all worktrees share it).
rgs_common_dir() {
  local d=""
  d="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null || true)"
  if [ -z "$d" ]; then
    d="$(git rev-parse --git-common-dir 2>/dev/null || true)"
  fi
  printf '%s\n' "$d"
}

# rgs_stamp_path — path of the stamp file under the git common dir.
rgs_stamp_path() {
  local common
  common="$(rgs_common_dir)"
  [ -n "$common" ] || return 1
  printf '%s/%s\n' "$common" "$RGS_STAMP_NAME"
}

# rgs_staged_touches_rust — true when the staged index changes at least one Rust input.
# Mirrors coding_gate_rust_staged from lib-rust-gate.sh (same regex). Here-string, not a pipe
# into grep -q: callers run with pipefail and grep -q would SIGPIPE the writer.
rgs_staged_touches_rust() {
  local staged
  staged="$(git diff --cached --name-only 2>/dev/null || true)"
  [ -n "$staged" ] || return 1
  grep -qE "$RGS_RUST_PATH_RE" <<<"$staged"
}

# rgs_shared_hook_hash <name> — blob hash of a file in <git-common-dir>/hooks, or "absent".
rgs_shared_hook_hash() {
  local name="$1" common hooks f h
  common="$(rgs_common_dir)"
  hooks="$common/hooks"
  f="$hooks/$name"
  if [ -f "$f" ]; then
    h="$(git hash-object "$f" 2>/dev/null || true)"
    if [ -n "$h" ]; then
      printf 'file:%s\n' "$h"
      return 0
    fi
    printf 'unreadable\n'
    return 0
  fi
  printf 'absent\n'
}

# rgs_config_hash <tree-sha> — hash of the Rust-related configuration for a tree.
# Deterministic and cheap: git ls-tree + git hash-object; no cargo invocation.
rgs_config_hash() {
  local tree="$1" entries shared settings="absent" tmp
  [ -n "$tree" ] || { printf 'no-tree\n'; return 0; }
  entries="$(git ls-tree -r "$tree" 2>/dev/null \
    | LC_ALL=C grep -E '(^|[[:space:]/])(Cargo\.toml|Cargo\.lock|rust-toolchain[^/]*)$|(^|[[:space:]/])\.cargo/' \
    || true)"
  shared="$(rgs_shared_hook_hash lib-rust-gate.sh)$(rgs_shared_hook_hash pre-commit)$(rgs_shared_hook_hash pre-push)"
  if [ -n "${HOME:-}" ] && [ -f "$HOME/.rustup/settings.toml" ]; then
    settings="$(git hash-object "$HOME/.rustup/settings.toml" 2>/dev/null || true)"
    [ -n "$settings" ] || settings="unreadable"
  fi
  tmp="$(printf '%s\n%s\n%s\n' "$entries" "$shared" "$settings")"
  printf '%s' "$tmp" | git hash-object --stdin 2>/dev/null || printf 'no-hash\n'
}

# rgs_write_stamp <tree-sha> <config-hash> [stamp-file] — atomic write (temp file in the same
# directory, then rename). Returns 0 on success, non-zero without leaving a temp file behind.
rgs_write_stamp() {
  local tree="$1" cfg="$2" file="${3:-}" dir tmp
  [ -n "$tree" ] && [ -n "$cfg" ] || return 1
  if [ -z "$file" ]; then
    file="$(rgs_stamp_path)" || return 1
  fi
  dir="$(dirname "$file")"
  [ -d "$dir" ] || return 1
  tmp="$(mktemp "$dir/.$RGS_STAMP_NAME.XXXXXX" 2>/dev/null)" || return 1
  if ! printf '%s %s\n' "$tree" "$cfg" >"$tmp"; then
    rm -f "$tmp"
    return 1
  fi
  if ! mv -f "$tmp" "$file"; then
    rm -f "$tmp"
    return 1
  fi
  return 0
}

# rgs_should_reuse <tree-sha> <config-hash> [stamp-file] — 0 only on an exact match of both
# fields. Missing, empty, malformed or multi-line stamp => 1 (run the full gate).
rgs_should_reuse() {
  local tree="$1" cfg="$2" file="${3:-}" line f1 f2 rest
  [ -n "$tree" ] && [ -n "$cfg" ] || return 1
  if [ -z "$file" ]; then
    file="$(rgs_stamp_path)" || return 1
  fi
  [ -f "$file" ] || return 1
  line="$(cat "$file" 2>/dev/null || true)"
  [ -n "$line" ] || return 1
  # Exactly two whitespace-separated fields; any third token / newline is malformed.
  case "$line" in
    *$'\n'*) return 1 ;;
  esac
  read -r f1 f2 rest <<<"$line" || true
  [ -n "$f1" ] && [ -n "$f2" ] && [ -z "${rest:-}" ] || return 1
  [ "$f1" = "$tree" ] && [ "$f2" = "$cfg" ] || return 1
  return 0
}

# rgs_is_remote_mode — true when CODING_GATE_RUST selects the remote `coding` gate.
# Mirrors coding_gate_is_remote from lib-rust-gate.sh.
rgs_is_remote_mode() {
  case "${CODING_GATE_RUST:-local}" in
    remote | 1 | yes | true) return 0 ;;
    *) return 1 ;;
  esac
}

# rgs_record_pre_commit — called by .githooks/pre-commit after the shared hook passed.
# Writes the stamp only when the shared hook ran the Rust gate on this staged set, the working
# tree agrees with the index (so the working-tree gate judged the committed content), and the
# staged tree can be computed. Always best-effort: returns non-zero on "no stamp", never blocks.
rgs_record_pre_commit() {
  local tree cfg
  [ -f Cargo.toml ] || return 1
  rgs_staged_touches_rust || return 1
  # The local gate reads the WORKING TREE; the commit records the INDEX. A partially staged
  # tree means those are different trees, so the verdict is not transferable.
  git diff --quiet 2>/dev/null || return 1
  tree="$(git write-tree 2>/dev/null)" || return 1
  [ -n "$tree" ] || return 1
  cfg="$(rgs_config_hash "$tree")" || return 1
  rgs_write_stamp "$tree" "$cfg" || return 1
}

# rgs_pre_push_reuse_allowed — called by .githooks/pre-push before chaining the shared hook.
# Returns 0 and sets RGS_REUSE_TREE / RGS_REUSE_CONFIG when the pre-commit Rust verdict can be
# reused for HEAD; returns 1 whenever anything is different (full gate runs as today).
rgs_pre_push_reuse_allowed() {
  local tree cfg
  rgs_is_remote_mode && return 1
  # The shared pre-push hook only reaches its Rust gate for a Rust repository without a root
  # Python manifest (pre-push dispatch mirrors that). Anywhere else there is nothing to reuse.
  [ -f Cargo.toml ] || return 1
  if [ -f pyproject.toml ] || [ -f requirements.txt ]; then
    return 1
  fi
  tree="$(git rev-parse --verify -q 'HEAD^{tree}' 2>/dev/null)" || return 1
  [ -n "$tree" ] || return 1
  cfg="$(rgs_config_hash "$tree")" || return 1
  # shellcheck disable=SC2034  # read by .githooks/pre-push after this returns 0
  RGS_REUSE_TREE="$tree"
  # shellcheck disable=SC2034
  RGS_REUSE_CONFIG="$cfg"
  rgs_should_reuse "$tree" "$cfg"
}
