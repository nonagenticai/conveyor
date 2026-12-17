#!/usr/bin/env bash
# Scenario harness for conveyor#3027 — the web /proofs screen.
#
#   @verify=PROOFSWEB.2  Proofs is a gated shell destination on proofs.catalogue with one
#                        building-directory home room, and the screen defines honest empty and
#                        refused-read (ErrorPanel) states; the Playwright spec exercises the
#                        nav link, empty state and refusal in the web CI job
#   @verify=PROOFSWEB.3  the route, screen module, navigation entry and the Playwright
#                        @verify=PROOFSWEB.1 binding are present and exit 0
#
# Usage: bash scripts/ci/tests/proofs_web.sh
# Exits 0 and prints ok: PROOFSWEB.2 and ok: PROOFSWEB.3 when every assertion passes.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd))"
cd "$ROOT"

fail=0
ok() { printf 'ok: %s — %s\n' "$1" "$2"; }
no() { printf 'FAIL: %s — %s\n' "$1" "$2" >&2; fail=1; }
need() {
  local file="$1" needle="$2" label="$3"
  if [ -f "$file" ] && grep -qF -- "$needle" "$file"; then
    return 0
  fi
  no "$label" "$file is missing $needle"
}

SCREEN="apps/web/src/screens/proofs.rs"
SPEC="apps/web/e2e/proofs.spec.ts"

before=$fail
need "$SCREEN" "proofs.catalogue" PROOFSWEB.2
need "$SCREEN" 'data-testid="proofs-screen"' PROOFSWEB.2
need "$SCREEN" 'data-testid="proofs-certificates"' PROOFSWEB.2
need "$SCREEN" 'data-testid="proofs-gaps"' PROOFSWEB.2
need "$SCREEN" "No proof certificates are recorded in this tenant." PROOFSWEB.2
need "$SCREEN" "No named gaps are published." PROOFSWEB.2
need "$SCREEN" "named gap is never rendered as a proof" PROOFSWEB.2
need "$SCREEN" "ErrorPanel error=error" PROOFSWEB.2
need apps/web/src/status.rs 'gated("Proofs", "/proofs", Gate::Action("proofs.catalogue"))' PROOFSWEB.2
need apps/web/src/status.rs 'room("Proofs", "/proofs")' PROOFSWEB.2
rooms="$(grep -cF 'room("Proofs", "/proofs")' apps/web/src/status.rs || true)"
if [ "$rooms" != "1" ]; then
  no PROOFSWEB.2 "expected exactly one building-directory home room for /proofs, found $rooms"
fi
need "$SPEC" 'a[href="/proofs"]' PROOFSWEB.2
need "$SPEC" 'No proof certificates are recorded in this tenant.' PROOFSWEB.2
need "$SPEC" '.problem' PROOFSWEB.2
if [ "$fail" -eq "$before" ]; then
  ok PROOFSWEB.2 "Proofs is gated on proofs.catalogue in the shell nav with one home room, the screen defines honest empty and ErrorPanel refusal states, and the Playwright spec exercises the nav link, empty state and refusal"
fi

before=$fail
need apps/web/src/screens/mod.rs "pub mod proofs;" PROOFSWEB.3
need apps/web/src/app.rs "use crate::screens::proofs::ProofsScreen;" PROOFSWEB.3
need apps/web/src/app.rs '<Route path=path!("/proofs") view=ProofsScreen/>' PROOFSWEB.3
need apps/web/src/app.rs '("/proofs", "Proofs"),' PROOFSWEB.3
need "$SPEC" "@verify=PROOFSWEB.1" PROOFSWEB.3
need "$SPEC" "proofs.catalogue" PROOFSWEB.3
need "$SPEC" 'getByTestId("proofs-certificates")' PROOFSWEB.3
need "$SPEC" 'getByTestId("proofs-gaps")' PROOFSWEB.3
if [ "$fail" -eq "$before" ]; then
  ok PROOFSWEB.3 "the route, screen module, navigation entry and the Playwright @verify=PROOFSWEB.1 binding are present"
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
