#!/usr/bin/env bash
# Fixture for the gate-host environment resolver (gate_init_env) in the four remote gate scripts:
# PATH ordering (ffmpeg-full before /opt/homebrew/bin) and PYTHON3 probe robustness.
# Offline: temp fake bin dirs with dummy ffmpeg/python stubs; no network, no Docker, no cargo.
# Also drives the gate-remote-runner.sh RustFS S3 block with a fake docker/curl on PATH.
#
# @verify=GATEFIX.4.1 — an ffmpeg with libass subtitles and drawtext wins PATH lookup
# @verify=GATEFIX.4.2 — the python3 probe skips broken interpreters
# @verify=GATEFIX.4.3 — a remote gate provisions RustFS S3 for the S3 wire tests
#
# Usage: bash scripts/ci/tests/gate_remote_env.sh [GATEFIX.4.1|GATEFIX.4.2|GATEFIX.4.3]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
TOP="$PWD"

WANT="${1:-}"
case "$WANT" in
  ""|GATEFIX.4.1|GATEFIX.4.2|GATEFIX.4.3) ;;
  *) echo "gate_remote_env: unknown argument: $WANT" >&2; exit 2 ;;
esac
want() { [ -z "$WANT" ] || [ "$WANT" = "$1" ]; }

SB="$(mktemp -d "${TMPDIR:-/tmp}/gate-remote-env-test.XXXXXX")"
trap 'rm -rf "$SB"' EXIT

fail=0
ok() { echo "ok: gate-env $1"; }
bad() { echo "FAIL: gate-env $1"; fail=1; }
expect_eq() { # label actual expected
  if [ "$2" = "$3" ]; then ok "$1"; else bad "$1 (got '$2', expected '$3')"; fi
}

SCRIPTS=(
  scripts/ci/gate-remote-runner.sh
  scripts/ci/gate-remote-full-runner.sh
  scripts/ci/gate-remote.sh
  scripts/ci/gate-remote-full.sh
)

extract_fn() {
  awk '/^gate_init_env\(\) \{/{f=1} f{print} f && /^\}/{exit}' "$1"
}

# ── 1. every script defines and calls the helper; the old hard-set PATH is gone ───────────────
REF="$SB/ref-fn.sh"
extract_fn "${SCRIPTS[0]}" > "$REF"
if [ -s "$REF" ]; then
  ok "extracted gate_init_env from ${SCRIPTS[0]}"
else
  bad "gate_init_env definition missing from ${SCRIPTS[0]}"
fi
for f in "${SCRIPTS[@]}"; do
  if grep -Fq ':/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin"' "$TOP/$f"; then
    bad "$f still hard-sets the old PATH"
  else
    ok "$f drops the old hard-set PATH"
  fi
  if grep -Eq '^gate_init_env\(\) \{' "$TOP/$f"; then
    ok "$f defines gate_init_env"
  else
    bad "$f does not define gate_init_env"
  fi
  if grep -Eq '^gate_init_env$' "$TOP/$f"; then
    ok "$f calls gate_init_env"
  else
    bad "$f does not call gate_init_env"
  fi
  extracted="$SB/fn-$(basename "$f").sh"
  extract_fn "$TOP/$f" > "$extracted"
  if diff -q "$REF" "$extracted" >/dev/null 2>&1; then
    ok "$f carries the same gate_init_env body"
  else
    bad "$f gate_init_env body differs from ${SCRIPTS[0]}"
  fi
done
shared_fail=0
[ "$fail" -eq 0 ] || shared_fail=1

# ── 2. fake host root: rewrite the helper's absolute paths under $ROOT ────────────────────────
ROOT="$SB/root"
for d in /home/.cargo/bin /opt/homebrew/opt/ffmpeg-full/bin /opt/homebrew/bin \
         /usr/local/bin /usr/bin /bin /usr/sbin /sbin; do
  mkdir -p "$ROOT$d"
done

