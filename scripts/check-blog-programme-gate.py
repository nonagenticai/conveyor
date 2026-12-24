#!/usr/bin/env python3
"""The BLOG-PROGRAMME gate as an executable instrument.

`acceptance/programme/BLOG-PROGRAMME.toml` declares the project's gate from
`seed/programme.json` meta.gate:

    the blog production seam publishes a commissioned article end to end

This script discharges that gate with executable evidence:

  * it EXECUTES the two offline checks that exist for the blog programme —
    `scripts/ci/check-blog-plans.py` (the ten area plans and the R-plans against the plan
    contract) and `scripts/model-artefacts.py --check --project BLOG-PROGRAMME` (the
    published architecture register) — and both must exit 0;
  * it binds the named Rust tests of the production seam (commission -> research -> authoring
    -> review -> publish -> verify on the merge SHA) in the files pinned by
    `docs/evidence/rework/BLOG-PROGRAMME/test-pins.json`: every named test must be defined,
    must not carry `#[ignore]`, and its file's sha256 must equal the pin, so a gutted,
    ignored or renamed test fails the check until the pin is deliberately updated;
  * it binds the plan set, the register artefacts and the register acceptance script.

Local Rust compilation is withheld (owner direction 2026-11-20): the pinned tests' execution
route is CI's `checks-shard`, not this script; this script executes what can run offline and
pins the rest so it cannot silently change. `--check` mode adds a recorded CI run pin read
from `docs/evidence/rework/BLOG-PROGRAMME/ci-run.json` (documentary; not network-bound).
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path
import importlib.util


def _load_gate_evidence():
    spec = importlib.util.spec_from_file_location(
        "gate_evidence", Path(__file__).resolve().parent / "ci" / "gate_evidence.py"
    )
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


gate_evidence = _load_gate_evidence()


def _gate_prefix() -> str:
    return str(globals().get("CHECK_ID") or Path(__file__).name)


def _gate_binding_payload() -> dict:
    return gate_evidence.binding_payload(
        globals().get("ROOT", Path(__file__).resolve().parent.parent), globals()
    )


def _emit_gate_binding() -> int:
    try:
        payload = _gate_binding_payload()
    except Exception as error:
        print(f"{_gate_prefix()}: cannot compute binding: {error}", file=sys.stderr)
        return 1
    print(json.dumps(payload, indent=2, sort_keys=True))
    return 0

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "acceptance" / "programme" / "BLOG-PROGRAMME.toml"
CHECK_ID = "BLOG-PROGRAMME-capability-gate"
PINS = ROOT / "docs" / "evidence" / "rework" / "BLOG-PROGRAMME" / "test-pins.json"
PLAN_CHECKER = "scripts/ci/check-blog-plans.py"
REGISTER_CHECK = "scripts/model-artefacts.py"
REGISTER_TEST = "scripts/ci/tests/blog_programme_register.sh"

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "the blog production seam publishes a commissioned article end to end": (
        ("crates/actions/tests/blog_seam.rs", "seam_runs_end_to_end"),
        ("crates/actions/tests/blog_seam.rs", "replay_is_byte_identical"),
        (
            "crates/actions/tests/blog_seam_variable.rs",
            "research_lane_drives_eight_items_through_real_actions",
        ),
        (
            "crates/actions/tests/blog_seam_variable.rs",
            "review_lane_drives_six_verifiers_through_real_actions",
        ),
        ("crates/actions/tests/blog_verify_retrieval.rs", "reads_merge_sha"),
        ("crates/actions/tests/blog_verify_retrieval.rs", "retrieval_confirmed_after_merge"),
    ),
}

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
IGNORE_RE = re.compile(r"#\s*\[\s*ignore\b")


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
    return set(re.findall(r"(?m)^(?:async\s+)?fn\s+(\w+)\s*\(", source))


def test_is_ignored(source: str, name: str) -> bool:
    """Whether the named test carries `#[ignore]`, or is missing altogether."""
    lines = source.splitlines()
    for index, line in enumerate(lines):
        if re.match(rf"^(?:async\s+)?fn\s+{re.escape(name)}\s*\(", line):
            back = index - 1
            while back >= 0:
                stripped = lines[back].strip()
                if not stripped or stripped.startswith("//"):
                    back -= 1
                    continue
                if stripped.startswith("#["):
                    if IGNORE_RE.search(stripped):
                        return True
                    back -= 1
                    continue
                break
            return False
    return True


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def require(condition: bool, message: str) -> None:
    if not condition:
        raise SystemExit(f"blog-gate: {message}")


def run_check(command: list[str], label: str) -> None:
    completed = subprocess.run(command, cwd=str(ROOT), capture_output=True, text=True)
    require(
        completed.returncode == 0,
        f"{label} exited {completed.returncode}: "
        f"{(completed.stderr or completed.stdout).strip()[:300]}",
    )


def self_test() -> None:
    declared = manifest()
    project = declared.get("project", {})
    require(project.get("key") == "BLOG-PROGRAMME", "the manifest does not declare key BLOG-PROGRAMME")
    _ignored = gate_evidence.ignored_test_problems(ROOT, gate_evidence.mapped_refs(globals()))
    require(not _ignored, "; ".join(_ignored))
    clauses = manifest_clauses()
    require(
        clauses == list(CLAUSES),
        f"the manifest gate clauses do not match this check's map: {clauses!r}",
    )
    check_ids = {str(row.get("id")) for row in declared.get("check", [])}
    require(CHECK_ID in check_ids, f"the manifest has no check row {CHECK_ID!r}")
    require(CHECK_ID in (project.get("gate_checks") or []), f"gate_checks does not name {CHECK_ID!r}")

    pins = json.loads(read_text(PINS))
    require(pins.get("project") == "BLOG-PROGRAMME", "the pin file names another project")
    pinned_files = pins.get("files") or {}
    require(pinned_files, "the pin file pins no files")
    for relative, expected in pinned_files.items():
        path = ROOT / relative
        require(path.is_file(), f"pinned file {relative} is missing")
        actual = sha256(path)
        require(
            actual == expected,
            f"{relative} changed since it was pinned ({actual[:12]} != {expected[:12]}); "
            "update docs/evidence/rework/BLOG-PROGRAMME/test-pins.json in the same change",
        )

    for clause, tests in CLAUSES.items():
        for relative, name in tests:
            path = ROOT / relative
            require(path.is_file(), f"clause {clause!r}: test file {relative} is missing")
            require(relative in pinned_files, f"test file {relative} is not pinned")
            source = read_text(path)
            require(name in defined_tests(source), f"{relative} defines no test {name!r}")
            require(
                not test_is_ignored(source, name),
                f"{relative}::{name} is ignored or missing — an ignored test proves nothing",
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

    run_check([sys.executable, "-I", str(ROOT / PLAN_CHECKER)], PLAN_CHECKER)
    run_check(
        [sys.executable, "-I", str(ROOT / REGISTER_CHECK), "--check", "--project", "BLOG-PROGRAMME"],
        f"{REGISTER_CHECK} --check --project BLOG-PROGRAMME",
    )
    print(
        f"ok: BLOG-PROGRAMME gate — {len(clauses)} clause, "
        f"{sum(len(v) for v in CLAUSES.values())} pinned seam tests (not ignored), "
        f"{len(PLANS)} area plans, plan checker exit 0, register check exit 0"
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if not args.self_test:
        parser.error("choose --self-test")
    self_test()
    return 0




# ── gate integrity wiring (issue #3130): binding, ignored tests, content-bound --check ──────
def _emit_gate_binding_entry():
    return _emit_gate_binding()

def _gate_generic_check():
    root = globals().get("ROOT", Path(__file__).resolve().parent.parent)
    problems = []
    if "mapping_problems" in globals():
        try:
            problems.extend(mapping_problems())
        except Exception as error:
            problems.append(str(error))
    if "binding_problems" in globals():
        try:
            problems.extend(binding_problems())
        except Exception as error:
            problems.append(str(error))
    try:
        problems.extend(gate_evidence.project_receipt_problems(root, globals()))
    except Exception as error:
        problems.append(str(error))
    if problems:
        for problem in problems:
            print(f"{_gate_prefix()}: {problem}", file=sys.stderr)
        return 1
    print(f"{_gate_prefix()}: the receipt records content-bound evidence for the mapped gate")
    return 0

_gate_original_main = main
_GATE_MAIN_TAKES_ARGV = getattr(main, "__code__", None) is not None and main.__code__.co_argcount >= 1


def main(argv=None):
    args = list(sys.argv[1:] if argv is None else argv)
    if "--binding" in args:
        return _emit_gate_binding_entry()
    if True and "--check" in args:
        return _gate_generic_check()
    evidence_path = None
    if False is False and "--evidence" in args:
        index = args.index("--evidence")
        if index + 1 < len(args):
            evidence_path = args[index + 1]
            args = args[:index] + args[index + 2:]
        else:
            args = args[:index]
    if evidence_path is not None:
        globals()["EVIDENCE"] = Path(evidence_path)
    if _GATE_MAIN_TAKES_ARGV:
        return _gate_original_main(args if argv is not None else args)
    saved_argv = sys.argv
    sys.argv = [saved_argv[0], *args]
    try:
        return _gate_original_main()
    finally:
        sys.argv = saved_argv


if __name__ == "__main__":
    sys.exit(main())
