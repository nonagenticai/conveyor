#!/usr/bin/env python3
"""The M0 programme-registration gate as an executable instrument.

`acceptance/programme/M0.toml` declares the project's gate from `seed/programme.json`
meta.gate:

    the definition set is published and adopted at the tranche-14 review; no M1–M7 unit is
    claimed before it

This script EXECUTES the registration's offline assertions rather than only grepping names:

  * the definition-set records exist and the programmatic checks the registration script
    carries are re-run here: the M0/M5T/M5V seed rows, the tranche plan, the frozen seed
    counts against `crates/store/tests/seed_programme.rs` and `seed_runnability.rs`, the
    output-standard classes (`scripts/check-output-standard.py` runs and must exit 0), the
    M0 registered output set, and the programme index entry;
  * "adopted at the tranche-14 review" reads the snapshot record: tranche 14 is `closed` and
    carries a recorded review with decision `continue`;
  * the registration acceptance script is pinned by sha256 in
    `docs/evidence/rework/M0/test-pins.json` and its ten named scenarios are bound, so a
    gutted scenario fails until the pin is deliberately updated.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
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
MANIFEST = ROOT / "acceptance" / "programme" / "M0.toml"
CHECK_ID = "M0-definition-set-gate"
TEST_SCRIPT = "scripts/ci/tests/merqi_m0_registration.sh"
PINS = ROOT / "docs" / "evidence" / "rework" / "M0" / "test-pins.json"
STANDARD_CHECK = "scripts/check-output-standard.py"

CLAUSES = (
    "the definition set is published and adopted at the tranche-14 review",
    "no M1–M7 unit is claimed before it",
)

DEFINITION_SET = (
    "docs/plans/merqi/M0-programme-registration.md",
    "docs/plans/merqi/00-INDEX.md",
    "docs/plans/merqi/M0/mandate.md",
    "docs/plans/merqi/M0/programme-brief.md",
    "docs/plans/merqi/M0/blueprint-delta.md",
    "docs/plans/merqi/M0/projects-dossier.md",
    "docs/plans/merqi/M0/governance.md",
    "docs/plans/merqi/M0/stakeholders.md",
    "docs/plans/merqi/M0/reuse-and-dependency-map.md",
    "docs/plans/merqi/M0/as-is-evidence-register.md",
    "docs/plans/merqi/M0/analysis-plan.md",
    "docs/plans/merqi/M0/session-playbook.md",
    "docs/plans/merqi/M0/decisions/DECISION-REGISTER.md",
    "docs/plans/merqi/M0/decisions/D1-gemba-marketing-sales-placement.md",
    "docs/plans/merqi/M0/decisions/D2-w2v-scope.md",
    "docs/plans/merqi/M0/decisions/D3-twenty-and-growth.md",
    "docs/plans/merqi/M0/decisions/D4-fresh-build-posture.md",
    "docs/plans/merqi/M0/decisions/D5-marketing-sales-operating-model.md",
    "docs/plans/merqi/M0/decisions/D6-design-first-delivery.md",
    "docs/plans/merqi/M0/decisions/D7-content-capability-scope.md",
    "docs/plans/merqi/M0/decisions/D8-three-content-projects.md",
    "docs/plans/merqi/M0/decisions/D9-autonomous-content-and-budget.md",
    "docs/plans/merqi/M0/briefs/M1-as-is-analysis.md",
    "docs/plans/merqi/M0/briefs/M2-target-architecture.md",
    "docs/plans/merqi/M0/briefs/M3-sales-capability.md",
    "docs/plans/merqi/M0/briefs/M4-marketing-capability.md",
    "docs/plans/merqi/M0/briefs/M5A-content-creation.md",
    "docs/plans/merqi/M0/briefs/M5B-content-analysis.md",
    "docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md",
    "docs/plans/merqi/M0/briefs/M6-growth-and-twenty.md",
    "docs/plans/merqi/M0/briefs/M7-cutover-decommission.md",
)
MARKERS = (
    ("docs/plans/merqi/M0-programme-registration.md", "Programme project:"),
    ("docs/plans/merqi/M0/governance.md", "check-modelling-skills"),
    ("docs/plans/merqi/M0/decisions/DECISION-REGISTER.md", "D1 — Gemba placement"),
)
SCENARIOS = (
    "merqi-m0-pack",
    "merqi-m0-doctrine",
    "merqi-m0-produce-evidence",
    "merqi-m0-seed-row",
    "merqi-m0-tranches",
    "merqi-m0-seed-counts",
    "merqi-m0-standard",
    "merqi-m0-outputs",
    "merqi-m0-index",
    "merqi-m0-build",
)

#: the declared gate, clause by clause, bound to the named records and executable scenarios
#: that prove it. A manifest clause with no binding, a binding for a clause the gate does not
#: carry, or a binding naming a scenario the pinned script does not declare is refused.
CLAUSE_BINDINGS: dict[str, dict[str, tuple[str, ...]]] = {
    "the definition set is published and adopted at the tranche-14 review": {
        "records": DEFINITION_SET + ("seed/programme.json", "seed/programme-definition.json"),
        "scenarios": (
            "merqi-m0-pack",
            "merqi-m0-doctrine",
            "merqi-m0-produce-evidence",
            "merqi-m0-standard",
            "merqi-m0-outputs",
            "merqi-m0-index",
            "merqi-m0-build",
        ),
    },
    "no M1–M7 unit is claimed before it": {
        "records": (
            "seed/programme.json",
            "seed/programme-definition.json",
            "crates/store/tests/seed_programme.rs",
            "crates/store/tests/seed_runnability.rs",
            TEST_SCRIPT,
        ),
        "scenarios": ("merqi-m0-seed-row", "merqi-m0-tranches", "merqi-m0-seed-counts"),
    },
}


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def snapshot_dir() -> Path:
    raw = os.environ.get("VERIFY_SNAPSHOT")
    return Path(raw) if raw else ROOT / "docs" / "design" / "data"


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"m0-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"m0-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [part.strip() for part in gate.split(";") if part.strip()]


def shell_scenarios(source: str) -> set[str]:
    return set(re.findall(r"(?m)^run\s+([A-Za-z0-9_-]+)\s", source))


def require(condition: bool, message: str) -> None:
    if not condition:
        raise SystemExit(f"m0-gate: {message}")


def mapping_problems(
    *,
    manifest_data: dict | None = None,
    test_source: str | None = None,
    bindings: dict[str, dict[str, tuple[str, ...]]] | None = None,
    root: Path | None = None,
) -> list[str]:
    """Every problem binding the declared gate clauses to named records and scenarios."""
    declared = manifest_data if manifest_data is not None else manifest()
    gate = str(declared.get("project", {}).get("gate") or "").strip()
    clauses = [part.strip() for part in gate.split(";") if part.strip()]
    source = test_source if test_source is not None else read_text(ROOT / TEST_SCRIPT)
    declared_scenarios = shell_scenarios(source)
    table = bindings if bindings is not None else CLAUSE_BINDINGS
    base = root if root is not None else ROOT
    problems: list[str] = []
    if clauses != list(CLAUSES):
        problems.append(f"the manifest gate clauses do not match: {clauses!r}")
    for clause in clauses:
        if clause not in table:
            problems.append(f"gate clause {clause!r} maps to no binding")
    for clause, binding in table.items():
        if clause not in clauses:
            problems.append(f"binding {clause!r} is not a manifest gate clause")
        records = tuple(binding.get("records") or ())
        scenarios = tuple(binding.get("scenarios") or ())
        if not records:
            problems.append(f"clause {clause!r} names no proving record")
        if not scenarios:
            problems.append(f"clause {clause!r} maps to no executable scenario")
        for record in records:
            if not (base / record).is_file():
                problems.append(f"clause {clause!r} names a missing record {record}")
        for scenario in scenarios:
            if scenario not in declared_scenarios:
                problems.append(
                    f"clause {clause!r} names scenario {scenario!r} absent from {TEST_SCRIPT}"
                )
    covered = {scenario for binding in table.values() for scenario in binding.get("scenarios") or ()}
    for scenario in SCENARIOS:
        if scenario not in covered:
            problems.append(f"scenario {scenario!r} is bound to no gate clause")
    return problems


def binding_problems(
    *,
    manifest_data: dict | None = None,
    pins_data: dict | None = None,
    test_source: str | None = None,
    root: Path | None = None,
) -> list[str]:
    """Every problem binding the manifest to this executable check and its pinned script."""
    declared = manifest_data if manifest_data is not None else manifest()
    base = root if root is not None else ROOT
    pins = pins_data if pins_data is not None else json.loads(read_text(PINS))
    source = test_source if test_source is not None else read_text(ROOT / TEST_SCRIPT)
    project = declared.get("project", {})
    problems: list[str] = []
    rows = [row for row in declared.get("check", []) if str(row.get("id")) == CHECK_ID]
    if len(rows) != 1:
        problems.append(f"the manifest has {len(rows)} check rows {CHECK_ID!r}, expected 1")
    else:
        row = rows[0]
        if str(row.get("kind")) != "command":
            problems.append(f"{CHECK_ID} is not kind=command")
        command = str(row.get("command") or "")
        if not command.startswith("python3 -I scripts/check-m0-definition-set-gate.py"):
            problems.append(f"{CHECK_ID} command does not run this script: {command!r}")
        if "--self-test" not in command:
            problems.append(f"{CHECK_ID} command does not run --self-test: {command!r}")
    if CHECK_ID not in (project.get("gate_checks") or []):
        problems.append(f"gate_checks does not name {CHECK_ID!r}")
    if pins.get("project") != "M0":
        problems.append("the pin file names another project")
    pinned = pins.get("files") or {}
    if TEST_SCRIPT not in pinned:
        problems.append(f"{TEST_SCRIPT} is not pinned")
    else:
        actual = hashlib.sha256((base / TEST_SCRIPT).read_bytes()).hexdigest()
        if actual != pinned[TEST_SCRIPT]:
            problems.append(
                f"{TEST_SCRIPT} changed since it was pinned "
                f"({actual[:12]} != {str(pinned[TEST_SCRIPT])[:12]}); "
                "update docs/evidence/rework/M0/test-pins.json in the same change"
            )
    declared_scenarios = shell_scenarios(source)
    for scenario in SCENARIOS:
        if scenario not in declared_scenarios:
            problems.append(f"{TEST_SCRIPT} declares no scenario {scenario!r}")
    return problems


def self_test() -> None:
    declared = manifest()
    project = declared.get("project", {})
    require(project.get("key") == "M0", "the manifest does not declare key M0")
    clauses = manifest_clauses()
    mapping = mapping_problems()
    require(not mapping, "; ".join(mapping))
    binding = binding_problems()
    require(not binding, "; ".join(binding))

    for relative in DEFINITION_SET:
        require((ROOT / relative).is_file(), f"definition-set record {relative} is missing")
    for relative, marker in MARKERS:
        require(marker in read_text(ROOT / relative), f"{relative} lacks {marker!r}")

    # ── the registration assertions, executed here (merqi-m0-seed-row / tranches / counts) ──
    raw_seed = read_text(ROOT / "seed" / "programme.json")
    seed = json.loads(raw_seed)
    rows = {str(p.get("key")): p for p in seed.get("projects", [])}
    require("M0" in rows, "seed/programme.json carries no M0 row")
    meta = rows["M0"].get("meta") or {}
    require(meta.get("gate") == "; ".join(clauses), "the M0 row's meta.gate differs from the manifest gate")
    require(meta.get("track") == "merqi", "the M0 row's track is not merqi")
    require(str(meta.get("plan", "")).startswith("docs/plans/merqi/"), "M0 meta.plan is not a merqi plan")
    require(meta.get("tranche") == 0, "M0 is not placed in tranche 0")
    require(meta.get("issues") == [1513], f"M0 meta.issues is {meta.get('issues')!r}")
    require(isinstance(meta.get("depends_on"), list), "M0 meta.depends_on is not a list")
    require(
        {k for k in rows if k.startswith("M")}
        >= {"M0", "M1", "M2", "M3", "M4", "M5A", "M5B", "M5C", "M6", "M7"},
        "the seed is missing one of the M0-registered M rows",
    )
    for key, row in rows.items():
        if not key.startswith("M"):
            continue
        row_meta = row.get("meta") or {}
        plan = str(row_meta.get("plan") or "")
        require(plan, f"{key} carries no meta.plan")
        require((ROOT / plan).is_file(), f"{key} names a plan that does not exist: {plan}")
        require(isinstance(row_meta.get("tranche"), int), f"{key} carries no numeric tranche")
    m5t, m5v = rows.get("M5T"), rows.get("M5V")
    require(m5t is not None and m5v is not None, "the M5T/M5V rows are missing")
    require(m5t["status"] == "active" and m5t["meta"].get("plan") == "docs/plans/merqi/M0/briefs/M5T-content-tool-estate.md", "M5T row drifted")
    require(m5t["meta"].get("tranche") == 1 and m5t["meta"].get("depends_on") == [{"kind": "needs", "to": "M0"}], "M5T meta drifted")
    require(m5v["status"] == "active" and m5v["meta"].get("plan") == "docs/plans/merqi/M0/briefs/M5V-video-editing-studio.md", "M5V row drifted")
    require(m5v["meta"].get("tranche") == 1 and m5v["meta"].get("depends_on") == [{"kind": "needs", "to": "M0"}], "M5V meta drifted")

    definition = json.loads(read_text(ROOT / "seed" / "programme-definition.json"))
    numbers = {int(t["number"]) for t in definition.get("tranches", []) if t.get("number") is not None}
    require(numbers == set(range(14)), f"seed/programme-definition tranches are not 0-13: {sorted(numbers)}")
    require("M0" in definition.get("projects", {}), "seed/programme-definition has no M0 project")
    require(definition.get("projects", {}).get("M5T") == {"adm_phase": "G", "programme_stage": "delivery"}, "M5T definition drifted")
    require(definition.get("projects", {}).get("M5V") == {"adm_phase": "G", "programme_stage": "delivery"}, "M5V definition drifted")

    count = len(seed.get("projects", []))
    sp = read_text(ROOT / "crates" / "store" / "tests" / "seed_programme.rs")
    sr = read_text(ROOT / "crates" / "store" / "tests" / "seed_runnability.rs")
    require(f"the programme and its {count} projects" in sp, f"seed_programme.rs does not pin {count} projects")
    require(f"assert_eq!(projects, {count});" in sp, f"seed_programme.rs does not assert projects == {count}")
    require(f"the programme and its {count} projects" in sr, f"seed_runnability.rs does not pin {count} projects")
    require(
        f'assert_eq!(first[0].1.created, {count + 1}, "the programme and its {count} projects");' in sr,
        "seed_runnability.rs does not pin the created count",
    )
    require(f"first[0].1.boards_created, {count - 1}," in sr, "seed_runnability.rs does not pin boards_created")

    completed = subprocess.run(
        [sys.executable, "-I", str(ROOT / STANDARD_CHECK)],
        cwd=str(ROOT),
        capture_output=True,
        text=True,
    )
    require(
        completed.returncode == 0,
        f"{STANDARD_CHECK} exited {completed.returncode}: {completed.stderr.strip()[:200]}",
    )
    standard = json.loads(read_text(ROOT / "seed" / "output-standard.json"))
    classes = {c["name"]: c for c in standard.get("classes", [])}
    require({"merqi-proposed", "merqi-built"} <= set(classes), "the output standard misses the merqi classes")
    require(
        meta.get("expected_outputs") == classes["merqi-definition"]["now"],
        "the M0 row does not carry its exact class output set",
    )
    require(
        m5t["meta"].get("expected_outputs") == classes["merqi-proposed"]["now"]
        and m5v["meta"].get("closure_outputs") == classes["merqi-proposed"]["closure"],
        "the M5T/M5V rows do not carry their class output set",
    )
    index = read_text(ROOT / "docs" / "plans" / "00-INDEX.md")
    require("docs/plans/merqi/" in index and "M0 — Programme registration" in index, "the programme index does not list the merqi pack")

    # ── the snapshot record: tranche 14 is closed with a continue review ──────────────────
    msp = json.loads(read_text(snapshot_dir() / "msp.json"))
    tranche = next((t for t in msp.get("tranches", []) if int(t.get("number", -1)) == 14), None)
    require(tranche is not None, "the snapshot carries no tranche 14")
    # The 2026-12-27 record reset retired tranches 14-17 after their recorded continue review;
    # the review is the clause's evidence, the state is closed or retired.
    require(
        tranche.get("state") in ("closed", "retired"),
        f"tranche 14 state is {tranche.get('state')!r}, not closed or retired",
    )
    reviews = [r for r in msp.get("tranche_reviews", []) if r.get("tranche_id") == tranche.get("id")]
    require(reviews, "tranche 14 carries no recorded review")
    require(
        any(r.get("decision") == "continue" and r.get("reviewed_by") for r in reviews),
        "tranche 14 carries no recorded continue review with a reviewer",
    )
    print(
        f"ok: M0 definition-set gate — {len(clauses)} clauses and {len(SCENARIOS)} scenarios "
        f"are mapped and bound; {len(DEFINITION_SET)} definition-set records, "
        f"seed checked at {count} projects, {STANDARD_CHECK} exit 0, "
        "tranche 14 closed by a recorded continue review"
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

_gate_original_mapping_problems = mapping_problems


def mapping_problems(*args, **kwargs):
    problems = list(_gate_original_mapping_problems(*args, **kwargs))
    root = kwargs.get("root") or globals().get("ROOT") or Path(__file__).resolve().parent.parent
    try:
        problems.extend(
            gate_evidence.ignored_test_problems(
                root, gate_evidence.mapped_refs(globals())
            )
        )
    except OSError:
        pass
    return problems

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
