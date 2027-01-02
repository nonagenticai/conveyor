#!/usr/bin/env bash
# gate-affected.sh — the local mirror of a CI shard, scoped to the diff.
#
#   bash scripts/ci/gate-affected.sh
#   bash scripts/ci/gate-affected.sh --no-fetch
#   bash scripts/ci/gate-affected.sh --self-test
#
# It answers one question: would the PR's shard go red for a reason this diff caused?
# The checks are ordered cheapest-first and FAIL FAST: once a check fails, no later check runs
# (2026-12-20: a stale served-spec lock on #3149 was found at the end of a 4h15m run because
# check 1c recorded `failed=1` and the script went on to run check 2b's 3h45m test suite anyway).
#   1a. a branch behind its base (origin/main) passes when `git merge-tree --write-tree` proves
#       the merge is clean; a merge that conflicts is refused and names the conflicted paths (#3464);
#   3.  a migration version added on BOTH this branch and origin/main (a collision);
#   3b. a published migration file edited or deleted by this diff (#2070) — cheap git checks
#       before the design pack's core invariants;
#   1b. the design pack's core invariants from their one source, scripts/ci/design-pack.sh
#       --core (coverage schema, standards generation, action registry consistency; conveyor#4578);
#   5.  fmt, cargo metadata --locked, the migration-ledger check, the perf-budget ledger and the
#       gate-text test, git diff --check, check-docs, collect_units, the offline parity fixtures
#       (claims, registry invariants, migration ledger);
#   1d. the walk route/action population is grounded — offline census/grounding commands, only
#       when the diff touches that surface;
#   1.  the hosted clippy verdict: when the diff has a Rust surface, preflight.yml must have passed
#       for exactly this HEAD (scripts/ci/preflight_verdict.py). Missing, running, red, cancelled,
#       for another SHA or unreadable all refuse;
#   1c, 2, 2b. what this gate does NOT prove, by name: the served-spec lock, the tests that still
#       carry a changed constant's old value (#1079) and the affected packages' tests (#1678).
#       Each needs a compiled binary and preflight runs none of them. The PR's required `checks`
#       context is where they are proved, on the PR and again in the merge queue;
#   6.  the tests of CI's `checks-fast` and `policy` jobs that this diff can turn red, selected by
#       scripts/ci/affected_ci_tests.py (#4626). They need no compiler; a `cargo` that compiles is
#       refused while they run.
#
# NOTHING HERE COMPILES RUST (owner direction 2026-11-20): cargo is called for `fmt` and
# `metadata` only. scripts/ci/tests/gate_affected_scope.sh runs the gate end to end and
# fails on any other cargo or cargo-guard call.
# Exit 0 with a stamp = the PR may open. An empty diff, or a HEAD that is not checked out, exits 0
# and says NO STAMP. Tracked files that differ from HEAD refuse (check 0). Anything else names the
# check and the file.
# Known limit: a stamp covers the diff against the BASE this run was given, and does not record it.
#
# It does not replace the PR's CI: a pass here means the static checks and the hosted compile/lint
# verdict are green, not that the tests ran.
set -euo pipefail

START=$SECONDS
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"

BASE="${BASE:-origin/main}"
HEAD="${HEAD:-HEAD}"
FETCH=1
MODE=""
for arg in "$@"; do
  case "$arg" in
    --no-fetch) FETCH=0 ;;
    --self-test) MODE=self-test ;;
    --check-report-selftest) MODE=check-report-selftest ;;
    --walk-check) MODE=walk-check ;;
    --design-check) MODE=design-check ;;
    -h|--help) sed -n '2,20p' "$0"; exit 0 ;;
    *) echo "gate-affected: unknown argument: $arg" >&2; exit 2 ;;
  esac
done

# Checks that read this ran cargo tests themselves when it was 1; nothing under this gate compiles.
unset SHORTCUT_CARGO

# ── pure extractors (self-tested below; no git, no cargo) ─────────────────────────────────────

