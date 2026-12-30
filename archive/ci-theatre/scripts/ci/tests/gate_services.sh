#!/usr/bin/env bash
# gate_services.sh — offline self-test for scripts/ci/gate-services.sh (#3332).
#
#   bash scripts/ci/tests/gate_services.sh [GATEFIX.1.1|GATEFIX.1.2|GATEFIX.1.3|GATEFIX.1.4|S3GATE.1]
#
# Fast and offline: initdb/pg_ctl/pg_isready/postgres/redis-server/redis-cli/docker/curl are
# shell stubs in a temp dir. Real python3 (free-port selection only) is the sole host dependency;
# no Docker, no PostgreSQL and no network are required.
#
# @verify=GATEFIX.1.1 — unset test service URLs are provisioned and torn down
# @verify=GATEFIX.1.2 — caller-supplied service URLs are used unchanged
# @verify=GATEFIX.1.3 — no service runtime is named before any test compile
# @verify=GATEFIX.1.4 — checks 2 and 2b reach the tests and S3 wire tests receive CONVEYOR_S3_*
# @verify=S3GATE.1 — CI docs and skills state preflight is lint/compile only and name the local S3 gate
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT"

WANT="${1:-}"
case "$WANT" in
  ""|GATEFIX.1.1|GATEFIX.1.2|GATEFIX.1.3|GATEFIX.1.4|S3GATE.1) ;;
  *) printf 'gate_services: unknown argument: %s\n' "$WANT" >&2; exit 2 ;;
esac
want_id() { [ -z "$WANT" ] || [ "$WANT" = "$1" ]; }

fail=0
ok() { printf 'ok: %s\n' "$1"; }
bad() { printf 'FAIL: %s\n' "$1"; fail=1; }
want() { # <description> <actual> <expected>
  if [ "$2" = "$3" ]; then ok "$1"; else bad "$1 (want '$3', got '$2')"; fi
}
count_of() { # <pattern> <file> -> count (never fails)
  grep -c -- "$1" "$2" 2>/dev/null || true
}
check_port() {
  case "${1:-}" in
    ''|*[!0-9]*) return 1 ;;
  esac
  [ "$1" -ge 1 ] && [ "$1" -le 65535 ] && [ "$1" -ne 8000 ]
}
summary_line() {
  printf '%s\n' "$1" | grep '^gate-services: pg=' | tail -n 1 || true
}
field() { # <summary-line> <key>
  printf '%s\n' "$1" | awk -v k="$2" '{
    for (i = 1; i <= NF; i++) {
      if (index($i, k "=") == 1) { sub("^" k "=", "", $i); print $i; exit }
    }
  }'
}
envval() { # <captured-output> <ENV_NAME>
  printf '%s\n' "$1" | awk -v key="$2" '{
    for (i = 1; i <= NF; i++) {
      if (index($i, key "=") == 1) { sub("^" key "=", "", $i); print $i; exit }
    }
  }'
}
output_has_line() { # <output> <exact-line>
  printf '%s\n' "$1" | grep -Fxq -- "$2"
}
git_clean() { # git with hook-injected env cleared (nested throwaway repositories)
  env -u GIT_DIR -u GIT_INDEX_FILE -u GIT_WORK_TREE -u GIT_COMMON_DIR -u GIT_PREFIX \
      -u GIT_OBJECT_DIRECTORY -u GIT_ALTERNATE_OBJECT_DIRECTORIES git "$@"
}

# ── syntax ───────────────────────────────────────────────────────────────────────────────────
if bash -n scripts/ci/gate-services.sh; then
  ok "gate-services.sh passes bash -n"
else
  bad "gate-services.sh fails bash -n"
fi
if bash -n scripts/ci/tests/gate_services.sh; then
  ok "tests/gate_services.sh passes bash -n"
else
  bad "tests/gate_services.sh fails bash -n"
fi

# ── stubbed PATH ─────────────────────────────────────────────────────────────────────────────
TMP="$(mktemp -d "${TMPDIR:-/tmp}/gate-services-test.XXXXXX")"
STUB="$TMP/stub"
mkdir -p "$STUB"
EXTRA_PATH_PREFIX=""

