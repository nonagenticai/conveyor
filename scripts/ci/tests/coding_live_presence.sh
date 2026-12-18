#!/usr/bin/env bash
# @verify=CONV.COD.5 — the #2785 live wiring and no-bash broker proof harness is present.
# @verify=COD-DUP6-PROBE — the coding live proof harness, presence harness and docs mirror the
# coding service's `coding.duplication/6` capability surface (analyze_options, analyze_blocks,
# analyze_exhaustive, duplication_modes, block thresholds, `coding.duplication/6`, the bounded
# summary-projection jobs_list helper and the `jobs_artifacts` toolkit tool).
# @verify=COD-DUP6-DIGEST — docs/SPEC_V2.md §11.3 names `coding.duplication/6`, engine 6.0.0,
# exhaustive modes and budget-incomplete disclosure, plus `coding_jobs.artifacts`;
# SPEC_V2_SHA256 and every CODING-DRILL test pin equal the sha256 of its file.
# @verify=COD-DUP6-PUBLISH — the coding toolkit declares 29 tools including `jobs_artifacts`,
# the registry mirrors agree, every code_duplication_analysis process action is registered, and
# the process sends mode exhaustive with discovery/budget disclosure.
#
# Bounded CI-runnable presence check (no live cluster, kubectl, SSH or coding job): proves the
# harness files exist and are executable, parse cleanly, the coding toolkit carries its 29 tools
# including `jobs_artifacts` and the round-4/6 capabilities actions are declared, the spec
# digest and test pins agree, the catalogue embeds `code_duplication_analysis`, and the live
# proof script prints the CONV.COD.5 ok line on success. Live execution against deployed
# conveyor is deferred to the #2785 acceptance gate (see issue #2826 Dependencies
# acceptance-blocked-by #2785).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

test -f scripts/ci/tests/coding_live_proof.py
test -f scripts/ci/tests/coding_live_proof.sh
test -x scripts/ci/tests/coding_live_proof.sh
test -f docs/SPEC_V2.md
test -f docs/evidence/rework/CODING-DRILL/test-pins.json

python3 -I - <<'PY'
import ast
import hashlib
import json
import pathlib
import re
import shutil
import subprocess
import sys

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
    "analyze_options",
    "analyze_blocks",
    "analyze_exhaustive",
    "duplication_modes",
    "block_min_tokens",
    "block_min_lines",
    "coding.duplication/6",
    "coding_jobs.artifacts",
    "jobs_artifacts",
    "exhaustive",
    "budget_exhausted",
    "discovery",
    "jobs_list_page_is_bounded",
    "jobs_list_request",
    "duplication_store_payload",
    "--duplication-rollout",
    "@verify=CODDUP6.LIVE",
    "@verify=CODDUP6.ROLLOUT",
):
    assert marker in source, f"coding_live_proof.py lacks the {marker} scenario"
subprocess.run(
    [sys.executable, "-I", "scripts/ci/tests/test_coding_live_proof.py"],
    check=True,
)

toolkit = json.loads((root / "seed/toolkits/coding.json").read_text(encoding="utf-8"))
tools = {tool["key"]: tool for tool in toolkit["tools"]}
assert len(tools) == 29, f"coding toolkit declares {len(tools)} tools, expected 29"
assert tools.get("jobs_artifacts") == {
    "key": "jobs_artifacts",
    "action": "coding_jobs.artifacts",
}, tools.get("jobs_artifacts")
github = tools["github_call"]
assert github.get("verify") == {"synchronous": True}, github
assert "verification" not in github, github