# Removed `const NAME ... = <value>` lines from a unified diff, one `NAME value` per number.
# Values below 10 are skipped: they match almost every test file and would select the world.
# An old number is emitted only when the added line for the same constant no longer carries it:
# appending to an array literal (RESERVED_GAPS `[6, 84, 87]` -> `[6, 84, 87, 234]`) did not
# change 84 or 87, and selected the full 33-package closure on 2026-12-20. A `const` defined
# inside a *test* file is a fixture, not a production constant tests elsewhere expect, and is
# ignored as a source (the path comes from the diff's `---`/`+++` header).
changed_consts() {
  awk '
    function const_name(line, s) {
      if (line !~ /const[[:space:]]+[A-Z][A-Z0-9_]*[^=]*=/) return ""
      s = line
      sub(/^.*const[[:space:]]+/, "", s)
      sub(/[^A-Z0-9_].*$/, "", s)
      return s
    }
    function const_value(line, v) {
      v = line
      sub(/^[^=]*=/, "", v)
      return v
    }
    function collect_values(value, name, table,    rest, num) {
      rest = value
      while (match(rest, /[0-9]+/)) {
        num = substr(rest, RSTART, RLENGTH)
        rest = substr(rest, RSTART + RLENGTH)
        if (length(num) >= 2) table[name SUBSEP num] = 1
      }
    }
    /^--- / {
      h = substr($0, 5); sub(/^a\//, "", h)
      if (h != "/dev/null") file = h
      next
    }
    /^\+\+\+ / {
      h = substr($0, 5); sub(/^b\//, "", h)
      if (h != "/dev/null") file = h
      next
    }
    /^@@/ { next }
    /^-/ {
      line = substr($0, 2)
      name = const_name(line)
      if (name == "") next
      if (file ~ /(^|\/)tests\// || file ~ /(^|\/)tests\.rs$/) next
      rest = const_value(line)
      trimmed = rest
      sub(/^[[:space:]]+/, "", trimmed)
      # A string constant (a SHA pin, a message) carries digits inside quotes; they are not
      # numeric constants and matching them selected unrelated tests (measured 2026-12-23:
      # SPEC_V2_SHA256 &str value digits matched keybind_gap_coding_toolkit.rs).
      if (trimmed ~ /^[bcr]?#*"/) next
      while (match(rest, /[0-9]+/)) {
        num = substr(rest, RSTART, RLENGTH)
        rest = substr(rest, RSTART + RLENGTH)
        if (length(num) < 2) continue
        key = name SUBSEP num
        if (!(key in old_seen)) {
          old_seen[key] = 1
          n++
          old_name[n] = name
          old_num[n] = num
        }
      }
      next
    }
    /^\+/ {
      line = substr($0, 2)
      name = const_name(line)
      if (name == "") next
      pv = const_value(line)
      pt = pv
      sub(/^[[:space:]]+/, "", pt)
      if (pt ~ /^[bcr]?#*"/) next
      collect_values(pv, name, new_seen)
      next
    }
    END {
      for (i = 1; i <= n; i++) {
        key = old_name[i] SUBSEP old_num[i]
        if (!(key in new_seen)) print old_name[i], old_num[i]
      }
    }
  '
}

# Test files that name a changed constant AND still carry its old value. Selecting on the bare
# value alone matched every file holding a common number: measured 2026-11-30 on #1056's diff,
# `MAX_CALLS`'s old `12` selected ~100 unrelated tests, none of which reference the constant.
select_const_tests() {
  local name="$1" value="$2"
  shift 2
  grep -rlnw --include='*.rs' -- "$name" "$@" 2>/dev/null | while IFS= read -r f; do
    case "$f" in
      */tests/*|*/tests.rs) ;;
      *) grep -q '#\[cfg(test)\]' "$f" || continue ;;
    esac
    grep -qw -- "$value" "$f" || continue
    printf '%s\n' "$f"
  done || true
}

# The served-spec surface (check 1c): the crates whose build emits served-spec.lock.json, the
# server binary and the lock itself. Test-only paths (anything under a tests/ directory, or a
# tests.rs module, matching changed_consts/select_const_tests) cannot change the emitted
# document, so they must not trigger a conveyor-server build + lock check (#3332).
spec_surface_of() {
  grep -E '^(crates/(actions|api)/|apps/server/|served-spec\.lock\.json$)' | \
    grep -Ev '(^|/)tests/|(^|/)tests\.rs$' || true
}

# The packages whose own tests this diff can red: `affected.sh`'s closure over the diff — the
# same set check 1 clippy-scopes. An empty diff (or a diff with no Rust package) prints nothing,
# and check 2b then runs no test target (#1678).
affected_test_packages() {
  bash scripts/ci/affected.sh --base "$1" --head "$2"
}

# Published migration files this diff changed or deleted, from `git diff --name-status` lines
# (`<status>\t<path>`, or `<status>\t<old>\t<new>` for a rename/copy). Only an addition (`A`) is
# allowed under `migrations/`: sqlx records every applied migration's checksum and refuses a
# changed one, so a build whose tree disagrees with the live ledger cannot start (#2070).
edited_migrations() {
  awk -F'\t' '
    $1 ~ /^[MDR]/ && $2 ~ /^migrations\/[0-9][0-9][0-9][0-9]_.*\.sql$/ { print $2 }
  ' | sort -u
}

# The blob a migration file carried in the commit that first published it, on `<ref>`'s history.
# #2070's one sanctioned repair — restoring a file to the bytes the ledger already holds — has
# this blob; a novel edit does not, and sqlx would refuse the image that carries it.
original_migration_blob() {
  local path="$1" ref="${2:-HEAD}" first
  first="$(git log --diff-filter=A --reverse --format=%H "$ref" -- "$path" 2>/dev/null | head -1)"
  [ -n "$first" ] && git rev-parse "$first:$path" 2>/dev/null
}

# The version numbers present in BOTH newline-separated lists.
migration_collisions() {
  comm -12 \
    <(printf '%s\n' "$1" | sed '/^$/d' | sort -u) \
    <(printf '%s\n' "$2" | sed '/^$/d' | sort -u)
}

# `crate symbol` from a compile log, when the error names a symbol that does not exist in this
# tree: the fingerprint of a stale rlib from another worktree.
stale_parts() {
  log="$(cat)"
  crate="$(printf '%s\n' "$log" | sed -nE 's/.*could not compile `([A-Za-z0-9_-]+)`.*/\1/p' | head -1 || true)"
  sym="$(printf '%s\n' "$log" | grep -E 'error\[E(0063|0412|0425|0432|0433)\]' | head -1 \
    | grep -oE '`[A-Za-z_][A-Za-z0-9_]*`' | head -1 | tr -d '`' || true)"
  printf '%s %s\n' "$crate" "$sym"
}

# The crate named by a missing/foreign-artifact error — a corrupted or cross-worktree artifact,
# not a source defect. `clean -p <crate>` then one retry is the documented recovery.
artifact_parts() {
  sed -nE 's/.*extern location for ([A-Za-z0-9_-]+) does not exist.*/\1/p' | head -1 || true
}

# A Rust crate identifier in a compiler diagnostic (`conveyor_workflow`) names a Cargo package
# with hyphens (`conveyor-workflow`); the shared target and `cargo clean -p` use the package name.
package_for_crate() {
  printf '%s\n' "$1" | tr '_' '-'
}

# The crate identifier that defines the type named by a stale-artifact diagnostic, read from a
# compile log: E0063 (`in initializer of \`<crate>::...\``), E0609 (`no field ... on type ...`),
# and E0308/E0599 where a backticked type path names a crate. Prints one identifier, or nothing.
defining_crate() {
  python3 -c 'import re, sys
log = sys.stdin.read()
lines = log.splitlines()
error_re = re.compile(r"^error\[E(0063|0609|0308|0599)\]")
next_re = re.compile(r"^(?:error(?:\[|:)|warning(?:\[|:)|For more information)")
span_re = re.compile(r"`([^`]*)`")
# A crate path starts a segment; exclude module segments after `::` (e.g. option in std::option).
path_re = re.compile(r"(?<![A-Za-z0-9_:])([a-z][a-z0-9_]*)::")
skip = {"std", "core", "alloc", "proc_macro", "crate", "self", "super"}

def crate_of(text):
    for span in span_re.findall(text):
        m = path_re.search(span)
        if m and m.group(1) not in skip:
            return m.group(1)
    return ""

blocks = []
i = 0
while i < len(lines):
    m = error_re.match(lines[i])
    if not m:
        i += 1
        continue
    j = i + 1
    while j < len(lines) and not next_re.match(lines[j]):
        j += 1
    blocks.append((m.group(1), "\n".join(lines[i:j])))
    i = j

for code, block in blocks:
    crate = ""
    if code == "0063":
        m = re.search(r"in initializer of `([^`]*)`", block)
        if m:
            pm = path_re.search(m.group(1))
            if pm and pm.group(1) not in skip:
                crate = pm.group(1)
    elif code == "0609":
        m = re.search(r"on type `([^`]*)`", block)
        if m:
            pm = path_re.search(m.group(1))
            if pm and pm.group(1) not in skip:
                crate = pm.group(1)
    else:
        crate = crate_of(block)
    if crate:
        print(crate)
        break
' 2>/dev/null || true
}

# The defining package named by a compile log (crate identifier mapped to its Cargo package name).
defining_package() {
  c="$(defining_crate)"
  if [ -n "$c" ]; then package_for_crate "$c"; fi
}

# The packages a stale-artifact retry invalidates: the failing package, then the defining
# package the diagnostic names, deduplicated. Reads the compile log on stdin.
stale_retry_packages() {
  crate="$1"
  printf '%s\n' "$crate"
  dc="$(defining_package)"
  if [ -n "$dc" ] && [ "$dc" != "$crate" ]; then
    printf '%s\n' "$dc"
  fi
}

# Touch the Cargo-visible roots of a package directory, so the shared target cannot serve an
# artifact built from ANOTHER worktree's source: every source root and the manifest become newer
# than any artifact that predates this call, and cargo rebuilds from this tree (#1033).
touch_roots() {
  dir="$1"
  n=0
  for f in "$dir/Cargo.toml" "$dir/src/lib.rs" "$dir/src/main.rs"; do
    if [ -f "$f" ]; then touch "$f"; n=$((n + 1)); fi
  done
  printf '%s\n' "$n"
}

# Touch each named package's roots (via cargo metadata) so the shared target cannot serve an
# artifact built from another worktree. Prints the number of files touched (#1033).
invalidate_packages() {
  [ "$#" -gt 0 ] || { echo 0; return 0; }
  meta="$(cargo metadata --format-version 1 --no-deps --locked 2>/dev/null || true)"
  [ -n "$meta" ] || { echo 0; return 0; }
  n=0
  for p in "$@"; do
    dir="$(printf '%s' "$meta" | python3 -c 'import sys,json,os
d=json.load(sys.stdin)
name=sys.argv[1]
for pkg in d.get("packages",[]):
    if pkg.get("name")==name:
        print(os.path.dirname(pkg.get("manifest_path","")))
        break
' "$p" 2>/dev/null || true)"
    [ -n "$dir" ] || continue
    t="$(touch_roots "$dir")"
    n=$((n + t))
  done
  echo "$n"
  return 0
}

# Invalidate packages before a stale-artifact retry. Prefer the #1033 mtime touch (no build slot
# held; its dependents rebuild once a dependency's source root moves) and fall back to
# `cargo clean -p` only for a package the workspace metadata cannot resolve.
invalidate_stale_packages() {
  for p in "$@"; do
    [ -n "$p" ] || continue
    n="$(invalidate_packages "$p" 2>/dev/null || echo 0)"
    if [ "${n:-0}" -gt 0 ] 2>/dev/null; then
      echo "STALE-ARTIFACT: invalidated $p roots ($n file(s))"
    else
      echo "STALE-ARTIFACT: $p did not resolve; cleaning -p $p"
      if [ "${CARGO_RUN[*]+x}" = x ] && [ -n "${CARGO_RUN[*]:-}" ]; then
        "${CARGO_RUN[@]}" clean -p "$p" >/dev/null 2>&1 || true
      fi
    fi
  done
  return 0
}

# 0 when $2 is an ancestor of $3 — i.e. the base is contained, the branch is current. The repo is
# an argument so the self-test can prove both directions in a throwaway repository (#1086).
# CI checks the MERGE REF (branch + origin/main), not the branch tree: a committed generated index
# regenerated on a stale branch is green here and red on the pull request (measured 2026-11-30 on
# #1056 and #1058). A behind-base branch is therefore judged by its merge with the base tip
# (#3464): clean merges pass, conflicts are refused before any compile.
is_behind() {
  git -C "$1" merge-base --is-ancestor "$2" "$3" 2>/dev/null && echo no || echo yes
}

# ── failing-check reporting ──────────────────────────────────────────────────────────────────
# Every check runs through run_check so a red gate NAMES itself. The gate used to discard a
# command's output and set `failed=1`, so a refused run (48587050396, 49108928993) ended with a
# bare `check 5: ...` line and no way to know which check failed or why. Output is captured under
# the checkout's .gate-tmp (a runner's /tmp is trusted for neither exec nor a sticky bit), the
# last 20 lines are printed on failure, the full log is kept for inspection, and the name is
# recorded for the one-line refusal. A failure is recorded, never propagated: `set -e` must reach
# the refusal line.
# One capture directory PER GATE PROCESS under the checkout's .gate-tmp: a nested invocation (a
# Rust test inside check 2b runs `gate-affected.sh --self-test`) must never share or delete the
# enclosing gate's capture files. #3332/#3461: the nested EXIT trap removed the caller's
# .gate-tmp, the outer failure tail then ran on a missing file, and `set -e` exited rc=1 with
# no named check.
CHECK_TMP="$PWD/.gate-tmp/gate-$$"
cleanup_gate_affected() {
  [ -n "${CHECK_TMP:-}" ] && rm -rf "$CHECK_TMP" 2>/dev/null || true
  rmdir "$PWD/.gate-tmp" 2>/dev/null || true
}
trap cleanup_gate_affected EXIT
CHECK_N=0
CHECK_RC=0
FAILED_CHECKS=""
failed=0
record_failure() {
  case ",$FAILED_CHECKS," in
    *",$1,"*) ;;
    *) FAILED_CHECKS="${FAILED_CHECKS:+$FAILED_CHECKS, }$1" ;;
  esac
}
# Emit the failure header and the captured tail for a named check. A missing or unreadable
# capture is itself reported by name and can never abort the gate under `set -e` before the
# refusal line — a deleted log used to make `tail` fail inside the failure reporter and exit
# rc=1 with no named check (#3332/#3461).
report_failed_check() {
  local name="$1" log="$2" rc_code="${3:-1}"
  echo "FAILED check: $name — last 20 lines of its output:"
  if [ -f "$log" ]; then
    tail -20 "$log" 2>/dev/null || true
  else
    echo "  (capture log $log is missing; the check exited $rc_code)"
  fi
  failed=1
  record_failure "$name"
}
# $1 = 1 re-emits a passing command's output (the checks that printed before); 0 swallows it
# (the three that deliberately redirected to /dev/null). A failure always names the check and
# prints the last 20 lines, and the capture is removed on exit so it never enters a diff.
_run_check() {
  local show="$1" name="$2"; shift 2
  CHECK_N=$((CHECK_N + 1))
  # NOT `log`: run_guarded and run_package_tests assign a global `log`, and bash's dynamic
  # scoping would bind it to this local, deleting the capture before it is re-emitted.
  local _check_log="$CHECK_TMP/check-${CHECK_N}.log"
  mkdir -p "$CHECK_TMP" 2>/dev/null || true
  # Run in a subshell so run_guarded's `exit 75` (the build queue is busy) returns here instead
  # of terminating the whole gate with the GATE BUSY text trapped in the removed capture. The
  # busy line and guard message are re-emitted and 75 is propagated, never recorded as a failure.
  local rc=0
  ( "$@" ) >"$_check_log" 2>&1 || rc=$?
  if [ "$rc" -eq 75 ]; then
    if [ -f "$_check_log" ]; then cat "$_check_log" 2>/dev/null || true; else
      echo "gate-affected: check '$name' exited 75 (GATE BUSY) and its capture was missing" >&2
    fi
    rm -f "$_check_log" 2>/dev/null || true
    exit 75
  fi
  if [ "$rc" -eq 0 ]; then
    CHECK_RC=0
    if [ "$show" -eq 1 ] && [ -f "$_check_log" ]; then cat "$_check_log" 2>/dev/null || true; fi
    rm -f "$_check_log" 2>/dev/null || true
    return 0
  fi
  CHECK_RC=1
  CHECK_EXIT="$rc"
  report_failed_check "$name" "$_check_log" "$rc"
  return 0
}
run_check() { _run_check 1 "$@"; }
run_check_quiet() { _run_check 0 "$@"; }
# Run a named check in the main shell, capturing its output under CHECK_TMP: a pass replays the
# output, a failure prints the last 20 lines and records the name. Serial check-5 commands use
# this so no check can set `failed=1` without naming itself (#2501/#3332).
run_named() {
  local name="$1"; shift
  CHECK_N=$((CHECK_N + 1))
  local _named_log="$CHECK_TMP/check-${CHECK_N}.log"
  mkdir -p "$CHECK_TMP" 2>/dev/null || true
  local rc=0
  "$@" >"$_named_log" 2>&1 || rc=$?
  if [ "$rc" -eq 0 ]; then
    cat "$_named_log" 2>/dev/null || true
    rm -f "$_named_log" 2>/dev/null || true
    return 0
  fi
  report_failed_check "$name" "$_named_log" "$rc"
  rm -f "$_named_log" 2>/dev/null || true
  return 0
}
# #3332: run independent check-5 subcommands with bounded parallelism (GATE_CHECK5_JOBS, default
# 4). Each command's output is captured to its own file and replayed in list order after the
# batch drains, so the log stays deterministic and every command still runs when one fails.
# A failure is named and recorded like run_check's; a missing status file is a named failure,
# never a silent pass or abort. Commands are self-contained (no shared checkout/TMPDIR writes).
run_check5_parallel() {
  local -a specs=("$@")
  local n=${#specs[@]} i=0 active=0 jobs="${GATE_CHECK5_JOBS:-4}"
  case "$jobs" in ''|*[!0-9]*) jobs=4 ;; esac
  [ "$jobs" -ge 1 ] 2>/dev/null || jobs=4
  local tmpd
  if ! tmpd="$(mktemp -d "${TMPDIR:-/tmp}/gate-check5.XXXXXX")"; then
    report_failed_check "check 5: parallel batch" "$CHECK_TMP/check5-batch.log" 1
    return 0
  fi
  local -a pids=()
  local spec name cmd rc c_rc
  while [ "$i" -lt "$n" ]; do
    spec="${specs[$i]}"
    name="${spec%%|*}"
    cmd="${spec#*|}"
    (
      c_rc=0
      bash -c "$cmd" >"$tmpd/out.$i" 2>&1 || c_rc=$?
      printf '%s\n' "$c_rc" > "$tmpd/rc.$i"
    ) &
    pids+=("$!")
    active=$((active + 1))
    if [ "$active" -ge "$jobs" ]; then
      wait "${pids[@]}" 2>/dev/null || true
      pids=()
      active=0
    fi
    i=$((i + 1))
  done
  if [ "$active" -gt 0 ]; then
    wait "${pids[@]}" 2>/dev/null || true
  fi
  i=0
  while [ "$i" -lt "$n" ]; do
    spec="${specs[$i]}"
    name="${spec%%|*}"
    echo "check 5: $name"
    rc="$(cat "$tmpd/rc.$i" 2>/dev/null || echo 1)"
    case "$rc" in ''|*[!0-9]*) rc=1 ;; esac
    if [ "$rc" -eq 0 ]; then
      if [ -f "$tmpd/out.$i" ]; then cat "$tmpd/out.$i" 2>/dev/null || true; fi
    else
      report_failed_check "check 5: $name" "$tmpd/out.$i" "$rc"
    fi
    i=$((i + 1))
  done
  rm -rf "$tmpd" 2>/dev/null || true
  return 0
}
refusal_line() {
  printf 'gate-affected: REFUSED — failing: %s\n' "${FAILED_CHECKS:-unknown}"
}
# The final decision, one source for the main flow and the self-test: 1 when any check was
# recorded, 0 when the run is green.
final_decision() {
  if [ "$failed" -ne 0 ]; then
    echo "gate-affected: REFUSED after $((SECONDS - START))s — one or more checks above failed"
    refusal_line
    return 1
  fi
  return 0
}
# Fail fast: once a check fails, no later check runs. One line on purpose — scripts/ci/tests/
# ci_wiring.sh requires the static guard's `exit 1` to be the only standalone exit before the
# clippy phase (its mutation test removes that line and the gap must be detected).
refuse_now() { if ! final_decision; then exit 1; fi; }

