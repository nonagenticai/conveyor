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
#       before the design-pack build and any compile;
#   1b. the design-pack data list from its one source, scripts/ci/design-pack.sh — the same
#       commands CI runs (#1086), but only when the diff touches a design input per
#       scripts/ci/classify_paths.py's `design` predicate, with the snapshot pinned to the diff's
#       base commit via PACK_DATA_PIN=1/PACK_BASE_SHA (#3464; conveyor#3463);
#   5.  fmt, cargo metadata --locked, the migration-ledger check, the perf-budget ledger and the
#       gate-text test, git diff --check, check-docs, collect_units, the offline parity fixtures
#       (claims, evidence ratchet, registry invariants, migration ledger);
#   1d. the walk route/action population is grounded — offline census/grounding commands, only
#       when the diff touches that surface;
#   0b. invalidates the changed packages' roots so the shared target cannot serve an artifact built
#       from ANOTHER worktree (#1033);
#   1c. served-spec lock: builds conveyor-server and checks the lock BEFORE the lint sweep so a
#       stale lock refuses before clippy and the test suite — the stale lock is regenerated in
#       place and named (2026-12-20: #3149 failed here after 15235 s because the script kept going);
#   1.  clippy --all-targets -D warnings on the affected packages;
#   2.  the tests that name a changed constant AND still carry its old value (#1079) — narrowed to
#       the matched test targets, not the reverse-dependency closure (2026-12-20: RESERVED_GAPS);
#   2b. the affected packages' own tests (#1678): the closure `affected.sh` returns is the diff's
#       real test surface, so a stale expectation in one of its tests reds here, not in CI's shard;
#   2/2b each pass `--test-threads=1`: the affected tests run serially, so this shard does not
#       diverge from CI's per-test-process isolation (nextest) (#1744; test-side #1706);
#   4.  a stale or missing artifact behind a compile error (a phantom symbol OR a missing rlib)
#       → clean -p, retry once.
# Exit 0 = the PR may open. Anything else names the check and the file.
#
# ⛔ It does not replace scripts/ci/gate.sh. That is the full gate; this is the shard for the
# diff, ~5 minutes on a warm target. Use it before every PR; use gate.sh when the diff is
# broad or the full suite is the acceptance.
set -euo pipefail

START=$SECONDS
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT"

# Shared ephemeral-service provider (#3332), beside this script in a real tree. Fixture
# sandboxes that copy gate-affected.sh alone leave GATE_SERVICES_LIB=0 and fall back to the
# named refusal rather than starting services.
GATE_SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
GATE_SERVICES_LIB=0
if [ -f "$GATE_SCRIPT_DIR/gate-services.sh" ]; then
  # shellcheck source=scripts/ci/gate-services.sh
  . "$GATE_SCRIPT_DIR/gate-services.sh"
  GATE_SERVICES_LIB=1
fi

BASE="${BASE:-origin/main}"
HEAD="${HEAD:-HEAD}"
# CI debug-profile parity: ci-public.yml and gate-evidence.yml build with full debug info off.
# Without this the local shared target bloats past the disk and the link step fails with errno=28.
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"
export CARGO_PROFILE_TEST_DEBUG="${CARGO_PROFILE_TEST_DEBUG:-0}"
FETCH=1
MODE=""
CARGO_RUN=()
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

# ── remote route (opt-in) ────────────────────────────────────────────────────────────────────
# GATE_AFFECTED_REMOTE=<ssh-host> runs this gate on another host through scripts/ci/gate-remote.sh
# (an isolated target, ephemeral Postgres/Redis, one gate at a time) instead of the shared local
# target. Self-test/seam modes and the host-side sentinel GATE_REMOTE_INNER always stay local.
if [ -z "${GATE_REMOTE_INNER:-}" ] && [ -n "${GATE_AFFECTED_REMOTE:-}" ] && [ -z "$MODE" ]; then
  exec bash "$ROOT/scripts/ci/gate-remote.sh" "$@"
fi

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

# Map matched test files to the cargo test targets that own them, instead of `affected.sh`'s
# reverse-dependency closure: a changed constant in `crates/store` selected every dependent
# package's tests (33 packages, ~3.5 h on 2026-12-20). Each output line is
# `package<TAB>kind<TAB>target` where kind is `lib`, `test`, `bin`, `module` (a matched
# `tests/<module>.rs` included by a test target rather than a target's own src), or `*` (all the
# package's tests). `*` is the safe fallback when a file cannot be tied to one target. Exits
# non-zero when a file belongs to no workspace package, so the caller can fall back to the closure.
const_test_specs() {
  [ "$#" -gt 0 ] || return 0
  local root meta
  root="$(git rev-parse --show-toplevel)"
  if ! meta="$(cargo metadata --format-version 1 --no-deps --locked 2>/dev/null)"; then
    return 1
  fi
  printf '%s' "$meta" | python3 -c '
import json, os, sys
# realpath on both sides: on macOS /tmp and /var are symlinks to /private/..., and cargo
# metadata may report the unresolved or resolved form of the checkout path.
root = os.path.realpath(sys.argv[1])
files = [os.path.realpath(os.path.join(root, f)) for f in sys.argv[2:]]
try:
    meta = json.load(sys.stdin)
except Exception:
    raise SystemExit(1)
pkgs = []
for p in meta.get("packages", []):
    mp = p.get("manifest_path") or ""
    if mp:
        pkgs.append((os.path.realpath(os.path.dirname(mp)), p))
def owner(path):
    best = None
    for d, p in pkgs:
        if path == d or path.startswith(d + os.sep):
            if best is None or len(d) > len(best[0]):
                best = (d, p)
    return best[1] if best else None
specs = []
seen = set()
def emit(p, kind, name):
    key = (p, kind, name)
    if key not in seen:
        seen.add(key)
        specs.append("\t".join(key))
for f in files:
    p = owner(f)
    if p is None:
        raise SystemExit(2)
    pname = p["name"]
    targets = p.get("targets") or []
    matched = None
    for t in targets:
        sp = t.get("src_path") or ""
        if sp and os.path.realpath(sp) == f:
            matched = t
            break
    if matched is not None:
        kinds = matched.get("kind") or []
        tname = matched.get("name") or ""
        if "test" in kinds and tname:
            emit(pname, "test", tname)
        elif ("lib" in kinds or "proc-macro" in kinds) and tname:
            emit(pname, "lib", tname)
        elif "bin" in kinds and tname:
            emit(pname, "bin", tname)
        else:
            emit(pname, "*", "*")
        continue
    if not targets:
        # Fixture metadata without targets: still narrow to the owning package.
        emit(pname, "*", "*")
        continue
    src_dir = os.path.realpath(os.path.join(os.path.dirname(p.get("manifest_path") or ""), "src"))
    if f.startswith(src_dir + os.sep):
        lib = next((t for t in targets if "lib" in (t.get("kind") or []) and t.get("name")), None)
        if lib is not None:
            emit(pname, "lib", lib["name"])
            continue
    # A matched tests/<module>.rs included by a test target (e.g. tests/all.rs carries `mod
    # timeout_budget;`), not the target src_path itself: name the module so the gate can filter
    # nextest to its `<module>::*` test names instead of running the whole package.
    tests_dir = os.path.realpath(os.path.join(os.path.dirname(p.get("manifest_path") or ""), "tests"))
    if f.startswith(tests_dir + os.sep) and f.endswith(".rs"):
        rel = os.path.relpath(f, tests_dir)
        if os.sep not in rel:
            emit(pname, "module", rel[:-3])
            continue
    emit(pname, "*", "*")
for line in specs:
    print(line)
' "$root" "$@"
}

