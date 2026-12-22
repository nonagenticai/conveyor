#!/usr/bin/env bash
# Fixture matrix for scripts/install-hooks.sh hook verification.
#
# Provenance, stated so a reader can check it against the history rather than taking it on trust.
# The install-hooks.sh on origin/main verifies nothing at all: it chmod +x's the three hooks, links
# the shared libraries, sets core.hooksPath and reports success. A reader can confirm that with
#   git log --all -S "external installer"
#   git log --all -S "git checkout HEAD --" -- scripts/install-hooks.sh
# both of which return nothing but the commit that adds this matrix. There is no shipped revision
# that warned about a replaced hook. The "warned, then activated anyway" and "accused of an
# external installer" revisions this matrix was first written against were uncommitted work in
# progress in this worktree; this change supersedes them, and they are not in the repository's
# history. The defect they described is still real, but it was never a defect of the shipped
# script: the shipped script blessed anything, with no warning and no check.
#
# What the installer must do, and what these cases assert:
#
#   - refuse to activate an entry whose content is not the blob this repository tracks, and never
#     hand back a remedy that discards the operator's work.
#   - verify the whole hook directory, not three names. Git runs any executable hook name under
#     core.hooksPath, so a planted .githooks/post-commit must be caught (HOOKS.7).
#
# Git records no provenance: `git status` and `git diff --cached` say WHERE a change lives
# (unstaged, staged), never WHOSE it is. The same difference comes from a developer mid-edit and
# from an external tool overwriting the file. So these cases assert the installer claims no
# cause, changes nothing, and does not activate while an entry is unverified.
#
# @verify=HOOKS.1 a clean fixture with committed hooks reports all three as installed
# @verify=HOOKS.2 a hook differing from the tracked blob is refused, not activated, and never runs
# @verify=HOOKS.3 a repository with no commits proceeds; there is no reference to verify against
# @verify=HOOKS.4 an uncommitted local edit is refused with no cause claim and the edit survives
# @verify=HOOKS.5 a hook not tracked at HEAD is refused (the bypass through an untracked file)
# @verify=HOOKS.6 a hook already in effect through core.hooksPath is refused and says so
# @verify=HOOKS.7 a hook under a name this repository does not ship is refused and never runs
# @verify=HOOKS.8 re-running after the installer linked its own shared libraries still succeeds
# @verify=interp.1 the installer documents its own interpreter (conveyor#3318)
set -uo pipefail

REPO="$(git rev-parse --show-toplevel)"
cd "$REPO"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
has() {
  case "$1" in
    *"$2"*) return 0 ;;
    *) return 1 ;;
  esac
}

tmp="$(mktemp -d "${TMPDIR:-/tmp}/install-hooks-test.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

# Build a fixture repo with the real hooks committed to git so HEAD:<path> resolves.
# Pass "no-commit" as $2 to leave the repository without a HEAD.
build_repo() {
  local dir="$1" commit="${2:-yes}"
  mkdir -p "$dir/.githooks" "$dir/scripts"
  git -C "$dir" init -q
  git -C "$dir" config user.email test@example.invalid
  git -C "$dir" config user.name "test"
  git -C "$dir" config commit.gpgsign false
  cp "$REPO/.githooks/commit-msg" "$dir/.githooks/commit-msg"
  cp "$REPO/.githooks/pre-commit" "$dir/.githooks/pre-commit"
  cp "$REPO/.githooks/pre-push" "$dir/.githooks/pre-push"
  cp "$REPO/scripts/install-hooks.sh" "$dir/scripts/install-hooks.sh"
  chmod +x "$dir/.githooks/"* "$dir/scripts/install-hooks.sh"
  if [ "$commit" = "yes" ]; then
    git -C "$dir" add -A
    git -C "$dir" commit -q -s -m "base: checked-in hooks"
  fi
}

# Overwrite a hook with foreign content, as a machine-wide hook installer would.
plant_foreign() {
  local dir="$1"
  cat >"$dir/.githooks/pre-commit" <<'SH'
#!/usr/bin/env bash
# foreign hook installed by an external tool
echo "FOREIGN HOOK RAN - it allows the commit"
exit 0
SH
  chmod +x "$dir/.githooks/pre-commit"
}

hooks_path_of() { git -C "$1" config --local --get core.hooksPath 2>/dev/null || true; }

