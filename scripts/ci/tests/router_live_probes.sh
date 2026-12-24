#!/usr/bin/env bash
# Offline contract test for scripts/probes/router_live_probe.sh (conveyor#626 re-audit, 2026-12-24).
#
# A loopback stub answers the router's /api/chat/completions with the shapes the live router
# returns (200 pgx-local, 404 unknown_model, 502 upstream_error, 503 queue_rejected+Retry-After)
# and records every request body. The probe script must send the documented knobs and classify
# each answer correctly; a control stub that drops Retry-After must make the 503 probe fail.
#
#   @verify=R626.P1.3 the probe sends stop/top_p/presence_penalty/parallel_tool_calls/
#                chat_template_kwargs and the null-content replay, and logs the stop-bounded cut
#   @verify=R626.P2.3 the probe exercises the omitted/""/gemma sentinels as 200 pgx-local and the
#                undeclared model as 404 unknown_model
#   @verify=R626.P3.4 the probe accepts a 503 carrying Retry-After and rejects one without it;
#                the pinned upstream 502 carries no Retry-After
#
# Offline: loopback only, no network, no gh, no clock.
# Usage: bash scripts/ci/tests/router_live_probes.sh [R626.P1.3|R626.P2.3|R626.P3.4]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|R626.P1.3|R626.P2.3|R626.P3.4) ;;
  *) echo "router_live_probes.sh: unknown scenario $only (want R626.P1.3|R626.P2.3|R626.P3.4)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }

tmp="$(mktemp -d)"
pids=()
cleanup() {
  for pid in "${pids[@]:-}"; do kill "$pid" 2>/dev/null || true; done
  rm -rf "$tmp"
}
trap cleanup EXIT

cat > "$tmp/stub.py" <<'PY'
import json
import pathlib
import sys

port_file = pathlib.Path(sys.argv[1])
log_file = pathlib.Path(sys.argv[2])
mode = sys.argv[3] if len(sys.argv) > 3 else "normal"

import http.server
import socketserver


def response(status, payload, headers=None):
    return status, payload, headers or {}


class Handler(http.server.BaseHTTPRequestHandler):
    def do_POST(self):
        length = int(self.headers.get("Content-Length", "0"))
        raw = self.rfile.read(length).decode("utf-8", "replace")
        try:
            body = json.loads(raw)
        except json.JSONDecodeError:
            body = {"__unparsed__": raw}
        x_provider = self.headers.get("X-Provider", "")
        entry = {"path": self.path, "x_provider": x_provider, "body": body,
                 "auth_present": bool(self.headers.get("Authorization"))}
        with log_file.open("a", encoding="utf-8") as handle:
            handle.write(json.dumps(entry, sort_keys=True) + "\n")
        model = body.get("model", "__omitted__") if isinstance(body, dict) else ""
        if x_provider:
            status, payload, hdrs = response(
                502,
                {"detail": "Pinned provider 'pgx-local' failed: HTTP 404"},
                {"x-ir-error-classification": "upstream_error"},
            )
        elif model == "shed-test":
            headers = {"x-ir-error-classification": "queue_rejected"}
            if mode != "no-retry-after":
                headers["Retry-After"] = "5"
            status, payload, hdrs = response(503, {"detail": "provider slot wait exhausted"}, headers)
        elif model == "claude-sonnet-5-5":
            status, payload, hdrs = response(
                404,
                {"detail": "Unknown model: 'claude-sonnet-5-5'."},
                {"x-ir-error-classification": "unknown_model"},
            )
        else:
            content = "OK."
            if isinstance(body, dict) and "stop" in body:
                content = "one two three four"
            status, payload, hdrs = response(
                200,
                {
                    "choices": [{"finish_reason": "stop", "index": 0,
                                 "message": {"content": content, "role": "assistant"}}],
                    "model": model if model != "__omitted__" else "gemma",
                    "served_model": "local-llm",
                    "served_provider": "pgx-local",
                },
            )
        data = json.dumps(payload).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        for name, value in hdrs.items():
            self.send_header(name, value)
        self.end_headers()
        self.wfile.write(data)

    def log_message(self, *args):
        pass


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

start_stub() { # start_stub <prefix> [mode] -> sets STUB_PORT, STUB_LOG
  local prefix="$1" mode="${2:-normal}"
  STUB_LOG="$tmp/$prefix.log"
  : > "$STUB_LOG"
  python3 "$tmp/stub.py" "$tmp/$prefix.port" "$STUB_LOG" "$mode" &
  pids+=($!)
  wait_for_port "$tmp/$prefix.port" || { echo "stub $prefix did not start" >&2; exit 1; }
  STUB_PORT="$(cat "$tmp/$prefix.port")"
}

