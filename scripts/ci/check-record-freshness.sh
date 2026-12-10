#!/usr/bin/env bash
# check-record-freshness.sh — the served standards record's age and provenance (#1022 P3).
#
# The record is fresh when it was generated within the declared interval and its `git_sha` is an
# ancestor-or-self of the base it claims. Anything else is named and exits 1 — a stale record is
# never silently current.
#
# The fetch carries the real record: the served file is ~12 MB, so the default budget is 120 s
# with two retries on a transient failure (#1929). An exhausted transfer exits 3 — a transport
# problem, never reported as a record divergence.
#
# Usage:
#   scripts/ci/check-record-freshness.sh --url https://conveyor.nonagentic.ai/design/data/standards.json --base origin/main
#   scripts/ci/check-record-freshness.sh --file docs/design/data/standards.json
#   scripts/ci/check-record-freshness.sh --self-test
#
# Exit: 0 fresh and on the base; 1 a named record failure (age, ancestry); 2 input trouble (an
# unreadable or unparseable record, a bad argument); 3 the URL could not be transferred after
# every attempt (a transport failure, never a divergence).
set -euo pipefail

max_age=30
url=""
file=""
base=""
timeout=120
retries=2
retry_delay=2
self_test=0
while [ $# -gt 0 ]; do
  case "$1" in
    --url) url="$2"; shift 2 ;;
    --file) file="$2"; shift 2 ;;
    --base) base="$2"; shift 2 ;;
    --max-age-minutes) max_age="$2"; shift 2 ;;
    --timeout) timeout="$2"; shift 2 ;;
    --retries) retries="$2"; shift 2 ;;
    --retry-delay) retry_delay="$2"; shift 2 ;;
    --self-test) self_test=1; shift ;;
    -h|--help) sed -n '2,20p' "$0"; exit 0 ;;
    *) echo "check-record-freshness: unknown argument $1" >&2; exit 2 ;;
  esac
done

inspect() {
  # $1 = the record file. The record's own timestamp and sha are the evidence; nothing is assumed.
  python3 -I - "$1" "$max_age" "$base" <<'PY'
import json
import subprocess
import sys
from datetime import datetime, timezone

path, max_age, base = sys.argv[1], int(sys.argv[2]), sys.argv[3]
try:
    document = json.load(open(path, encoding="utf-8"))
except (OSError, ValueError) as error:
    print(f"check-record-freshness: unreadable record: {error}", file=sys.stderr)
    sys.exit(2)
raw = document.get("generated_at")
try:
    at = datetime.fromisoformat(str(raw).replace("Z", "+00:00"))
except ValueError:
    print(f"check-record-freshness: no parseable generated_at ({raw!r})", file=sys.stderr)
    sys.exit(2)
if at.tzinfo is None:
    at = at.replace(tzinfo=timezone.utc)
age = max(0, int((datetime.now(timezone.utc) - at).total_seconds()))
sha = str(document.get("git_sha") or "")
print(
    f"check-record-freshness: generated_at {at.isoformat()} age {age // 60}m{age % 60}s "
    f"git_sha {sha[:12] or 'absent'}"
)
if base and sha:
    ancestor = (
        subprocess.run(
            ["git", "merge-base", "--is-ancestor", sha, base],
            capture_output=True,
        ).returncode
        == 0
    )
    if not ancestor:
        print(
            f"check-record-freshness: git_sha {sha[:12]} is not an ancestor-or-self of {base}",
            file=sys.stderr,
        )
        sys.exit(1)
if age > max_age * 60:
    print(
        f"check-record-freshness: the record is {age // 60} minutes old; "
        f"the published interval is {max_age} minutes",
        file=sys.stderr,
    )
    sys.exit(1)
sys.exit(0)
PY
}

