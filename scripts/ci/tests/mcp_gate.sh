#!/usr/bin/env bash
# The MCP route through the delivery gate (#4588): the PR rules read on the server, the contract
# tools fed by one JSON bundle, and the skills that name the MCP tools. Offline: a `gh` stub that
# fails if it is called and fact files. No network, no compile, no container.
#
#   bash scripts/ci/tests/mcp_gate.sh [MCPGATE.N | all]
#
# @verify=MCPGATE.1 the server refuses a draft and a PR that names no unit issue
# @verify=MCPGATE.2 pr_contract.py --bundle: no `gh`, same verdict, absent facts refused by name
# @verify=MCPGATE.3 board.py --dor --bundle: no `gh`, same gate, absent facts refused by name
# @verify=MCPGATE.4 the skills name live MCP tools first and keep the existing route
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
unset GITHUB_EVENT_PATH
case "${1:-all}" in
  all|MCPGATE.[1-4]) ;;
  *) echo "mcp_gate: unknown scenario: $1" >&2; exit 2 ;;
esac
SB="$(mktemp -d "${TMPDIR:-/tmp}/mcp-gate.XXXXXX")"
trap 'rm -rf "$SB"' EXIT
SB="$SB" PYTHONDONTWRITEBYTECODE=1 python3 scripts/ci/tests/mcp_gate.py "${1:-all}"