if [ "$MODE" = "self-test" ]; then
  # Self-test runs from inside a gate's own check (keybind_gap_content_estate / check 2b runs it)
  # and must never share the caller's $PWD/.gate-tmp: the EXIT trap removes CHECK_TMP, which
  # deleted the enclosing gate's check log mid-run (#3332/#3461). Use a private temp dir.
  CHECK_TMP="$(mktemp -d "${TMPDIR:-/tmp}/gate-affected-selftest.XXXXXX")"
  pass=0; failed=0
  check() { if [ "$2" = "$3" ]; then pass=$((pass+1)); else failed=$((failed+1)); echo "FAIL [$1] want='$3' got='$2'"; fi; }
  got="$(printf '%s\n' \
    '-pub const MIGRATION_LEDGER_VERSION: usize = 112;' \
    '-pub const TICKET_CAP_SECONDS: u64 = Duration::from_secs(300);' \
    '-const TINY: u8 = 3;' \
    '+pub const MIGRATION_LEDGER_VERSION: usize = 113;' | changed_consts)"
  check "const extractor" "$got" "$(printf 'MIGRATION_LEDGER_VERSION 112\nTICKET_CAP_SECONDS 300')"
  # 2026-12-20: an array literal that gains an element keeps its old numbers; they did not
  # change, so no test expectation is stale. A number actually removed is still emitted.
  array_grow="$(printf '%s\n' \
    '--- a/crates/store/tests/s07_schema.rs' \
    '+++ b/crates/store/tests/s07_schema.rs' \
    '-const RESERVED_GAPS: [i64; 3] = [6, 84, 87];' \
    '+const RESERVED_GAPS: [i64; 4] = [6, 84, 87, 234];' | changed_consts)"
  check "array literal growth keeps old numbers" "$array_grow" ""
  str_const="$(printf '%s\n' \
    '--- a/crates/x/src/a.rs' \
    '+++ b/crates/x/src/a.rs' \
    '-pub const SPEC_SHA: &str = "bd4c9b54acbff8f54dcffaf66dc777c4572789";' \
    '+pub const SPEC_SHA: &str = "b9a72f197eceb9b40c0fd3a63732ff15ecec929";' | changed_consts)"
  check "string constant digits are not numeric constants" "$str_const" ""
  array_remove="$(printf '%s\n' \
    '--- a/crates/store/src/lib.rs' \
    '+++ b/crates/store/src/lib.rs' \
    '-const RESERVED_GAPS: [i64; 3] = [6, 84, 87];' \
    '+const RESERVED_GAPS: [i64; 2] = [6, 84];' | changed_consts)"
  check "removed array number is still extracted" "$array_remove" "RESERVED_GAPS 87"
  # A const defined inside a test file is a test fixture, not a production constant.
  test_file_const="$(printf '%s\n' \
    '--- a/crates/store/tests/s07_schema.rs' \
    '+++ b/crates/store/tests/s07_schema.rs' \
    '-const FIXTURE_CAP: usize = 12;' \
    '+const FIXTURE_CAP: usize = 24;' | changed_consts)"
  check "const defined in a test file is not a changed production constant" "$test_file_const" ""
  # #3332: test-only files under a served-spec crate are not part of the served-spec surface.
  spec_got="$(printf '%s\n' \
    'crates/actions/tests/a.rs' \
    'crates/api/tests/b.rs' \
    'crates/api/src/tests/helpers.rs' \
    'crates/api/tests.rs' \
    'crates/api/src/lib.rs' \
    'crates/actions/src/lib.rs' \
    'apps/server/tests/x.rs' \
    'apps/server/src/main.rs' \
    'served-spec.lock.json' | spec_surface_of | tr '\n' ' ')"
  check "spec surface excludes test-only paths" "$spec_got" \
    "crates/api/src/lib.rs crates/actions/src/lib.rs apps/server/src/main.rs served-spec.lock.json "
  # #1079: the old value alone is not evidence. A common number selects nothing unless the test
  # also names the constant; a test naming it with the new value is not a stale expectation.
  sel="$(mktemp -d "${TMPDIR:-/tmp}/gate-affected-consts.XXXXXX")"
  mkdir -p "$sel/crates/x/tests" "$sel/crates/x/src"
  printf 'pub fn f() { let n = 12; }\n' > "$sel/crates/x/tests/bare.rs"
  printf 'assert_eq!(MAX_CALLS, 12);\n' > "$sel/crates/x/tests/named.rs"
  printf 'assert_eq!(MAX_CALLS, 24);\n' > "$sel/crates/x/tests/new.rs"
  printf 'const MAX_CALLS: usize = 12;\npub fn g() {}\n' > "$sel/crates/x/src/prod.rs"
  printf '#[cfg(test)]\nmod t { const MAX_CALLS: usize = 12; }\n' > "$sel/crates/x/src/unit.rs"
  sel_got="$(select_const_tests MAX_CALLS 12 "$sel" | sed "s#^$sel/##" | sort | tr '\n' ' ')"
  check "constant selection names the constant, not the bare value" "$sel_got" "crates/x/src/unit.rs crates/x/tests/named.rs "
  rm -rf "$sel"
  check "migration collision" "$(migration_collisions '0113' '0113')" "0113"
  check "migration no collision" "$(migration_collisions '0114' '0113')" ""
  # #2070: an applied migration's file is never edited or deleted; a new file is the only change.
  check "an edited migration is refused" \
    "$(printf 'M\tmigrations/0157_tenant_service_endpoint.sql\n' | edited_migrations)" \
    "migrations/0157_tenant_service_endpoint.sql"
  check "a deleted migration is refused" \
    "$(printf 'D\tmigrations/0157_tenant_service_endpoint.sql\n' | edited_migrations)" \
    "migrations/0157_tenant_service_endpoint.sql"
  check "a migration renamed away is refused" \
    "$(printf 'R100\tmigrations/0157_tenant_service_endpoint.sql\tmigrations/old/0157.sql\n' | edited_migrations)" \
    "migrations/0157_tenant_service_endpoint.sql"
  check "an added migration passes" \
    "$(printf 'A\tmigrations/0163_tenant_service_endpoint_http_carry.sql\n' | edited_migrations)" ""
  check "a copy that leaves the original intact passes" \
    "$(printf 'C100\tmigrations/0157_tenant_service_endpoint.sql\tmigrations/0163_copy.sql\n' | edited_migrations)" ""
  check "a non-migration edit is not a migration edit" \
    "$(printf 'M\tcrates/store/src/migrate.rs\n' | edited_migrations)" ""
  # #2070: the blob lookup the refusal rests on — an untouched migration resolves to its HEAD
  # blob, so only a real edit or a restore can differ from it. Exercised in its own throwaway
  # repository: the caller's tree may be a fixture with no migrations at all (gate_affected_scope).
  blobdir="$(mktemp -d "${TMPDIR:-/tmp}/gate-affected-blob.XXXXXX")"
  ( cd "$blobdir" && git init -q . && mkdir -p migrations \
    && printf 'CREATE TABLE a(x int);\n' > migrations/0157_a.sql \
    && git add -A && git -c user.name=gate -c user.email=gate@example.invalid commit -qm one ) >/dev/null 2>&1
  check "an untouched migration resolves to its first-published blob" \
    "$( cd "$blobdir" && [ "$(git rev-parse HEAD:migrations/0157_a.sql)" = \
         "$(original_migration_blob migrations/0157_a.sql HEAD)" ] && echo same || echo differs )" \
    "same"
  rm -rf "$blobdir"
  # #1678: a diff with no Rust package selects no test target.
  check "no affected package runs no package test" "$(affected_test_packages HEAD HEAD)" ""
  check "stale parts" \
    "$(printf 'error[E0063]: missing field `threshold_text` in initializer of `X`\nerror: could not compile `conveyor-server` (test "events")\n' | stale_parts)" \
    "conveyor-server threshold_text"
  check "artifact extractor" \
    "$(printf 'error: extern location for scopeguard does not exist: /t/debug/build/scopeguard/x/out/libscopeguard-x.rmeta\n' | artifact_parts)" \
    "scopeguard"
  # A stale rlib lives in the DEFINING crate's package, not only the crate that failed to compile:
  # E0063's `in initializer of \`<crate>::<type>\`` names the defining crate, mapped from the Rust
  # identifier to its Cargo package name. E0609, E0308 and E0599 name it too when the diagnostic
  # carries a backticked crate path.
  check "crate identifier maps to package" "$(package_for_crate conveyor_workflow)" "conveyor-workflow"
  check "E0063 defining crate is extracted and mapped" \
    "$(printf 'error[E0063]: missing field `broker_schemas` in initializer of `conveyor_workflow::AgentConfig`\nerror: could not compile `conveyor-actions` (lib)\n' | defining_package)" \
    "conveyor-workflow"
  check "E0609 defining crate is extracted and mapped" \
    "$(printf 'error[E0609]: no field `broker_schemas` on type `conveyor_workflow::AgentConfig`\n' | defining_package)" \
    "conveyor-workflow"
  check "E0308 defining crate is extracted and mapped" \
    "$(printf 'error[E0308]: mismatched types\n  --> crates/actions/src/x.rs:1:1\n   |\n   | expected `conveyor_workflow::AgentConfig`, found `conveyor_actions::Other`\n' | defining_package)" \
    "conveyor-workflow"
  check "E0599 defining crate is extracted and mapped" \
    "$(printf 'error[E0599]: no method named `foo` found for struct `conveyor_workflow::AgentConfig` in the current scope\n' | defining_package)" \
    "conveyor-workflow"
  check "E0063 with no crate path has no defining package" \
    "$(printf 'error[E0063]: missing field `threshold_text` in initializer of `X`\n' | defining_package)" ""
  check "stale retry targets failing and defining packages" \
    "$(printf 'error[E0063]: missing field `broker_schemas` in initializer of `conveyor_workflow::AgentConfig`\nerror: could not compile `conveyor-actions` (lib)\n' | stale_retry_packages conveyor-actions | tr '\n' ' ')" \
    "conveyor-actions conveyor-workflow "
  # The retry invalidates BOTH packages through the #1033 root touch (no clean -p slot wait), and
  # falls back to clean -p only for a package workspace metadata cannot resolve.
  stsb="$(mktemp -d "${TMPDIR:-/tmp}/gate-affected-stale.XXXXXX")"
  mkdir -p "$stsb/bin" "$stsb/crates/conveyor-actions/src" "$stsb/crates/conveyor-workflow/src"
  for p in conveyor-actions conveyor-workflow; do
    printf '[package]\nname = "%s"\n' "$p" > "$stsb/crates/$p/Cargo.toml"
    printf 'pub fn f() {}\n' > "$stsb/crates/$p/src/lib.rs"
    printf 'stale-rlib' > "$stsb/crates/$p/fake-artifact"
    touch -t 202601010000 "$stsb/crates/$p/Cargo.toml" "$stsb/crates/$p/src/lib.rs"
    touch -t 202601020000 "$stsb/crates/$p/fake-artifact"
  done
  printf '%s\n' '{"packages":[{"name":"conveyor-actions","manifest_path":"'"$stsb"'/crates/conveyor-actions/Cargo.toml"},{"name":"conveyor-workflow","manifest_path":"'"$stsb"'/crates/conveyor-workflow/Cargo.toml"}]}' > "$stsb/metadata.json"
  printf '#!/usr/bin/env bash\nif [ "${1:-}" = metadata ]; then cat "%s/metadata.json"; fi\n' "$stsb" > "$stsb/bin/cargo"
  printf '#!/usr/bin/env bash\nprintf "%%s\\n" "$*" >> "%s/clean.log"\n' "$stsb" > "$stsb/bin/clean-stub"
  chmod +x "$stsb/bin/cargo" "$stsb/bin/clean-stub"
  ( export PATH="$stsb/bin:$PATH"
    CARGO_RUN=("$stsb/bin/clean-stub")
    invalidate_stale_packages conveyor-actions conveyor-workflow ) >"$stsb/invalidate.log" 2>&1
  both=yes
  for p in conveyor-actions conveyor-workflow; do
    if [ "$stsb/crates/$p/fake-artifact" -nt "$stsb/crates/$p/src/lib.rs" ]; then both=no; fi
  done
  cleaned=no
  [ -s "$stsb/clean.log" ] && cleaned=yes
  check "retry invalidates failing and defining packages by touch, no clean" "$both/$cleaned" "yes/no"
  # Fallback: metadata resolves only conveyor-actions; the unresolved defining package is cleaned.
  printf '%s\n' '{"packages":[{"name":"conveyor-actions","manifest_path":"'"$stsb"'/crates/conveyor-actions/Cargo.toml"}]}' > "$stsb/metadata.json"
  rm -f "$stsb/clean.log"
  ( export PATH="$stsb/bin:$PATH"
    CARGO_RUN=("$stsb/bin/clean-stub")
    invalidate_stale_packages conveyor-actions conveyor-workflow ) >"$stsb/invalidate-fallback.log" 2>&1
  fallback=no
  if [ -f "$stsb/clean.log" ] && grep -qx 'clean -p conveyor-workflow' "$stsb/clean.log"; then
    fallback=yes
  fi
  check "retry falls back to clean -p for an unresolved package" "$fallback" "yes"
  rm -rf "$stsb"
  # #1033: after invalidation, a source root is NEWER than an artifact that predates it, so cargo
  # rebuilds from this tree instead of reusing another worktree's build. The probe is the refusal
  # condition: `artifact -nt source` must be false.
  tmpd="$(mktemp -d "${TMPDIR:-/tmp}/gate-affected-touch.XXXXXX")"
  mkdir -p "$tmpd/src"
  printf 'pub fn f() {}\n' > "$tmpd/src/lib.rs"
  printf 'stale-rlib' > "$tmpd/fake-artifact"
  touch -t 202601010000 "$tmpd/src/lib.rs"        # the source was written earlier…
  touch -t 202601020000 "$tmpd/fake-artifact"     # …the foreign build is NEWER than it
  before=0; [ "$tmpd/fake-artifact" -nt "$tmpd/src/lib.rs" ] && before=1
  check "stale artifact is newer before invalidation" "$before" "1"
  touched="$(touch_roots "$tmpd")"
  check "touch_roots touches manifest-or-sources" "$([ "$touched" -ge 1 ] && echo yes)" "yes"
  after=0; [ "$tmpd/fake-artifact" -nt "$tmpd/src/lib.rs" ] && after=1
  check "stale artifact is not newer after invalidation" "$after" "0"
  rm -rf "$tmpd"
  # The real mapping: a package name resolves through cargo metadata to its directory and its
  # roots are touched (mtime only — no content change).
  pkg_touched="$(invalidate_packages conveyor-actions 2>/dev/null || echo 0)"
  if [ "${pkg_touched:-0}" -ge 1 ] 2>/dev/null; then pkg_ok=yes; else pkg_ok=no; fi
  check "invalidate_packages resolves a workspace package to its roots" "$pkg_ok" "yes"
  # #1086: the base predicate, both directions, in a throwaway repository (shallow checkouts on
  # CI have no HEAD~1, so the fixture must not depend on this checkout's history).
  tmpg="$(mktemp -d "${TMPDIR:-/tmp}/gate-affected-base.XXXXXX")"
  git -C "$tmpg" init -q
  git -C "$tmpg" -c user.email=t@example.invalid -c user.name=t commit -q --allow-empty -m one
  git -C "$tmpg" -c user.email=t@example.invalid -c user.name=t commit -q --allow-empty -m two
  old="$(git -C "$tmpg" rev-parse HEAD~1)"
  new="$(git -C "$tmpg" rev-parse HEAD)"
  check "stale base: an ancestor base is current" "$(is_behind "$tmpg" "$old" "$new")" "no"
  check "stale base: a newer base is behind" "$(is_behind "$tmpg" "$new" "$old")" "yes"
  check "stale base: head is current with itself" "$(is_behind "$tmpg" "$new" "$new")" "no"
  rm -rf "$tmpg"
  echo "gate-affected self-test: passed=$pass failed=$failed"
  [ "$failed" -eq 0 ]
  exit $?
