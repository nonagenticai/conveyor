#!/usr/bin/env bash
# Runtime fixture for the parallel per-shard services/media setup (conveyor#4509).
#
# The checks-shard job launches `start-shard-services.sh` in the background before the
# toolchain/download steps so the media install, image pulls, container starts and readiness
# waits overlap the archive download instead of running serially ahead of it (measured
# 2026-12-29 run 52543024166: media 17.6 s + Postgres/Redis 15.6 s + RustFS 11.2 s serial
# before the 39 s download). This harness extracts that script from the workflow and runs it
# with stub docker/apt/curl binaries:
#   @verify=shardservices.1 every service is pulled, started and awaited in parallel
#   @verify=shardservices.2 a shard without the S3 wire proof does not start RustFS
#   @verify=shardservices.3 a pull failure stops before any container starts and exits non-zero
#   @verify=shardservices.4 the workflow reclaims disk before launching the script in the
#                           background, the wait step falls back to the foreground when the
#                           background died, and the wait bound tolerates slow image pulls
#
# Offline: no real docker, network, apt or clock.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

WF=.github/workflows/ci-public.yml
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# Extract the heredoc script body from the workflow (dedent the YAML block's 10 spaces).
python3 -I - "$WF" "$tmp/start-shard-services.sh" <<'PY'
import sys
from pathlib import Path

workflow, out = Path(sys.argv[1]).read_text(encoding="utf-8").splitlines(), sys.argv[2]
marker = "cat > \"$RUNNER_TEMP/start-shard-services.sh\" <<'SHARD_SETUP'"
start = next((i for i, line in enumerate(workflow) if marker in line), None)
if start is None:
    raise SystemExit("FAIL: the workflow does not write start-shard-services.sh")
body = []
closed = False
for line in workflow[start + 1:]:
    stripped = line.strip()
    if stripped == "SHARD_SETUP":
        closed = True
        break
    body.append(line[10:] if line.startswith("          ") else line.strip())
if not closed:
    raise SystemExit("FAIL: the SHARD_SETUP heredoc is not closed")
Path(out).write_text("\n".join(body) + "\n", encoding="utf-8")
PY

setup_stubs() {
  local dir="$1"
  mkdir -p "$dir/bin" "$dir/rt"
  cat > "$dir/bin/docker" <<'SH'
#!/usr/bin/env bash
echo "docker $*" >> "$FAKE_LOG"
case "$1" in
  pull)
    if [ "$2" = "${FAIL_IMAGE:-}" ]; then
      echo "synthetic pull failure for $2" >&2
      exit 1
    fi
    ;;
esac
exit 0
SH
  cat > "$dir/bin/sudo" <<'SH'
#!/usr/bin/env bash
exec "$@"
SH
  cat > "$dir/bin/apt-get" <<'SH'
#!/usr/bin/env bash
echo "apt-get $*" >> "$FAKE_LOG"
if [ "$1" = "install" ]; then
  for tool in ffmpeg ffprobe; do
    printf '#!/usr/bin/env bash\necho "%s version 0.0"\n' "$tool" > "$STUB_BIN/$tool"
    chmod +x "$STUB_BIN/$tool"
  done
fi
exit 0
SH
  cat > "$dir/bin/curl" <<'SH'
#!/usr/bin/env bash
exit 0
SH
  cat > "$dir/bin/chrome" <<'SH'
#!/usr/bin/env bash
echo "Chrome stub 0.0"
SH
  cat > "$dir/bin/rustup" <<'SH'
#!/usr/bin/env bash
echo "rustup stub"
SH
  cat > "$dir/bin/rustc" <<'SH'
#!/usr/bin/env bash
echo "rustc 1.101.0"
SH
  chmod +x "$dir"/bin/docker "$dir"/bin/sudo "$dir"/bin/apt-get "$dir"/bin/curl \
    "$dir"/bin/chrome "$dir"/bin/rustup "$dir"/bin/rustc
}

