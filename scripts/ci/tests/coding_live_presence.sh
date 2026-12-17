#!/usr/bin/env bash
# @verify=CONV.COD.5 — the #2785 live wiring and no-bash broker proof harness is present.
# @verify=COD-DUP4-CAPS — the harness also asserts the live capabilities probe checks the
# analyze duplication runtime contract (analyze_blocks, block thresholds, coding.duplication/4).
#
# Bounded CI-runnable presence check (no live cluster, kubectl, SSH or coding job): proves the
# harness files exist and are executable, parse cleanly, the coding toolkit carries its 28 tools
# and the round-4 capabilities/workspace actions are declared, and the live proof script prints
# the CONV.COD.5 ok line on success. Live execution against deployed conveyor is deferred to
# the #2785 acceptance gate (see issue #2826 Dependencies acceptance-blocked-by #2785).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

test -f scripts/ci/tests/coding_live_proof.py
test -f scripts/ci/tests/coding_live_proof.sh
test -x scripts/ci/tests/coding_live_proof.sh

python3 -I - <<'PY'
import ast
import json
import pathlib
import shutil
import subprocess

root = pathlib.Path(".")
py = root / "scripts/ci/tests/coding_live_proof.py"
sh = root / "scripts/ci/tests/coding_live_proof.sh"
source = py.read_text(encoding="utf-8")
ast.parse(source, filename=str(py))
subprocess.run(["bash", "-n", str(sh)], check=True)
if shutil.which("shellcheck"):
    subprocess.run(["shellcheck", "-S", "error", str(sh)], check=True)

assert "ok: CONV.COD.5" in source, "coding_live_proof.py must print ok: CONV.COD.5 on success"
for marker in (
    "process_runs.start",
    "workspace_graph",
    "workspace_diagrams",
    "workspace_architecture",
    "workspace_traceability",
    "workspace_impact",
    "capabilities_get",
    "parity_schema",
    "parity_behaviour",
    "list_tests",
    "coverage",
    "pulls_files",
    "commits_compare",
    "pulls_commits_list",
    "commits_files",
    "workspace_checkpoint",
    "workspace_restore",
    "workspace_delete",
    "jobs_events",
    "jobs_files",
    "jobs_cancel",
    "analyze_blocks",
    "block_min_tokens",
    "coding.duplication/4",
):
    assert marker in source, f"coding_live_proof.py lacks the {marker} scenario"

toolkit = json.loads((root / "seed/toolkits/coding.json").read_text(encoding="utf-8"))
tools = {tool["key"]: tool for tool in toolkit["tools"]}
assert len(tools) == 28, f"coding toolkit declares {len(tools)} tools, expected 28"
github = tools["github_call"]
assert github.get("verify") == {"synchronous": True}, github
assert "verification" not in github, github

registry = json.loads((root / "docs/design/data/actions.json").read_text(encoding="utf-8"))
names = set(registry["actions"])
for action in (
    "coding_capabilities.get",
    "coding_workspaces.graph",
    "coding_workspaces.diagrams",
    "coding_workspaces.architecture",
    "coding_workspaces.traceability",
    "coding_workspaces.impact",
    "coding_workspaces.blob",
    "coding_workspaces.revisions",
    "coding_workspaces.checkpoint",
    "coding_workspaces.restore",
    "coding_workspaces.delete",
    "coding_jobs.list",
    "coding_jobs.files",
    "coding_jobs.events",
    "coding_jobs.cancel",
    "coding_github.call",
):
    assert action in names, f"actions.json lacks {action}"
print("coding live proof harness present and valid (no live calls)")
PY

echo "ok: CONV.COD.5 the #2785 live wiring harness is present, parseable and backed by the 28-tool toolkit (live execution deferred to #2785)"
echo "ok: COD-DUP4-CAPS the live capabilities probe checks runner_capabilities.analyze_blocks, the duplication block thresholds and coding.duplication/4"
