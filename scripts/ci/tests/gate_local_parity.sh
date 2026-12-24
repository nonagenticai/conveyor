#!/usr/bin/env bash
# gate_local_parity.sh — acceptance harness for #3332 (local pre-PR gate service + debug parity).
#
#   bash scripts/ci/tests/gate_local_parity.sh              # run GATELOCAL.1..4
#   bash scripts/ci/tests/gate_local_parity.sh GATELOCAL.1  # run one scenario
#
# Offline and mocked: a throwaway git repository copies gate-affected.sh + gate-services.sh,
# every repository check it calls is a stub, cargo/cargo-guard are stubs, and Docker is a stub
# that records its argv. No real Postgres/Redis, no compilation, no network.
#
#   @verify=GATELOCAL.1 unset test service URLs are provisioned and torn down
#   @verify=GATELOCAL.2 caller-supplied service URLs are used unchanged
#   @verify=GATELOCAL.3 no service runtime is named before any test compile
#   @verify=GATELOCAL.4 the local gate exports debug-off unless the caller overrides it
set -euo pipefail
TOP="$(git rev-parse --show-toplevel)"
cd "$TOP"

MODE="all"
for arg in "$@"; do
  case "$arg" in
    GATELOCAL.1|GATELOCAL.2|GATELOCAL.3|GATELOCAL.4) MODE="$arg" ;;
    -h|--help) sed -n '2,16p' "$0"; exit 0 ;;
    *) echo "gate_local_parity: unknown argument: $arg" >&2; exit 2 ;;
  esac
done

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
want() { # <description> <actual> <expected>
  if [ "$2" = "$3" ]; then ok "$1"; else bad "$1 (want '$3', got '$2')"; fi
}
has() { # <file> <literal>
  if [ -f "$1" ] && grep -Fq -- "$2" "$1"; then return 0; fi
  return 1
}