# The packages whose own tests this diff can red: `affected.sh`'s closure over the diff — the
# same set check 1 clippy-scopes. An empty diff (or a diff with no Rust package) prints nothing,
# and check 2b then runs no test target (#1678).
affected_test_packages() {
  bash scripts/ci/affected.sh --base "$1" --head "$2"
}

# Whether the exact selected cargo/nextest targets include the real-S3 wire proof (#1744). The
# wire package/target names live in one place — scripts/ci/shard_s3_profile.py, the same
# predicate ci-public's checks-shard selector uses — and the selection is fed in its
# `-p <pkg> [--test <target>]` argv-line shape so a renamed or added wire target cannot drift
# between CI and the local gate. Returns 0 when S3 is needed, 1 when not, 2 when the predicate
# could not be evaluated (the caller refuses by name instead of running wire tests against the
# in-memory backend).
selection_needs_s3() {
  local script_dir helper rc=0 detail
  script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
  helper="$script_dir/shard_s3_profile.py"
  [ -f "$helper" ] || return 2
  command -v python3 >/dev/null 2>&1 || return 2
  detail="$(python3 -I "$helper" 2>&1)" || rc=$?
  case "$rc" in
    0) return 0 ;;
    1) return 1 ;;
    *) echo "selection_needs_s3: ${detail:-shard_s3_profile.py exited $rc}" >&2; return 2 ;;
  esac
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
  if [ "${GATE_SERVICES_LIB:-0}" = 1 ]; then gate_services_cleanup; fi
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
  git diff --name-only "$BASE...$HEAD" | \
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

