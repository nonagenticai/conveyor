#!/usr/bin/env bash
# Fixture for scripts/ci/gate-remote-full.sh, scripts/ci/gate-remote-full-runner.sh,
# gate.sh --native-services/--no-fetch/--require-betterleaks, the offline parity checks in
# gate-affected.sh check 5, and the docs/fixture registration.
#
# Offline: fake ssh, fake service binaries, a local bare remote and stub repo scripts; no
# network, no Docker, no cargo compile, no real Postgres/Redis. Runs under bash 3.2 too.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
TOP="$PWD"
unset BASE HEAD GATE_REMOTE_INNER GATE_FULL_REMOTE GATE_NEXTEST_THREADS FAKE_BETTERLEAKS_VERSION
unset GATE_REMOTE_SSH GATE_REMOTE_URL FAKE_GATE_RC FAKE_FAIL_CHECK FAKE_SSH_RC
unset GATE_REMOTE_HOST GATE_REMOTE_TASK GATE_REMOTE_QUEUE
unset CARGO_GUARD CARGO_GUARD_JOBS CARGO_GUARD_MAX_PARALLEL CARGO_GUARD_TIMEOUT
unset CARGO_GUARD_MIN_FREE_GB CARGO_GUARD_DEBUG CARGO_TARGET_DIR

SB="$(mktemp -d "${TMPDIR:-/tmp}/gate-remote-full-test.XXXXXX")"
trap 'rm -rf "$SB"' EXIT

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
make_dead_pid() {
  local p i
  for i in 1 2 3 4 5; do
    /bin/sh -c 'exit 0' &
    p=$!
    wait "$p" 2>/dev/null || true
    if ! kill -0 "$p" 2>/dev/null; then printf '%s\n' "$p"; return 0; fi
  done
  printf '999999\n'
}

CLEAN_PATH="/usr/bin:/bin:/usr/sbin:/sbin"
BIN="$SB/bin"
BIN_BL="$SB/bin-bl"
PGBIN="$SB/pgbin"
mkdir -p "$BIN" "$BIN_BL" "$PGBIN"

# ── shared fake host binaries ─────────────────────────────────────────────────────────────────
cat > "$BIN/cargo" <<'EOF'
#!/usr/bin/env bash
printf '%s\n' "$*" >> "$FAKE_CARGO_CALLS"
exit 0
EOF
cat > "$BIN/cargo-guard" <<'EOF'
#!/usr/bin/env bash
if [ "${1:-}" = "--print-target" ]; then printf '%s\n' "$FAKE_TARGET"; exit 0; fi
printf '%s\n' "$*" >> "$FAKE_GUARD_CALLS"
exit 0
EOF
cat > "$BIN/cargo-nextest" <<'EOF'
#!/usr/bin/env bash
echo "cargo-nextest 0.9.152"
exit 0
EOF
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
  port)
    awk -v cid="$2" '$1 == cid { print "127.0.0.1:" $2 }' "$FAKE_DOCKER_PORTS"
    ;;
esac
exit 0
EOF
cat > "$BIN/curl" <<'EOF'
#!/usr/bin/env bash
exit 0
EOF
cat > "$BIN/redis-server" <<'EOF'
#!/usr/bin/env bash
printf '%s\n' "$*" >> "$FAKE_REDIS_CALLS"
port=""; pidfile=""; prev=""
for a in "$@"; do
  case "$prev" in
    --port) port="$a" ;;
    --pidfile) pidfile="$a" ;;
  esac
  prev="$a"
done
[ -n "$port" ] && printf '%s\n' "$port" >> "$FAKE_REDIS_PORTS"
[ -n "$pidfile" ] && printf '%s\n' "$$" > "$pidfile"
exit 0
EOF
cat > "$BIN/redis-cli" <<'EOF'
#!/usr/bin/env bash
echo "PONG"
exit 0
EOF
cat > "$BIN/node" <<'EOF'
#!/usr/bin/env bash
exit 0
EOF
cat > "$BIN/ssh" <<'EOF'
#!/usr/bin/env bash
if [ -f "$FAKE_SSH_UNREACHABLE" ]; then exit 255; fi
last=""
for a in "$@"; do last="$a"; done
printf '%s\n' "$last" > "$FAKE_SSH_LAST"
if [ "$last" = "true" ]; then exit 0; fi
cat > "$FAKE_SSH_STDIN"
echo "fake-remote-full-gate ran"
exit "$(cat "$FAKE_SSH_RC" 2>/dev/null || echo 0)"
EOF
cat > "$BIN_BL/betterleaks" <<'EOF'
#!/usr/bin/env bash
if [ "${1:-}" = "version" ]; then
  printf '%s\n' "${FAKE_BETTERLEAKS_VERSION:-1.10.1}"
  exit 0