# The substitutions run path -> unique token first, then token -> fake path, so no replacement
# can match inside an already-substituted path (e.g. /bin inside /usr/bin).
sed \
  -e "s#\$HOME/.cargo/bin#@CARGO_BIN@#g" \
  -e "s#/opt/homebrew/opt/ffmpeg-full/bin#@FFMPEG_FULL@#g" \
  -e "s#/opt/homebrew/bin#@BREW_BIN@#g" \
  -e "s#/usr/local/bin#@USR_LOCAL_BIN@#g" \
  -e "s#/usr/bin#@USR_BIN@#g" \
  -e "s#/usr/sbin#@USR_SBIN@#g" \
  -e "s#/bin#@ROOT_BIN@#g" \
  -e "s#/sbin#@ROOT_SBIN@#g" \
  -e "s#@CARGO_BIN@#\$HOME/.cargo/bin#g" \
  -e "s#@FFMPEG_FULL@#$ROOT/opt/homebrew/opt/ffmpeg-full/bin#g" \
  -e "s#@BREW_BIN@#$ROOT/opt/homebrew/bin#g" \
  -e "s#@USR_LOCAL_BIN@#$ROOT/usr/local/bin#g" \
  -e "s#@USR_BIN@#$ROOT/usr/bin#g" \
  -e "s#@USR_SBIN@#$ROOT/usr/sbin#g" \
  -e "s#@ROOT_BIN@#$ROOT/bin#g" \
  -e "s#@ROOT_SBIN@#$ROOT/sbin#g" \
  "$REF" > "$SB/fn.sh"

cat > "$SB/probe.sh" <<'EOF'
#!/usr/bin/env bash
set -uo pipefail
. "$1"
gate_init_env
printf 'PATH=%s\n' "$PATH"
printf 'PYTHON3=%s\n' "${PYTHON3:-}"
printf 'EXPORTED=%s\n' "$(/bin/sh -c 'printf "%s" "${PYTHON3:-}"')"
printf 'FFMPEG_BIN=%s\n' "$(command -v ffmpeg 2>/dev/null || true)"
printf 'FFMPEG_OUT=%s\n' "$(ffmpeg 2>/dev/null || true)"
EOF

probe() {
  HOME="$ROOT/home" bash "$SB/probe.sh" "$SB/fn.sh"
}
field() {
  printf '%s\n' "$2" | sed -n "s/^$1=//p"
}

if want GATEFIX.4.1; then
pre41="$fail"
# ── 3. ffmpeg-full is ordered before /opt/homebrew/bin when present ───────────────────────────
cat > "$ROOT/opt/homebrew/opt/ffmpeg-full/bin/ffmpeg" <<'EOF'
#!/bin/sh
printf 'full-ffmpeg\n'
EOF
cat > "$ROOT/opt/homebrew/bin/ffmpeg" <<'EOF'
#!/bin/sh
printf 'brew-ffmpeg\n'
EOF
chmod +x "$ROOT/opt/homebrew/opt/ffmpeg-full/bin/ffmpeg" "$ROOT/opt/homebrew/bin/ffmpeg"

out="$(probe)"
got_path="$(field PATH "$out")"
want_path="$ROOT/home/.cargo/bin:$ROOT/opt/homebrew/opt/ffmpeg-full/bin:$ROOT/opt/homebrew/bin:$ROOT/usr/local/bin:$ROOT/usr/bin:$ROOT/bin:$ROOT/usr/sbin:$ROOT/sbin"
expect_eq "PATH orders ffmpeg-full before /opt/homebrew/bin when present" "$got_path" "$want_path"
expect_eq "ffmpeg resolves to ffmpeg-full when present" "$(field FFMPEG_BIN "$out")" "$ROOT/opt/homebrew/opt/ffmpeg-full/bin/ffmpeg"
expect_eq "ffmpeg-full binary wins lookup order" "$(field FFMPEG_OUT "$out")" "full-ffmpeg"

# without an executable ffmpeg-full/ffmpeg the dir is not added: homebrew's ffmpeg wins
rm -f "$ROOT/opt/homebrew/opt/ffmpeg-full/bin/ffmpeg"
out="$(probe)"
want_no_full="$ROOT/home/.cargo/bin:$ROOT/opt/homebrew/bin:$ROOT/usr/local/bin:$ROOT/usr/bin:$ROOT/bin:$ROOT/usr/sbin:$ROOT/sbin"
expect_eq "PATH omits ffmpeg-full without an executable ffmpeg" "$(field PATH "$out")" "$want_no_full"
expect_eq "ffmpeg falls back to /opt/homebrew/bin" "$(field FFMPEG_BIN "$out")" "$ROOT/opt/homebrew/bin/ffmpeg"
expect_eq "fallback ffmpeg runs the homebrew binary" "$(field FFMPEG_OUT "$out")" "brew-ffmpeg"

# missing directories are skipped (no empty PATH entries)
rm -rf "${ROOT:?}/usr/sbin"
out="$(probe)"
want_no_usrsbin="$ROOT/home/.cargo/bin:$ROOT/opt/homebrew/bin:$ROOT/usr/local/bin:$ROOT/usr/bin:$ROOT/bin:$ROOT/sbin"
expect_eq "PATH skips missing dirs without empty entries" "$(field PATH "$out")" "$want_no_usrsbin"
if [ "$fail" = "$pre41" ] && [ "$shared_fail" = 0 ]; then
  echo "ok: GATEFIX.4.1 an ffmpeg with libass subtitles and drawtext wins PATH lookup: ffmpeg-full precedes /opt/homebrew/bin and ffmpeg resolves to it; without an executable ffmpeg-full the homebrew ffmpeg is kept"
