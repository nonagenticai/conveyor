#!/usr/bin/env bash
# The public local gate: the same checks the repository's CI runs.
#
#   bash scripts/ci/gate.sh
#   bash scripts/ci/gate.sh --print-route     # print the build route and exit
#   bash scripts/ci/gate.sh --native-services # PostgreSQL 19 + 2 Redis from the host, no Docker
#   bash scripts/ci/gate.sh --no-fetch        # design pack from local refs only
#   GATE_FULL_REMOTE=m1 bash scripts/ci/gate.sh   # run the full gate on m1 over tailnet
#
# Requires: the toolchain from rust-toolchain.toml, cargo-nextest, and Docker with a running
# daemon (or --native-services with host postgresql@19 and redis-server). The full suite's S3
# wire tests need a RustFS endpoint: started through Docker, or caller-supplied CONVEYOR_S3_*
# unchanged; --native-services accepts either a caller endpoint or Docker and refuses by name
# when neither is available. cargo-audit is optional
# and reported as skipped when absent; betterleaks is optional locally unless
# --native-services/--require-betterleaks requires 1.10.1.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

# Shared ephemeral-service provider (#3332). Sandboxes that copy gate.sh alone keep the legacy
# inline block below; a real tree always carries the helper beside this script.
GATE_SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
GATE_SERVICES_LIB=0
if [ -f "$GATE_SCRIPT_DIR/gate-services.sh" ]; then
  # shellcheck source=scripts/ci/gate-services.sh
  . "$GATE_SCRIPT_DIR/gate-services.sh"
  GATE_SERVICES_LIB=1
fi

PRINT_ROUTE=0
NATIVE_SERVICES=0
NO_FETCH=0
REQUIRE_BETTERLEAKS=0
for arg in "$@"; do
  case "$arg" in
    --print-route) PRINT_ROUTE=1 ;;
    --native-services) NATIVE_SERVICES=1; REQUIRE_BETTERLEAKS=1 ;;
    --no-fetch) NO_FETCH=1 ;;
    --require-betterleaks) REQUIRE_BETTERLEAKS=1 ;;
    -h|--help) sed -n '2,13p' "$0"; exit 0 ;;
    *) echo "gate: unknown argument: $arg" >&2; exit 2 ;;
  esac
done

# Opt-in remote route (m4 -> m1 over tailnet). --print-route, --native-services (the host side)
# and the host-side GATE_REMOTE_INNER sentinel always run locally.
if [ -z "${GATE_REMOTE_INNER:-}" ] && [ -n "${GATE_FULL_REMOTE:-}" ] \
   && [ "$PRINT_ROUTE" = 0 ] && [ "$NATIVE_SERVICES" = 0 ]; then
  exec bash "$(git rev-parse --show-toplevel)/scripts/ci/gate-remote-full.sh" --host "$GATE_FULL_REMOTE" "$@"
fi

need() {
  command -v "$1" >/dev/null 2>&1 || { echo "missing $1: $2" >&2; exit 1; }
}

# --- build route ----------------------------------------------------------------------
# A bare `cargo` gives every worktree its own multi-GB `target/` (48 GB measured on
# `.worktrees/issue-366`, 2026-11-18). The sanctioned local route is `cargo-guard.py`: one
# `<repo>/target/claude` per repository (derived from `--git-common-dir`, so every worktree
# and session shares it), a free-disk floor and bounded build slots. `--print-target` is the
# guard's own way for a repo script to find that target. Without the guard the gate still
# uses the same one and says so — it never silently builds a second cache.
GUARD="${CARGO_GUARD:-$HOME/.claude/scripts/cargo-guard.py}"
guarded=0
if [ -x "$GUARD" ] && TARGET="$("$GUARD" --print-target 2>/dev/null)"; then
  CARGO_RUN=("$GUARD")
  guarded=1
  ROUTE="cargo-guard (free-disk floor + build slots)"
elif common="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null)"; then
  TARGET="$(dirname "$common")/target/claude"
  CARGO_RUN=(cargo)
  ROUTE="plain cargo — cargo-guard NOT installed: no disk floor, no build slots"
else
  echo "cannot resolve the repository root; run this inside the git checkout" >&2
  exit 1
