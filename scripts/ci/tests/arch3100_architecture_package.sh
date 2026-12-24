#!/usr/bin/env bash
# Acceptance harness for the #3100 conveyor strategy/architecture decision package.
#
# @verify=ARCH3100.1 the package checks pass and the owner decisions are recorded
# @verify=ARCH3100.2 the offline ArchiMate models validate for both projects
#
# Usage: bash scripts/ci/tests/arch3100_architecture_package.sh [ARCH3100.1|ARCH3100.2]
# Exit 0 = every requested scenario passed (prints `ok: <id>` per scenario).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

ROOT="docs/conveyor-strategy-architecture-2026-12-19"
only="${1:-}"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
runs() { [ -z "$only" ] || [ "$1" = "$only" ]; }

# ---------------------------------------------------------------- ARCH3100.1
if runs ARCH3100.1; then
  if python3 "$ROOT/check_package.py" >/dev/null; then
    if grep -q "ALL 17 DECISIONS SIGNED BY THE OWNER" "$ROOT/DECISION-REGISTER.md" \
      && [ "$(grep -c '| Owner | 2026-12-19 | 2026-12-19 |' "$ROOT/DECISION-REGISTER.md")" -eq 17 ] \
      && grep -q "DECIDED — owner, 2026-12-19" "$ROOT/BUSINESS-ARCHITECTURE.md" \
      && grep -q "Table C" "$ROOT/03-sources/06-framework-application.md"; then
      ok ARCH3100.1
    else
      bad ARCH3100.1
    fi
  else
    bad ARCH3100.1
  fi
fi

# ---------------------------------------------------------------- ARCH3100.2
if runs ARCH3100.2; then
  if python3 "$ROOT/05-model/check_model.py" >/dev/null \
    && python3 "$ROOT/05-model/check_business_model.py" >/dev/null \
    && python3 scripts/model-artefacts.py --check --project CONVEYOR-STRATEGY >/dev/null \
    && bash scripts/ci/tests/architecture_sources.sh >/dev/null; then
    ok ARCH3100.2
  else
    bad ARCH3100.2
  fi
fi

exit "$fail"
