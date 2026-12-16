#!/usr/bin/env python3
"""The BLOG-PROGRAMME gate as an executable instrument.

`acceptance/programme/BLOG-PROGRAMME.toml` declares the gate:

    Each article runs as a governed conveyor project: researched, authored, reviewed,
    published as one PR and verified on the merge SHA; the ten area plans and the
    architecture register exist and pass their offline checks

This script binds every clause of that gate to the named existing tests, plan files and
register artefacts in the repository that prove it, and runs the offline plan-contract
checker.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests and records,
               the plan-contract checker exits 0, and the manifest binds this check (no
               cargo, no network, no database).

Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "acceptance" / "programme" / "BLOG-PROGRAMME.toml"
CHECK_ID = "BLOG-PROGRAMME-capability-gate"
PLAN_CHECKER = "scripts/ci/check-blog-plans.py"
REGISTER_TEST = "scripts/ci/tests/blog_programme_register.sh"

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "Each article runs as a governed conveyor project: researched, authored, reviewed, "
    "published as one PR and verified on the merge SHA": (
        ("crates/actions/tests/blog_ingestion.rs", "complete_reference_accepted"),
        ("crates/actions/tests/blog_evidence.rs", "collected_evidence_merges_once"),
        ("crates/actions/tests/blog_pipeline.rs", "beat_slices_partition_one_slice_per_beat"),
        ("crates/actions/tests/blog_render.rs", "seven_beats_render_into_the_article_shape"),
        ("crates/actions/tests/blog_review.rs", "b06_3_failed_review_is_counted_as_rework"),
        ("crates/actions/tests/blog_review_converge.rs", "converge_fails_on_one_failed"),
        ("crates/actions/tests/blog_publish.rs", "one_pr_no_merge"),
        ("crates/actions/tests/blog_publish.rs", "compliant_plan_accepted"),
        ("crates/actions/tests/blog_verify_retrieval.rs", "reads_merge_sha"),
        ("crates/actions/tests/blog_verify_retrieval.rs", "retrieval_confirmed_after_merge"),
        ("crates/actions/tests/blog_verify_retrieval.rs", "pinned_merge_sha_moved_is_refused"),
        ("crates/actions/tests/blog_pr_status.rs", "pending_check_not_success"),
    ),
    "the ten area plans and the architecture register exist and pass their offline checks": (
        ("crates/actions/tests/blog_register.rs", "register_and_plans_pass_their_offline_checks"),
        ("crates/actions/tests/blog_register.rs", "model_carries_the_render_and_dist_steps"),
    ),
}

#: the records the second clause names: the ten area plans, the index, the register and the
#: offline register test script.
PLANS = (
    "docs/plans/blog/B01-programme-and-delivery-model.md",
    "docs/plans/blog/B02-commissioning-and-claim.md",
    "docs/plans/blog/B03-research-and-evidence.md",
    "docs/plans/blog/B04-dossier-data-model.md",
    "docs/plans/blog/B05-divergent-authoring.md",
    "docs/plans/blog/B06-review-and-validation.md",
    "docs/plans/blog/B07-publish-and-retrieval.md",
    "docs/plans/blog/B08-engine-enablers.md",
    "docs/plans/blog/B09-content-contract.md",
    "docs/plans/blog/B10-programme-governance.md",
)
REGISTER_RECORDS = (
    "docs/plans/blog/00-INDEX.md",
    "docs/architecture/blog-programme/manifest.json",
    "docs/architecture/blog-programme/models",
    "docs/architecture/blog-programme/processes",
    "docs/architecture/blog-programme/artefacts",
    PLAN_CHECKER,
    REGISTER_TEST,
)
#: the register test's scenario ids (its own @verify tags, prefixed BLOG-).
REGISTER_SCENARIOS = (
    "@verify=BLOG-P1.1",
    "@verify=BLOG-P1.2",
    "@verify=BLOG-P2.1",
    "@verify=BLOG-P2.2",
    "@verify=BLOG-P3.1",
    "@verify=BLOG-P3.2",
    "@verify=BLOG-P4.1",
    "@verify=BLOG-P4.2",
    "@verify=BLOG-P5.1",
    "@verify=BLOG-P5.2",
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"blog-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"blog-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [part.strip() for part in gate.split(";") if part.strip()]


def defined_tests(source: str) -> set[str]:
    """Every top-level `fn` / `async fn` name in a Rust test file."""
    return set(re.findall(r"(?m)^(?:async\s+)?fn\s+(\w+)\s*\(", source))


def require(condition: bool, message: str) -> None:
    if not condition:
        raise SystemExit(f"blog-gate: {message}")


def self_test() -> None:
    declared = manifest()
    project = declared.get("project", {})
    require(project.get("key") == "BLOG-PROGRAMME", "the manifest does not declare key BLOG-PROGRAMME")
    clauses = manifest_clauses()
    require(
        clauses == list(CLAUSES),
        f"the manifest gate clauses do not match this check's map: {clauses!r}",
    )
    check_ids = {str(row.get("id")) for row in declared.get("check", [])}
    require(CHECK_ID in check_ids, f"the manifest has no check row {CHECK_ID!r}")
    require(
        CHECK_ID in (project.get("gate_checks") or []),
        f"gate_checks does not name {CHECK_ID!r}",
    )
    for clause, tests in CLAUSES.items():
        for relative, name in tests:
            path = ROOT / relative
            require(path.is_file(), f"clause {clause!r}: test file {relative} is missing")
            require(
                name in defined_tests(read_text(path)),
                f"{relative} defines no test {name!r}",
            )
    for relative in PLANS + REGISTER_RECORDS:
        path = ROOT / relative
        if relative.endswith((".json", ".py", ".sh", ".md")):
            require(path.is_file(), f"record {relative} is missing")
        else:
            require(path.is_dir(), f"register directory {relative} is missing")
            require(any(path.iterdir()), f"register directory {relative} is empty")
    register_text = read_text(ROOT / REGISTER_TEST)
    for tag in REGISTER_SCENARIOS:
        require(tag in register_text, f"{REGISTER_TEST} lacks scenario tag {tag!r}")
    completed = subprocess.run(
        [sys.executable, "-I", str(ROOT / PLAN_CHECKER)],
        cwd=str(ROOT),
        capture_output=True,
        text=True,
    )
    require(
        completed.returncode == 0,
        f"{PLAN_CHECKER} exited {completed.returncode}: {completed.stderr.strip()[:200]}",
    )
    print(
        f"ok: BLOG-PROGRAMME gate — {len(clauses)} clauses, "
        f"{sum(len(v) for v in CLAUSES.values())} named tests, "
        f"{len(PLANS)} area plans, plan checker exit 0"
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if not args.self_test:
        parser.error("choose --self-test")
    self_test()
    return 0


if __name__ == "__main__":
    sys.exit(main())
