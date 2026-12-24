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
# State for the container-based (docker) runtime and positional interface (main #3435 contract).
: "${GATE_SERVICES_PG_CONTAINER:=}"
: "${GATE_SERVICES_REDIS_CONTAINER:=}"
: "${GATE_SERVICES_PRIVATE_REDIS_CONTAINER:=}"
: "${GATE_SERVICES_PGDIR:=}"
: "${GATE_SERVICES_PGBIN_USED:=}"
: "${GATE_SERVICES_PG_PORT:=}"
: "${GATE_SERVICES_REDIS_PORT:=}"
: "${GATE_SERVICES_PRIVATE_REDIS_PORT:=}"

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

: "${GATE_SERVICES_S3_REASON:=}"

# Isolated RustFS on an ephemeral loopback port (never the fixed 9000, so sibling sessions'
# containers cannot collide). Mirrors ci-public.yml's S3 wire proof: same image (pulled through
# scripts/ci/docker-pull-retry.sh when present, as CI does), SSE-S3 master key, `rc` alias and
# bucket. On failure it sets GATE_SERVICES_S3_REASON to the step that failed and returns non-zero;
# callers decide whether that is soft (legacy --with-s3 auto) or hard (gate_services_start_s3).
_gate_services_start_s3() {
  local image="${GATE_SERVICES_RUSTFS_IMAGE:-mirror.gcr.io/rustfs/rustfs:1.1.0}"
  local name="gate-rustfs-$$"
  # base64("0123456789abcdef0123456789abcdef") — the CI workflow's fixed 32-byte SSE-S3 key.
  local master_key="MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY="
  local port="" cid="" i=0 healthy=0 aliased=0
  local s3dir pulls pulls_rc=0 pull_log attempt_budget

  GATE_SERVICES_S3_REASON=""
  if ! command -v docker >/dev/null 2>&1; then
    GATE_SERVICES_S3_REASON="docker not installed"
    return 1
  fi
  if ! docker info >/dev/null 2>&1; then
    GATE_SERVICES_S3_REASON="docker daemon unavailable"
    return 1
  fi
  if ! docker image inspect "$image" >/dev/null 2>&1; then
    s3dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
    if [ -f "$s3dir/docker-pull-retry.sh" ]; then
      attempt_budget="${GATE_S3_PULL_ATTEMPTS:-3}"
      pull_log="$(mktemp "${TMPDIR:-/tmp}/gate-rustfs-pull.XXXXXX")"
      DOCKER_PULL_ATTEMPTS="$attempt_budget" bash "$s3dir/docker-pull-retry.sh" "$image" \
        >"$pull_log" 2>&1 || pulls_rc=$?
      if [ "$pulls_rc" -ne 0 ]; then
        pulls="$(grep -v '^[[:space:]]*$' "$pull_log" 2>/dev/null | tail -1 || true)"
        rm -f "$pull_log"
        GATE_SERVICES_S3_REASON="cannot pull $image (docker-pull-retry.sh failed after $attempt_budget attempt(s)${pulls:+: $pulls})"
        return 1
      fi
      rm -f "$pull_log"
    elif ! docker pull "$image" >/dev/null 2>&1; then
      GATE_SERVICES_S3_REASON="cannot pull $image"
      return 1
    fi
  fi
  # Ephemeral host port: let Docker choose a free loopback port and read it back from the
  # container (the same pattern the Docker PostgreSQL/Redis starts use). There is no pre-picked
  # port another process could take between selection and bind.
  if ! cid="$(docker run -d --rm --name "$name" \
      -e RUSTFS_ACCESS_KEY=conveyor \
      -e RUSTFS_SECRET_KEY=conveyor-dev-secret \
      -e RUSTFS_SSE_S3_MASTER_KEY="$master_key" \
      -p "127.0.0.1::9000" "$image" 2>/dev/null)"; then
    GATE_SERVICES_S3_REASON="cannot run $image"
    return 1
  fi
  GATE_SERVICES_RUSTFS_CONTAINER="$name"
  port="$(docker port "$cid" 9000/tcp 2>/dev/null | head -1 | sed 's/.*://')"
  if ! _gate_services_valid_port "$port"; then
    docker rm -f "$name" >/dev/null 2>&1 || true
    GATE_SERVICES_RUSTFS_CONTAINER=""
    GATE_SERVICES_S3_REASON="RustFS container has no usable loopback port (got '$port')"
    return 1
  fi

  if command -v curl >/dev/null 2>&1; then
    while [ "$i" -lt 120 ]; do
      if curl -fsS --max-time 2 -o /dev/null "http://127.0.0.1:${port}/health" >/dev/null 2>&1; then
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
    GATE_SERVICES_S3_REASON="RustFS did not become healthy on 127.0.0.1:${port}"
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
    GATE_SERVICES_S3_REASON="RustFS rc alias setup failed"
    return 1
  fi
  if ! docker exec "$name" rc bucket create ci-proof/conveyor-documents >/dev/null 2>&1; then
    docker rm -f "$name" >/dev/null 2>&1 || true
    GATE_SERVICES_RUSTFS_CONTAINER=""
    GATE_SERVICES_S3_REASON="RustFS bucket creation failed"
    return 1
  fi

  export CONVEYOR_S3_ENDPOINT="http://127.0.0.1:${port}"
  export CONVEYOR_S3_ACCESS_KEY="conveyor"
  export CONVEYOR_S3_SECRET_KEY="conveyor-dev-secret"
  export CONVEYOR_S3_BUCKET="conveyor-documents"
  GATE_SERVICES_S3_PORT="$port"
  return 0
}

