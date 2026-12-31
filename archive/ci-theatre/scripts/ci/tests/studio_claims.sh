#!/usr/bin/env bash
# studio_claims.sh — the executed per-scenario proof for the studio claim record (#2495).
#
# Usage:
#   bash scripts/ci/tests/studio_claims.sh <ID>   # one scenario; prints `ok: <ID>` or `FAIL: <ID>`
#   bash scripts/ci/tests/studio_claims.sh        # every scenario, one `ok:`/`FAIL:` line each
#
# `scripts/ci/scenario_attest.py --run-harness` runs this script for each scenario whose
# `Verify:` line is `bash scripts/ci/tests/studio_claims.sh <ID>` and reads its `ok: <ID>` /
# `FAIL: <ID>` lines. Each id runs the scenario's real check and prints `ok: <ID>` only when
# that check exits 0.
#
#   P1.1         python3 scripts/build-coverage.py && python3 -I scripts/ci/check-claims-feed.py
#   P1.2         python3 -I scripts/ci/check-claims-feed.py --self-test
#   P2.1-P2.3,
#   P3.1         node docs/design/scripts/check-v2.cjs
#   P4.1         node docs/design/scripts/check-coverage.cjs --self-test
#   P5.1, P5.2   python3 -I scripts/ci/check-served-claims.py --file docs/design/data/coverage.js
#                and --self-test
#
# P5's live half (`python3 -I scripts/ci/check-served-claims.py` against the served
# https://conveyor.nonagentic.ai/design/data/coverage.js) is deployment-gated by the design-pack
# publish and is NOT asserted here. The harness proves the offline contract: the built local
# coverage document carries the ledger's per-kind counts (P5.1) and every category stays within
# its sample, with the checker's own refusal self-test green (P5.2).
#
# check-v2.cjs needs playwright-core and a Chrome. In a checkout without them (the CI
# scenario-attest job) the harness installs the pinned playwright-core and points CHROME_BIN at
# a system Chrome; a full check-v2 run is cached for this HEAD/input content so the four v2
# scenarios in one attestation do not run the same browser check four times.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd))"
cd "$ROOT" || exit 1

V2_IDS="P2.1 P2.2 P2.3 P3.1"
ALL_IDS="P1.1 P1.2 P2.1 P2.2 P2.3 P3.1 P4.1 P5.1 P5.2"

build_coverage() {
  python3 scripts/build-coverage.py >/dev/null
}

tail_line() {
  tail -1 "$1" 2>/dev/null | tr -d '\n'
}

ensure_playwright() {
  if ! node -e 'require.resolve("playwright-core")' >/dev/null 2>&1; then
    if ! npm install --prefix "$ROOT" --no-save --no-package-lock playwright-core@1.62.1 >/dev/null 2>&1; then
      echo "studio_claims: npm install playwright-core@1.62.1 failed" >&2
      return 1
    fi
  fi
  if [ -z "${CHROME_BIN:-}" ]; then
    local candidate
    for candidate in \
      "$(command -v google-chrome 2>/dev/null || true)" \
      "$(command -v google-chrome-stable 2>/dev/null || true)" \
      "$(command -v chromium 2>/dev/null || true)" \
      "$(command -v chromium-browser 2>/dev/null || true)" \
      /usr/bin/google-chrome /usr/bin/google-chrome-stable /usr/bin/chromium \
      /usr/bin/chromium-browser "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"; do
      if [ -n "$candidate" ] && [ -x "$candidate" ]; then
        export CHROME_BIN="$candidate"
        break
      fi
    done
  fi
  if [ -z "${CHROME_BIN:-}" ] && [ -f "$ROOT/node_modules/playwright-core/cli.js" ] \
      && [ ! -d "${HOME}/.cache/ms-playwright" ]; then
    node "$ROOT/node_modules/playwright-core/cli.js" install chromium >/dev/null 2>&1 || true
  fi
  return 0
}

hash_stdin() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum | awk '{print $1}'
  else
    shasum -a 256 | awk '{print $1}'
  fi
}

v2_cache_file() {
  local key
  key="$( {
    git rev-parse HEAD 2>/dev/null || echo no-head
    git status --porcelain 2>/dev/null || true
    cat docs/design/scripts/check-v2.cjs docs/design/v2.js docs/design/studio.html 2>/dev/null
  } | hash_stdin )"
  printf '%s/studio-claims-v2-%s.ok' "${TMPDIR:-/tmp}" "$key"
}