fi
printf '%s\n' "$*" >> "$FAKE_BETTERLEAKS_CALLS"
exit "${FAKE_BETTERLEAKS_RC:-0}"
EOF
chmod +x "$BIN"/* "$BIN_BL"/*

# Fake postgresql@19 bin directory (GATE_PG_BIN points here in native-services mode).
for f in initdb pg_ctl pg_isready postgres; do
  cat > "$PGBIN/$f" <<EOF
#!/usr/bin/env bash
printf '%s\n' "$f \$*" >> "\$FAKE_PG_CALLS"
exit 0
EOF
  chmod +x "$PGBIN/$f"
done

# Test env defaults.
export FAKE_GUARD_CALLS="$SB/guard-calls"
export FAKE_CARGO_CALLS="$SB/cargo-calls"
export FAKE_DOCKER_CALLS="$SB/docker-calls"
export FAKE_DOCKER_COUNT="$SB/docker-count"
export FAKE_DOCKER_PORTS="$SB/docker-ports"
export FAKE_DOCKER_REDIS_COUNT="$SB/docker-redis-count"
export FAKE_REDIS_CALLS="$SB/redis-calls"
export FAKE_REDIS_PORTS="$SB/redis-ports"
export FAKE_BETTERLEAKS_CALLS="$SB/betterleaks-calls"
export FAKE_PG_CALLS="$SB/pg-calls"
export FAKE_TARGET="$SB/target"

reset_markers() {
  rm -f "$FAKE_GUARD_CALLS" "$FAKE_CARGO_CALLS" "$FAKE_DOCKER_CALLS" "$FAKE_DOCKER_COUNT" \
    "$FAKE_DOCKER_PORTS" "$FAKE_DOCKER_REDIS_COUNT" \
    "$FAKE_REDIS_CALLS" "$FAKE_REDIS_PORTS" "$FAKE_BETTERLEAKS_CALLS" "$FAKE_PG_CALLS" \
    "$SB/design-pack-args" "$SB/ratchet-calls" "$SB/registry-calls"
}

# ── the gate.sh sandbox repository ────────────────────────────────────────────────────────────
REPO="$SB/repo"
mkdir -p "$REPO/scripts/ci/tests" "$REPO/scripts/proof" "$REPO/docs/design/scripts" \
  "$REPO/docs/design/data" "$REPO/.claude/hooks/tests"

write_stub() { printf '%s\n' "$2" > "$1"; }
write_stub "$REPO/scripts/ci/design-pack.sh" '#!/usr/bin/env bash
printf "%s\n" "$*" >> "$FAKE_DESIGN_PACK_ARGS"
exit 0'
write_stub "$REPO/scripts/ci/check-release-fetch.py" 'import sys
sys.exit(0)'
write_stub "$REPO/scripts/ci/tests/release_fetch_retry.sh" '#!/usr/bin/env bash
exit 0'
write_stub "$REPO/scripts/ci/tests/workflow_cancel_guard.sh" '#!/usr/bin/env bash
exit 0'
write_stub "$REPO/scripts/check-skills.py" 'import sys
sys.exit(0)'
write_stub "$REPO/scripts/ci/tests/skills_contract.sh" '#!/usr/bin/env bash
exit 0'
write_stub "$REPO/scripts/ci/perf-budgets.py" 'import sys
sys.exit(0)'
write_stub "$REPO/scripts/ci/tests/gate_text.sh" '#!/usr/bin/env bash
exit 0'
write_stub "$REPO/scripts/ci/served-spec-lock.sh" '#!/usr/bin/env bash
exit 0'
write_stub "$REPO/scripts/check-egress.py" 'import sys
sys.exit(0)'
write_stub "$REPO/scripts/ci/no-private-refs.sh" '#!/usr/bin/env bash
exit 0'
write_stub "$REPO/scripts/check-evidence-ratchet.py" 'import os, sys
with open(os.environ["FAKE_RATCHET_CALLS"], "a") as fh:
    fh.write(" ".join(sys.argv[1:]) + "\n")
sys.exit(0)'
write_stub "$REPO/scripts/check-registry-invariants.py" 'import os, sys
with open(os.environ["FAKE_REGISTRY_CALLS"], "a") as fh:
    fh.write(" ".join(sys.argv[1:]) + "\n")
sys.exit(0)'
write_stub "$REPO/.claude/hooks/tests/test-guards.py" 'import sys
sys.exit(0)'
cp "$TOP/scripts/ci/gate.sh" "$TOP/scripts/ci/gate-services.sh" "$REPO/scripts/ci/"
chmod +x "$REPO"/scripts/ci/*.sh "$REPO"/scripts/ci/tests/*.sh

git -C "$REPO" init -q -b main
git -C "$REPO" config user.email fixture@example.invalid
git -C "$REPO" config user.name fixture
printf 'standards\n' > "$REPO/docs/design/data/standards.js"
printf 'one\n' > "$REPO/tracked.txt"
printf '*.stamp\n' > "$REPO/.gitignore"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m base
BASE_SHA="$(git -C "$REPO" rev-parse HEAD)"
git -C "$REPO" update-ref refs/remotes/origin/main "$BASE_SHA"
git -C "$REPO" checkout -q -b issue
printf 'two\n' >> "$REPO/tracked.txt"
git -C "$REPO" add -A
git -C "$REPO" commit -q -m head
HEAD_SHA="$(git -C "$REPO" rev-parse HEAD)"
git -C "$REPO" checkout -q issue

# Copy the real wrapper/runner so gate.sh's opt-in route can exec it.
cp "$TOP/scripts/ci/gate-remote-full.sh" "$TOP/scripts/ci/gate-remote-full-runner.sh" "$REPO/scripts/ci/"
chmod +x "$REPO/scripts/ci/gate-remote-full.sh" "$REPO/scripts/ci/gate-remote-full-runner.sh"

export FAKE_DESIGN_PACK_ARGS="$SB/design-pack-args"
export FAKE_RATCHET_CALLS="$SB/ratchet-calls"
export FAKE_REGISTRY_CALLS="$SB/registry-calls"
export GATE_PG_BIN="$PGBIN"
export FAKE_TARGET="$SB/target"

run_gate_sandbox() { # $1 = PATH prefix; rest = gate.sh args
  local path_prefix="$1"; shift
  case " $* " in
    *" --native-services "*)
      # --native-services promises no Docker; the S3 wire proof needs a caller-supplied endpoint.
      ( cd "$REPO" && env PATH="$path_prefix:$CLEAN_PATH" CARGO_GUARD="$BIN/cargo-guard" \
          CONVEYOR_S3_ENDPOINT="http://s3.caller.example:9300" \
          CONVEYOR_S3_ACCESS_KEY=caller-key CONVEYOR_S3_SECRET_KEY=caller-secret \
          CONVEYOR_S3_BUCKET=caller-bucket \
          bash scripts/ci/gate.sh "$@" )
      ;;
    *)
      ( cd "$REPO" && env -u CONVEYOR_S3_ENDPOINT -u CONVEYOR_S3_ACCESS_KEY \
          -u CONVEYOR_S3_SECRET_KEY -u CONVEYOR_S3_BUCKET \
          PATH="$path_prefix:$CLEAN_PATH" CARGO_GUARD="$BIN/cargo-guard" \
          bash scripts/ci/gate.sh "$@" )
      ;;
  esac
}

# 1. Local Docker default path is unchanged: no native flag uses Docker services, betterleaks
#    absent is skipped, design-pack gets plain --data, nextest has no test-thread cap.
# @verify=gate-remote-full.8
reset_markers
out="$(run_gate_sandbox "$BIN" 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "default gate path exits 0" || { bad "default gate path exit $rc: $out"; }
case "$out" in *"gate: OK"*) ok "default gate reached gate: OK" ;; *) bad "default gate did not print gate: OK" ;; esac
runs="$(grep -c '^run ' "$FAKE_DOCKER_CALLS" 2>/dev/null || true)"
[ "$runs" -eq 4 ] && ok "default path starts four Docker services (PG + 2 Redis + RustFS)" || bad "default path Docker run count $runs"
case "$out" in *"TEST_DATABASE_URL=postgres://postgres:postgres@127.0.0.1:15432/postgres"*) ok "default path uses Docker PG port" ;; *) bad "default path PG URL missing" ;; esac
case "$out" in *"REDIS_URL=redis://127.0.0.1:16379/"*) ok "default path uses Docker Redis port" ;; *) bad "default path Redis URL missing" ;; esac
case "$out" in *"TEST_REDIS_PRIVATE_URL=redis://127.0.0.1:16380/"*) ok "default path uses Docker private Redis port" ;; *) bad "default path private Redis URL missing" ;; esac
case "$out" in *"CONVEYOR_S3_ENDPOINT=http://127.0.0.1:"*) ok "default path exports the Docker RustFS S3 endpoint" ;; *) bad "default path S3 endpoint missing" ;; esac
[ ! -s "$FAKE_PG_CALLS" ] && ok "default path runs no native postgres binary" || bad "default path touched native postgres"
[ ! -s "$FAKE_REDIS_CALLS" ] && ok "default path runs no native redis-server" || bad "default path touched native redis"
[ "$(cat "$FAKE_DESIGN_PACK_ARGS")" = "--data" ] && ok "default path design-pack is online --data" || bad "default design-pack args: $(cat "$FAKE_DESIGN_PACK_ARGS")"
case "$out" in *"skip: betterleaks not installed"*) ok "default path still skips absent betterleaks" ;; *) bad "default path did not skip absent betterleaks" ;; esac
if grep -q 'nextest run --no-tests=fail --color never --locked$' "$FAKE_GUARD_CALLS" 2>/dev/null; then
  ok "default nextest has no test-thread cap"
else
  bad "default nextest invocation: $(grep nextest "$FAKE_GUARD_CALLS" 2>/dev/null || true)"
fi

# 2. Native-services mode: no Docker, ephemeral PostgreSQL 19 + two Redis servers, offline
#    design-pack, bounded nextest threads, gate.sh's offline parity checks, betterleaks 1.10.1.
# @verify=gate-remote-full.6
reset_markers
out="$( export GATE_NEXTEST_THREADS=2; run_gate_sandbox "$BIN:$BIN_BL" --native-services --no-fetch 2>&1 )" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "native-services gate exits 0" || { bad "native-services exit $rc: $out"; }
case "$out" in *"gate: OK"*) ok "native-services gate reached gate: OK" ;; *) bad "native-services did not print gate: OK" ;; esac
[ ! -s "$FAKE_DOCKER_CALLS" ] && ok "native-services mode invokes no Docker" || bad "native-services invoked docker: $(cat "$FAKE_DOCKER_CALLS")"
case "$out" in *"using caller-supplied CONVEYOR_S3_ENDPOINT=http://s3.caller.example:9300 unchanged"*) ok "native-services uses the caller S3 endpoint unchanged" ;; *) bad "native-services did not keep the caller S3 endpoint" ;; esac
grep -q '^initdb ' "$FAKE_PG_CALLS" 2>/dev/null && ok "native mode runs initdb" || bad "native mode did not run initdb"
grep -q '^pg_ctl .*start' "$FAKE_PG_CALLS" 2>/dev/null && ok "native mode starts PostgreSQL via pg_ctl" || bad "native mode did not start pg_ctl"
if [ -f "$FAKE_REDIS_PORTS" ] && [ "$(wc -l < "$FAKE_REDIS_PORTS" | tr -d ' ')" = "2" ]; then
  ok "native mode starts two Redis servers"
else
  bad "native mode Redis count: $(cat "$FAKE_REDIS_PORTS" 2>/dev/null || true)"
fi
rd_port="$(sed -n '1p' "$FAKE_REDIS_PORTS")"
rp_port="$(sed -n '2p' "$FAKE_REDIS_PORTS")"
pg_port="$(sed -n 's/.*-p \([0-9][0-9]*\).*/\1/p' "$FAKE_PG_CALLS" | head -1)"
[ "$rd_port" != "$rp_port" ] && ok "native Redis instances use distinct ports" || bad "native Redis ports equal: $rd_port/$rp_port"
case "$out" in *"REDIS_URL=redis://127.0.0.1:${rd_port}/"*) ok "REDIS_URL names the first native Redis port" ;; *) bad "REDIS_URL missing port $rd_port" ;; esac
case "$out" in *"TEST_REDIS_PRIVATE_URL=redis://127.0.0.1:${rp_port}/"*) ok "TEST_REDIS_PRIVATE_URL names the second native Redis port" ;; *) bad "TEST_REDIS_PRIVATE_URL missing port $rp_port" ;; esac
case "$out" in *"TEST_DATABASE_URL=postgres://postgres:postgres@127.0.0.1:${pg_port}/postgres"*) ok "TEST_DATABASE_URL names the native PostgreSQL port" ;; *) bad "TEST_DATABASE_URL missing native PG port $pg_port" ;; esac
[ "$(cat "$FAKE_DESIGN_PACK_ARGS")" = "--data --no-fetch" ] && ok "gate.sh --no-fetch passes offline design-pack" || bad "native design-pack args: $(cat "$FAKE_DESIGN_PACK_ARGS")"
# design-pack --no-fetch builds from local refs: fetch-design-pack --offline + build-design-pack --no-fetch.
DPSB="$SB/dp-offline"
mkdir -p "$DPSB/scripts/ci"
cp "$TOP/scripts/ci/design-pack.sh" "$DPSB/scripts/ci/design-pack.sh"
printf '#!/usr/bin/env bash\nprintf "fetch %%s\\n" "$*" >> "%s/calls"\n' "$DPSB" > "$DPSB/scripts/ci/fetch-design-pack.sh"
printf '#!/usr/bin/env bash\nprintf "build %%s\\n" "$*" >> "%s/calls"\n' "$DPSB" > "$DPSB/scripts/ci/build-design-pack.sh"
chmod +x "$DPSB/scripts/ci/fetch-design-pack.sh" "$DPSB/scripts/ci/build-design-pack.sh"
git -C "$DPSB" init -q
( cd "$DPSB" && DESIGN_PACK_LIB_ONLY=1 bash -c 'source scripts/ci/design-pack.sh; NO_FETCH=1; build_pack' ) >/dev/null 2>&1
if grep -q '^fetch --offline$' "$DPSB/calls" 2>/dev/null && grep -q '^build --no-fetch$' "$DPSB/calls" 2>/dev/null; then
  ok "design-pack --no-fetch materialises from local refs only (offline fetch + no-fetch build)"
