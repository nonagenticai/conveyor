#!/usr/bin/env bash
# preflight-affected-tests.sh — diff-scoped Rust tests for preflight.yml after clippy.
#
# The reusable rust-preflight workflow runs fmt + clippy on every push to a work branch. With
# `test_after_lint: true` it starts Postgres 19 and Redis, exports TEST_DATABASE_URL/REDIS_URL,
# and invokes this script. The script:
#   1. diffs the branch against origin/main (fetching the base in a shallow GitHub checkout);
#   2. exits 0 fast without compiling when every changed path is docs, a script, workflow config
#      or an acceptance manifest — the same Rust-surface predicate as gate-affected.sh;
#   3. resolves the affected Cargo packages through scripts/ci/affected.sh;
#   4. runs `cargo test --locked --lib --tests` for those packages non-serially against
#      TEST_DATABASE_URL, under a bounded, terminating timeout. A selection above
#      PREFLIGHT_TEST_SPLIT_THRESHOLD is split round-robin into PREFLIGHT_TEST_PARALLEL
#      parallel shards, each under the remaining timeout budget, so a broad (workspace-sized)
#      selection completes inside the budget instead of dying at the 1200 s cap. The total
#      test-thread budget stays bounded by PREFLIGHT_TEST_THREADS: the shard count is capped at
#      THREADS and each shard gets max(1, floor(THREADS / SHARDS)) test threads, so the shards'
#      concurrent `--test-threads` values sum to at most THREADS.
#
# A timeout is reported with a distinct `TIMEOUT (not a compile/test verdict)` notice naming the
# timeout seconds, the timeout rc and the affected package count, and exits 124; a compile error
# or test failure exits with cargo's rc and never prints that notice (#3375).
#
# Environment overrides: PREFLIGHT_BASE (default origin/main), PREFLIGHT_HEAD (default HEAD),
# PREFLIGHT_TEST_TIMEOUT_SECONDS (default 1200), PREFLIGHT_TEST_THREADS (default 4),
# PREFLIGHT_TEST_SPLIT_THRESHOLD (default 8), PREFLIGHT_TEST_PARALLEL (default 4).
set -euo pipefail

BASE="${PREFLIGHT_BASE:-origin/main}"
HEAD="${PREFLIGHT_HEAD:-HEAD}"
TIMEOUT_SECONDS="${PREFLIGHT_TEST_TIMEOUT_SECONDS:-1200}"
THREADS="${PREFLIGHT_TEST_THREADS:-4}"
SPLIT_THRESHOLD="${PREFLIGHT_TEST_SPLIT_THRESHOLD:-8}"
PARALLEL="${PREFLIGHT_TEST_PARALLEL:-4}"

die() { printf 'preflight-affected-tests: %s\n' "$*" >&2; exit 2; }

case "$TIMEOUT_SECONDS" in
  ''|*[!0-9]*|0) die "PREFLIGHT_TEST_TIMEOUT_SECONDS must be a positive integer (got '$TIMEOUT_SECONDS')" ;;
esac
case "$THREADS" in
  ''|*[!0-9]*|0) die "PREFLIGHT_TEST_THREADS must be a positive integer (got '$THREADS')" ;;
esac
case "$SPLIT_THRESHOLD" in
  ''|*[!0-9]*) die "PREFLIGHT_TEST_SPLIT_THRESHOLD must be a non-negative integer (got '$SPLIT_THRESHOLD')" ;;
esac
case "$PARALLEL" in
  ''|*[!0-9]*|0) die "PREFLIGHT_TEST_PARALLEL must be a positive integer (got '$PARALLEL')" ;;
esac

ROOT="$(git rev-parse --show-toplevel 2>/dev/null)" || die "not inside a git checkout"
cd "$ROOT"

# GitHub's default checkout is shallow and carries no origin/main. Fetch main, and unshallow
# only when the merge-base is still missing (a local full clone takes none of these paths).
if ! git rev-parse --verify --quiet "$BASE" >/dev/null; then
  if [ "$BASE" = "origin/main" ]; then
    git fetch --quiet --no-tags origin "+refs/heads/main:refs/remotes/origin/main" >/dev/null 2>&1 || true
  fi
