#!/usr/bin/env bash
# gate-services.sh — ephemeral test-service provisioning shared by the local gates (#3332).
#
# Sourced by scripts/ci/gate.sh and scripts/ci/gate-affected.sh so both use one contract:
# PostgreSQL 19 and Redis on private loopback ports, from Docker (default) or native binaries
# (GATE_NATIVE_SERVICES=1 / --native-services, or the fallback when Docker is unavailable and
# the caller allows it). Nothing starts until a caller invokes gate_services_start; a caller
# that already has service URLs (TEST_DATABASE_URL / REDIS_URL) leaves them untouched and
# starts nothing. Cleanup is idempotent and is called from the caller's EXIT trap.
#
# State lives in GATE_SERVICES_* globals so a single shell can track several started processes.
# Bash 3.2 compatible: no associative arrays, no `${var,,}`.

GATE_SERVICES_PG_CONTAINER=""
GATE_SERVICES_REDIS_CONTAINER=""
GATE_SERVICES_PRIVATE_REDIS_CONTAINER=""
GATE_SERVICES_PGDIR=""
GATE_SERVICES_REDIS_DIR=""
GATE_SERVICES_PRIVATE_REDIS_DIR=""
GATE_SERVICES_PGBIN_USED=""
GATE_SERVICES_PG_PORT=""
GATE_SERVICES_REDIS_PORT=""
GATE_SERVICES_PRIVATE_REDIS_PORT=""

gate_services_pgbin() {
  printf '%s' "${GATE_PG_BIN:-/opt/homebrew/opt/postgresql@19/bin}"
}

gate_services_docker_ok() {
  command -v docker >/dev/null 2>&1 && docker info >/dev/null 2>&1
}

gate_services_native_pg_ok() {
  local bin
  bin="$(gate_services_pgbin)"
  [ -x "$bin/postgres" ] && [ -x "$bin/initdb" ] && [ -x "$bin/pg_ctl" ] && [ -x "$bin/pg_isready" ]
}

gate_services_native_redis_ok() {
  command -v redis-server >/dev/null 2>&1 && command -v redis-cli >/dev/null 2>&1
}

# Detect the runtime for the requested services: prints "docker" or "native" and returns 0,
# or returns 1 when neither runtime can satisfy the request.
# Priority: GATE_SERVICES_RUNTIME if set (docker|native), else GATE_NATIVE_SERVICES=1 -> native,
# else Docker when its daemon answers, else native. (gate.sh pins the explicit runtime.)
gate_services_detect_runtime() {
  local need_pg="${1:-1}" need_redis="${2:-1}" prefer="${GATE_SERVICES_RUNTIME:-}"
  if [ -z "$prefer" ] && [ "${GATE_NATIVE_SERVICES:-0}" = "1" ]; then prefer="native"; fi
  case "$prefer" in
    native)
      if { [ "$need_pg" = "0" ] || gate_services_native_pg_ok; } \
         && { [ "$need_redis" = "0" ] || gate_services_native_redis_ok; }; then
        printf 'native\n'
        return 0
      fi
      return 1
      ;;
    docker)
      gate_services_docker_ok || return 1
      printf 'docker\n'
      return 0
      ;;
    "")
      if gate_services_docker_ok; then
        printf 'docker\n'
        return 0
      fi
      if { [ "$need_pg" = "0" ] || gate_services_native_pg_ok; } \
         && { [ "$need_redis" = "0" ] || gate_services_native_redis_ok; }; then
        printf 'native\n'
        return 0
      fi
      return 1
      ;;
    *)
      return 1
      ;;
  esac
}

# One-line explanation naming the missing runtimes AND the caller-side override variables.
gate_services_runtime_error() {
  local need_pg="${1:-1}" need_redis="${2:-1}" bin pg_missing redis_missing parts
  bin="$(gate_services_pgbin)"
  pg_missing=""
  redis_missing=""
  if [ "$need_pg" = "1" ]; then
    pg_missing="native PostgreSQL 19 at $bin (missing postgres/initdb/pg_ctl/pg_isready)"
  fi
  if [ "$need_redis" = "1" ]; then
    redis_missing="native redis-server/redis-cli"
  fi
  parts="Docker daemon (docker info failed)"
  [ -n "$pg_missing" ] && parts="$parts, $pg_missing"
  [ -n "$redis_missing" ] && parts="$parts, $redis_missing"
  printf 'no service runtime available (%s); set TEST_DATABASE_URL and REDIS_URL to already-running services, or start Docker (or install PostgreSQL 19 + redis-server)' "$parts"
}