else
  bad "design-pack offline calls: $(cat "$DPSB/calls" 2>/dev/null || true)"
fi
grep -q -- '-j 2' "$FAKE_GUARD_CALLS" 2>/dev/null && ok "bounded nextest threads passed (-j 2)" || bad "nextest missing -j 2"
grep -q '^dir --redact' "$FAKE_BETTERLEAKS_CALLS" 2>/dev/null && ok "native mode runs betterleaks 1.10.1 scan" || bad "betterleaks scan not run"
grep -q '^--base origin/main' "$FAKE_RATCHET_CALLS" 2>/dev/null && ok "gate.sh runs the evidence ratchet" || bad "evidence ratchet not run: $(cat "$FAKE_RATCHET_CALLS" 2>/dev/null || true)"
grep -q '^--repo \. --quiet' "$FAKE_REGISTRY_CALLS" 2>/dev/null && ok "gate.sh runs registry invariants" || bad "registry invariants not run"

# --native-services with no caller S3: when Docker is available the RustFS endpoint starts
# through it (the remote gate path), and the gate still passes; when Docker is unavailable the
# gate refuses by name before any service starts.
reset_markers
no_s3_out="$(cd "$REPO" && env -u CONVEYOR_S3_ENDPOINT -u CONVEYOR_S3_ACCESS_KEY -u CONVEYOR_S3_SECRET_KEY -u CONVEYOR_S3_BUCKET \
  PATH="$BIN:$BIN_BL:$CLEAN_PATH" CARGO_GUARD="$BIN/cargo-guard" bash scripts/ci/gate.sh --native-services --no-fetch 2>&1)" && no_s3_rc=0 || no_s3_rc=$?
