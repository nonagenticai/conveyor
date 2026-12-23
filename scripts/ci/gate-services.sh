#!/usr/bin/env bash
# gate-services.sh — sourceable ephemeral test-service provisioning for the local gates (#3332).
#
#   source scripts/ci/gate-services.sh
#   gate_services_start [--with-s3 auto|yes|no]
#   gate_services_stop
#
# Native PostgreSQL 19 + two Redis servers on free loopback ports, with the same flags as
# scripts/ci/gate.sh --native-services. With --with-s3 auto|yes (the default is auto) an
# isolated RustFS container is also started on a free host port, matching ci-public.yml's S3
# wire proof (SSE-S3 AES256, bucket conveyor-documents).
#
# Existing TEST_DATABASE_URL / REDIS_URL are reused only when reachable; an existing
# TEST_REDIS_PRIVATE_URL or CONVEYOR_S3_ENDPOINT is preserved. Nothing is duplicated.
# Safe to source twice, safe under `set -u`, and installs no trap (the caller owns cleanup).
# Free-port selection is the only use of python3; no jq dependency.

if [ "${GATE_SERVICES_LIB_LOADED:-}" = "1" ]; then
  return 0 2>/dev/null || exit 0
fi
GATE_SERVICES_LIB_LOADED=1

# State for what THIS shell started. `:=` keeps a re-source from clearing live state.
: "${GATE_SERVICES_PG_DIR:=}"
: "${GATE_SERVICES_PG_BIN_USED:=}"
: "${GATE_SERVICES_REDIS_DIR:=}"
: "${GATE_SERVICES_PRIVATE_REDIS_DIR:=}"
: "${GATE_SERVICES_RUSTFS_CONTAINER:=}"
: "${GATE_SERVICES_S3_PORT:=}"

_gate_services_pgbin() {
  printf '%s\n' "${GATE_PG_BIN:-/opt/homebrew/opt/postgresql@19/bin}"
}

# First candidate python3 that actually executes (a broken symlink fails the -x test and the
# `-c` probe). Free-port selection is the only place python3 is used.
_gate_services_python() {
  local candidate resolved
  for candidate in /opt/homebrew/bin/python3 /usr/local/bin/python3 /usr/bin/python3; do
    if [ -x "$candidate" ] && "$candidate" -c 'import sys' >/dev/null 2>&1; then
      printf '%s\n' "$candidate"
      return 0
    fi
  done
  resolved="$(command -v python3 2>/dev/null || true)"
  if [ -n "$resolved" ] && [ -x "$resolved" ] && "$resolved" -c 'import sys' >/dev/null 2>&1; then
    printf '%s\n' "$resolved"
    return 0
  fi
  return 1
}

# Pick <count> distinct free loopback ports. Sockets are held open until all are chosen, so two
# picks cannot collide, and port 8000 is never returned.
_gate_services_free_ports() {
  local count="${1:-1}" py ports
  py="$(_gate_services_python)" || return 1
  ports="$("$py" - "$count" <<'PY'
import socket
import sys

count = int(sys.argv[1])
sockets = []
ports = []
try:
    while len(ports) < count:
        sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
        if port == 8000:
            sock.close()
            continue
        sockets.append(sock)
        ports.append(port)
finally:
    for sock in sockets:
        sock.close()
sys.stdout.write(" ".join(str(port) for port in ports) + "\n")
PY
)" || return 1
  printf '%s\n' "$ports"
}

_gate_services_valid_port() {
  case "${1:-}" in
    ''|*[!0-9]*) return 1 ;;
  esac
  [ "$1" -ge 1 ] && [ "$1" -le 65535 ] && [ "$1" -ne 8000 ]
}