fi
export CARGO_TARGET_DIR="$TARGET"
# CI parity (#3332): ci-public.yml and the remote gate runners build with full debug info off;
# a caller-supplied value is preserved.
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"
export CARGO_PROFILE_TEST_DEBUG="${CARGO_PROFILE_TEST_DEBUG:-0}"
echo "==> build route: $ROUTE; target $TARGET; debug profile: CARGO_PROFILE_DEV_DEBUG=$CARGO_PROFILE_DEV_DEBUG CARGO_PROFILE_TEST_DEBUG=$CARGO_PROFILE_TEST_DEBUG"

if [ "$PRINT_ROUTE" = 1 ]; then
  exit 0
fi

# The slot wait is bounded, and an exhausted queue is an outcome rather than a red gate (#2032).
# `cargo-guard` serialises compiles machine-wide on two slots and waits CARGO_GUARD_TIMEOUT
# seconds -- default 3600 -- before dying with exit 1, indistinguishable from a compile failure.
# Measured over 72 conveyor sessions: 289 of those waits died on the timeout in 18 sessions.
export CARGO_GUARD_TIMEOUT="${CARGO_GUARD_TIMEOUT:-600}"

guard_run() {
  local log
  log="$(mktemp "${TMPDIR:-/tmp}/gate.XXXXXX")"
  if "${CARGO_RUN[@]}" "$@" >"$log" 2>&1; then
    tail -3 "$log"; rm -f "$log"; return 0
  fi
  cat "$log"
  if grep -q 'cargo-guard: no build slot freed within' "$log"; then
    echo "GATE BUSY: both build slots held; waited ${CARGO_GUARD_TIMEOUT}s" >&2
    rm -f "$log"
    exit 75
  fi
  rm -f "$log"; return 1
}

# The design pack first: the cheapest checks, and the same list CI's design-pack job runs —
# scripts/ci/design-pack.sh is the one source (#1086). Before this step the header's claim
# "the same checks the repository's CI runs" was false for the thirty data checks.
if [ "$NO_FETCH" = 1 ]; then
  echo "==> design pack (data): local refs only (--no-fetch)"
  bash scripts/ci/design-pack.sh --data --no-fetch
else
  echo "==> design pack (data): the list ci-public runs"
  bash scripts/ci/design-pack.sh --data
fi

# The retry proof is sub-second and local (loopback only): a transient GitHub 618 must not
# red a required check, and the flag set that prevents it is tested here, not in production.
echo "==> release fetches retry (self-test + scan + 618 proof)"
python3 scripts/ci/check-release-fetch.py --self-test
python3 scripts/ci/check-release-fetch.py
bash scripts/ci/tests/release_fetch_retry.sh

# A workflow that runs on a merge to main must queue, never cancel (run 48971497084).
bash scripts/ci/tests/workflow_cancel_guard.sh

# The skill contract (#2017): the predicate the diff gate uses, and that a skill/agent change
# cannot pass the gate without `check-skills.py --check`.
echo "==> skill contract (predicate + gate wiring)"
python3 scripts/check-skills.py --check
python3 scripts/check-skills.py --self-test
bash scripts/ci/tests/skills_contract.sh

# The guards themselves are source (#2032): every PreToolUse hook is driven through the harness
# payload, and a guard change that breaks a rule fails here before it can refuse a peer's work.
echo "==> repository guard fixtures"
guard_log="$(mktemp "${TMPDIR:-/tmp}/guard-fixtures.XXXXXX")"
if ! python3 .claude/hooks/tests/test-guards.py >"$guard_log" 2>&1; then
  cat "$guard_log"; rm -f "$guard_log"; exit 1
fi
tail -1 "$guard_log"; rm -f "$guard_log"

# The CI speed budgets and platform evidence (#2097): one committed ledger, checked here. A
# budget with no measurement, a stale evidence row, a non-19 database pin or a retired `rbuild`
# gate line fails the gate that claims to mirror CI.
echo "==> platform perf budgets and evidence"
python3 scripts/ci/perf-budgets.py --check --evidence docs/evidence/platform-perf.json
bash scripts/ci/tests/gate_text.sh

need cargo "install Rust from https://rustup.rs"

