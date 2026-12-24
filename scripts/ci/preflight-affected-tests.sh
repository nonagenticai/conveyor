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
#   4. provides the prerequisites the affected crate tests need, with ci-public's checks-shard
#      setup: ffmpeg/ffprobe (and CHROME_BIN) whenever conveyor-actions or conveyor-media is
#      affected, a RustFS S3-compatible endpoint with the conveyor-documents bucket plus the
#      private Redis URL whenever conveyor-actions is affected (owner decision D8: a missing
#      prerequisite hard-fails, never skips);
#   5. runs the affected packages' lib + tests through ONE pinned `cargo-nextest` invocation
#      (0.9.150, sha256-verified), at `--test-threads=PREFLIGHT_TEST_THREADS` (default 4, the
#      4-CPU GitHub-hosted runner), against TEST_DATABASE_URL, under a bounded, terminating
#      timeout. nextest runs each test in its own process, matching ci-public's checks-shard and
#      .config/nextest.toml's serial test groups; `cargo test --test-threads=4` threaded the
#      merged integration binary in one process, so process-global env vars and OnceCells in
#      sibling modules poisoned unrelated tests (run 51413026171: 29 env-caused failures).
#
# A timeout is reported with a distinct `TIMEOUT (not a compile/test verdict)` notice naming the
# timeout seconds, the timeout rc and the affected package count, and exits 124; a compile error
# or test failure exits with nextest's rc and never prints that notice (#3375). The default
# 7,200 s budget sits under preflight.yml's 150-minute job timeout: setup + fmt + clippy take
# ~17 min and a measured 35-package affected set ran 3,739 s of tests (run 51413026171).
#
# Environment overrides: PREFLIGHT_BASE (default origin/main), PREFLIGHT_HEAD (default HEAD),
# PREFLIGHT_TEST_TIMEOUT_SECONDS (default 7200), PREFLIGHT_TEST_THREADS (default 4),
# PREFLIGHT_NEXTEST_BIN (path to a cargo-nextest binary; default downloads the pinned 0.9.150).
set -euo pipefail

BASE="${PREFLIGHT_BASE:-origin/main}"
HEAD="${PREFLIGHT_HEAD:-HEAD}"
TIMEOUT_SECONDS="${PREFLIGHT_TEST_TIMEOUT_SECONDS:-7200}"
THREADS="${PREFLIGHT_TEST_THREADS:-4}"
NEXTEST_VERSION="0.9.150"
NEXTEST_LINUX_SHA256="b0959bc64232974224cf9fb22c915845398c0e8668fa7831eb5b43fb1eef781f"
RUSTFS_IMAGE="${RUSTFS_IMAGE:-mirror.gcr.io/rustfs/rustfs:1.1.0}"
PRIVATE_REDIS_IMAGE="${REDIS_IMAGE:-mirror.gcr.io/library/redis:8.10.1-alpine}"

# CI parity with ci-public.yml: no debug info in dev/test builds (smaller links, less disk).
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"
export CARGO_PROFILE_TEST_DEBUG="${CARGO_PROFILE_TEST_DEBUG:-0}"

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
  echo "preflight-affected-tests: docs/scripts-only diff (${count} file(s)); skipping tests"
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
  die "no GNU timeout on PATH; refusing to run the affected tests unbounded"
fi

pkgs=()
ARGS=()
# shellcheck disable=SC2086 # affected.sh prints a space-separated package list
for pkg in $PACKAGES; do
  pkgs+=("$pkg")
  ARGS+=(-p "$pkg")
done
COUNT="${#pkgs[@]}"
case "$COUNT" in
  ''|*[!0-9]*|0) die "affected.sh returned no package for: $PACKAGES" ;;
esac

package_affected() {
  local want
  for want in "$@"; do
    case " $PACKAGES " in
      *" $want "*) return 0 ;;
    esac
  done
  return 1
}