# ---- HOOKS.1: clean fixture reports all three hooks as installed ---------------------------
clean_repo="$tmp/clean"
build_repo "$clean_repo"
clean_rc=0
clean_out="$(cd "$clean_repo" && bash scripts/install-hooks.sh 2>&1)" || clean_rc=$?
if [ "$clean_rc" -eq 0 ] \
   && has "$clean_out" "installed" \
   && ! has "$clean_out" "WARNING" \
   && ! has "$clean_out" "REFUSED" \
   && ! has "$clean_out" "replaced" \
   && [ "$(hooks_path_of "$clean_repo")" = ".githooks" ]; then
  ok "HOOKS.1 clean fixture reports all three hooks as installed"
else
  bad "HOOKS.1 clean fixture (rc=$clean_rc hooksPath=$(hooks_path_of "$clean_repo"))"
  printf '%s\n' "$clean_out"
fi

# ---- HOOKS.2: a hook differing from the tracked blob is refused, not activated -------------
# The control is only real if the foreign hook does not run: commit and look for its marker.
drift_repo="$tmp/drift"
build_repo "$drift_repo"
plant_foreign "$drift_repo"
foreign_before="$(git -C "$drift_repo" hash-object "$drift_repo/.githooks/pre-commit")"
drift_rc=0
drift_out="$(cd "$drift_repo" && bash scripts/install-hooks.sh 2>&1)" || drift_rc=$?
foreign_after="$(git -C "$drift_repo" hash-object "$drift_repo/.githooks/pre-commit")"
commit_rc=0
commit_out="$(cd "$drift_repo" && echo hi >f.txt && git add f.txt && git commit -s -m "t" 2>&1)" || commit_rc=$?
if [ "$drift_rc" -ne 0 ] \
   && has "$drift_out" "REFUSED" \
   && has "$drift_out" ".githooks/pre-commit" \
   && ! has "$drift_out" "installed" \
   && [ "$(hooks_path_of "$drift_repo")" != ".githooks" ] \
   && [ "$foreign_before" = "$foreign_after" ] \
   && ! has "$commit_out" "FOREIGN HOOK RAN"; then
  ok "HOOKS.2 hook differing from the tracked blob is refused, not activated, and never runs"
else
  bad "HOOKS.2 substitution (rc=$drift_rc commit_rc=$commit_rc hooksPath=$(hooks_path_of "$drift_repo"))"
  printf '%s\n' "$drift_out"
  printf '%s\n' "$commit_out"
fi

# ---- HOOKS.3: a repository with no commits proceeds ----------------------------------------
# No HEAD means no reference to compare against. The installer must not invent drift; it sets
# core.hooksPath and reports installed, verifying nothing.
nohead_repo="$tmp/nohead"
build_repo "$nohead_repo" "no-commit"
nohead_rc=0
nohead_out="$(cd "$nohead_repo" && bash scripts/install-hooks.sh 2>&1)" || nohead_rc=$?
if [ "$nohead_rc" -eq 0 ] \
   && has "$nohead_out" "installed" \
   && ! has "$nohead_out" "WARNING" \
   && ! has "$nohead_out" "REFUSED" \
   && [ "$(hooks_path_of "$nohead_repo")" = ".githooks" ]; then
  ok "HOOKS.3 a repository with no commits proceeds; there is no reference to verify against"
else
  bad "HOOKS.3 no-HEAD repository (rc=$nohead_rc hooksPath=$(hooks_path_of "$nohead_repo"))"
  printf '%s\n' "$nohead_out"
fi

# ---- HOOKS.4: an uncommitted local edit is refused without a cause claim -------------------
# This is ordinary work in progress, not a replacement. The installer must not accuse it, must
# not activate it, must not touch it, and must offer a remedy that preserves it.
edit_repo="$tmp/local-edit"
build_repo "$edit_repo"
printf '\n# TODO: tighten the secret scan later\n' >>"$edit_repo/.githooks/pre-commit"
edit_before="$(git -C "$edit_repo" hash-object "$edit_repo/.githooks/pre-commit")"
edit_rc=0
edit_out="$(cd "$edit_repo" && bash scripts/install-hooks.sh 2>&1)" || edit_rc=$?
edit_after="$(git -C "$edit_repo" hash-object "$edit_repo/.githooks/pre-commit")"
if [ "$edit_rc" -ne 0 ] \
   && has "$edit_out" "REFUSED" \
   && [ "$edit_before" = "$edit_after" ] \
   && ! has "$edit_out" "external installer" \
   && ! has "$edit_out" "has been replaced" \
   && has "$edit_out" "git stash push" \
   && ! has "$edit_out" "git checkout HEAD --" \
   && [ "$(hooks_path_of "$edit_repo")" != ".githooks" ]; then
  ok "HOOKS.4 an uncommitted local edit is refused with no cause claim and the edit survives"