# Check the guard's floor before any service starts: this is the cheapest guarded command
# and it compiles nothing.
if [ "$guarded" = 1 ]; then
  guard_run metadata --no-deps --format-version 1 >/dev/null
fi

command -v cargo-nextest >/dev/null 2>&1 \
  || { echo "missing cargo-nextest: cargo install cargo-nextest --locked" >&2; exit 1; }

# Resolve the S3 wire endpoint once, before any service starts: the full nextest always selects
# the S3 wire tests (`s3_wire`, `tool_job_storage`), which refuse the in-memory backend. A
# caller-supplied CONVEYOR_S3_* is used unchanged (all four variables are required); otherwise
# the helper starts RustFS through Docker. --native-services still uses host PostgreSQL/Redis
# and accepts Docker for RustFS, refusing by name when neither Docker nor a caller endpoint is
# available; a legacy sandbox without gate-services.sh refuses by name too.
S3_SOURCE=""
if [ -n "${CONVEYOR_S3_ENDPOINT:-}" ]; then
  S3_SOURCE="caller"
elif [ "$GATE_SERVICES_LIB" = 1 ]; then
  S3_SOURCE="helper"
else
  S3_SOURCE="none"
fi
if [ "$S3_SOURCE" = "none" ]; then
  echo "gate: the full suite's S3 wire tests need a RustFS endpoint, but scripts/ci/gate-services.sh is missing and CONVEYOR_S3_ENDPOINT is unset; set CONVEYOR_S3_ENDPOINT, CONVEYOR_S3_ACCESS_KEY, CONVEYOR_S3_SECRET_KEY and CONVEYOR_S3_BUCKET" >&2
  exit 1
fi
if [ "$S3_SOURCE" = "helper" ] && [ "$NATIVE_SERVICES" = 1 ]; then
  if ! command -v docker >/dev/null 2>&1 || ! docker info >/dev/null 2>&1; then
    echo "gate: --native-services uses host PostgreSQL/Redis, but the full suite's S3 wire tests need a RustFS endpoint and neither Docker nor CONVEYOR_S3_ENDPOINT is available; start Docker or set CONVEYOR_S3_ENDPOINT, CONVEYOR_S3_ACCESS_KEY, CONVEYOR_S3_SECRET_KEY and CONVEYOR_S3_BUCKET to an already-running endpoint" >&2
    exit 1
  fi
fi
if [ "$S3_SOURCE" = "caller" ]; then
  if [ "$GATE_SERVICES_LIB" = 1 ] && command -v gate_services_s3_caller_missing >/dev/null 2>&1; then
    s3_missing="$(gate_services_s3_caller_missing)"
  else
    s3_missing=""
    [ -n "${CONVEYOR_S3_ACCESS_KEY:-}" ] || s3_missing="$s3_missing CONVEYOR_S3_ACCESS_KEY"
    [ -n "${CONVEYOR_S3_SECRET_KEY:-}" ] || s3_missing="$s3_missing CONVEYOR_S3_SECRET_KEY"
    [ -n "${CONVEYOR_S3_BUCKET:-}" ] || s3_missing="$s3_missing CONVEYOR_S3_BUCKET"
    s3_missing="${s3_missing# }"
  fi
  if [ -n "$s3_missing" ]; then
    echo "gate: caller-supplied CONVEYOR_S3_ENDPOINT=${CONVEYOR_S3_ENDPOINT} is incomplete: set $s3_missing (the S3 wire tests read all four CONVEYOR_S3_* variables)" >&2
    exit 1
  fi
fi