fi
if ! git rev-parse --verify --quiet "$BASE" >/dev/null && [ "$BASE" = "origin/main" ]; then
  if git rev-parse --verify --quiet "main" >/dev/null; then
    BASE="main"
  fi
fi
git rev-parse --verify --quiet "$BASE" >/dev/null \
  || die "base ref '$BASE' is not available (diff against origin/main is required)"
git rev-parse --verify --quiet "$HEAD" >/dev/null \
  || die "head ref '$HEAD' is not available"

if git merge-base "$BASE" "$HEAD" >/dev/null 2>&1; then
  RANGE="${BASE}...${HEAD}"
else
  if [ "$(git rev-parse --is-shallow-repository 2>/dev/null || echo false)" = "true" ]; then
    git fetch --quiet --no-tags --unshallow origin >/dev/null 2>&1 || true
  fi
  if git merge-base "$BASE" "$HEAD" >/dev/null 2>&1; then
    RANGE="${BASE}...${HEAD}"
  else
    RANGE="${BASE}..${HEAD}"
    printf 'preflight-affected-tests: WARNING: no merge-base for %s and %s; diffing %s\n' \
      "$BASE" "$HEAD" "$RANGE" >&2
  fi
fi

if ! CHANGED="$(git diff --name-only "$RANGE")"; then
  die "could not read the diff $RANGE"
fi
if [ -z "$CHANGED" ]; then
  echo "preflight-affected-tests: no changes vs $BASE; no Rust tests to run"
  exit 0
fi

# Same Rust-surface predicate as gate-affected.sh: docs, scripts, CI config, acceptance
# manifests and markdown never pay a compile or tests in preflight.
RUST_SURFACE="$(printf '%s\n' "$CHANGED" \
  | grep -Ev '^(\.github/|\.claude/|\.githooks/|scripts/|docs/|acceptance/)|\.md$' || true)"
if [ -z "$RUST_SURFACE" ]; then
  count="$(printf '%s\n' "$CHANGED" | wc -l | tr -d ' ')"
  echo "preflight-affected-tests: docs/scripts-only diff (${count} file(s)); skipping cargo tests"
  exit 0
fi

if [ -z "${TEST_DATABASE_URL:-}" ]; then
  die "TEST_DATABASE_URL is not set (rust-preflight starts Postgres 19 for test_after_lint)"
fi

if ! PACKAGES="$(bash scripts/ci/affected.sh --range "$RANGE")"; then
  die "scripts/ci/affected.sh failed to compute the affected packages for $RANGE"
fi
if [ -z "${PACKAGES// /}" ]; then
  echo "preflight-affected-tests: no Cargo package is affected by: $(printf '%s' "$RUST_SURFACE" | tr '\n' ' ')"
  exit 0
fi

TIMEOUT_BIN=""
if command -v timeout >/dev/null 2>&1; then
  TIMEOUT_BIN="timeout"
elif command -v gtimeout >/dev/null 2>&1; then
  TIMEOUT_BIN="gtimeout"
else
  die "no GNU timeout on PATH; refusing to run cargo tests unbounded"
fi

pkgs=()
# shellcheck disable=SC2086 # affected.sh prints a space-separated package list
for pkg in $PACKAGES; do
  pkgs+=("$pkg")
done
COUNT="${#pkgs[@]}"
case "$COUNT" in
  ''|*[!0-9]*|0) die "affected.sh returned no package for: $PACKAGES" ;;
esac

START_SECONDS="$(date +%s)"
DEADLINE=$((START_SECONDS + TIMEOUT_SECONDS))
remaining_seconds() {
  local now r
  now="$(date +%s)"
  r=$((DEADLINE - now))
  if [ "$r" -lt 0 ]; then r=0; fi
  printf '%s' "$r"
}

