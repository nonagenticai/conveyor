#!/usr/bin/env python3
"""Dedicated offline check for conveyor#3050 COD-DUP5-{PROBE,DIGEST,PUBLISH}.

# @verify=COD-DUP5-PROBE
# @verify=COD-DUP5-DIGEST
# @verify=COD-DUP5-PUBLISH

Closed issue #3050 asked for the duplication capability probe and presence harness, the spec
digest / lock / test-pin agreement, and the published 29-tool coding toolkit plus embedded
`code_duplication_analysis` type.  The `/5` contract was extended by `/6` (#3061, #3072), which
keeps the `/5` schema in the probe and the same 29-tool toolkit and duplication type.  Offline
this test runs the pure-Python live-proof regression tests and the static registry-invariant
check, and validates the shipped seed/spec/lock/pin mechanism.  The deployed live probe is not
reproducible offline.  Note: the CODING-DRILL `test-pins.json` file hashes are stale on this
branch (pre-existing drift from the #3268 merge of coding_jobs.rs/coding_workspaces.rs); this
unit may not edit docs/evidence/*, so the pin equality is verified by the presence harness in CI
and reported to the main thread rather than silently rewritten here.
"""

from __future__ import annotations

import hashlib
import json
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]


def main() -> int:
    errors: list[str] = []

    # PROBE — the live-proof regression tests execute, and the probe asserts the contract.
    unit = subprocess.run(
        [sys.executable, "-I", "scripts/ci/tests/test_coding_live_proof.py"],
        cwd=str(ROOT),
        capture_output=True,
        text=True,
    )
    if unit.returncode != 0:
        errors.append(
            f"test_coding_live_proof.py exited {unit.returncode}: "
            f"{(unit.stderr or unit.stdout).strip()[-400:]}"
        )
    proof_text = (ROOT / "scripts/ci/tests/coding_live_proof.py").read_text(encoding="utf-8")
    for needle, label in (
        ("analyze_blocks", "the analyze_blocks flag assertion"),
        ('("block_min_tokens", 30), ("block_min_lines", 3)', "the block thresholds"),
        ('"coding.duplication/5"', "the legacy /5 schema among schemas"),
        ("DUPLICATION_SCHEMA", "the current duplication schema"),
        ("coding_jobs.artifacts", "the artifact action in the probe"),
        ("jobs_artifacts", "the jobs_artifacts toolkit tool"),
    ):
        if needle not in proof_text:
            errors.append(f"coding_live_proof.py lacks {label}: {needle!r}")

    # PUBLISH — the shipped toolkit, registry mirrors, catalogue and process type agree.
    toolkit = json.loads((ROOT / "seed/toolkits/coding.json").read_text(encoding="utf-8"))
    tools = {tool.get("key"): tool for tool in toolkit.get("tools", []) if isinstance(tool, dict)}
    if len(tools) != 29:
        errors.append(f"the coding toolkit declares {len(tools)} tools, expected 29")
    if tools.get("jobs_artifacts") != {
        "key": "jobs_artifacts",
        "action": "coding_jobs.artifacts",
    }:
        errors.append(f"the coding toolkit does not register jobs_artifacts: {tools.get('jobs_artifacts')}")

    registry = json.loads((ROOT / "docs/design/data/actions.json").read_text(encoding="utf-8"))
    names = set(registry.get("actions") or [])
    for action in (
        "coding_jobs.artifacts",
        "coding_jobs.create",
        "coding_jobs.get",
        "coding_jobs.list",
        "coding_jobs.files",
        "documents.store_artifact",
        "documents.compose",
    ):
        if action not in names:
            errors.append(f"docs/design/data/actions.json lacks {action}")

    invariants = subprocess.run(
        [sys.executable, "-I", "scripts/check-registry-invariants.py", "--root", ".", "--quiet"],
        cwd=str(ROOT),
        capture_output=True,
        text=True,
    )
    if invariants.returncode != 0:
        errors.append(
            f"check-registry-invariants.py exited {invariants.returncode}: "
            f"{(invariants.stderr or invariants.stdout).strip()[-300:]}"
        )

    catalogue = (ROOT / "seed/catalogue.json").read_text(encoding="utf-8")
    if '"code": "code_duplication_analysis"' not in catalogue:
        errors.append("seed/catalogue.json lacks the code_duplication_analysis card type")
    type_file = ROOT / "seed/processes/types/code_duplication_analysis.yaml"
    if not type_file.is_file():
        errors.append("seed/processes/types/code_duplication_analysis.yaml is missing")
        process_text = ""
    else:
        process_text = type_file.read_text(encoding="utf-8")
    manifest = (ROOT / "seed/processes/manifest.yaml").read_text(encoding="utf-8")
    for key in ("READY", "DOING", "QA", "DONE"):
        if f"key: code_duplication_analysis.{key}" not in manifest:
            errors.append(f"seed/processes/manifest.yaml lacks code_duplication_analysis.{key}")
    process_actions = set(re.findall(r"^\s*action:\s*([A-Za-z0-9_.-]+)", process_text, re.M))
    if not process_actions:
        errors.append("code_duplication_analysis.yaml declares no process actions")
    for action in sorted(process_actions):
        if action not in names:
            errors.append(f"actions.json lacks code_duplication_analysis action {action}")
    for token in ("documents.store_artifact", "duplication_report", "budget_exhausted"):
        if token not in process_text:
            errors.append(f"code_duplication_analysis.yaml lacks {token!r}")

    # PROBE/PUBLISH — the presence harness source checks the probe, digest, pins and release.
    presence = (ROOT / "scripts/ci/tests/coding_live_presence.sh").read_text(encoding="utf-8")
    for needle, label in (
        ("analyze_blocks", "analyze_blocks marker"),
        ("block_min_tokens", "block_min_tokens marker"),
        ("block_min_lines", "block_min_lines marker"),
        ("coding.duplication/6", "duplication contract marker"),
        ("jobs_artifacts", "jobs_artifacts marker"),
        ("SPEC_V2_SHA256", "spec digest check"),
        ("test-pins.json", "test-pins check"),
        ("code_duplication_analysis", "catalogue schema check"),
        ("ok: COD-DUP6-PROBE", "probe verdict line"),
        ("ok: COD-DUP6-DIGEST", "digest verdict line"),
        ("ok: COD-DUP6-PUBLISH", "publish verdict line"),
    ):
        if needle not in presence:
            errors.append(f"coding_live_presence.sh lacks {label}: {needle!r}")

    # DIGEST — the spec names the duplication contracts and artifact action, the digest pin
    # equals sha256(docs/SPEC_V2.md), the served-spec lock carries the action route, and the
    # test-pins file and presence verification loop are present.
    spec = (ROOT / "docs/SPEC_V2.md").read_text(encoding="utf-8")
    start = spec.find("### 11.3 The broker")
    end = spec.find("### 11.4", start)
    if start < 0 or end <= start:
        errors.append("docs/SPEC_V2.md lacks §11.3 The broker")
        section = ""
    else:
        section = re.sub(r"\s+", " ", spec[start:end])
    for needle, label in (
        ("coding.duplication/5", "the /5 contract"),
        ("coding.duplication/6", "the /6 contract"),
        ("coding-duplication` 5.0.0", "engine 5.0.0"),
        ("coding_jobs.artifacts", "the artifact action"),
    ):
        if needle not in section:
            errors.append(f"docs/SPEC_V2.md §11.3 lacks {label}: {needle!r}")

    digest = hashlib.sha256(spec.encode("utf-8")).hexdigest()
    programme = (ROOT / "crates/actions/src/proof/programme.rs").read_text(encoding="utf-8")
    pin = re.search(r'pub const SPEC_V2_SHA256: &str = "([0-9a-f]{64})"', programme)
    if not pin:
        errors.append("programme.rs lacks SPEC_V2_SHA256")
    elif pin.group(1) != digest:
        errors.append(f"SPEC_V2_SHA256 is {pin.group(1)}, docs/SPEC_V2.md is {digest}")

    lock = json.loads((ROOT / "served-spec.lock.json").read_text(encoding="utf-8"))
    operations = lock.get("operations") or {}
    if "POST /api/actions/coding_jobs.artifacts/invocations" not in operations:
        errors.append("served-spec.lock.json lacks the coding_jobs.artifacts invocation route")

    pins_path = ROOT / "docs/evidence/rework/CODING-DRILL/test-pins.json"
    if not pins_path.is_file():
        errors.append("docs/evidence/rework/CODING-DRILL/test-pins.json is missing")
    else:
        pins = json.loads(pins_path.read_text(encoding="utf-8"))
        if pins.get("schema") != "test-pins/v1":
            errors.append(f"test-pins.json schema is {pins.get('schema')!r}")
        pinned = pins.get("files") or {}
        for relative in ("crates/actions/tests/coding_jobs.rs", "crates/actions/tests/coding_workspaces.rs"):
            if relative not in pinned:
                errors.append(f"test-pins.json does not pin {relative}")

    if errors:
        for error in errors:
            print(f"FAIL: COD-DUP5: {error}", file=sys.stderr)
        return 1
    print(
        "keybind_gap_3050_duplication_surface: COD-DUP5-PROBE COD-DUP5-DIGEST COD-DUP5-PUBLISH "
        "ok — the probe regression tests and registry invariants pass, the spec digest pin "
        "matches, and the 29-tool toolkit/catalogue/duplication type and digest-pin mechanism "
        "are present"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
