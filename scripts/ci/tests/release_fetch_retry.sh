#!/usr/bin/env bash
# Prove the adopted release-fetch flag set retries the failure that actually happened:
# GitHub's HTTP 618 (observed 2026-11-30 on main run 46510454989: `curl: (22) ... error: 618`).
#
# No network: a loopback server answers 618 twice, then 200. curl with
# `--retry N --retry-all-errors` must reach the third answer; the same curl without
# `--retry-all-errors` must stop at the first 618. Both assertions are needed — a test that
# only proved the first would pass with retries that do not exist.
#
# The retry delay is 1 s here instead of the production 5 s only to keep the test fast; the
# flags under test are the retry CONDITIONS.
set -euo pipefail

tmp="$(mktemp -d)"
pids=()
cleanup() {
  for pid in "${pids[@]:-}"; do
    kill "$pid" 2>/dev/null || true
  done
  rm -rf "$tmp"
}
trap cleanup EXIT

cat > "$tmp/server.py" <<'PY'
import http.server
import pathlib
import socketserver
import sys

port_file = pathlib.Path(sys.argv[1])
hits_file = pathlib.Path(sys.argv[2])
payload = sys.argv[3].encode()
state = {"hits": 0}


class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        state["hits"] += 1
        hits_file.write_text(str(state["hits"]))
        if state["hits"] <= 2:
            self.send_response(618)
            self.end_headers()
            self.wfile.write(b"transient")
        else:
            self.send_response(200)
            self.send_header("Content-Length", str(len(payload)))
            self.end_headers()
            self.wfile.write(payload)

    def log_message(self, *args):
        pass


# Port 0 = an ephemeral loopback port. Never a fixed port (port 8000 is reserved on this box).
with socketserver.TCPServer(("127.0.0.1", 0), Handler) as server:
    port_file.write_text(str(server.server_address[1]))
    server.serve_forever()
PY

wait_for_port() { # wait_for_port <port-file>
  for _ in $(seq 1 50); do
    [ -s "$1" ] && return 0
    sleep 0.1
  done
  return 1
}

# 1 — the adopted flag set retries the two 618s and delivers the asset.
python3 "$tmp/server.py" "$tmp/port-a" "$tmp/hits-a" "retried-ok" &
pids+=($!)
wait_for_port "$tmp/port-a"
port="$(cat "$tmp/port-a")"
if ! curl -fsSL --retry 5 --retry-delay 1 --retry-all-errors --connect-timeout 5 \
    -o "$tmp/asset-a" "http://127.0.0.1:${port}/asset"; then
  echo "FAIL: the adopted flags did not survive two HTTP 618s" >&2
  exit 1
fi
[ "$(cat "$tmp/asset-a")" = "retried-ok" ] || {
  echo "FAIL: the retried download's payload does not match" >&2
  exit 1
}
[ "$(cat "$tmp/hits-a")" = "3" ] || {
  echo "FAIL: expected 3 requests with retries, saw $(cat "$tmp/hits-a")" >&2
  exit 1
}
echo "PASS: the adopted flags retried two 618s and delivered the asset (3 requests)"

# 2 — control: without --retry-all-errors the same server stops at the first 618.
python3 "$tmp/server.py" "$tmp/port-b" "$tmp/hits-b" "never" &
pids+=($!)
wait_for_port "$tmp/port-b"
port="$(cat "$tmp/port-b")"
set +e
curl -fsSL --retry 5 --retry-delay 1 --connect-timeout 5 \
  -o "$tmp/asset-b" "http://127.0.0.1:${port}/asset" 2>/dev/null
rc=$?
set -e
[ "$rc" -eq 22 ] || {
  echo "FAIL: expected curl exit 22 without --retry-all-errors, got $rc" >&2
  exit 1
}
[ "$(cat "$tmp/hits-b")" = "1" ] || {
  echo "FAIL: expected 1 request without --retry-all-errors, saw $(cat "$tmp/hits-b")" >&2
  exit 1
}
echo "PASS: without --retry-all-errors the first 618 stops the transfer (exit 22, 1 request)"