if [ "$no_s3_rc" -eq 0 ] \
   && grep -q '^run .*rustfs/rustfs' "$FAKE_DOCKER_CALLS" 2>/dev/null \
   && printf '%s' "$no_s3_out" | grep -q 'CONVEYOR_S3_ENDPOINT=http://127.0.0.1:'; then
  ok "native-services without caller S3 starts RustFS through Docker when Docker is available"
else
  bad "native-services Docker RustFS rc=$no_s3_rc docker=$(tr '\n' ' ' < "$FAKE_DOCKER_CALLS" 2>/dev/null) out=$(printf '%s' "$no_s3_out" | tr '\n' ' ' | head -c 300)"
fi
reset_markers
no_s3_out="$(cd "$REPO" && env -u CONVEYOR_S3_ENDPOINT -u CONVEYOR_S3_ACCESS_KEY -u CONVEYOR_S3_SECRET_KEY -u CONVEYOR_S3_BUCKET \
  FAKE_DOCKER_INFO_RC=1 \
  PATH="$BIN:$BIN_BL:$CLEAN_PATH" CARGO_GUARD="$BIN/cargo-guard" bash scripts/ci/gate.sh --native-services --no-fetch 2>&1)" && no_s3_rc=0 || no_s3_rc=$?
if [ "$no_s3_rc" -ne 0 ] && printf '%s' "$no_s3_out" | grep -q 'neither Docker nor CONVEYOR_S3_ENDPOINT is available' \
   && [ ! -s "$FAKE_REDIS_PORTS" ] && [ ! -s "$FAKE_PG_CALLS" ]; then
  ok "native-services without caller S3 or Docker refuses by name before services start"
else
  bad "native-services no S3/no Docker rc=$no_s3_rc redis=$(cat "$FAKE_REDIS_PORTS" 2>/dev/null | wc -l | tr -d ' ') out=$(printf '%s' "$no_s3_out" | tr '\n' ' ' | head -c 300)"
fi

# 3. betterleaks requirement: remote/native path refuses missing or wrong version; --require-betterleaks
#    enforces it without native services too; and the provision stream checks 1.10.1.
# @verify=gate-remote-full.7
reset_markers
out="$(run_gate_sandbox "$BIN" --native-services --no-fetch 2>&1)" && rc=0 || rc=$?
[ "$rc" -ne 0 ] && ok "native mode without betterleaks exits non-zero" || bad "native mode without betterleaks must fail"
case "$out" in *"missing betterleaks 1.10.1"*) ok "missing-betterleaks refusal names 1.10.1" ;; *) bad "missing betterleaks message: $out" ;; esac
out="$( export FAKE_BETTERLEAKS_VERSION=1.9.0; run_gate_sandbox "$BIN:$BIN_BL" --native-services --no-fetch 2>&1 )" && rc=0 || rc=$?
[ "$rc" -ne 0 ] && ok "native mode with wrong betterleaks version exits non-zero" || bad "wrong betterleaks version must fail"
case "$out" in *"betterleaks 1.10.1 is required"*) ok "wrong-version refusal names 1.10.1" ;; *) bad "wrong betterleaks message: $out" ;; esac
out="$(run_gate_sandbox "$BIN" --require-betterleaks 2>&1)" && rc=0 || rc=$?
[ "$rc" -ne 0 ] && ok "--require-betterleaks refuses absent betterleaks" || bad "--require-betterleaks must fail without betterleaks"
case "$out" in *"missing betterleaks 1.10.1"*) ok "--require-betterleaks refusal names 1.10.1" ;; *) bad "--require-betterleaks message: $out" ;; esac

# 4. Opt-in routing in gate.sh: GATE_FULL_REMOTE routes; --print-route and the inner sentinel
#    stay local; without the variable the local gate runs (checked in case 1).
# @verify=gate-remote-full.1
REMOTE="$SB/remote.git"
git init -q --bare "$REMOTE"
export GATE_REMOTE_SSH="$BIN/ssh"
export GATE_REMOTE_URL="$REMOTE"
export FAKE_SSH_RC="$SB/ssh-rc"
export FAKE_SSH_STDIN="$SB/ssh-stdin"
export FAKE_SSH_UNREACHABLE="$SB/ssh-unreachable"
export FAKE_SSH_LAST="$SB/ssh-last"
printf '0\n' > "$FAKE_SSH_RC"

out="$( export GATE_FULL_REMOTE=stubhost; run_gate_sandbox "$BIN:$BIN_BL" 2>&1 )" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "GATE_FULL_REMOTE routed to the remote wrapper (exit 0)" || bad "routed gate exit $rc: $out"
case "$out" in *"fake-remote-full-gate ran"*) ok "routed gate ran the remote wrapper" ;; *) bad "routed gate output: $out" ;; esac
[ "$(git --git-dir="$REMOTE" rev-parse refs/gate/head)" = "$HEAD_SHA" ] && ok "routed gate pushed exact HEAD" || bad "routed gate refs/gate/head mismatch"
[ "$(git --git-dir="$REMOTE" rev-parse refs/gate/base)" = "$BASE_SHA" ] && ok "routed gate pushed pinned BASE" || bad "routed gate refs/gate/base mismatch"

out="$( export GATE_FULL_REMOTE=stubhost; run_gate_sandbox "$BIN:$BIN_BL" --print-route 2>&1 )" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "--print-route stays local under GATE_FULL_REMOTE" || bad "--print-route exit $rc"
case "$out" in *"fake-remote-full-gate ran"*) bad "--print-route was routed" ;; *) ok "--print-route did not route" ;; esac
case "$out" in *"build route:"*) ok "--print-route printed the local build route" ;; *) bad "--print-route output: $out" ;; esac

out="$( export GATE_FULL_REMOTE=stubhost GATE_REMOTE_INNER=1; run_gate_sandbox "$BIN" 2>&1 )" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "inner sentinel ran the local gate" || bad "inner sentinel exit $rc: $out"
case "$out" in *"fake-remote-full-gate ran"*) bad "inner sentinel routed remotely" ;; *) ok "inner sentinel did not route" ;; esac
case "$out" in *"gate: OK"*) ok "inner sentinel reached the local gate verdict" ;; *) bad "inner sentinel output: $out" ;; esac