# gate_services_s3_caller_missing — the CONVEYOR_S3_* companions still unset beside a
# caller-supplied CONVEYOR_S3_ENDPOINT, space-separated (empty when the set is complete). The
# S3 wire tests `expect` all four, so the local gates refuse a partial set by name before any
# compile instead of letting the test binary panic on a missing variable.
gate_services_s3_caller_missing() {
  local missing=""
  [ -n "${CONVEYOR_S3_ACCESS_KEY:-}" ] || missing="$missing CONVEYOR_S3_ACCESS_KEY"
  [ -n "${CONVEYOR_S3_SECRET_KEY:-}" ] || missing="$missing CONVEYOR_S3_SECRET_KEY"
  [ -n "${CONVEYOR_S3_BUCKET:-}" ] || missing="$missing CONVEYOR_S3_BUCKET"
  printf '%s\n' "${missing# }"
}

# gate_services_start_s3 — the local gates' hard-fail contract over _gate_services_start_s3.
# A caller-supplied CONVEYOR_S3_ENDPOINT is used unchanged, provided the three companion
# variables the wire tests require are also set (a partial set refuses by name here instead of
# panicking inside the test binary); an inherited in-memory backend choice is cleared. Otherwise
# RustFS must start; a failure returns non-zero naming the step that failed, instead of the soft
# "continuing without CONVEYOR_S3_*" the legacy flag path uses.
gate_services_start_s3() {
  local missing=""
  if [ -n "${CONVEYOR_S3_ENDPOINT:-}" ]; then
    missing="$(gate_services_s3_caller_missing)"
    if [ -n "$missing" ]; then
      echo "gate-services: caller-supplied CONVEYOR_S3_ENDPOINT=${CONVEYOR_S3_ENDPOINT} is incomplete: set $missing (the S3 wire tests read all four CONVEYOR_S3_* variables)" >&2
      return 1
    fi
    unset CONVEYOR_S3_BACKEND || true
    echo "test services: using caller-supplied CONVEYOR_S3_ENDPOINT=${CONVEYOR_S3_ENDPOINT} unchanged (no S3 service started)"
    return 0
  fi
  if ! _gate_services_start_s3; then
    echo "gate-services: the S3 wire tests need a RustFS endpoint, but ${GATE_SERVICES_S3_REASON:-Docker/RustFS could not provide one} and CONVEYOR_S3_ENDPOINT is unset; set CONVEYOR_S3_ENDPOINT, CONVEYOR_S3_ACCESS_KEY, CONVEYOR_S3_SECRET_KEY and CONVEYOR_S3_BUCKET" >&2
    return 1
  fi
  unset CONVEYOR_S3_BACKEND || true
  echo "test services: RustFS S3 endpoint at ${CONVEYOR_S3_ENDPOINT} (bucket ${CONVEYOR_S3_BUCKET})"
  return 0
}