else
  echo "FAIL: GATEFIX.4.1 PATH ordering or ffmpeg resolution does not match the scenario"
fi
fi

if want GATEFIX.4.2; then
pre42="$fail"
# ── 4. python3 probe skips broken candidates and picks the first working interpreter ──────────
write_py_ok() {
  mkdir -p "$(dirname "$1")"
  cat > "$1" <<'EOF'
#!/bin/sh
[ "$1" = "-c" ] && exit 0
exit 1
EOF
  chmod +x "$1"
}
write_py_broken() {
  mkdir -p "$(dirname "$1")"
  cat > "$1" <<'EOF'
#!/bin/sh
exit 1
EOF
  chmod +x "$1"
}
reset_py() {
  rm -f "$ROOT/opt/homebrew/bin/python3" "$ROOT/usr/local/bin/python3" \
        "$ROOT/usr/bin/python3" "$ROOT/bin/python3"
}

# 4a. all working: the first candidate (/opt/homebrew/bin/python3) wins and is exported
reset_py
write_py_ok "$ROOT/opt/homebrew/bin/python3"
write_py_ok "$ROOT/usr/local/bin/python3"
write_py_ok "$ROOT/usr/bin/python3"
out="$(probe)"
expect_eq "python3 probe picks /opt/homebrew/bin/python3 first" "$(field PYTHON3 "$out")" "$ROOT/opt/homebrew/bin/python3"
expect_eq "PYTHON3 is exported to child processes" "$(field EXPORTED "$out")" "$ROOT/opt/homebrew/bin/python3"

# 4b. dangling symlink at /opt/homebrew/bin/python3 (the m4 failure): skip to /usr/local/bin
reset_py
ln -s "$SB/missing-python" "$ROOT/opt/homebrew/bin/python3"
write_py_ok "$ROOT/usr/local/bin/python3"
write_py_ok "$ROOT/usr/bin/python3"
out="$(probe)"
expect_eq "python3 probe skips a dangling /opt/homebrew/bin/python3 symlink" "$(field PYTHON3 "$out")" "$ROOT/usr/local/bin/python3"
expect_eq "PYTHON3 export follows the chosen interpreter" "$(field EXPORTED "$out")" "$ROOT/usr/local/bin/python3"

# 4c. homebrew and /usr/local interpreters exist but fail to run: fall to /usr/bin/python3
reset_py
write_py_broken "$ROOT/opt/homebrew/bin/python3"
write_py_broken "$ROOT/usr/local/bin/python3"
write_py_ok "$ROOT/usr/bin/python3"
out="$(probe)"
expect_eq "python3 probe skips non-executing interpreters" "$(field PYTHON3 "$out")" "$ROOT/usr/bin/python3"

# 4d. the three absolute candidates are absent: fall back to python3 found on the built PATH
reset_py
write_py_ok "$ROOT/bin/python3"
out="$(probe)"
expect_eq "python3 probe falls back to python3 on PATH" "$(field PYTHON3 "$out")" "$ROOT/bin/python3"

# 4e. no working interpreter: PYTHON3 stays unset and is not exported
reset_py
write_py_broken "$ROOT/opt/homebrew/bin/python3"
write_py_broken "$ROOT/usr/local/bin/python3"
write_py_broken "$ROOT/usr/bin/python3"
out="$(probe)"
expect_eq "python3 probe leaves PYTHON3 unset when none works" "$(field PYTHON3 "$out")" ""
expect_eq "PYTHON3 is not exported when none works" "$(field EXPORTED "$out")" ""
if [ "$fail" = "$pre42" ] && [ "$shared_fail" = 0 ]; then
  echo "ok: GATEFIX.4.2 the python3 probe skips broken interpreters: the first working interpreter is exported as PYTHON3 (falling back to python3 on PATH), and PYTHON3 stays unset when no candidate works"
else
  echo "FAIL: GATEFIX.4.2 the python3 probe did not skip broken interpreters as the scenario requires"
fi
fi

