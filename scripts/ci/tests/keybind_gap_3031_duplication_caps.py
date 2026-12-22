#!/usr/bin/env python3
"""Dedicated offline check for conveyor#3031 COD-DUP4-CAPS — the duplication capability probe.

# @verify=COD-DUP4-CAPS

Closed issue #3031 required the coding capabilities probe and docs to name the coding analyze
duplication contract: `runner_capabilities.analyze_blocks`, the duplication family's block
thresholds (defaults 30 tokens / 3 lines, bounds 1..=10000 / 1..=1000) and the contract schema.
The `/4` request mirror was superseded by `/5` (#3054) and `/6` (#3072, #3061), which keep the
same request limits (legacy `/2`-`/4` artifact transport is still named in the spec).  This
dedicated test runs the pure-Python live-proof regression tests and asserts the current probe,
presence harness and §11.3 spec carry the durable capabilities the scenario names; it makes no
live coding-service call.
"""

from __future__ import annotations

import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]


def main() -> int:
    errors: list[str] = []
    proof = ROOT / "scripts/ci/tests/coding_live_proof.py"
    presence = ROOT / "scripts/ci/tests/coding_live_presence.sh"
    spec_path = ROOT / "docs/SPEC_V2.md"
    for path in (proof, presence, spec_path):
        if not path.is_file():
            print(f"FAIL: COD-DUP4-CAPS: missing {path.relative_to(ROOT)}", file=sys.stderr)
            return 1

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

    proof_text = proof.read_text(encoding="utf-8")
    for needle, label in (
        ("analyze_blocks", "the analyze_blocks runner flag check"),
        ('("block_min_tokens", 30), ("block_min_lines", 3)', "the block threshold defaults"),
        ('"coding.duplication/5"', "the legacy bounded duplication schema check"),
        ("DUPLICATION_SCHEMA", "the current duplication schema constant"),
        ("runner_capabilities", "the runner_capabilities document"),
        ("coding.duplication/6", "the current contract schema"),
    ):
        if needle not in proof_text:
            errors.append(f"coding_live_proof.py lacks {label}: {needle!r}")

    presence_text = presence.read_text(encoding="utf-8")
    for needle, label in (
        ("analyze_options", "the analyze_options marker"),
        ("analyze_blocks", "the analyze_blocks marker"),
        ("block_min_tokens", "the block_min_tokens marker"),
        ("block_min_lines", "the block_min_lines marker"),
        ("coding.duplication/6", "the current duplication contract marker"),
        ("SPEC_V2_SHA256", "the spec digest pin check"),
        ("test-pins.json", "the CODING-DRILL test-pins check"),
        ("ok: COD-DUP6-PROBE", "the successor probe verdict line"),
    ):
        if needle not in presence_text:
            errors.append(f"coding_live_presence.sh lacks {label}: {needle!r}")

    spec = spec_path.read_text(encoding="utf-8")
    start = spec.find("### 11.3 The broker")
    end = spec.find("### 11.4", start)
    if start < 0 or end <= start:
        errors.append("docs/SPEC_V2.md lacks §11.3 The broker")
        section = ""
    else:
        section = re.sub(r"\s+", " ", spec[start:end])
    for needle, label in (
        ("analyze_blocks", "the analyze_blocks runner flag"),
        ("`block_min_tokens` 1..=10000 default 30", "the block_min_tokens default and bound"),
        ("`block_min_lines` 1..=1000 default 3", "the block_min_lines default and bound"),
        ("`granularity` `symbol|block|both` default `symbol`", "the granularity enum and default"),
        ("coding.duplication/5", "the bounded duplication contract /5"),
        ("coding.duplication/6", "the exhaustive duplication contract /6"),
        ("legacy `/2`–`/4`", "the legacy /2-/4 artifact transport"),
    ):
        if needle not in section:
            errors.append(f"docs/SPEC_V2.md §11.3 lacks {label}: {needle!r}")

    if errors:
        for error in errors:
            print(f"FAIL: COD-DUP4-CAPS: {error}", file=sys.stderr)
        return 1
    print(
        "keybind_gap_3031_duplication_caps: COD-DUP4-CAPS ok — the live-proof tests pass and "
        "the probe, presence harness and spec carry analyze_blocks, the block thresholds and the "
        "duplication contract schemas"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