fi

# The `--check-report-selftest` seam proves the reporting machinery without git, cargo or the
# network: a failing check is named with its tail and recorded, a passing check leaves the run
# green, and the refusal line carries the name. scripts/ci/tests/gate_failure_names.sh drives it.
if [ "$MODE" = "check-report-selftest" ]; then
  _crt="$(mktemp -d "${TMPDIR:-/tmp}/gate-check-report.XXXXXX")"
  CHECK_TMP="$_crt/logs"; mkdir -p "$CHECK_TMP"
  CHECK_N=0; FAILED_CHECKS=""; failed=0
  named=1; green=1
  run_check "fixture passes" true >"$_crt/pass.out" 2>&1
  if [ "$failed" -ne 0 ] || [ -n "$FAILED_CHECKS" ]; then green=0; fi
  run_check "fixture fails" bash -c 'echo deliberate-failure-marker; exit 7' >"$_crt/fail.out" 2>&1
  if [ "$failed" -ne 1 ] || [ "$FAILED_CHECKS" != "fixture fails" ]; then named=0; fi
  grep -q 'FAILED check: fixture fails' "$_crt/fail.out" || named=0
  grep -q 'deliberate-failure-marker' "$_crt/fail.out" || named=0
  # #3332/#3461: a check whose capture disappears mid-run must still be named and recorded —
  # never a silent rc=1 abort from the failure reporter under `set -e`.
  failed=0; FAILED_CHECKS=""
  run_check "fixture deletes its capture" \
    bash -c 'rm -rf "$1"; echo lost-marker; exit 9' _ "$CHECK_TMP" >"$_crt/missing.out" 2>&1
  if [ "$failed" -ne 1 ] || [ "$FAILED_CHECKS" != "fixture deletes its capture" ]; then named=0; fi
  grep -q 'FAILED check: fixture deletes its capture' "$_crt/missing.out" || named=0
  grep -q 'capture log .* is missing; the check exited 9' "$_crt/missing.out" || named=0
  # A failing check-5 parallel spec is named and recorded like any other check.
  failed=0; FAILED_CHECKS=""
  run_check5_parallel "fixture5 passes|true" \
    "fixture5 fails|bash -c 'echo five-marker; exit 3'" >"$_crt/parallel.out" 2>&1
  if [ "$failed" -ne 1 ] || [ "$FAILED_CHECKS" != "check 5: fixture5 fails" ]; then named=0; fi
  grep -q 'FAILED check: check 5: fixture5 fails' "$_crt/parallel.out" || named=0
  grep -q 'five-marker' "$_crt/parallel.out" || named=0
  failed=1; FAILED_CHECKS="fixture fails"  # fixture-state
  refusal_line >"$_crt/refusal.out"
  grep -q 'gate-affected: REFUSED — failing: fixture fails' "$_crt/refusal.out" || named=0
  dec=0
  ( final_decision ) >"$_crt/decision-fail.out" 2>&1 || dec=$?
  [ "$dec" -eq 1 ] || named=0
  grep -q 'gate-affected: REFUSED — failing: fixture fails' "$_crt/decision-fail.out" || named=0
  failed=0; FAILED_CHECKS=""
  dec=0
  ( final_decision ) >/dev/null 2>&1 || dec=$?
  [ "$dec" -eq 0 ] || green=0
  cat "$_crt/fail.out"
  cat "$_crt/missing.out"
  cat "$_crt/parallel.out"
  cat "$_crt/refusal.out"
  echo "gate-affected check-report self-test: named-failure=$named passing-green=$green"
  rm -rf "$_crt"
  if [ "$named" -eq 1 ] && [ "$green" -eq 1 ]; then exit 0; else exit 1; fi
