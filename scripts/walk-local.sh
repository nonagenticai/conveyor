#!/usr/bin/env bash
# scripts/walk-local.sh — run the walk's Playwright suite against a local stack.
#
# The values here are the walk CI job's (.github/workflows/walk.yml): the images, the ports,
# the two database roles, the app env and the P6 instrument command. `up` leaves Postgres 19,
# Redis, the conveyor server and the worker running on loopback; `test` runs the suite and the
# instrument; `down` removes the four containers this script owns.
#
# Local Rust compilation is forbidden in this estate (owner direction 2026-11-20), so the
# server is the published ghcr image and the wasm is the published game-host bundle — never a
# local cargo/wasm-bindgen build. Runbook: docs/runbooks/walk-local-suite.md.
#
# Ports, all loopback: 55432 Postgres, 56379 Redis, 8930 server. 6380 belongs to another
# repository's stack and is never used here.
set -euo pipefail

ROOT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$ROOT_DIR"

readonly PG_NAME=conveyor-walk-local-pg
readonly REDIS_NAME=conveyor-walk-local-redis
readonly APP_NAME=conveyor-walk-local-app
readonly WORKER_NAME=conveyor-walk-local-worker
readonly PG_VOLUME=conveyor-walk-local-pgdata
readonly PG_PORT=55432
readonly REDIS_PORT=56379
readonly APP_PORT=8930
readonly PG_IMAGE=postgres:19
readonly REDIS_IMAGE=library/redis:8.10.1-alpine
# The server under test. `latest` can lag the pod, so a local green would then certify a build
# that is not the code of record; pin it with WALK_IMAGE (e.g. the deployed `sha-<main short>`
# tag). `up` prints the reference and digest the run actually used.
APP_IMAGE=${WALK_IMAGE:-ghcr.io/nonagenticai/conveyor:latest}
readonly WALK_ORIGIN=https://game.nonagentic.ai
readonly WASM_DIR=apps/walk/pkg
readonly REPORT=apps/walk/test-results/walk-report.json

# The walk job's env. The three DATABASE_* URLs and REDIS_URL name host.docker.internal
# because the server runs in a container here (CI runs the binary on the host and uses
# 127.0.0.1); everything else is copied verbatim.
app_env=(
  -e APP_ENV=development
  -e CONVEYOR_DEV_AUTH=1
  # The game host and its client are a fail-closed pair in the server config.
  -e CONVEYOR_GAME_HOSTS=game.nonagentic.ai
  -e CONVEYOR_GAME_OIDC_CLIENT_ID=conveyor-game
  -e CONVEYOR_GAME_PUBLIC_URL=https://game.nonagentic.ai
  -e CONVEYOR_S3_BACKEND=memory
  -e CONVEYOR_EXTERNAL_INFERENCE_URL=http://127.0.0.1:8940
  -e "DATABASE_URL=postgres://conveyor_runtime:conveyor_runtime_dev@host.docker.internal:${PG_PORT}/conveyor_e2e"
  -e "DATABASE_MIGRATE_URL=postgres://conveyor_migrate:conveyor_migrate_dev@host.docker.internal:${PG_PORT}/conveyor_e2e"
  -e "DATABASE_LISTEN_URL=postgres://conveyor_runtime:conveyor_runtime_dev@host.docker.internal:${PG_PORT}/conveyor_e2e"
  -e "REDIS_URL=redis://host.docker.internal:${REDIS_PORT}/"
)

usage() {
  cat <<'EOF'
walk-local — run the walk's Playwright suite against a local stack.

Usage: scripts/walk-local.sh <command> [playwright args...]

Commands:
  up       Start Postgres 19 (127.0.0.1:55432), Redis (127.0.0.1:56379), the conveyor server
           (127.0.0.1:8930) and the worker (readiness requires its heartbeat, #2607); create the
           e2e database and roles; migrate + dev-seed; fetch the published wasm into
           apps/walk/pkg/.
  test     Run the Playwright suite in apps/walk, then the P6 coverage instrument.
           Extra arguments go to `npx playwright test` (for example a spec path).
  down     Remove the conveyor-walk-local-* containers; touch nothing else.
  status   Show each container's state and whether :8930/health/ready answers.

Ports are loopback-only. 6380 belongs to another repository's stack and is never used.
Every command is safe to run twice.
EOF
}

die() {
  echo "walk-local: $*" >&2
  exit 1
}

require_docker() {
  docker info >/dev/null 2>&1 || die "Docker is not reachable; start it and retry"
}

# Refuse to fight a container this script did not start for one of our three ports.
check_ports() {
  local port name foreign=0
  for port in "$PG_PORT" "$REDIS_PORT" "$APP_PORT"; do
    while IFS= read -r name; do
      [ -n "$name" ] || continue
      case "$name" in
        conveyor-walk-local-*) ;;
        *)
          echo "walk-local: port $port is published by container '$name', which this script did not start; refusing to touch it" >&2
          foreign=1
          ;;
      esac
    done < <(docker ps --filter "publish=$port" --format '{{.Names}}')
  done
  if [ "$foreign" -ne 0 ]; then
    exit 1
  fi
}

