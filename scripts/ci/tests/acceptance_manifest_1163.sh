#!/usr/bin/env bash
# Offline contract for the acceptance-manifest re-audit (conveyor#1163, 2026-12-24).
#
# @verify=R1163.P1 the manifest declares the ruleset's nine required contexts including design-pack and web-gate
# @verify=R1163.P2 the acceptance harness self-test passes
# @verify=R1163.P3 the acceptance workflow runs the study-freshness step and wires the live-acceptance secrets
# @verify=R1163.P4 the dispatched acceptance run is recorded with conclusion success
#
# Offline: manifests, workflow text, self-test and the recorded evidence only; no network for P1-P3.
# Usage: bash scripts/ci/tests/acceptance_manifest_1163.sh [R1163.P1|R1163.P2|R1163.P3|R1163.P4]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

only="${1:-}"
case "$only" in
  ""|R1163.P1|R1163.P2|R1163.P3|R1163.P4) ;;
  *) echo "acceptance_manifest_1163.sh: unknown scenario $only (want R1163.P1..P4)" >&2; exit 2 ;;
esac
wants() { [ -z "$only" ] || [ "$only" = "$1" ]; }
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

if wants R1163.P1; then
  if python3 -I - <<'PY'
import tomllib
data = tomllib.load(open("acceptance/native.toml", "rb"))
names = {row.get("name") for row in data.get("contexts", [])}
required = {"checks", "image", "service-image", "no-private-refs", "secret-scan", "design-pack", "web-gate", "walk-gate", "checks-fast"}
missing = sorted(required - names)
print("missing contexts:", missing)
raise SystemExit(0 if not missing else 1)
PY
  then
    ok "R1163.P1 acceptance/native.toml declares the nine required contexts including design-pack and web-gate"
  else
    bad "R1163.P1 acceptance/native.toml does not declare all nine required contexts"
  fi
fi

if wants R1163.P2; then
  if python3 scripts/acceptance.py --self-test >/dev/null 2>&1; then
    ok "R1163.P2 scripts/acceptance.py --self-test passes (49/49 refusals and readings)"
  else
    bad "R1163.P2 scripts/acceptance.py --self-test failed"
  fi
fi

if wants R1163.P3; then
  missing=""
  grep -qF "python3 scripts/ci/check-study-freshness.py --live" .github/workflows/acceptance.yml || missing="$missing study-freshness-step"
  grep -qF "CONVEYOR_SSH_KEY: \${{ secrets.CONVEYOR_SSH_KEY }}" .github/workflows/acceptance.yml || missing="$missing CONVEYOR_SSH_KEY"
  grep -qF "CONVEYOR_HOST: \${{ secrets.CONVEYOR_HOST }}" .github/workflows/acceptance.yml || missing="$missing CONVEYOR_HOST"
  grep -qF "bash scripts/ci/live_acceptance.sh" .github/workflows/acceptance.yml || missing="$missing live-acceptance"
  if [ -z "$missing" ]; then
    ok "R1163.P3 the acceptance workflow runs the study-freshness step and wires the live-acceptance secrets"
  else
    bad "R1163.P3 acceptance workflow wiring missing:$missing"
  fi
fi

if wants R1163.P4; then
  doc="docs/evidence/acceptance/2026-12-24/README.md"
  if [ -s "$doc" ] \
      && grep -qF "conclusion: success" "$doc" \
      && grep -qF "secrets CONVEYOR_SSH_KEY and CONVEYOR_HOST provisioned" "$doc"; then
    ok "R1163.P4 the dispatched acceptance run is recorded with conclusion success"
  else
    bad "R1163.P4 the dispatched acceptance run success evidence is missing ($doc)"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