# ── shardservices.1/2/3: script runtime with stubs ──────────────────────────────────────────
if [ -f "$tmp/start-shard-services.sh" ]; then
  mode_fail=0
  run_mode() {
    local mode="$1"
    local d="$tmp/case-$mode"
    setup_stubs "$d"
    local out rc=0
    out="$(
      PATH="$d/bin:/usr/bin:/bin" \
      FAKE_LOG="$d/log" STUB_BIN="$d/bin" RUNNER_TEMP="$d/rt" \
      PG_IMAGE=pg:19 REDIS_IMAGE=redis:8 RUSTFS_IMAGE=rustfs:1 \
      CHROME_BIN="$d/bin/chrome" \
      DOCKER_PULL_ATTEMPTS=1 DOCKER_PULL_BASE_DELAY=0 \
      FAIL_IMAGE="$2" NEEDS_S3="$3" \
      bash "$tmp/start-shard-services.sh" 2>&1
    )" || rc=$?
    case "$mode" in
      s3)
        [ "$rc" -eq 0 ] || { bad "shardservices.1 s3 setup exited $rc: $out"; mode_fail=1; }
        for needle in "docker pull pg:19" "docker pull redis:8" "docker pull rustfs:1" \
          "docker run -d --rm --name ci-pg" "docker run -d --name ci-redis " \
          "docker run -d --name ci-redis-private" "docker run -d --rm --name ci-rustfs" \
          "docker exec ci-pg pg_isready" "docker exec ci-redis redis-cli ping" \
          "apt-get install -y --no-install-recommends ffmpeg" \
          "docker exec ci-rustfs rc bucket create ci-proof/conveyor-documents"; do
          grep -qF -- "$needle" "$d/log" || { bad "shardservices.1 missing '$needle'"; mode_fail=1; }
        done
        for needle in "rustup show" "ARG RUST_TOOLCHAIN="; do
          grep -qF -- "$needle" "$tmp/start-shard-services.sh" \
            || { bad "shardservices.1 toolchain setup missing '$needle'"; mode_fail=1; }
        done
        case "$out" in
          *"shard services and media prerequisites ready"*) ;;
          *) bad "shardservices.1 ready line missing: $out"; mode_fail=1 ;;
        esac
        ;;
      no-s3)
        [ "$rc" -eq 0 ] || { bad "shardservices.2 no-s3 setup exited $rc: $out"; mode_fail=1; }
        if grep -qF "rustfs" "$d/log"; then
          bad "shardservices.2 started or pulled RustFS without the wire proof"; mode_fail=1
        fi
        ;;
      pull-fail)
        [ "$rc" -ne 0 ] || { bad "shardservices.3 a pull failure exited 0"; mode_fail=1; }
        case "$out" in
          *"docker image pull failed"*) ;;
          *) bad "shardservices.3 pull failure not named: $out"; mode_fail=1 ;;
        esac
        if grep -qE '^docker run ' "$d/log"; then
          bad "shardservices.3 ran a container after a failed pull"; mode_fail=1
        fi
        ;;
    esac
  }
  run_mode s3 "" true
  run_mode no-s3 "" false
  run_mode pull-fail "pg:19" true
  if [ "$mode_fail" -eq 0 ]; then
    ok "shardservices.1 every service is pulled, started and awaited in parallel with the media install"
    ok "shardservices.2 a shard without the S3 wire proof does not start RustFS"
    ok "shardservices.3 a pull failure stops before any container starts and exits non-zero"
  else
    fail=1
  fi
else
  bad "shardservices.1 start-shard-services.sh was not extracted from the workflow"
fi

# ── shardservices.4: background launch + wait fallback wiring ───────────────────────────────
python3 -I - "$WF" <<'PY'
import re
import sys
from pathlib import Path

text = Path(sys.argv[1]).read_text(encoding="utf-8")
lines = text.splitlines()
starts = [i for i, line in enumerate(lines) if line.rstrip() == "  checks-shard:"]
if len(starts) != 1:
    raise SystemExit("FAIL: shardservices.4 no unique checks-shard job")
start = starts[0]
end = next((i for i in range(start + 1, len(lines))
            if re.match(r"^  [A-Za-z0-9_-]+:\s*$", lines[i])), len(lines))
block = lines[start:end]
text_block = "\n".join(block)
problems = []
if "nohup bash -c" not in text_block or "shard-services.status" not in text_block:
    problems.append("the start step does not launch the setup in the background with a status file")
if "wait for shard services and media prerequisites" not in text_block:
    problems.append("the wait step is missing")
if 'bash "$RUNNER_TEMP/start-shard-services.sh" >>"$log" 2>&1' not in text_block:
    problems.append("the wait step does not fall back to the foreground script")
names = [line.strip() for line in block if line.lstrip().startswith("- name:")]
def at(needle):
    return next((i for i, name in enumerate(names) if needle in name), -1)
launch = at("start Postgres 19 and Redis")
download = at("download the compile-once archive")
wait = at("wait for shard services")
suite = at("nextest run")
reclaim = at("reclaim the runner disk")
if not (0 <= reclaim < launch < download < wait < suite):
    problems.append(
        f"step order is not reclaim({reclaim}) < launch({launch}) < download({download}) "
        f"< wait({wait}) < nextest run({suite})"
    )
# The wait loop must not fail a shard whose pulls are merely slow: the measured slow case
# (run 52573558290) passed 250 s, so require at least 600 s of bounded wait.
wait_match = re.search(
    r"- name: wait for shard services and media prerequisites\n"
    r"(?:.*\n)*?"
    r"\s*for _ in \$\(seq 1 (\d+)\); do\n"
    r"\s*\[ -f \"\$status\" \] && break\n"
    r"\s*sleep 1\b",
    text_block,
)
if wait_match is None or int(wait_match.group(1)) < 600:
    bound = wait_match.group(1) if wait_match else "missing"
    problems.append(f"the wait-step bound is {bound}s; want at least 600s for slow image pulls")
if "toolchain follows rust-toolchain.toml" in names:
    problems.append("the shard toolchain install is still a foreground step before the download")
if problems:
    for problem in problems:
        print(f"FAIL: shardservices.4 {problem}")
    raise SystemExit(1)
print("ok: shardservices.4 checks-shard launches the services setup in the background before the toolchain and downloads, and the wait step falls back to the foreground script")
PY

if [ "$fail" -ne 0 ]; then
  echo "shard_services_setup: FAILED"
  exit 1
fi
echo "shard_services_setup: passed"
