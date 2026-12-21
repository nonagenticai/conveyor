#!/usr/bin/env bash
# Fixture matrix for scripts/ci/docker-pull-retry.sh, plus the workflow wiring that uses it.
# No Docker daemon, no registry, no network: `DOCKER` is a fake that answers from a mode file.
#
# The scenarios of conveyor#2302 bind here:
#   @verify=PULL.1 — a transient 504 is retried until the image pulls
#   @verify=PULL.2 — a persistent failure is propagated after exactly the bounded attempts
#   @verify=PULL.3 — every workflow image start step pulls through the helper before any docker run
#   @verify=PULL.4 — no image is named from Docker Hub; both jobs name the mirror (#2449)
#
# conveyor#2449 binds to the same assertions (the images' registry, not the helper's behaviour):
#   @verify=CIIMG.1 — both PG_IMAGE/REDIS_IMAGE values start with mirror.gcr.io/library/, twice over
#   @verify=CIIMG.2 — the start steps pull the mirrored images through the helper before any docker run
# The mirror is used because Docker Hub's anonymous pull limit is shared across a GitHub-hosted
# runner pool's egress IP; `mirror.gcr.io` serves the same images without that quota, and the
# retry helper stays for the mirror's own transient 504s.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

H=scripts/ci/docker-pull-retry.sh
WF=.github/workflows/ci-public.yml
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# A fake docker: the helper only ever calls `docker pull IMAGE`. It records every ref it is
# asked for, so the matrix can also prove no fallback image was substituted.
make_fake_docker() { # make_fake_docker <dir>
  local dir="$1"
  cat >"$dir/docker" <<'FAKE'
#!/usr/bin/env bash
set -euo pipefail
if [ "$1" != "pull" ]; then
  echo "fake docker: unexpected command: $*" >&2
  exit 99
fi
image="$2"
printf '%s\n' "$image" >>"${FAKE_LOG}"
n=$(wc -l <"${FAKE_LOG}" | tr -d ' ')
case "$(cat "${FAKE_MODE}")" in
  fail2)
    if [ "$n" -le 2 ]; then
      echo "docker: Error response from daemon: unknown: failed to resolve reference \"${image}\": failed to authorize: failed to fetch oauth token: unexpected status from POST request to https://auth.docker.io/token: 504 Gateway Timeout" >&2
      exit 1
    fi
    ;;
  always)
    echo "docker: Error response from daemon: unknown: failed to resolve reference \"${image}\": failed to authorize: failed to fetch oauth token: unexpected status from POST request to https://auth.docker.io/token: 504 Gateway Timeout" >&2
    exit 1
    ;;
  *)
    echo "fake docker: unknown mode $(cat "${FAKE_MODE}")" >&2
    exit 98
    ;;
esac
echo "Status: Downloaded newer image for ${image}"
FAKE
  chmod +x "$dir/docker"
}

# ── PULL.1: a transient 504 is retried until the image pulls ────────────────────────────────
t1="$tmp/t1"
mkdir -p "$t1"
make_fake_docker "$t1"
echo fail2 >"$t1/mode"
: >"$t1/log"
if DOCKER="$t1/docker" FAKE_LOG="$t1/log" FAKE_MODE="$t1/mode" DOCKER_PULL_BASE_DELAY=0 \
    bash "$H" docker.io/library/postgres:19 >"$t1/out" 2>"$t1/err"; then
  ok "PULL.1 a pull that fails twice with 504 exits 0"
else
  bad "PULL.1 the helper failed a transient 504: $(cat "$t1/err")"
fi
if [ "$(wc -l <"$t1/log" | tr -d ' ')" = "3" ]; then
  ok "PULL.1 it retried exactly twice (3 attempts)"
else
  bad "PULL.1 expected 3 attempts, saw $(wc -l <"$t1/log" | tr -d ' ')"
fi
if grep -vqx 'docker.io/library/postgres:19' "$t1/log"; then
  bad "PULL.1 a different image ref was pulled: $(cat "$t1/log")"
else
  ok "PULL.1 every attempt pulled the requested ref (no fallback image)"
fi

# ── PULL.2: a persistent failure is bounded and propagated ──────────────────────────────────
t2="$tmp/t2"
mkdir -p "$t2"
make_fake_docker "$t2"
echo always >"$t2/mode"
: >"$t2/log"
rc=0
DOCKER="$t2/docker" FAKE_LOG="$t2/log" FAKE_MODE="$t2/mode" DOCKER_PULL_BASE_DELAY=0 \
  DOCKER_PULL_ATTEMPTS=3 bash "$H" docker.io/library/redis:8.10.1-alpine >"$t2/out" 2>"$t2/err" || rc=$?