run_probe() { # run_probe <outfile> <probe ids...>
  local out="$1"; shift
  local args=()
  for id in "$@"; do args+=(--probe "$id"); done
  INFERENCE_ROUTER_TOKEN=stub-token \
    bash scripts/probes/router_live_probe.sh --host 127.0.0.1 --port "$STUB_PORT" \
      "${args[@]}" > "$out" 2>&1
}

python_check() { # python_check <file> <expression using `reqs`>
  python3 -I - "$1" "$2" <<'PY'
import json, sys, textwrap
reqs = [json.loads(line) for line in open(sys.argv[1], encoding="utf-8") if line.strip()]
expr = textwrap.dedent(sys.argv[2]).strip()
ok = eval("(" + expr + ")", {"reqs": reqs})  # noqa: S307 — fixed expressions written here
sys.exit(0 if ok else 1)
PY
}

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# --------------------------------------------------------------------------- R626.P1
if wants R626.P1.3; then
  start_stub p1
  if run_probe "$tmp/p1.out" R626.P1.stop R626.P1.knobs R626.P1.null && \
     [ "$(grep -c 'verdict: PASS' "$tmp/p1.out")" = 3 ] && \
     ! grep -q 'verdict: FAIL' "$tmp/p1.out" && \
     python_check "$STUB_LOG" '
       len(reqs) == 3 and
       reqs[0]["body"].get("stop") == [" five"] and
       reqs[0]["body"].get("model") == "default" and
       reqs[1]["body"].get("top_p") == 0.9 and
       reqs[1]["body"].get("presence_penalty") == 0.0 and
       reqs[1]["body"].get("parallel_tool_calls") is False and
       reqs[1]["body"].get("chat_template_kwargs") == {"enable_thinking": False} and
       any(m.get("content") is None for m in reqs[2]["body"].get("messages", [])) and
       all(r["auth_present"] for r in reqs)
     '; then
    ok "R626.P1.3 the probe sends stop/top_p/null-replay and logs the stop-bounded cut"
  else
    bad "R626.P1.3 probe contract (see $tmp/p1.out)"
  fi
fi

# --------------------------------------------------------------------------- R626.P2
if wants R626.P2.3; then
  start_stub p2
  if run_probe "$tmp/p2.out" R626.P2.sentinels R626.P2.unknown && \
     [ "$(grep -c 'verdict: PASS' "$tmp/p2.out")" = 2 ] && \
     ! grep -q 'verdict: FAIL' "$tmp/p2.out" && \
     python_check "$STUB_LOG" '
       len(reqs) == 4 and
       reqs[0]["body"].get("model", "__omitted__") == "__omitted__" and
       reqs[1]["body"].get("model") == "" and
       reqs[2]["body"].get("model") == "gemma" and
       reqs[3]["body"].get("model") == "claude-sonnet-5-5"
     '; then
    ok "R626.P2.3 the probe exercises the omitted/empty/gemma sentinels and the 404 unknown model"
  else
    bad "R626.P2.3 probe contract (see $tmp/p2.out)"
  fi
fi

# --------------------------------------------------------------------------- R626.P3
if wants R626.P3.4; then
  start_stub p3
  p3_ok=1
  run_probe "$tmp/p3.out" R626.P3.retry_after R626.P3.upstream502 || p3_ok=0
  [ "$p3_ok" = 1 ] && [ "$(grep -c 'verdict: PASS' "$tmp/p3.out")" = 2 ] && ! grep -q 'verdict: FAIL' "$tmp/p3.out" || p3_ok=0
  python_check "$STUB_LOG" 'len(reqs) == 2 and reqs[1]["x_provider"] == "pgx-local"' || p3_ok=0
  # Control: without Retry-After on the 503 the probe must fail (not classify vacuously).
  start_stub p3ctrl no-retry-after
  if run_probe "$tmp/p3ctrl.out" R626.P3.retry_after; then
    p3_ok=0
  fi
  grep -q 'verdict: FAIL' "$tmp/p3ctrl.out" || p3_ok=0
  if [ "$p3_ok" = 1 ]; then
    ok "R626.P3.4 the probe accepts a 503 with Retry-After, rejects one without it, and logs the 502 without Retry-After"
  else
    bad "R626.P3.4 probe contract (see $tmp/p3.out and $tmp/p3ctrl.out)"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