fi

# ── 1d helpers (pure enough for the walk-check test seam) ───────────────────────────────────
# The paths whose change can move the walk route/action population or the committed record the
# two offline checks read. It mirrors `.github/workflows/walk.yml`'s source list without the
# build inputs (Cargo.toml, Dockerfile) the census itself does not parse.
walk_surface_of() {
  git diff --name-only --no-renames "$BASE...$HEAD" | \
    grep -E '^(apps/web/src/app\.rs$|apps/walk/|crates/walk-world/|crates/actions/|docs/design/data/actions\.json$|docs/evidence/walk-|served-spec\.lock\.json$|scripts/build-v2-coverage\.py$|scripts/build-walk-coverage\.py$|scripts/ci/walk-grounding-check\.py$|scripts/ci/tests/walk_|\.github/workflows/walk\.yml$)' || true
}

# CI's walk census job runs both commands (`--check --game` and `--routes --record`); they are
# offline, need no cargo and no server. A route or action added without its scenario/coverage
# reds `census`, `walk` and the required `walk-gate` after the PR opens; this runs first.
check_walk_coverage() {
  local surface="$1"
  if [ -z "$surface" ]; then
    echo "check 1d: skipped — the diff changes no walk route, action or coverage input"
    return 0
  fi
  echo "check 1d: walk coverage — $(printf '%s' "$surface" | tr '\n' ' ')"
  python3 scripts/build-walk-coverage.py --check --game || return 1
  python3 -I scripts/ci/walk-grounding-check.py --routes \
    --record docs/evidence/walk-census.json || return 1
  return 0
}

# ── 1b helper: design-pack core invariants (conveyor#4578) ───────────────────────────────────
# The PR-path design-pack data jobs and the classify_paths `design` predicate were removed in
# conveyor#4578. Check 1b runs the offline core invariants from their one source,
# scripts/ci/design-pack.sh --core: the coverage schema, standards generation and action
# registry consistency. It is cheap and needs no snapshot or network.
#
# Whether check 1b rebuilt the generated design-pack docs index for THIS checkout (#3584): it
# does not. Check 5's check-docs reads the generated docs index, a gitignored build output; with
# no pack build in this gate the index can only belong to another branch's build (measured
# 2026-12-24 on the shared m1 gate host), so check-docs stays skipped by name. The flag is set
# only by a successful pack build, so a gate that builds one still runs check-docs.
DESIGN_BUILT=0
check_design_data() {
  echo "check 1b: design-pack core invariants (scripts/ci/design-pack.sh --core)"
  bash scripts/ci/design-pack.sh --core || return $?
}

# ── 1a helper: merge cleanliness against the base tip (#3464) ─────────────────────────────────
# `git merge-tree --write-tree` (git >= 2.38, the portable form here — no worktree, no index) exits
# 0 when merging <tip> into $HEAD is clean and 1 on conflict, printing the conflicted stage
# entries on stdout. Emits the unique conflicted paths, one per line, and returns 0 (clean),
# 1 (conflict) or 2 (merge-tree itself failed — the caller fails closed).
merge_conflict_paths() {
  local tip="$1" out rc=0
  out="$(git merge-tree --write-tree "$HEAD" "$tip" 2>&1)" || rc=$?
  if [ "$rc" -eq 0 ]; then
    return 0
  fi
  if [ "$rc" -eq 1 ]; then
    printf '%s\n' "$out" | awk -F'\t' '
      NF >= 2 && $1 ~ /^[0-7][0-7][0-7][0-7][0-7][0-7] [0-9a-f]+ [123]$/ {
        if (!seen[$2]++) print $2
      }'
    return 1
  fi
  printf '%s\n' "$out" >&2
  return 2
}

# ── 0. the stamp vouches for HEAD, but the static checks read the worktree ────────────────────
# So the two must agree. Untracked files are not part of HEAD either; they are named, not refused.
refuse_changed_worktree() { # $1 = when the difference was seen
  local tracked rc=0
  tracked="$(git status --porcelain --untracked-files=no 2>&1)" || rc=$?
  if [ "$rc" -eq 0 ] && [ -z "$tracked" ]; then return 0; fi
  if [ "$rc" -ne 0 ]; then
    echo "REFUSED check 0: git status could not compare the worktree with HEAD (exit $rc)"
  else
    echo "REFUSED check 0: tracked files differ from HEAD $1; the checks read the worktree and the stamp names HEAD:"
  fi
  printf '%s\n' "$tracked" | sed 's/^/    /'
  echo "  Commit or restore them, then re-run"
  failed=1; record_failure "check 0: worktree differs from HEAD"
  refuse_now
}

# ── route ──────────────────────────────────────────────────────────────────────────────────────
# A run starts without a stamp: a refusal must not leave the pass of an earlier run standing.
if [ -z "$MODE" ]; then rm -f "$(git rev-parse --absolute-git-dir)/conveyor-gate-ok"; fi
if [ "$FETCH" = 1 ]; then
  git fetch --quiet origin main 2>/dev/null || echo "WARN: could not fetch origin/main; using the local ref"
fi
git rev-parse --verify --quiet "$BASE" >/dev/null || { echo "REFUSED: $BASE does not resolve"; exit 1; }

# The `--walk-check` seam runs check 1d alone. It is what the fixture test drives, and it lets a
# person re-run the walk verdict on a walk diff without paying for the clippy checks.
if [ "$MODE" = "walk-check" ]; then
  if check_walk_coverage "$(walk_surface_of)"; then exit 0; else exit 1; fi
fi

# The `--design-check` seam runs check 1b alone — the fixture test for #3464 drives it without
# paying for the other checks.
if [ "$MODE" = "design-check" ]; then
  if check_design_data; then exit 0; fi
  echo "REFUSED check 1b: the design pack's core invariants failed (see above)"
  exit 1
fi

refuse_changed_worktree "at the start"
UNTRACKED="$(git ls-files --others --exclude-standard)"
if [ -n "$UNTRACKED" ]; then
  echo "check 0: untracked files, not in HEAD and not vouched for: $(printf '%s\n' "$UNTRACKED" | wc -l | tr -d ' ')"
  printf '%s\n' "$UNTRACKED" | sed -n '1,10s/^/    /p'
fi

# ── 1a. the base is current or its merge is clean — CI validates the merge ref ────────────────
# The base that must be current is the branch the PR targets. Normally that is origin/main. A
# *stacked* lane targets another lane (#2032): CI builds the merge ref with that base, so
# demanding origin/main's tip here refuses a lane whose base is correct. Being behind the base is
# fine when merging the base tip into HEAD is clean (#3464): `git merge-tree --write-tree` proves
# it without touching the worktree; a real conflict still refuses and names the conflicted paths.
BASE_TIP="$(git rev-parse --verify --quiet "$BASE" || echo "")"
# Remember origin/main's tip at the start of the gate: the end-of-gate re-check refuses a stamp
# when origin/main advanced while the checks ran and now conflicts with HEAD.
GATE_1A_TIP="$(git rev-parse --verify --quiet origin/main || echo "")"
STACKED=0
if [ "$BASE" != "origin/main" ] && [ -n "$BASE_TIP" ]; then
  STACKED=1
  TARGET_NAME="$BASE"
  TARGET_TIP="$BASE_TIP"