timeout_notice() { # <split-bound>
  # A timeout is always reported with the same rc the script exits with (#3375): the timeout
  # utility can report 137 after --kill-after, but the script's timeout verdict is 124.
  printf 'preflight-affected-tests: TIMEOUT (not a compile/test verdict): affected tests exceeded %ss and were terminated (rc=124, affected_packages=%s, split_bound=%s)\n' \
    "$TIMEOUT_SECONDS" "$COUNT" "$1" >&2
}

WORK_DIR=""
cleanup() {
  if [ -n "$WORK_DIR" ] && [ -d "$WORK_DIR" ]; then
    rm -rf "$WORK_DIR"
  fi
}
trap cleanup EXIT

echo "preflight-affected-tests: affected packages: $PACKAGES"

# conveyor-media's browser produce/record unit tests hard-fail when ffmpeg/ffprobe are absent
# (owner decision 2026-12-17 D8: a missing tool must not pass as a silent skip). The reusable
# preflight workflow starts Postgres/Redis but does not install media tools, while ci-public's
# checks-shard job does; install them here when conveyor-media is affected and they are missing,
# so the affected-test verdict is the tests' own verdict rather than a missing-tool precondition.
ensure_media_tools() {
  local pkg tool prefix=""
  local needs_media=0
  for pkg in $PACKAGES; do
    if [ "$pkg" = "conveyor-media" ]; then needs_media=1; fi
  done
  if [ "$needs_media" -ne 1 ]; then return 0; fi
  local missing=""
  for tool in ffmpeg ffprobe; do
    if ! command -v "$tool" >/dev/null 2>&1; then missing="$missing $tool"; fi
  done
  if [ -z "$missing" ]; then return 0; fi
  if command -v apt-get >/dev/null 2>&1; then
    if [ "$(id -u)" -ne 0 ] && command -v sudo >/dev/null 2>&1; then prefix="sudo "; fi
    echo "preflight-affected-tests: installing missing media tools ($missing ) for conveyor-media tests"
    ${prefix}apt-get update -qq >/dev/null 2>&1 || true
    ${prefix}env DEBIAN_FRONTEND=noninteractive apt-get install -y -qq ffmpeg >/dev/null 2>&1 || true
  fi
  for tool in ffmpeg ffprobe; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      echo "preflight-affected-tests: WARNING: $tool is still missing; conveyor-media tests will report the missing-tool precondition" >&2
    fi
  done
}
ensure_media_tools

if [ "$COUNT" -le "$SPLIT_THRESHOLD" ]; then
  echo "preflight-affected-tests: affected package count: $COUNT; split bound: none (threshold=$SPLIT_THRESHOLD, single cargo invocation, --test-threads=$THREADS)"
  args=()
  # shellcheck disable=SC2086 # affected.sh prints a space-separated package list
  for pkg in $PACKAGES; do
    args+=(-p "$pkg")
  done
  echo "preflight-affected-tests: timeout ${TIMEOUT_SECONDS}s, --test-threads=${THREADS}, TEST_DATABASE_URL is set"
  echo "preflight-affected-tests: cargo test --locked ${args[*]} --lib --tests -- --test-threads=${THREADS}"

  rem="$(remaining_seconds)"
  if [ "$rem" -le 0 ]; then
    timeout_notice none
    exit 124
  fi
  rc=0
  "$TIMEOUT_BIN" --signal=TERM --kill-after=30 "${rem}s" \
    cargo test --locked "${args[@]}" --lib --tests -- --test-threads="$THREADS" || rc=$?
  if [ "$rc" -eq 124 ] || [ "$rc" -eq 137 ]; then
    timeout_notice none
    exit 124
  fi
  if [ "$rc" -ne 0 ]; then
    printf 'preflight-affected-tests: FAILED — cargo test verdict: failed (rc=%s)\n' "$rc" >&2
  fi
  exit "$rc"
fi

# Broad selection: split round-robin into bounded parallel shards, each under the remaining
# timeout budget. Every shard still runs the full --lib --tests target set for its packages.
SHARDS="$PARALLEL"
if [ "$SHARDS" -gt "$COUNT" ]; then
  SHARDS="$COUNT"