# 5. Wrapper transport contract: pinned refs, dirty refusal, unreachable failure closed,
#    --task gate, unknown task refusal, provision stream checks betterleaks.
# @verify=gate-remote-full.2
reset_markers
# design-pack-live ref is pushed too.
git -C "$REPO" update-ref refs/heads/design-pack-live "$BASE_SHA"
DPL_SHA="$(git -C "$REPO" rev-parse refs/heads/design-pack-live)"
git -C "$REPO" update-ref refs/remotes/origin/main "$HEAD_SHA"
out="$(cd "$REPO" && env BASE="$BASE_SHA" PATH="$BIN:$CLEAN_PATH" \
  GATE_REMOTE_SSH="$BIN/ssh" GATE_REMOTE_URL="$REMOTE" \
  bash scripts/ci/gate-remote-full.sh --host stubhost --task gate 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "wrapper --task gate exits 0" || bad "wrapper exit $rc: $out"
[ "$(git --git-dir="$REMOTE" rev-parse refs/gate/head)" = "$HEAD_SHA" ] && ok "wrapper pushed exact HEAD" || bad "refs/gate/head mismatch"
[ "$(git --git-dir="$REMOTE" rev-parse refs/gate/main)" = "$HEAD_SHA" ] && ok "wrapper pushed origin/main sha" || bad "refs/gate/main mismatch"
[ "$(git --git-dir="$REMOTE" rev-parse refs/heads/design-pack-live)" = "$DPL_SHA" ] && ok "wrapper pushed design-pack-live" || bad "design-pack-live not pushed"
[ "$(git --git-dir="$REMOTE" rev-parse refs/gate/base)" = "$BASE_SHA" ] && ok "wrapper pushed pinned BASE when it differs from main" || bad "refs/gate/base mismatch"
git -C "$REPO" update-ref refs/remotes/origin/main "$BASE_SHA"

out="$(cd "$REPO" && env PATH="$BIN:$CLEAN_PATH" \
  bash scripts/ci/gate-remote-full.sh --host stubhost --task affected 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 2 ] && ok "wrapper refuses unknown --task (2)" || bad "unknown task exit $rc"

# Provision stream names betterleaks 1.10.1 and the pinned toolchain.
rm -f "$FAKE_SSH_STDIN"
out="$(cd "$REPO" && env PATH="$BIN:$CLEAN_PATH" \
  GATE_REMOTE_SSH="$BIN/ssh" GATE_REMOTE_URL="$REMOTE" \
  bash scripts/ci/gate-remote-full.sh --host stubhost --provision 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "wrapper --provision streams and returns host verdict" || bad "provision exit $rc: $out"
grep -q 'betterleaks' "$FAKE_SSH_STDIN" 2>/dev/null && ok "provision stream checks betterleaks" || bad "provision stream lacks betterleaks check"
grep -q '1.10.1' "$FAKE_SSH_LAST" 2>/dev/null && ok "provision command requires betterleaks 1.10.1" || bad "provision command lacks 1.10.1"

# Dirty tracked tree is refused before any transfer.
# @verify=gate-remote-full.4
printf 'dirty\n' >> "$REPO/tracked.txt"
out="$(cd "$REPO" && env PATH="$BIN:$CLEAN_PATH" \
  GATE_REMOTE_SSH="$BIN/ssh" GATE_REMOTE_URL="$REMOTE" \
  bash scripts/ci/gate-remote-full.sh --host stubhost 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 2 ] && ok "dirty tracked tree refused (2)" || bad "dirty tree exit $rc"
case "$out" in *"tracked changes present"*) ok "dirty refusal names the cause" ;; *) bad "dirty refusal message: $out" ;; esac
git -C "$REPO" checkout -q -- tracked.txt

# Unreachable host fails closed (69), never falls back to a local gate.
# @verify=gate-remote-full.5
touch "$FAKE_SSH_UNREACHABLE"
out="$(cd "$REPO" && env PATH="$BIN:$CLEAN_PATH" \
  GATE_REMOTE_SSH="$BIN/ssh" GATE_REMOTE_URL="$REMOTE" \
  bash scripts/ci/gate-remote-full.sh --host stubhost 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 69 ] && ok "unreachable host exits 69" || bad "unreachable exit $rc"
case "$out" in *"cannot reach stubhost"*) ok "unreachable message names the host" ;; *) bad "unreachable message: $out" ;; esac
case "$out" in *"gate: OK"*) bad "unreachable host ran the local gate" ;; *) ok "unreachable host did not fall back locally" ;; esac
rm -f "$FAKE_SSH_UNREACHABLE"

# Exact exit-code propagation through the wrapper (1 and 75).
printf '1\n' > "$FAKE_SSH_RC"
out="$(cd "$REPO" && env PATH="$BIN:$CLEAN_PATH" \
  GATE_REMOTE_SSH="$BIN/ssh" GATE_REMOTE_URL="$REMOTE" \
  bash scripts/ci/gate-remote-full.sh --host stubhost 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 1 ] && ok "wrapper propagates exit 1" || bad "expected exit 1, got $rc"
printf '75\n' > "$FAKE_SSH_RC"
out="$(cd "$REPO" && env PATH="$BIN:$CLEAN_PATH" \
  GATE_REMOTE_SSH="$BIN/ssh" GATE_REMOTE_URL="$REMOTE" \
  bash scripts/ci/gate-remote-full.sh --host stubhost 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 75 ] && ok "wrapper propagates GATE BUSY exit 75" || bad "expected exit 75, got $rc"
printf '0\n' > "$FAKE_SSH_RC"

# 6. Runner direct: exact HEAD checkout, host stamp cleared, bounded env, one-gate lock, exit codes.
# @verify=gate-remote-full.3
HOME_SB="$SB/home"
GATE_RUN="$HOME_SB/gate/conveyor"
mkdir -p "$GATE_RUN/scripts/ci" "$HOME_SB/.claude/scripts" "$HOME_SB/gate/logs"
cat > "$HOME_SB/.claude/scripts/cargo-guard.py" <<'EOF'
#!/usr/bin/env bash
echo "$FAKE_TARGET"
exit 0
EOF
chmod +x "$HOME_SB/.claude/scripts/cargo-guard.py"
cat > "$GATE_RUN/scripts/ci/gate.sh" <<'EOF'
#!/usr/bin/env bash
{
  echo "args:$*"
  echo "BASE=${BASE:-}"
  echo "HEAD=${HEAD:-}"
  echo "CARGO_GUARD_JOBS=${CARGO_GUARD_JOBS:-}"
  echo "GATE_NEXTEST_THREADS=${GATE_NEXTEST_THREADS:-}"
  echo "CARGO_GUARD=${CARGO_GUARD:-}"
  echo "CARGO_GUARD_MAX_PARALLEL=${CARGO_GUARD_MAX_PARALLEL:-}"
  echo "GATE_REMOTE_INNER=${GATE_REMOTE_INNER:-}"
  echo "GATE_FULL_REMOTE=${GATE_FULL_REMOTE:-}"
  echo "TASK_ARG_1=$1"
} >> "$HOME/gate/run.log"
if [ -n "${FAKE_GATE_STEAL_PID:-}" ]; then
  printf '%s\n' "$FAKE_GATE_STEAL_PID" > "$HOME/gate/conveyor.lock/pid"