else
  bad "HOOKS.4 local edit (rc=$edit_rc survived=$([ "$edit_before" = "$edit_after" ] && echo yes || echo no) hooksPath=$(hooks_path_of "$edit_repo"))"
  printf '%s\n' "$edit_out"
fi

# ---- HOOKS.5: a hook not tracked at HEAD is refused ----------------------------------------
# Committing two of the three hooks and adding the third leaves it untracked while HEAD exists.
# Comparing only against HEAD would skip it silently and bless whatever content is on disk.
untracked_repo="$tmp/untracked-hook"
mkdir -p "$untracked_repo/.githooks" "$untracked_repo/scripts"
git -C "$untracked_repo" init -q
git -C "$untracked_repo" config user.email test@example.invalid
git -C "$untracked_repo" config user.name "test"
git -C "$untracked_repo" config commit.gpgsign false
cp "$REPO/.githooks/commit-msg" "$untracked_repo/.githooks/commit-msg"
cp "$REPO/.githooks/pre-commit" "$untracked_repo/.githooks/pre-commit"
cp "$REPO/scripts/install-hooks.sh" "$untracked_repo/scripts/install-hooks.sh"
chmod +x "$untracked_repo/.githooks/"* "$untracked_repo/scripts/install-hooks.sh"
git -C "$untracked_repo" add -A
git -C "$untracked_repo" commit -q -s -m "base: two of three hooks"
cp "$REPO/.githooks/pre-push" "$untracked_repo/.githooks/pre-push"
chmod +x "$untracked_repo/.githooks/pre-push"
untracked_rc=0
untracked_out="$(cd "$untracked_repo" && bash scripts/install-hooks.sh 2>&1)" || untracked_rc=$?
if [ "$untracked_rc" -ne 0 ] \
   && has "$untracked_out" "REFUSED" \
   && has "$untracked_out" ".githooks/pre-push" \
   && has "$untracked_out" "not tracked at HEAD" \
   && [ "$(hooks_path_of "$untracked_repo")" != ".githooks" ]; then
  ok "HOOKS.5 a hook not tracked at HEAD is refused (the bypass through an untracked file)"
else
  bad "HOOKS.5 untracked hook (rc=$untracked_rc hooksPath=$(hooks_path_of "$untracked_repo"))"
  printf '%s\n' "$untracked_out"
fi

# ---- HOOKS.6: a hook already in effect is refused and the state is stated ------------------
# A clone that installed earlier and then had a hook overwritten still has core.hooksPath set.
# Refusing to set it again changes nothing, so the installer must say the file is already live
# instead of implying the refusal resolved it.
live_repo="$tmp/already-live"
build_repo "$live_repo"
git -C "$live_repo" config --local core.hooksPath .githooks
plant_foreign "$live_repo"
live_before="$(git -C "$live_repo" hash-object "$live_repo/.githooks/pre-commit")"
live_rc=0
live_out="$(cd "$live_repo" && bash scripts/install-hooks.sh 2>&1)" || live_rc=$?
live_after="$(git -C "$live_repo" hash-object "$live_repo/.githooks/pre-commit")"
if [ "$live_rc" -ne 0 ] \
   && has "$live_out" "REFUSED" \
   && has "$live_out" "already in effect" \
   && [ "$live_before" = "$live_after" ] \
   && [ "$(hooks_path_of "$live_repo")" = ".githooks" ]; then
  ok "HOOKS.6 a hook already in effect through core.hooksPath is refused and says so"
else
  bad "HOOKS.6 already-live hook (rc=$live_rc hooksPath=$(hooks_path_of "$live_repo"))"
  printf '%s\n' "$live_out"
fi