if [ "$rc" -ne 0 ]; then
  ok "PULL.2 a persistent failure exits non-zero (rc=${rc})"
else
  bad "PULL.2 a persistent failure exited 0"
fi
if [ "$(wc -l <"$t2/log" | tr -d ' ')" = "3" ]; then
  ok "PULL.2 it gave up after the bounded 3 attempts"
else
  bad "PULL.2 expected 3 attempts before giving up, saw $(wc -l <"$t2/log" | tr -d ' ')"
fi
if grep -q '504 Gateway Timeout' "$t2/err" && grep -q '::error::docker pull' "$t2/err"; then
  ok "PULL.2 the final error is printed, not swallowed"
else
  bad "PULL.2 the final error was swallowed: $(cat "$t2/err")"
fi
if grep -vqx 'docker.io/library/redis:8.10.1-alpine' "$t2/log"; then
  bad "PULL.2 a different image ref was pulled: $(cat "$t2/log")"
else
  ok "PULL.2 no fallback image was substituted"
fi

# ── PULL.3: every workflow start step pulls through the helper before any docker run ─────────
# #3281 added a second image start step: `checks-doc` runs workspace doctests against its own
# Postgres 19 and Redis pair (checks-shard keeps its pair for nextest). The two previously
# separate whole-workspace/queue jobs were already collapsed by #2575. The invariant is
# unchanged: every start step pulls both images through the helper before any docker run.
python3 - "$WF" <<'PY' || fail=1
import re
import sys

path = sys.argv[1]
lines = open(path, encoding="utf-8").read().splitlines()
start_marker = "- name: start Postgres 19 and Redis"
helper = 'bash scripts/ci/docker-pull-retry.sh "$PG_IMAGE" "$REDIS_IMAGE"'

starts = [
    i
    for i, line in enumerate(lines)
    if line.lstrip().startswith("- name:") and start_marker in line
]
if len(starts) != 2:
    raise SystemExit(f"FAIL: PULL.3 expected 2 image start steps, found {len(starts)}")

for index, start in enumerate(starts):
    end = len(lines)
    for j in range(start + 1, len(lines)):
        if re.match(r"^ {6}- ", lines[j]):
            end = j
            break
    block = lines[start:end]
    helper_at = next((k for k, line in enumerate(block) if helper in line), None)
    run_at = next(
        (k for k, line in enumerate(block) if line.strip().startswith("docker run")), None
    )
    if helper_at is None:
        raise SystemExit(f"FAIL: PULL.3 start step {index + 1} does not call the retry helper")
    if run_at is None:
        raise SystemExit(f"FAIL: PULL.3 start step {index + 1} has no docker run")
    if helper_at > run_at:
        raise SystemExit(
            f"FAIL: PULL.3 start step {index + 1} runs a container before pulling the images"
        )

# The images are named once each and pulled by tag: no tag drift and no fallback literal. They name the
# quota-free mirror (#2449): Docker Hub's anonymous limit is the runner pool's egress IP, which a retry
# cannot outlast.
for pinned in ("PG_IMAGE: mirror.gcr.io/library/postgres:19",
               "REDIS_IMAGE: mirror.gcr.io/library/redis:8.10.1-alpine"):
    count = sum(1 for line in lines if line.strip() == pinned)
    if count != 2:
        raise SystemExit(f"FAIL: PULL.3 expected {pinned!r} twice (shard + doc jobs), found {count}")

# @verify=PULL.4 — no image is named from Docker Hub any more
for bare in ("PG_IMAGE: postgres:19", "REDIS_IMAGE: library/redis:8.10.1-alpine"):
    left = sum(1 for line in lines if line.strip() == bare)
    if left:
        raise SystemExit(f"FAIL: PULL.4 Docker Hub image still named: {bare!r} x{left}")
mirrored = [line.strip() for line in lines if re.match(r"^\s+(PG|REDIS)_IMAGE:", line)]
if len(mirrored) != 4 or not all("mirror.gcr.io/library/" in m for m in mirrored):
    raise SystemExit(f"FAIL: PULL.4 expected 4 mirrored image values, found {mirrored}")

print("ok: PULL.3 the image start step pulls through the helper before any docker run")
print("ok: PULL.4 the shard job names the mirror; no Docker Hub reference remains")
PY

if [ "$fail" -ne 0 ]; then
  exit 1
fi
echo "docker pull retry: all scenarios pass"