# ── ephemeral test services (#3332) ─────────────────────────────────────────────────────────
# Shared provider when scripts/ci/gate-services.sh is beside this script; the legacy inline
# block below remains for fixture sandboxes that copy gate.sh alone.
if [ "$GATE_SERVICES_LIB" = 1 ]; then
  if [ "$NATIVE_SERVICES" = 1 ]; then
    export GATE_SERVICES_RUNTIME=native
    echo "==> starting native Postgres 19 and two Redis servers on random local ports"
  else
    export GATE_SERVICES_RUNTIME=docker
    echo "==> starting Postgres 19 and Redis on random local ports"
  fi
  trap gate_services_cleanup EXIT
  runtime="$(gate_services_detect_runtime 1 1)" \
    || { echo "gate: $(gate_services_runtime_error 1 1)" >&2; exit 1; }
  if ! gate_services_start "$runtime" 1 1 1; then
    echo "gate: failed to start ephemeral PostgreSQL 19/Redis ($runtime)" >&2
    gate_services_cleanup
    exit 1
  fi
  PGPORT="$GATE_SERVICES_PG_PORT"
  RDPORT="$GATE_SERVICES_REDIS_PORT"
  RPPORT="$GATE_SERVICES_PRIVATE_REDIS_PORT"
  if ! gate_services_start_s3; then
    echo "gate: failed to start the RustFS S3 endpoint; set CONVEYOR_S3_ENDPOINT, CONVEYOR_S3_ACCESS_KEY, CONVEYOR_S3_SECRET_KEY and CONVEYOR_S3_BUCKET to an already-running endpoint" >&2
    gate_services_cleanup
    exit 1
  fi
else
PG=""
RD=""
RP=""
PGDIR=""
RDLOG=""
RPLOG=""
PGBIN="${GATE_PG_BIN:-/opt/homebrew/opt/postgresql@19/bin}"
cleanup() {
  [ -n "$PG" ] && docker rm -f "$PG" >/dev/null 2>&1 || true
  [ -n "$RD" ] && docker rm -f "$RD" >/dev/null 2>&1 || true
  [ -n "$RP" ] && docker rm -f "$RP" >/dev/null 2>&1 || true
  if [ -n "$PGDIR" ]; then
    "$PGBIN/pg_ctl" -D "$PGDIR" -m immediate stop >/dev/null 2>&1 || true
    rm -rf "$PGDIR"
  fi
  if [ -n "$RDLOG" ]; then
    [ -f "$RDLOG/redis.pid" ] && kill "$(cat "$RDLOG/redis.pid" 2>/dev/null || true)" 2>/dev/null || true
    rm -rf "$RDLOG"
  fi
  if [ -n "$RPLOG" ]; then
    [ -f "$RPLOG/redis.pid" ] && kill "$(cat "$RPLOG/redis.pid" 2>/dev/null || true)" 2>/dev/null || true
    rm -rf "$RPLOG"
  fi
}
trap cleanup EXIT

if [ "$NATIVE_SERVICES" = 1 ]; then
  [ -x "$PGBIN/postgres" ] && [ -x "$PGBIN/initdb" ] && [ -x "$PGBIN/pg_ctl" ] \
    || { echo "missing postgresql@19 at $PGBIN (native services need initdb/pg_ctl/postgres)" >&2; exit 1; }
  command -v redis-server >/dev/null 2>&1 \
    || { echo "missing redis-server: native services require it on PATH" >&2; exit 1; }
  echo "==> starting native Postgres 19 and two Redis servers on random local ports"
  PGDIR=$(mktemp -d "${TMPDIR:-/tmp}/gate-pg.XXXXXX")
  RDLOG=$(mktemp -d "${TMPDIR:-/tmp}/gate-redis.XXXXXX")
  RPLOG=$(mktemp -d "${TMPDIR:-/tmp}/gate-redis-private.XXXXXX")
  PGPORT=$(( 15000 + RANDOM % 10000 ))
  RDPORT=$(( 25000 + RANDOM % 10000 ))
  RPPORT=$(( 25000 + RANDOM % 10000 ))
  while [ "$RPPORT" = "$RDPORT" ] || [ "$RPPORT" = "$PGPORT" ]; do
    RPPORT=$(( 25000 + RANDOM % 10000 ))
  done
  "$PGBIN/initdb" -D "$PGDIR" -U postgres --auth=trust -E UTF8 >/dev/null
  "$PGBIN/pg_ctl" -D "$PGDIR" -l "$PGDIR/log" \
    -o "-p $PGPORT -k $PGDIR -c fsync=off -c max_connections=300 -c listen_addresses=127.0.0.1" start >/dev/null
  for _ in $(seq 1 60); do
    "$PGBIN/pg_isready" -h 127.0.0.1 -p "$PGPORT" -U postgres >/dev/null 2>&1 && break
    sleep 1
  done
  "$PGBIN/pg_isready" -h 127.0.0.1 -p "$PGPORT" -U postgres >/dev/null
  redis-server --port "$RDPORT" --save '' --appendonly no --bind 127.0.0.1 \
    --dir "$RDLOG" --daemonize yes --pidfile "$RDLOG/redis.pid" >/dev/null
  # The FLUSHALL rehearsal's private server: the wipe cannot reach the shared one.
  redis-server --port "$RPPORT" --save '' --appendonly no --bind 127.0.0.1 \
    --dir "$RPLOG" --daemonize yes --pidfile "$RPLOG/redis.pid" >/dev/null
  for _ in $(seq 1 60); do
    redis-cli -p "$RDPORT" ping >/dev/null 2>&1 && break
    sleep 1
  done
  redis-cli -p "$RDPORT" ping >/dev/null
  for _ in $(seq 1 60); do
    redis-cli -p "$RPPORT" ping >/dev/null 2>&1 && break
    sleep 1
  done
  redis-cli -p "$RPPORT" ping >/dev/null