# ---- HOOKS.7: a hook under a name this repository does not ship is refused -------------------
# Git runs ANY executable hook name under core.hooksPath, not only the three the repository ships:
# githooks(5) documents 28 (applypatch-msg, commit-msg, post-commit, pre-push, ...) and gains more
# between releases. Measured against git 2.56.1, an untracked executable .githooks/post-commit runs
# on the next commit. Verifying only the shipped names blesses it: install returns 0,
# core.hooksPath is set, and the marker below prints. This case fails without the directory
# enumeration - it is the regression test for that fix, not a description of shipped behaviour.
extra_repo="$tmp/extra-hook-name"
build_repo "$extra_repo"
cat >"$extra_repo/.githooks/post-commit" <<'SH'
#!/usr/bin/env bash
echo "UNTRACKED POST-COMMIT HOOK RAN"
exit 0
SH
chmod +x "$extra_repo/.githooks/post-commit"
extra_before="$(git -C "$extra_repo" hash-object "$extra_repo/.githooks/post-commit")"
extra_rc=0
extra_out="$(cd "$extra_repo" && bash scripts/install-hooks.sh 2>&1)" || extra_rc=$?
extra_after="$(git -C "$extra_repo" hash-object "$extra_repo/.githooks/post-commit")"
extra_commit_rc=0
extra_commit_out="$(cd "$extra_repo" && echo hi >f.txt && git add f.txt && git commit -s -m "t" 2>&1)" || extra_commit_rc=$?
if [ "$extra_rc" -ne 0 ] \
   && has "$extra_out" "REFUSED" \
   && has "$extra_out" ".githooks/post-commit" \
   && has "$extra_out" "not tracked at HEAD" \
   && ! has "$extra_out" "installed" \
   && [ "$(hooks_path_of "$extra_repo")" != ".githooks" ] \
   && [ "$extra_before" = "$extra_after" ] \
   && ! has "$extra_commit_out" "UNTRACKED POST-COMMIT HOOK RAN"; then
  ok "HOOKS.7 a hook under a name this repository does not ship is refused and never runs"
else
  bad "HOOKS.7 extra hook name (install rc=$extra_rc commit rc=$extra_commit_rc hooksPath=$(hooks_path_of "$extra_repo"))"
  printf '%s\n' "$extra_out"
  printf '%s\n' "$extra_commit_out"
fi

# ---- HOOKS.8: re-running after the installer linked its own libraries still succeeds ---------
# install-hooks.sh links shared hook libraries into .githooks/ itself and those links are untracked
# by design. Enumerating the directory has to skip them by name, or the second run would refuse the
# output of the first and the script would stop being idempotent. NOTE: this case guards the
# enumeration added above; it passes on the pre-fix script too, so it is not itself a defect proof.
libs_repo="$tmp/shared-libs"
build_repo "$libs_repo"
mkdir -p "$libs_repo/.git/hooks"
cat >"$libs_repo/.git/hooks/lib-secret-scan.sh" <<'SH'
#!/usr/bin/env bash
# shared library stub
SH
chmod +x "$libs_repo/.git/hooks/lib-secret-scan.sh"
libs_rc1=0
libs_out1="$(cd "$libs_repo" && bash scripts/install-hooks.sh 2>&1)" || libs_rc1=$?
libs_rc2=0
libs_out2="$(cd "$libs_repo" && bash scripts/install-hooks.sh 2>&1)" || libs_rc2=$?
if [ "$libs_rc1" -eq 0 ] \
   && [ "$libs_rc2" -eq 0 ] \
   && [ -L "$libs_repo/.githooks/lib-secret-scan.sh" ] \
   && [ "$(hooks_path_of "$libs_repo")" = ".githooks" ] \
   && ! has "$libs_out2" "REFUSED"; then
  ok "HOOKS.8 re-running after the installer linked its own shared libraries still succeeds"
else
  bad "HOOKS.8 shared libraries (run1 rc=$libs_rc1 run2 rc=$libs_rc2 hooksPath=$(hooks_path_of "$libs_repo"))"
  printf '%s\n' "$libs_out1"
  printf '%s\n' "$libs_out2"
fi

# ---- interp.1: the installer documents its own interpreter ---------------------------------
# `scripts/install-hooks.sh` is a bash script; running it under python3 is a SyntaxError. Its
# usage comment used to tell the reader to run it with `python3` — the last of thirteen such
# occurrences (conveyor#3318). No gate asserts the interpreter string: `scripts/check-skills.py`
# and `scripts/ci/tests/skills_contract.sh` require only the bare token `install-hooks.sh`, so
# the correction breaks nothing. This case keeps it corrected, and searches the whole tree so a
# doc that teaches the wrong interpreter is caught too — the wording above therefore never
# spells the invocation out.
installer="$REPO/scripts/install-hooks.sh"
interp_problems=""
if ! head -1 "$installer" | grep -q '^#!.*bash'; then
  interp_problems="$interp_problems the shebang is not bash;"
fi
if git grep -qE 'python3[[:space:]]+scripts/install-hooks\.sh' -- . ':(exclude)docs/design/data/issues.json' 2>/dev/null; then
  interp_problems="$interp_problems a python3 invocation of the bash installer remains;"
fi
if [ -z "$interp_problems" ]; then
  ok "interp.1 the installer documents its own interpreter"
else
  bad "interp.1 $interp_problems"
fi

if [ "$fail" -ne 0 ]; then
  echo "install_hooks fixture matrix FAILED"
  exit 1
fi
echo "install_hooks fixture matrix passed"