fi
exit "${FAKE_GATE_RC:-0}"
EOF
chmod +x "$GATE_RUN/scripts/ci/gate.sh"
git -C "$GATE_RUN" init -q -b main
git -C "$GATE_RUN" config user.email fixture@example.invalid
git -C "$GATE_RUN" config user.name fixture
git -C "$GATE_RUN" add -A
git -C "$GATE_RUN" commit -q -m runner-base
RUN_SHA="$(git -C "$GATE_RUN" rev-parse HEAD)"
RUNNER_SCRIPT="$TOP/scripts/ci/gate-remote-full-runner.sh"

run_runner() { # runner args after <repo-name>; optional env exported by the caller
  env -u CARGO_GUARD -u CARGO_GUARD_JOBS -u CARGO_GUARD_MAX_PARALLEL -u CARGO_GUARD_TIMEOUT \
    -u CARGO_GUARD_MIN_FREE_GB -u GATE_NEXTEST_THREADS -u GATE_FULL_REMOTE \
    HOME="$HOME_SB" FAKE_TARGET="$SB/target" bash "$RUNNER_SCRIPT" conveyor "$@"
}

rm -f "$HOME_SB/gate/run.log"
printf '%s %s\n' "$RUN_SHA" 123 > "$GATE_RUN/.git/conveyor-gate-ok"
out="$( export FAKE_GATE_RC=0; run_runner "$RUN_SHA" "$RUN_SHA" "$RUN_SHA" 1 gate 2>&1 )" && rc=0 || rc=$?
case "$rc" in
  0) ok "runner exits 0 on a passing gate" ;;
  *) bad "runner exit $rc: $out" ;;
esac
[ -f "$HOME_SB/gate/run.log" ] || bad "runner never invoked gate.sh"
grep -q '^args:--native-services --no-fetch$' "$HOME_SB/gate/run.log" 2>/dev/null && ok "runner invokes gate.sh --native-services --no-fetch" || bad "runner args: $(cat "$HOME_SB/gate/run.log" 2>/dev/null)"
grep -q '^CARGO_GUARD_JOBS=2$' "$HOME_SB/gate/run.log" 2>/dev/null && ok "runner caps CARGO_GUARD_JOBS=2" || bad "CARGO_GUARD_JOBS cap missing"
grep -q '^GATE_NEXTEST_THREADS=2$' "$HOME_SB/gate/run.log" 2>/dev/null && ok "runner caps nextest concurrency at 2" || bad "nextest concurrency cap missing"
grep -q "^CARGO_GUARD=$HOME_SB/.claude/scripts/cargo-guard.py$" "$HOME_SB/gate/run.log" 2>/dev/null && ok "runner exports the host cargo-guard" || bad "runner CARGO_GUARD: $(grep CARGO_GUARD= "$HOME_SB/gate/run.log" 2>/dev/null)"
grep -q '^GATE_REMOTE_INNER=1$' "$HOME_SB/gate/run.log" 2>/dev/null && ok "runner sets the inner sentinel" || bad "inner sentinel missing"
grep -q "^BASE=$RUN_SHA$" "$HOME_SB/gate/run.log" 2>/dev/null && grep -q "^HEAD=$RUN_SHA$" "$HOME_SB/gate/run.log" 2>/dev/null && ok "runner passes BASE and HEAD" || bad "runner BASE/HEAD not exported"
[ ! -f "$GATE_RUN/.git/conveyor-gate-ok" ] && ok "runner clears the host-side gate stamp" || bad "runner left the host stamp"
[ ! -d "$HOME_SB/gate/conveyor.lock" ] && ok "runner releases the lock on exit" || bad "runner left the lock"
case "$out" in *"GATE_REMOTE_RC=0"*) ok "runner reports GATE_REMOTE_RC=0" ;; *) bad "runner output: $out" ;; esac

rm -f "$HOME_SB/gate/run.log"
out="$( export FAKE_GATE_RC=7; run_runner "$RUN_SHA" "$RUN_SHA" "$RUN_SHA" 1 gate 2>&1 )" && rc=0 || rc=$?
[ "$rc" -eq 7 ] && ok "runner propagates exit 7 exactly" || bad "expected runner exit 7, got $rc"
case "$out" in *"GATE_REMOTE_RC=7"*) ok "runner reports GATE_REMOTE_RC=7" ;; *) bad "runner failure output: $out" ;; esac

# Held lock: one gate at a time, wait bound ends in GATE BUSY exit 75.
mkdir -p "$HOME_SB/gate/conveyor.lock"
printf '%s\n' "$$" > "$HOME_SB/gate/conveyor.lock/pid"
out="$( export FAKE_GATE_RC=0; run_runner "$RUN_SHA" "$RUN_SHA" "$RUN_SHA" 1 gate 2>&1 )" && rc=0 || rc=$?
[ "$rc" -eq 75 ] && ok "held lock exits 75 GATE BUSY" || bad "held lock exit $rc: $out"
case "$out" in *"GATE BUSY: conveyor gate lock held; waited 1s"*) ok "GATE BUSY names the lock and wait" ;; *) bad "busy message: $out" ;; esac
rm -rf "$HOME_SB/gate/conveyor.lock"

out="$( export FAKE_GATE_RC=0; run_runner "$RUN_SHA" "$RUN_SHA" "$RUN_SHA" 1 affected 2>&1 )" && rc=0 || rc=$?
[ "$rc" -eq 2 ] && ok "runner refuses an unknown task (2)" || bad "runner unknown task exit $rc"

# 6b. Lock safety: a runner removes only its own lock on exit, and a stale-lock waiter never
# deletes a lock recreated with a live pid.
# @verify=gate-remote-full-lock.1
sleep 120 &
owner_pid=$!
rm -rf "$HOME_SB/gate/conveyor.lock" "$HOME_SB/gate/run.log"
out="$( export FAKE_GATE_RC=0 FAKE_GATE_STEAL_PID="$owner_pid"; run_runner "$RUN_SHA" "$RUN_SHA" "$RUN_SHA" 1 gate 2>&1 )" && rc=0 || rc=$?
if [ "$rc" -eq 0 ] && [ -f "$HOME_SB/gate/conveyor.lock/pid" ] && [ "$(cat "$HOME_SB/gate/conveyor.lock/pid" 2>/dev/null)" = "$owner_pid" ]; then
  ok "gate-remote-full-lock.1 non-owner cleanup leaves the live owner lock in place"