fi
# Keep the total test-thread budget bounded by THREADS (default 4, the 4-CPU runner): cap the
# shard count at THREADS and give each shard max(1, floor(THREADS / SHARDS)) test threads.
# Floor (not ceil) guarantees SHARDS * SHARD_THREADS <= THREADS since SHARDS <= THREADS: e.g.
# the 4-shard / 4-thread default gives 1 thread per shard (4 total), not 4 per shard (16 total).
# The shards still run concurrently (the split/parallel behaviour that keeps a broad selection
# inside the 1200s cap), and the shared target dir still lets cargo compile each crate once.
if [ "$SHARDS" -gt "$THREADS" ]; then
  SHARDS="$THREADS"
fi
SHARD_THREADS=$((THREADS / SHARDS))
if [ "$SHARD_THREADS" -lt 1 ]; then
  SHARD_THREADS=1
fi

WORK_DIR="$(mktemp -d "${TMPDIR:-/tmp}/preflight-affected-tests.XXXXXX")"
i=0
while [ "$i" -lt "$SHARDS" ]; do
  : > "$WORK_DIR/shard.$i"
  i=$((i + 1))
done
i=0
# shellcheck disable=SC2086 # affected.sh prints a space-separated package list
for pkg in $PACKAGES; do
  s=$((i % SHARDS))
  printf '%s\n' "$pkg" >> "$WORK_DIR/shard.$s"
  i=$((i + 1))
done

echo "preflight-affected-tests: affected package count: $COUNT; split bound: $SHARDS parallel shards (threshold=$SPLIT_THRESHOLD, --test-threads=$SHARD_THREADS per shard, thread budget=$THREADS)"
echo "preflight-affected-tests: timeout ${TIMEOUT_SECONDS}s, TEST_DATABASE_URL is set"

pids=""
i=0
while [ "$i" -lt "$SHARDS" ]; do
  sargs=()
  while IFS= read -r pkg; do
    if [ -n "$pkg" ]; then
      sargs+=(-p "$pkg")
    fi
  done < "$WORK_DIR/shard.$i"
  rem="$(remaining_seconds)"
  if [ "$rem" -le 0 ]; then
    printf '%s\n' 124 > "$WORK_DIR/rc.$i"
  else
    echo "preflight-affected-tests: shard $((i + 1))/${SHARDS}: cargo test --locked ${sargs[*]} --lib --tests -- --test-threads=${SHARD_THREADS} (timeout ${rem}s)"
    (
      s_rc=0
      "$TIMEOUT_BIN" --signal=TERM --kill-after=30 "${rem}s" \
        cargo test --locked "${sargs[@]}" --lib --tests -- --test-threads="$SHARD_THREADS" || s_rc=$?
      printf '%s\n' "$s_rc" > "$WORK_DIR/rc.$i"
    ) &
    pids="$pids $!"
  fi
  i=$((i + 1))
done

for pid in $pids; do
  wait "$pid" 2>/dev/null || true
done

timed_out=0
first_rc=0
first_shard=""
i=0
while [ "$i" -lt "$SHARDS" ]; do
  s_rc="$(cat "$WORK_DIR/rc.$i" 2>/dev/null || printf '1')"
  if [ "$s_rc" -eq 124 ] || [ "$s_rc" -eq 137 ]; then
    timed_out=1
  elif [ "$s_rc" -ne 0 ] && [ "$first_rc" -eq 0 ]; then
    first_rc="$s_rc"
    first_shard=$((i + 1))
  fi
  i=$((i + 1))
done

if [ "$timed_out" -eq 1 ]; then
  timeout_notice "$SHARDS"
  exit 124
fi
if [ "$first_rc" -ne 0 ]; then
  printf 'preflight-affected-tests: FAILED — cargo test verdict: failed (rc=%s, shard=%s)\n' \
    "$first_rc" "$first_shard" >&2
  exit "$first_rc"
fi
exit 0