else
  TARGET_NAME="origin/main"
  TARGET_TIP="$(git rev-parse --verify --quiet origin/main || echo "")"
fi
if [ -n "$TARGET_TIP" ] && [ "$(is_behind . "$TARGET_TIP" "$HEAD")" = "yes" ]; then
  conflict_rc=0
  CONFLICTS="$(merge_conflict_paths "$TARGET_TIP")" || conflict_rc=$?
  if [ "$conflict_rc" -eq 0 ]; then
    if [ "$STACKED" = 1 ]; then
      echo "check 1a: merge is clean — $HEAD is behind $BASE's tip (${TARGET_TIP:0:9}) but merges cleanly (stacked on $BASE)"
    else
      echo "check 1a: merge is clean — $HEAD is behind origin/main's tip (${TARGET_TIP:0:9}) but merges cleanly"
    fi
  elif [ "$conflict_rc" -eq 1 ]; then
    echo "REFUSED check 1a: $HEAD conflicts with $TARGET_NAME's tip (${TARGET_TIP:0:9}) when merged."
    echo "  Conflicted paths:"
    while IFS= read -r conflict_path; do
      [ -n "$conflict_path" ] && echo "    $conflict_path"
    done <<< "$CONFLICTS"
    echo "  Resolve against the base first: git rebase --signoff $TARGET_NAME (or git merge --signoff $TARGET_NAME)"
    exit 1
  else
    echo "REFUSED check 1a: git merge-tree could not test merging $TARGET_NAME (${TARGET_TIP:0:9}) into $HEAD."
    exit 1
  fi
elif [ "$STACKED" = 1 ]; then
  echo "check 1a: base is current (stacked on $BASE at ${BASE_TIP:0:9})"
else
  echo "check 1a: base is current${TARGET_TIP:+ (includes ${TARGET_TIP:0:9})}"
fi

# ── 3. migration version added on both this branch and origin/main (cheap git check) ─────────
MB="$(git merge-base "$HEAD" "$BASE")"
BRANCH_MIGS="$(git diff --name-only --no-renames --diff-filter=A "$MB".."$HEAD" -- migrations \
  | sed -nE 's#^migrations/([0-9]{4})_.*#\1#p' | sort -u)"
MAIN_MIGS="$(git diff --name-only --no-renames --diff-filter=A "$MB".."$BASE" -- migrations \
  | sed -nE 's#^migrations/([0-9]{4})_.*#\1#p' | sort -u)"
COLL="$(migration_collisions "$BRANCH_MIGS" "$MAIN_MIGS")"
if [ -n "$COLL" ]; then
  echo "REFUSED check 3: migration version(s) added on both $HEAD and $BASE: $COLL"
  failed=1; record_failure "check 3: migration collision"
else
  echo "check 3: no migration collision (branch: ${BRANCH_MIGS:-none}; main: ${MAIN_MIGS:-none})"
fi

# ── 3b. a published migration is never edited or deleted (cheap git check) ──────────────────
EDITED_MIGRATIONS="$(git diff --name-status "$MB".."$HEAD" -- migrations | edited_migrations)"
if [ -n "$EDITED_MIGRATIONS" ]; then
  NOVEL=""
  while IFS= read -r path; do
    [ -z "$path" ] && continue
    head_blob="$(git rev-parse "$HEAD:$path" 2>/dev/null || true)"
    if [ -z "$head_blob" ]; then
      NOVEL="$NOVEL
  $path (deleted)"
      continue
    fi
    if [ "$head_blob" = "$(original_migration_blob "$path" "$BASE")" ]; then
      echo "check 3b: $path is restored to its first-published bytes — the one sanctioned repair"
    else
      NOVEL="$NOVEL
  $path"
    fi
  done <<< "$EDITED_MIGRATIONS"
  if [ -n "$NOVEL" ]; then
    echo "REFUSED check 3b: this diff changes or deletes an applied migration under migrations/:"
    printf '%s\n' "$NOVEL"
    echo "  sqlx records each applied migration's checksum and refuses a changed one, so the built"
    echo "  image cannot start against the live ledger (#2070). Add a new migration instead, or"
    echo "  restore the file to its first-published bytes."
    failed=1; record_failure "check 3b: edited or deleted migration"
  else
    echo "check 3b: only first-published bytes restored; no novel migration edit"
  fi
else
  echo "check 3b: no applied migration edited or deleted"
fi
# The migration checks are pure git and run before the design pack's core invariants.
refuse_now

# ── 1b. the design-pack core invariants — offline on the checked-out tree ─────────────────────
if ! check_design_data; then
  echo "REFUSED check 1b: the design pack's core invariants failed (see above)"
  exit 1
fi

# A moved file counts under both its old and its new path, whatever the host's git config says.
# Match against it with a here-string: under pipefail, `printf | grep -q` reads a match in a long
# list as no match, because grep stops reading and the writer fails.
CHANGED="$(git diff --name-only --no-renames "$BASE...$HEAD")"
# The diff's Rust surface (#1762): skip check 2b only when EVERY changed path is CI config, a
# script, documentation or an acceptance manifest. Acceptance manifests are declarative Python/
# verifier data (affected.py maps them to no package; no crate reads acceptance/), so counting
# them as Rust surface made a docs+manifest diff compile and demand the test Postgres it does
# not need. Any other path — crates, apps, seed, migrations, fixtures, a root manifest, the image
# inputs — can change a Rust test's behaviour and keeps today's refusal. The local gate must not
# demand the workspace suite the owner's 2026-11-20 direction keeps off this host; CI's
# checks-shard still runs it.
RUST_SURFACE="$(git diff --name-only --no-renames "$BASE...$HEAD" | \
  grep -Ev '^(\.github/|\.claude/|\.githooks/|scripts/|docs/|acceptance/)|\.md$' || true)"
# A prompt or a catalogue under docs/ that Rust compiles in is Rust surface too; CI's `classify`
# asks the same script (#4588). No answer counts as yes.
if [ -n "$CHANGED" ] && [ -z "$RUST_SURFACE" ]; then
  RUST_INPUT="$(python3 -I scripts/ci/rust_inputs.py --range "$BASE...$HEAD")" || RUST_INPUT=true
  if [ "$RUST_INPUT" != "false" ]; then RUST_SURFACE="$CHANGED"; fi
fi
HEAD_SHA="$(git rev-parse --verify "$HEAD^{commit}")"
[ -n "$CHANGED" ] || echo "check 0: empty diff vs $BASE — only the cheap checks run"

# ── 5. the cheap invariants — FIRST, so a static failure refuses before the compile ─────────
run_named "check 5: cargo fmt" cargo fmt --all -- --check
run_named "check 5: cargo metadata --locked" bash -c 'cargo metadata --locked --format-version 1 >/dev/null'
run_named "check 5: migration ledger" python3 scripts/check-migration-ledger.py --check

# #3332: the self-contained static checks run as one bounded-parallel batch (run_check5_parallel
# above); output is replayed in list order after the batch drains. Checks that touch the checkout
# or share a TMPDIR (skills, guard fixtures, claims/reauthor, queue mechanism tests) stay
# serial below.
check5_specs=()
# The CI speed budgets and platform evidence (#2097): the same ledger and gate-text check the
# full gate runs, so an unmeasured or invalid row cannot ride into a PR. Skipped in a fixture or
# sandbox tree that does not carry the checker (`--self-test`, the selection fixtures).
if [ -f scripts/ci/perf-budgets.py ]; then
  check5_specs+=("perf budgets + platform evidence|python3 scripts/ci/perf-budgets.py --check --evidence docs/evidence/platform-perf.json")
  check5_specs+=("gate text|bash scripts/ci/tests/gate_text.sh")
else
  echo "check 5: perf budgets + gate text — skipped (no scripts/ci/perf-budgets.py)"
fi
# The instrument and the CI wiring are fixtures too (#2032); skipped in a sandbox without them.
if [ -f scripts/ci/tests/session_review.sh ]; then
  check5_specs+=("review instrument|bash scripts/ci/tests/session_review.sh")
fi
if [ -f scripts/ci/tests/ci_wiring.sh ]; then
  check5_specs+=("CI wiring|bash scripts/ci/tests/ci_wiring.sh")
fi
if [ -f scripts/ci/tests/walk_live.sh ]; then
  check5_specs+=("live walk corpus|bash scripts/ci/tests/walk_live.sh")
fi
if [ -f scripts/ci/tests/ci_aggregate.sh ]; then
  check5_specs+=("CI aggregate|bash scripts/ci/tests/ci_aggregate.sh")
fi
if [ -f scripts/ci/tests/ci_report.sh ]; then
  check5_specs+=("CI report producer|bash scripts/ci/tests/ci_report.sh")
fi
check5_specs+=("signoff|bash scripts/ci/check-signoff.sh $(printf '%q' "$BASE") $(printf '%q' "$HEAD")")
check5_specs+=("signoff (fixtures)|bash scripts/ci/tests/signoff.sh")
check5_specs+=("git diff --check|git diff --check $(printf '%q' "$BASE...$HEAD")")
# #3584: check-docs reads the generated docs index, a build output that check 1b no longer
# rebuilds (it runs the core invariants only, conveyor#4578). The index belongs to whatever
# build last ran in this checkout or to the bootstrap snapshot; skip check-docs by name.
if [ "${DESIGN_BUILT:-0}" = 1 ]; then
  check5_specs+=("check-docs|node docs/design/scripts/check-docs.cjs")
else
  echo "check 5: check-docs — skipped (the generated docs index is not rebuilt by check 1b's core invariants)"
fi
# Offline parity with the full gate / host PR gate: private-reference scan and the static
# registry invariants. Both are offline; neither touches GitHub. Guarded for the sandbox
# fixtures that do not carry them.
if [ -f scripts/ci/no-private-refs.sh ]; then
  check5_specs+=("no private references|bash scripts/ci/no-private-refs.sh")