else
  bad "gate-remote-full-lock.1 cleanup deleted or replaced a live owner lock (rc=$rc pid=$(cat "$HOME_SB/gate/conveyor.lock/pid" 2>/dev/null || echo missing))"
fi
kill "$owner_pid" 2>/dev/null || true
wait "$owner_pid" 2>/dev/null || true
rm -rf "$HOME_SB/gate/conveyor.lock"

# @verify=gate-remote-full-lock.2
REAL_MV="$(command -v mv)"
mkdir -p "$HOME_SB/.cargo/bin"
cat > "$HOME_SB/.cargo/bin/mv" <<EOF
#!/usr/bin/env bash
case "\${1:-}" in
  */conveyor.lock)
    if [ ! -f "\${FAKE_MV_DONE:-/nonexistent}" ] && [ -n "\${FAKE_LOCK_RACE_PID:-}" ]; then
      : > "\$FAKE_MV_DONE"
      printf '%s\n' "\$FAKE_LOCK_RACE_PID" > "\$HOME/gate/conveyor.lock/pid"
    fi
    ;;
esac
exec "$REAL_MV" "\$@"
EOF
chmod +x "$HOME_SB/.cargo/bin/mv"
dead_pid="$(make_dead_pid)"
sleep 120 &
owner_pid=$!
rm -rf "$HOME_SB/gate/conveyor.lock" "$HOME_SB/gate/run.log" "$SB/mv-done"
mkdir -p "$HOME_SB/gate/conveyor.lock"
printf '%s\n' "$dead_pid" > "$HOME_SB/gate/conveyor.lock/pid"
out="$( export FAKE_GATE_RC=0 FAKE_LOCK_RACE_PID="$owner_pid" FAKE_MV_DONE="$SB/mv-done"; run_runner "$RUN_SHA" "$RUN_SHA" "$RUN_SHA" 1 gate 2>&1 )" && rc=0 || rc=$?
if [ "$rc" -eq 75 ] && [ -f "$SB/mv-done" ] && [ -f "$HOME_SB/gate/conveyor.lock/pid" ] && [ "$(cat "$HOME_SB/gate/conveyor.lock/pid" 2>/dev/null)" = "$owner_pid" ] && [ ! -f "$HOME_SB/gate/run.log" ]; then
  ok "gate-remote-full-lock.2 stale waiter restores a lock recreated with a live pid and does not enter"
else
  bad "gate-remote-full-lock.2 stale waiter race: rc=$rc marker=$(test -f "$SB/mv-done" && echo yes || echo no) pid=$(cat "$HOME_SB/gate/conveyor.lock/pid" 2>/dev/null || echo missing) gate_ran=$(test -f "$HOME_SB/gate/run.log" && echo yes || echo no)"
fi
kill "$owner_pid" 2>/dev/null || true
wait "$owner_pid" 2>/dev/null || true
rm -rf "$HOME_SB/gate/conveyor.lock" "$HOME_SB/.cargo/bin/mv"

# @verify=gate-remote-full-lock.3
dead_pid="$(make_dead_pid)"
rm -rf "$HOME_SB/gate/conveyor.lock" "$HOME_SB/gate/run.log"
mkdir -p "$HOME_SB/gate/conveyor.lock"
printf '%s\n' "$dead_pid" > "$HOME_SB/gate/conveyor.lock/pid"
out="$( export FAKE_GATE_RC=0; run_runner "$RUN_SHA" "$RUN_SHA" "$RUN_SHA" 1 gate 2>&1 )" && rc=0 || rc=$?
if [ "$rc" -eq 0 ] && [ ! -d "$HOME_SB/gate/conveyor.lock" ] && grep -q '^args:' "$HOME_SB/gate/run.log" 2>/dev/null; then
  ok "gate-remote-full-lock.3 dead stale lock is reclaimed and the owner releases its own lock"
else
  bad "gate-remote-full-lock.3 stale reclaim/own release: rc=$rc lock=$(test -d "$HOME_SB/gate/conveyor.lock" && echo present || echo absent) out=$out"
fi
sleep 120 &
owner_pid=$!
rm -rf "$HOME_SB/gate/conveyor.lock" "$HOME_SB/gate/run.log"
mkdir -p "$HOME_SB/gate/conveyor.lock"
printf '%s\n' "$owner_pid" > "$HOME_SB/gate/conveyor.lock/pid"
out="$( export FAKE_GATE_RC=0; run_runner "$RUN_SHA" "$RUN_SHA" "$RUN_SHA" 1 gate 2>&1 )" && rc=0 || rc=$?
if [ "$rc" -eq 75 ] && [ -f "$HOME_SB/gate/conveyor.lock/pid" ] && [ "$(cat "$HOME_SB/gate/conveyor.lock/pid" 2>/dev/null)" = "$owner_pid" ] && [ ! -f "$HOME_SB/gate/run.log" ]; then
  ok "gate-remote-full-lock.3 held lock exits 75 GATE BUSY and is left intact"
else
  bad "gate-remote-full-lock.3 held lock: rc=$rc lock=$(test -d "$HOME_SB/gate/conveyor.lock" && echo present || echo absent) out=$out"
fi
kill "$owner_pid" 2>/dev/null || true
wait "$owner_pid" 2>/dev/null || true
rm -rf "$HOME_SB/gate/conveyor.lock"

# 7. gate-affected check 5 parity checks: each offline check runs, and a failure refuses.
# @verify=gate-remote-full.9
ARE="$SB/affected-repo"
ABIN="$SB/affected-bin"
mkdir -p "$ARE/scripts/ci/tests" "$ARE/scripts/proof" "$ARE/docs/design/scripts" \
  "$ARE/docs/design/data" "$ABIN"
cp "$TOP/scripts/ci/gate-affected.sh" "$TOP/scripts/ci/gate-stamp.sh" \
  "$TOP/scripts/ci/shard_s3_profile.py" "$ARE/scripts/ci/"
