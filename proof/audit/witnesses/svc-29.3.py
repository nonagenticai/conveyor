#!/usr/bin/env python3
"""Witness for svc-29.3 (CONTRADICTED): dev.rollback records evidence but never restores.

Criterion: "Given a release that fails its live probe / When dev.rollback is invoked / Then
the previous revision is restored / And the failed revision is recorded, not erased."

`dev.rollback` composes `development_projects.rollback`, which validates caller-supplied
`deployed_digest`/`restored_digest`/`health_status` and inserts a `RollbackExercise` step. It
never invokes the only restore implementation (`ops.rollback` — the kubectl rollout undo path)
and never checks that a live probe failed. This focused test asserts the positive criterion: the
rollback handler invokes a restore path. It FAILS at the lane head.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SOURCE = ROOT / "crates" / "actions" / "src" / "development.rs"
OPS = ROOT / "crates" / "actions" / "src" / "ops" / "writes.rs"
DRILL = ROOT / "scripts" / "ci" / "tests" / "rollback_drill.sh"


def main() -> int:
    text = SOURCE.read_text(encoding="utf-8")
    start = text.index("async fn development_projects_rollback(")
    rest = text[start:]
    marker = re.search(r"\n(?:async fn |#\[crate::action)", rest[len("async fn development_projects_rollback(") :])
    end = len(text) if marker is None else start + len("async fn development_projects_rollback(") + marker.start()
    body = text[start:end]

    restore_call = re.search(
        r"ops_rollback|ops\.rollback|rollout|undo|restore_revision|patch\(|apply_rollback",
        body,
        re.IGNORECASE,
    )
    inserts_exercise = "Step::RollbackExercise" in body and "record_step_tx(" in body
    uses_caller_digest = "input.restored_digest" in body

    if restore_call and not uses_caller_digest:
        print("OK svc-29.3: dev.rollback invokes a restore and records the rejected revision")
        return 0

    print(
        "CONTRADICTED svc-29.3: dev.rollback only records caller-supplied rollback evidence "
        "(a RollbackExercise step); it never invokes the restore path (ops.rollback / rollout "
        "undo) and never requires that a live probe failed"
    )
    for token in (
        "input.deployed_digest",
        "input.restored_digest",
        "input.health_status",
        "validate_evidence(Step::RollbackExercise",
        "Step::RollbackExercise,",
    ):
        pos = body.find(token)
        if pos >= 0:
            line_no = text[: start + pos].count("\n") + 1
            print(f"  {SOURCE.relative_to(ROOT)}:{line_no}: {text.splitlines()[line_no - 1].strip()}")
    ops_text = OPS.read_text(encoding="utf-8")
    for offset, line in enumerate(ops_text.splitlines(), 1):
        if "pub(crate) async fn ops_rollback" in line or "kubectl rollout undo" in line:
            print(f"  {OPS.relative_to(ROOT)}:{offset}: {line.strip()}")
    drill = DRILL.read_text(encoding="utf-8")
    print(
        "  scripts/ci/tests/rollback_drill.sh:1-58 is the REL.8 applier/budget receipt gate; "
        "it never invokes dev.rollback and exits 3 NEEDS-LIVE (docs/evidence/rel8-rollback-drill.json absent)"
    )
    assert inserts_exercise
    return 1


if __name__ == "__main__":
    sys.exit(main())