else
  need docker "install Docker and start the daemon"
  echo "==> starting Postgres 19 and Redis on random local ports"
  PG=$(docker run -d --rm -e POSTGRES_PASSWORD=postgres --tmpfs /var/lib/postgresql \
    -p 127.0.0.1::5432 postgres:19 -c fsync=off -c max_connections=300)
  RD=$(docker run -d --rm --tmpfs /data -p 127.0.0.1::6379 library/redis:8.10.1-alpine)
  # The FLUSHALL rehearsal's private server: the wipe cannot reach the shared one, and the test
  # starts no container of its own.
  RP=$(docker run -d --rm --tmpfs /data -p 127.0.0.1::6379 library/redis:8.10.1-alpine)

  for _ in $(seq 1 60); do
    docker exec "$PG" pg_isready -h 127.0.0.1 -U postgres >/dev/null 2>&1 && break
    sleep 1
  done
  docker exec "$PG" pg_isready -h 127.0.0.1 -U postgres >/dev/null

  for _ in $(seq 1 60); do
    docker exec "$RD" redis-cli ping >/dev/null 2>&1 && break
    sleep 1
  done
  docker exec "$RD" redis-cli ping >/dev/null

  for _ in $(seq 1 60); do
    docker exec "$RP" redis-cli ping >/dev/null 2>&1 && break
    sleep 1
  done
  docker exec "$RP" redis-cli ping >/dev/null

  PGPORT=$(docker port "$PG" 5432/tcp | head -1 | sed 's/.*://')
  RDPORT=$(docker port "$RD" 6379/tcp | head -1 | sed 's/.*://')
  RPPORT=$(docker port "$RP" 6379/tcp | head -1 | sed 's/.*://')
fi
fi

if [ "$S3_SOURCE" = "caller" ]; then
  unset CONVEYOR_S3_BACKEND || true
  [ "$GATE_SERVICES_LIB" = 1 ] || echo "test services: using caller-supplied CONVEYOR_S3_ENDPOINT=${CONVEYOR_S3_ENDPOINT} unchanged (no S3 service started)"
fi
export TEST_DATABASE_URL="postgres://postgres:postgres@127.0.0.1:${PGPORT}/postgres"
export REDIS_URL="redis://127.0.0.1:${RDPORT}/"
export TEST_REDIS_PRIVATE_URL="redis://127.0.0.1:${RPPORT}/"
echo "    TEST_DATABASE_URL=$TEST_DATABASE_URL"
echo "    REDIS_URL=$REDIS_URL"
echo "    TEST_REDIS_PRIVATE_URL=$TEST_REDIS_PRIVATE_URL"
echo "    CONVEYOR_S3_ENDPOINT=${CONVEYOR_S3_ENDPOINT:-}"
echo "    CONVEYOR_S3_BUCKET=${CONVEYOR_S3_BUCKET:-}"

echo "==> cargo fmt"
cargo fmt --all -- --check

echo "==> cargo clippy"
guard_run clippy --all-targets --locked -- -D warnings

echo "==> cargo audit"
if command -v cargo-audit >/dev/null 2>&1; then
  cargo audit
else
  echo "    skip: cargo-audit not installed (cargo install cargo-audit --locked)"
fi