# ── 1b helper: design-pack data, diff-scoped and base-pinned (#3464) ──────────────────────────
# The `design` predicate from scripts/ci/classify_paths.py is the one classifier (the same one
# ci-public.yml's classify job calls). No design input in the diff -> a named skip and no
# design-pack command at all. A design-touching diff runs the full data list with
# PACK_DATA_PIN=1 and PACK_BASE_SHA pinned to the base commit the diff is computed against (the
# merge-base of $BASE and $HEAD), so design-pack materialises the base's immutable snapshot tag
# (conveyor#3463) instead of a moving ref. Fail-safe: an absent classifier or an unreadable diff
# yields no "false" verdict, so the data list runs rather than silently skipping.
# Whether check 1b built the design pack for THIS checkout (#3584): check 5's check-docs reads
# the generated docs index (docs/design/docs/documents.json), which is a design-pack build output
# and is gitignored. When 1b skips (no design input) nothing has regenerated that index for this
# commit, so on a reused checkout (the m1 gate host) it can only belong to another branch's build
# (measured 2026-12-24: check-docs failed on README.md, STUDIO-SPEC.md and t14/live-gate.md that
# another branch had regenerated). CI never runs check-docs on a non-design diff either: the
# design-data jobs are skipped for the same path predicate. The flag is set only by a successful
# build, so check-docs still runs (and can fail) whenever the pack was built for this commit.
DESIGN_BUILT=0
check_design_data() {
  local need pin_base
  need="$(git diff --name-only "$BASE...$HEAD" | python3 -I scripts/ci/classify_paths.py design 2>/dev/null || true)"
  if [ "$need" = "false" ]; then
    echo "check 1b: skipped — the diff has no design input"
    return 0
  fi
  if [ "$need" != "true" ]; then
    echo "check 1b: design verdict unavailable (classify_paths.py) — running the data list (fail-safe)" >&2
  fi
  pin_base="$(git merge-base "$HEAD" "$BASE")"
  echo "check 1b: design-pack data — diff touches a design input; snapshot pinned to base ${pin_base:0:9}"
  PACK_DATA_PIN=1 PACK_BASE_SHA="$pin_base" bash scripts/ci/design-pack.sh --data || return $?
  DESIGN_BUILT=1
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

# ── route ──────────────────────────────────────────────────────────────────────────────────────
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
  echo "REFUSED check 1b: the design pack's data checks failed (see above)"
  exit 1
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
BRANCH_MIGS="$(git diff --name-only --diff-filter=A "$MB".."$HEAD" -- migrations \
  | sed -nE 's#^migrations/([0-9]{4})_.*#\1#p' | sort -u)"
MAIN_MIGS="$(git diff --name-only --diff-filter=A "$MB".."$BASE" -- migrations \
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
# The migration checks are pure git and run before the ~10-minute design-pack build.
refuse_now

# ── 1b. the design-pack data list — only for a design-touching diff, pinned to the base ──────
if ! check_design_data; then
  echo "REFUSED check 1b: the design pack's data checks failed (see above)"
  exit 1
fi

CHANGED="$(git diff --name-only "$BASE...$HEAD")"
# The diff's Rust surface (#1762): skip check 2b only when EVERY changed path is CI config, a
# script, documentation or an acceptance manifest. Acceptance manifests are declarative Python/
# verifier data (affected.py maps them to no package; no crate reads acceptance/), so counting
# them as Rust surface made a docs+manifest diff compile and demand the test Postgres it does
# not need. Any other path — crates, apps, seed, migrations, fixtures, a root manifest, the image
# inputs — can change a Rust test's behaviour and keeps today's refusal. The local gate must not
# demand the workspace suite the owner's 2026-11-20 direction keeps off this host; CI's
# checks-shard still runs it.
RUST_SURFACE="$(git diff --name-only "$BASE...$HEAD" | \
  grep -Ev '^(\.github/|\.claude/|\.githooks/|scripts/|docs/|acceptance/)|\.md$' || true)"
[ -n "$CHANGED" ] || echo "check 0: empty diff vs $BASE — only the cheap checks run"

# CI parity (#3332): ci-public.yml and the remote gate runners compile with full debug info
# off; a caller-supplied value is preserved.
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"
export CARGO_PROFILE_TEST_DEBUG="${CARGO_PROFILE_TEST_DEBUG:-0}"
GUARD="${CARGO_GUARD:-$HOME/.claude/scripts/cargo-guard.py}"
if [ -x "$GUARD" ] && TARGET="$("$GUARD" --print-target 2>/dev/null)"; then
  CARGO_RUN=("$GUARD")
  export CARGO_TARGET_DIR="$TARGET"
  echo "route: cargo-guard; target $TARGET; debug profile: CARGO_PROFILE_DEV_DEBUG=$CARGO_PROFILE_DEV_DEBUG CARGO_PROFILE_TEST_DEBUG=$CARGO_PROFILE_TEST_DEBUG"
else
  CARGO_RUN=(cargo)
  COMMON="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null || true)"
  TARGET=""
  [ -n "$COMMON" ] && TARGET="$(dirname "$COMMON")/target/claude"
  [ -n "$TARGET" ] && export CARGO_TARGET_DIR="$TARGET"
  echo "route: plain cargo — cargo-guard NOT installed; compiling checks will refuse; debug profile: CARGO_PROFILE_DEV_DEBUG=$CARGO_PROFILE_DEV_DEBUG CARGO_PROFILE_TEST_DEBUG=$CARGO_PROFILE_TEST_DEBUG"
fi
[ -n "$TARGET" ] && [ ! -d "$TARGET" ] && echo "COLD: $TARGET does not exist; the first compile may exceed 5 minutes"

# Bound the machine-wide slot wait and make an exhausted queue an outcome, not a red gate (#2032).
# `cargo-guard` waits CARGO_GUARD_TIMEOUT seconds (default 3600) and dies with exit 1, the same
# code a compile failure can use -- so the log line, not the status, is the discriminator.
# The local build slots themselves are owned by the out-of-repo cargo-guard.py
# (~/.claude/scripts/cargo-guard.py on m4): its slot acquisition/wait loop is not in this
# repository, so the FIFO queue (scripts/ci/gate-queue.sh) is integrated into the remote host
# lock in gate-remote-runner.sh rather than here; moving the local slots onto gate-queue.sh
# requires changing cargo-guard.py (#3332).
export CARGO_GUARD_TIMEOUT="${CARGO_GUARD_TIMEOUT:-600}"

# ── 5. the cheap invariants — FIRST, so a static failure refuses before the compile ─────────
run_named "check 5: cargo fmt" cargo fmt --all -- --check
run_named "check 5: cargo metadata --locked" bash -c 'cargo metadata --locked --format-version 1 >/dev/null'
run_named "check 5: migration ledger" python3 scripts/check-migration-ledger.py --check

# #3332: the self-contained static checks run as one bounded-parallel batch (run_check5_parallel
# above); output is replayed in list order after the batch drains. Checks that touch the checkout
# or share a TMPDIR (skills, guard fixtures, the evidence ratchet, claims/reauthor, queue
# mechanism tests) stay serial below.
check5_specs=()
# The CI speed budgets and platform evidence (#2097): the same ledger and gate-text check the
# full gate runs, so a stale or unmeasured row cannot ride into a PR. Skipped in a fixture or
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
if [ -f scripts/ci/tests/ci_aggregate.sh ]; then
  check5_specs+=("CI aggregate|bash scripts/ci/tests/ci_aggregate.sh")
fi
if [ -f scripts/ci/tests/ci_report.sh ]; then
  check5_specs+=("CI report producer|bash scripts/ci/tests/ci_report.sh")
fi
check5_specs+=("signoff|bash scripts/ci/check-signoff.sh $(printf '%q' "$BASE") $(printf '%q' "$HEAD")")
check5_specs+=("signoff (fixtures)|bash scripts/ci/tests/signoff.sh")
check5_specs+=("git diff --check|git diff --check $(printf '%q' "$BASE...$HEAD")")
# #3584: check-docs reads the generated docs index, which only check 1b's design-pack build
# makes valid for this commit. Without a design input the index belongs to whatever build last
# ran in this checkout (the shared m1 gate host) or to the bootstrap snapshot; skip it by name,
# as CI skips design-data for the same predicate.
if [ "${DESIGN_BUILT:-0}" = 1 ]; then
  check5_specs+=("check-docs|node docs/design/scripts/check-docs.cjs")
else
  echo "check 5: check-docs — skipped (no design input; the generated docs index is built by check 1b's design pack)"
fi
# Offline parity with the full gate / host PR gate: private-reference scan and the static
# registry invariants. Both are offline; neither touches GitHub. Guarded for the sandbox
# fixtures that do not carry them.
if [ -f scripts/ci/no-private-refs.sh ]; then
  check5_specs+=("no private references|bash scripts/ci/no-private-refs.sh")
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
# Offline parity with the full gate / host PR gate: the evidence ratchet against BASE where the
# refs carry the record. Offline; never touches GitHub. Guarded for the sandbox fixtures that
# do not carry it.
if [ -f scripts/check-evidence-ratchet.py ] && [ -f docs/design/data/standards.js ]; then
  RATCHET_BASE="$BASE"
  if ! git cat-file -e "$BASE:docs/design/data/standards.js" 2>/dev/null \
     && git cat-file -e "refs/heads/design-pack-live:docs/design/data/standards.js" 2>/dev/null; then
    # CI parity (#2414, ci-public.yml evidence-ratchet): the base commit carries no committed
    # scorecard, so rebuild it from BASE source with the snapshot installed in check 1b. A
    # snapshot-only data change is therefore not charged as this PR's artefact growth; a
    # source/template change that raises the gap still differs from BASE.
    rb_tmp="$(mktemp -d "${TMPDIR:-/tmp}/ratchet-base.XXXXXX")"
    rb_wt="$rb_tmp/wt"
    rb_ok=0
    if git worktree add --detach "$rb_wt" "$BASE" >/dev/null 2>&1 \
       && cp -R docs/design/data/. "$rb_wt/docs/design/data/" \
       && mkdir -p "$rb_wt/docs/design/docs" \
       && cp -R docs/design/docs/. "$rb_wt/docs/design/docs/" \
       && git -C "$rb_wt" checkout -- docs/design/data/actions.json docs/design/data/issues.json; then
      if (cd "$rb_wt" && PACK_CARRY_REGISTER=1 docs/design/scripts/publish-standards.sh >/dev/null); then
        rb_ok=1
      else
        # The base generator may not read a record state the current snapshot carries
        # (measured 2026-12-20: five draft projects in the undated tranche 17 crashed
        # the base generate-standards on scheduled phases). Rebuild the base scorecard
        # with HEAD's generate-standards.py over the base source so both sides are
        # measured on one snapshot; a real growth check still compares the trees.
        echo "check 5: base source cannot generate the scorecard from the current snapshot; retrying with HEAD's generate-standards.py over base source" >&2
        rm -f "$rb_wt/docs/design/data/standards.js"
        cp -R docs/design/data/. "$rb_wt/docs/design/data/" 2>/dev/null || true
        git -C "$rb_wt" checkout -- docs/design/data/actions.json docs/design/data/issues.json 2>/dev/null || true
        if cp scripts/generate-standards.py "$rb_wt/scripts/generate-standards.py" \
           && (cd "$rb_wt" && PACK_CARRY_REGISTER=1 docs/design/scripts/publish-standards.sh >/dev/null); then
          rb_ok=1
        fi
      fi
    fi
    if [ "$rb_ok" = 1 ] \
       && git -C "$rb_wt" add -f docs/design/data/standards.js \
       && git -C "$rb_wt" -c user.name="evidence ratchet base" \
            -c user.email="ratchet-base@nonagenticai.invalid" \
            commit -q --no-verify -s -m "evidence ratchet base: scorecard from base source and current snapshot"; then
      RATCHET_BASE="$(git -C "$rb_wt" rev-parse HEAD)"
    else
      echo "check 5: evidence ratchet base rebuild failed" >&2
      failed=1; record_failure "check 5: evidence ratchet base rebuild"
    fi
    git worktree remove --force "$rb_wt" >/dev/null 2>&1 || true
    rm -rf "$rb_tmp"
  fi
  if git cat-file -e "$RATCHET_BASE:docs/design/data/standards.js" 2>/dev/null; then
    run_named "check 5: evidence ratchet" python3 scripts/check-evidence-ratchet.py --base "$RATCHET_BASE"
  else
    echo "check 5: evidence ratchet — skipped (no standards record at $BASE or refs/heads/design-pack-live)"
  fi
elif [ -f scripts/check-evidence-ratchet.py ]; then
  echo "check 5: evidence ratchet — skipped (no built docs/design/data/standards.js)"
fi
# The claim ledger: a delivered status exists only on a PROVEN row. The check is diff-scoped so
# an unrelated diff pays nothing; a diff that moves a claim source or the ledger runs it.
if printf '%s\n' "$CHANGED" | grep -Eq '^(scripts/verify-claims\.py|scripts/build-coverage\.py|docs/evidence/claims\.json|docs/design/scripts/check-coverage\.cjs|docs/design/v2\.js|scripts/claims/action-residuals\.(py|json)|scripts/claims/write-bindings\.json|scripts/claims/generate-write-bindings\.py|scripts/ci/tests/test_action_residuals\.py|scripts/claims/remediation-map\.json|scripts/ci/check-claims-feed\.py|scripts/ci/tests/test_claims_feed\.py|docs/design/data/coverage\.json|docs/design/data/coverage\.js)$'; then
  run_named "check 5: claims ledger" python3 -I scripts/verify-claims.py --check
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
if printf '%s\n' "$CHANGED" | grep -Eq '^(scripts/reauthor-outputs\.py|scripts/decide-gates\.py|scripts/publish-reauth\.py|seed/reauthor-owners\.json|scripts/ci/tests/test_reauthor_outputs\.py|scripts/ci/tests/test_decide_gates\.py|scripts/ci/tests/test_publish_reauth\.py)$'; then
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

# ── 1e. test services: provision ephemeral PostgreSQL 19 + Redis or refuse before any compile ──
# The affected checks need the test services only when they will actually run tests: check 2
# (a changed constant matched a test) or check 2b (the diff has a Rust surface and the affected
# closure names packages). Resolve that need NOW, before clippy/served-spec-lock compile, so a
# missing runtime refuses with a named actionable message and starts no compile (GATELOCAL.3).
# A caller-supplied TEST_DATABASE_URL is used unchanged and starts no service (GATELOCAL.2).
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

# Check 2's selection is resolved once here, before any service start, so the S3 wire decision
# inspects the exact targets check 2 will run (the narrowed const_test_specs route, or its
# affected.sh --files fallback); check 2 reuses these values and prints the same refusal names.
CHECK2_MODE="none"
CHECK2_SPECS=""
CHECK2_PKGS=""
CHECK2_FAIL=""
if [ -n "$CONST_MATCHES" ]; then
  if CHECK2_SPECS="$(const_test_specs $(printf '%s' "$CONST_MATCHES" | tr '\n' ' '))" && [ -n "$CHECK2_SPECS" ]; then
    CHECK2_PKGS="$(printf '%s\n' "$CHECK2_SPECS" | cut -f1 | sort -u | tr '\n' ' ' | sed 's/ $//')"
    CHECK2_MODE="narrowed"
  else
    CHECK2_SPECS=""
    CHECK2_MODE="fallback"
    if ! CHECK2_PKGS="$(bash scripts/ci/affected.sh --files "$(printf '%s' "$CONST_MATCHES" | tr '\n' ' ')")"; then
      CHECK2_FAIL="closure"
      CHECK2_PKGS=""
    elif [ -z "$CHECK2_PKGS" ]; then
      CHECK2_FAIL="unmapped"
    fi
  fi
fi

NEED_TEST_SERVICES=0
if [ -n "$CONST_MATCHES" ] || { [ -n "$RUST_SURFACE" ] && [ -n "$TEST_PKGS" ]; }; then
  NEED_TEST_SERVICES=1
fi
if [ "$NEED_TEST_SERVICES" = 1 ]; then
  REFUSE_CHECK_NAME="check 2b"
  REFUSE_FAILURE="check 2b: affected tests (no service runtime)"
  S3_REFUSE_FAILURE="check 2b: affected tests (no S3 endpoint)"
  if [ -z "$TEST_PKGS" ] && [ -n "$CONST_MATCHES" ]; then
    REFUSE_CHECK_NAME="check 2"
    REFUSE_FAILURE="check 2: changed-constant tests (no service runtime)"
    S3_REFUSE_FAILURE="check 2: changed-constant tests (no S3 endpoint)"
  fi
  NEED_SERVICES_PG=0
  NEED_SERVICES_REDIS=0
  NEED_SERVICES_PRIVATE_REDIS=0
  [ -n "${TEST_DATABASE_URL:-}" ] || NEED_SERVICES_PG=1
  [ -n "${REDIS_URL:-}" ] || NEED_SERVICES_REDIS=1
  # The S3 wire tests (#1744) refuse the in-memory backend. Decide from the exact selection
  # check 2 (narrowed or fallback) and check 2b will run, through the shared CI predicate.
  SELECTION_LINES=""
  if [ -n "$CONST_MATCHES" ]; then
    if [ "$CHECK2_MODE" = "narrowed" ]; then
      while IFS=$'\t' read -r p kind t; do
        [ -n "$p" ] || continue
        case "$kind" in
          lib|bin) ;;
          test) SELECTION_LINES="${SELECTION_LINES}-p $p --test $t"$'\n' ;;
          *) SELECTION_LINES="${SELECTION_LINES}-p $p"$'\n' ;;
        esac
      done <<< "$CHECK2_SPECS"
    elif [ -n "$CHECK2_PKGS" ]; then
      for p in $CHECK2_PKGS; do SELECTION_LINES="${SELECTION_LINES}-p $p"$'\n'; done
    fi
  fi
  if [ -n "$RUST_SURFACE" ] && [ -n "$TEST_PKGS" ]; then
    for p in $TEST_PKGS; do SELECTION_LINES="${SELECTION_LINES}-p $p"$'\n'; done
  fi
  SELECTION_NEEDS_S3=0
  if [ -n "$SELECTION_LINES" ]; then
    s3_pred_rc=0
    printf '%s' "$SELECTION_LINES" | selection_needs_s3 || s3_pred_rc=$?
    case "$s3_pred_rc" in
      0) SELECTION_NEEDS_S3=1 ;;
      1) SELECTION_NEEDS_S3=0 ;;
      *)
        echo "REFUSED $REFUSE_CHECK_NAME: cannot decide whether the selected tests include the S3 wire proof (scripts/ci/shard_s3_profile.py failed)"
        failed=1; record_failure "$S3_REFUSE_FAILURE"
        refuse_now
        ;;
    esac
  fi
  NEED_SERVICES_S3=0
  if [ "$SELECTION_NEEDS_S3" = 1 ] && [ -z "${CONVEYOR_S3_ENDPOINT:-}" ]; then
    NEED_SERVICES_S3=1
  fi
  # A caller-supplied endpoint must be complete (the wire tests read all four CONVEYOR_S3_*
  # variables) and never run beside an inherited in-memory backend choice.
  if [ "$SELECTION_NEEDS_S3" = 1 ] && [ -n "${CONVEYOR_S3_ENDPOINT:-}" ]; then
    s3_caller_missing=""
    if [ "$GATE_SERVICES_LIB" = 1 ] && command -v gate_services_s3_caller_missing >/dev/null 2>&1; then
      s3_caller_missing="$(gate_services_s3_caller_missing)"
    else
      [ -n "${CONVEYOR_S3_ACCESS_KEY:-}" ] || s3_caller_missing="$s3_caller_missing CONVEYOR_S3_ACCESS_KEY"
      [ -n "${CONVEYOR_S3_SECRET_KEY:-}" ] || s3_caller_missing="$s3_caller_missing CONVEYOR_S3_SECRET_KEY"
      [ -n "${CONVEYOR_S3_BUCKET:-}" ] || s3_caller_missing="$s3_caller_missing CONVEYOR_S3_BUCKET"
      s3_caller_missing="${s3_caller_missing# }"
    fi
    if [ -n "$s3_caller_missing" ]; then
      echo "REFUSED $REFUSE_CHECK_NAME: caller-supplied CONVEYOR_S3_ENDPOINT=${CONVEYOR_S3_ENDPOINT} is incomplete: the selected targets include the S3 wire proof, which needs CONVEYOR_S3_ACCESS_KEY, CONVEYOR_S3_SECRET_KEY and CONVEYOR_S3_BUCKET; missing: $s3_caller_missing"
      failed=1; record_failure "$S3_REFUSE_FAILURE"
      refuse_now
    fi
    unset CONVEYOR_S3_BACKEND || true
  fi
  # The FLUSHALL rehearsal needs its own Redis (#3332). Provision it beside a provisioned shared
  # Redis unless the caller already named one, matching gate.sh's TEST_REDIS_PRIVATE_URL.
  if [ "$NEED_SERVICES_REDIS" = 1 ] && [ -z "${TEST_REDIS_PRIVATE_URL:-}" ]; then
    NEED_SERVICES_PRIVATE_REDIS=1
  fi
  if [ "$NEED_SERVICES_PG" = 0 ] && [ "$NEED_SERVICES_REDIS" = 0 ] && [ "$NEED_SERVICES_S3" = 0 ]; then
    echo "test services: using caller-supplied TEST_DATABASE_URL and REDIS_URL unchanged (no services started)"
  else
    if [ "$NEED_SERVICES_PG" = 0 ] && [ "$NEED_SERVICES_REDIS" = 0 ]; then
      echo "test services: using caller-supplied TEST_DATABASE_URL and REDIS_URL unchanged; provisioning the S3 wire endpoint"
    else
      if [ "$NEED_SERVICES_PG" = 0 ]; then
        echo "test services: using caller-supplied TEST_DATABASE_URL unchanged; provisioning Redis"
      elif [ "$NEED_SERVICES_REDIS" = 0 ]; then
        echo "test services: using caller-supplied REDIS_URL unchanged; provisioning PostgreSQL 19"
      fi
      SERVICE_RUNTIME=""
      if [ "$GATE_SERVICES_LIB" != 1 ]; then
        SERVICE_ERROR="no test-service provider (scripts/ci/gate-services.sh is missing) and no service runtime available: Docker daemon or native PostgreSQL 19 + redis-server; set TEST_DATABASE_URL and REDIS_URL to already-running services"
      elif ! SERVICE_RUNTIME="$(gate_services_detect_runtime "$NEED_SERVICES_PG" "$NEED_SERVICES_REDIS")"; then
        SERVICE_ERROR="$(gate_services_runtime_error "$NEED_SERVICES_PG" "$NEED_SERVICES_REDIS")"
      else
        SERVICE_ERROR=""
      fi
      if [ -n "$SERVICE_ERROR" ]; then
        echo "REFUSED $REFUSE_CHECK_NAME: the affected tests need the test services, but $SERVICE_ERROR"
        failed=1; record_failure "$REFUSE_FAILURE"
        refuse_now
      fi
      if [ "$NEED_SERVICES_PG" = 1 ] && [ "$NEED_SERVICES_REDIS" = 1 ]; then
        echo "==> starting ephemeral PostgreSQL 19 and Redis on private random local ports ($SERVICE_RUNTIME)"
      elif [ "$NEED_SERVICES_PG" = 1 ]; then
        echo "==> starting ephemeral PostgreSQL 19 on a private random local port ($SERVICE_RUNTIME)"
      else
        echo "==> starting ephemeral Redis on a private random local port ($SERVICE_RUNTIME)"
      fi
      if ! gate_services_start "$SERVICE_RUNTIME" "$NEED_SERVICES_PG" "$NEED_SERVICES_REDIS" "$NEED_SERVICES_PRIVATE_REDIS"; then
        echo "REFUSED $REFUSE_CHECK_NAME: failed to start ephemeral PostgreSQL 19/Redis ($SERVICE_RUNTIME); set TEST_DATABASE_URL and REDIS_URL to already-running services"
        failed=1; record_failure "$REFUSE_FAILURE"
        gate_services_cleanup
        refuse_now
      fi
      if [ "$NEED_SERVICES_PG" = 1 ]; then
        export TEST_DATABASE_URL="postgres://postgres:postgres@127.0.0.1:${GATE_SERVICES_PG_PORT}/postgres"
      fi
      if [ "$NEED_SERVICES_REDIS" = 1 ]; then
        export REDIS_URL="redis://127.0.0.1:${GATE_SERVICES_REDIS_PORT}/"
        if [ "$NEED_SERVICES_PRIVATE_REDIS" = 1 ]; then
          export TEST_REDIS_PRIVATE_URL="redis://127.0.0.1:${GATE_SERVICES_PRIVATE_REDIS_PORT}/"
        fi
      fi
      echo "    TEST_DATABASE_URL=$TEST_DATABASE_URL"
      echo "    REDIS_URL=${REDIS_URL:-}"
      echo "    TEST_REDIS_PRIVATE_URL=${TEST_REDIS_PRIVATE_URL:-}"
    fi
    if [ "$NEED_SERVICES_S3" = 1 ]; then
      S3_ERROR=""
      if [ "$GATE_SERVICES_LIB" != 1 ] || ! command -v gate_services_start_s3 >/dev/null 2>&1; then
        S3_ERROR="no S3 service provider (scripts/ci/gate-services.sh is missing) and CONVEYOR_S3_ENDPOINT is unset; set CONVEYOR_S3_ENDPOINT, CONVEYOR_S3_ACCESS_KEY, CONVEYOR_S3_SECRET_KEY and CONVEYOR_S3_BUCKET, or start Docker"
      elif ! gate_services_start_s3; then
        S3_ERROR="could not start the RustFS S3-compatible endpoint (Docker/RustFS unavailable); set CONVEYOR_S3_ENDPOINT, CONVEYOR_S3_ACCESS_KEY, CONVEYOR_S3_SECRET_KEY and CONVEYOR_S3_BUCKET to an already-running endpoint"
      fi
      if [ -n "$S3_ERROR" ]; then
        echo "REFUSED $REFUSE_CHECK_NAME: the affected tests need an S3-compatible endpoint (the selected targets include the real S3 wire proof), but $S3_ERROR"
        failed=1; record_failure "$S3_REFUSE_FAILURE"
        if [ "$GATE_SERVICES_LIB" = 1 ]; then gate_services_cleanup; fi
        refuse_now
      fi
      echo "    CONVEYOR_S3_ENDPOINT=$CONVEYOR_S3_ENDPOINT"
      echo "    CONVEYOR_S3_BUCKET=${CONVEYOR_S3_BUCKET:-}"
    elif [ "$SELECTION_NEEDS_S3" = 1 ]; then
      echo "test services: using caller-supplied CONVEYOR_S3_ENDPOINT=${CONVEYOR_S3_ENDPOINT} unchanged (no S3 service started)"
    fi
  fi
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