fi
if [ -f scripts/ci/tests/secret_args.sh ]; then
  check5_specs+=("no secret on a child's command line|bash scripts/ci/tests/secret_args.sh")
fi
if [ -f scripts/check-registry-invariants.py ]; then
  check5_specs+=("registry invariants|python3 scripts/check-registry-invariants.py --repo . --quiet")
fi
if [ -f scripts/check-web-wire-models.py ]; then
  check5_specs+=("web wire models|python3 scripts/check-web-wire-models.py --repo . --quiet")
fi
check5_specs+=("collect_units|python3 scripts/proof/collect_units.py --self-test")
check5_specs+=("release-fetch retry|python3 scripts/ci/check-release-fetch.py --self-test")
if [ -f scripts/ci/check-release-fetch.py ]; then
  check5_specs+=("release-fetch scan|python3 scripts/ci/check-release-fetch.py")
fi
check5_specs+=("release-fetch retry (618)|bash scripts/ci/tests/release_fetch_retry.sh")
# A workflow that runs on a merge to main must queue, never cancel: the fixed-group record
# publish was cut off mid-flight by the next merge (run 48971497084).
if [ -f scripts/ci/tests/workflow_cancel_guard.sh ]; then
  check5_specs+=("workflow cancel guard|bash scripts/ci/tests/workflow_cancel_guard.sh")
fi
# The queue's own mechanisms (#2101): the pinned toolchain and the retrying apt install. Each
# is offline and sub-second, and each fails on the code path it guards.
if [ -f scripts/ci/tests/install-tool.sh ]; then
  check5_specs+=("pinned toolchain|bash scripts/ci/tests/install-tool.sh")
fi
if [ -f scripts/ci/tests/apt-install.sh ]; then
  check5_specs+=("retrying apt install|bash scripts/ci/tests/apt-install.sh")
fi
run_check5_parallel "${check5_specs[@]}"

# The skill/agent set is source (#2017): a diff under `.claude/skills|agents` must pass the skill
# contract check, or a skill could drift silently — the checker used to be wired to nothing, and
# its first wired run found an installed skill with no Roles row.
skill_diff_changed=0
if bash scripts/ci/skill_diff.sh "$BASE" "$HEAD"; then
  run_named "check 5: check-skills" python3 scripts/check-skills.py --check
  skill_diff_changed=1
else
  echo "check 5: check-skills — skipped (no .claude/skills|agents change)"
fi
# The skill contract lines the full gate runs (#2017): the checker's own self-test and the
# check itself also run on a non-skill diff, so a routed remote gate sees the same verdict as
# scripts/ci/gate.sh. The `--check` above is the identical invocation, so it is not run a
# second time on a skill diff (#3332). Guarded for the sandbox fixtures without the checker.
if [ -f scripts/check-skills.py ]; then
  if [ "$skill_diff_changed" = 0 ]; then
    run_named "check 5: check-skills (all)" python3 scripts/check-skills.py --check
  fi
  run_named "check 5: check-skills self-test" python3 scripts/check-skills.py --self-test
fi
# DCO 1.1, locally, over the same range and flag as ci-public.yml's `dco` job — a required
# context. Measured 2026-12-10: conveyor#2022 was unmergeable because its claim marker commit had
# no trailer, and nothing said so until a runner had fired (#2017).
# The repository's own guards are source too (#2032): a hook change must pass the fixtures that
# drive it. Skipped in a sandbox that does not carry `.claude/` (the selection fixtures).
if [ -f .claude/hooks/tests/test-guards.py ]; then
  echo "check 5: guard fixtures"
  guard_log="$CHECK_TMP/guard-fixtures.log"
  mkdir -p "$CHECK_TMP" 2>/dev/null || true
  if ! python3 .claude/hooks/tests/test-guards.py >"$guard_log" 2>&1; then
    report_failed_check "check 5: guard fixtures" "$guard_log" 1
  fi
  rm -f "$guard_log" 2>/dev/null || true
else
  echo "check 5: guard fixtures — skipped (no .claude/hooks)"
fi
# The claim ledger: a delivered status exists only on a PROVEN row. The check is diff-scoped so
# an unrelated diff pays nothing; a diff that moves a claim source or the ledger runs it.
if grep -Eq '^(scripts/verify-claims\.py|scripts/build-coverage\.py|docs/evidence/claims\.json|docs/design/scripts/check-coverage\.cjs|scripts/claims/action-residuals\.(py|json)|scripts/claims/write-bindings\.json|scripts/claims/generate-write-bindings\.py|scripts/ci/tests/test_action_residuals\.py|scripts/claims/remediation-map\.json|scripts/ci/check-claims-feed\.py|scripts/ci/tests/test_claims_feed\.py|docs/design/data/coverage\.json|docs/design/data/coverage\.js)$' <<<"$CHANGED"; then
  run_named "check 5: claims ledger" python3 -I scripts/verify-claims.py --check
  # The CI wiring fixtures above install the pinned design-pack snapshot when the checkout has
  # none, and that bundle carries the coverage.json of its own commit. Derive it again from this
  # tree, in the same loop as build-design-pack.sh, before the ledger tests read it (measured
  # 2026-12-30: two ledger tests red on main 4e18afdec9 with the pinned bundle, green after the
  # rebuild). coverage.json and coverage.js are gitignored; no tracked file changes.
  if [ -f docs/design/docs/outputs.js ] && [ -f docs/design/data/manifest.json ]; then
    run_named "check 5: coverage rebuild on the installed snapshot" bash -c '
      set -euo pipefail
      for _ in 1 2 3; do
        python3 -I scripts/build-coverage.py
        if python3 -I scripts/build-coverage.py --check; then exit 0; fi
      done
      echo "coverage rebuild: no fixpoint after three rounds" >&2
      exit 1'
  fi
  run_named "check 5: claims ledger tests" python3 -I scripts/ci/tests/test_verify_claims.py
  # #2495: the published coverage document's claim feed is held to the ledger and the registry.
  run_named "check 5: claims feed" python3 -I scripts/ci/check-claims-feed.py
  run_named "check 5: claims feed tests" python3 -I scripts/ci/tests/test_claims_feed.py
  # #2496: every non-PROVEN action row is proven or owned — the residual set is exact, and each
  # residual names a class, an owner and a review date. The self-test proves the pure rules (an
  # unowned / PROVEN-as-residual / honest-empty-as-residual entry is refused) and the test drives
  # the classifier, so neither can rot unnoticed.
  run_named "check 5: action residuals" python3 -I scripts/claims/action-residuals.py --check
  run_named "check 5: action residuals self-test" python3 -I scripts/claims/action-residuals.py --self-test
  run_named "check 5: action residuals tests" python3 -I scripts/ci/tests/test_action_residuals.py
else
  echo "check 5: claims ledger (no claim source in the diff)"
fi
# #2414: the re-authoring batch, decision driver and publish driver are fixtures too; the
# diff-scoped check runs them when a reauthor source or the owner seed changes.
if grep -Eq '^(scripts/reauthor-outputs\.py|scripts/decide-gates\.py|scripts/publish-reauth\.py|seed/reauthor-owners\.json|scripts/ci/tests/test_reauthor_outputs\.py|scripts/ci/tests/test_decide_gates\.py|scripts/ci/tests/test_publish_reauth\.py)$' <<<"$CHANGED"; then
  run_named "check 5: reauthor outputs" python3 -I scripts/ci/tests/test_reauthor_outputs.py
  run_named "check 5: decide gates" python3 -I scripts/ci/tests/test_decide_gates.py
  run_named "check 5: publish reauth" python3 -I scripts/ci/tests/test_publish_reauth.py
else
  echo "check 5: reauthor outputs (no reauthor source in the diff)"
fi
# The queue's own mechanisms (#2101): the failure classifier, the healer's closed table and the
# served-spec lock. Each is offline and sub-second, and each fails on the code path it guards,
# so a regression in the queue's repair machinery is caught by the same gate that guards
# everything else rather than by a live merge.
# ⛔ A failure here must name itself. These ran with their output discarded, and on run 48587050396
# the gate refused with `check 5: served-spec-lock` as its last line and nothing to say which of the
# three failed or why — the three pass in the identical tree locally, so the difference is the
# runner's environment. `TMPDIR` is pointed inside the checkout because the runner's `/tmp` is
# trusted for neither exec nor a sticky bit, and the tests write stub executables into it.
# Never the shared $PWD/.gate-tmp: deleting it would remove a concurrent gate's captures. The
# per-process CHECK_TMP is under the checkout, so TMPDIR stays on exec-capable storage.
tmp_for_tests="$CHECK_TMP/test-tmp"
mkdir -p "$tmp_for_tests" 2>/dev/null || true
for t in queue-alarm queue-heal served-spec-lock; do
  if [ -f "scripts/ci/tests/$t.py" ]; then
    run_named "check 5: $t" env TMPDIR="$tmp_for_tests" python3 -I "scripts/ci/tests/$t.py"
  fi
done
rm -rf "$tmp_for_tests" 2>/dev/null || true

# A static failure refuses now: nothing below can change a static verdict, and running the
# compile and the two suites before these 35 s of checks cost 72 minutes on run 49120702549
# before a 0.045 s check refused (#2510). The same refusal, named the same way, in ~5 minutes.
if [ "$failed" -ne 0 ]; then
  echo "gate-affected: REFUSED after $((SECONDS - START))s — one or more checks above failed"
  refusal_line
  exit 1
fi

# ── the affected test selection (no compile): checks 2 and 2b name it as not proved here ─────
TEST_PKGS=""
test_closure_failed=0
if [ -n "$CHANGED" ]; then
  if ! TEST_PKGS="$(affected_test_packages "$BASE" "$HEAD")"; then
    test_closure_failed=1
  fi
fi
CONSTS="$(git diff "$BASE...$HEAD" --unified=0 -- 'crates/**/*.rs' 'apps/**/*.rs' | changed_consts)"
CONST_MATCHES=""
if [ -n "$CONSTS" ]; then
  while read -r name value; do
    [ -n "${value:-}" ] || continue
    files="$(select_const_tests "$name" "$value" crates apps)"
    [ -n "$files" ] && CONST_MATCHES="$CONST_MATCHES
$files"
  done <<< "$CONSTS"
  CONST_MATCHES="$(printf '%s\n' "$CONST_MATCHES" | sed '/^$/d' | sort -u)"
fi