if [ "$self_test" = 1 ]; then
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  now="$(python3 -c 'from datetime import datetime,timezone; print(datetime.now(timezone.utc).isoformat())')"
  old="$(python3 -c 'from datetime import datetime,timezone,timedelta; print((datetime.now(timezone.utc)-timedelta(hours=2)).isoformat())')"
  printf '{"generated_at": "%s", "git_sha": ""}\n' "$now" > "$tmp/fresh.json"
  printf '{"generated_at": "%s", "git_sha": ""}\n' "$old" > "$tmp/stale.json"
  printf '{"artefacts": []}\n' > "$tmp/unstamped.json"
  "$0" --file "$tmp/fresh.json" > /dev/null || { echo "self-test: a fresh record failed" >&2; exit 1; }
  if "$0" --file "$tmp/stale.json" > /dev/null 2> "$tmp/stale.log"; then
    echo "self-test: a two-hour-old record passed" >&2
    exit 1
  fi
  grep -q 'minutes old' "$tmp/stale.log" || { echo "self-test: the stale refusal named no age" >&2; cat "$tmp/stale.log" >&2; exit 1; }
  if "$0" --file "$tmp/unstamped.json" > /dev/null 2>&1; then
    echo "self-test: an unstamped record passed" >&2
    exit 1
  fi
  # The ancestry rule is the one that catches a squash-orphaned stamp. Prove both directions:
  # the checked-out commit passes, an unrelated commit fails and names the rule.
  head="$(git rev-parse HEAD 2>/dev/null || true)"
  if [ -n "$head" ]; then
    empty_tree="$(printf '' | git mktree)"
    orphan="$(
      GIT_AUTHOR_NAME="freshness self-test" GIT_AUTHOR_EMAIL="freshness@example.invalid" \
      GIT_COMMITTER_NAME="freshness self-test" GIT_COMMITTER_EMAIL="freshness@example.invalid" \
      git commit-tree "$empty_tree" -m "freshness self-test orphan"
    )"
    printf '{"generated_at": "%s", "git_sha": "%s"}\n' "$now" "$head" > "$tmp/ancestor.json"
    printf '{"generated_at": "%s", "git_sha": "%s"}\n' "$now" "$orphan" > "$tmp/orphan.json"
    "$0" --file "$tmp/ancestor.json" --base "$head" > /dev/null || {
      echo "self-test: the checked-out commit failed the ancestry rule" >&2
      exit 1
    }
    if "$0" --file "$tmp/orphan.json" --base "$head" > /dev/null 2> "$tmp/orphan.log"; then
      echo "self-test: an unrelated git_sha passed the ancestry rule" >&2
      exit 1
    fi
    grep -q 'not an ancestor-or-self' "$tmp/orphan.log" || {
      echo "self-test: the ancestry refusal did not name the rule" >&2
      cat "$tmp/orphan.log" >&2
      exit 1
    }
  fi
  # The transfer cases (#1929) run against a local stub: no network and no 12 MB fixture.
  # The default budget must fit the real record (~12 MB; measured 2026-12-08: 1,889,047 bytes in
  # 15 s before the old fixed timeout fired).
  grep -Eq '^timeout=1[2-9][0-9]$|^timeout=[2-9][0-9][0-9]$' "$0" || {
    echo "self-test: the default fetch timeout is below 120 s" >&2
    exit 1
  }
  port_file="$tmp/stub-port"
  python3 -I - "$port_file" <<'PY' &
import http.server
import json
import socketserver
import sys
import time
from datetime import datetime, timezone

BODY = json.dumps({
    "generated_at": datetime.now(timezone.utc).isoformat(),
    "git_sha": "",
}).encode()


class Handler(http.server.BaseHTTPRequestHandler):
    hits = 0

    def log_message(self, *args):
        pass

    def send_record(self):
        self.send_response(200)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(BODY)))
        self.end_headers()

    def do_GET(self):
        if self.path == "/record":
            self.send_record()
            self.wfile.write(BODY)
        elif self.path == "/slow":
            # Two chunks with a pause between them: the transfer completes only when the budget
            # permits it, and the run reports the bytes it received.
            self.send_record()
            half = len(BODY) // 2
            self.wfile.write(BODY[:half])
            self.wfile.flush()
            time.sleep(2)
            self.wfile.write(BODY[half:])
        elif self.path == "/flaky":
            Handler.hits += 1
            if Handler.hits <= 2:
                self.send_response(503)
                self.send_header("content-length", "0")
                self.end_headers()
            else:
                self.send_record()
                self.wfile.write(BODY)
        elif self.path == "/hang":
            time.sleep(30)
        else:
            self.send_response(404)
            self.send_header("content-length", "0")
            self.end_headers()


with socketserver.TCPServer(("127.0.0.1", 0), Handler) as server:
    with open(sys.argv[1], "w", encoding="utf-8") as handle:
        handle.write(str(server.server_address[1]))
    server.serve_forever()