# ── the reusable sandbox: a throwaway repo whose every check is a stub ──────────────────────
make_sandbox() {
  SB="$(mktemp -d "${TMPDIR:-/tmp}/gate-local-parity.XXXXXX")"
  REPO="$SB/repo"
  BIN="$SB/bin"
  mkdir -p "$REPO/scripts/ci/tests" "$REPO/scripts/proof" "$REPO/docs/design/scripts" \
    "$REPO/crates/demo/src" "$REPO/crates/demo/tests" "$BIN"
  cp "$TOP/scripts/ci/gate-affected.sh" "$TOP/scripts/ci/gate-services.sh" \
    "$TOP/scripts/ci/gate-stamp.sh" "$TOP/scripts/ci/shard_s3_profile.py" \
    "$REPO/scripts/ci/"

  # check 5 stubs: every command gate-affected.sh invokes when scripts/ci/perf-budgets.py is
  # absent (the branch that skips the design-pack-only fixtures) and the Rust path runs.
  printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/scripts/ci/design-pack.sh"
  printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/scripts/ci/tests/release_fetch_retry.sh"
  printf '#!/usr/bin/env bash\nexit 1\n' > "$REPO/scripts/ci/skill_diff.sh"
  printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/scripts/ci/check-signoff.sh"
  printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/scripts/ci/tests/signoff.sh"
  printf '#!/usr/bin/env bash\nexit 0\n' > "$REPO/scripts/ci/served-spec-lock.sh"
  printf 'import sys\nsys.exit(0)\n' > "$REPO/scripts/check-migration-ledger.py"
  printf 'import sys\nsys.exit(0)\n' > "$REPO/scripts/proof/collect_units.py"
  printf 'import sys\nsys.exit(0)\n' > "$REPO/scripts/ci/check-release-fetch.py"
  printf 'process.exit(0);\n' > "$REPO/docs/design/scripts/check-docs.cjs"
  cat > "$REPO/scripts/ci/affected.sh" <<EOF
#!/usr/bin/env bash
cat "$SB/affected.txt" 2>/dev/null || true
EOF
  chmod +x "$REPO"/scripts/ci/*.sh "$REPO"/scripts/ci/tests/*.sh

  # cargo: metadata answers for the demo package and conveyor-actions with its real test
  # target `integration` (tests/all.rs carries the wire modules; Cargo.toml sets autotests =
  # false), so check 2's narrowed constant route can resolve; fmt/metadata never compile.
  cat > "$BIN/cargo" <<EOF
#!/usr/bin/env bash
case "\${1:-}" in
  metadata)
    case "\$*" in
      *--no-deps*) if [ "\${FAKE_METADATA_FAIL:-0}" = "1" ]; then exit 1; fi ;;
    esac
    printf '{"packages":[{"name":"demo-pkg","manifest_path":"$REPO/crates/demo/Cargo.toml","targets":[{"name":"demo","kind":["lib"],"src_path":"$REPO/crates/demo/src/lib.rs"}]},{"name":"conveyor-actions","manifest_path":"$REPO/crates/conveyor-actions/Cargo.toml","targets":[{"name":"lib","kind":["lib"],"src_path":"$REPO/crates/conveyor-actions/src/lib.rs"},{"name":"integration","kind":["test"],"src_path":"$REPO/crates/conveyor-actions/tests/all.rs"}]}]}\n' ;;
esac
exit 0
EOF
  # cargo-guard: logs argv AND the environment it was invoked with (the compile-child contract).
  cat > "$BIN/cargo-guard" <<EOF
#!/usr/bin/env bash
if [ "\${1:-}" = "--print-target" ]; then printf '%s\n' "$SB/target"; exit 0; fi
{
  printf 'CALL %s\n' "\$*"
  printf 'TEST_DATABASE_URL=%s\n' "\${TEST_DATABASE_URL:-}"
  printf 'REDIS_URL=%s\n' "\${REDIS_URL:-}"
  printf 'TEST_REDIS_PRIVATE_URL=%s\n' "\${TEST_REDIS_PRIVATE_URL:-}"
  printf 'CONVEYOR_S3_ENDPOINT=%s\n' "\${CONVEYOR_S3_ENDPOINT:-}"
  printf 'CONVEYOR_S3_ACCESS_KEY=%s\n' "\${CONVEYOR_S3_ACCESS_KEY:-}"
  printf 'CONVEYOR_S3_SECRET_KEY=%s\n' "\${CONVEYOR_S3_SECRET_KEY:-}"
  printf 'CONVEYOR_S3_BUCKET=%s\n' "\${CONVEYOR_S3_BUCKET:-}"
  printf 'CONVEYOR_S3_BACKEND=%s\n' "\${CONVEYOR_S3_BACKEND:-}"
  printf 'CARGO_PROFILE_DEV_DEBUG=%s\n' "\${CARGO_PROFILE_DEV_DEBUG:-}"
  printf 'CARGO_PROFILE_TEST_DEBUG=%s\n' "\${CARGO_PROFILE_TEST_DEBUG:-}"
} >> "$SB/guard-env.log"
exit 0
EOF
  printf '#!/usr/bin/env bash\nexit 0\n' > "$BIN/node"
  printf '#!/usr/bin/env bash\nexit 0\n' > "$BIN/curl"
  chmod +x "$BIN/cargo" "$BIN/cargo-guard" "$BIN/node" "$BIN/curl"

  printf 'demo-pkg\n' > "$SB/affected.txt"
  printf '[package]\nname = "demo-pkg"\nversion = "0.0.0"\n' > "$REPO/crates/demo/Cargo.toml"
  printf 'pub fn count() -> usize { 8 }\n' > "$REPO/crates/demo/src/lib.rs"
  printf 'assert_eq!(count(), 8);\n' > "$REPO/crates/demo/tests/value.rs"
  git -C "$REPO" init -q -b main
  git -C "$REPO" config user.email fixture@example.invalid
  git -C "$REPO" config user.name fixture
  git -C "$REPO" add -A
  git -C "$REPO" commit -q -m base
  git -C "$REPO" update-ref refs/remotes/origin/main "$(git -C "$REPO" rev-parse main)"
  git -C "$REPO" checkout -q -b lane
  printf 'pub fn count() -> usize { 9 }\n' > "$REPO/crates/demo/src/lib.rs"
  git -C "$REPO" add -A
  git -C "$REPO" commit -q -m head
}

# Fake Docker: info answers per FAKE_DOCKER_INFO_RC; run allocates cidN and records argv;
# port maps the standard container ports; rm -f is recorded for teardown assertions.
write_docker_stub() {
  cat > "$BIN/docker" <<'EOF'
#!/usr/bin/env bash
printf '%s\n' "$*" >> "$FAKE_DOCKER_CALLS"
case "${1:-}" in
  info) exit "${FAKE_DOCKER_INFO_RC:-0}" ;;
  run)
    n="$(cat "$FAKE_DOCKER_COUNT" 2>/dev/null || echo 0)"
    n=$((n + 1))
    echo "$n" > "$FAKE_DOCKER_COUNT"
    case "$*" in
      *postgres:19*) port=15432 ;;
      *rustfs*) port=19000 ;;
      *)
        r="$(cat "$FAKE_DOCKER_REDIS_COUNT" 2>/dev/null || echo 0)"
        r=$((r + 1))
        echo "$r" > "$FAKE_DOCKER_REDIS_COUNT"
        if [ "$r" -eq 1 ]; then port=16379; else port=16380; fi
        ;;
    esac
    printf 'cid%s %s\n' "$n" "$port" >> "$FAKE_DOCKER_PORTS"
    echo "cid$n"
    ;;
  exec) exit 0 ;;
  port)
    awk -v cid="$2" '$1 == cid { print "127.0.0.1:" $2 }' "$FAKE_DOCKER_PORTS"
    ;;
  rm) printf '%s\n' "$*" >> "$FAKE_DOCKER_CLEANUP" ;;
esac
exit 0
EOF
  chmod +x "$BIN/docker"
}

run_gate_affected() { # extra env assignments after `--`? simply reads globals set by caller
  local rc=0
  ( cd "$REPO" && env \
      -u BASE -u HEAD -u GATE_AFFECTED_REMOTE -u GATE_FULL_REMOTE -u GATE_REMOTE_INNER \
      -u MERGE_GATE_NEXTEST -u NEXTEST_BIN -u GATE_NATIVE_SERVICES -u GATE_SERVICES_RUNTIME \
      -u TEST_DATABASE_URL -u REDIS_URL -u TEST_REDIS_PRIVATE_URL \
      -u CONVEYOR_S3_ENDPOINT -u CONVEYOR_S3_ACCESS_KEY -u CONVEYOR_S3_SECRET_KEY -u CONVEYOR_S3_BUCKET \
      -u CONVEYOR_S3_BACKEND \
      -u CARGO_PROFILE_DEV_DEBUG -u CARGO_PROFILE_TEST_DEBUG \
      PATH="$BIN:$PATH" \
      CARGO_GUARD="$BIN/cargo-guard" \
      GATE_LOCAL_NEXTEST=0 \
      GATE_PG_BIN="$SB/no-postgresql-19" \
      FAKE_DOCKER_CALLS="$SB/docker-calls" \
      FAKE_DOCKER_CLEANUP="$SB/docker-cleanup" \
      FAKE_DOCKER_COUNT="$SB/docker-count" \
      FAKE_DOCKER_PORTS="$SB/docker-ports" \
      FAKE_DOCKER_REDIS_COUNT="$SB/docker-redis-count" \
      "$@" \
      bash scripts/ci/gate-affected.sh --no-fetch ) > "$SB/out.log" 2>&1 || rc=$?
  return "$rc"
}

sandbox_cleanup() { [ -n "${SB:-}" ] && rm -rf "$SB"; SB=""; }
reset_fake_state() {
  rm -f "$SB/guard-env.log" "$SB/docker-calls" "$SB/docker-count" "$SB/docker-cleanup" \
    "$SB/docker-ports" "$SB/docker-redis-count"
}

# ── GATELOCAL.1 ──────────────────────────────────────────────────────────────────────────────
scenario_1() {
  make_sandbox
  write_docker_stub
  local rc=0
  run_gate_affected || rc=$?
  [ "$rc" -eq 0 ] && ok "GATELOCAL.1 gate passes with provisioned services" \
    || { bad "GATELOCAL.1 gate exit $rc"; cat "$SB/out.log"; }
  has "$SB/docker-calls" 'run -d --rm -e POSTGRES_PASSWORD=postgres --tmpfs /var/lib/postgresql -p 127.0.0.1::5432 postgres:19' \
    && ok "GATELOCAL.1 starts PostgreSQL 19 on a private loopback port" \
    || bad "GATELOCAL.1 did not start postgres:19 on 127.0.0.1::5432"
  has "$SB/docker-calls" 'run -d --rm --tmpfs /data -p 127.0.0.1::6379 library/redis:8.10.1-alpine' \
    && ok "GATELOCAL.1 starts Redis on a private loopback port" \
    || bad "GATELOCAL.1 did not start Redis on 127.0.0.1::6379"
  has "$SB/guard-env.log" 'TEST_DATABASE_URL=postgres://postgres:postgres@127.0.0.1:15432/postgres' \
    && ok "GATELOCAL.1 child tests receive TEST_DATABASE_URL for the ephemeral Postgres" \
    || bad "GATELOCAL.1 child tests did not receive the ephemeral TEST_DATABASE_URL"
  has "$SB/guard-env.log" 'REDIS_URL=redis://127.0.0.1:16379/' \
    && ok "GATELOCAL.1 child tests receive REDIS_URL for the ephemeral Redis" \
    || bad "GATELOCAL.1 child tests did not receive the ephemeral REDIS_URL"
  want "GATELOCAL.1 starts a private Redis beside the shared one" \
    "$(grep -c 'library/redis:8.10.1-alpine' "$SB/docker-calls" 2>/dev/null || true)" "2"
  has "$SB/guard-env.log" 'TEST_REDIS_PRIVATE_URL=redis://127.0.0.1:16380/' \
    && ok "GATELOCAL.1 child tests receive TEST_REDIS_PRIVATE_URL for the private Redis" \
    || bad "GATELOCAL.1 child tests did not receive the ephemeral TEST_REDIS_PRIVATE_URL"
  has "$SB/docker-cleanup" 'rm -f cid1' && has "$SB/docker-cleanup" 'rm -f cid2' \
    && has "$SB/docker-cleanup" 'rm -f cid3' \
    && ok "GATELOCAL.1 services are stopped when the gate exits" \
    || bad "GATELOCAL.1 services were not torn down ($(tr '\n' ' ' < "$SB/docker-cleanup" 2>/dev/null || true))"
  if has "$SB/docker-calls" 'rustfs' || grep -Eq '^CONVEYOR_S3_ENDPOINT=.+' "$SB/guard-env.log" 2>/dev/null; then
    bad "GATELOCAL.1 started or exported S3 for a selection that does not need it"
  else
    ok "GATELOCAL.1 starts no RustFS when the selection does not run the S3 wire tests"
  fi

  # A conveyor-actions selection runs s3_wire/tool_job_storage: with caller DB/Redis only, the
  # gate provisions RustFS, exports CONVEYOR_S3_* to the tests and removes the container.
  printf 'conveyor-actions\n' > "$SB/affected.txt"
  reset_fake_state
  local caller_db="postgres://caller:secret@127.0.0.1:5999/caller"
  local caller_redis="redis://127.0.0.1:5998/7"
  rc=0
  run_gate_affected TEST_DATABASE_URL="$caller_db" REDIS_URL="$caller_redis" || rc=$?
  [ "$rc" -eq 0 ] && ok "GATELOCAL.1 conveyor-actions selection passes with provisioned RustFS" \
    || { bad "GATELOCAL.1 conveyor-actions exit $rc"; cat "$SB/out.log"; }
  has "$SB/docker-calls" 'rustfs/rustfs:1.1.0' \
    && ok "GATELOCAL.1 conveyor-actions starts the RustFS S3 wire endpoint" \
    || bad "GATELOCAL.1 conveyor-actions did not start RustFS"
  grep -Eq '^CONVEYOR_S3_ENDPOINT=http://127\.0\.0\.1:[0-9]+$' "$SB/guard-env.log" \
    && has "$SB/guard-env.log" 'CONVEYOR_S3_BUCKET=conveyor-documents' \
    && ok "GATELOCAL.1 child tests receive CONVEYOR_S3_ENDPOINT and bucket for RustFS" \
    || bad "GATELOCAL.1 child tests did not receive the RustFS S3 env"
  has "$SB/docker-cleanup" 'rm -f gate-rustfs-' \
    && ok "GATELOCAL.1 RustFS is stopped when the gate exits" \
    || bad "GATELOCAL.1 RustFS was not torn down ($(tr '\n' ' ' < "$SB/docker-cleanup" 2>/dev/null || true))"

  # Check 2's narrowed constant route can select the real `integration` target that carries
  # the wire modules: the S3 decision must come from that exact selection
  # (scripts/ci/shard_s3_profile.py), not only from the affected closure. Rebuild the history
  # so a const moved 42 -> 99 while tests/all.rs still names MAX_ITEMS 42.
  git -C "$REPO" checkout -q main
  mkdir -p "$REPO/crates/conveyor-actions/src" "$REPO/crates/conveyor-actions/tests"
  printf 'pub const MAX_ITEMS: usize = 42;\n' > "$REPO/crates/conveyor-actions/src/lib.rs"
  printf 'mod s3_wire;\nmod tool_job_storage;\n#[test]\nfn wire() { assert_eq!(MAX_ITEMS, 42); }\n' \
    > "$REPO/crates/conveyor-actions/tests/all.rs"
  git -C "$REPO" add -A
  git -C "$REPO" commit -q -m "const base"
  git -C "$REPO" update-ref refs/remotes/origin/main HEAD
  git -C "$REPO" checkout -q -b const-lane main
  printf 'pub const MAX_ITEMS: usize = 99;\n' > "$REPO/crates/conveyor-actions/src/lib.rs"
  git -C "$REPO" add -A
  git -C "$REPO" commit -q -m "const head"
  : > "$SB/affected.txt"
  reset_fake_state
  rc=0
  run_gate_affected TEST_DATABASE_URL="$caller_db" REDIS_URL="$caller_redis" || rc=$?
  [ "$rc" -eq 0 ] && ok "GATELOCAL.1 check-2 integration constant route passes with provisioned RustFS" \
    || { bad "GATELOCAL.1 check-2 integration exit $rc"; tail -20 "$SB/out.log"; }
  has "$SB/guard-env.log" 'CALL test -p conveyor-actions --test integration -- --test-threads=1' \
    && ok "GATELOCAL.1 check-2 runs only the matched integration target" \
    || bad "GATELOCAL.1 check-2 did not run only the matched integration target ($(grep '^CALL' "$SB/guard-env.log" 2>/dev/null || true))"
  has "$SB/docker-calls" 'rustfs/rustfs:1.1.0' \
    && has "$SB/guard-env.log" 'CONVEYOR_S3_ENDPOINT=http://127.0.0.1:19000' \
    && ok "GATELOCAL.1 check-2 integration selection starts RustFS and exports CONVEYOR_S3_*" \
    || bad "GATELOCAL.1 check-2 integration selection did not provision RustFS"
  has "$SB/docker-cleanup" 'rm -f gate-rustfs-' \
    && ok "GATELOCAL.1 check-2 RustFS is stopped when the gate exits" \
    || bad "GATELOCAL.1 check-2 RustFS was not torn down"

  # The shared predicate models the real Cargo shape: conveyor-actions' `integration` target
  # carries the wire modules (autotests=false, tests/all.rs); another package's `integration`
  # target does not, and another conveyor-actions target does not.
  s3p="$TOP/scripts/ci/shard_s3_profile.py"
  if printf '%s\n' '-p conveyor-actions --test integration' | python3 -I "$s3p"; then
    ok "GATELOCAL.1 predicate: conveyor-actions --test integration needs S3"
  else
    bad "GATELOCAL.1 predicate missed conveyor-actions --test integration"
  fi
  if printf '%s\n' '-p conveyor-actions --test detached_handler' | python3 -I "$s3p"; then
    bad "GATELOCAL.1 predicate over-selected S3 for an unrelated conveyor-actions target"
  else
    ok "GATELOCAL.1 predicate: another conveyor-actions target needs no S3"
  fi
  if printf '%s\n' '-p conveyor-api --test integration' | python3 -I "$s3p"; then
    bad "GATELOCAL.1 predicate matched another package's integration target"
  else
    ok "GATELOCAL.1 predicate: another package's integration target needs no S3"
  fi
  if printf '%s\n' '-p conveyor-actions' | python3 -I "$s3p"; then
    ok "GATELOCAL.1 predicate: whole conveyor-actions package needs S3"
  else
    bad "GATELOCAL.1 predicate missed the whole conveyor-actions package"
  fi

  # An incomplete caller S3 endpoint refuses by name before any compile, not inside Rust.
  : > "$SB/affected.txt"
  reset_fake_state
  rc=0
  run_gate_affected TEST_DATABASE_URL="$caller_db" REDIS_URL="$caller_redis" \
    CONVEYOR_S3_ENDPOINT="http://127.0.0.1:19000" || rc=$?
  [ "$rc" -ne 0 ] && has "$SB/out.log" 'is incomplete' \
    && has "$SB/out.log" 'CONVEYOR_S3_ACCESS_KEY' \
    && ok "GATELOCAL.1 incomplete caller S3 env refuses by name" \
    || bad "GATELOCAL.1 incomplete caller S3 env was not refused by name (rc=$rc)"
  if [ -s "$SB/guard-env.log" ]; then
    bad "GATELOCAL.1 incomplete caller S3 env started a compile"
  else
    ok "GATELOCAL.1 incomplete caller S3 env refuses before compile"
  fi

  # Fallback route: when const_test_specs cannot map the matched files (metadata unavailable),
  # check 2 runs the affected closure's packages; the S3 decision must follow that selection too.
  printf 'conveyor-actions\n' > "$SB/affected.txt"
  reset_fake_state
  rc=0
  run_gate_affected TEST_DATABASE_URL="$caller_db" REDIS_URL="$caller_redis" FAKE_METADATA_FAIL=1 || rc=$?
  [ "$rc" -eq 0 ] && ok "GATELOCAL.1 check-2 fallback selection passes with provisioned RustFS" \
    || { bad "GATELOCAL.1 check-2 fallback exit $rc"; tail -20 "$SB/out.log"; }
  has "$SB/guard-env.log" 'CALL test -p conveyor-actions --lib --tests -- --test-threads=1' \
    && ok "GATELOCAL.1 check-2 fallback runs the affected closure's package" \
    || bad "GATELOCAL.1 check-2 fallback did not run the affected closure's package"
  has "$SB/docker-calls" 'rustfs/rustfs:1.1.0' \
    && has "$SB/guard-env.log" 'CONVEYOR_S3_ENDPOINT=http://127.0.0.1:19000' \
    && ok "GATELOCAL.1 check-2 fallback selecting conveyor-actions provisions RustFS" \
    || bad "GATELOCAL.1 check-2 fallback selection did not provision RustFS"
  sandbox_cleanup
}

# ── GATELOCAL.2 ──────────────────────────────────────────────────────────────────────────────
scenario_2() {
  make_sandbox
  write_docker_stub
  local caller_db="postgres://caller:secret@127.0.0.1:5999/caller"
  local caller_redis="redis://127.0.0.1:5998/7"
  local rc=0
  run_gate_affected TEST_DATABASE_URL="$caller_db" REDIS_URL="$caller_redis" || rc=$?
  [ "$rc" -eq 0 ] && ok "GATELOCAL.2 gate passes with caller URLs" \
    || { bad "GATELOCAL.2 gate exit $rc"; cat "$SB/out.log"; }
  if [ -s "$SB/docker-calls" ]; then
    bad "GATELOCAL.2 started a service runtime ($(tr '\n' ' ' < "$SB/docker-calls"))"
  else
    ok "GATELOCAL.2 starts no Postgres or Redis"
  fi
  has "$SB/guard-env.log" "TEST_DATABASE_URL=$caller_db" \
    && ok "GATELOCAL.2 child tests receive the caller TEST_DATABASE_URL unchanged" \
    || bad "GATELOCAL.2 TEST_DATABASE_URL was changed or missing"
  has "$SB/guard-env.log" "REDIS_URL=$caller_redis" \
    && ok "GATELOCAL.2 child tests receive the caller REDIS_URL unchanged" \
    || bad "GATELOCAL.2 REDIS_URL was changed or missing"
  if grep -qx 'TEST_REDIS_PRIVATE_URL=' "$SB/guard-env.log"; then
    ok "GATELOCAL.2 starts no private Redis when both caller URLs are set"
  else
    bad "GATELOCAL.2 started or invented TEST_REDIS_PRIVATE_URL with caller URLs"
  fi

  # A caller-supplied private Redis URL is preserved unchanged; no service starts.
  reset_fake_state
  local caller_priv="redis://127.0.0.1:5997/9"
  rc=0
  run_gate_affected TEST_DATABASE_URL="$caller_db" REDIS_URL="$caller_redis" \
    TEST_REDIS_PRIVATE_URL="$caller_priv" || rc=$?
  [ "$rc" -eq 0 ] && ok "GATELOCAL.2 gate passes with a caller TEST_REDIS_PRIVATE_URL" \
    || { bad "GATELOCAL.2 caller-private gate exit $rc"; cat "$SB/out.log"; }
  if [ -s "$SB/docker-calls" ]; then
    bad "GATELOCAL.2 started a service runtime with caller private Redis ($(tr '\n' ' ' < "$SB/docker-calls"))"
  else
    ok "GATELOCAL.2 starts no service with caller private Redis"
  fi
  has "$SB/guard-env.log" "TEST_REDIS_PRIVATE_URL=$caller_priv" \
    && ok "GATELOCAL.2 keeps the caller TEST_REDIS_PRIVATE_URL unchanged" \
    || bad "GATELOCAL.2 TEST_REDIS_PRIVATE_URL was changed or missing"

  # Partial caller env: TEST_DATABASE_URL set, REDIS_URL unset -> Redis and its private companion
  # are provisioned; the caller URL is used unchanged.
  reset_fake_state
  rc=0
  run_gate_affected TEST_DATABASE_URL="$caller_db" || rc=$?
  [ "$rc" -eq 0 ] && ok "GATELOCAL.2 gate passes with only a caller TEST_DATABASE_URL" \
    || { bad "GATELOCAL.2 partial-env gate exit $rc"; cat "$SB/out.log"; }
  if has "$SB/docker-calls" 'postgres:19'; then
    bad "GATELOCAL.2 partial-env started PostgreSQL despite caller TEST_DATABASE_URL"
  else
    ok "GATELOCAL.2 partial-env starts no Postgres"
  fi
  has "$SB/docker-calls" 'library/redis:8.10.1-alpine' \
    && ok "GATELOCAL.2 partial-env provisions Redis when REDIS_URL is unset" \
    || bad "GATELOCAL.2 partial-env did not provision Redis when REDIS_URL is unset"
  want "GATELOCAL.2 partial-env provisions the private Redis companion" \
    "$(grep -c 'library/redis:8.10.1-alpine' "$SB/docker-calls" 2>/dev/null || true)" "2"
  has "$SB/guard-env.log" "TEST_DATABASE_URL=$caller_db" \
    && ok "GATELOCAL.2 partial-env keeps the caller TEST_DATABASE_URL unchanged" \
    || bad "GATELOCAL.2 partial-env TEST_DATABASE_URL was changed or missing"
  has "$SB/guard-env.log" 'REDIS_URL=redis://127.0.0.1:16379/' \
    && ok "GATELOCAL.2 partial-env child tests receive the ephemeral REDIS_URL" \
    || bad "GATELOCAL.2 partial-env child tests did not receive the ephemeral REDIS_URL"
  has "$SB/guard-env.log" 'TEST_REDIS_PRIVATE_URL=redis://127.0.0.1:16380/' \
    && ok "GATELOCAL.2 partial-env child tests receive the ephemeral TEST_REDIS_PRIVATE_URL" \
    || bad "GATELOCAL.2 partial-env child tests did not receive the ephemeral TEST_REDIS_PRIVATE_URL"

  # Partial caller env with a caller private Redis URL: the private URL wins and only the shared
  # Redis is provisioned.
  reset_fake_state
  rc=0
  run_gate_affected TEST_DATABASE_URL="$caller_db" \
    TEST_REDIS_PRIVATE_URL="$caller_priv" || rc=$?
  [ "$rc" -eq 0 ] && ok "GATELOCAL.2 partial-env passes with caller private Redis" \
    || { bad "GATELOCAL.2 partial-env+private gate exit $rc"; cat "$SB/out.log"; }
  want "GATELOCAL.2 partial-env+private starts only the shared Redis" \
    "$(grep -c 'library/redis:8.10.1-alpine' "$SB/docker-calls" 2>/dev/null || true)" "1"
  has "$SB/guard-env.log" "TEST_REDIS_PRIVATE_URL=$caller_priv" \
    && ok "GATELOCAL.2 partial-env+private keeps the caller TEST_REDIS_PRIVATE_URL" \
    || bad "GATELOCAL.2 partial-env+private TEST_REDIS_PRIVATE_URL was changed or missing"

  # Mirror case: REDIS_URL set, TEST_DATABASE_URL unset -> only PostgreSQL is provisioned.
  reset_fake_state
  rc=0
  run_gate_affected REDIS_URL="$caller_redis" || rc=$?
  [ "$rc" -eq 0 ] && ok "GATELOCAL.2 gate passes with only a caller REDIS_URL" \
    || { bad "GATELOCAL.2 partial-env (redis) gate exit $rc"; cat "$SB/out.log"; }
  has "$SB/docker-calls" 'postgres:19' \
    && ok "GATELOCAL.2 partial-env (redis) provisions PostgreSQL when TEST_DATABASE_URL is unset" \
    || bad "GATELOCAL.2 partial-env (redis) did not provision PostgreSQL when TEST_DATABASE_URL is unset"
  if has "$SB/docker-calls" 'library/redis:8.10.1-alpine'; then
    bad "GATELOCAL.2 partial-env (redis) started Redis despite caller REDIS_URL"
  else
    ok "GATELOCAL.2 partial-env (redis) starts no Redis"
  fi
  has "$SB/guard-env.log" "REDIS_URL=$caller_redis" \
    && ok "GATELOCAL.2 partial-env (redis) keeps the caller REDIS_URL unchanged" \
    || bad "GATELOCAL.2 partial-env (redis) REDIS_URL was changed or missing"
  has "$SB/guard-env.log" 'TEST_DATABASE_URL=postgres://postgres:postgres@127.0.0.1:15432/postgres' \
    && ok "GATELOCAL.2 partial-env (redis) child tests receive the ephemeral TEST_DATABASE_URL" \
    || bad "GATELOCAL.2 partial-env (redis) child tests did not receive the ephemeral TEST_DATABASE_URL"
  if grep -qx 'TEST_REDIS_PRIVATE_URL=' "$SB/guard-env.log"; then
    ok "GATELOCAL.2 partial-env (redis) starts no private Redis"
  else
    bad "GATELOCAL.2 partial-env (redis) invented TEST_REDIS_PRIVATE_URL"
  fi

  # Caller S3 endpoint on a conveyor-actions selection is used unchanged; no RustFS starts.
  printf 'conveyor-actions\n' > "$SB/affected.txt"
  reset_fake_state
  rc=0
  run_gate_affected TEST_DATABASE_URL="$caller_db" REDIS_URL="$caller_redis" \
    TEST_REDIS_PRIVATE_URL="$caller_priv" \
    CONVEYOR_S3_ENDPOINT="http://s3.caller.example:9300" \
    CONVEYOR_S3_ACCESS_KEY="caller-key" CONVEYOR_S3_SECRET_KEY="caller-secret" \
    CONVEYOR_S3_BUCKET="caller-bucket" CONVEYOR_S3_BACKEND=memory || rc=$?
  [ "$rc" -eq 0 ] && ok "GATELOCAL.2 conveyor-actions passes with caller S3" \
    || { bad "GATELOCAL.2 caller-S3 gate exit $rc"; cat "$SB/out.log"; }
  if [ -s "$SB/docker-calls" ]; then
    bad "GATELOCAL.2 started a service runtime with caller S3 ($(tr '\n' ' ' < "$SB/docker-calls"))"
  else
    ok "GATELOCAL.2 starts no RustFS with caller S3"
  fi
  has "$SB/guard-env.log" 'CONVEYOR_S3_ENDPOINT=http://s3.caller.example:9300' \
    && has "$SB/guard-env.log" 'CONVEYOR_S3_BUCKET=caller-bucket' \
    && ok "GATELOCAL.2 keeps caller S3 env unchanged" \
    || bad "GATELOCAL.2 changed or lost caller S3 env"
  grep -qx 'CONVEYOR_S3_BACKEND=' "$SB/guard-env.log" \
    && ok "GATELOCAL.2 clears an inherited CONVEYOR_S3_BACKEND beside the caller S3 endpoint" \
    || bad "GATELOCAL.2 left CONVEYOR_S3_BACKEND set beside the caller S3 endpoint"
  sandbox_cleanup
}

# ── GATELOCAL.3 ──────────────────────────────────────────────────────────────────────────────
scenario_3() {
  make_sandbox
  write_docker_stub
  local rc=0
  # docker info fails; GATE_PG_BIN points at a nonexistent directory -> neither runtime exists.
  run_gate_affected FAKE_DOCKER_INFO_RC=1 || rc=$?
  [ "$rc" -ne 0 ] && ok "GATELOCAL.3 gate refuses without a service runtime" \
    || bad "GATELOCAL.3 gate must refuse without a service runtime"
  has "$SB/out.log" 'REFUSED check 2b' \
    && ok "GATELOCAL.3 refusal names the affected-test check" \
    || bad "GATELOCAL.3 refusal line missing: $(tail -5 "$SB/out.log" 2>/dev/null || true)"
  has "$SB/out.log" 'Docker' && has "$SB/out.log" 'PostgreSQL 19' \
    && ok "GATELOCAL.3 message names the missing runtimes" \
    || bad "GATELOCAL.3 message does not name Docker and native PostgreSQL 19"
  has "$SB/out.log" 'TEST_DATABASE_URL' \
    && ok "GATELOCAL.3 message names the variable to set" \
    || bad "GATELOCAL.3 message does not name TEST_DATABASE_URL"
  if [ -s "$SB/guard-env.log" ]; then
    bad "GATELOCAL.3 started a compile/cargo-guard call before refusing"
  else
    ok "GATELOCAL.3 does not start a compile"
  fi
  if grep -q '^run ' "$SB/docker-calls" 2>/dev/null; then
    bad "GATELOCAL.3 started a Docker container"
  else
    ok "GATELOCAL.3 started no container"
  fi

  # conveyor-actions needs the S3 wire endpoint: with caller DB/Redis but Docker unavailable and
  # no caller S3, the gate refuses by name before any compile.
  printf 'conveyor-actions\n' > "$SB/affected.txt"
  reset_fake_state
  rc=0
  run_gate_affected FAKE_DOCKER_INFO_RC=1 \
    TEST_DATABASE_URL="postgres://caller:secret@127.0.0.1:5999/caller" \
    REDIS_URL="redis://127.0.0.1:5998/7" || rc=$?
  [ "$rc" -ne 0 ] && ok "GATELOCAL.3 conveyor-actions refuses without Docker or caller S3" \
    || bad "GATELOCAL.3 conveyor-actions must refuse without Docker or caller S3"
  has "$SB/out.log" 'REFUSED check 2b' \
    && has "$SB/out.log" 'S3-compatible endpoint' \
    && has "$SB/out.log" 'CONVEYOR_S3_ENDPOINT' \
    && ok "GATELOCAL.3 S3 refusal names the check, the endpoint and the variable" \
    || bad "GATELOCAL.3 S3 refusal message: $(tail -5 "$SB/out.log" 2>/dev/null || true)"
  if [ -s "$SB/guard-env.log" ]; then
    bad "GATELOCAL.3 S3 refusal started a compile before refusing"
  else
    ok "GATELOCAL.3 S3 refusal does not start a compile"
  fi
  if grep -q '^run ' "$SB/docker-calls" 2>/dev/null; then
    bad "GATELOCAL.3 S3 refusal started a Docker container"
  else
    ok "GATELOCAL.3 S3 refusal started no container"
  fi
  sandbox_cleanup
}

# ── GATELOCAL.4 ──────────────────────────────────────────────────────────────────────────────
scenario_4() {
  local rc db="postgres://caller:secret@127.0.0.1:5999/caller" redis="redis://127.0.0.1:5998/7"

  # gate-affected.sh route + compile child environment, clean defaults.
  make_sandbox
  write_docker_stub
  rc=0
  run_gate_affected TEST_DATABASE_URL="$db" REDIS_URL="$redis" || rc=$?
  [ "$rc" -eq 0 ] && ok "GATELOCAL.4 gate-affected runs with default profile" \
    || { bad "GATELOCAL.4 gate-affected exit $rc"; cat "$SB/out.log"; }
  has "$SB/out.log" 'debug profile: CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0' \
    && ok "GATELOCAL.4 gate-affected route states both debug-off defaults" \
    || bad "GATELOCAL.4 gate-affected route lacks the debug profile"
  has "$SB/guard-env.log" 'CARGO_PROFILE_DEV_DEBUG=0' && has "$SB/guard-env.log" 'CARGO_PROFILE_TEST_DEBUG=0' \
    && ok "GATELOCAL.4 gate-affected exports debug-off to the compile" \
    || bad "GATELOCAL.4 compile child did not receive debug-off defaults"

  # Caller override preserved.
  rm -f "$SB/guard-env.log"
  rc=0
  run_gate_affected CARGO_PROFILE_DEV_DEBUG=1 CARGO_PROFILE_TEST_DEBUG=2 \
    TEST_DATABASE_URL="$db" REDIS_URL="$redis" || rc=$?
  [ "$rc" -eq 0 ] && ok "GATELOCAL.4 gate-affected runs with caller profile override" \
    || { bad "GATELOCAL.4 gate-affected override exit $rc"; cat "$SB/out.log"; }
  has "$SB/out.log" 'debug profile: CARGO_PROFILE_DEV_DEBUG=1 CARGO_PROFILE_TEST_DEBUG=2' \
    && ok "GATELOCAL.4 gate-affected route preserves the caller profile" \
    || bad "GATELOCAL.4 gate-affected route overwrote the caller profile"
  has "$SB/guard-env.log" 'CARGO_PROFILE_DEV_DEBUG=1' && has "$SB/guard-env.log" 'CARGO_PROFILE_TEST_DEBUG=2' \
    && ok "GATELOCAL.4 gate-affected exports the caller's non-zero values" \
    || bad "GATELOCAL.4 compile child did not receive the caller override"
  sandbox_cleanup

  # gate.sh --print-route (no compile): default and override.
  local gout=""
  gout="$(cd "$TOP" && env -u CARGO_PROFILE_DEV_DEBUG -u CARGO_PROFILE_TEST_DEBUG \
    bash scripts/ci/gate.sh --print-route 2>&1)"
  case "$gout" in
    *"debug profile: CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0"*)
      ok "GATELOCAL.4 gate.sh route states both debug-off defaults" ;;
    *) bad "GATELOCAL.4 gate.sh route lacks debug-off defaults: $gout" ;;
  esac
  gout="$(cd "$TOP" && env CARGO_PROFILE_DEV_DEBUG=1 CARGO_PROFILE_TEST_DEBUG=2 \
    bash scripts/ci/gate.sh --print-route 2>&1)"
  case "$gout" in
    *"debug profile: CARGO_PROFILE_DEV_DEBUG=1 CARGO_PROFILE_TEST_DEBUG=2"*)
      ok "GATELOCAL.4 gate.sh preserves a caller profile" ;;
    *) bad "GATELOCAL.4 gate.sh overwrote a caller profile: $gout" ;;
  esac

  # Both scripts export the defaults (so the compile children inherit them).
  for script in "$TOP/scripts/ci/gate-affected.sh" "$TOP/scripts/ci/gate.sh"; do
    local missing=""
    for variable in CARGO_PROFILE_DEV_DEBUG CARGO_PROFILE_TEST_DEBUG; do
      grep -Fq "export $variable=\"\${$variable:-0}\"" "$script" \
        || missing="$missing $variable"
    done
    if [ -z "$missing" ]; then
      ok "GATELOCAL.4 $(basename "$script") exports both debug defaults"
    else
      bad "GATELOCAL.4 $(basename "$script") lacks export(s):$missing"
    fi
  done
}

case "$MODE" in
  GATELOCAL.1) scenario_1 ;;
  GATELOCAL.2) scenario_2 ;;
  GATELOCAL.3) scenario_3 ;;
  GATELOCAL.4) scenario_4 ;;
  all) scenario_1; scenario_2; scenario_3; scenario_4 ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "gate_local_parity: FAILED" >&2
  exit 1
fi
echo "gate_local_parity: OK"