# ── 0b. invalidate the crates whose SOURCES this diff changes ────────────────────────────────
# Touching EVERY clippy-scope package would rebuild the workspace even on a scripts-only diff
# (measured 29 packages / 29.5 min, audit 2026-11-29). Touching only the changed sources is
# sufficient: cargo rebuilds every dependent itself once a dependency's mtime moves (#1033).
TOUCH_FILES="$(git diff --name-only "$BASE...$HEAD" -- '*.rs' 'Cargo.toml' 'Cargo.lock')"
if [ -n "$TOUCH_FILES" ]; then
  if ! TOUCH_PKGS="$(bash scripts/ci/affected.sh --files "$(printf '%s' "$TOUCH_FILES" | tr '\n' ' ')")"; then
    echo "REFUSED check 0b: scripts/ci/affected.sh failed to map the changed sources"
    failed=1; record_failure "check 0b: affected closure"
    TOUCH_PKGS=""
  fi
  if [ -n "${TOUCH_PKGS:-}" ]; then
    echo "check 0b: invalidated $(invalidate_packages $TOUCH_PKGS) root file(s) for $TOUCH_PKGS"
  fi
fi
refuse_now

run_guarded() {
  log="$(mktemp "${TMPDIR:-/tmp}/gate-affected.XXXXXX")"
  if "${CARGO_RUN[@]}" "$@" >"$log" 2>&1; then
    tail -3 "$log"; rm -f "$log"; return 0
  fi
  cat "$log"
  if grep -q 'cargo-guard: no build slot freed within' "$log"; then
    echo "GATE BUSY: both build slots held; waited ${CARGO_GUARD_TIMEOUT}s" >&2
    rm -f "$log"
    exit 75
  fi
  parts="$(stale_parts < "$log")"
  crate="$(printf '%s\n' "$parts" | awk '{print $1}')"
  sym="$(printf '%s\n' "$parts" | awk '{print $2}')"
  # Capture this BEFORE any retry overwrites $log: a failed phantom retry must not hide the
  # missing-artifact shape that a later attempt would recover from.
  art="$(artifact_parts < "$log")"
  if [ -n "$crate" ] && [ -n "$sym" ] && ! git grep -qw -- "$sym"; then
    retry_pkgs="$(stale_retry_packages "$crate" < "$log" | tr '\n' ' ')"
    echo "STALE-ARTIFACT: '$sym' is absent from git grep; invalidating ${retry_pkgs% } and retrying once"
    invalidate_stale_packages $retry_pkgs
    if "${CARGO_RUN[@]}" "$@" >"$log" 2>&1; then
      echo "STALE-ARTIFACT: the retry passed"
      tail -3 "$log"; rm -f "$log"; return 0
    fi
    cat "$log"
  fi
  if [ -n "$art" ]; then
    retry_pkgs="$(stale_retry_packages "$art" < "$log" | tr '\n' ' ')"
    echo "STALE-ARTIFACT: a missing or foreign artifact for '$art'; invalidating ${retry_pkgs% } and retrying once"
    invalidate_stale_packages $retry_pkgs
    if "${CARGO_RUN[@]}" "$@" >"$log" 2>&1; then
      echo "STALE-ARTIFACT: the retry passed"
      tail -3 "$log"; rm -f "$log"; return 0
    fi
    cat "$log"
  fi
  rm -f "$log"; return 1
}