PY
  stub=$!
  trap 'kill "$stub" 2>/dev/null || true; rm -rf "$tmp"' EXIT
  for _ in $(seq 1 50); do
    [ -s "$port_file" ] && break
    sleep 0.1
  done
  [ -s "$port_file" ] || {
    echo "self-test: the transfer stub did not start" >&2
    exit 1
  }
  port="$(cat "$port_file")"
  # @verify=fetch-carries-record — a slow transfer completes within the configured budget and reports the bytes.
  if ! "$0" --url "http://127.0.0.1:$port/slow" --timeout 5 > "$tmp/slow.log" 2>&1; then
    echo "self-test: a slow transfer failed within the configured timeout" >&2
    cat "$tmp/slow.log" >&2
    exit 1
  fi
  grep -q 'fetched' "$tmp/slow.log" || {
    echo "self-test: the slow transfer did not report the bytes it received" >&2
    cat "$tmp/slow.log" >&2
    exit 1
  }
  # @verify=fetch-retries-transient — the first two attempts fail and the third succeeds; the run names the attempts.
  if ! "$0" --url "http://127.0.0.1:$port/flaky" --retries 2 --retry-delay 0 > "$tmp/flaky.log" 2>&1; then
    echo "self-test: a transient failure was not retried to success" >&2
    cat "$tmp/flaky.log" >&2
    exit 1
  fi
  grep -q '3 attempt(s)' "$tmp/flaky.log" || {
    echo "self-test: the retry did not report three attempts" >&2
    cat "$tmp/flaky.log" >&2
    exit 1
  }
  # @verify=transfer-failure-exit-3 — every attempt times out: exit 3, naming the bytes and the attempts, never the
  # divergence wording.
  status=0
  "$0" --url "http://127.0.0.1:$port/hang" --timeout 1 --retries 1 --retry-delay 0 \
    > "$tmp/hang.out" 2> "$tmp/hang.log" || status=$?
  [ "$status" -eq 3 ] || {
    echo "self-test: an exhausted transfer exited $status, not 3" >&2
    cat "$tmp/hang.log" >&2
    exit 1
  }
  grep -q 'TRANSFER FAILURE' "$tmp/hang.log" || {
    echo "self-test: the transfer failure did not name its cause" >&2
    cat "$tmp/hang.log" >&2
    exit 1
  }
  grep -q '2 attempt(s)' "$tmp/hang.log" || {
    echo "self-test: the transfer failure did not name the attempts" >&2
    cat "$tmp/hang.log" >&2
    exit 1
  }
  if grep -qi 'divergen' "$tmp/hang.log"; then
    echo "self-test: a transfer failure used the divergence wording" >&2
    cat "$tmp/hang.log" >&2
    exit 1
  fi
  echo "check-record-freshness: self-test ok"
  exit 0
fi

if [ -n "$url" ]; then
  tmp="$(mktemp)"
  trap 'rm -f "$tmp"' EXIT
  attempts=0
  max_attempts=$((retries + 1))
  bytes=0
  fetched=0
  while [ "$attempts" -lt "$max_attempts" ]; do
    attempts=$((attempts + 1))
    status=0
    # `--write-out` prints the bytes received even when the transfer fails (a timeout keeps the
    # partial count), so a red can name what actually arrived instead of "did not answer".
    bytes="$(curl -fsS --max-time "$timeout" --write-out '%{size_download}' -o "$tmp" "$url")" \
      || status=$?
    if [ "$status" -eq 0 ]; then
      fetched=1
      break
    fi
    bytes="${bytes:-0}"
    echo "check-record-freshness: attempt $attempts/$max_attempts transferred ${bytes} bytes from $url (curl exit $status)" >&2
    if [ "$attempts" -lt "$max_attempts" ]; then
      sleep "$retry_delay"
    fi
  done
  if [ "$fetched" -ne 1 ]; then
    echo "check-record-freshness: TRANSFER FAILURE: $url did not answer after $attempts attempt(s); ${bytes:-0} bytes received (timeout ${timeout}s)" >&2
    exit 3
  fi
  echo "check-record-freshness: fetched ${bytes:-0} bytes in $attempts attempt(s)" >&2
  inspect "$tmp"
  exit $?
fi

if [ -n "$file" ]; then
  inspect "$file"
  exit $?
fi

echo "check-record-freshness: name --url, --file or --self-test" >&2
exit 2