# Wait for a readiness probe, up to $1 attempts, 1s apart. Extra args are the probe argv.
gate_services_wait() {
  local attempts="$1" i=0
  shift
  while [ "$i" -lt "$attempts" ]; do
    if "$@" >/dev/null 2>&1; then return 0; fi
    i=$((i + 1))
    sleep 1
  done
  "$@" >/dev/null 2>&1
}

gate_services_start_docker() {
  local need_pg="$1" need_redis="$2" need_priv="$3" cid
  if [ "$need_pg" = "1" ]; then
    cid="$(docker run -d --rm -e POSTGRES_PASSWORD=postgres --tmpfs /var/lib/postgresql \
      -p 127.0.0.1::5432 postgres:19 -c fsync=off -c max_connections=300)" || return 1
    GATE_SERVICES_PG_CONTAINER="$cid"
    gate_services_wait 60 docker exec "$cid" pg_isready -h 127.0.0.1 -U postgres || return 1
    GATE_SERVICES_PG_PORT="$(docker port "$cid" 5432/tcp | head -1 | sed 's/.*://')"
    [ -n "$GATE_SERVICES_PG_PORT" ] || return 1
  fi
  if [ "$need_redis" = "1" ]; then
    cid="$(docker run -d --rm --tmpfs /data -p 127.0.0.1::6379 library/redis:8.10.1-alpine)" || return 1
    GATE_SERVICES_REDIS_CONTAINER="$cid"
    gate_services_wait 60 docker exec "$cid" redis-cli ping || return 1
    GATE_SERVICES_REDIS_PORT="$(docker port "$cid" 6379/tcp | head -1 | sed 's/.*://')"
    [ -n "$GATE_SERVICES_REDIS_PORT" ] || return 1
  fi
  if [ "$need_priv" = "1" ]; then
    cid="$(docker run -d --rm --tmpfs /data -p 127.0.0.1::6379 library/redis:8.10.1-alpine)" || return 1
    GATE_SERVICES_PRIVATE_REDIS_CONTAINER="$cid"
    gate_services_wait 60 docker exec "$cid" redis-cli ping || return 1
    GATE_SERVICES_PRIVATE_REDIS_PORT="$(docker port "$cid" 6379/tcp | head -1 | sed 's/.*://')"
    [ -n "$GATE_SERVICES_PRIVATE_REDIS_PORT" ] || return 1
  fi
  return 0
}

gate_services_start_native_redis_one() { # <port> <dir> -> exports nothing; caller assigns port
  local port="$1" dir="$2"
  mkdir -p "$dir" || return 1
  redis-server --port "$port" --save '' --appendonly no --bind 127.0.0.1 \
    --dir "$dir" --daemonize yes --pidfile "$dir/redis.pid" >/dev/null || return 1
  gate_services_wait 60 redis-cli -p "$port" ping || return 1
  return 0
}