# The design pack is a build output: a fresh checkout carries the tracked inputs and none of the
# generated data/v2.js pages read (data/coverage.json, data/standards.js, docs/documents.js).
# Materialise the same source-derived half the design-pack build makes, with the documented
# scripts and no pandoc requirement beyond install-tool.sh's pinned release.
prepare_pack_for_v2() {
  if [ ! -f docs/design/data/manifest.json ]; then
    bash scripts/ci/fetch-design-pack.sh >/dev/null 2>&1 || return 1
  fi
  build_coverage || return 1
  if [ ! -f docs/design/data/output-standard.js ]; then
    python3 - "$ROOT" <<'PY' || return 1
import json
import sys
from pathlib import Path

root = Path(sys.argv[1])
seed = json.loads((root / "seed/output-standard.json").read_text(encoding="utf-8"))
(root / "docs/design/data/output-standard.js").write_text(
    "window.CONVEYOR_OUTPUT_STANDARD = " + json.dumps(seed, indent=2, ensure_ascii=False) + ";\n",
    encoding="utf-8",
)
PY
  fi
  if [ ! -f docs/design/docs/documents.js ]; then
    if ! command -v pandoc >/dev/null 2>&1; then
      local bindir
      bindir="$(bash scripts/ci/install-tool.sh pandoc 2>/dev/null || true)"
      [ -n "$bindir" ] && export PATH="$bindir:$PATH"
    fi
    command -v pandoc >/dev/null 2>&1 || {
      echo "studio_claims: pandoc unavailable (install-tool.sh failed)" >&2
      return 1
    }
    python3 docs/design/scripts/build-docs.py >/dev/null 2>&1 || return 1
  fi
  if [ ! -f docs/design/data/standards.js ]; then
    PACK_CARRY_REGISTER=1 bash docs/design/scripts/publish-standards.sh >/dev/null 2>&1 || return 1
  fi
  return 0
}

run_v2() {
  local cache
  cache="$(v2_cache_file)"
  if [ -f "$cache" ]; then
    local id
    for id in $V2_IDS; do echo "ok: $id"; done
    return 0
  fi
  local reason=""
  if ! prepare_pack_for_v2; then
    reason="the design pack data could not be materialised"
  elif ! ensure_playwright; then
    reason="playwright-core/Chrome unavailable"
  else
    local log rc=0
    log="$(mktemp "${TMPDIR:-/tmp}/studio-claims-v2.XXXXXX")"
    node docs/design/scripts/check-v2.cjs >"$log" 2>&1 || rc=$?
    if [ "$rc" -eq 0 ]; then
      : >"$cache"
      rm -f "$log"
      local id
      for id in $V2_IDS; do echo "ok: $id"; done
      return 0
    fi
    reason="check-v2 exit $rc: $(tail_line "$log")"
    rm -f "$log"
  fi
  local id
  for id in $V2_IDS; do echo "FAIL: $id — $reason"; done
  return 1
}

run_one() {
  local id="$1" log rc=0
  log="$(mktemp "${TMPDIR:-/tmp}/studio-claims.XXXXXX")"
  case "$id" in
    P1.1)
      ( build_coverage && python3 -I scripts/ci/check-claims-feed.py ) >"$log" 2>&1 || rc=$?
      ;;
    P1.2)
      python3 -I scripts/ci/check-claims-feed.py --self-test >"$log" 2>&1 || rc=$?
      ;;
    P4.1)
      ( build_coverage && node docs/design/scripts/check-coverage.cjs --self-test ) >"$log" 2>&1 || rc=$?
      ;;
    P5.1|P5.2)
      ( build_coverage && python3 -I scripts/ci/check-served-claims.py --file docs/design/data/coverage.js ) >"$log" 2>&1 || rc=$?
      if [ "$rc" -eq 0 ]; then
        python3 -I scripts/ci/check-served-claims.py --self-test >>"$log" 2>&1 || rc=$?
      fi
      ;;
    *)
      echo "FAIL: $id — unknown scenario"
      rm -f "$log"
      return 1
      ;;
  esac
  if [ "$rc" -eq 0 ]; then
    echo "ok: $id"
  else
    echo "FAIL: $id — exit $rc: $(tail_line "$log")"
  fi
  rm -f "$log"
  return "$rc"
}

only="${1:-}"
status=0
case "$only" in
  "")
    run_one P1.1 || status=1
    run_one P1.2 || status=1
    run_v2 || status=1
    run_one P4.1 || status=1
    run_one P5.1 || status=1
    run_one P5.2 || status=1
    ;;
  P2.1|P2.2|P2.3|P3.1)
    run_v2 || status=1
    ;;
  P1.1|P1.2|P4.1|P5.1|P5.2)
    run_one "$only" || status=1
    ;;
  *)
    echo "FAIL: $only — unknown scenario (expected one of: $ALL_IDS)"
    status=1
    ;;
esac
exit "$status"