# ── 1d. the walk route/action population is grounded before the PR opens ─────────────────────
# CI's walk census job runs these offline commands when the walk surface changes
# (.github/workflows/walk.yml): `build-walk-coverage.py --check --game` and
# `walk-grounding-check.py --routes --record`. A route or action added without its scenario or
# re-frozen census reds `census`, `walk` and the required `walk-gate` only after the PR opens;
# this runs the same commands first. No cargo, no server, before any compile or test.
WALK_SURFACE="$(walk_surface_of)"
if [ -n "$WALK_SURFACE" ]; then
  echo "check 1d: walk coverage — $(printf '%s' "$WALK_SURFACE" | tr '\n' ' ')"
else
  echo "check 1d: skipped — the diff changes no walk route, action or coverage input"
fi
run_check "check 1d: walk coverage" check_walk_coverage "$WALK_SURFACE"
refuse_now

# ── 1c. the served-spec lock: named here, proved by CI ───────────────────────────────────────
# The lock is regenerated from the built server binary, so it cannot be proved without a compile.
# preflight.yml does not build it either; the PR's required `checks` context decides it.
SPEC_SURFACE="$(git diff --name-only --no-renames "$BASE...$HEAD" | spec_surface_of)"
if [ -n "$SPEC_SURFACE" ]; then
  echo "check 1c: NOT PROVED HERE — served-spec.lock.json for $(printf '%s' "$SPEC_SURFACE" | tr '\n' ' '); preflight does not build it. The PR's required \`checks\` context decides it"
else
  echo "check 1c: skipped — the diff changes no served-spec source"
fi

# ── 1. the compile and lint verdict is hosted: preflight.yml at exactly this HEAD ────────────
# preflight.yml lints the whole workspace, so its verdict covers every package the diff affects.
# A diff with no Rust surface needs no compile verdict (#2032).
if [ -n "$RUST_SURFACE" ]; then
  if ! PKGS="$(bash scripts/ci/affected.sh --base "$BASE" --head "$HEAD")"; then
    echo "REFUSED check 1: scripts/ci/affected.sh failed to compute the diff closure"
    failed=1; record_failure "check 1: affected closure"
  else
    # The run lints with the branch's own preflight.yml, so a branch cannot vouch for a new one.
    if grep -qx '.github/workflows/preflight.yml' <<<"$CHANGED"; then
      echo "REFUSED check 1: this branch changes .github/workflows/preflight.yml, the workflow whose verdict its Rust diff needs; land that file in a PR with no Rust change first, then merge main here"
      failed=1; record_failure "check 1: clippy verdict (the branch changes preflight.yml)"
      refuse_now
    fi
    run_check "check 1: clippy verdict (preflight.yml at $HEAD_SHA)" \
      python3 -I scripts/ci/preflight_verdict.py --sha "$HEAD_SHA"
    if [ "$CHECK_RC" -ne 0 ] && [ "$CHECK_EXIT" -eq 2 ]; then
      echo "check 1: the verdict could not be read, so a new push will not help; check \`gh auth status\` and \`gh api rate_limit\`, then re-run"
    elif [ "$CHECK_RC" -ne 0 ]; then
      echo "check 1: no Rust compile runs on this host; push the branch and let preflight.yml pass at this commit, then re-run"
      echo "check 1: a push starts preflight.yml only on the branch names it lists; on any other (project/, tranche/, fix/) run: gh workflow run preflight.yml --ref $(git symbolic-ref --short -q HEAD || echo '<branch>')"
      echo "check 1: from a fork no such run can exist here; open the PR, its own CI is the proof of the Rust change"
    elif [ -n "$PKGS" ]; then
      echo "check 1: the verdict covers the affected packages: $(printf '%s' "$PKGS" | tr '\n' ' ')"
    fi
  fi
else
  if [ -n "$CHANGED" ]; then
    echo "check 1: skipped — the diff changes no Rust source, manifest or build input (RUST_SURFACE empty)"
  else
    echo "check 1: skipped (empty diff)"
  fi
fi
refuse_now

# ── 2. a changed constant's old value still expected by a test ───────────────────────────────
if [ -n "$CONSTS" ]; then
  echo "check 2: changed constants: $(printf '%s' "$CONSTS" | tr '\n' ';')"
  if [ -n "$CONST_MATCHES" ]; then
    echo "check 2: NOT PROVED HERE — tests still carry an old value; read them before the PR:"
    printf '%s\n' "$CONST_MATCHES" | sed 's/^/    /'
  else
    echo "check 2: no test still carries an old value"
  fi
else
  echo "check 2: no changed numeric constant"
fi

# ── 2b. the affected packages' own tests ─────────────────────────────────────────────────────
if [ -z "$CHANGED" ]; then
  echo "check 2b: skipped (empty diff)"
elif [ -z "$RUST_SURFACE" ] && { [ "$test_closure_failed" -ne 0 ] || [ -n "$TEST_PKGS" ]; }; then
  echo "check 2b: skipped — the diff changes no Rust source, manifest, build input, migration or nextest config"
elif [ "$test_closure_failed" -ne 0 ]; then
  echo "REFUSED check 2b: scripts/ci/affected.sh failed to compute the affected packages"
  failed=1; record_failure "check 2b: affected closure"
elif [ -n "$TEST_PKGS" ]; then
  echo "check 2b: NOT PROVED HERE — no test ran for the affected packages: $(printf '%s' "$TEST_PKGS" | tr '\n' ' ')"
  echo "check 2b: the PR's required \`checks\` context decides them, on the PR and in the merge queue"
else
  echo "check 2b: no Rust package is affected"
fi

# Fail fast with a named refusal.
refuse_now

# ── 6. the tests of CI's compiler-free jobs that this diff can turn red (#4626) ───────────────
if [ -n "$CHANGED" ] && [ -f scripts/ci/affected_ci_tests.py ]; then
  if ! CI_TESTS="$(python3 -I scripts/ci/affected_ci_tests.py --base "$BASE" --head "$HEAD")"; then
    echo "REFUSED check 6: scripts/ci/affected_ci_tests.py could not select the tests"
    failed=1; record_failure "check 6: test selection"
    refuse_now
  fi
  ci_test_specs=()
  while IFS= read -r one; do
    # What check 5 ran is not run again.
    case "$one" in ""|*/test-guards.py|*/ci_wiring.sh|*/session_review.sh|*/walk_live.sh|*/ci_aggregate.sh|*/ci_report.sh|*/gate_text.sh|*/workflow_cancel_guard.sh|*/release_fetch_retry.sh) continue ;; esac
    ci_test_specs+=("CI test $one|$one")
  done <<< "$CI_TESTS"
  if [ "${#ci_test_specs[@]}" -gt 0 ]; then
    echo "check 6: ${#ci_test_specs[@]} test(s) of checks-fast and policy concern this diff"
    ci_shim="$CHECK_TMP/no-compile"; mkdir -p "$ci_shim"
    real_cargo="$(command -v cargo || echo false)"
    printf '#!/usr/bin/env bash\ncase "${1:-}" in fmt|metadata|--version|-V) exec %q "$@" ;; esac\necho "check 6: no Rust compile on this host: cargo $*" >&2\nexit 97\n' "$real_cargo" > "$ci_shim/cargo"
    chmod +x "$ci_shim/cargo"
    PATH="$ci_shim:$PATH" run_check5_parallel "${ci_test_specs[@]}"
  else
    echo "check 6: no test of checks-fast or policy concerns this diff"
  fi
  refuse_now
fi

# ── 1a (end). origin/main may have advanced while the gate ran ────────────────────────────────
# A long gate can outlive a merge to main. Re-check the merge against the CURRENT
# origin/main tip before stamping; a conflict or an untestable merge refuses without writing the
# stamp. A missing origin/main (synthetic/fixture repositories) is not a failure.
END_MAIN_TIP="$(git rev-parse --verify --quiet origin/main || echo "")"
if [ -n "$END_MAIN_TIP" ] && [ "$END_MAIN_TIP" != "${GATE_1A_TIP:-}" ]; then
  end_conflict_rc=0
  END_CONFLICTS="$(merge_conflict_paths "$END_MAIN_TIP")" || end_conflict_rc=$?
  if [ "$end_conflict_rc" -eq 1 ]; then
    echo "REFUSED check 1a (end): origin/main advanced to $END_MAIN_TIP and now conflicts with HEAD: $(printf '%s\n' "$END_CONFLICTS" | sed '/^$/d' | tr '\n' ' ' | sed 's/ *$//')"
    exit 1
  elif [ "$end_conflict_rc" -ne 0 ]; then
    echo "REFUSED check 1a (end): git merge-tree could not test merging origin/main ($END_MAIN_TIP) into $HEAD"
    exit 1
  fi
fi
if [ -n "$END_MAIN_TIP" ]; then
  echo "check 1a (end): origin/main $END_MAIN_TIP still merge-clean"
fi

refuse_changed_worktree "after the checks ran"
# The stamp names the checked-out commit, so it may only follow a judgement of that commit.
if [ "$HEAD_SHA" != "$(git rev-parse HEAD)" ]; then
  echo "gate-affected: OK for $HEAD_SHA — NO STAMP: the checkout is at $(git rev-parse HEAD)"
  exit 0
fi
# With nothing between the base and HEAD, no change was judged: BASE=HEAD must not buy a stamp.
if [ -z "$CHANGED" ]; then
  echo "gate-affected: OK — NO STAMP: the diff against $BASE is empty, so no change was judged"
  exit 0
fi
# The stamp is the last write. Capture it so a failing gate-stamp.sh is named and recorded
# instead of exiting rc=1 silently after check 2b.
stamp_log="$(mktemp "${TMPDIR:-/tmp}/gate-stamp.XXXXXX")"
if ! bash scripts/ci/gate-stamp.sh >"$stamp_log" 2>&1; then
  report_failed_check "gate stamp" "$stamp_log" 1
  rm -f "$stamp_log" 2>/dev/null || true
  refuse_now
fi
cat "$stamp_log" 2>/dev/null || true
rm -f "$stamp_log" 2>/dev/null || true
rm -rf "$CHECK_TMP" 2>/dev/null || true
if [ "${GATE_PUBLISH_STATUS:-0}" = 1 ]; then bash scripts/ci/gate-status.sh; fi
echo "gate-affected: OK — the PR may open ($((SECONDS - START))s)"