gate_services_start_native() {
  local need_pg="$1" need_redis="$2" need_priv="$3"
  local bin pg_port="" rd_port="" rp_port=""
  bin="$(gate_services_pgbin)"
  GATE_SERVICES_PGBIN_USED="$bin"
  while :; do
    pg_port=$(( 15000 + RANDOM % 10000 ))
    rd_port=$(( 25000 + RANDOM % 10000 ))
    rp_port=$(( 25000 + RANDOM % 10000 ))
    if [ "$rd_port" != "$rp_port" ] && [ "$rp_port" != "$pg_port" ] && [ "$rd_port" != "$pg_port" ]; then
      break
    fi
  done
  if [ "$need_pg" = "1" ]; then
    GATE_SERVICES_PGDIR="$(mktemp -d "${TMPDIR:-/tmp}/gate-pg.XXXXXX")" || return 1
    "$bin/initdb" -D "$GATE_SERVICES_PGDIR" -U postgres --auth=trust -E UTF8 >/dev/null || return 1
    "$bin/pg_ctl" -D "$GATE_SERVICES_PGDIR" -l "$GATE_SERVICES_PGDIR/log" \
      -o "-p $pg_port -k $GATE_SERVICES_PGDIR -c fsync=off -c max_connections=300 -c listen_addresses=127.0.0.1" \
      start >/dev/null || return 1
    gate_services_wait 60 "$bin/pg_isready" -h 127.0.0.1 -p "$pg_port" -U postgres || return 1
    GATE_SERVICES_PG_PORT="$pg_port"
  fi
  if [ "$need_redis" = "1" ]; then
    GATE_SERVICES_REDIS_DIR="$(mktemp -d "${TMPDIR:-/tmp}/gate-redis.XXXXXX")" || return 1
    gate_services_start_native_redis_one "$rd_port" "$GATE_SERVICES_REDIS_DIR" || return 1
    GATE_SERVICES_REDIS_PORT="$rd_port"
  fi
  if [ "$need_priv" = "1" ]; then
    GATE_SERVICES_PRIVATE_REDIS_DIR="$(mktemp -d "${TMPDIR:-/tmp}/gate-redis-private.XXXXXX")" || return 1
    gate_services_start_native_redis_one "$rp_port" "$GATE_SERVICES_PRIVATE_REDIS_DIR" || return 1
    GATE_SERVICES_PRIVATE_REDIS_PORT="$rp_port"
  fi
  return 0
}

# gate_services_start <runtime> <need_pg:0|1> <need_redis:0|1> <need_private_redis:0|1>
# On failure the caller's EXIT trap still runs gate_services_cleanup, which reaps partial starts.
gate_services_start() {
  local runtime="$1" need_pg="${2:-1}" need_redis="${3:-1}" need_priv="${4:-0}"
  case "$runtime" in
    docker) gate_services_start_docker "$need_pg" "$need_redis" "$need_priv" ;;
    native) gate_services_start_native "$need_pg" "$need_redis" "$need_priv" ;;
    *) return 1 ;;
  esac
}

gate_services_cleanup() {
  local c d pid
  if command -v docker >/dev/null 2>&1; then
    for c in "$GATE_SERVICES_PG_CONTAINER" "$GATE_SERVICES_REDIS_CONTAINER" "$GATE_SERVICES_PRIVATE_REDIS_CONTAINER"; do
      [ -n "$c" ] && docker rm -f "$c" >/dev/null 2>&1 || true
    done
  fi
  GATE_SERVICES_PG_CONTAINER=""
  GATE_SERVICES_REDIS_CONTAINER=""
  GATE_SERVICES_PRIVATE_REDIS_CONTAINER=""
  if [ -n "$GATE_SERVICES_PGDIR" ]; then
    local _pgbin="${GATE_SERVICES_PGBIN_USED:-$(gate_services_pgbin)}"
    "$_pgbin/pg_ctl" -D "$GATE_SERVICES_PGDIR" -m immediate stop >/dev/null 2>&1 || true
    rm -rf "$GATE_SERVICES_PGDIR"
    GATE_SERVICES_PGDIR=""
    GATE_SERVICES_PGBIN_USED=""
  fi
  if [ -n "$GATE_SERVICES_REDIS_DIR" ]; then
    if [ -f "$GATE_SERVICES_REDIS_DIR/redis.pid" ]; then
      pid="$(cat "$GATE_SERVICES_REDIS_DIR/redis.pid" 2>/dev/null || true)"
      [ -n "$pid" ] && kill "$pid" 2>/dev/null || true
    fi
    rm -rf "$GATE_SERVICES_REDIS_DIR"
    GATE_SERVICES_REDIS_DIR=""
  fi
  if [ -n "$GATE_SERVICES_PRIVATE_REDIS_DIR" ]; then
    if [ -f "$GATE_SERVICES_PRIVATE_REDIS_DIR/redis.pid" ]; then
      pid="$(cat "$GATE_SERVICES_PRIVATE_REDIS_DIR/redis.pid" 2>/dev/null || true)"
      [ -n "$pid" ] && kill "$pid" 2>/dev/null || true
    fi
    rm -rf "$GATE_SERVICES_PRIVATE_REDIS_DIR"
    GATE_SERVICES_PRIVATE_REDIS_DIR=""
  fi
  GATE_SERVICES_PG_PORT=""
  GATE_SERVICES_REDIS_PORT=""
  GATE_SERVICES_PRIVATE_REDIS_PORT=""
  return 0
}
