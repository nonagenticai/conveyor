#!/usr/bin/env bash
# Acceptance fixture for the betterleaks 2.0.3 upgrade (conveyor#4355).
#
# Scenarios (pass one, or `all`):
#   blv2.1  config check passes; the nonagentic-licenses-token canary is detected;
#           the tracked-files scan returns 0 findings on betterleaks 2.0.3
#   blv2.2  workflow and gate scripts pin 2.0.3 and the v2 CLI; gate_remote_full passes
#   blv2.3  docs and skills name 2.0.3 (historical evidence excluded)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
TOP="$PWD"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

SB="$(mktemp -d "${TMPDIR:-/tmp}/betterleaks-v2-test.XXXXXX")"
trap 'rm -rf "$SB"' EXIT

resolve_betterleaks() {
  if [ -x "$HOME/.local/share/betterleaks/2.0.3/betterleaks" ]; then
    printf '%s\n' "$HOME/.local/share/betterleaks/2.0.3/betterleaks"
  elif command -v betterleaks >/dev/null 2>&1; then
    command -v betterleaks
  else
    return 1
  fi
}

run_blv21() {
  fail=0
  local bl blv out rc
  bl="$(resolve_betterleaks || true)"
  if [ -z "$bl" ]; then
    bad "blv2.1 betterleaks binary not found (~/.local/share/betterleaks/2.0.3/betterleaks or PATH)"
    return "$fail"
  fi
  blv="$("$bl" version 2>/dev/null | head -1 | tr -d '[:space:]' || true)"
  case "$blv" in
    2.*) ok "blv2.1 betterleaks major version 2 ($blv at $bl)" ;;
    *)
      bad "blv2.1 betterleaks major version 2 required (found '${blv:-unknown}' at $bl)"
      return "$fail"
      ;;
  esac

  if out="$("$bl" config check .betterleaks.toml 2>&1)"; then
    ok "blv2.1 config check exits 0"
  else
    bad "blv2.1 config check failed: $out"
  fi
  case "$out" in
    *"OK: 508 rules"*) ok "blv2.1 config check reports the 508-rule custom config" ;;
    *) bad "blv2.1 unexpected config check output: $out" ;;
  esac

  # The licence-shaped decoy is assembled at runtime from two literals so the
  # 43-char canary token never appears whole in a tracked file.
  mkdir -p "$SB/canary"
  local part1='Xq7-Zm2_Kt9Rb4Nv6Ws1Yc8P'
  local part2='f3Hj5Ld0Ge-Ao_Iu2Qz'
  printf 'do_post canary %s%s\n' "$part1" "$part2" > "$SB/canary/decoy.txt"
  out="$("$bl" fs "$SB/canary" --config "$TOP/.betterleaks.toml" --redact --exit-code 1 --no-banner -o "$SB/canary.json" 2>&1)" && rc=0 || rc=$?
  if [ "$rc" -eq 1 ] && grep -Eq '"rule_id"[[:space:]]*:[[:space:]]*"nonagentic-licenses-token"' "$SB/canary.json" 2>/dev/null; then
    ok "blv2.1 canary detected under nonagentic-licenses-token"
  else
    bad "blv2.1 canary not detected under nonagentic-licenses-token (rc=$rc): $(printf '%s' "$out" | head -5 | tr '\n' ' ')"
  fi

  set +e
  git ls-files -z | xargs -0 -r "$bl" fs --config=.betterleaks.toml --ignore-file=.betterleaksignore --redact --exit-code 1 --no-banner -- > "$SB/tracked.out" 2>&1
  rc=${PIPESTATUS[1]}
  set -e
  if [ "$rc" -eq 0 ]; then
    ok "blv2.1 tracked-files scan returns 0 findings"
  else
    bad "blv2.1 tracked-files scan failed (rc=$rc): $(head -20 "$SB/tracked.out" | tr '\n' ' ')"
  fi

  [ "$fail" -eq 0 ] && ok "blv2.1"
  return "$fail"
}