echo "==> cargo nextest"
NEXTEST_ARGS=(nextest run --no-tests=fail --color never --locked)
if [ -n "${GATE_NEXTEST_THREADS:-}" ]; then
  NEXTEST_ARGS+=(-j "$GATE_NEXTEST_THREADS")
fi
guard_run "${NEXTEST_ARGS[@]}"
guard_run test --doc --locked

# One source with CI's `checks-fast` and gate-affected.sh (#2201): the served-spec lock is
# regenerated from the built binary and a stale committed file is refused with the named operation.
echo "==> served-spec lock"
guard_run build --locked -q -p conveyor-server --bin conveyor
bash scripts/ci/served-spec-lock.sh --binary "$TARGET/debug/conveyor" --check

echo "==> egress allowlist (S09 property f)"
python3 scripts/check-egress.py --check

echo "==> no private references"
bash scripts/ci/no-private-refs.sh

echo "==> evidence ratchet"
RATCHET_BASE="${BASE:-origin/main}"
if [ -f scripts/check-evidence-ratchet.py ] && [ -f docs/design/data/standards.js ] \
   && git rev-parse --verify --quiet "$RATCHET_BASE" >/dev/null 2>&1; then
  if git cat-file -e "$RATCHET_BASE:docs/design/data/standards.js" 2>/dev/null \
     || git cat-file -e "refs/heads/design-pack-live:docs/design/data/standards.js" 2>/dev/null; then
    python3 scripts/check-evidence-ratchet.py --base "$RATCHET_BASE"
  else
    echo "    skip: neither $RATCHET_BASE nor refs/heads/design-pack-live carries the standards record"
  fi
else
  echo "    skip: evidence ratchet unavailable (script, base ref or built standards record missing)"
fi

echo "==> registry invariants"
if [ -f scripts/check-registry-invariants.py ]; then
  python3 scripts/check-registry-invariants.py --repo . --quiet
else
  echo "    skip: scripts/check-registry-invariants.py not present"
fi

echo "==> web wire models"
if [ -f scripts/check-web-wire-models.py ]; then
  python3 scripts/check-web-wire-models.py --repo . --quiet
else
  echo "    skip: scripts/check-web-wire-models.py not present"
fi

echo "==> betterleaks"
if command -v betterleaks >/dev/null 2>&1; then
  if [ "$REQUIRE_BETTERLEAKS" = 1 ]; then
    BLV="$(betterleaks version 2>/dev/null | head -1 | tr -d '[:space:]' || true)"
    echo "    betterleaks ${BLV:-unknown}"
    if [ "$BLV" != "1.10.1" ]; then
      echo "betterleaks 1.10.1 is required in native/remote mode (found '${BLV:-unknown}')" >&2
      exit 1
    fi
  fi
  # The SAME scanner, config and ignore file as `ci-public.yml`'s secret-scan job. gitleaks was
  # retired: it is a different scanner with different defaults, so a green gitleaks run said
  # nothing about the gate that actually blocks a merge.
  #
  # ⛔ --config IS REQUIRED. betterleaks only auto-loads a target's own config under
  # --unsafe-auto-load-config, so a bare `betterleaks dir` scans with the BUILT-IN defaults — which
  # are not gitleaks' defaults: measured on this tree, 605 findings (600 generic-credential-uri on
  # local dev DSNs, 5 generic-password on compose placeholders), none of them real.
  #
  # ⛔ TRACKED FILES ONLY. CI scans a clean checkout, so it only ever sees what git tracks.
  # Scanning `.` here also walks `target/` — 1.57 GB of build output, 12 findings measured
  # 2026-11-15, every one a binary that happened to match a rule. A local gate that disagrees with
  # CI is worse than no gate: it trains you to ignore the step.
  git ls-files -z | xargs -0 -r betterleaks dir --redact --exit-code 1 --no-banner \
    --config=.betterleaks.toml --gitleaks-ignore-path .betterleaksignore --
elif [ "$REQUIRE_BETTERLEAKS" = 1 ]; then
  echo "missing betterleaks 1.10.1: required in native/remote mode (https://github.com/betterleaks/betterleaks)" >&2
  exit 1
else
  echo "    skip: betterleaks not installed (https://github.com/betterleaks/betterleaks)"
fi

echo "gate: OK"