run_package_tests() {
  # The packages' tests (#1939). The queue's gate (MERGE_GATE_NEXTEST=1, checks-merge) builds
  # the WHOLE workspace so its dependency unification is the one rust-cache restores from
  # main's shards, and filters to these packages at run time; a `-p`-restricted build unifies
  # features differently and misses that cache (run 48173009988 recompiled the whole
  # dependency graph beside the cached one and filled the runner: 82 GB -> 58 MB). The local
  # gate leaves the variable unset and keeps the `-p` form.
  pkgs="$1"
  specs="${2:-}"
  if [ -n "$specs" ]; then
    # Check 2's narrowed route: only the matched test target(s), one cargo call per package
    # instead of `affected.sh`'s reverse-dependency closure (2026-12-20: an array-literal edit
    # selected 33 packages / ~3.5 h). Two calls in parallel never share a harness process: each
    # target still runs under --test-threads=1.
    if [ "${GATE_LOCAL_NEXTEST:-0}" = "1" ] && [ -n "${NEXTEST_BIN:-}" ] && [ -x "${NEXTEST_BIN}" ]; then
      # #1744: plain `cargo test` runs a whole test binary in ONE process, so process-global
      # state (the YouTube provider Once, env writes, the prover stub URL) leaks between tests
      # that CI runs isolated per process through nextest. On a host that opts into nextest the
      # narrowed route takes the same per-test isolation as check 2b; a `module` spec narrows
      # the run to that module's `<module>::*` test names instead of the whole package.
      rc=0
      while IFS=$'\t' read -r p kind t; do
        [ -n "$p" ] || continue
        args=(-p "$p")
        case "$kind" in
          lib) args+=(--lib) ;;
          test) args+=(--test "$t") ;;
          bin) args+=(--bin "$t") ;;
          module) args+=(-E "test(/^${t}::/)") ;;
          *) ;;
        esac
        echo "route: nextest run ${args[*]} --no-tests=fail --color never --locked"
        split_helper="${ROOT:-}/scripts/ci/gate-nextest-split.sh"
        if [ -f "$split_helper" ]; then
          split_rc=0
          bash "$split_helper" --nextest "$NEXTEST_BIN" \
            --partitions "${GATE_2B_PARTITIONS:-4}" --jobs "${GATE_2B_JOBS:-2}" \
            --timeout "${GATE_2B_TIMEOUT:-2400}" -- \
            "${args[@]}" --no-tests=fail --color never --locked || split_rc=$?
          if [ "$split_rc" -eq 124 ]; then
            echo "gate-affected: check 2 TIMEOUT (not a test verdict) after ${GATE_2B_TIMEOUT:-2400}s — rerun or raise GATE_2B_TIMEOUT"
          fi
          [ "$split_rc" -ne 0 ] && rc=1
        else
          if ! run_guarded nextest run "${args[@]}" --no-tests=fail --color never --locked; then rc=1; fi
        fi
      done <<< "$specs"
      return "$rc"
    fi
    rc=0
    while IFS=$'\t' read -r p kind t; do
      [ -n "$p" ] || continue
      args=(-p "$p")
      case "$kind" in
        lib) args+=(--lib) ;;
        test) args+=(--test "$t") ;;
        bin) args+=(--bin "$t") ;;
        *) args+=(--lib --tests) ;;
      esac
      echo "route: test ${args[*]} -- --test-threads=1"
      if ! run_guarded test "${args[@]}" -- --test-threads=1; then rc=1; fi
    done <<< "$specs"
    return "$rc"
  fi
  if [ "${MERGE_GATE_NEXTEST:-0}" = "1" ] && [ -n "${NEXTEST_BIN:-}" ] && [ -x "${NEXTEST_BIN}" ]; then
    filter=""
    for p in $pkgs; do
      [ -n "$filter" ] && filter="$filter + "
      filter="${filter}package($p)"
    done
    echo "route: nextest --workspace, filtered to $pkgs (the queue gate's cache-compatible build)"
    log="$(mktemp "${TMPDIR:-/tmp}/gate-affected-nextest.XXXXXX")"
    if "$NEXTEST_BIN" nextest run --workspace --no-tests=fail --color never --locked \
        -E "$filter" >"$log" 2>&1; then
      tail -3 "$log"; rm -f "$log"; return 0
    fi
    cat "$log"; rm -f "$log"; return 1
  fi
  # #1893: the per-crate integration tests are one binary per crate. Plain `cargo test` runs
  # every test in that binary inside ONE process, so process-global state from one module leaks
  # into the next; nextest keeps the per-test process isolation CI relies on (#1744). The gate
  # host opts in through GATE_LOCAL_NEXTEST once cargo-nextest is installed there.
  if [ "${GATE_LOCAL_NEXTEST:-0}" = "1" ] && [ -n "${NEXTEST_BIN:-}" ] && [ -x "${NEXTEST_BIN}" ]; then
    args=(); for p in $pkgs; do args+=(-p "$p"); done
    echo "route: nextest run -p $pkgs --no-tests=fail --color never --locked"
    # Split the local nextest run into bounded parallel partitions when the helper exists (exit 0
    # all pass, 1 test failure, 124 timeout). Missing helper keeps the single run_guarded call.
    split_helper="${ROOT:-}/scripts/ci/gate-nextest-split.sh"
    if [ -f "$split_helper" ]; then
      split_rc=0
      bash "$split_helper" --nextest "$NEXTEST_BIN" \
        --partitions "${GATE_2B_PARTITIONS:-4}" --jobs "${GATE_2B_JOBS:-2}" \
        --timeout "${GATE_2B_TIMEOUT:-2400}" -- \
        "${args[@]}" --no-tests=fail --color never --locked || split_rc=$?
      if [ "$split_rc" -eq 124 ]; then
        echo "gate-affected: check 2b TIMEOUT (not a test verdict) after ${GATE_2B_TIMEOUT:-2400}s — rerun or raise GATE_2B_TIMEOUT"
      fi
      return "$split_rc"
    fi
    run_guarded nextest run "${args[@]}" --no-tests=fail --color never --locked
    return $?
  fi
  args=(); for p in $pkgs; do args+=(-p "$p"); done
  echo "route: test -p $pkgs --lib --tests -- --test-threads=1"
  run_guarded test "${args[@]}" --lib --tests -- --test-threads=1
}