registry = json.loads((root / "docs/design/data/actions.json").read_text(encoding="utf-8"))
names = set(registry["actions"])
for action in (
    "coding_capabilities.get",
    "coding_jobs.artifacts",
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

# COD-DUP6-PUBLISH: every action the code_duplication_analysis process calls is registered.
process_yaml = (root / "seed/processes/types/code_duplication_analysis.yaml").read_text(
    encoding="utf-8"
)
process_actions = set(re.findall(r"^\s*action:\s*([A-Za-z0-9_.-]+)", process_yaml, re.M))
assert process_actions, "code_duplication_analysis.yaml declares no process actions"
for action in sorted(process_actions):
    assert action in names, f"actions.json lacks code_duplication_analysis action {action}"
assert re.search(r'mode:\s*"?exhaustive"?', process_yaml), (
    "code_duplication_analysis.yaml does not dispatch mode exhaustive"
)
for token in ("coding.duplication/6", "6.0.0", "budget_exhausted"):
    assert token in process_yaml, (
        f"code_duplication_analysis.yaml lacks {token!r} disclosure/profile"
    )

# COD-DUP6-DIGEST: the spec mirror, the digest pin and the CODING-DRILL test pins agree.
spec = (root / "docs/SPEC_V2.md").read_text(encoding="utf-8")
start = spec.find("### 11.3 The broker")
end = spec.find("### 11.4", start)
assert start >= 0 and end > start, "docs/SPEC_V2.md lacks §11.3"
section = spec[start:end]
for token in (
    "coding.duplication/6",
    "coding-duplication` 6.0.0",
    "exhaustive",
    "budget_exhausted",
    "coding_jobs.artifacts",
):
    assert token in section, f"docs/SPEC_V2.md §11.3 lacks {token!r}"
spec_digest = hashlib.sha256(spec.encode("utf-8")).hexdigest()
programme = (root / "crates/actions/src/proof/programme.rs").read_text(encoding="utf-8")
match = re.search(r'pub const SPEC_V2_SHA256: &str = "([0-9a-f]{64})"', programme)
assert match, "programme.rs lacks SPEC_V2_SHA256"
assert match.group(1) == spec_digest, (
    f"SPEC_V2_SHA256 is {match.group(1)}, docs/SPEC_V2.md is {spec_digest}"
)
pins = json.loads(
    (root / "docs/evidence/rework/CODING-DRILL/test-pins.json").read_text(encoding="utf-8")
)
pinned = pins.get("files") or {}
assert pinned, "test-pins.json pins no files"
for relative, expected in pinned.items():
    actual = hashlib.sha256((root / relative).read_bytes()).hexdigest()
    assert actual == expected, (
        f"{relative} sha256 is {actual}, test-pins.json pins {expected}; refresh the pin"
    )

# COD-DUP6-PUBLISH: registry mirrors agree and the catalogue embeds the duplication type.
subprocess.run(
    [sys.executable, "-I", "scripts/check-registry-invariants.py", "--root", ".", "--quiet"],
    check=True,
)
catalogue = (root / "seed/catalogue.json").read_text(encoding="utf-8")
assert '"code": "code_duplication_analysis"' in catalogue, (
    "seed/catalogue.json lacks the code_duplication_analysis card type"
)
assert (root / "seed/processes/types/code_duplication_analysis.yaml").is_file(), (
    "seed/processes/types/code_duplication_analysis.yaml is missing"
)

print("coding live proof harness present and valid (no live calls)")
PY

echo "ok: CONV.COD.5 the #2785 live wiring harness is present, parseable and backed by the 29-tool toolkit (live execution deferred to #2785)"
echo "ok: COD-DUP6-PROBE the live capabilities probe asserts runner_capabilities.analyze_exhaustive, duplication_modes, coding.duplication/6, bounded jobs_list and the jobs_artifacts toolkit tool"
echo "ok: COD-DUP6-DIGEST docs/SPEC_V2.md §11.3 mirrors coding.duplication/6, exhaustive modes and budget disclosure; SPEC_V2_SHA256 and CODING-DRILL test pins equal their file sha256 values"
echo "ok: COD-DUP6-PUBLISH the coding toolkit declares 29 tools including jobs_artifacts, the registry mirrors agree, every process action is registered and the duplication card dispatches mode exhaustive"