RUSTFS_CONTAINER=""
REDIS_PRIVATE_CONTAINER=""
cleanup_services() {
  local name
  for name in "$RUSTFS_CONTAINER" "$REDIS_PRIVATE_CONTAINER"; do
    if [ -n "$name" ]; then
      docker rm -f "$name" >/dev/null 2>&1 || true
    fi
  done
}
trap cleanup_services EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

docker_pull() {
  local image="$1"
  if [ -f scripts/ci/docker-pull-retry.sh ]; then
    bash scripts/ci/docker-pull-retry.sh "$image" >/dev/null \
      || die "docker pull $image failed; the affected tests need this service image"
  else
    docker pull "$image" >/dev/null \
      || die "docker pull $image failed; the affected tests need this service image"
  fi
}

# Owner decision 2026-12-17 D8: a missing prerequisite must hard-fail, never skip as a pass.
# conveyor-actions' browser/demo-film tests and conveyor-media's tests call ffmpeg/ffprobe; the
# runner image ships Chrome but not ffmpeg (ci-public's checks-shard installs it). Install it
# for either crate before the test invocation and export the runner's Chrome binary when present.
ensure_media_tools() {
  if ! package_affected conveyor-actions conveyor-media; then return 0; fi

  if [ -z "${CHROME_BIN:-}" ]; then
    local candidate
    for candidate in /opt/google/chrome/chrome /usr/bin/google-chrome /usr/bin/google-chrome-stable /usr/bin/chromium; do
      if [ -x "$candidate" ]; then
        export CHROME_BIN="$candidate"
        break
      fi
    done
  fi
  if [ -n "${CHROME_BIN:-}" ]; then
    echo "preflight-affected-tests: CHROME_BIN=${CHROME_BIN}"
  fi

  local tool missing="" installed=0
  for tool in ffmpeg ffprobe; do
    if ! command -v "$tool" >/dev/null 2>&1; then missing="$missing $tool"; fi
  done
  if [ -z "$missing" ]; then return 0; fi

  echo "preflight-affected-tests: installing missing media tools ($missing ) for the affected crate tests"
  if command -v apt-get >/dev/null 2>&1; then
    if [ -f scripts/ci/apt-install.sh ]; then
      if bash scripts/ci/apt-install.sh ffmpeg; then installed=1; fi
    else
      local prefix=""
      if [ "$(id -u)" -ne 0 ] && command -v sudo >/dev/null 2>&1; then prefix="sudo "; fi
      ${prefix}apt-get update -qq >/dev/null 2>&1 || true
      if ${prefix}env DEBIAN_FRONTEND=noninteractive apt-get install -y -qq ffmpeg >/dev/null 2>&1; then
        installed=1
      fi
    fi
  fi
  for tool in ffmpeg ffprobe; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      die "required media tool '$tool' is still missing after install (installed=${installed}); refusing to run the affected tests without their prerequisites"
    fi
  done
}