if want GATEFIX.4.3; then
pre43="$fail"
# ── 5. the gate-remote-runner.sh RustFS S3 block, driven with fake docker/curl ───────────────
# The block is extracted from the edited runner so the test exercises the real code. It selects
# a free loopback port and a unique container name (gate-rustfs-$$) instead of assuming the
# fixed 127.0.0.1:9000, so the test reads the chosen port back from the exported endpoint.
s3block="$SB/s3block.sh"
awk '/^# Optional S3 \(RustFS\)/{f=1} f && /^LOG="\$LOG_DIR/{exit} f{print}' \
  "$TOP/scripts/ci/gate-remote-runner.sh" > "$s3block"
if [ ! -s "$s3block" ] || ! grep -Fq 'docker run -d --rm --name "$s3_name"' "$s3block"; then
  bad "S3 block not found in scripts/ci/gate-remote-runner.sh"
else
  PY3=""
  for c in "$(command -v python3 2>/dev/null || true)" \
           /opt/homebrew/bin/python3 /usr/local/bin/python3 /usr/bin/python3; do
    [ -n "$c" ] || continue
    if "$c" -c 'import socket' >/dev/null 2>&1; then PY3="$c"; break; fi
  done
  if [ -z "$PY3" ]; then
    bad "no working python3 to drive the S3 block"
  else
    S3BIN="$SB/s3bin"
    mkdir -p "$S3BIN"
    cat > "$S3BIN/docker" <<EOF
#!/usr/bin/env bash
printf 'docker %s\n' "\$*" >> "$SB/s3-docker.log"
case "\${1:-}" in
  run)
    if [ "\${FAKE_DOCKER_FAIL:-0}" = "1" ]; then exit 1; fi
    printf 'rustfs-fixture\n'
    exit 0
    ;;
  *) exit 0 ;;
esac
EOF
    cat > "$S3BIN/curl" <<EOF
#!/usr/bin/env bash
printf 'curl %s\n' "\$*" >> "$SB/s3-curl.log"
exit 0
EOF
    chmod +x "$S3BIN/docker" "$S3BIN/curl"
    cat > "$SB/s3probe.sh" <<'EOF'
