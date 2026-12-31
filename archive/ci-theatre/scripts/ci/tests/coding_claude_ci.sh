#!/usr/bin/env bash
# Static contract fixture for the bounded Claude Code CI workflow (conveyor#2953).
#
# The live half of P2 is the dispatched workflow_dispatch run recorded in the issue and PR
# Definition of done (run 49975299195 was the pre-fix startup_failure with zero jobs). This
# harness is the offline gate that pins the workflow shape so the two ci-workflows references
# cannot diverge again and the session job keeps every proof step.
#
# @verify=claude-ci-pin.1 both refs pin merged ci-workflows main 8d68e24 and the old SHA is gone
# @verify=claude-ci-pin.2 workflow_dispatch and the coding-mcp -> session job contract stay intact
# @verify=claude-ci-pin.3 the session job keeps every proof step and the bounded Claude invocation
# @verify=claude-ci-pin.4 the pinned ref is a full 40-hex commit shared by uses and checkout
# @verify=claude-ci-pin.5 the Claude step runs against the inference-router with local-llm
#
# No network, no compile, no GitHub context. An optional argument selects one scenario id.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

WF=.github/workflows/coding-claude-ci.yml
NEW=8d68e24a405d5f4f2b62ca7a44c9d4d7dc83266f
OLD=b51e37281e3acace839d31563691dfd3f48a6e3a
only="${1:-}"
fail=0
sfail=0

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; sfail=1; }

runs() {
  [ -z "$only" ] && return 0
  [ "$1" = "$only" ] && return 0
  case "$1" in
    "$only"[a-z]) return 0 ;;
  esac
  return 1
}

need() { # pattern message
  if grep -qF -- "$1" "$WF"; then :; else bad "$2: missing \`$1\`"; fi
}

need_re() { # pattern message
  if grep -Eq -- "$1" "$WF"; then :; else bad "$2: missing /$1/"; fi
}

forbid() { # pattern message
  if grep -qF -- "$1" "$WF"; then bad "$2: found forbidden \`$1\`"; else :; fi
}

if [ ! -f "$WF" ]; then
  bad "claude-ci-pin: workflow $WF is missing"
  exit 1
fi

# ── claude-ci-pin.1 — both refs pin the merged ci-workflows commit ──────────────────────────
if runs claude-ci-pin.1; then
  sfail=0
  count=$(grep -cF -- "$NEW" "$WF" || true)
  [ "$count" = "2" ] || bad "claude-ci-pin.1: expected exactly 2 occurrences of $NEW, got $count"
  forbid "$OLD" "claude-ci-pin.1"
  need_re "^[[:space:]]*uses: nonagenticai/ci-workflows/\\.github/workflows/coding-mcp\\.yml@${NEW}$" "claude-ci-pin.1"
  need_re "^[[:space:]]*ref: ${NEW}$" "claude-ci-pin.1"
  need_re "^#.*merged ci-workflows" "claude-ci-pin.1"
  need_re "^#.*8d68e24" "claude-ci-pin.1"
  [ "$sfail" = 0 ] && ok "claude-ci-pin.1"
fi

# ── claude-ci-pin.2 — dispatch trigger and coding-mcp -> session contract ───────────────────
if runs claude-ci-pin.2; then
  sfail=0
  need_re "^on:$" "claude-ci-pin.2"
  need_re "^  workflow_dispatch:$" "claude-ci-pin.2"
  need_re "^  coding-mcp:$" "claude-ci-pin.2"
  need "client_ref: 45db1807a53ed0d2c7ba3f38c232b51566e23e17" "claude-ci-pin.2"
  need "coding_url: https://api.nonagentic.ai/coding" "claude-ci-pin.2"
  need "tenant: nonagentic" "claude-ci-pin.2"
  need "CODING_TOKEN: \${{ secrets.CODING_GATE_TOKEN }}" "claude-ci-pin.2"
  need_re "^  session:$" "claude-ci-pin.2"
  need_re "^    needs: coding-mcp$" "claude-ci-pin.2"
  need_re "^    timeout-minutes: 25$" "claude-ci-pin.2"
  need 'name: ${{ needs.coding-mcp.outputs.artifact_name }}' "claude-ci-pin.2"
  need 'CONFIGURE_SCRIPT: ${{ needs.coding-mcp.outputs.configure_script }}' "claude-ci-pin.2"
  need_re "^[[:space:]]*repository: nonagenticai/ci-workflows$" "claude-ci-pin.2"
  need_re "^[[:space:]]*path: \\.ci-workflows$" "claude-ci-pin.2"
  [ "$sfail" = 0 ] && ok "claude-ci-pin.2"
fi