# conveyor-actions' s3_wire and tool_job_storage tests require a real S3-compatible endpoint and
# refuse the in-memory backend; its bus flush test uses TEST_REDIS_PRIVATE_URL or starts its own
# Docker Hub container. ci-public's checks-shard provides both per shard: RustFS with SSE-S3 on
# 127.0.0.1:9000 (bucket conveyor-documents) and a second Redis on 127.0.0.1:6380.
ensure_aux_services() {
  if ! package_affected conveyor-actions; then return 0; fi

  if [ -z "${CONVEYOR_S3_ENDPOINT:-}" ]; then
    command -v docker >/dev/null 2>&1 \
      || die "conveyor-actions is affected and CONVEYOR_S3_ENDPOINT is unset, but docker is unavailable; cannot provide the S3-compatible endpoint"
    command -v curl >/dev/null 2>&1 \
      || die "conveyor-actions is affected but curl is unavailable for the RustFS health check"
    docker_pull "$RUSTFS_IMAGE"
    local master_key
    master_key="$(python3 -I -c 'import base64; print(base64.b64encode(b"0123456789abcdef0123456789abcdef").decode())')"
    RUSTFS_CONTAINER="preflight-rustfs-$$"
    docker run -d --rm --name "$RUSTFS_CONTAINER" \
      -e RUSTFS_ACCESS_KEY=conveyor \
      -e RUSTFS_SECRET_KEY=conveyor-dev-secret \
      -e RUSTFS_SSE_S3_MASTER_KEY="$master_key" \
      -p 127.0.0.1:9000:9000 "$RUSTFS_IMAGE" >/dev/null \
      || die "could not start the RustFS S3-compatible endpoint"
    local healthy=0 i=0 aliased=0
    while [ "$i" -lt 120 ]; do
      if curl -fsS -o /dev/null http://127.0.0.1:9000/health; then healthy=1; break; fi
      i=$((i + 1))
      sleep 0.5
    done
    [ "$healthy" -eq 1 ] \
      || die "RustFS did not become healthy at http://127.0.0.1:9000/health"
    i=0
    while [ "$i" -lt 120 ]; do
      if docker exec "$RUSTFS_CONTAINER" rc alias set ci-proof http://127.0.0.1:9000 conveyor conveyor-dev-secret >/dev/null 2>&1; then
        aliased=1
        break
      fi
      i=$((i + 1))
      sleep 0.5
    done
    [ "$aliased" -eq 1 ] || die "RustFS rc alias could not be configured"
    docker exec "$RUSTFS_CONTAINER" rc bucket create ci-proof/conveyor-documents >/dev/null \
      || die "RustFS bucket conveyor-documents could not be created"
    export CONVEYOR_S3_ENDPOINT="http://127.0.0.1:9000"
    export CONVEYOR_S3_ACCESS_KEY="conveyor"
    export CONVEYOR_S3_SECRET_KEY="conveyor-dev-secret"
    export CONVEYOR_S3_BUCKET="conveyor-documents"
    unset CONVEYOR_S3_BACKEND || true
    echo "preflight-affected-tests: started RustFS S3-compatible endpoint at http://127.0.0.1:9000 (bucket conveyor-documents)"
  else
    echo "preflight-affected-tests: using caller-supplied CONVEYOR_S3_ENDPOINT"
  fi

  if [ -z "${TEST_REDIS_PRIVATE_URL:-}" ]; then
    command -v docker >/dev/null 2>&1 \
      || die "conveyor-actions is affected and TEST_REDIS_PRIVATE_URL is unset, but docker is unavailable; cannot provide the private Redis"
    docker_pull "$PRIVATE_REDIS_IMAGE"
    REDIS_PRIVATE_CONTAINER="preflight-redis-private-$$"
    docker run -d --rm --name "$REDIS_PRIVATE_CONTAINER" --shm-size=1g --tmpfs /data \
      -p 127.0.0.1:6380:6379 "$PRIVATE_REDIS_IMAGE" >/dev/null \
      || die "could not start the private Redis server"
    local ready=0 i=0
    while [ "$i" -lt 60 ]; do
      if docker exec "$REDIS_PRIVATE_CONTAINER" redis-cli ping >/dev/null 2>&1; then
        ready=1
        break
      fi
      i=$((i + 1))
      sleep 1
    done
    [ "$ready" -eq 1 ] || die "private Redis did not become ready on 127.0.0.1:6380"
    export TEST_REDIS_PRIVATE_URL="redis://127.0.0.1:6380/"
    echo "preflight-affected-tests: started private Redis at redis://127.0.0.1:6380/"
  else
    echo "preflight-affected-tests: using caller-supplied TEST_REDIS_PRIVATE_URL"
  fi
}