# ── 1c. the served-spec lock matches the document the built binary emits ─────────────────────
# CI's `checks-fast` job regenerates the lock from the built binary and fails when the committed
# file differs (#1396). Before this check a schema change passed the local gate and reded only in
# CI (the 2026-11-30 shape; #2164/#2173 and #2192/#2197 needed a local build). The same script and
# flags run on both sides — scripts/ci/served-spec-lock.sh is the one source.
# Runs BEFORE clippy: a stale lock on 2026-12-20 (#3149) was found after a 15m clippy sweep and
# then the script went on to run the 3h45m test suite; failing here refuses in minutes.
SPEC_SURFACE="$(git diff --name-only "$BASE...$HEAD" | spec_surface_of)"
if [ -n "$SPEC_SURFACE" ]; then
  echo "check 1c: served-spec lock — $(printf '%s' "$SPEC_SURFACE" | tr '\n' ' ')"
  if [ "${CARGO_RUN[0]}" != "$GUARD" ]; then
    echo "REFUSED check 1c: cargo-guard.py is required to build the lock writer; install it or use gate.sh"
    failed=1; record_failure "check 1c: served-spec lock (cargo-guard missing)"
  else
    run_check "check 1c: build conveyor-server" run_guarded build --locked -q -p conveyor-server --bin conveyor
    if [ "$CHECK_RC" -eq 0 ]; then
      run_check "check 1c: served-spec-lock" bash scripts/ci/served-spec-lock.sh --binary "$TARGET/debug/conveyor" --check
      if [ "$CHECK_RC" -ne 0 ]; then
        echo "check 1c: served-spec.lock.json is stale — the regenerated lock was written to $ROOT/served-spec.lock.json by scripts/ci/served-spec-lock.sh; commit it (or download the CI artifact) and re-run. Stopping before clippy and the test suite."
      fi
    fi
  fi