# ── claude-ci-pin.3 — session job proof steps and bounded Claude run ────────────────────────
if runs claude-ci-pin.3; then
  sfail=0
  need "name: check required secrets" "claude-ci-pin.3"
  need "CODING_GATE_TOKEN: \${{ secrets.CODING_GATE_TOKEN }}" "claude-ci-pin.3"
  need "INFERENCE_ROUTER_TOKEN: \${{ secrets.INFERENCE_ROUTER_TOKEN }}" "claude-ci-pin.3"
  need "name: generate coding MCP config and fail-closed settings" "claude-ci-pin.3"
  need 'bash ".ci-workflows/${CONFIGURE_SCRIPT}"' "claude-ci-pin.3"
  need "for key in mcp_config settings bin_dir; do" "claude-ci-pin.3"
  need "name: smoke coding tools and fail-closed hook" "claude-ci-pin.3"
  need "for tool in workspace_open list_files read_file workspace_graph workspace_diagrams; do" "claude-ci-pin.3"
  need 'grep -q "\"$tool\""' "claude-ci-pin.3"
  need '"$BIN_DIR/coding" mcp-hook' "claude-ci-pin.3"
  need '"permissionDecision"] == "deny"' "claude-ci-pin.3"
  need '"Bash" in out["permissionDecisionReason"]' "claude-ci-pin.3"
  need '"permissionDecision"] == "allow"' "claude-ci-pin.3"
  need "curl -fsSL https://claude.ai/install.sh | bash" "claude-ci-pin.3"
  need "name: run bounded Claude Code session" "claude-ci-pin.3"
  need_re "^[[:space:]]*timeout-minutes: 20$" "claude-ci-pin.3"
  need 'claude -p "$TASK"' "claude-ci-pin.3"
  need '--mcp-config "$CODING_MCP_CONFIG"' "claude-ci-pin.3"
  need '--settings "$CODING_MCP_SETTINGS"' "claude-ci-pin.3"
  need "--max-turns 12" "claude-ci-pin.3"
  [ "$sfail" = 0 ] && ok "claude-ci-pin.3"
fi

# ── claude-ci-pin.4 — both refs name the same full commit so dispatch cannot startup-fail ───
if runs claude-ci-pin.4; then
  sfail=0
  [[ "$NEW" =~ ^[0-9a-f]{40}$ ]] || bad "claude-ci-pin.4: pinned ref is not a full 40-hex commit"
  uses=$(sed -nE 's|^[[:space:]]*uses: nonagenticai/ci-workflows/\.github/workflows/coding-mcp\.yml@([0-9a-f]+)$|\1|p' "$WF")
  ref=$(sed -nE 's|^[[:space:]]*ref: ([0-9a-f]+)$|\1|p' "$WF")
  [ "$uses" = "$NEW" ] || bad "claude-ci-pin.4: reusable workflow uses ref is '${uses:-missing}', expected $NEW"
  [ "$ref" = "$NEW" ] || bad "claude-ci-pin.4: ci-workflows checkout ref is '${ref:-missing}', expected $NEW"
  [ "$uses" = "$ref" ] || bad "claude-ci-pin.4: uses ref and checkout ref differ"
  [ "$sfail" = 0 ] && ok "claude-ci-pin.4"
fi

# ── claude-ci-pin.5 — Claude Code invocation targets the estate inference-router ────────────
if runs claude-ci-pin.5; then
  sfail=0
  need "ANTHROPIC_BASE_URL: https://api.nonagentic.ai/inference-router" "claude-ci-pin.5"
  need 'ANTHROPIC_AUTH_TOKEN: ${{ secrets.INFERENCE_ROUTER_TOKEN }}' "claude-ci-pin.5"
  need "ANTHROPIC_MODEL: local-llm" "claude-ci-pin.5"
  need "ANTHROPIC_DEFAULT_OPUS_MODEL: local-llm" "claude-ci-pin.5"
  need "ANTHROPIC_DEFAULT_SONNET_MODEL: local-llm" "claude-ci-pin.5"
  need "ANTHROPIC_DEFAULT_HAIKU_MODEL: local-llm" "claude-ci-pin.5"
  need "CLAUDE_CODE_SUBAGENT_MODEL: local-llm" "claude-ci-pin.5"
  need 'CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS: "1"' "claude-ci-pin.5"
  need "unset ANTHROPIC_API_KEY || true" "claude-ci-pin.5"
  need 'TASK: ${{ inputs.task }}' "claude-ci-pin.5"
  need 'workspace_open with {"from":{"kind":"git","repo":"nonagenticai/ci-workflows","ref":"main"}}' "claude-ci-pin.5"
  forbid '"kind":"local"' "claude-ci-pin.5"
  forbid '"repo":"nonagenticai/conveyor"' "claude-ci-pin.5"
  [ "$sfail" = 0 ] && ok "claude-ci-pin.5"
fi

exit "$fail"