printf '#!/usr/bin/env bash\nexit 0\n' > "$ARE/scripts/ci/design-pack.sh"
printf 'import sys\nsys.exit(0)\n' > "$ARE/scripts/check-migration-ledger.py"
printf 'import sys\nsys.exit(0)\n' > "$ARE/scripts/proof/collect_units.py"
printf '#!/usr/bin/env bash\nexit 0\n' > "$ARE/scripts/ci/check-signoff.sh"
printf '#!/usr/bin/env bash\nexit 0\n' > "$ARE/scripts/ci/tests/signoff.sh"
printf '#!/usr/bin/env bash\nexit 0\n' > "$ARE/scripts/ci/tests/release_fetch_retry.sh"
printf '#!/usr/bin/env bash\nexit 0\n' > "$ABIN/cargo"
printf '#!/usr/bin/env bash\nif [ "${1:-}" = "--print-target" ]; then echo "%s"; exit 0; fi\nexit 0\n' "$SB/atarget" > "$ABIN/cargo-guard"
printf '#!/usr/bin/env bash\nexit 0\n' > "$ABIN/node"
chmod +x "$ARE"/scripts/ci/*.sh "$ARE"/scripts/ci/tests/*.sh "$ABIN"/*

# Parity stubs log each invocation; FAKE_FAIL_CHECK=<name> makes that one exit 1.
make_log_stub() { # path name extra-line
  local path="$1" name="$2" py="$3"
  if [ "$py" = 1 ]; then
    cat > "$path" <<EOF
import os, sys
open(os.environ["FAKE_PARITY_LOG"], "a").write("$name " + " ".join(sys.argv[1:]) + "\n")
sys.exit(1 if os.environ.get("FAKE_FAIL_CHECK") == "$name" else 0)
EOF
  else
    cat > "$path" <<EOF
#!/usr/bin/env bash
printf '%s %s\n' "$name" "\$*" >> "\$FAKE_PARITY_LOG"
if [ "\${FAKE_FAIL_CHECK:-}" = "$name" ]; then exit 1; fi
exit 0
EOF
    chmod +x "$path"
  fi
}
export FAKE_PARITY_LOG="$SB/parity-log"
make_log_stub "$ARE/scripts/ci/no-private-refs.sh" no-private-refs 0
make_log_stub "$ARE/scripts/ci/check-release-fetch.py" release-fetch 1
make_log_stub "$ARE/scripts/check-skills.py" check-skills 1
make_log_stub "$ARE/scripts/check-evidence-ratchet.py" evidence-ratchet 1
make_log_stub "$ARE/scripts/check-registry-invariants.py" registry-invariants 1
printf 'process.exit(0);\n' > "$ARE/docs/design/scripts/check-docs.cjs"

git -C "$ARE" init -q -b main
git -C "$ARE" config user.email fixture@example.invalid
git -C "$ARE" config user.name fixture
printf '# base\n' > "$ARE/README.md"
printf 'standards\n' > "$ARE/docs/design/data/standards.js"
git -C "$ARE" add -A
git -C "$ARE" commit -q -m base
ABASE="$(git -C "$ARE" rev-parse HEAD)"
git -C "$ARE" update-ref refs/remotes/origin/main "$ABASE"
git -C "$ARE" checkout -q -b issue
printf '# head\n' >> "$ARE/README.md"
git -C "$ARE" add README.md
git -C "$ARE" commit -q -m head

run_affected() {
  ( cd "$ARE" && env -u GATE_AFFECTED_REMOTE PATH="$ABIN:$CLEAN_PATH" CARGO_GUARD="$ABIN/cargo-guard" \
      TEST_DATABASE_URL="postgres://fixture/db" FAKE_PARITY_LOG="$FAKE_PARITY_LOG" \
      bash scripts/ci/gate-affected.sh --no-fetch )
}

rm -f "$FAKE_PARITY_LOG"
out="$(run_affected 2>&1)" && rc=0 || rc=$?
[ "$rc" -eq 0 ] && ok "gate-affected passes with all parity checks green" || { bad "gate-affected exit $rc: $out"; }
grep -q '^no-private-refs ' "$FAKE_PARITY_LOG" 2>/dev/null && ok "check 5 runs no-private-refs.sh" || bad "no-private-refs not run"
grep -q '^release-fetch $' "$FAKE_PARITY_LOG" 2>/dev/null && ok "check 5 runs the non-self-test release-fetch scan" || bad "release-fetch scan not run: $(cat "$FAKE_PARITY_LOG" 2>/dev/null)"
grep -q '^check-skills --check$' "$FAKE_PARITY_LOG" 2>/dev/null && grep -q '^check-skills --self-test$' "$FAKE_PARITY_LOG" 2>/dev/null && ok "check 5 runs the skill contract check and self-test" || bad "check-skills not run: $(cat "$FAKE_PARITY_LOG" 2>/dev/null)"
grep -q '^evidence-ratchet --base origin/main$' "$FAKE_PARITY_LOG" 2>/dev/null && ok "check 5 runs the evidence ratchet against BASE" || bad "evidence ratchet not run: $(cat "$FAKE_PARITY_LOG" 2>/dev/null)"
grep -q '^registry-invariants --repo \. --quiet$' "$FAKE_PARITY_LOG" 2>/dev/null && ok "check 5 runs registry invariants" || bad "registry invariants not run: $(cat "$FAKE_PARITY_LOG" 2>/dev/null)"

rm -f "$FAKE_PARITY_LOG"
out="$( export FAKE_FAIL_CHECK=no-private-refs; run_affected 2>&1 )" && rc=0 || rc=$?
[ "$rc" -ne 0 ] && ok "a failing parity check refuses the gate" || bad "failing no-private-refs must refuse"
case "$out" in *"gate-affected: REFUSED"*) ok "refusal names the gate-affected refusal" ;; *) bad "failure output: $out" ;; esac
out="$( export FAKE_FAIL_CHECK=registry-invariants; run_affected 2>&1 )" && rc=0 || rc=$?
[ "$rc" -ne 0 ] && ok "a failing registry-invariants check refuses the gate" || bad "failing registry-invariants must refuse"

# 8. Fixture registration and docs name the full-gate remote command.
# @verify=gate-remote-full.10
if grep -Fq 'bash scripts/ci/tests/gate_remote_full.sh' "$TOP/scripts/ci/design-pack.sh"; then
  ok "gate_remote_full.sh is registered in design-pack.sh DATA"
else
  bad "gate_remote_full.sh is not registered in scripts/ci/design-pack.sh"
fi
if grep -Fq 'GATE_FULL_REMOTE=m1 bash scripts/ci/gate.sh' "$TOP/docs/plans/03-DELIVERY.md"; then
  ok "03-DELIVERY.md names the full-gate remote command"
else
  bad "03-DELIVERY.md does not name GATE_FULL_REMOTE"
fi
if grep -Fq 'gate-remote-full.sh --host m1' "$TOP/.claude/skills/issue-verify/SKILL.md"; then
  ok "issue-verify SKILL names the full-gate remote command"
else
  bad "issue-verify SKILL does not name gate-remote-full.sh"
fi

if [ "$fail" -eq 0 ]; then
  for _id in 1 2 3 4 5 6 7 8 9 10; do echo "ok: gate-remote-full.$_id"; done
  echo "gate_remote_full: all checks passed"
else
  echo "gate_remote_full: FAILED"
fi
exit "$fail"