is_running() {
  [ "$(docker inspect -f '{{.State.Running}}' "$1" 2>/dev/null || true)" = "true" ]
}

start_container() {
  local name=$1
  shift
  if docker container inspect "$name" >/dev/null 2>&1; then
    if is_running "$name"; then
      echo "container $name already running"
      return 0
    fi
    docker rm -f "$name" >/dev/null
    echo "removed stopped container $name"
  fi
  docker run -d --name "$name" "$@" >/dev/null
  echo "started $name"
}

wait_for_pg() {
  for _ in $(seq 1 60); do
    if docker exec "$PG_NAME" pg_isready -h 127.0.0.1 -U postgres >/dev/null 2>&1; then
      echo "postgres ready on 127.0.0.1:${PG_PORT}"
      return 0
    fi
    sleep 1
  done
  die "Postgres did not become ready within 60 s (docker logs $PG_NAME)"
}

wait_for_redis() {
  for _ in $(seq 1 60); do
    if docker exec "$REDIS_NAME" redis-cli ping >/dev/null 2>&1; then
      echo "redis ready on 127.0.0.1:${REDIS_PORT}"
      return 0
    fi
    sleep 1
  done
  die "Redis did not become ready within 60 s (docker logs $REDIS_NAME)"
}

ensure_database() {
  local present
  present=$(docker exec "$PG_NAME" psql -U postgres -tAc \
    "SELECT 1 FROM pg_database WHERE datname = 'conveyor_e2e'")
  if [ "$present" = "1" ]; then
    echo "database conveyor_e2e already exists"
  else
    docker exec "$PG_NAME" psql -U postgres -v ON_ERROR_STOP=1 \
      -c "CREATE DATABASE conveyor_e2e" >/dev/null
    echo "created database conveyor_e2e"
  fi
  # Idempotent by design: the roles and their attributes are re-asserted on every run.
  docker exec -i "$PG_NAME" psql -U postgres -d conveyor_e2e -v ON_ERROR_STOP=1 \
    < scripts/db-roles.sql >/dev/null
  echo "roles loaded from scripts/db-roles.sql"
}

run_migrate() {
  docker run --rm --add-host host.docker.internal:host-gateway \
    "${app_env[@]}" "$APP_IMAGE" migrate --dev-seed
  echo "migrate --dev-seed complete"
}

start_app() {
  if docker container inspect "$APP_NAME" >/dev/null 2>&1; then
    if is_running "$APP_NAME"; then
      echo "container $APP_NAME already running"
      return 0
    fi
    docker rm -f "$APP_NAME" >/dev/null
    echo "removed stopped container $APP_NAME"
  fi
  docker run -d --name "$APP_NAME" \
    --add-host host.docker.internal:host-gateway \
    -p "127.0.0.1:${APP_PORT}:${APP_PORT}" \
    -e "BIND_ADDR=0.0.0.0:${APP_PORT}" \
    "${app_env[@]}" "$APP_IMAGE" serve >/dev/null
  echo "started $APP_NAME"
}

start_worker() {
  if docker container inspect "$WORKER_NAME" >/dev/null 2>&1; then
    if is_running "$WORKER_NAME"; then
      echo "container $WORKER_NAME already running"
      return 0
    fi
    docker rm -f "$WORKER_NAME" >/dev/null
    echo "removed stopped container $WORKER_NAME"
  fi
  docker run -d --name "$WORKER_NAME" \
    --add-host host.docker.internal:host-gateway \
    "${app_env[@]}" "$APP_IMAGE" worker >/dev/null
  echo "started $WORKER_NAME"
}

wait_for_app() {
  for _ in $(seq 1 60); do
    if curl -sf -o /dev/null -H 'authorization: Bearer dev:alice' \
      "http://127.0.0.1:${APP_PORT}/health/ready"; then
      echo "READY http://127.0.0.1:${APP_PORT}/health/ready"
      return 0
    fi
    sleep 1
  done
  echo "server did not answer /health/ready within 60 s; last 50 log lines:" >&2
  docker logs --tail 50 "$APP_NAME" >&2 2>&1 || true
  exit 1
}

fetch_missing() {
  local url=$1 dest=$2
  if [ -s "$dest" ]; then
    echo "have $dest"
    return 0
  fi
  echo "fetching $url"
  curl -fsSL "$url" -o "$dest"
}

fetch_published_wasm() {
  mkdir -p "$WASM_DIR"
  fetch_missing "$WALK_ORIGIN/pkg/walk_world.js" "$WASM_DIR/walk_world.js"
  fetch_missing "$WALK_ORIGIN/pkg/walk_world_bg.wasm" "$WASM_DIR/walk_world_bg.wasm"
}

