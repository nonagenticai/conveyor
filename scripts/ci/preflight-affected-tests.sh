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
#      TEST_DATABASE_URL, under a bounded, terminating timeout.
#
# Environment overrides: PREFLIGHT_BASE (default origin/main), PREFLIGHT_HEAD (default HEAD),
# PREFLIGHT_TEST_TIMEOUT_SECONDS (default 3600), PREFLIGHT_TEST_THREADS (default 4).
set -euo pipefail

BASE="${PREFLIGHT_BASE:-origin/main}"
HEAD="${PREFLIGHT_HEAD:-HEAD}"
TIMEOUT_SECONDS="${PREFLIGHT_TEST_TIMEOUT_SECONDS:-3600}"
THREADS="${PREFLIGHT_TEST_THREADS:-4}"

die() { printf 'preflight-affected-tests: %s\n' "$*" >&2; exit 2; }

case "$TIMEOUT_SECONDS" in
  ''|*[!0-9]*|0) die "PREFLIGHT_TEST_TIMEOUT_SECONDS must be a positive integer (got '$TIMEOUT_SECONDS')" ;;
esac
case "$THREADS" in
  ''|*[!0-9]*|0) die "PREFLIGHT_TEST_THREADS must be a positive integer (got '$THREADS')" ;;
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

args=()
# shellcheck disable=SC2086 # affected.sh prints a space-separated package list
for pkg in $PACKAGES; do
  args+=(-p "$pkg")
done

echo "preflight-affected-tests: affected packages: $PACKAGES"
echo "preflight-affected-tests: timeout ${TIMEOUT_SECONDS}s, --test-threads=${THREADS}, TEST_DATABASE_URL is set"
echo "preflight-affected-tests: cargo test --locked ${args[*]} --lib --tests -- --test-threads=${THREADS}"

rc=0
"$TIMEOUT_BIN" --signal=TERM --kill-after=30 "${TIMEOUT_SECONDS}s" \
  cargo test --locked "${args[@]}" --lib --tests -- --test-threads="$THREADS" || rc=$?
if [ "$rc" -eq 124 ] || [ "$rc" -eq 137 ]; then
  printf 'preflight-affected-tests: FAILED — affected tests exceeded %ss and were terminated (rc=%s)\n' \
    "$TIMEOUT_SECONDS" "$rc" >&2
fi
exit "$rc"