else
  echo "check 1c: skipped — the diff changes no served-spec source"
fi
refuse_now

# ── 1. clippy on the crates the diff affects ─────────────────────────────────────────────────
# A diff with no Rust surface compiles nothing (#2032): measured 2026-12-10, a `.claude/`-only
# lane selected 31 packages and spent 11+ minutes in clippy while holding one of the two slots.
# `scripts/ci/` is IGNORED for *selection* inside affected.py (#3332): a harness-only change
# no longer widens the closure to every package; it also never drags a compile when the diff
# changes no Rust, manifest or build input.
if [ -n "$RUST_SURFACE" ]; then
  if ! PKGS="$(bash scripts/ci/affected.sh --base "$BASE" --head "$HEAD")"; then
    echo "REFUSED check 1: scripts/ci/affected.sh failed to compute the diff closure"
    failed=1; record_failure "check 1: affected closure"
    PKGS=""
  fi
  if [ -n "$PKGS" ]; then
    if [ -x "$GUARD" ]; then
      args=(); for p in $PKGS; do args+=(-p "$p"); done
      echo "check 1: clippy -p $PKGS"
      run_check "check 1: clippy -p $PKGS" run_guarded clippy "${args[@]}" --all-targets --locked -- -D warnings
    else
      echo "REFUSED check 1: cargo-guard.py is required for a local compile; install it or use gate.sh"
      failed=1; record_failure "check 1: clippy (cargo-guard missing)"
    fi
  elif [ "$failed" -eq 0 ]; then
    echo "check 1: no Rust package is affected"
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
  MATCHES="$CONST_MATCHES"
  if [ -n "$MATCHES" ]; then
    echo "check 2: tests still carry an old value:"
    printf '%s\n' "$MATCHES" | sed 's/^/    /'
    if [ -z "${TEST_DATABASE_URL:-}" ]; then
      echo "REFUSED check 2: these tests need the test Postgres; set TEST_DATABASE_URL (gate.sh starts one)"
      failed=1; record_failure "check 2: changed-constant tests (no TEST_DATABASE_URL)"
    else
      # Resolved once before the 1e service decision (CHECK2_*), so the S3 wire decision saw the
      # exact selection this block runs. Prefer the matched files' own cargo targets (package +
      # test target), never the reverse-dependency closure; fall back to `affected.sh` only when
      # a file cannot be mapped, so an unmapped path can never silently run no check.
      CONST_SPECS=""
      PKGS=""
      if [ "$CHECK2_MODE" = "fallback" ]; then
        echo "check 2: could not map the matching tests to workspace targets; falling back to the affected closure" >&2
        if [ "$CHECK2_FAIL" = "closure" ]; then
          echo "REFUSED check 2: scripts/ci/affected.sh failed to map the matching tests to a package"
          failed=1; record_failure "check 2: affected closure"
        elif [ "$CHECK2_FAIL" = "unmapped" ]; then
          echo "REFUSED check 2: could not map the matching tests to a package"
          failed=1; record_failure "check 2: changed-constant tests (unmapped package)"
        fi
      fi
      if [ -n "$CHECK2_PKGS" ]; then
        CONST_SPECS="$CHECK2_SPECS"
        PKGS="$CHECK2_PKGS"
        echo "check 2: the matching tests' packages: $PKGS"
        run_check "check 2: changed-constant tests" run_package_tests "$PKGS" "$CONST_SPECS"
      fi
    fi
  else
    echo "check 2: no test still carries an old value"
  fi
