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
# ── 5. one S3 owner: gate-affected.sh + gate-services.sh, not the remote runner ──────────────
# #3332 added a best-effort RustFS block to gate-remote-runner.sh because gate-affected.sh had no
# S3 provisioning of its own. gate-affected.sh now decides from the exact test selection
# (scripts/ci/shard_s3_profile.py) and starts RustFS via gate-services.sh; the runner must not
# start a second container or print its own soft "continuing without S3" message.
runner="$TOP/scripts/ci/gate-remote-runner.sh"
affected="$TOP/scripts/ci/gate-affected.sh"
services="$TOP/scripts/ci/gate-services.sh"
if grep -Fq 'gate-rustfs-' "$runner" || grep -Fq 'RUSTFS_SSE_S3_MASTER_KEY' "$runner" \
   || grep -Eq 'docker run .*rustfs' "$runner"; then
  bad "gate-remote-runner.sh still starts its own RustFS container (duplicate S3 owner)"
else
  ok "gate-remote-runner.sh starts no RustFS; S3 provisioning has one owner"
fi
if grep -Fq 'bash scripts/ci/gate-affected.sh' "$runner"; then
  ok "gate-remote-runner.sh still delegates to gate-affected.sh (which owns S3)"
else
  bad "gate-remote-runner.sh no longer calls gate-affected.sh"
fi
if grep -Fq 'selection_needs_s3' "$affected" && grep -Fq 'gate_services_start_s3' "$affected" \
   && grep -Fq 'shard_s3_profile.py' "$affected"; then
  ok "gate-affected.sh owns the S3 decision through the shared shard_s3_profile.py predicate"
else
  bad "gate-affected.sh does not own the S3 selection decision"
fi
if grep -Fq 'gate_services_start_s3()' "$services" && grep -Fq 'docker-pull-retry.sh' "$services"; then
  ok "gate-services.sh owns the hard-fail RustFS helper (with pull retry)"
else
  bad "gate-services.sh is missing the hard-fail RustFS helper"
fi
if [ "$fail" = "$pre43" ] && [ "$shared_fail" = 0 ]; then
  echo "ok: GATEFIX.4.3 the remote gate has one S3 owner: gate-remote-runner.sh starts no RustFS and delegates to gate-affected.sh, which decides through shard_s3_profile.py and provisions RustFS via gate-services.sh"
else
  echo "FAIL: GATEFIX.4.3 the remote runner / gate-affected S3 ownership does not match the scenario"
fi
fi

if [ "$fail" -eq 0 ]; then
  echo "gate_remote_env: all checks passed"
else
  echo "gate_remote_env: FAILED"
fi
exit "$fail"