print_image_identity() {
  local digest image_id
  digest=$(docker image inspect --format '{{if .RepoDigests}}{{index .RepoDigests 0}}{{end}}' \
    "$APP_IMAGE" 2>/dev/null || true)
  if [ -z "$digest" ]; then
    digest=$(docker image inspect --format '{{.Id}}' "$APP_IMAGE" 2>/dev/null || true)
  fi
  # A reused container may run an older image than the reference just asked for; name both so
  # the run cannot claim a build it is not serving.
  image_id=$(docker container inspect --format '{{.Image}}' "$APP_NAME" 2>/dev/null || true)
  echo "image: ${APP_IMAGE}"
  echo "digest: ${digest:-unknown (image not present locally)}"
  echo "container image: ${image_id:-not running}"
}

cmd_up() {
  require_docker
  check_ports
  start_container "$PG_NAME" \
    -e POSTGRES_PASSWORD=postgres --shm-size=1g \
    -p "127.0.0.1:${PG_PORT}:5432" -v "${PG_VOLUME}:/var/lib/postgresql" "$PG_IMAGE" \
    -c fsync=off -c max_connections=300
  start_container "$REDIS_NAME" \
    --tmpfs /data -p "127.0.0.1:${REDIS_PORT}:6379" "$REDIS_IMAGE"
  wait_for_pg
  wait_for_redis
  ensure_database
  run_migrate
  start_app
  start_worker
  wait_for_app
  print_image_identity
  fetch_published_wasm
}

cmd_test() {
  if ! curl -sf -o /dev/null -H 'authorization: Bearer dev:alice' \
    "http://127.0.0.1:${APP_PORT}/health/ready"; then
    die "the local server is not ready on :${APP_PORT}; run 'scripts/walk-local.sh up' first"
  fi
  if [ ! -d apps/walk/node_modules ]; then
    # One command should be enough: a fresh worktree has no node_modules, and refusing here would
    # make the runner something you have to remember two steps for.
    echo "walk-local: installing apps/walk dependencies (npm ci)"
    ( cd apps/walk && npm ci --no-audit --no-fund ) || die "npm ci failed in apps/walk"
  fi
  # The report must come from THIS run: playwright honours WALK_REPORT, and a run with --list or a
  # custom reporter writes none, so a stale file would let the instrument certify a suite that never
  # ran.
  rm -f "$REPORT"
  # set -e makes a red suite exit non-zero here, without reaching the instrument.
  (
    cd apps/walk
    DEV_AUTH_TOKEN=dev:alice npx playwright test "$@"
  )
  if [ ! -f "$REPORT" ]; then
    die "no report at $REPORT — this run wrote none (a --list or a custom reporter?), so the instrument would certify nothing"
  fi
  if [ "$#" -gt 0 ]; then
    # --require-verified fails every registered row whose spec did not run, so a filtered run can
    # never satisfy the parity gate. Say so instead of printing a red that means nothing.
    echo "walk-local: instrument skipped — a filtered run cannot satisfy --require-verified; run 'test' with no arguments for the full gate"
    return 0
  fi
  python3 scripts/build-walk-coverage.py --check --require-verified --gate=P6 \
    --report "$REPORT"
}

cmd_down() {
  require_docker
  local name
  for name in "$PG_NAME" "$REDIS_NAME" "$APP_NAME" "$WORKER_NAME"; do
    if docker container inspect "$name" >/dev/null 2>&1; then
      docker rm -f "$name" >/dev/null
      echo "removed $name"
    else
      echo "no container $name"
    fi
  done
}

cmd_status() {
  require_docker
  local name state
  echo "ports: postgres ${PG_PORT}, redis ${REDIS_PORT}, server ${APP_PORT} (loopback only)"
  for name in "$PG_NAME" "$REDIS_NAME" "$APP_NAME" "$WORKER_NAME"; do
    state=$(docker inspect -f '{{.State.Status}}' "$name" 2>/dev/null || true)
    printf '%-32s %s\n' "$name" "${state:-absent}"
  done
  if curl -sf -o /dev/null -H 'authorization: Bearer dev:alice' \
    "http://127.0.0.1:${APP_PORT}/health/ready"; then
    echo "health: http://127.0.0.1:${APP_PORT}/health/ready ready"
  else
    echo "health: http://127.0.0.1:${APP_PORT}/health/ready not ready"
  fi
}

case "${1:-}" in
  up)
    cmd_up
    ;;
  test)
    shift
    cmd_test "$@"
    ;;
  down)
    cmd_down
    ;;
  status)
    cmd_status
    ;;
  "" | --help | -h | help)
    usage
    ;;
  *)
    echo "walk-local: unknown command '$1'" >&2
    usage >&2
    exit 2
    ;;
esac
