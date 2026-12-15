#!/usr/bin/env bash
# Fixture matrix for the per-path test stubs (conveyor#2655).
#
# @verify=STUB.1 the credential-rotation stub routes POST /api/jobs and 404s the rest
# @verify=STUB.2 the interaction-dispatch stub routes POST / and 404s the rest
# @verify=STUB.3 the licences mint stub routes POST /internal/tenants/{tenant}/bundle-token and 404s the rest
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

only="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

runs() {
  [ -z "$only" ] && return 0
  [ "$1" = "$only" ] && return 0
  case "$1" in
    "$only"[a-z]) return 0 ;;
  esac
  return 1
}

# ---------------------------------------------------------------- STUB.1
if runs STUB.1; then
  if python3 -I - crates/actions/tests/credential_rotation.rs <<'PY'
import re
import sys

text = open(sys.argv[1], encoding="utf-8").read()
start = text.index("impl Stub {")
end = text.index("impl Drop for Stub", start)
body = text[start:end]
assert re.search(r'\.route\(\s*"/api/jobs"\s*,\s*axum::routing::post\(answer\)\s*\)', body), body
assert re.search(r'\.fallback\(\s*\|\|\s*async\s*\{\s*StatusCode::NOT_FOUND\s*\}\s*\)', body), body
assert ".fallback(answer)" not in body, body
PY
  then
    ok "STUB.1 the credential-rotation stub routes POST /api/jobs and 404s the rest"
  else
    bad "STUB.1 the credential-rotation stub still has a catch-all or no explicit route"
  fi
fi

# ---------------------------------------------------------------- STUB.2
if runs STUB.2; then
  if python3 -I - apps/server/tests/interaction_dispatch.rs <<'PY'
import re
import sys

text = open(sys.argv[1], encoding="utf-8").read()
start = text.index("async fn stub()")
end = text.index("struct Fixture", start)
body = text[start:end]
assert re.search(r'\.route\(\s*"/"\s*,', body), body
assert "axum::routing::post(" in body, body
assert re.search(r'\.fallback\(\s*\|\|\s*async\s*\{\s*axum::http::StatusCode::NOT_FOUND\s*\}\s*\)', body), body
assert ".fallback(any(" not in body and ".fallback(axum::routing::any(" not in body, body
PY
  then
    ok "STUB.2 the interaction-dispatch stub routes POST / and 404s the rest"
  else
    bad "STUB.2 the interaction-dispatch stub still has a catch-all or no explicit route"
  fi
fi

# ---------------------------------------------------------------- STUB.3
if runs STUB.3; then
  if python3 -I - apps/server/tests/upstream_tokens.rs <<'PY'
import re
import sys

text = open(sys.argv[1], encoding="utf-8").read()
start = text.index("async fn licences_stub()")
end = text.index("#[tokio::test", start)
body = text[start:end]
assert re.search(
    r'\.route\(\s*"/internal/tenants/\{tenant\}/bundle-token"\s*,', body
), body
assert "axum::routing::post(" in body, body
assert re.search(r'\.fallback\(\s*\|\|\s*async\s*\{\s*axum::http::StatusCode::NOT_FOUND\s*\}\s*\)', body), body
assert ".fallback(axum::routing::post(" not in body, body
PY
  then
    ok "STUB.3 the licences mint stub routes the bundle-token path and 404s the rest"
  else
    bad "STUB.3 the licences mint stub still has a catch-all or no explicit route"
  fi
fi

if [ "$fail" -ne 0 ]; then
  echo "stub_paths: FAILED" >&2
  exit 1
fi
[ -n "$only" ] || echo "stub_paths: all fixtures passed"
exit 0