cleanup() {
  local pfile pid rp
  for pfile in "$TMP"/*/state/spawned.pids; do
    [ -f "$pfile" ] || continue
    while IFS= read -r pid; do
      [ -n "$pid" ] || continue
      kill "$pid" 2>/dev/null || true
    done < "$pfile"
  done
  while IFS= read -r rp; do
    [ -n "$rp" ] && kill "$rp" 2>/dev/null || true
  done <<EOF
$(find "$TMP" -name redis.pid -type f 2>/dev/null || true)
EOF
  rm -rf "$TMP"
}
trap cleanup EXIT

cat > "$STUB/postgres" <<'EOF'
#!/usr/bin/env bash
exit 0
EOF

cat > "$STUB/initdb" <<'EOF'
#!/usr/bin/env bash
printf 'initdb %s\n' "$*" >> "$STUB_LOG"
dir=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    -D) dir="$2"; shift 2 ;;
    *) shift ;;
  esac
done
if [ -n "$dir" ] && [ -d "$dir" ]; then : > "$dir/PG_VERSION"; fi
exit 0
EOF

cat > "$STUB/pg_ctl" <<'EOF'
#!/usr/bin/env bash
printf 'pg_ctl %s\n' "$*" >> "$STUB_LOG"
dir=""
logf=""
action=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    -D) dir="$2"; shift 2 ;;
    -l) logf="$2"; shift 2 ;;
    -o) shift 2 ;;
    -m) shift 2 ;;
    start|stop|status|restart) action="$1"; shift ;;
    *) shift ;;
  esac
done
if [ "$action" = "start" ]; then
  mkdir -p "$STUB_STATE"
  : > "$STUB_STATE/pg.ready"
  if [ -n "$dir" ]; then
    mkdir -p "$dir"
    : > "$dir/postmaster.pid"
  fi
  if [ -n "$logf" ]; then : > "$logf"; fi
elif [ "$action" = "stop" ]; then
  rm -f "$STUB_STATE/pg.ready"
fi
exit 0
EOF

cat > "$STUB/pg_isready" <<'EOF'
#!/usr/bin/env bash
[ -f "$STUB_STATE/pg.ready" ]
EOF

cat > "$STUB/redis-server" <<'EOF'
#!/usr/bin/env bash
printf 'redis-server %s\n' "$*" >> "$STUB_LOG"
port=""
pidfile=""
dir=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    --port) port="$2"; shift 2 ;;
    --pidfile) pidfile="$2"; shift 2 ;;
    --dir) dir="$2"; shift 2 ;;
    --save|--appendonly|--bind|--daemonize) shift 2 ;;
    *) shift ;;
  esac
done
mkdir -p "$STUB_STATE"
if [ -n "$dir" ]; then
  mkdir -p "$dir"
  : > "$dir/redis.log"
fi
if [ -n "$port" ]; then : > "$STUB_STATE/redis-$port.ready"; fi
if [ -n "$pidfile" ]; then
  nohup sleep 300 >/dev/null 2>&1 &
  pid=$!
  printf '%s\n' "$pid" > "$pidfile"
  printf '%s\n' "$pid" >> "$STUB_STATE/spawned.pids"
fi
exit 0
EOF

cat > "$STUB/redis-cli" <<'EOF'
#!/usr/bin/env bash
printf 'redis-cli %s\n' "$*" >> "$STUB_LOG"
port=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    -p) port="$2"; shift 2 ;;
    -h) shift 2 ;;
    *) shift ;;
  esac
done
if [ -n "$port" ] && [ -f "$STUB_STATE/redis-$port.ready" ]; then
  printf 'PONG\n'
  exit 0
fi
exit 1
EOF

# Docker stub always fails `docker info`, so the S3-unavailable path is exercised offline without
# Docker.
cat > "$STUB/docker" <<'EOF'
#!/usr/bin/env bash
printf 'docker %s\n' "$*" >> "$STUB_LOG"
exit 1
EOF

chmod +x "$STUB"/*

# A second stub dir where docker and curl SUCCEED (simulated RustFS S3, no real Docker).
# `run` returns a container id and `port <id> 9000/tcp` answers the ephemeral host port Docker
# would report, so the helper's `-p 127.0.0.1::9000` + `docker port` read-back is exercised.
STUB_S3="$TMP/stub-s3"
mkdir -p "$STUB_S3"
cat > "$STUB_S3/docker" <<'EOF'
#!/usr/bin/env bash
printf 'docker %s\n' "$*" >> "$STUB_LOG"
case "${1:-}" in
  run) printf 'gate-s3-container\n'; exit 0 ;;
  port)
    if [ "${2:-}" = "gate-s3-container" ] && [ "${3:-}" = "9000/tcp" ]; then
      printf '127.0.0.1:19000\n'; exit 0
    fi
    exit 1
    ;;
  *) exit 0 ;;
esac
EOF
cat > "$STUB_S3/curl" <<'EOF'
#!/usr/bin/env bash
printf 'curl %s\n' "$*" >> "$STUB_LOG"
exit 0
EOF
chmod +x "$STUB_S3"/*
# A stub dir where the image is absent and every pull fails (docker-pull-retry.sh retries).
STUB_S3_PULLFAIL="$TMP/stub-s3-pullfail"
mkdir -p "$STUB_S3_PULLFAIL"
cat > "$STUB_S3_PULLFAIL/docker" <<'EOF'
#!/usr/bin/env bash
printf 'docker %s\n' "$*" >> "$STUB_LOG"
case "${1:-}" in
  info) exit 0 ;;
  image) exit 1 ;;
  pull) exit 1 ;;
  *) exit 0 ;;
esac
EOF
chmod +x "$STUB_S3_PULLFAIL"/*

run_snippet() { # <case-dir> <script> [env assignments...]
  local case_dir="$1" script="$2"
  shift 2
  mkdir -p "$case_dir/tmp" "$case_dir/state"
  : > "$case_dir/log"
  env -u TEST_DATABASE_URL -u REDIS_URL -u TEST_REDIS_PRIVATE_URL \
      -u CONVEYOR_S3_ENDPOINT -u CONVEYOR_S3_ACCESS_KEY -u CONVEYOR_S3_SECRET_KEY \
      -u CONVEYOR_S3_BUCKET -u GATE_PG_BIN -u GATE_NATIVE_SERVICES \
      -u GATE_SERVICES_RUNTIME -u GATE_SERVICES_LIB_LOADED \
      PATH="${EXTRA_PATH_PREFIX:+$EXTRA_PATH_PREFIX:}$STUB:$PATH" \
      REPO_ROOT="$ROOT" \
      GATE_PG_BIN="$STUB" \
      STUB_LOG="$case_dir/log" \
      STUB_STATE="$case_dir/state" \
      TMPDIR="$case_dir/tmp" \
      "$@" \
      bash -c "$script"
}

# ── gate-affected.sh fixture: checks 2/2b reach the tests with provisioned services ───────────
gate_fixture_setup() { # <fx>
  local fx="$1" repo="$1/repo" bin="$1/bin"
  mkdir -p "$repo/scripts/ci/tests" "$repo/scripts/proof" "$repo/docs/design/scripts" \
    "$repo/crates/demo/src" "$repo/crates/demo/tests" "$repo/crates/conveyor-actions/src" \
    "$bin" "$fx/state" "$fx/tmp"
  cp "$ROOT/scripts/ci/gate-affected.sh" "$repo/scripts/ci/gate-affected.sh"
  cp "$ROOT/scripts/ci/gate-services.sh" "$repo/scripts/ci/gate-services.sh"
  cp "$ROOT/scripts/ci/shard_s3_profile.py" "$repo/scripts/ci/shard_s3_profile.py"
  cp "$ROOT/scripts/ci/classify_paths.py" "$repo/scripts/ci/classify_paths.py"
  cp "$ROOT/scripts/ci/gate-stamp.sh" "$repo/scripts/ci/gate-stamp.sh"
  printf '#!/usr/bin/env bash\nexit 0\n' > "$repo/scripts/ci/design-pack.sh"
  printf '#!/usr/bin/env bash\nexit 0\n' > "$repo/scripts/ci/tests/release_fetch_retry.sh"
  printf 'import sys\nsys.exit(0)\n' > "$repo/scripts/check-migration-ledger.py"
  printf 'process.exit(0);\n' > "$repo/docs/design/scripts/check-docs.cjs"
  printf 'import sys\nsys.exit(0)\n' > "$repo/scripts/proof/collect_units.py"
  printf 'import sys\nsys.exit(0)\n' > "$repo/scripts/ci/check-release-fetch.py"
  printf '#!/usr/bin/env bash\nexit 0\n' > "$repo/scripts/ci/check-signoff.sh"
  printf '#!/usr/bin/env bash\nexit 0\n' > "$repo/scripts/ci/tests/signoff.sh"
  printf '#!/usr/bin/env bash\nexit 0\n' > "$repo/scripts/ci/served-spec-lock.sh"
  cat > "$repo/scripts/ci/affected.sh" <<EOF
#!/usr/bin/env bash
cat "$fx/affected.txt" 2>/dev/null || true
EOF
  chmod +x "$repo"/scripts/ci/*.sh "$repo"/scripts/ci/tests/*.sh
  cat > "$bin/cargo" <<EOF
#!/usr/bin/env bash
printf 'cargo %s\n' "\$*" >> "$fx/cargo.log"
case "\${1:-}" in
  metadata) printf '{"packages":[{"name":"demo-pkg","manifest_path":"$repo/crates/demo/Cargo.toml","targets":[{"name":"demo","kind":["lib"],"src_path":"$repo/crates/demo/src/lib.rs"},{"name":"value","kind":["test"],"src_path":"$repo/crates/demo/tests/value.rs"}]},{"name":"conveyor-actions","manifest_path":"$repo/crates/conveyor-actions/Cargo.toml"}]}\n' ;;
esac
exit 0
EOF
  cat > "$bin/cargo-guard" <<EOF
#!/usr/bin/env bash
if [ "\${1:-}" = "--print-target" ]; then echo "$fx/target"; exit 0; fi
printf 'cargo-guard %s\n' "\$*" >> "$fx/cargo.log"
if [ "\${1:-}" = "test" ]; then
  printf 'test-env DB=%s REDIS=%s PRIVATE=%s S3=%s AK=%s SK=%s BUCKET=%s\n' \
    "\${TEST_DATABASE_URL:-}" "\${REDIS_URL:-}" "\${TEST_REDIS_PRIVATE_URL:-}" \
    "\${CONVEYOR_S3_ENDPOINT:-}" "\${CONVEYOR_S3_ACCESS_KEY:-}" \
    "\${CONVEYOR_S3_SECRET_KEY:-}" "\${CONVEYOR_S3_BUCKET:-}" >> "$fx/test-env.log"
fi
exit 0
EOF
  chmod +x "$bin/cargo" "$bin/cargo-guard"
  printf '[package]\nname = "conveyor-actions"\nversion = "0.0.0"\n' \
    > "$repo/crates/conveyor-actions/Cargo.toml"
  git_clean -C "$repo" init -q -b main
  git_clean -C "$repo" config user.email fixture@example.invalid
  git_clean -C "$repo" config user.name fixture
  git_clean -C "$repo" config commit.gpgsign false
  printf 'pub const MAX_CALLS: usize = 12;\npub fn count() -> usize { 8 }\n' \
    > "$repo/crates/demo/src/lib.rs"
  printf 'assert_eq!(MAX_CALLS, 12);\nassert_eq!(count(), 8);\n' \
    > "$repo/crates/demo/tests/value.rs"
  git_clean -C "$repo" add -A
  git_clean -C "$repo" commit -q -m base
  git_clean -C "$repo" update-ref refs/remotes/origin/main \
    "$(git_clean -C "$repo" rev-parse main)"
  git_clean -C "$repo" checkout -q -b issue
  printf 'pub const MAX_CALLS: usize = 12;\npub fn count() -> usize { 14 }\n' \
    > "$repo/crates/demo/src/lib.rs"
  printf 'assert_eq!(MAX_CALLS, 12);\nassert_eq!(count(), 14);\n' \
    > "$repo/crates/demo/tests/value.rs"
  git_clean -C "$repo" add -A
  git_clean -C "$repo" commit -q -m head
  printf 'demo-pkg\n' > "$fx/affected.txt"
}

FX_RC=0
FX_OUT=""
FX_PATH_EXTRA="${FX_PATH_EXTRA:-}"
gate_fixture_run() { # <fx> [ENV=VAL ...]
  local fx="$1"; shift
  rm -f "$fx/cargo.log" "$fx/test-env.log" "$fx/stub.log"
  FX_RC=0
  (
    cd "$fx/repo" || exit 1
    env -u BASE -u HEAD -u MERGE_GATE_NEXTEST -u NEXTEST_BIN \
      -u GATE_AFFECTED_REMOTE -u GATE_FULL_REMOTE -u GATE_REMOTE_INNER \
      -u TEST_DATABASE_URL -u REDIS_URL -u TEST_REDIS_PRIVATE_URL \
      -u CONVEYOR_S3_ENDPOINT -u CONVEYOR_S3_ACCESS_KEY -u CONVEYOR_S3_SECRET_KEY \
      -u CONVEYOR_S3_BUCKET -u GATE_SKIP_LOCAL_SERVICES -u GATE_SERVICES_WITH_S3 \
      -u GIT_DIR -u GIT_INDEX_FILE -u GIT_WORK_TREE -u GIT_COMMON_DIR -u GIT_PREFIX \
      PATH="${FX_PATH_EXTRA:+$FX_PATH_EXTRA:}$fx/bin:$STUB:$PATH" \
      CARGO_GUARD="$fx/bin/cargo-guard" \
      GATE_PG_BIN="$STUB" \
      STUB_LOG="$fx/stub.log" \
      STUB_STATE="$fx/state" \
      TMPDIR="$fx/tmp" \
      GATE_LOCAL_NEXTEST=0 \
      "$@" \
      bash scripts/ci/gate-affected.sh --no-fetch
  ) > "$fx/out.log" 2>&1 || FX_RC=$?
  FX_OUT="$(cat "$fx/out.log")"
}

# ── case 1: start from an unset environment ──────────────────────────────────────────────────
if want_id GATEFIX.1.1; then
pre11="$fail"
case1="$TMP/case1"
snippet1='set -euo pipefail
source "$REPO_ROOT/scripts/ci/gate-services.sh"
gate_services_start --with-s3 no
source "$REPO_ROOT/scripts/ci/gate-services.sh"
printf "ENV_DB=%s\n" "$(printenv TEST_DATABASE_URL || true)"
printf "ENV_REDIS=%s\n" "$(printenv REDIS_URL || true)"
printf "ENV_PRIVATE=%s\n" "$(printenv TEST_REDIS_PRIVATE_URL || true)"
gate_services_stop
stop1="$(grep -c "^pg_ctl .* stop" "$STUB_LOG" || true)"
gate_services_stop
stop2="$(grep -c "^pg_ctl .* stop" "$STUB_LOG" || true)"
printf "STOP_COUNTS=%s:%s\n" "$stop1" "$stop2"
echo STOP_OK
'
rc=0
out1="$(run_snippet "$case1" "$snippet1" 2>&1)" || rc=$?
if [ "$rc" -eq 0 ]; then ok "start dry-run exits 0"; else bad "start dry-run exit $rc: $out1"; fi
if output_has_line "$out1" "STOP_OK"; then ok "start/stop snippet completed"; else bad "start/stop snippet did not finish: $out1"; fi

summary1="$(summary_line "$out1")"
if printf '%s\n' "$summary1" | grep -Eq '^gate-services: pg=[0-9]+ redis=[0-9]+ private=[0-9]+ s3=none$'; then
  ok "summary line printed: $summary1"
else
  bad "summary line missing or malformed: '$summary1'"
fi
want "exactly one summary line printed" "$(printf '%s\n' "$out1" | grep -c '^gate-services: pg=' || true)" "1"

pg1="$(field "$summary1" pg)"
rd1="$(field "$summary1" redis)"
priv1="$(field "$summary1" private)"
ports_ok=1
for p in "$pg1" "$rd1" "$priv1"; do
  if ! check_port "$p"; then ports_ok=0; fi
done
if [ "$ports_ok" = 1 ] && [ "$pg1" != "$rd1" ] && [ "$pg1" != "$priv1" ] && [ "$rd1" != "$priv1" ]; then
  ok "selected ports are valid, distinct and never 8000: pg=$pg1 redis=$rd1 private=$priv1"
else
  bad "selected ports invalid/duplicate/8000: pg='$pg1' redis='$rd1' private='$priv1'"
fi

want "TEST_DATABASE_URL exported" "$(envval "$out1" ENV_DB)" "postgres://postgres:postgres@127.0.0.1:${pg1}/postgres"
want "REDIS_URL exported" "$(envval "$out1" ENV_REDIS)" "redis://127.0.0.1:${rd1}/"
want "TEST_REDIS_PRIVATE_URL exported" "$(envval "$out1" ENV_PRIVATE)" "redis://127.0.0.1:${priv1}/"

want "initdb called once" "$(count_of '^initdb ' "$case1/log")" "1"
want "pg_ctl start called once" "$(count_of '^pg_ctl .* start' "$case1/log")" "1"
want "redis-server started twice (shared + private)" "$(count_of '^redis-server ' "$case1/log")" "2"
want "pg_ctl start carries gate.sh's flags" \
  "$(grep -c '^pg_ctl .* -o -p [0-9][0-9]* -k .* -c fsync=off -c max_connections=300 -c listen_addresses=127.0.0.1 start$' "$case1/log" 2>/dev/null || true)" "1"
want "pg_ctl stop carries -m immediate" \
  "$(grep -c '^pg_ctl .* -m immediate stop$' "$case1/log" 2>/dev/null || true)" "1"
want "two stop() calls are idempotent (pg_ctl stop count unchanged)" \
  "$(printf '%s\n' "$out1" | sed -n 's/^STOP_COUNTS=//p' | tail -n 1)" "1:1"

if [ ! -f "$case1/state/pg.ready" ]; then
  ok "stop() stopped the started Postgres"
else
  bad "stop() left the started Postgres running"
fi

spawned_alive=0
spawned_seen=0
if [ -f "$case1/state/spawned.pids" ]; then
  while IFS= read -r sp; do
    [ -n "$sp" ] || continue
    spawned_seen=$((spawned_seen + 1))
    tries=0
    while kill -0 "$sp" 2>/dev/null && [ "$tries" -lt 30 ]; do
      sleep 0.1
      tries=$((tries + 1))
    done
    if kill -0 "$sp" 2>/dev/null; then spawned_alive=1; fi
  done < "$case1/state/spawned.pids"
fi
if [ "$spawned_seen" = 2 ] && [ "$spawned_alive" = 0 ]; then
  ok "stop() killed the two redis-server pids it started"
else
  bad "stop() redis pid cleanup (seen=$spawned_seen alive=$spawned_alive)"
fi

leftover="$(find "$case1/tmp" -mindepth 1 -print -quit 2>/dev/null || true)"
want "stop() removed started temp directories" "$leftover" ""

# ── case 1s3: RustFS S3 provisioned on a private loopback port (simulated docker/curl) ────────
case1s3="$TMP/case1s3"
EXTRA_PATH_PREFIX="$STUB_S3"
rc=0
out1s3="$(run_snippet "$case1s3" 'set -euo pipefail
source "$REPO_ROOT/scripts/ci/gate-services.sh"
gate_services_start
printf "ENV_DB=%s\n" "$(printenv TEST_DATABASE_URL || true)"
printf "ENV_REDIS=%s\n" "$(printenv REDIS_URL || true)"
printf "ENV_PRIVATE=%s\n" "$(printenv TEST_REDIS_PRIVATE_URL || true)"
printf "ENV_S3=%s\n" "$(printenv CONVEYOR_S3_ENDPOINT || true)"
printf "ENV_AK=%s\n" "$(printenv CONVEYOR_S3_ACCESS_KEY || true)"
printf "ENV_SK=%s\n" "$(printenv CONVEYOR_S3_SECRET_KEY || true)"
printf "ENV_BUCKET=%s\n" "$(printenv CONVEYOR_S3_BUCKET || true)"
gate_services_stop
echo STOP_OK
' 2>&1)" || rc=$?
EXTRA_PATH_PREFIX=""
if [ "$rc" -eq 0 ]; then ok "S3-provisioned start/stop exits 0"; else bad "S3-provisioned start/stop exit $rc: $out1s3"; fi
summary1s3="$(summary_line "$out1s3")"
if printf '%s\n' "$summary1s3" | grep -Eq '^gate-services: pg=[0-9]+ redis=[0-9]+ private=[0-9]+ s3=[0-9]+$'; then
  ok "summary line reports the S3 port: $summary1s3"
else
  bad "S3 summary missing or malformed: '$summary1s3'"
fi
pg1s3="$(field "$summary1s3" pg)"
rd1s3="$(field "$summary1s3" redis)"
priv1s3="$(field "$summary1s3" private)"
s31="$(field "$summary1s3" s3)"
all_ports_ok=1
for p in "$pg1s3" "$rd1s3" "$priv1s3" "$s31"; do
  check_port "$p" || all_ports_ok=0
done
if [ "$all_ports_ok" = 1 ] \
   && [ "$pg1s3" != "$rd1s3" ] && [ "$pg1s3" != "$priv1s3" ] && [ "$pg1s3" != "$s31" ] \
   && [ "$rd1s3" != "$priv1s3" ] && [ "$rd1s3" != "$s31" ] && [ "$priv1s3" != "$s31" ]; then
  ok "S3-provisioned run uses valid distinct non-8000 ports: pg=$pg1s3 redis=$rd1s3 private=$priv1s3 s3=$s31"
else
  bad "S3-provisioned ports invalid/duplicate/8000: pg=$pg1s3 redis=$rd1s3 private=$priv1s3 s3=$s31"
fi
want "CONVEYOR_S3_ENDPOINT exported" "$(envval "$out1s3" ENV_S3)" "http://127.0.0.1:${s31}"
want "CONVEYOR_S3_ACCESS_KEY exported" "$(envval "$out1s3" ENV_AK)" "conveyor"
want "CONVEYOR_S3_SECRET_KEY exported" "$(envval "$out1s3" ENV_SK)" "conveyor-dev-secret"
want "CONVEYOR_S3_BUCKET exported" "$(envval "$out1s3" ENV_BUCKET)" "conveyor-documents"
if grep -F -- 'docker run -d --rm --name gate-rustfs-' "$case1s3/log" | grep -qF -- "-p 127.0.0.1::9000" \
   && grep -F -- 'docker run -d --rm --name gate-rustfs-' "$case1s3/log" | grep -qF "RUSTFS_SSE_S3_MASTER_KEY=MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY=" \
   && grep -F -- 'docker run -d --rm --name gate-rustfs-' "$case1s3/log" | grep -qF "mirror.gcr.io/rustfs/rustfs:1.1.0"; then
  ok "docker run carries the RustFS image, SSE key and ephemeral loopback port bind"
else
  bad "docker run args wrong: $(grep '^docker run' "$case1s3/log" || true)"
fi
grep -qF "docker port gate-s3-container 9000/tcp" "$case1s3/log" \
  && ok "the RustFS host port is read back from Docker (no pre-picked port)" \
  || bad "docker port read-back missing: $(grep '^docker ' "$case1s3/log" | tr '\n' ' ')"
grep -qF "rc alias set ci-proof http://127.0.0.1:9000 conveyor conveyor-dev-secret" "$case1s3/log" \
  && ok "RustFS rc alias ci-proof configured" \
  || bad "RustFS rc alias setup missing: $(tr '\n' ' ' < "$case1s3/log")"
grep -qF "rc bucket create ci-proof/conveyor-documents" "$case1s3/log" \
  && ok "RustFS bucket conveyor-documents created" \
  || bad "RustFS bucket creation missing: $(tr '\n' ' ' < "$case1s3/log")"
grep -qF "curl -fsS --max-time 2 -o /dev/null http://127.0.0.1:${s31}/health" "$case1s3/log" \
  && ok "RustFS health endpoint probed with a per-probe timeout" \
  || bad "RustFS health probe missing: $(grep '^curl' "$case1s3/log" || true)"
grep -q '^docker rm -f gate-rustfs-' "$case1s3/log" \
  && ok "gate_services_stop removed the started RustFS container" \
  || bad "gate_services_stop did not remove the RustFS container"

# Hard-fail wrapper: the specific step that failed reaches the caller, the image pull retries
# through docker-pull-retry.sh, and a partial caller S3 env refuses by name.
EXTRA_PATH_PREFIX=""
case1h="$TMP/case1h"
rc=0
out1h="$(run_snippet "$case1h" 'set -euo pipefail
source "$REPO_ROOT/scripts/ci/gate-services.sh"
if gate_services_start_s3; then echo WRAPPER_UNEXPECTED_OK; fi
' 2>&1)" || rc=$?
if [ "$rc" -eq 0 ] && ! printf '%s\n' "$out1h" | grep -qF 'WRAPPER_UNEXPECTED_OK' \
   && printf '%s\n' "$out1h" | grep -qF 'docker daemon unavailable' \
   && printf '%s\n' "$out1h" | grep -qF 'CONVEYOR_S3_ENDPOINT'; then
  ok "hard-fail wrapper refuses naming the specific step (docker daemon unavailable)"
else
  bad "hard-fail wrapper reason wrong (rc=$rc): $(printf '%s' "$out1h" | tr '\n' ' ')"
fi
case1p="$TMP/case1p"
EXTRA_PATH_PREFIX="$STUB_S3_PULLFAIL"
rc=0
out1p="$(run_snippet "$case1p" 'set -euo pipefail
source "$REPO_ROOT/scripts/ci/gate-services.sh"
if gate_services_start_s3; then echo WRAPPER_UNEXPECTED_OK; fi
' GATE_S3_PULL_ATTEMPTS=2 DOCKER_PULL_BASE_DELAY=0 2>&1)" || rc=$?
EXTRA_PATH_PREFIX=""
if [ "$rc" -eq 0 ] && printf '%s\n' "$out1p" | grep -qF 'cannot pull mirror.gcr.io/rustfs/rustfs:1.1.0' \
   && printf '%s\n' "$out1p" | grep -qF 'after 2 attempt(s)' \
   && [ "$(count_of '^docker pull ' "$case1p/log")" = "2" ]; then
  ok "RustFS image pull retries through docker-pull-retry.sh and names the failed step"
else
  bad "pull-retry refusal wrong (rc=$rc, pulls=$(count_of '^docker pull ' "$case1p/log")): $(printf '%s' "$out1p" | tr '\n' ' ')"
fi
case1c="$TMP/case1c"
rc=0
out1c="$(run_snippet "$case1c" 'set -euo pipefail
source "$REPO_ROOT/scripts/ci/gate-services.sh"
if gate_services_start_s3; then echo WRAPPER_UNEXPECTED_OK; fi
' CONVEYOR_S3_ENDPOINT='http://127.0.0.1:19000' 2>&1)" || rc=$?
if [ "$rc" -eq 0 ] && printf '%s\n' "$out1c" | grep -qF 'is incomplete: set CONVEYOR_S3_ACCESS_KEY CONVEYOR_S3_SECRET_KEY CONVEYOR_S3_BUCKET' \
   && ! printf '%s\n' "$out1c" | grep -qF 'WRAPPER_UNEXPECTED_OK'; then
  ok "an incomplete caller S3 env refuses naming the missing variables"
else
  bad "incomplete caller S3 env not refused by name: $(printf '%s' "$out1c" | tr '\n' ' ')"
fi
if [ "$fail" = "$pre11" ]; then
  echo "ok: GATEFIX.1.1 unset test service URLs are provisioned and torn down: PostgreSQL 19, Redis and RustFS S3 start on private random loopback ports (none 8000); child tests receive TEST_DATABASE_URL, REDIS_URL and CONVEYOR_S3_*; gate_services_stop stops them"
else
  echo "FAIL: GATEFIX.1.1 unset test service URLs were not provisioned and torn down as the scenario requires"
fi
fi

if want_id GATEFIX.1.2; then
pre12="$fail"
# ── case 2a: reuse reachable TEST_DATABASE_URL/REDIS_URL — starts nothing ───────────────────
case2a="$TMP/case2a"
mkdir -p "$case2a/state"
: > "$case2a/state/pg.ready"
: > "$case2a/state/redis-16379.ready"
snippet2='set -euo pipefail
source "$REPO_ROOT/scripts/ci/gate-services.sh"
gate_services_start --with-s3 no
printf "ENV_DB=%s\n" "$(printenv TEST_DATABASE_URL || true)"
printf "ENV_REDIS=%s\n" "$(printenv REDIS_URL || true)"
printf "ENV_PRIVATE=%s\n" "$(printenv TEST_REDIS_PRIVATE_URL || true)"
gate_services_stop
echo STOP_OK
'
rc=0
out2a="$(run_snippet "$case2a" "$snippet2" \
  TEST_DATABASE_URL='postgres://postgres:postgres@127.0.0.1:15432/postgres' \
  REDIS_URL='redis://127.0.0.1:16379/' 2>&1)" || rc=$?
if [ "$rc" -eq 0 ]; then ok "reuse dry-run exits 0"; else bad "reuse dry-run exit $rc: $out2a"; fi
if output_has_line "$out2a" "gate-services: reusing existing TEST_DATABASE_URL/REDIS_URL"; then
  ok "reuse message printed"
else
  bad "reuse message missing: $out2a"
fi
summary2a="$(summary_line "$out2a")"
want "reuse summary reports the caller ports unchanged" \
  "$summary2a" "gate-services: pg=15432 redis=16379 private=none s3=none"
want "reuse keeps TEST_DATABASE_URL exported unchanged" \
  "$(envval "$out2a" ENV_DB)" "postgres://postgres:postgres@127.0.0.1:15432/postgres"
want "reuse keeps REDIS_URL exported unchanged" \
  "$(envval "$out2a" ENV_REDIS)" "redis://127.0.0.1:16379/"
want "reuse invents no TEST_REDIS_PRIVATE_URL" "$(envval "$out2a" ENV_PRIVATE)" ""
want "reuse starts no initdb" "$(count_of '^initdb ' "$case2a/log")" "0"
want "reuse starts no pg_ctl" "$(count_of '^pg_ctl ' "$case2a/log")" "0"
want "reuse starts no redis-server" "$(count_of '^redis-server ' "$case2a/log")" "0"
want "reuse invokes no docker" "$(count_of '^docker ' "$case2a/log")" "0"
if [ -f "$case2a/state/pg.ready" ]; then
  ok "reuse stop() leaves the caller Postgres untouched"
else
  bad "reuse stop() touched the caller Postgres"
fi

# ── case 2b: reuse also preserves CALLER private Redis and CONVEYOR_S3_ENDPOINT ──────────────
case2b="$TMP/case2b"
mkdir -p "$case2b/state"
: > "$case2b/state/pg.ready"
: > "$case2b/state/redis-16379.ready"
rc=0
out2b="$(run_snippet "$case2b" 'set -euo pipefail
source "$REPO_ROOT/scripts/ci/gate-services.sh"
gate_services_start
printf "ENV_DB=%s\n" "$(printenv TEST_DATABASE_URL || true)"
printf "ENV_REDIS=%s\n" "$(printenv REDIS_URL || true)"
printf "ENV_PRIVATE=%s\n" "$(printenv TEST_REDIS_PRIVATE_URL || true)"
printf "ENV_S3=%s\n" "$(printenv CONVEYOR_S3_ENDPOINT || true)"
gate_services_stop
echo STOP_OK
' \
  TEST_DATABASE_URL='postgres://postgres:postgres@127.0.0.1:15432/postgres' \
  REDIS_URL='redis://127.0.0.1:16379/' \
  TEST_REDIS_PRIVATE_URL='redis://127.0.0.1:16380/' \
  CONVEYOR_S3_ENDPOINT='http://127.0.0.1:19000' 2>&1)" || rc=$?
if [ "$rc" -eq 0 ]; then ok "reuse+private+S3 dry-run exits 0"; else bad "reuse+private+S3 exit $rc: $out2b"; fi
summary2b="$(summary_line "$out2b")"
want "reuse summary reports caller private Redis and S3 endpoint" \
  "$summary2b" "gate-services: pg=15432 redis=16379 private=16380 s3=19000"
want "caller TEST_REDIS_PRIVATE_URL preserved" \
  "$(envval "$out2b" ENV_PRIVATE)" "redis://127.0.0.1:16380/"
want "caller CONVEYOR_S3_ENDPOINT preserved" \
  "$(envval "$out2b" ENV_S3)" "http://127.0.0.1:19000"
want "reuse+private+S3 invokes no docker" "$(count_of '^docker ' "$case2b/log")" "0"
want "reuse+private+S3 starts no redis-server" "$(count_of '^redis-server ' "$case2b/log")" "0"
if [ "$fail" = "$pre12" ]; then
  echo "ok: GATEFIX.1.2 caller-supplied service URLs are used unchanged: TEST_DATABASE_URL, REDIS_URL, TEST_REDIS_PRIVATE_URL and CONVEYOR_S3_ENDPOINT are preserved and no Postgres, Redis or RustFS is started"
else
  echo "FAIL: GATEFIX.1.2 caller-supplied service URLs were not used unchanged"
fi
fi

if want_id GATEFIX.1.3; then
pre13="$fail"
# ── case 4: no service runtime -> named refusal before any compile ───────────────────────────
fx13="$TMP/gatefix13"
gate_fixture_setup "$fx13"
mkdir -p "$fx13/empty-pgbin"
FX_PATH_EXTRA=""
gate_fixture_run "$fx13" GATE_PG_BIN="$fx13/empty-pgbin"
out13="$FX_OUT"
if [ "$FX_RC" -ne 0 ]; then
  ok "no-runtime gate run exits non-zero (rc=$FX_RC)"
else
  bad "no-runtime gate run must refuse, but exited 0"
fi
if printf '%s\n' "$out13" | grep -qF 'Docker' && printf '%s\n' "$out13" | grep -qF 'PostgreSQL 19'; then
  ok "the refusal names the missing runtime (Docker and PostgreSQL 19)"
else
  bad "the refusal does not name the missing runtime: $out13"
fi
if printf '%s\n' "$out13" | grep -qF 'TEST_DATABASE_URL'; then
  ok "the refusal names TEST_DATABASE_URL"
else
  bad "the refusal does not name TEST_DATABASE_URL: $out13"
fi
if printf '%s\n' "$out13" | grep -qF 'REFUSED check 2b'; then
  ok "the refusal is the check 2b refusal"
else
  bad "the refusal is not named check 2b: $out13"
fi
if ! grep -Eq '^(cargo|cargo-guard) (clippy|build|test|nextest)' "$fx13/cargo.log" 2>/dev/null \
   && ! printf '%s\n' "$out13" | grep -qF 'check 1: clippy'; then
  ok "no compile started before the refusal (only the cheap fmt/metadata invariants ran)"
else
  bad "a compile started before the refusal: $(cat "$fx13/cargo.log" 2>/dev/null || true)"
fi
if [ "$fail" = "$pre13" ]; then
  echo "ok: GATEFIX.1.3 no service runtime is named before any test compile: the gate refuses with an explicit message naming the missing runtime and TEST_DATABASE_URL and does not start a compile"
else
  echo "FAIL: GATEFIX.1.3 no-runtime refusal does not match the scenario"
fi
fi

if want_id GATEFIX.1.4; then
pre14="$fail"
# ── case 5: checks 2/2b reach the tests with provisioned services and S3 env ────────────────
fx14="$TMP/gatefix14"
gate_fixture_setup "$fx14"
FX_PATH_EXTRA="$STUB_S3"
gate_fixture_run "$fx14" GATE_SERVICES_RUNTIME=native GATE_SERVICES_WITH_S3=auto
FX_PATH_EXTRA=""
out14="$FX_OUT"
if [ "$FX_RC" -eq 0 ] && printf '%s\n' "$out14" | grep -qF 'gate-affected: OK'; then
  ok "provisioned-services gate run reaches gate-affected: OK"
else
  bad "provisioned-services gate run rc=$FX_RC: $(printf '%s' "$out14" | tail -5 | tr '\n' ' ')"
fi
if printf '%s\n' "$out14" | grep -qF 'route: test -p demo-pkg --lib --tests -- --test-threads=1'; then
  ok "check 2b reaches the affected package's test route"
else
  bad "check 2b did not reach the test route: $(printf '%s' "$out14" | tail -10 | tr '\n' ' ')"
fi
if printf '%s\n' "$out14" | grep -qF 'REFUSED check 2'; then
  bad "checks 2/2b still refused for a missing TEST_DATABASE_URL"
else
  ok "checks 2 and 2b no longer refuse for a missing TEST_DATABASE_URL"
fi
tev="$(cat "$fx14/test-env.log" 2>/dev/null || true)"
if printf '%s\n' "$tev" | grep -Eq '^test-env DB=postgres://postgres:postgres@127\.0\.0\.1:[0-9]+/postgres REDIS=redis://127\.0\.0\.1:[0-9]+/ PRIVATE=redis://127\.0\.0\.1:[0-9]+/ S3=http://127\.0\.0\.1:[0-9]+ AK=conveyor SK=conveyor-dev-secret BUCKET=conveyor-documents$'; then
  ok "the deployed test saw TEST_DATABASE_URL, REDIS_URL and all four CONVEYOR_S3_* variables"
else
  bad "test environment did not carry the provisioned service URLs: $tev"
fi

# S3 unavailable is non-fatal: the gate continues without CONVEYOR_S3_*.
FX_PATH_EXTRA=""
gate_fixture_run "$fx14" GATE_SERVICES_RUNTIME=native
out14b="$FX_OUT"
if [ "$FX_RC" -eq 0 ] && printf '%s\n' "$out14b" | grep -qF 'gate-affected: OK'; then
  ok "an unavailable RustFS is non-fatal and the gate continues"
else
  bad "gate run with S3 unavailable rc=$FX_RC: $(printf '%s' "$out14b" | tail -5 | tr '\n' ' ')"
fi
tev2="$(cat "$fx14/test-env.log" 2>/dev/null || true)"
if printf '%s\n' "$tev2" | grep -Eq '^test-env DB=postgres://postgres:postgres@127\.0\.0\.1:[0-9]+/postgres REDIS=redis://127\.0\.0\.1:[0-9]+/ PRIVATE=redis://127\.0\.0\.1:[0-9]+/ S3= AK= SK= BUCKET=$'; then
  ok "without RustFS the tests run with the provisioned DB/Redis and no CONVEYOR_S3_*"
else
  bad "S3-unavailable test environment wrong: $tev2"
fi
if [ "$fail" = "$pre14" ]; then
  echo "ok: GATEFIX.1.4 checks 2 and 2b reach the tests and S3 wire tests receive CONVEYOR_S3_ENDPOINT, CONVEYOR_S3_ACCESS_KEY, CONVEYOR_S3_SECRET_KEY and CONVEYOR_S3_BUCKET; an unavailable RustFS is non-fatal and the gate continues without CONVEYOR_S3_*"
else
  echo "FAIL: GATEFIX.1.4 provisioned-services check 2/2b or S3 env does not match the scenario"
fi
fi

# ── case 3: S3 unavailable (docker missing/failing) is non-fatal ─────────────────────────────
if [ -z "$WANT" ]; then
case3="$TMP/case3"
rc=0
out3="$(run_snippet "$case3" 'set -euo pipefail
source "$REPO_ROOT/scripts/ci/gate-services.sh"
gate_services_start
printf "ENV_S3=%s\n" "$(printenv CONVEYOR_S3_ENDPOINT || true)"
gate_services_stop
echo STOP_OK
' 2>&1)" || rc=$?
if [ "$rc" -eq 0 ]; then ok "start with S3 unavailable exits 0"; else bad "S3 unavailable failed the start (exit $rc): $out3"; fi
if printf '%s\n' "$out3" | grep -qF 'gate-services: S3 unavailable (' \
   && printf '%s\n' "$out3" | grep -qF 'continuing without CONVEYOR_S3_*'; then
  ok "S3 unavailable message printed"
else
  bad "S3 unavailable message missing: $out3"
fi
summary3="$(summary_line "$out3")"
if printf '%s\n' "$summary3" | grep -Eq '^gate-services: pg=[0-9]+ redis=[0-9]+ private=[0-9]+ s3=none$'; then
  ok "summary still printed with s3=none"
else
  bad "summary malformed with S3 unavailable: '$summary3'"
fi
want "CONVEYOR_S3_ENDPOINT stays unset when S3 unavailable" "$(envval "$out3" ENV_S3)" ""
pg3="$(field "$summary3" pg)"
rd3="$(field "$summary3" redis)"
priv3="$(field "$summary3" private)"
if check_port "$pg3" && check_port "$rd3" && check_port "$priv3"; then
  ok "S3-unavailable run still selected non-8000 ports"
else
  bad "S3-unavailable ports invalid/8000: pg='$pg3' redis='$rd3' private='$priv3'"
fi
want "S3-unavailable run still starts Postgres" "$(count_of '^initdb ' "$case3/log")" "1"
want "S3-unavailable run still starts two Redis servers" "$(count_of '^redis-server ' "$case3/log")" "2"
want "S3-unavailable run probed docker once" "$(count_of '^docker info' "$case3/log")" "1"
fi

# ── S3GATE.1: the CI docs and skills tell the truth about preflight and the local S3 gate ───
if want_id S3GATE.1; then
pre_s3gate="$fail"
stale=""
grep -qE '^[[:space:]]+test_after_lint:[[:space:]]*(true|"true")[[:space:]]*$' .github/workflows/preflight.yml \
  && stale="$stale preflight.yml:test_after_lint"
grep -qF 'runs the diff-scoped affected Rust tests via' docs/plans/03-DELIVERY.md \
  && stale="$stale DELIVERY:runs-tests-via-preflight"
grep -qF 'runs conveyor.s' docs/plans/03-DELIVERY.md \
  && stale="$stale DELIVERY:affected-tests-in-preflight"
for s in .claude/skills/conveyor-ci-flow/SKILL.md .claude/skills/conveyor-git/SKILL.md .claude/skills/issue-verify/SKILL.md; do
  grep -qF 'preflight-affected-tests.sh' "$s" && stale="$stale ${s##*/}:stale-script-claim"
done
grep -qF 'preflight is LINT/COMPILE ONLY' .github/workflows/preflight.yml \
  && grep -qF 'compile/lint verdict only (fmt + clippy, no test step' docs/plans/03-DELIVERY.md \
  && [ -z "$stale" ] \
  && ok "@verify=S3GATE.1 CI docs and skills state preflight is lint/compile only with no test step" \
  || bad "@verify=S3GATE.1 stale preflight claims:$stale"
if [ "$fail" = "$pre_s3gate" ]; then
  echo "ok: S3GATE.1 CI docs and skills state preflight is lint/compile only and name the local gate as the diff-scoped test path"
else
  echo "FAIL: S3GATE.1 CI docs still claim preflight runs the affected tests"
fi
fi

if [ "$fail" -eq 0 ]; then
  echo "gate_services.sh: PASS"
  exit 0
fi
echo "gate_services.sh: FAIL" >&2
exit 1