# Pin cargo-nextest exactly as ci-public's checks-build/checks-shard do (0.9.150, sha256-verified);
# a preflight never trusts an unpinned binary from PATH.
ensure_nextest() {
  if [ -n "${PREFLIGHT_NEXTEST_BIN:-}" ]; then
    [ -x "$PREFLIGHT_NEXTEST_BIN" ] \
      || die "PREFLIGHT_NEXTEST_BIN is not executable: $PREFLIGHT_NEXTEST_BIN"
    printf '%s' "$PREFLIGHT_NEXTEST_BIN"
    return 0
  fi
  local dir="${RUNNER_TEMP:-${TMPDIR:-/tmp}}/preflight-cargo-nextest-${NEXTEST_VERSION}"
  local bin="$dir/cargo-nextest"
  if [ ! -x "$bin" ]; then
    command -v curl >/dev/null 2>&1 || die "curl is required to download cargo-nextest ${NEXTEST_VERSION}"
    command -v sha256sum >/dev/null 2>&1 || die "sha256sum is required to verify cargo-nextest ${NEXTEST_VERSION}"
    command -v tar >/dev/null 2>&1 || die "tar is required to unpack cargo-nextest ${NEXTEST_VERSION}"
    mkdir -p "$dir"
    local tgz="$dir/nextest.tgz"
    curl -fsSL --proto '=https' --tlsv1.2 --retry 5 --retry-delay 5 --retry-all-errors --connect-timeout 20 \
      -o "$tgz" \
      "https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-${NEXTEST_VERSION}/cargo-nextest-${NEXTEST_VERSION}-x86_64-unknown-linux-gnu.tar.gz" \
      || die "could not download cargo-nextest ${NEXTEST_VERSION}"
    printf '%s  %s\n' "$NEXTEST_LINUX_SHA256" "$tgz" | sha256sum -c - >/dev/null \
      || die "cargo-nextest ${NEXTEST_VERSION} tarball failed its sha256 check"
    tar -xzf "$tgz" -C "$dir" cargo-nextest \
      || die "could not unpack cargo-nextest ${NEXTEST_VERSION}"
  fi
  printf '%s' "$bin"
}

timeout_notice() { # <split-bound>
  # A timeout is always reported with the same rc the script exits with (#3375): the timeout
  # utility can report 137 after --kill-after, but the script's timeout verdict is 124.
  printf 'preflight-affected-tests: TIMEOUT (not a compile/test verdict): affected tests exceeded %ss and were terminated (rc=124, affected_packages=%s, split_bound=%s)\n' \
    "$TIMEOUT_SECONDS" "$COUNT" "$1" >&2
}

echo "preflight-affected-tests: affected packages: $PACKAGES"

ensure_media_tools
ensure_aux_services
NEXTEST_BIN="$(ensure_nextest)"

START_SECONDS="$(date +%s)"
DEADLINE=$((START_SECONDS + TIMEOUT_SECONDS))
remaining_seconds() {
  local now r
  now="$(date +%s)"
  r=$((DEADLINE - now))
  if [ "$r" -lt 0 ]; then r=0; fi
  printf '%s' "$r"
}

echo "preflight-affected-tests: affected package count: $COUNT; parallel bound: single pinned nextest invocation, --test-threads=$THREADS (thread budget=$THREADS)"
echo "preflight-affected-tests: timeout ${TIMEOUT_SECONDS}s, --test-threads=${THREADS}, TEST_DATABASE_URL is set"
echo "preflight-affected-tests: nextest run --locked ${ARGS[*]} --lib --tests --test-threads=${THREADS}"

rem="$(remaining_seconds)"
if [ "$rem" -le 0 ]; then
  timeout_notice none
  exit 124
fi
rc=0
"$TIMEOUT_BIN" --signal=TERM --kill-after=30 "${rem}s" \
  "$NEXTEST_BIN" nextest run --locked --color never --no-tests=pass \
  --test-threads="$THREADS" "${ARGS[@]}" --lib --tests || rc=$?
if [ "$rc" -eq 124 ] || [ "$rc" -eq 137 ]; then
  timeout_notice none
  exit 124
fi
if [ "$rc" -ne 0 ]; then
  printf 'preflight-affected-tests: FAILED — nextest verdict: failed (rc=%s)\n' "$rc" >&2
fi
exit "$rc"
