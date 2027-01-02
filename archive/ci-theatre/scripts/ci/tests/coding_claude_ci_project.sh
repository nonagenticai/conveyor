#!/usr/bin/env bash
# The coding-claude-ci workflow attributes its bounded Claude Code session to the ci-gpu billing
# project via ANTHROPIC_CUSTOM_HEADERS.
#
# @verify=CICCLDGPU.1 — the run bounded Claude Code session step sends
#   X-Project-Id: a5d84e98-7a59-4914-934d-d887883721e3, names the ci-gpu billing project and
#   cost event project_id in its comment, and keeps its other env and secrets unchanged.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

python3 -I - <<'PY'
import re
import sys
from pathlib import Path

wf = Path(".github/workflows/coding-claude-ci.yml")
if not wf.is_file():
    sys.exit("FAIL: .github/workflows/coding-claude-ci.yml is missing")
lines = wf.read_text(encoding="utf-8").splitlines()

start = None
for i, line in enumerate(lines):
    if re.match(r"^\s*-\s+name:\s*run bounded Claude Code session\s*$", line):
        start = i
        break
if start is None:
    sys.exit("FAIL: step 'run bounded Claude Code session' not found")
indent = len(lines[start]) - len(lines[start].lstrip())
end = len(lines)
for j in range(start + 1, len(lines)):
    match = re.match(r"^(\s*)-\s+name:", lines[j])
    if match and len(match.group(1)) <= indent:
        end = j
        break
block = lines[start:end]

errors = []
header_line = 'ANTHROPIC_CUSTOM_HEADERS: "X-Project-Id: a5d84e98-7a59-4914-934d-d887883721e3"'
header_at = None
for i, line in enumerate(block):
    if line.strip() == header_line:
        header_at = i
        break
if header_at is None:
    errors.append("ANTHROPIC_CUSTOM_HEADERS with the ci-gpu project UUID is missing from the step env")

# The comment above the new env var names the billing project, the UUID, inference-router and
# the cost event project_id.
above = "\n".join(block[max(0, (header_at or len(block)) - 5): header_at or 0])
for needle in ("ci-gpu", "a5d84e98-7a59-4914-934d-d887883721e3", "inference-router", "project_id"):
    if needle not in above:
        errors.append(f"the comment above ANTHROPIC_CUSTOM_HEADERS does not name {needle!r}")

# Existing env and secrets stay unchanged.
expected = (
    "ANTHROPIC_BASE_URL: https://api.nonagentic.ai/inference-router",
    "ANTHROPIC_AUTH_TOKEN: ${{ secrets.INFERENCE_ROUTER_TOKEN }}",
    "ANTHROPIC_MODEL: local-llm",
    "ANTHROPIC_DEFAULT_OPUS_MODEL: local-llm",
    "ANTHROPIC_DEFAULT_SONNET_MODEL: local-llm",
    "ANTHROPIC_DEFAULT_HAIKU_MODEL: local-llm",
    "CLAUDE_CODE_SUBAGENT_MODEL: local-llm",
    'CLAUDE_CODE_DISABLE_EXPERIMENTAL_BETAS: "1"',
    "CODING_MCP_CONFIG: ${{ steps.cfg.outputs.mcp_config }}",
    "CODING_MCP_SETTINGS: ${{ steps.cfg.outputs.settings }}",
    "TASK: ${{ inputs.task }}",
)
block_text = "\n".join(line.strip() for line in block)
for entry in expected:
    if entry not in block_text:
        errors.append(f"existing step env entry changed or missing: {entry}")

# No second project header and no secret-valued custom header.
if sum(1 for line in block if line.strip().startswith("ANTHROPIC_CUSTOM_HEADERS:")) != 1:
    errors.append("expected exactly one ANTHROPIC_CUSTOM_HEADERS line in the step env")

if errors:
    for error in errors:
        print(f"FAIL: {error}", file=sys.stderr)
    sys.exit(1)

print("ok: CICCLDGPU.1 run bounded Claude Code session sends X-Project-Id for the ci-gpu billing project")
PY