# _gate_services_start_legacy [--with-s3 auto|yes|no]
_gate_services_start_legacy() {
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
      GATE_SERVICES_PG_PORT="$pg_port_choice"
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
      GATE_SERVICES_REDIS_PORT="$rd_port_choice"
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
      GATE_SERVICES_PRIVATE_REDIS_PORT="$rp_port_choice"
    fi
  fi

  if [ "$with_s3" != "no" ] && [ -z "${CONVEYOR_S3_ENDPOINT:-}" ]; then
    if ! _gate_services_start_s3; then
      echo "gate-services: S3 unavailable (${GATE_SERVICES_S3_REASON:-unknown}); continuing without CONVEYOR_S3_*"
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


# ── main #3435 contract: runtime detection and positional start ──────────────────────────────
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
_gate_services_start_runtime() {
  local runtime="$1" need_pg="${2:-1}" need_redis="${3:-1}" need_priv="${4:-0}"
  case "$runtime" in
    docker) gate_services_start_docker "$need_pg" "$need_redis" "$need_priv" ;;
    native) gate_services_start_native "$need_pg" "$need_redis" "$need_priv" ;;
    *) return 1 ;;
  esac
}


# gate_services_start [--with-s3 auto|yes|no] | <runtime> <need_pg> <need_redis> <need_priv>
# The positional form is the main #3435 contract (gate.sh, gate-affected.sh); the flag form is
# the local native helper with optional RustFS S3 provisioning.
gate_services_start() {
  case "${1:-}" in
    docker|native)
      local runtime="$1" need_pg="${2:-1}" need_redis="${3:-1}" need_priv="${4:-0}"
      _gate_services_start_runtime "$runtime" "$need_pg" "$need_redis" "$need_priv" || return $?
      if [ "${GATE_SERVICES_WITH_S3:-no}" != "no" ] && [ -z "${CONVEYOR_S3_ENDPOINT:-}" ]; then
        _gate_services_start_s3 || true
      fi
      return 0
      ;;
  esac
  _gate_services_start_legacy "$@"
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


# Cleanup for both interfaces: main's container/port state plus ours' native dirs and RustFS.
gate_services_cleanup() {
  local c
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
  fi
  if [ -n "$GATE_SERVICES_REDIS_DIR" ]; then
    if [ -f "$GATE_SERVICES_REDIS_DIR/redis.pid" ]; then
      local pid
      pid="$(cat "$GATE_SERVICES_REDIS_DIR/redis.pid" 2>/dev/null || true)"
      [ -n "$pid" ] && kill "$pid" 2>/dev/null || true
    fi
    rm -rf "$GATE_SERVICES_REDIS_DIR"
    GATE_SERVICES_REDIS_DIR=""
  fi
  if [ -n "$GATE_SERVICES_PRIVATE_REDIS_DIR" ]; then
    if [ -f "$GATE_SERVICES_PRIVATE_REDIS_DIR/redis.pid" ]; then
      local pid2
      pid2="$(cat "$GATE_SERVICES_PRIVATE_REDIS_DIR/redis.pid" 2>/dev/null || true)"
      [ -n "$pid2" ] && kill "$pid2" 2>/dev/null || true
    fi
    rm -rf "$GATE_SERVICES_PRIVATE_REDIS_DIR"
    GATE_SERVICES_PRIVATE_REDIS_DIR=""
  fi
  GATE_SERVICES_PG_PORT=""
  GATE_SERVICES_REDIS_PORT=""
  GATE_SERVICES_PRIVATE_REDIS_PORT=""
  GATE_SERVICES_PGBIN_USED=""
  gate_services_stop
  return 0
}