run_blv22() {
  fail=0
  local wf=".github/workflows/ci-public.yml"
  local gate="scripts/ci/gate.sh"
  local remote="scripts/ci/gate-remote-full.sh"
  local f pat hits out rc

  for f in "$wf" "$gate" "$remote"; do
    hits="$(grep -nE '1\.10\.1|betterleaks[[:space:]]+dir|betterleaks[[:space:]]+detect|--gitleaks-ignore-path' "$f" || true)"
    if [ -n "$hits" ]; then
      bad "blv2.2 $f has removed 1.x references: $hits"
    else
      ok "blv2.2 $f uses no 1.10.1 pin or removed CLI"
    fi
  done

  for pat in '2.0.3' '08300905d9c526a19712779ba05084a734ed9fdcc633da72a8ec4a708a6ba2ac' 'filesystem .' '--config=.betterleaks.toml' '--ignore-file .betterleaksignore'; do
    if grep -Fq -- "$pat" "$wf"; then
      ok "blv2.2 $wf names '$pat'"
    else
      bad "blv2.2 $wf missing '$pat'"
    fi
  done
  for pat in '2.0.3' 'betterleaks fs' '--config=.betterleaks.toml' '--ignore-file=.betterleaksignore'; do
    if grep -Fq -- "$pat" "$gate"; then
      ok "blv2.2 $gate names '$pat'"
    else
      bad "blv2.2 $gate missing '$pat'"
    fi
  done
  if grep -Fq 'BETTERLEAKS_VERSION="2.0.3"' "$remote"; then
    ok "blv2.2 $remote pins BETTERLEAKS_VERSION=2.0.3"
  else
    bad "blv2.2 $remote does not pin BETTERLEAKS_VERSION=2.0.3"
  fi

  if out="$(bash scripts/ci/tests/gate_remote_full.sh 2>&1)"; then rc=0; else rc=$?; fi
  if [ "$rc" -eq 0 ]; then
    ok "blv2.2 gate_remote_full.sh exits 0"
  else
    bad "blv2.2 gate_remote_full.sh failed (rc=$rc): $(printf '%s' "$out" | grep -E '^FAIL|FAILED' | head -10 | tr '\n' ' ')"
  fi

  [ "$fail" -eq 0 ] && ok "blv2.2"
  return "$fail"
}

run_blv23() {
  fail=0
  local hits
  # Tracked files only: docs/design/data also holds the gitignored design pack when a harness has
  # materialised it, and that is a live-record snapshot, not a current doc.
  hits="$(git grep -nFI 'betterleaks 1.10.1' -- docs .claude/skills \
    | grep -v '^docs/evidence/' \
    | grep -v '^docs/claims/logs/' \
    | grep -v '^docs/design/data/issues.json' \
    | grep -v '^docs/plans/research-capability/NEXT-SESSION.md' \
    | grep -v '^docs/plans/architecture-buildout/STATE.md' || true)"
  if [ -z "$hits" ]; then
    ok "blv2.3 no current doc or skill names betterleaks 1.10.1"
  else
    bad "blv2.3 stale betterleaks 1.10.1 statements: $hits"
  fi
  if grep -Fq 'betterleaks 2.0.3' docs/plans/03-DELIVERY.md; then
    ok "blv2.3 docs/plans/03-DELIVERY.md names betterleaks 2.0.3"
  else
    bad "blv2.3 docs/plans/03-DELIVERY.md does not name betterleaks 2.0.3"
  fi

  [ "$fail" -eq 0 ] && ok "blv2.3"
  return "$fail"
}

if [ "$#" -gt 1 ]; then
  echo "usage: $0 [blv2.1|blv2.2|blv2.3|all]" >&2
  exit 2
fi
target="${1:-all}"
overall=0
case "$target" in
  blv2.1) run_blv21 || overall=1 ;;
  blv2.2) run_blv22 || overall=1 ;;
  blv2.3) run_blv23 || overall=1 ;;
  all)
    run_blv21 || overall=1
    run_blv22 || overall=1
    run_blv23 || overall=1
    ;;
  *) echo "usage: $0 [blv2.1|blv2.2|blv2.3|all]" >&2; exit 2 ;;
esac
if [ "$overall" -eq 0 ]; then
  echo "betterleaks_v2: all checks passed"
else
  echo "betterleaks_v2: FAILED"
fi
exit "$overall"