# Parse scheme://[userinfo@]host[:port][/path][?query] into "host port". Default port when absent.
_gate_services_host_port() {
  local url="${1:-}" def="${2:-}" rest host port
  rest="${url#*://}"
  case "$rest" in
    */*) rest="${rest%%/*}" ;;
  esac
  case "$rest" in
    *\?*) rest="${rest%%\?*}" ;;
  esac
  case "$rest" in
    *@*) rest="${rest##*@}" ;;
  esac
  case "$rest" in
    *:*)
      host="${rest%%:*}"
      port="${rest##*:}"
      ;;
    *)
      host="$rest"
      port="$def"
      ;;
  esac
  if [ -z "$port" ]; then port="$def"; fi
  printf '%s %s\n' "$host" "$port"
}

_gate_services_port_of_url() {
  local hp
  hp="$(_gate_services_host_port "${1:-}" "${2:-}")"
  printf '%s\n' "${hp#* }"
}

_gate_services_tcp_open() {
  local host="${1:-127.0.0.1}" port="${2:-}"
  _gate_services_valid_port "$port" || return 1
  if command -v nc >/dev/null 2>&1; then
    nc -z -w 1 "$host" "$port" >/dev/null 2>&1
    return $?
  fi
  # Bash built-in fallback when nc is absent. Hosts here are loopback addresses.
  (exec 3<>"/dev/tcp/$host/$port") >/dev/null 2>&1
}

_gate_services_pg_reachable() {
  local url="${1:-}" hp host port pgbin
  [ -n "$url" ] || return 1
  hp="$(_gate_services_host_port "$url" 5432)"
  host="${hp% *}"
  port="${hp#* }"
  _gate_services_valid_port "$port" || return 1
  pgbin="$(_gate_services_pgbin)"
  if [ -x "$pgbin/pg_isready" ]; then
    if "$pgbin/pg_isready" -h "$host" -p "$port" -U postgres -t 2 >/dev/null 2>&1; then
      return 0
    fi
    return 1
  fi
  if command -v pg_isready >/dev/null 2>&1; then
    if pg_isready -h "$host" -p "$port" -U postgres -t 2 >/dev/null 2>&1; then
      return 0
    fi
    return 1
  fi
  _gate_services_tcp_open "$host" "$port"
}

_gate_services_redis_reachable() {
  local url="${1:-}" hp host port out
  [ -n "$url" ] || return 1
  hp="$(_gate_services_host_port "$url" 6379)"
  host="${hp% *}"
  port="${hp#* }"
  _gate_services_valid_port "$port" || return 1
  if command -v redis-cli >/dev/null 2>&1; then
    out="$(redis-cli -h "$host" -p "$port" ping 2>/dev/null || true)"
    case "$out" in
      *PONG*|*pong*) return 0 ;;
    esac
    return 1
  fi
  _gate_services_tcp_open "$host" "$port"
}

_gate_services_start_redis() { # <port> <dir>
  local port="$1" dir="$2" i=0
  redis-server --port "$port" --save '' --appendonly no --bind 127.0.0.1 \
    --dir "$dir" --daemonize yes --pidfile "$dir/redis.pid" >/dev/null 2>&1 || return 1
  while [ "$i" -lt 60 ]; do
    if redis-cli -p "$port" ping >/dev/null 2>&1; then
      return 0
    fi
    i=$((i + 1))
    sleep 1
  done
  redis-cli -p "$port" ping >/dev/null 2>&1
}

_gate_services_s3_unavailable() {
  echo "gate-services: S3 unavailable (${1:-unknown}); continuing without CONVEYOR_S3_*"
}

# Isolated RustFS on a free host port (never 9000, so sibling sessions' cvcheck-rustfs cannot
# collide). Mirrors ci-public.yml lines 1731-1760, including the SSE-S3 master key, the `rc`
# alias and the bucket creation. Failure is reported and non-fatal.
_gate_services_start_s3() {
  local image="${GATE_SERVICES_RUSTFS_IMAGE:-mirror.gcr.io/rustfs/rustfs:1.1.0}"
  local name="gate-rustfs-$$"
  # base64("0123456789abcdef0123456789abcdef") — the CI workflow's fixed 32-byte SSE-S3 key.
  local master_key="MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY="
  local port="" i=0 healthy=0 aliased=0

  if ! command -v docker >/dev/null 2>&1; then
    _gate_services_s3_unavailable "docker not installed"
    return 1
  fi
  if ! docker info >/dev/null 2>&1; then
    _gate_services_s3_unavailable "docker daemon unavailable"
    return 1
  fi
  if ! port="$(_gate_services_free_ports 1)"; then
    _gate_services_s3_unavailable "cannot select a free port (python3 unavailable)"
    return 1
  fi
  if ! _gate_services_valid_port "$port"; then
    _gate_services_s3_unavailable "free-port selection returned '$port'"
    return 1
  fi
  if ! docker image inspect "$image" >/dev/null 2>&1; then
    if ! docker pull "$image" >/dev/null 2>&1; then
      _gate_services_s3_unavailable "cannot pull $image"
      return 1
    fi
  fi
  if ! docker run -d --rm --name "$name" \
      -e RUSTFS_ACCESS_KEY=conveyor \
      -e RUSTFS_SECRET_KEY=conveyor-dev-secret \
      -e RUSTFS_SSE_S3_MASTER_KEY="$master_key" \
      -p "127.0.0.1:${port}:9000" "$image" >/dev/null 2>&1; then
    _gate_services_s3_unavailable "cannot run $image"
    return 1
  fi
  GATE_SERVICES_RUSTFS_CONTAINER="$name"

  if command -v curl >/dev/null 2>&1; then
    while [ "$i" -lt 120 ]; do
      if curl -fsS -o /dev/null "http://127.0.0.1:${port}/health" >/dev/null 2>&1; then
        healthy=1
        break
      fi
      i=$((i + 1))
      sleep 0.5
    done
  else
    while [ "$i" -lt 120 ]; do
      if _gate_services_tcp_open 127.0.0.1 "$port"; then
        healthy=1
        break
      fi
      i=$((i + 1))
      sleep 0.5
    done
  fi
  if [ "$healthy" != "1" ]; then
    docker rm -f "$name" >/dev/null 2>&1 || true
    GATE_SERVICES_RUSTFS_CONTAINER=""
    _gate_services_s3_unavailable "RustFS did not become healthy on 127.0.0.1:${port}"
    return 1
  fi

  i=0
  while [ "$i" -lt 120 ]; do
    if docker exec "$name" rc alias set ci-proof http://127.0.0.1:9000 \
        conveyor conveyor-dev-secret >/dev/null 2>&1; then
      aliased=1
      break
    fi
    i=$((i + 1))
    sleep 0.5
  done
  if [ "$aliased" != "1" ]; then
    docker rm -f "$name" >/dev/null 2>&1 || true
    GATE_SERVICES_RUSTFS_CONTAINER=""
    _gate_services_s3_unavailable "RustFS rc alias setup failed"
    return 1
  fi
  if ! docker exec "$name" rc bucket create ci-proof/conveyor-documents >/dev/null 2>&1; then
    docker rm -f "$name" >/dev/null 2>&1 || true
    GATE_SERVICES_RUSTFS_CONTAINER=""
    _gate_services_s3_unavailable "RustFS bucket creation failed"
    return 1
  fi

  export CONVEYOR_S3_ENDPOINT="http://127.0.0.1:${port}"
  export CONVEYOR_S3_ACCESS_KEY="conveyor"
  export CONVEYOR_S3_SECRET_KEY="conveyor-dev-secret"
  export CONVEYOR_S3_BUCKET="conveyor-documents"
  GATE_SERVICES_S3_PORT="$port"
  return 0
}

# gate_services_start [--with-s3 auto|yes|no]
gate_services_start() {
  local with_s3="auto"
  while [ "$#" -gt 0 ]; do
    case "$1" in
      --with-s3)
        if [ "$#" -lt 2 ]; then
          echo "gate-services: --with-s3 needs auto|yes|no" >&2
          return 2
        fi
        with_s3="$2"
        shift 2
        ;;
      --with-s3=*)
        with_s3="${1#--with-s3=}"
        shift
        ;;
      *)
        echo "gate-services: unknown argument: $1" >&2
        return 2
        ;;
    esac
  done
  case "$with_s3" in
    auto|yes|no) ;;
    *)
      echo "gate-services: --with-s3 must be auto, yes or no (got '$with_s3')" >&2
      return 2
      ;;
  esac

  local reuse_pg=0 reuse_redis=0 reuse_private=0
  local need_pg=0 need_shared=0 need_private=0 need_ports=0
  local pgbin ports pg_dir rd_dir rp_dir

  if [ -n "${TEST_DATABASE_URL:-}" ]; then
    if _gate_services_pg_reachable "$TEST_DATABASE_URL"; then
      reuse_pg=1
    else
      echo "gate-services: existing TEST_DATABASE_URL is unreachable; starting ephemeral Postgres" >&2
    fi
  fi
  if [ -n "${REDIS_URL:-}" ]; then
    if _gate_services_redis_reachable "$REDIS_URL"; then
      reuse_redis=1
    else
      echo "gate-services: existing REDIS_URL is unreachable; starting ephemeral Redis" >&2
    fi
  fi
  if [ -n "${TEST_REDIS_PRIVATE_URL:-}" ]; then
    reuse_private=1
  fi

  if [ "$reuse_pg" = "1" ] && [ "$reuse_redis" = "1" ]; then
    echo "gate-services: reusing existing TEST_DATABASE_URL/REDIS_URL"
  elif [ "$reuse_pg" = "1" ]; then
    echo "gate-services: reusing existing TEST_DATABASE_URL"
  elif [ "$reuse_redis" = "1" ]; then
    echo "gate-services: reusing existing REDIS_URL"
  fi

  if [ "$reuse_pg" = "1" ]; then
    export TEST_DATABASE_URL
  else
    need_pg=1
    need_ports=1
  fi
  if [ "$reuse_redis" = "1" ]; then
    export REDIS_URL
  else
    need_shared=1
    need_ports=1
  fi
  if [ "$reuse_private" = "1" ]; then
    export TEST_REDIS_PRIVATE_URL
  elif [ "$need_shared" = "1" ]; then
    # A private companion is started only alongside a shared Redis we started; a caller who
    # supplies REDIS_URL keeps control of their own Redis topology.
    need_private=1
    need_ports=1
  fi

  pgbin="$(_gate_services_pgbin)"
  if [ "$need_pg" = "1" ]; then
    if [ ! -x "$pgbin/initdb" ] || [ ! -x "$pgbin/pg_ctl" ] || [ ! -x "$pgbin/postgres" ] \
       || [ ! -x "$pgbin/pg_isready" ]; then
      echo "gate-services: missing postgresql@19 at $pgbin (need initdb/pg_ctl/postgres/pg_isready)" >&2
      return 1
    fi
  fi
  if [ "$need_shared" = "1" ] || [ "$need_private" = "1" ]; then
    if ! command -v redis-server >/dev/null 2>&1; then
      echo "gate-services: missing redis-server: native services require it on PATH" >&2
      return 1
    fi
    if ! command -v redis-cli >/dev/null 2>&1; then
      echo "gate-services: missing redis-cli: native services require it on PATH" >&2
      return 1
    fi
  fi

  if [ "$need_ports" = "1" ]; then
    local pg_port_choice="" rd_port_choice="" rp_port_choice=""
    if ! ports="$(_gate_services_free_ports 3)"; then
      echo "gate-services: cannot select free ports (python3 unavailable)" >&2
      return 1
    fi
    set -- $ports
    pg_port_choice="${1:-}"
    rd_port_choice="${2:-}"
    rp_port_choice="${3:-}"
    if ! _gate_services_valid_port "$pg_port_choice" \
       || ! _gate_services_valid_port "$rd_port_choice" \
       || ! _gate_services_valid_port "$rp_port_choice" \
       || [ "$pg_port_choice" = "$rd_port_choice" ] \
       || [ "$pg_port_choice" = "$rp_port_choice" ] \
       || [ "$rd_port_choice" = "$rp_port_choice" ]; then
      echo "gate-services: free-port selection failed (got '$ports')" >&2
      return 1
    fi

    if [ "$need_pg" = "1" ]; then
      pg_dir="$(mktemp -d "${TMPDIR:-/tmp}/gate-pg.XXXXXX")" || {
        echo "gate-services: cannot create Postgres temp dir" >&2
        return 1
      }
      GATE_SERVICES_PG_DIR="$pg_dir"
      GATE_SERVICES_PG_BIN_USED="$pgbin"
      if ! "$pgbin/initdb" -D "$pg_dir" -U postgres --auth=trust -E UTF8 >/dev/null; then
        echo "gate-services: initdb failed" >&2
        gate_services_stop
        return 1
      fi
      if ! "$pgbin/pg_ctl" -D "$pg_dir" -l "$pg_dir/log" \
           -o "-p $pg_port_choice -k $pg_dir -c fsync=off -c max_connections=300 -c listen_addresses=127.0.0.1" \
           start >/dev/null; then
        echo "gate-services: pg_ctl start failed" >&2
        gate_services_stop
        return 1
      fi
      local i=0
      while [ "$i" -lt 60 ]; do
        if "$pgbin/pg_isready" -h 127.0.0.1 -p "$pg_port_choice" -U postgres >/dev/null 2>&1; then
          break
        fi
        i=$((i + 1))
        sleep 1
      done
      if ! "$pgbin/pg_isready" -h 127.0.0.1 -p "$pg_port_choice" -U postgres >/dev/null 2>&1; then
        echo "gate-services: Postgres did not become ready on 127.0.0.1:$pg_port_choice" >&2
        gate_services_stop
        return 1
      fi
      export TEST_DATABASE_URL="postgres://postgres:postgres@127.0.0.1:${pg_port_choice}/postgres"
    fi

    if [ "$need_shared" = "1" ]; then
      rd_dir="$(mktemp -d "${TMPDIR:-/tmp}/gate-redis.XXXXXX")" || {
        echo "gate-services: cannot create Redis temp dir" >&2
        gate_services_stop
        return 1
      }
      GATE_SERVICES_REDIS_DIR="$rd_dir"
      if ! _gate_services_start_redis "$rd_port_choice" "$rd_dir"; then
        echo "gate-services: redis-server did not answer on port $rd_port_choice" >&2
        gate_services_stop
        return 1
      fi
      export REDIS_URL="redis://127.0.0.1:${rd_port_choice}/"
    fi

    if [ "$need_private" = "1" ]; then
      rp_dir="$(mktemp -d "${TMPDIR:-/tmp}/gate-redis-private.XXXXXX")" || {
        echo "gate-services: cannot create private Redis temp dir" >&2
        gate_services_stop
        return 1
      }
      GATE_SERVICES_PRIVATE_REDIS_DIR="$rp_dir"
      if ! _gate_services_start_redis "$rp_port_choice" "$rp_dir"; then
        echo "gate-services: private redis-server did not answer on port $rp_port_choice" >&2
        gate_services_stop
        return 1
      fi
      export TEST_REDIS_PRIVATE_URL="redis://127.0.0.1:${rp_port_choice}/"
    fi
  fi

  if [ "$with_s3" != "no" ] && [ -z "${CONVEYOR_S3_ENDPOINT:-}" ]; then
    if _gate_services_start_s3; then
      :
    fi
  fi

  local pg_port="none" rd_port="none" priv_port="none" s3_port="none"
  if [ -n "${TEST_DATABASE_URL:-}" ]; then
    pg_port="$(_gate_services_port_of_url "$TEST_DATABASE_URL" 5432)"
  fi
  if [ -n "${REDIS_URL:-}" ]; then
    rd_port="$(_gate_services_port_of_url "$REDIS_URL" 6379)"
  fi
  if [ -n "${TEST_REDIS_PRIVATE_URL:-}" ]; then
    priv_port="$(_gate_services_port_of_url "$TEST_REDIS_PRIVATE_URL" 6379)"
  fi
  if [ "$with_s3" != "no" ] && [ -n "${CONVEYOR_S3_ENDPOINT:-}" ]; then
    s3_port="$(_gate_services_port_of_url "$CONVEYOR_S3_ENDPOINT" 9000)"
  fi
  echo "gate-services: pg=${pg_port} redis=${rd_port} private=${priv_port} s3=${s3_port}"
  return 0
}

_gate_services_stop_redis_dir() { # <state-var-name>
  local var="$1" dir pid
  eval "dir=\"\${$var:-}\""
  if [ -n "$dir" ]; then
    if [ -f "$dir/redis.pid" ]; then
      pid="$(cat "$dir/redis.pid" 2>/dev/null || true)"
      case "$pid" in
        ''|*[!0-9]*) ;;
        *) kill "$pid" 2>/dev/null || true ;;
      esac
    fi
    rm -rf "$dir" >/dev/null 2>&1 || true
    eval "$var=''"
  fi
}

# Stop only what this shell started. Idempotent: a second call is a no-op returning 0.
gate_services_stop() {
  local bin
  if [ -n "${GATE_SERVICES_RUSTFS_CONTAINER:-}" ]; then
    if command -v docker >/dev/null 2>&1; then
      docker rm -f "$GATE_SERVICES_RUSTFS_CONTAINER" >/dev/null 2>&1 || true
    fi
    GATE_SERVICES_RUSTFS_CONTAINER=""
  fi
  if [ -n "${GATE_SERVICES_PG_DIR:-}" ]; then
    bin="${GATE_SERVICES_PG_BIN_USED:-$(_gate_services_pgbin)}"
    if [ -x "$bin/pg_ctl" ]; then
      "$bin/pg_ctl" -D "$GATE_SERVICES_PG_DIR" -m immediate stop >/dev/null 2>&1 || true
    fi
    rm -rf "$GATE_SERVICES_PG_DIR" >/dev/null 2>&1 || true
    GATE_SERVICES_PG_DIR=""
    GATE_SERVICES_PG_BIN_USED=""
  fi
  _gate_services_stop_redis_dir GATE_SERVICES_REDIS_DIR
  _gate_services_stop_redis_dir GATE_SERVICES_PRIVATE_REDIS_DIR
  GATE_SERVICES_S3_PORT=""
  return 0
}