else
  echo "check 2: no changed numeric constant"
fi
refuse_now

# ── 2b. the affected packages' own tests ─────────────────────────────────────────────────────
# Check 2 selects a test only when a removed `const` names it. The #1596 miss (measured at
# 1cb15b34e) changed a bare array literal in `crates/api/src/lib.rs` and a bare expectation in a
# test, so check 2 printed "no changed numeric constant" and the stale expectation reded first in
# CI's shard. `affected.sh`'s closure is the diff's real test surface — check 1 already
# clippy-scopes the same set — so its test targets run here, under check 2's TEST_DATABASE_URL
# bound. A diff with no Rust package (docs-only) runs no test target. Both 2 and 2b pass
# `--test-threads=1`, so the affected tests run serially instead of sharing one harness process:
# the local shard matches CI's per-test-process isolation (nextest) (#1744; test-side #1706).
if [ -n "$CHANGED" ]; then
  if [ "$test_closure_failed" -ne 0 ]; then
    if [ -z "$RUST_SURFACE" ]; then
      # No Rust source/manifest/build input changed, so check 2b is skipped by design and the
      # closure tool is not needed; CI's checks-shard covers the diff.
      echo "check 2b: skipped — the diff changes no Rust source, manifest, build input, migration or nextest config; CI's checks-shard runs the full suite"
    else
      echo "REFUSED check 2b: scripts/ci/affected.sh failed to compute the affected packages"
      failed=1; record_failure "check 2b: affected closure"
    fi
  elif [ -n "$TEST_PKGS" ]; then
    if [ -z "$RUST_SURFACE" ]; then
      echo "check 2b: skipped — the diff changes no Rust source, manifest, build input, migration or nextest config; CI's checks-shard runs the full suite"
    elif [ -z "${TEST_DATABASE_URL:-}" ]; then
      echo "REFUSED check 2b: the affected packages' tests need the test Postgres; set TEST_DATABASE_URL (gate.sh starts one)"
      failed=1; record_failure "check 2b: affected tests (no TEST_DATABASE_URL)"
    else
      echo "check 2b: $TEST_PKGS; disk free $(df -Pk / | awk 'NR==2 {printf "%.1f GB", $4/1048576}')"
      run_check "check 2b: affected tests" run_package_tests "$TEST_PKGS"
    fi
  elif [ "$failed" -eq 0 ]; then
    echo "check 2b: no Rust package is affected"
  fi
else
  echo "check 2b: skipped (empty diff)"
fi

# Check 2b is the last check; fail fast named refusal (migrations ran first, check 1c before clippy).
refuse_now

# ── 1a (end). origin/main may have advanced while the gate ran ────────────────────────────────
# A long gate (clippy + tests) can outlive a merge to main. Re-check the merge against the CURRENT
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
echo "gate-affected: OK — the PR may open ($((SECONDS - START))s)"