#!/usr/bin/env bash
set -uo pipefail
. "$1"
printf 'ENDPOINT=%s\n' "${CONVEYOR_S3_ENDPOINT:-}"
printf 'AK=%s\n' "${CONVEYOR_S3_ACCESS_KEY:-}"
printf 'SK=%s\n' "${CONVEYOR_S3_SECRET_KEY:-}"
printf 'BUCKET=%s\n' "${CONVEYOR_S3_BUCKET:-}"
printf 'CONTAINER=%s\n' "${GATE_S3_CONTAINER:-}"
EOF

    # 5a. Docker present: RustFS starts on a free loopback port, bucket is created, env exported.
    : > "$SB/s3-docker.log"; : > "$SB/s3-curl.log"
    rc=0
    out="$(env -u GATE_DIR -u CONVEYOR_S3_ENDPOINT PATH="$S3BIN:$PATH" PYTHON3="$PY3" \
      bash "$SB/s3probe.sh" "$s3block" 2>&1)" || rc=$?
    endpoint="$(field ENDPOINT "$out")"
    s3port="${endpoint##*:}"
    container="$(field CONTAINER "$out")"
    case "$endpoint" in
      http://127.0.0.1:[0-9]*) ;;
      *) bad "CONVEYOR_S3_ENDPOINT is not a loopback endpoint: '$endpoint'" ;;
    esac
    case "$s3port" in
      ''|*[!0-9]*) bad "S3 endpoint has no numeric port: '$endpoint'" ;;
      *)
        if [ "$s3port" -ne 9000 ] && [ "$s3port" -ne 8000 ]; then
          ok "the S3 block selects a free loopback port (not 9000): $s3port"
        else
          bad "the S3 block must not use fixed port $s3port"
        fi
        ;;
    esac
    case "$container" in
      gate-rustfs-*) ok "the RustFS container uses the unique name $container" ;;
      *) bad "GATE_S3_CONTAINER is not gate-rustfs-*: '$container'" ;;
    esac
    if [ "$rc" -eq 0 ] \
       && printf '%s\n' "$out" | grep -qF "gate-remote: S3 ready at $endpoint (RustFS $container)"; then
      ok "the S3 block starts RustFS and prints the S3 ready line"
    else
      bad "S3 block success path rc=$rc out=$(printf '%s' "$out" | tr '\n' ' ')"
    fi
    expect_eq "CONVEYOR_S3_ENDPOINT exported" "$endpoint" "http://127.0.0.1:$s3port"
    expect_eq "CONVEYOR_S3_ACCESS_KEY exported" "$(field AK "$out")" "conveyor"
    expect_eq "CONVEYOR_S3_SECRET_KEY exported" "$(field SK "$out")" "conveyor-dev-secret"
    expect_eq "CONVEYOR_S3_BUCKET exported" "$(field BUCKET "$out")" "conveyor-documents"
    dock="$(cat "$SB/s3-docker.log" 2>/dev/null || true)"
    RUNLINE="$(printf '%s\n' "$dock" | grep -F -- "run -d --rm --name $container" | head -1)"
    if [ -n "$container" ] && printf '%s\n' "$RUNLINE" | grep -qF "RUSTFS_ACCESS_KEY=conveyor" \
       && printf '%s\n' "$RUNLINE" | grep -qF "RUSTFS_SECRET_KEY=conveyor-dev-secret" \
       && printf '%s\n' "$RUNLINE" | grep -qF "RUSTFS_SSE_S3_MASTER_KEY=MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY=" \
       && printf '%s\n' "$RUNLINE" | grep -qF -- "-p 127.0.0.1:$s3port:9000" \
       && printf '%s\n' "$RUNLINE" | grep -qF "mirror.gcr.io/rustfs/rustfs:1.1.0"; then
      ok "docker run carries the RustFS image, SSE key, credentials and free-port loopback bind"
    else
      bad "docker run args wrong: $RUNLINE"
    fi
    printf '%s\n' "$dock" \
      | grep -qF "exec $container rc alias set ci-proof http://127.0.0.1:9000 conveyor conveyor-dev-secret" \
      && ok "rc alias ci-proof points at the container's internal S3 endpoint" \
      || bad "rc alias setup was not invoked: $dock"
    printf '%s\n' "$dock" \
      | grep -qF "exec $container rc bucket create ci-proof/conveyor-documents" \
      && ok "bucket conveyor-documents is created" \
      || bad "bucket creation was not invoked: $dock"
    grep -qF "http://127.0.0.1:$s3port/health" "$SB/s3-curl.log" \
      && ok "curl probes the RustFS health endpoint" \
      || bad "curl health probe missing: $(cat "$SB/s3-curl.log" 2>/dev/null || true)"
    if grep -Fq '/dev/tcp/127.0.0.1/9000' "$s3block" || grep -Fq -- '--name ci-rustfs' "$s3block"; then
      bad "S3 block still uses the fixed 127.0.0.1:9000 / ci-rustfs probe"
    else
      ok "S3 block carries neither the fixed 9000 probe nor the fixed ci-rustfs name"
    fi

    # 5b. A failure to start RustFS prints a message and the gate continues without S3.
    : > "$SB/s3-docker.log"; : > "$SB/s3-curl.log"
    rc=0
    out="$(env -u GATE_DIR -u CONVEYOR_S3_ENDPOINT PATH="$S3BIN:$PATH" PYTHON3="$PY3" FAKE_DOCKER_FAIL=1 \
      bash "$SB/s3probe.sh" "$s3block" 2>&1)" || rc=$?
    if [ "$rc" -eq 0 ] \
       && printf '%s\n' "$out" | grep -qF "gate-remote: S3 unavailable: could not start RustFS container; continuing without S3"; then
      ok "a failed RustFS start prints the unavailable message and continues"
    else
      bad "S3 failure path rc=$rc out=$(printf '%s' "$out" | tr '\n' ' ')"
    fi
    expect_eq "CONVEYOR_S3_ENDPOINT stays unset when RustFS fails" "$(field ENDPOINT "$out")" ""
    expect_eq "CONVEYOR_S3_ACCESS_KEY stays unset when RustFS fails" "$(field AK "$out")" ""
    expect_eq "CONVEYOR_S3_SECRET_KEY stays unset when RustFS fails" "$(field SK "$out")" ""
    expect_eq "CONVEYOR_S3_BUCKET stays unset when RustFS fails" "$(field BUCKET "$out")" ""
    expect_eq "GATE_S3_CONTAINER stays empty when RustFS fails" "$(field CONTAINER "$out")" ""
  fi
fi
if [ "$fail" = "$pre43" ] && [ "$shared_fail" = 0 ]; then
  echo "ok: GATEFIX.4.3 a remote gate provisions RustFS S3 for the S3 wire tests: it starts RustFS on a free loopback port with a unique gate-rustfs-* container, creates bucket conveyor-documents and exports CONVEYOR_S3_*; a failure to start prints a message and the gate continues without S3"
else
  echo "FAIL: GATEFIX.4.3 the gate-remote-runner.sh RustFS S3 block does not match the scenario"
fi
fi

if [ "$fail" -eq 0 ]; then
  echo "gate_remote_env: all checks passed"
else
  echo "gate_remote_env: FAILED"
fi
exit "$fail"
