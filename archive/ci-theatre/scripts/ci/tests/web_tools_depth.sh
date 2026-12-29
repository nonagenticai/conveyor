#!/usr/bin/env bash
# web_tools_depth.sh — the tools page carries the studio's eight tabs and its depth. TOOLS1.1.
#
# TOOLS1.1 — /tools reaches the studio's eight tabs: Toolkits (catalogue, toolkits and the
#   retirement control), Bindings & grants, Calls ledger, Probes, BYO import, Tool authoring,
#   Storage and Credential profiles, with `tab=` as the URL facet. The BYO import, Storage and
#   Credential profiles views render; tools.retire and tool_authoring.draft are offered only
#   when the manifest grants them; credential profiles read secrets.list metadata only.
# (The scenario tag lives on apps/web/e2e/tools.spec.ts; this inventory harness avoids repeating
# the literal tag so the id stays bound to one changed test file.)
#
# Inventory mode (default) proves the implementation carries the eight URL tabs, the BYO,
# storage and credential views, the granted-only retire and draft controls, and that the
# scenario is bound to its exercising Playwright spec (apps/web/e2e/tools.spec.ts). The live
# execution of that spec is the required `web-gate` run of the full Playwright suite at the PR
# head; no Rust compile or browser starts here.
#
# Run: bash scripts/ci/tests/web_tools_depth.sh TOOLS1.1
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT"

WANT="${1:-}"
case "$WANT" in
  ""|TOOLS1.1) ;;
  *)
    echo "usage: web_tools_depth.sh [TOOLS1.1]" >&2
    exit 2
    ;;
esac

SCREEN=apps/web/src/screens/tools.rs
SPEC=apps/web/e2e/tools.spec.ts
fail=0

bad() {
  echo "FAIL: TOOLS1.1 $1"
  fail=1
}

need() {
  local file="$1" needle="$2" what="$3"
  if [ ! -f "$file" ]; then
    bad "$file is missing ($what)"
    return
  fi
  if ! grep -Fq -- "$needle" "$file"; then
    bad "$file lacks '$needle' ($what)"
  fi
}

# ── the eight studio tabs and the URL facet ──────────────────────────────────────────────────
need "$SCREEN" 'use_query_map' 'the screen reads tab= from the URL'
need "$SCREEN" 'use_navigate' 'a tab click is mirrored into the URL'
need "$SCREEN" 'fn tools_tab(' 'the tab facet is normalised'
need "$SCREEN" '("toolkits", "Toolkits")' 'the Toolkits tab'
need "$SCREEN" '("bindings", "Bindings & grants")' 'the Bindings & grants tab'
need "$SCREEN" '("ledger", "Calls ledger")' 'the Calls ledger tab'
need "$SCREEN" '("probes", "Probes")' 'the Probes tab'
need "$SCREEN" '("byo", "BYO import")' 'the BYO import tab'
need "$SCREEN" '("authoring", "Tool authoring")' 'the Tool authoring tab'
need "$SCREEN" '("storage", "Storage")' 'the Storage tab'
need "$SCREEN" '("credentials", "Credential profiles")' 'the Credential profiles tab'
need "$SCREEN" 'role="tablist"' 'the page tabs are an accessible tablist'
need "$SCREEN" 'data-testid="tools-tabs"' 'the tablist carries its test id'

# ── the BYO import view ──────────────────────────────────────────────────────────────────────
need "$SCREEN" 'data-testid="tools-byo-import"' 'the standalone BYO import view'
need "$SCREEN" '"OpenAPI toolkit"' 'the OpenAPI toolkit panel'
need "$SCREEN" '"Remote MCP server"' 'the remote MCP server panel'
need "$SCREEN" 'Import the OpenAPI source' 'the OpenAPI import control'
need "$SCREEN" 'Register the MCP source' 'the MCP registration control'

# ── tools.retire and tool_authoring.draft, offered only when granted ────────────────────────
need "$SCREEN" '"tools.retire"' 'the retirement invokes tools.retire'
need "$SCREEN" 'ctx.has_action("tools.retire")' 'the retirement control is granted-gated'
need "$SCREEN" 'data-testid="tools-retire"' 'the retirement panel'
need "$SCREEN" 'data-testid="tools-retire-gate"' 'the retirement manifest gate'
need "$SCREEN" 'Retire the toolkit' 'the retirement control'
need "$SCREEN" '"tool_authoring.draft"' 'the draft invokes tool_authoring.draft'
need "$SCREEN" 'ctx.has_action("tool_authoring.draft")' 'the draft control is granted-gated'
need "$SCREEN" 'data-testid="tools-draft"' 'the draft panel'
need "$SCREEN" 'data-testid="tools-draft-gate"' 'the draft manifest gate'
need "$SCREEN" 'Import as a draft toolkit' 'the draft control'
need "$SCREEN" "is not in this role's manifest" 'an absent action names its manifest gate'

# ── the storage and credential-profile views ────────────────────────────────────────────────
need "$SCREEN" 'data-testid="tools-storage"' 'the storage view'
need "$SCREEN" 'MinIO storage adapter' 'the MinIO adapter panel'
need "$SCREEN" 'D57' 'the storage decision note'
need "$SCREEN" 'tenant/<tenant_id>/project/run' 'the tenant-separated prefix'
need "$SCREEN" 'data-testid="tools-credentials"' 'the credential-profile view'
need "$SCREEN" '"secrets.list"' 'the credential view reads secrets.list'
need "$SCREEN" 'data-testid="tools-credentials-table"' 'the credential-profile table'
need "$SCREEN" 'data-testid="tools-credentials-gate"' 'the credential manifest gate'
need "$SCREEN" 'metadata only' 'the credential view states metadata only'
need "$SCREEN" 'no action reveals a value' 'the credential view states no value is revealed'

# ── the exercising browser scenario is present ──────────────────────────────────────────────
if [ ! -f "$SPEC" ]; then
  bad "$SPEC is missing (the exercising Playwright spec)"
else
  need "$SPEC" 'verify=TOOLS1.1' 'the scenario tag binding TOOLS1.1'
  need "$SPEC" '/tools?tab=byo' 'the scenario opens the BYO deep link'
  need "$SPEC" 'tools-byo-import' 'the scenario asserts the BYO import view renders'
  need "$SPEC" 'tools-storage' 'the scenario asserts the storage view renders'
  need "$SPEC" 'tools-credentials' 'the scenario asserts the credential view renders'
  need "$SPEC" 'Retire the toolkit' 'the scenario asserts the granted retirement control'
  need "$SPEC" 'Import as a draft toolkit' 'the scenario asserts the granted draft control'
  need "$SPEC" 'tools-retire-gate' 'the scenario asserts the absent-action retirement gate'
  need "$SPEC" 'tools-draft-gate' 'the scenario asserts the absent-action draft gate'
fi

# ── the screen renders no static fixture ────────────────────────────────────────────────────
if ! bash scripts/ci/tests/web_no_fixture.sh "$SCREEN" >/dev/null 2>&1; then
  bad "web_no_fixture.sh refused $SCREEN"
fi

if [ "$fail" -ne 0 ]; then
  echo "web_tools_depth: FAILED" >&2
  exit 1
fi

echo "ok: TOOLS1.1 the tools tabs render BYO import, storage and credential views with granted-only retire and draft controls"
echo "web_tools_depth: passed"
