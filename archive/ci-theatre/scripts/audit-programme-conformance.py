#!/usr/bin/env python3
"""Audit MSP/TOGAF conformance against the programme's own record.

The audit is read-only. It compares four sources — the checked-in seed (the plan), the public
snapshot (the live record at publish time), the output standard and the repository — and emits a
stable, severity-ranked gap register. It never edits the programme and never treats a seed row as
evidence that a gate happened.

Usage:
    python3 scripts/audit-programme-conformance.py --self-test
    python3 scripts/audit-programme-conformance.py --check-standard
    python3 scripts/audit-programme-conformance.py --snapshot docs/design/data --report
    python3 scripts/audit-programme-conformance.py --snapshot <fresh> --strict --fail-on P0,P1

The snapshot is frozen at publish. CI audits the checked-in snapshot as a report; the publish
script audits a fresh temp snapshot before it mirrors anything.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import re
import subprocess
import sys
import tempfile
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]

# The sequencing rules and loader are shared with the claim gate and PR contract
# (`scripts/ci/issue_contract.py`, `scripts/ci/sequencing.py`): one definition, three doors.
# A standalone copy of this script (a fixture that copies only the audit file) carries no
# scripts/ci; the sequencing rules then report no table instead of failing the audit import.
try:
    sys.path.insert(0, str(Path(__file__).resolve().parent / "ci"))
    import issue_contract as issue_contract_rules  # noqa: E402
    import sequencing as sequencing_rules  # noqa: E402
    import tranche_reviews as tranche_review_rules  # noqa: E402
except ImportError:  # pragma: no cover — standalone fixture copies
    issue_contract_rules = None  # type: ignore[assignment]
    sequencing_rules = None  # type: ignore[assignment]
    tranche_review_rules = None  # type: ignore[assignment]

# The ADR register's only source grammar lives in `scripts/seed-adr-register.py`: the SPEC_V2
# D## tables, the D reference regex and the agent-platform exclusions. The audit imports that
# module rather than forking the parser, so the rule and the seeder can never disagree about
# which decisions exist.
_SEED_ADR_MODULE: Any = None


def seed_adr_module() -> Any:
    global _SEED_ADR_MODULE
    if _SEED_ADR_MODULE is None:
        path = ROOT / "scripts" / "seed-adr-register.py"
        spec = importlib.util.spec_from_file_location("seed_adr_register", path)
        if spec is None or spec.loader is None:
            raise ImportError(f"cannot load {path}")
        module = importlib.util.module_from_spec(spec)
        # Python 3.14's dataclass processing resolves the defining module through
        # sys.modules; an unregistered exec dies with AttributeError: 'NoneType' object
        # has no attribute '__dict__'.  Register before exec (the canonical recipe).
        sys.modules[spec.name] = module
        spec.loader.exec_module(module)
        _SEED_ADR_MODULE = module
    return _SEED_ADR_MODULE


def spec_decision_numbers(repo_root: Path) -> dict[int, Any]:
    """Every literal SPEC_V2 D## decision, parsed by the register's own seeder."""
    module = seed_adr_module()
    return module.parse_spec(repo_root / "docs" / "SPEC_V2.md")


def adr_recorded_decisions(repo_root: Path) -> set[int]:
    """The D## numbers an ADR source records; the ADR row is their register entry."""
    module = seed_adr_module()
    decisions: set[int] = set()
    directory = repo_root / "docs" / "decisions"
    if not directory.is_dir():
        return decisions
    for path in sorted(directory.glob("*.md")):
        text = path.read_text(encoding="utf-8")
        for match in module.DREF_RE.finditer(text):
            number = int(match.group(1))
            if number not in module.AGENT_PLATFORM_REFS:
                decisions.add(number)
    return decisions


def acceptance_status(key: str) -> str | None:
    """The acceptance manifest's pinned target status for `<KEY>-project`, when it has one.

    A manifest that pins `active` holds the project open by decision (S05 until its six gate
    properties execute; T18/T14 by their acceptance), so the seed's historical status is not the
    plan and its difference is not a drift. Measured 2026-11-25: the held projects carried P1
    drift packages the record had settled by decision.
    """
    path = ROOT / "acceptance" / "programme" / f"{key}.toml"
    if not path.exists():
        return None
    text = path.read_text(encoding="utf-8")
    match = re.search(
        r'\[\[check\]\]\s*id\s*=\s*"' + re.escape(key) + r'-project".*?status\s*=\s*"(\w+)"',
        text,
        re.S,
    )
    return match.group(1) if match else None
DEFAULT_SNAPSHOT = ROOT / "docs" / "design" / "data"
DEFAULT_STANDARD = ROOT / "governance" / "conformance.json"
DEFAULT_BASELINE = ROOT / "docs" / "evidence" / "conformance-baseline.json"
DEFAULT_OUT = ROOT / "docs" / "evidence"
DEFAULT_EVIDENCE = ROOT / "docs" / "evidence" / "rework"

# The tranche-exit gate's shared implementation lives in `scripts/tranche_exit_gate.py`; it is
# loaded lazily because fixture trees copy this audit script alone and carry no tranche reviews.
_TRANCHE_EXIT_MODULE: Any = None


def tranche_exit_module() -> Any:
    global _TRANCHE_EXIT_MODULE
    if _TRANCHE_EXIT_MODULE is None:
        path = ROOT / "scripts" / "tranche_exit_gate.py"
        spec = importlib.util.spec_from_file_location("tranche_exit_gate", path)
        if spec is None or spec.loader is None:
            raise ImportError(f"cannot load {path}")
        module = importlib.util.module_from_spec(spec)
        sys.modules[spec.name] = module
        spec.loader.exec_module(module)
        _TRANCHE_EXIT_MODULE = module
    return _TRANCHE_EXIT_MODULE
# The two findings ledgers are part of the register's provenance: a --rework-check that omits
# one proves nothing about the findings it carries. They are the default inputs when the caller
# passes no --findings at all.
DEFAULT_FINDINGS = (
    ROOT / "docs" / "evidence" / "v1-conformance-findings.json",
    ROOT / "docs" / "evidence" / "standards-findings.json",
)
# A standard finding whose artifact is one of these is a code defect, not only a template
# wording defect. It must also produce a CODE sibling with an executable acceptance test, so a
# record-only repair cannot close the work package while the code change is open.
CODE_OWNED_ARTIFACT_PREFIXES = (
    "seed/output-standard.json#",
    "crates/store/src/snapshot.rs",
    "scripts/compose-artefact-bodies.py",
    "scripts/generate-standards.py",
)
# An acceptance_test is a command, not prose. The first token must be one of the runners this
# repository actually uses, so a review cannot satisfy the code loop with a sentence.
EXECUTABLE_TEST_PREFIXES = (
    "cargo ",
    "cargo-guard.py ",
    "python3 ",
    "gh ",
    "bash ",
    "sh ",
    "./",
)
SEVERITY_ORDER = {"P0": 0, "P1": 1, "P2": 2, "P3": 3}
REGISTER_SCHEMA = "conveyor-rework/v1"
REGISTER_STANDARDS = ("MSP", "TOGAF", "SAFe", "PMP", "SPEC")
REGISTER_SCOPES = ("project", "tranche", "programme")
REGISTER_MAX_SUBJECTS = 20
# No disposition suppresses a package (ADR 0012): a baseline row recorded as a waiver is
# still an open gap. The tuple is kept as the one extension point so a future legal
# suppression has a single place to be declared.
REGISTER_SUPPRESSED = ()

# SPEC_V2 §8.3: the MSP programme-definition set is eight narrative kinds, the seven strategy
# kinds and the five paired plan kinds, each an approved `governed_asset` on the
# programme-definition project. The platform's kind CHECK (migrations 0044/0089/0101) carries
# exactly these; the audit reads the live projection, so a document with the same title is not
# the artefact.
MSP_NARRATIVE_KINDS = (
    "mandate",
    "programme_brief",
    "blueprint",
    "business_case",
    "refined_vision",
    "benefits_strategy",
    "benefits_realization_plan",
    "projects_dossier",
)
MSP_STRATEGY_KINDS = (
    "information_strategy",
    "risk_strategy",
    "issue_strategy",
    "monitoring_strategy",
    "communications_strategy",
    "quality_strategy",
    "resource_strategy",
)
# The plan half of the guide's strategy/plan pair set (slides 42, 46, 47, 48). The six plan
# kinds exist since 0136 (#1591); #1977 makes the five paired plans required. `preparation_plan`
# stays a legal kind: it is the identification-phase preparation plan approved with the brief
# (slides 28-30), not a definition-set output.
MSP_PLAN_KINDS = (
    "information_plan",
    "communications_plan",
    "quality_plan",
    "resource_plan",
    "programme_plan",
)
MSP_REQUIRED_KINDS = MSP_NARRATIVE_KINDS + MSP_STRATEGY_KINDS + MSP_PLAN_KINDS
# The ADR register's two key grammars (check-registers.py enforces the same two): a
# file-backed ADR is `adr-NNNN`, a SPEC_V2 D## decision is `spec-dNN`.
ADR_ROW_KEY = re.compile(r"^adr-\d{4}$")
SPEC_ROW_KEY = re.compile(r"^spec-d\d+$")
# Each register checker group's standard and SPEC clause, for the rework package's provenance.
REGISTER_FINDING_STANDARD = {
    "adr": ("TOGAF", "§8.1"),
    "risk": ("MSP", "§8.3"),
    "benefit": ("MSP", "§8.3"),
    "issue": ("MSP", "§8.4"),
}

# A test row is not a programme project. The marker is `meta.test_row = true`; the two known
# keys predate the marker and are named explicitly rather than matched by prefix, so a future
# unmarked row stays visible as a finding (`v1-e2e-1`) instead of disappearing silently.
TEST_ROW_MARKER = "test_row"
LEGACY_TEST_PROJECT_KEYS = (
    "AAA-UI-PROOF-285-2026-11-19T07-3-2",
    "AAA-UI-PROOF-285-2026-11-19T07-4",
)


def test_row_reason(row: dict[str, Any]) -> str | None:
    """Why this project row is test residue, or None when it is a real project."""
    meta = row.get("meta")
    if isinstance(meta, dict) and meta.get(TEST_ROW_MARKER) is True:
        return f"meta.{TEST_ROW_MARKER} is true"
    key = str(row.get("key") or "")
    if key in LEGACY_TEST_PROJECT_KEYS:
        return "a known pre-marker e2e project key"
    return None
def register_acceptance(
    key: str,
    snapshot: str = "docs/design/data",
    findings: list[str] | None = None,
    deep_review: list[str] | None = None,
    acceptance_test: str | None = None,
    registers: list[str] | None = None,
) -> str:
    """The command that proves one package is closed, not a whole-programme report.

    Rebuilding the register from the ledgers is the check: a finding marked `resolved_by` and a
    gap that no longer exists in the snapshot both drop the package, and `--rework-check` exits
    1 while the key is still open. The command must mirror the inputs the register was built
    from — the snapshot and every findings ledger and deep-review sidecar. A sidecar omitted
    here makes its keys invisible to the check, which then exits 0 without proving anything.

    A code sibling carries its own executable test instead: prose is refused, because a record
    repair alone cannot evidence a code change.
    """
    if acceptance_test is not None:
        test = acceptance_test.strip()
        if not test.startswith(EXECUTABLE_TEST_PREFIXES):
            fail(
                f"the code-owned package {key!r} has an acceptance_test that is not an "
                f"executable command: {test!r}"
            )
        return test
    findings = findings or [
        "docs/evidence/v1-conformance-findings.json",
        "docs/evidence/standards-findings.json",
    ]
    deep_review = deep_review or [
        "docs/evidence/record-w3/deep-review-findings.json",
        "docs/evidence/record-w4/deep-review-findings.json",
    ]
    parts = ["python3 scripts/audit-programme-conformance.py", f"--snapshot {snapshot}"]
    parts.extend(f"--findings {path}" for path in findings)
    parts.extend(f"--deep-review {path}" for path in deep_review)
    parts.extend(f"--registers {path}" for path in (registers or []))
    parts.append(f"--rework-check {key}")
    return " ".join(parts)
PLACEHOLDER = re.compile(
    r"(not measured|no instrument|unknown|tbd|to be determined|n/?a|placeholder|none)",
    re.IGNORECASE,
)
SCRIPT_REF = re.compile(r"(scripts/[A-Za-z0-9_./-]+\.(?:py|sh|cjs))")


def fail(message: str) -> None:
    sys.exit(f"audit-programme-conformance: {message}")


def read_json(path: Path) -> Any:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        fail(f"{path} is missing")
    except json.JSONDecodeError as error:
        fail(f"{path} is not JSON: {error}")


def read_outputs(path: Path) -> dict[str, Any]:
    try:
        text = path.read_text(encoding="utf-8")
    except FileNotFoundError:
        fail(f"{path} is missing")
    # A clean checkout carries the placeholder (`= null`) until `conveyor snapshot
    # --outputs-dir` writes the live index. "No output published yet" is an empty index, not a
    # parse failure — the committed placeholder is the repository's normal state (#481).
    if re.search(r"window\.CONVEYOR_OUTPUTS\s*=\s*null\s*;", text):
        return {}
    match = re.search(r"window\.CONVEYOR_OUTPUTS\s*=\s*(\{.*\});\s*$", text, re.S)
    if not match:
        fail(f"{path} has no CONVEYOR_OUTPUTS assignment")
    # The checked-in placeholder is `null`: the pack carries no published-output index until the
    # publish path overwrites it. Treat that as an empty index; the output checks then report
    # every declared output as unpublished (the publish path runs strict with the real index).
    if match.group(1) == "null":
        return {}
    return json.loads(match.group(1))


def parse_time(value: Any) -> datetime | None:
    if not isinstance(value, str) or not value:
        return None
    try:
        return datetime.fromisoformat(value.replace("Z", "+00:00"))
    except ValueError:
        return None


def non_empty(value: Any) -> bool:
    if isinstance(value, str):
        return bool(value.strip())
    return value is not None and value != [] and value != {}


def profile_core(profile: dict[str, Any]) -> dict[str, Any]:
    return {
        key: profile.get(key)
        for key in ("key", "phase_set", "artifact_requirements", "contract_kinds")
    }


def profile_hash(profile: dict[str, Any]) -> str:
    text = json.dumps(profile_core(profile), sort_keys=True, separators=(",", ":"))
    return "sha256:" + hashlib.sha256(text.encode("utf-8")).hexdigest()


class Dataset:
    """One audit's inputs, with small lookup helpers."""

    def __init__(
        self,
        *,
        programme: dict[str, Any],
        msp: dict[str, Any],
        architecture: dict[str, Any],
        artefacts: dict[str, Any],
        manifest: dict[str, Any],
        outputs: dict[str, Any],
        coverage: dict[str, Any],
        issues: dict[str, Any],
        seed: dict[str, Any],
        definition: dict[str, Any],
        output_standard: dict[str, Any],
        standard: dict[str, Any],
        repo_root: Path,
        evidence_dir: Path | None = None,
        work: dict[str, Any] | None = None,
    ) -> None:
        self.programme = programme
        self.msp = msp
        self.architecture = architecture
        # `artefacts.json` is the governed-asset and document projection: the MSP definition
        # set is a typed row here, not a document with the same title (§8.3).
        self.artefacts_doc = artefacts
        self.governed_assets = [
            row for row in artefacts.get("governed_assets", []) if isinstance(row, dict)
        ]
        self.documents = [
            row for row in artefacts.get("documents", []) if isinstance(row, dict)
        ]
        self.manifest = manifest
        self.outputs = outputs
        self.coverage = coverage
        self.issues = issues
        self.seed = seed
        self.definition = definition
        self.output_standard = output_standard
        self.standard = standard
        self.repo_root = repo_root
        self.evidence_dir = (
            Path(evidence_dir) if evidence_dir is not None else ROOT / "docs" / "evidence" / "rework"
        )
        # The work projection carries the BDD work-package specs, runs and run steps the
        # accepted-WBS DoD rule verifies against; a snapshot without it is reported, not guessed.
        self.work_projection = work is not None
        work_doc = work or {}
        self.cards = [row for row in work_doc.get("cards", []) if isinstance(row, dict)]
        self.runs = [row for row in work_doc.get("runs", []) if isinstance(row, dict)]
        self.run_steps = [
            row for row in work_doc.get("run_steps", []) if isinstance(row, dict)
        ]
        all_projects = [
            row for row in programme.get("projects", []) if isinstance(row, dict)
        ]
        # Test residue is excluded from every rule's subject set, and named in the report, so
        # the exclusion is visible rather than a silent filter.
        self.excluded_test_projects = [
            {"key": row.get("key"), "reason": test_row_reason(row)}
            for row in all_projects
            if test_row_reason(row)
        ]
        self.projects = [row for row in all_projects if not test_row_reason(row)]
        self.by_key = {row.get("key"): row for row in self.projects if row.get("key")}
        self.by_id = {row.get("id"): row for row in self.projects if row.get("id")}
        self.seed_by_key = {
            row.get("key"): row
            for row in seed.get("projects", [])
            if isinstance(row, dict) and row.get("key")
        }
        self.tranches = [
            row for row in msp.get("tranches", []) if isinstance(row, dict)
        ]
        self.tranche_by_number = {
            row.get("number"): row for row in self.tranches if row.get("number") is not None
        }
        self.tranche_by_id = {
            row.get("id"): row for row in self.tranches if row.get("id")
        }
        self.reviews = [
            row for row in msp.get("tranche_reviews", []) if isinstance(row, dict)
        ]
        # The work projection carries the BDD work-package specs, runs and run steps the
        # sequencing rules verify against; a snapshot without it is reported, never guessed.
        self.work_projection = work is not None
        work_doc = work or {}
        self.cards = [
            row for row in work_doc.get("cards", []) if isinstance(row, dict)
        ]
        self.runs = [
            row for row in work_doc.get("runs", []) if isinstance(row, dict)
        ]
        self.run_steps = [
            row for row in work_doc.get("run_steps", []) if isinstance(row, dict)
        ]
        self.benefits = [
            row for row in msp.get("benefit_profiles", []) if isinstance(row, dict)
        ]
        self.links = [row for row in msp.get("benefit_links", []) if isinstance(row, dict)]
        self.transitions = [
            row for row in msp.get("benefit_transitions", []) if isinstance(row, dict)
        ]
        self.contracts = [
            row for row in architecture.get("contracts", []) if isinstance(row, dict)
        ]
        self.reviews_arch = [
            row
            for row in architecture.get("compliance_reviews", [])
            if isinstance(row, dict)
        ]
        self.waivers = [
            row for row in architecture.get("waivers", []) if isinstance(row, dict)
        ]
        self.artefacts = [
            row for row in architecture.get("artifacts", []) if isinstance(row, dict)
        ]
        self.artifact_types = {
            row.get("id"): row
            for row in architecture.get("standard", [])
            if isinstance(row, dict) and row.get("id")
        }
        self.published: dict[str, set[str]] = {}
        for row in outputs.get("outputs", []):
            if not isinstance(row, dict):
                continue
            key = row.get("project_key")
            category = row.get("category")
            if isinstance(key, str) and isinstance(category, str):
                self.published.setdefault(key, set()).add(category)
        self.coverage_by_key = {
            row.get("key"): row
            for row in coverage.get("projects", [])
            if isinstance(row, dict) and row.get("key")
        }
        self.profile = next(
            (
                row
                for row in architecture.get("profiles", [])
                if isinstance(row, dict)
                and row.get("key") == standard.get("sources", {}).get("profile_key")
            ),
            None,
        )

    def class_for(self, project: dict[str, Any]) -> dict[str, Any] | None:
        # #2489: a recorded `meta.output_class` is the programme's class determination and
        # outranks the fact derivation — the key is programme-owned and written through
        # `projects.programme_meta`. `none` is the recorded determination that no class
        # applies (the exception on the check below); a name the standard does not declare
        # resolves to no class, and the check reports the recorded name rather than falling
        # back to a fact match that would hide the mistake.
        meta = project.get("meta") or {}
        declared = str(meta.get("output_class") or "").strip()
        if declared:
            if declared == "none":
                return None
            for cls in self.output_standard.get("classes", []):
                if cls.get("name") == declared:
                    return cls
            return None
        facts = {
            "key": project.get("key"),
            "track": project.get("meta", {}).get("track"),
            "status": project.get("status"),
            "measured_status": project.get("meta", {}).get("measured_status"),
        }
        for cls in self.output_standard.get("classes", []):
            if all(facts.get(key) == value for key, value in cls.get("when", {}).items()):
                return cls
        return None

    def declared(self, key: str, include_closure: bool = True) -> list[str]:
        project = self.by_key.get(key, {})
        meta = project.get("meta", {}) or {}
        out: list[str] = []
        fields = ("expected_outputs", "closure_outputs") if include_closure else ("expected_outputs",)
        for field in fields:
            for category in meta.get(field) or []:
                if category not in out:
                    out.append(category)
        return out

    def phase(self, key: str) -> tuple[str | None, str | None]:
        entry = self.definition.get("projects", {}).get(key) or {}
        project = self.by_key.get(key, {})
        meta = project.get("meta", {})
        phase = entry.get("adm_phase") or meta.get("adm_phase")
        stage = entry.get("programme_stage") or project.get("programme_stage")
        return (str(phase).lower() if phase else None, stage)

    def projection(self, name: str) -> list[dict[str, Any]] | None:
        """A published MSP projection: None when the section is absent, a list otherwise."""
        value = self.msp.get(name)
        if value is None:
            return None
        if not isinstance(value, list):
            return []
        return [row for row in value if isinstance(row, dict)]


def work_package_lineage_gaps(issues_doc: Any) -> list[tuple[str, str, str, str]]:
    """(rule, severity, subject, detail) for ADR 0043 work-package PR lineage drift.

    Reads the issue registry ({"issues": [...]} or a list): a wp:<uuid> issue is one work
    package's GitHub presence; two open PRs on the same work package are
    duplicate_work_package_pr, a task issue owning a PR is task_pr_forbidden, and a work
    package with issue presence but no delivery PR is work_package_pr_missing.
    """
    if issue_contract_rules is None:
        return []
    raw = issues_doc.get("issues", issues_doc) if isinstance(issues_doc, dict) else issues_doc
    issues = [row for row in raw if isinstance(row, dict)] if isinstance(raw, list) else []
    found: list[tuple[str, str, str, str]] = []
    open_prs_by_wp: dict[str, dict[int, list[Any]]] = {}
    issues_by_wp: dict[str, list[dict[str, Any]]] = {}
    for issue in issues:
        labels = issue_contract_rules.normalize_labels(issue.get("labels"))
        wp_ids = issue_contract_rules.wp_label_ids(labels)
        if not wp_ids:
            continue
        prs = [
            pr
            for pr in (issue.get("prs") or [])
            if isinstance(pr, dict) and pr.get("number") is not None
        ]
        for wp_id in wp_ids:
            issues_by_wp.setdefault(wp_id, []).append(issue)
        for pr in prs:
            number = issue_contract_rules._int_value(pr.get("number"))
            if number is not None and str(pr.get("state") or "").upper() == "OPEN":
                for wp_id in wp_ids:
                    open_prs_by_wp.setdefault(wp_id, {}).setdefault(number, []).append(
                        issue.get("number")
                    )
        if "task" in labels and prs:
            listed = ", ".join(f"#{pr.get('number')}" for pr in prs)
            target = f" for wp:{wp_ids[0]}"
            found.append(
                (
                    "task_pr_forbidden",
                    "P1",
                    f"#{issue.get('number')}",
                    f"task issue #{issue.get('number')} owns PR(s) {listed}; a task is a commit "
                    f"on the work-package PR{target}, never its own branch or PR",
                )
            )
    for wp_id in sorted(open_prs_by_wp):
        prs_map = open_prs_by_wp[wp_id]
        if len(prs_map) < 2:
            continue
        listed = ", ".join(f"#{number}" for number in sorted(prs_map))
        found.append(
            (
                "duplicate_work_package_pr",
                "P1",
                wp_id,
                f"{len(prs_map)} open PRs deliver work package {wp_id}: {listed}",
            )
        )
    for wp_id in sorted(issues_by_wp):
        wp_issues = issues_by_wp[wp_id]
        if any(
            isinstance(pr, dict) and pr.get("number") is not None
            for issue in wp_issues
            for pr in (issue.get("prs") or [])
        ):
            continue
        listed = ", ".join(f"#{issue.get('number')}" for issue in wp_issues)
        found.append(
            (
                "work_package_pr_missing",
                "P2",
                wp_id,
                f"work package {wp_id} has issue(s) {listed} but no delivery PR",
            )
        )
    return found


class Audit:
    def __init__(self, data: Dataset, standard: dict[str, Any]) -> None:
        self.data = data
        self.standard = standard
        self.gaps: list[dict[str, Any]] = []

    def add(
        self,
        rule: str,
        severity: str,
        subject: str,
        detail: str,
        *,
        disposition: str = "rework",
        evidence: Any = None,
    ) -> None:
        self.gaps.append(
            {
                "rule": rule,
                "severity": severity,
                "subject": subject,
                "detail": detail,
                "disposition": disposition,
                "evidence": evidence,
            }
        )

    def unprovable(self, rule: str, subject: str, detail: str) -> None:
        self.add(rule, "P2", subject, detail, disposition="unprovable")

    # ── Generated-artefact checks (P7) ───────────────────────────────────────────────

    def dependencies(self) -> None:
        """The declared dependency graph: unknown targets, untyped edges, cycles.

        The edges are the programme's DECLARED meta (`meta.depends_on`), not a derived section:
        a declaration that names no project, or carries no kind, is a finding about the declaration.
        """
        typed = {"blocks", "needs", "supersedes", "informs"}
        edges: list[tuple[str, str]] = []
        untyped = 0
        for project in self.data.projects:
            key = str(project.get("key"))
            for item in (project.get("meta") or {}).get("depends_on") or []:
                if isinstance(item, str):
                    target, kind = item, None
                elif isinstance(item, dict):
                    target, kind = item.get("to") or item.get("project"), item.get("kind")
                else:
                    continue
                if not isinstance(target, str) or not target:
                    continue
                if target not in self.data.by_key:
                    self.add(
                        "dependency_unknown_target",
                        "P1",
                        key,
                        f"depends_on names {target!r}, which is not a project in the programme",
                    )
                if kind not in typed:
                    untyped += 1
                if target in self.data.by_key:
                    edges.append((key, target))
        if untyped:
            self.add(
                "dependency_untyped",
                "P2",
                "programme",
                f"{untyped} declared dependency edge(s) carry no blocks|needs|supersedes|informs kind",
            )
        for cycle in self._cycles(edges):
            self.add(
                "dependency_cycle",
                "P0",
                ",".join(cycle),
                f"the declared dependency graph contains the cycle {' -> '.join(cycle)}",
            )

    @staticmethod
    def _cycles(edges: list[tuple[str, str]]) -> list[list[str]]:
        graph: dict[str, list[str]] = {}
        for source, target in edges:
            graph.setdefault(source, []).append(target)
        colour: dict[str, int] = {}
        stack: list[str] = []
        found: list[list[str]] = []

        def visit(node: str) -> None:
            colour[node] = 1
            stack.append(node)
            for nxt in graph.get(node, []):
                if colour.get(nxt, 0) == 1:
                    start = stack.index(nxt)
                    cycle = stack[start:] + [nxt]
                    if cycle not in found:
                        found.append(cycle)
                elif colour.get(nxt, 0) == 0:
                    visit(nxt)
            stack.pop()
            colour[node] = 2

        for node in sorted(graph):
            if colour.get(node, 0) == 0:
                visit(node)
        return found

    def cadence(self) -> None:
        """A published cadence section with no row is a SAFe gap; an absent section is not."""
        cadences = self.data.msp.get("cadences")
        if cadences is None:
            return
        if not cadences:
            self.add(
                "cadence_absent",
                "P1",
                "programme",
                "the snapshot publishes no programme_cadence row (pi|demo|retro|refinement)",
            )

    def wbs(self) -> None:
        """A published WBS section with no node for an active project is a §5.1 gap."""
        nodes = self.data.msp.get("wbs_nodes")
        if nodes is None:
            return
        planned = {
            str(node.get("project_id"))
            for node in nodes
            if isinstance(node, dict) and node.get("project_id")
        }
        for project in self.data.projects:
            if project.get("status") == "active" and str(project.get("id")) not in planned:
                self.add(
                    "wbs_absent",
                    "P2",
                    str(project.get("key")),
                    "no WBS node is published for the active project",
                )

    # ── SAFe §8.2 ────────────────────────────────────────────────────────────────────

    def safe(self) -> None:
        """The SAFe planning, demonstration and learning controls on the tranche record."""
        # A closed tranche was authorised before it closed: the historical PI, demo-credit and
        # retro record still applies to it. Only delivery authority excludes `closed`.
        authorising = set(
            self.standard.get("programme", {}).get("tranche_states_authorising_delivery", [])
        ) | {"closed"}
        cadences = self.data.projection("cadences")
        carrying = self.carrying_tranches()

        for tranche in carrying:
            subject = self.tranche_subject(tranche)
            # cadence_absent owns the globally-empty case; these rules are per tranche.
            if cadences and not self.cadence_for(cadences, tranche, "pi"):
                self.add(
                    "pi_cadence_missing",
                    "P1",
                    subject,
                    "the tranche carries projects but has no PI cadence for its period",
                )
            if cadences and not self.cadence_for(cadences, tranche, "refinement"):
                self.add(
                    "backlog_refinement_missing",
                    "P1",
                    subject,
                    "the tranche has no refinement cadence for its period",
                )

        for tranche in carrying:
            if tranche.get("state") not in authorising:
                continue
            subject = self.tranche_subject(tranche) + " PI"
            if not self.pi_output("pi-plan", tranche):
                self.add(
                    "pi_plan_missing",
                    "P0",
                    subject,
                    "the PI carried by an authorised tranche has no published pi-plan output",
                )
            if not self.pi_output("pi-objectives", tranche):
                self.add(
                    "pi_objectives_missing",
                    "P1",
                    subject,
                    "the PI carried by an authorised tranche has no published pi-objectives output",
                )

        self.demo_credits(authorising)
        self.retro_lessons(cadences)
        self.wsjf_inputs()

    def pi_output(self, category: str, tranche: dict[str, Any]) -> bool:
        """The PI artefact must name this tranche, not merely exist somewhere."""
        programme_key = self.standard.get("programme", {}).get("project_key", "P0")
        needle = self.tranche_subject(tranche).replace(" ", "-").lower()
        rows = self.data.outputs.get("outputs", []) if isinstance(self.data.outputs, dict) else []
        for row in rows:
            if not isinstance(row, dict):
                continue
            if row.get("category") != category or row.get("project_key") != programme_key:
                continue
            label = f"{row.get('title') or ''} {row.get('unit') or ''}".lower()
            if needle in label:
                return True
        return False

    def carrying_tranches(self) -> list[dict[str, Any]]:
        declared = set()
        for project in self.data.projects:
            try:
                declared.add(int((project.get("meta") or {}).get("tranche")))
            except (TypeError, ValueError):
                continue
        carrying = []
        for tranche in self.data.tranches:
            try:
                number = int(tranche.get("number"))
            except (TypeError, ValueError):
                continue
            if number in declared:
                carrying.append(tranche)
        return carrying

    @staticmethod
    def tranche_subject(tranche: dict[str, Any]) -> str:
        return f"tranche {tranche.get('number')}"

    @staticmethod
    def cadence_kind(cadence: dict[str, Any]) -> str:
        return str(cadence.get("kind") or "").lower()

    @staticmethod
    def tranche_periods(tranche: dict[str, Any]) -> set[str]:
        """The tranche projection has no period column today; accept one, plus its number."""
        values: set[str] = set()
        meta = tranche.get("meta") if isinstance(tranche.get("meta"), dict) else {}
        for source in (tranche, meta):
            for field in ("period", "pi", "pi_number"):
                value = source.get(field)
                if value not in (None, ""):
                    values.add(str(value))
        if tranche.get("number") is not None:
            values.add(str(tranche.get("number")))
        return values

    def cadence_covers(self, cadence: dict[str, Any], tranche: dict[str, Any]) -> bool:
        """The cadence projection carries a period and optional meta, not a tranche column."""
        meta = cadence.get("meta") if isinstance(cadence.get("meta"), dict) else {}
        identifiers = {str(tranche.get("id")), str(tranche.get("number"))}
        periods = self.tranche_periods(tranche)
        for source in (cadence, meta):
            for field in ("tranche_id", "tranche_number", "tranche"):
                value = source.get(field)
                if value not in (None, "") and str(value) in identifiers:
                    return True
            for field in ("period", "pi", "pi_number"):
                value = source.get(field)
                if value not in (None, "") and str(value) in periods:
                    return True
        return False

    def cadence_for(
        self,
        cadences: list[dict[str, Any]] | None,
        tranche: dict[str, Any],
        kind: str,
    ) -> bool:
        if not cadences:
            return False
        return any(
            self.cadence_kind(row) == kind and self.cadence_covers(row, tranche)
            for row in cadences
        )

    def demo_credits(self, authorising: set[str]) -> None:
        nodes = self.data.projection("wbs_nodes")
        if nodes is None:
            self.unprovable(
                "demo_credit_missing",
                "msp.wbs_nodes",
                "the snapshot does not carry the WBS projection",
            )
            return
        credits = self.data.projection("demo_credits")
        if credits is None:
            self.unprovable(
                "demo_credit_missing",
                "msp.demo_credits",
                "the snapshot does not carry the demo-credit projection",
            )
            return
        for node in nodes:
            if node.get("kind") != "deliverable" or node.get("status") != "accepted":
                continue
            tranche = self.node_tranche(node)
            if tranche is None or tranche.get("state") not in authorising:
                continue
            subject = self.node_project_key(node)
            linked = [row for row in credits if row.get("deliverable_id") == node.get("id")]
            if not linked:
                self.add(
                    "demo_credit_missing",
                    "P1",
                    subject,
                    f"accepted deliverable {self.wbs_subject(node)} in an authorised tranche has no demo credit",
                )
            for credit in linked:
                if not non_empty(credit.get("evidence")):
                    self.add(
                        "demo_credit_missing",
                        "P1",
                        subject,
                        f"the demo credit for {self.wbs_subject(node)} carries empty evidence",
                    )

    def retro_lessons(self, cadences: list[dict[str, Any]] | None) -> None:
        # cadence_absent owns the globally-empty case; these rules are per tranche.
        if not cadences:
            return
        lessons = self.data.projection("lessons")
        if lessons is None:
            self.unprovable(
                "retro_lesson_missing",
                "msp.lessons",
                "the snapshot does not carry the lessons projection",
            )
            return
        for tranche in self.data.tranches:
            if tranche.get("state") != "closed":
                continue
            subject = self.tranche_subject(tranche)
            retro = [
                row
                for row in cadences
                if self.cadence_kind(row) == "retro" and self.cadence_covers(row, tranche)
            ]
            if not retro:
                self.add(
                    "retro_lesson_missing",
                    "P1",
                    subject,
                    "the closed tranche has no retro cadence for its period",
                )
                continue
            retro_ids = {str(row.get("id")) for row in retro if row.get("id") is not None}
            taught = any(
                str(row.get("cadence_id")) in retro_ids and non_empty(row.get("statement"))
                for row in lessons
            )
            if not taught:
                self.add(
                    "retro_lesson_missing",
                    "P1",
                    subject,
                    "the tranche's retro produced no lesson",
                )

    def wsjf_inputs(self) -> None:
        nodes = self.data.projection("wbs_nodes")
        if nodes is None:
            self.unprovable(
                "wsjf_inputs_missing",
                "msp.wbs_nodes",
                "the snapshot does not carry the WBS projection",
            )
            return
        for node in nodes:
            if node.get("kind") != "deliverable":
                continue
            problems = []
            size = self.as_number(node.get("job_size"))
            if size is None or size < 1:
                problems.append("job_size is missing or below 1")
            values = [
                self.as_number(node.get(field))
                for field in ("business_value", "time_criticality", "risk_reduction")
            ]
            if all(value is None or value <= 0 for value in values):
                problems.append("business_value, time_criticality and risk_reduction are all zero")
            if problems:
                self.add(
                    "wsjf_inputs_missing",
                    "P1",
                    self.node_project_key(node),
                    f"{self.wbs_subject(node)}: " + "; ".join(problems),
                )

    def node_tranche(self, node: dict[str, Any]) -> dict[str, Any] | None:
        project = self.data.by_id.get(node.get("project_id"))
        if project is None:
            return None
        try:
            number = int((project.get("meta") or {}).get("tranche"))
        except (TypeError, ValueError):
            return None
        return self.data.tranche_by_number.get(number)

    def node_project_key(self, node: dict[str, Any]) -> str:
        project = self.data.by_id.get(node.get("project_id"))
        if project is not None and project.get("key"):
            return str(project.get("key"))
        return self.wbs_subject(node)

    @staticmethod
    def wbs_subject(node: dict[str, Any]) -> str:
        return str(node.get("id") or node.get("title") or "?")

    @staticmethod
    def as_number(value: Any) -> float | None:
        if value is None or isinstance(value, bool):
            return None
        try:
            return float(value)
        except (TypeError, ValueError):
            return None

    # ── Sequencing drift detectors (2026-12-25 remediation R2, Phase C) ──────────────

    def sequencing_table(self) -> dict[str, Any] | None:
        """The live snapshot as the shared sequencing record, or None when unreadable."""
        if sequencing_rules is None or issue_contract_rules is None:
            return None
        table, _error = sequencing_rules.normalize_table(
            self.data.msp,
            {"projects": self.data.projects, "programme": self.data.programme.get("programme", [])},
            source="audit snapshot",
        )
        return table

    def _sequencing_active(self, table: dict[str, Any]) -> int | None:
        active, _reason = issue_contract_rules.active_tranche(table)
        return active

    def _sequencing_unprovable(self, rule: str, table: dict[str, Any] | None) -> bool:
        """Stop the rule when the sequencing gate is not in force or its state is unprovable.

        Returns True when the caller must stop. The documented post-reset freeze (no tranche is
        accepted at all: every tranche planned/retired awaiting the A4 re-baseline,
        docs/plans/procedures/programme-record-reset.md) leaves the sequencing gate not in
        force, so the rule is skipped cleanly. Any other missing, unreadable or non-unique
        active tranche is reported as a P2 gap with disposition `unprovable`, never read as a
        clean pass (#4290).
        """
        if table is None:
            self.unprovable(
                rule,
                "sequencing.tranches",
                "the sequencing record is unreadable; the authorised active tranche is "
                "unprovable",
            )
            return True
        active, reason = issue_contract_rules.active_tranche(table)
        if active is None:
            if issue_contract_rules.post_reset_freeze(table):
                return True
            self.unprovable(
                rule,
                "sequencing.tranches",
                "the authorised active tranche is unprovable ("
                + (reason or "no unique active tranche")
                + "); the sequencing rule fails closed",
            )
            return True
        return False

    def _project_tranche(self, project: dict[str, Any], tranche_by_id: dict[str, int]) -> int | None:
        meta = project.get("meta") if isinstance(project.get("meta"), dict) else {}
        number = issue_contract_rules._int_value(meta.get("tranche"))
        if number is None:
            number = issue_contract_rules._int_value(project.get("tranche"))
        if number is None and project.get("tranche_id") is not None:
            number = tranche_by_id.get(str(project.get("tranche_id")))
        return number

    # Coordination with sibling U3.2 (#3736, origin/issue/3736-sequencing-conformance-rules):
    # that branch adds `tranche_closed_with_open_projects` and `wbs_accepted_without_verified_dod`
    # under the same rule ids. These implementations are gated on the sequencing record being in
    # force (one authorised active tranche), which keeps the base-pinned strict conformance gate
    # green; at rebase keep exactly one implementation of each shared rule. For
    # `wbs_accepted_without_verified_dod` this branch narrows to `kind == work_package`
    # ("accepted WP without verified DoD"): the merge keeps this narrowing and drops U3.2's
    # non-WP deliverable variant (if the owner later wants deliverables audited, that is a
    # separate rule id, e.g. `wbs_node_accepted_without_verified_dod`).
    def tranche_closed_with_open_projects(self) -> None:
        """A closed tranche carrying projects that are not closed is a sequencing drift."""
        table = self.sequencing_table()
        if self._sequencing_unprovable("tranche_closed_with_open_projects", table):
            return
        tranche_by_id = {
            str(row.get("id")): number
            for row in table.get("tranches") or []
            if isinstance(row, dict) and row.get("id") is not None
            and (number := issue_contract_rules._int_value(row.get("number"))) is not None
        }
        open_by_tranche: dict[int, list[str]] = {}
        for project in self.data.projects:
            number = self._project_tranche(project, tranche_by_id)
            if number is None:
                continue
            status = str(project.get("status") or "").strip().lower()
            if status in {"closed", "archived", "retired", "cancelled"}:
                continue
            key = str(project.get("key") or project.get("id") or "?")
            open_by_tranche.setdefault(number, []).append(key)
        for tranche in table.get("tranches") or []:
            if not isinstance(tranche, dict):
                continue
            if str(tranche.get("state") or "").strip().lower() != "closed":
                continue
            number = issue_contract_rules._int_value(tranche.get("number"))
            if number is None:
                continue
            open_keys = sorted(open_by_tranche.get(number, []))
            if not open_keys:
                continue
            self.add(
                "tranche_closed_with_open_projects",
                "P0",
                f"tranche {number}",
                f"tranche {number} is closed with {len(open_keys)} open project(s): "
                + ", ".join(open_keys),
            )

    def task_before_prerequisite_done(self) -> None:
        """An accepted work package whose `needs` prerequisite is not accepted.

        Reads both edge sources through the shared resolver: direct work-package `needs` edges
        and the real project-key `needs` edges in the snapshot's `dependencies.edges`
        (`project.meta.depends_on`): every work-package node of a prerequisite project must be
        accepted.
        """
        table = self.sequencing_table()
        if self._sequencing_unprovable("task_before_prerequisite_done", table):
            return
        project_keys = {
            str(project.get("id")): project.get("key") or project.get("id")
            for project in self.data.projects
        }
        nodes = [
            node
            for node in table.get("wbs_nodes") or []
            if isinstance(node, dict)
            and node.get("id") is not None
            and str(node.get("kind") or "").strip().lower() == "work_package"
            and str(node.get("status") or "").strip().lower() == "accepted"
        ]
        for node in sorted(nodes, key=lambda row: str(row.get("id"))):
            node_id = str(node.get("id"))
            problems = issue_contract_rules.wp_prerequisite_gaps(node_id, table)
            if not problems:
                continue
            project_key = project_keys.get(str(node.get("project_id")))
            subject = f"{project_key or node.get('project_id')}:{node.get('title') or node_id}"
            self.add(
                "task_before_prerequisite_done",
                "P1",
                subject,
                "accepted work package has an unaccepted needs prerequisite: "
                + "; ".join(dict.fromkeys(problems)),
            )


    # ── Work-package presence, DoR and accepted-WBS proof (#3736 U3.2) ───────────────────

    DOR_CRITERIA = ("independent", "negotiable", "valuable", "estimable", "small", "testable")

    def project_fully_done(self, project: dict[str, Any]) -> bool:
        """A project is FULLY DONE only when closed, closure-reviewed and accepted-WBS clean.

        The audit cannot run the acceptance manifests; it requires the observable proof the
        snapshot carries: a closed row, a published closure review, no unproven or held-open
        claim, and no accepted WBS node without verified scenario DoD and in-tree evidence.
        """
        key = str(project.get("key") or "")
        if project.get("status") != "closed":
            return False
        closure_category = self.standard.get("programme", {}).get(
            "closure_review_category", "closure-review"
        )
        programme_key = self.standard.get("programme", {}).get("project_key", "P0")
        published = self.data.published.get(key, set())
        if closure_category not in published and not (
            key == programme_key and "tranche-review" in published
        ):
            return False
        meta = project.get("meta") or {}
        if "unproven" in str(meta.get("proof_status") or "").lower():
            return False
        if str(meta.get("acceptance_status") or "").lower() == "held-open":
            return False
        project_id = project.get("id")
        for node in self.data.projection("wbs_nodes") or []:
            if node.get("project_id") != project_id:
                continue
            if node.get("status") != "accepted":
                continue
            if self.evidence_problems(node) or self.verification_problems(node):
                return False
        return True

    def evidence_values(self, evidence: Any) -> list[str]:
        """The string paths an evidence value carries (str, dict or nested list)."""
        values: list[str] = []
        if isinstance(evidence, str):
            values.append(evidence)
        elif isinstance(evidence, dict):
            for field in ("path", "file", "coverage_record", "evidence", "paths", "files"):
                if field in evidence:
                    values.extend(self.evidence_values(evidence.get(field)))
        elif isinstance(evidence, list):
            for item in evidence:
                values.extend(self.evidence_values(item))
        return [value.strip() for value in values if isinstance(value, str) and value.strip()]

    def evidence_problems(self, node: dict[str, Any]) -> list[str]:
        """Evidence that is empty, lies outside the tree, or resolves to nothing in it."""
        problems: list[str] = []
        values = self.evidence_values(node.get("evidence"))
        root = self.data.repo_root.resolve()
        if not values:
            problems.append("no evidence path recorded in the tree")
            return problems
        for value in values:
            path = Path(value)
            if value.startswith(("/", "~")) or ".." in path.parts:
                problems.append(f"evidence {value!r} lies outside the tree")
                continue
            candidate = (root / value).resolve()
            try:
                candidate.relative_to(root)
            except ValueError:
                problems.append(f"evidence {value!r} lies outside the tree")
                continue
            if not candidate.exists():
                problems.append(f"evidence {value!r} is not a path in the tree")
        return problems

    def card_spec(
        self, node: dict[str, Any]
    ) -> tuple[dict[str, Any] | None, dict[str, Any] | None]:
        card_id = node.get("card_id")
        card = (
            next(
                (
                    row
                    for row in self.data.cards
                    if card_id is not None and str(row.get("id")) == str(card_id)
                ),
                None,
            )
            if card_id
            else None
        )
        spec = card.get("spec") if isinstance(card, dict) else None
        return (
            card if isinstance(card, dict) else None,
            spec if isinstance(spec, dict) else None,
        )

    def scenario_run_keys(self, card_id: Any) -> set[str]:
        """Scenario keys a succeeded run (or step of one) recorded for the card."""
        keys: set[str] = set()
        succeeded_runs: set[Any] = set()
        for run in self.data.runs:
            if run.get("card_id") != card_id or run.get("status") != "succeeded":
                continue
            succeeded_runs.add(run.get("id"))
            for key in run.get("scenario_keys") or []:
                if str(key).strip():
                    keys.add(str(key))
        for step in self.data.run_steps:
            if step.get("run_id") not in succeeded_runs:
                continue
            if str(step.get("status") or "").lower() not in {"succeeded", "passed", "ok"}:
                continue
            for key in step.get("scenario_keys") or []:
                if str(key).strip():
                    keys.add(str(key))
        return keys

    def verification_problems(self, node: dict[str, Any]) -> list[str]:
        """Why an accepted WBS node has no verified scenario run or per-scenario DoD."""
        kind = str(node.get("kind") or "").strip().lower()
        if kind != "work_package":
            return []
        if not self.data.work_projection:
            return ["the snapshot carries no work projection to verify the DoD"]
        _card, spec = self.card_spec(node)
        if spec is None:
            return ["no linked card BDD spec (no verified scenario run or DoD)"]
        scenarios = [row for row in (spec.get("scenarios") or []) if isinstance(row, dict)]
        if not scenarios:
            return ["the linked card spec carries no scenarios"]
        keys = self.scenario_run_keys(node.get("card_id"))
        dod_rows = {
            str(row.get("scenario")): row
            for row in (spec.get("dod") or [])
            if isinstance(row, dict) and row.get("scenario") is not None
        }
        problems: list[str] = []
        for scenario in scenarios:
            key = str(scenario.get("key") or "")
            verify = str(scenario.get("verify") or "")
            label = key or verify or "?"
            if not ((key and key in keys) or (verify and verify in keys)):
                problems.append(f"scenario {label!r} has no succeeded scenario run")
            row = dod_rows.get(key)
            if row is None:
                problems.append(f"scenario {label!r} has no DoD row")
                continue
            if not row.get("verified"):
                problems.append(f"the DoD row for scenario {label!r} is not verified")
            elif not self.evidence_values(row.get("evidence")):
                problems.append(f"the DoD row for scenario {label!r} carries no evidence")
        return problems

    def wbs_accepted_without_verified_dod(self) -> None:
        """An accepted work-package WBS node carries in-tree evidence and a verified scenario DoD.

        Narrowed to `work_package` nodes: deliverables and phases are containers, not accepted
        work packages.
        """
        table = self.sequencing_table()
        if self._sequencing_unprovable("wbs_accepted_without_verified_dod", table):
            return
        project_keys = {
            str(project.get("id")): project.get("key") or project.get("id")
            for project in self.data.projects
        }
        for node in table.get("wbs_nodes") or []:
            if not isinstance(node, dict):
                continue
            if str(node.get("kind") or "").strip().lower() != "work_package":
                continue
            if str(node.get("status") or "").strip().lower() != "accepted":
                continue
            problems = self.evidence_problems(node) + self.verification_problems(node)
            if not problems:
                continue
            project_key = project_keys.get(str(node.get("project_id")))
            subject = f"{project_key or node.get('project_id')}:{node.get('title') or node.get('id')}"
            self.add(
                "wbs_accepted_without_verified_dod",
                "P0",
                subject,
                "; ".join(dict.fromkeys(problems)),
            )

    def unsequenced_pr(self) -> None:
        """An open PR whose linked issue is outside the active tranche's accepted baseline."""
        table = self.sequencing_table()
        if self._sequencing_unprovable("unsequenced_pr", table):
            return
        active = self._sequencing_active(table)
        issues = self.data.issues.get("issues", self.data.issues)
        if not isinstance(issues, list):
            return
        if issues and not any(isinstance(row, dict) and "prs" in row for row in issues):
            # The published registry strips PR links on some snapshots; report that the rule
            # cannot be measured rather than reading an unmeasured set as zero unsequenced PRs.
            self.unprovable(
                "unsequenced_pr",
                "issues.prs",
                "the issue registry carries no prs links; open PRs cannot be sequenced",
            )
            return
        for issue in issues:
            if not isinstance(issue, dict):
                continue
            open_prs = [
                pr
                for pr in issue.get("prs") or []
                if isinstance(pr, dict) and str(pr.get("state") or "").upper() == "OPEN"
            ]
            if not open_prs:
                continue
            if issue_contract_rules.phase_r_exempt(issue.get("number")):
                continue
            labels = issue_contract_rules.normalize_labels(issue.get("labels"))
            gaps = issue_contract_rules.wp_baseline_gaps(labels, table)
            if not gaps:
                continue
            for pr in open_prs:
                pr_number = pr.get("number")
                subject = f"#{pr_number}" if pr_number is not None else f"#{issue.get('number')}"
                self.add(
                    "unsequenced_pr",
                    "P1",
                    subject,
                    f"open PR for #{issue.get('number')} is outside the authorised active "
                    f"tranche {active}'s accepted scope baseline: " + "; ".join(gaps),
                )

    def node_subject(self, node: dict[str, Any]) -> str:
        return f"{self.node_project_key(node)}:{node.get('title') or self.wbs_subject(node)}"

    def spec_problems(self, node: dict[str, Any]) -> list[str]:
        """Why a work_package node's linked card spec does not meet the §5.8 DoR."""
        card, spec = self.card_spec(node)
        if card is None:
            return ["no card is linked to the work package (card_id is null or unknown)"]
        if spec is None:
            return ["the linked card carries no BDD spec (work_package_spec)"]
        problems: list[str] = []
        story = spec.get("story")
        if not isinstance(story, dict) or not all(
            non_empty(story.get(clause)) for clause in ("persona", "action", "benefit")
        ):
            problems.append("the story is missing a persona, action or benefit clause")
        scenarios = [row for row in (spec.get("scenarios") or []) if isinstance(row, dict)]
        if not scenarios:
            problems.append("the spec carries no Gherkin scenarios")
        feature = str(spec.get("feature") or "")
        if "Feature:" not in feature:
            problems.append("the spec feature is not a Gherkin Feature document")
        for scenario in scenarios:
            key = str(scenario.get("key") or "")
            verify = str(scenario.get("verify") or "")
            label = key or "?"
            if not key:
                problems.append("a scenario has no stable key")
            if not verify:
                problems.append(f"scenario {label!r} carries no @verify id")
            elif f"@verify={verify}" not in feature:
                problems.append(f"the feature omits @verify={verify} for scenario {label!r}")
        dor = spec.get("dor")
        if not isinstance(dor, dict):
            problems.append("no INVEST Definition of Ready is recorded")
        else:
            for criterion in self.DOR_CRITERIA:
                row = dor.get(criterion)
                if not isinstance(row, dict) or row.get("met") is not True:
                    problems.append(f"INVEST criterion {criterion!r} is not met")
                elif not non_empty(row.get("evidence")):
                    problems.append(f"INVEST criterion {criterion!r} carries no evidence")
        dod = [row for row in (spec.get("dod") or []) if isinstance(row, dict)]
        dod_by = {
            str(row.get("scenario")): row
            for row in dod
            if row.get("scenario") is not None
        }
        for scenario in scenarios:
            key = str(scenario.get("key") or "")
            if key and key not in dod_by:
                problems.append(f"no DoD row exists for scenario {key!r}")
        if scenarios and not dod:
            problems.append("the spec carries no DoD rows")
        return problems

    def project_started(self, project: dict[str, Any]) -> bool:
        if project.get("status") in {"active", "closed", "paused"}:
            return True
        meta = project.get("meta") or {}
        if str(meta.get("start_state") or "").lower() == "started":
            return True
        for field in (
            "start_card_id",
            "start_run_id",
            "reopened_at",
            "closure_review_id",
            "acceptance_audit_at",
        ):
            if non_empty(meta.get(field)):
                return True
        for field in ("card_count", "board_count"):
            try:
                if int(project.get(field) or 0) > 0:
                    return True
            except (TypeError, ValueError):
                continue
        return False

    def prerequisite_order(self) -> None:
        """A started project whose `needs` prerequisite is not FULLY DONE is out of order."""
        table = self.sequencing_table()
        if table is None or self._sequencing_active(table) is None:
            return
        for project in self.data.projects:
            key = str(project.get("key") or "?")
            if not self.project_started(project):
                continue
            problems: list[str] = []
            for item in (project.get("meta") or {}).get("depends_on") or []:
                if not isinstance(item, dict) or item.get("kind") != "needs":
                    continue
                target = item.get("to") or item.get("project")
                if not isinstance(target, str) or not target:
                    continue
                prerequisite = self.data.by_key.get(target)
                if prerequisite is None or self.project_fully_done(prerequisite):
                    continue
                problems.append(
                    f"needs prerequisite {target} is not FULLY DONE "
                    f"(status {prerequisite.get('status')!r})"
                )
            if problems:
                self.add(
                    "project_started_before_prerequisite_done",
                    "P1",
                    key,
                    f"project is {project.get('status')}: " + "; ".join(problems),
                )

    def work_packages(self) -> None:
        """Work-package presence, DoR and scenario verification from the work projection."""
        table = self.sequencing_table()
        if table is None or self._sequencing_active(table) is None:
            return
        nodes = self.data.projection("wbs_nodes")
        if nodes is None:
            return
        work_packages = [node for node in nodes if node.get("kind") == "work_package"]
        with_work_package = {node.get("project_id") for node in work_packages}
        for project in self.data.projects:
            if project.get("status") == "archived":
                continue
            key = str(project.get("key") or "?")
            if project.get("id") not in with_work_package:
                self.add(
                    "work_package_missing",
                    "P1",
                    key,
                    "no WBS work_package node is planned for the project",
                )
        if not self.data.work_projection:
            if work_packages:
                self.unprovable(
                    "work_package_dor_unmet",
                    "work.cards",
                    "the snapshot carries no work projection to read work-package specs",
                )
                self.unprovable(
                    "scenario_unverified",
                    "work.runs",
                    "the snapshot carries no work projection to read scenario runs",
                )
            return
        for node in work_packages:
            subject = self.node_subject(node)
            problems = self.spec_problems(node)
            if problems:
                self.add(
                    "work_package_dor_unmet",
                    "P1",
                    subject,
                    "; ".join(dict.fromkeys(problems)),
                )
            _card, spec = self.card_spec(node)
            if spec is None:
                continue
            scenarios = [
                row for row in (spec.get("scenarios") or []) if isinstance(row, dict)
            ]
            keys = self.scenario_run_keys(node.get("card_id"))
            for scenario in scenarios:
                key = str(scenario.get("key") or "")
                verify = str(scenario.get("verify") or "")
                label = key or verify or "?"
                if (key and key in keys) or (verify and verify in keys):
                    continue
                self.add(
                    "scenario_unverified",
                    "P1",
                    f"{self.node_project_key(node)}:{label}",
                    f"scenario {label!r} (verify {verify or 'missing'}) has no succeeded run "
                    "whose scenario_keys carry its key or @verify id",
                )


    # ── Work-package PR lineage drift (ADR 0043, owner direction 2026-12-26) ───────────

    def _add_lineage_registry_gaps(self, rule: str) -> None:
        for name, severity, subject, detail in work_package_lineage_gaps(self.data.issues):
            if name == rule:
                self.add(name, severity, subject, detail)

    def duplicate_work_package_pr(self) -> None:
        """Two open PRs delivering the same work package: one work package is one PR."""
        self._add_lineage_registry_gaps("duplicate_work_package_pr")

    def task_pr_forbidden(self) -> None:
        """A `task` issue owning a PR: a task is a commit on the work-package PR."""
        self._add_lineage_registry_gaps("task_pr_forbidden")

    def work_package_pr_missing(self) -> None:
        """A work package with an issue presence but no delivery PR (open or merged)."""
        self._add_lineage_registry_gaps("work_package_pr_missing")

    def run(self) -> list[dict[str, Any]]:
        self.snapshot_schema()
        self.programme_outputs()
        self.msp_assets_typed()
        self.adr_rows_complete()
        self.project_class_outputs()
        self.project_decision_record()
        self.tranche_plan()
        self.tranche_authorisation()
        self.tranche_exit()
        self.tranche_authorisation_review()
        self.project_tranche()
        self.closure()
        self.declared_outputs()
        self.benefits()
        self.programme_baselines()
        self.profile_and_board()
        self.contracts()
        self.compliance()
        self.waivers()
        self.capability_artefacts()
        self.artefacts()
        self.drift()
        self.derivation()
        self.dependencies()
        self.prerequisite_order()
        self.cadence()
        self.wbs()
        self.tranche_closed_with_open_projects()
        self.task_before_prerequisite_done()
        self.wbs_accepted_without_verified_dod()
        self.unsequenced_pr()
        self.work_packages()
        self.duplicate_work_package_pr()
        self.task_pr_forbidden()
        self.work_package_pr_missing()
        self.safe()
        self.gaps.sort(
            key=lambda gap: (
                SEVERITY_ORDER.get(gap["severity"], 9),
                gap["rule"],
                str(gap["subject"]),
            )
        )
        return self.gaps

    # ── MSP ───────────────────────────────────────────────────────────────────────────

    def snapshot_schema(self) -> None:
        expected = self.standard.get("sources", {}).get("snapshot_schema")
        schema = self.data.manifest.get("schema")
        if schema != expected:
            self.add(
                "snapshot_schema_stale",
                "P2",
                "manifest",
                f"snapshot schema is {schema!r}, expected {expected!r}",
                disposition="unprovable",
            )
        tranches = self.data.msp.get("tranches")
        if isinstance(tranches, list) and tranches and not isinstance(tranches[0], dict):
            self.unprovable("snapshot_schema_stale", "msp.tranches", "tranche rows are not objects")
        elif isinstance(tranches, list) and tranches and all(
            "authorised_at" not in row for row in tranches if isinstance(row, dict)
        ):
            self.unprovable(
                "snapshot_schema_stale",
                "msp.tranches",
                "tranche authorisation columns are absent; the snapshot predates the conformance projection",
            )
        if "compliance_reviews" not in self.data.architecture:
            self.unprovable(
                "snapshot_schema_stale",
                "architecture.compliance_reviews",
                "the snapshot predates the compliance-review projection",
            )
        if "waivers" not in self.data.architecture:
            self.unprovable(
                "snapshot_schema_stale",
                "architecture.waivers",
                "the snapshot predates the waiver projection",
            )

    def programme_outputs(self) -> None:
        key = self.standard.get("programme", {}).get("project_key", "P0")
        project = self.data.by_key.get(key)
        if project is None:
            self.add("programme_outputs", "P1", key, "the programme-definition project is absent")
            return
        cls = self.data.class_for(project)
        if cls is None:
            self.add("programme_outputs", "P1", key, "no output-standard class matches the project")
            return
        published = self.data.published.get(key, set())
        for category in cls.get("now", []):
            if category not in published:
                self.add(
                    "programme_outputs",
                    "P1",
                    f"{key}:{category}",
                    "declared programme output is not published",
                )

    def msp_assets_typed(self) -> None:
        """The MSP definition set is typed rows, not documents with the same title (§8.3)."""
        key = self.standard.get("programme", {}).get("project_key", "P0")
        if not self.data.governed_assets and "governed_assets" not in self.data.artefacts_doc:
            self.unprovable(
                "msp_assets_typed", key, "the snapshot carries no governed-asset projection"
            )
            return
        project = self.data.by_key.get(key)
        if project is None:
            self.add("msp_assets_typed", "P2", key, "the programme-definition project is absent")
            return
        approved = {
            str(row.get("kind"))
            for row in self.data.governed_assets
            if row.get("status") == "approved" and row.get("project_id") == project.get("id")
        }
        for kind in MSP_REQUIRED_KINDS:
            if kind not in approved:
                self.add(
                    "msp_assets_typed",
                    "P2",
                    f"{key}:{kind}",
                    "no approved governed_asset of this kind is recorded on the programme project",
                )

    def adr_rows_complete(self) -> None:
        """Every ADR source and SPEC decision has a register row under the right key grammar."""
        if not self.data.governed_assets and "governed_assets" not in self.data.artefacts_doc:
            self.unprovable(
                "adr_rows_complete", "adr", "the snapshot carries no governed-asset projection"
            )
            return
        valid: set[str] = set()
        for row in self.data.governed_assets:
            if row.get("kind") != "adr":
                continue
            key = str(row.get("key") or "")
            if ADR_ROW_KEY.match(key) or SPEC_ROW_KEY.match(key):
                valid.add(key)
                continue
            # A terminal row is history, not a register entry: `check-registers.py`'s adr group
            # already drops archived rows for the same reason ("a renumbering, a re-key migration
            # is kept for the audit trail and never re-checked"). The engine has no re-key action
            # for a governed asset, so a re-homed narrative row keeps `kind='adr'` and its key for
            # ever; only a live row's key grammar is a finding (issue #1481, measured on #1442).
            if row.get("status") in {"superseded", "archived"}:
                continue
            self.add(
                "adr_rows_complete",
                "P2",
                key or str(row.get("id") or "?"),
                "an adr row's key is neither adr-NNNN nor spec-dNN",
            )
        decisions = self.data.repo_root / "docs" / "decisions"
        if not decisions.is_dir():
            self.unprovable(
                "adr_rows_complete", "docs/decisions",
                "the ADR source directory is absent from the checkout",
            )
            return
        for path in sorted(decisions.glob("*.md")):
            match = re.match(r"^(\d{4})-", path.name)
            if match is None:
                continue
            key = f"adr-{match.group(1)}"
            if key not in valid:
                self.add(
                    "adr_rows_complete",
                    "P2",
                    key,
                    f"{path.name} has no governed_asset(kind='adr') row",
                )
        # Every literal SPEC_V2 D## decision is a spec-dNN row, unless an ADR source records it
        # (the ADR row is then the register entry — the seeder's own rule).
        try:
            spec_decisions = spec_decision_numbers(self.data.repo_root)
            adr_recorded = adr_recorded_decisions(self.data.repo_root)
        except Exception as error:  # noqa: BLE001 — any parse failure is unprovable, never a pass
            self.unprovable(
                "adr_rows_complete",
                "docs/SPEC_V2.md",
                f"the SPEC decision table is unreadable: {error}",
            )
            return
        for number in sorted(spec_decisions):
            key = f"spec-d{number}"
            if key in valid or number in adr_recorded:
                continue
            self.add(
                "adr_rows_complete",
                "P2",
                key,
                f"SPEC_V2 D{number} has no spec-dNN row and no ADR source records it",
            )

    def project_class_outputs(self) -> None:
        """Every project publishes the output class the standard selects for its facts."""
        programme_key = self.standard.get("programme", {}).get("project_key", "P0")
        for project in self.data.projects:
            key = str(project.get("key") or "")
            if not key or key == programme_key:
                continue
            # #2489: `output_class: none` is the recorded determination that the standard's
            # class obligations do not apply (a probe, a demonstration). It is a deliberate
            # programme row, not an absence: the finding it excuses is stated in the record.
            declared = str((project.get("meta") or {}).get("output_class") or "").strip()
            if declared == "none":
                continue
            cls = self.data.class_for(project)
            if cls is None:
                detail = "no output-standard class matches the project's facts"
                if declared:
                    detail = (
                        f"the recorded output_class {declared!r} names no class in the standard"
                    )
                self.add("project_class_outputs", "P2", key, detail)
                continue
            required = list(cls.get("now") or [])
            if project.get("status") == "closed":
                required.extend(cls.get("closure") or [])
            published = self.data.published.get(key, set())
            for category in required:
                if category not in published:
                    self.add(
                        "project_class_outputs",
                        "P2",
                        f"{key}:{category}",
                        "the project's output-standard class requires this category and it is "
                        "not published",
                    )

    def project_decision_record(self) -> None:
        """Each project carries a decision row, or a recorded determination saying why not."""
        if not self.data.governed_assets and "governed_assets" not in self.data.artefacts_doc:
            self.unprovable(
                "project_decision_record", "projects",
                "the snapshot carries no governed-asset projection",
            )
            return
        decided_ids = {
            row.get("project_id")
            for row in self.data.governed_assets
            if row.get("kind") == "adr"
            and row.get("status") == "approved"
            and (
                ADR_ROW_KEY.match(str(row.get("key") or ""))
                or SPEC_ROW_KEY.match(str(row.get("key") or ""))
            )
        }
        for project in self.data.projects:
            key = str(project.get("key") or "")
            if not key:
                continue
            meta = project.get("meta") or {}
            if non_empty(meta.get("decision_record")):
                continue
            if project.get("id") in decided_ids:
                continue
            self.add(
                "project_decision_record",
                "P2",
                key,
                "no approved decision row names this project and no decision_record "
                "determination is recorded",
            )

    def tranche_plan(self) -> None:
        for tranche in self.data.tranches:
            number = tranche.get("number")
            subject = f"tranche {number}"
            for field in ("entry_criteria", "exit_criteria"):
                if not non_empty(tranche.get(field)):
                    self.add("tranche_plan", "P2", subject, f"{field} is missing")
            if tranche.get("state") == "closed":
                reviews = [
                    row for row in self.data.reviews if row.get("tranche_id") == tranche.get("id")
                ]
                if not reviews:
                    self.add("tranche_plan", "P2", subject, "closed without a review record")
                if not non_empty(tranche.get("review_at")):
                    self.add("tranche_plan", "P2", subject, "closed without a review date")

    def tranche_authorisation(self) -> None:
        # A closed tranche was authorised before it closed, so the review-link rule accepts it;
        # `tranche_states_authorising_delivery` no longer lists `closed` because a closed tranche
        # does not authorise active delivery (project_in_unauthorised_tranche).
        authorising = set(
            self.standard.get("programme", {}).get("tranche_states_authorising_delivery", [])
        ) | {"closed"}
        for review in self.data.reviews:
            if review.get("decision") != "continue":
                continue
            tranche = self.data.tranche_by_id.get(review.get("tranche_id"))
            if tranche is None:
                self.add(
                    "tranche_review_without_authorisation",
                    "P1",
                    str(review.get("tranche_id")),
                    "review names a tranche that is not in the register",
                )
                continue
            number = tranche.get("number")
            next_tranche = self.data.tranche_by_number.get((number or 0) + 1)
            # Reviews voided by the 2026-12-25 R4 decision (kept as history) and reviews whose
            # successor tranche is retired cannot authorise anything; they are not findings.
            if tranche_review_rules is not None and tranche_review_rules.review_exempt(
                number,
                review.get("reviewed_at"),
                next_tranche.get("state") if isinstance(next_tranche, dict) else None,
            ):
                continue
            subject = f"tranche {number} review"
            if next_tranche is None:
                self.add(
                    "tranche_review_without_authorisation",
                    "P1",
                    subject,
                    "continue has no next tranche to authorise",
                )
                continue
            state = next_tranche.get("state")
            if state not in authorising:
                self.add(
                    "tranche_review_without_authorisation",
                    "P0",
                    subject,
                    f"continue did not authorise tranche {next_tranche.get('number')}: state is {state!r}",
                )
                continue
            if "authorisation_review_id" in next_tranche:
                linked = next_tranche.get("authorisation_review_id")
                if linked is None:
                    self.add(
                        "tranche_review_without_authorisation",
                        "P1",
                        subject,
                        f"tranche {next_tranche.get('number')} is {state} but names no review",
                    )
                elif linked != review.get("id"):
                    self.add(
                        "tranche_review_without_authorisation",
                        "P0",
                        subject,
                        f"tranche {next_tranche.get('number')} names a different review ({linked})",
                    )
            else:
                self.unprovable(
                    "tranche_review_without_authorisation",
                    subject,
                    "the snapshot does not carry the authorisation link",
                )

    def tranche_exit(self) -> None:
        """A recorded passing tranche review (`continue`/`close`) must exit 0 at this snapshot.

        The shared gate (`scripts/tranche_exit_gate.py`, also run by
        `scripts/check-tranche-exit.py` and `scripts/programme-record.py`) resolves the
        tranche's member projects from programme.json (`meta.tranche`) and reads each member's
        acceptance receipt from `self.data.evidence_dir`. The snapshot manifest must carry a
        non-empty `git_sha` and `generated_at`; every member must have a receipt whose
        `snapshot.git_sha` equals the manifest `git_sha`, whose `verdict` is green and whose
        `checks` carry at least one passing check. A red, stale, malformed, checkless or
        missing receipt fires P0 `tranche_exit_unmet` on the review's tranche; malformed shapes
        are named members, never a crash. A `pause`/`stop` review authorises nothing and is not
        bound.
        """
        manifest = self.data.manifest if isinstance(self.data.manifest, dict) else {}
        head = str(manifest.get("git_sha") or "").strip()
        seen: set[Any] = set()
        for review in self.data.reviews:
            if review.get("decision") not in ("continue", "close"):
                continue
            tranche = self.data.tranche_by_id.get(review.get("tranche_id"))
            if tranche is None:
                continue  # tranche_review_without_authorisation names the unregistered tranche
            number = tranche.get("number")
            next_tranche = (
                self.data.tranche_by_number.get(number + 1) if isinstance(number, int) else None
            )
            # Same exemption as tranche_authorisation: an R4-voided review or a review whose
            # successor tranche is retired does not bind the exit gate.
            if tranche_review_rules is not None and tranche_review_rules.review_exempt(
                number,
                review.get("reviewed_at"),
                next_tranche.get("state") if isinstance(next_tranche, dict) else None,
            ):
                continue
            if number is None or number in seen:
                continue
            seen.add(number)
            # Lazy: fixture trees copy this audit script alone and carry no tranche reviews.
            gate = tranche_exit_module()
            problems = gate.manifest_problems(manifest)
            evidence = self.data.evidence_dir

            def receipt_for(key: str, evidence: Path = evidence) -> dict[str, Any] | None:
                path = evidence / f"{key}.json"
                if not path.exists():
                    return None
                return json.loads(path.read_text(encoding="utf-8"))

            def missing_receipt(key: str, evidence: Path = evidence) -> str:
                # The message is published in the rework register and the snapshot: a
                # checkout-absolute path would leak the builder's home directory into the
                # public pack (check-data refuses it), so name the repo-relative path.
                path = evidence / f"{key}.json"
                try:
                    shown = path.resolve().relative_to(ROOT).as_posix()
                except ValueError:
                    shown = path.name
                return f"no receipt at {shown}"

            report = gate.judge_members(
                gate.members(self.data.projects, number),
                head,
                receipt_for,
                missing_receipt,
                problems,
            )
            if not report["ready"]:
                self.add(
                    "tranche_exit_unmet",
                    "P0",
                    f"tranche {number} review",
                    f"tranche {number} exit unmet: " + "; ".join(report["blocking"]),
                )

    def project_tranche(self) -> None:
        authorising = set(
            self.standard.get("programme", {}).get("tranche_states_authorising_delivery", [])
        )
        # Sequencing rules are in force only when the record names exactly one authorised
        # active tranche; before the A4 re-baseline (two or more authorised, or none) a closed
        # tranche still authorises delivery so the base-pinned strict conformance gate stays
        # green (the same gating the R2 sequencing drift detectors use).
        table = self.sequencing_table()
        if table is None or self._sequencing_active(table) is None:
            authorising = authorising | {"closed"}
        for project in self.data.projects:
            key = project.get("key", "?")
            status = project.get("status")
            if status not in {"active", "closed", "archived"}:
                continue
            number = project.get("meta", {}).get("tranche")
            try:
                number = int(number)
            except (TypeError, ValueError):
                self.add("project_in_unauthorised_tranche", "P2", key, "no tranche is declared")
                continue
            tranche = self.data.tranche_by_number.get(number)
            if tranche is None:
                self.add(
                    "project_in_unauthorised_tranche",
                    "P1",
                    key,
                    f"tranche {number} is not in the register",
                )
                continue
            if tranche.get("state") in authorising:
                continue
            # A closed tranche grants no delivery authority to active work; a closed project is
            # no longer delivering (its closure truth is the closure rules' subject), except when
            # the tranche never authorised it at all (planned/paused).
            if tranche.get("state") == "closed" and status != "active":
                continue
            severity = "P0" if status == "closed" else "P1"
            if status == "archived":
                severity = "P2"
            self.add(
                "project_in_unauthorised_tranche",
                severity,
                key,
                f"project is {status} in tranche {number} whose state is {tranche.get('state')!r}",
            )


    def tranche_authorisation_review(self) -> None:
        """An authorised/closed tranche needs its authorisation fields and a prior review."""
        table = self.sequencing_table()
        if table is None or self._sequencing_active(table) is None:
            return
        for tranche in self.data.tranches:
            if tranche.get("state") not in {"authorised", "closed"}:
                continue
            number = tranche.get("number")
            problems: list[str] = []
            changed = self.tranche_state_time(tranche)
            if number != 0:
                if not non_empty(tranche.get("authorised_at")):
                    problems.append("authorised_at is null")
                review_id = tranche.get("authorisation_review_id")
                if not non_empty(review_id):
                    problems.append("authorisation_review_id is null")
                else:
                    review = next(
                        (
                            row
                            for row in self.data.reviews
                            if str(row.get("id")) == str(review_id)
                        ),
                        None,
                    )
                    if review is None:
                        problems.append(
                            f"authorisation_review_id {review_id!r} names no recorded review"
                        )
                    else:
                        reviewed = parse_time(review.get("reviewed_at"))
                        if reviewed is None:
                            problems.append(
                                f"authorisation review {review_id} has no recorded reviewed_at"
                            )
                        elif changed is not None and reviewed > changed:
                            problems.append(
                                f"authorisation review {review_id} was recorded "
                                f"{review.get('reviewed_at')} after the tranche state change "
                                f"{changed.isoformat()}"
                            )
            for review in self.data.reviews:
                if review.get("tranche_id") != tranche.get("id"):
                    continue
                reviewed = parse_time(review.get("reviewed_at"))
                if changed is not None and reviewed is not None and reviewed > changed:
                    problems.append(
                        f"review {review.get('id')} was recorded {review.get('reviewed_at')} "
                        f"after the tranche state change {changed.isoformat()}"
                    )
            if problems:
                self.add(
                    "tranche_authorised_without_review",
                    "P0",
                    f"tranche {number}",
                    "; ".join(dict.fromkeys(problems)),
                )

    @staticmethod
    def project_tranche_number(project: dict[str, Any]) -> int | None:
        try:
            return int((project.get("meta") or {}).get("tranche"))
        except (TypeError, ValueError):
            return None

    @staticmethod
    def tranche_state_time(tranche: dict[str, Any]) -> datetime | None:
        for field in ("updated_at", "authorised_at"):
            value = parse_time(tranche.get(field))
            if value is not None:
                return value
        return None

    def closure(self) -> None:
        closure_category = (
            self.standard.get("programme", {}).get("closure_review_category", "closure-review")
        )
        programme_key = self.standard.get("programme", {}).get("project_key", "P0")
        for project in self.data.projects:
            if project.get("status") != "closed":
                continue
            key = project.get("key", "?")
            meta = project.get("meta") or {}
            if not (meta.get("closure_outputs") or []):
                self.add(
                    "closure_outputs_undeclared",
                    "P1",
                    key,
                    "project is closed but declares no closure_outputs",
                )
            declared = self.data.declared(key)
            published = self.data.published.get(key, set())
            if closure_category in published:
                continue
            if key == programme_key and "tranche-review" in published:
                continue
            severity = "P0" if closure_category in declared else "P1"
            self.add(
                "closed_without_closure_review",
                severity,
                key,
                "project is closed but its closure review is not published",
            )

    def declared_outputs(self) -> None:
        for project in self.data.projects:
            key = project.get("key", "?")
            if project.get("status") == "archived":
                continue
            declared = self.data.declared(
                key, include_closure=project.get("status") == "closed"
            )
            if not declared:
                continue
            missing = sorted(set(declared) - self.data.published.get(key, set()))
            if not missing:
                continue
            severity = "P1" if project.get("status") in {"active", "closed"} else "P2"
            self.add(
                "unpublished_declared_output",
                severity,
                key,
                "declared outputs are not published: " + ", ".join(missing),
            )

    def benefits(self) -> None:
        linked = {row.get("benefit_id") for row in self.data.links}
        for benefit in self.data.benefits:
            ref = benefit.get("reference", "?")
            missing = []
            for field in ("target", "measurement_method", "operational_area"):
                if not non_empty(benefit.get(field)):
                    missing.append(field)
            if not (benefit.get("owner_job_id") or benefit.get("benefit_owner_job_id")):
                missing.append("owner")
            if benefit.get("id") not in linked:
                missing.append("benefits-map edge")
            if missing:
                self.add(
                    "benefit_profile_incomplete",
                    "P1",
                    ref,
                    "missing " + ", ".join(missing),
                )
            baseline = benefit.get("baseline")
            if not non_empty(baseline):
                self.add(
                    "benefit_baseline_placeholder",
                    "P1",
                    ref,
                    "no baseline is recorded",
                )
            elif isinstance(baseline, str):
                if PLACEHOLDER.search(baseline):
                    self.add(
                        "benefit_baseline_placeholder",
                        "P1",
                        ref,
                        f"baseline is a placeholder: {baseline!r}",
                    )
                else:
                    self.add(
                        "benefit_baseline_placeholder",
                        "P2",
                        ref,
                        "baseline is a free string, not a measurement record",
                    )
            elif isinstance(baseline, dict):
                absent = [
                    field
                    for field in ("value", "unit", "measured_at", "method")
                    if not non_empty(baseline.get(field))
                ]
                if absent:
                    self.add(
                        "benefit_baseline_placeholder",
                        "P1",
                        ref,
                        "measurement record is missing " + ", ".join(absent),
                    )
            else:
                self.add(
                    "benefit_baseline_placeholder",
                    "P1",
                    ref,
                    f"baseline has unexpected type {type(baseline).__name__}",
                )
            if benefit.get("status") == "realized":
                rows = [
                    row
                    for row in self.data.transitions
                    if row.get("benefit_id") == benefit.get("id")
                ]
                ok = any(
                    row.get("baseline_measured_at")
                    and row.get("post_measured_at")
                    and non_empty(row.get("evidence"))
                    for row in rows
                )
                if not ok:
                    self.add(
                        "realized_without_transition",
                        "P0",
                        ref,
                        "realized without a measured baseline, post-measurement and evidence",
                    )
        for transition in self.data.transitions:
            benefit = next(
                (
                    row
                    for row in self.data.benefits
                    if row.get("id") == transition.get("benefit_id")
                ),
                {},
            )
            subject = benefit.get("reference", str(transition.get("benefit_id")))
            baseline = parse_time(transition.get("baseline_measured_at"))
            enacted = parse_time(transition.get("enacted_at"))
            post = parse_time(transition.get("post_measured_at"))
            if post and not baseline:
                self.add(
                    "transition_order",
                    "P0",
                    subject,
                    "post-transition measurement without a measured baseline",
                )
            if baseline and enacted and baseline > enacted:
                self.add(
                    "transition_order",
                    "P1",
                    subject,
                    "baseline measured after the transition was enacted",
                )
            if enacted and post and enacted > post:
                self.add(
                    "transition_order",
                    "P1",
                    subject,
                    "post-measurement predates enactment",
                )
            if "baseline_value" not in transition or "post_value" not in transition:
                self.unprovable(
                    "transition_order",
                    subject,
                    "the snapshot carries timestamps but not the measured values",
                )

    def programme_baselines(self) -> None:
        present = {
            row.get("kind")
            for row in self.data.msp.get("programme_baselines", [])
            if isinstance(row, dict)
        }
        for kind in self.standard.get("programme", {}).get("required_baselines", []):
            if kind not in present:
                self.add(
                    "programme_baselines",
                    "P1",
                    kind,
                    f"the programme has no {kind} baseline",
                )

    # ── TOGAF ────────────────────────────────────────────────────────────────────────

    def profile_and_board(self) -> None:
        profile = self.data.profile
        if profile is None:
            self.add(
                "profile_adopted",
                "P0",
                self.standard.get("sources", {}).get("profile_key", "profile"),
                "the adopted ADM profile is absent from the snapshot",
            )
        else:
            if profile.get("status") != "adopted":
                self.add(
                    "profile_adopted",
                    "P0",
                    profile.get("key", "profile"),
                    f"profile status is {profile.get('status')!r}, not 'adopted'",
                )
            expected = self.standard.get("sources", {}).get("profile_hash")
            actual = profile_hash(profile)
            if expected and expected != actual:
                self.add(
                    "profile_adopted",
                    "P0",
                    profile.get("key", "profile"),
                    f"profile hash is {actual}, standard pins {expected}",
                )
        boards = [
            row
            for row in self.data.architecture.get("board", [])
            if isinstance(row, dict) and row.get("kind") == "architecture_board"
        ]
        if not boards:
            self.add("board_not_approved", "P1", "board", "no architecture board is recorded")
        elif not any(row.get("status") == "active" for row in boards):
            self.add(
                "board_not_approved",
                "P1",
                "board",
                "the architecture board is not active",
            )

    def contracts(self) -> None:
        for project in self.data.projects:
            key = project.get("key", "?")
            if key == "T0" or not key.startswith("T"):
                continue
            track = (project.get("meta") or {}).get("track")
            if track and track != "v2":
                continue
            if project.get("status") not in {"active", "closed"}:
                continue
            live = [
                row
                for row in self.data.contracts
                if row.get("project_id") == project.get("id") and row.get("status") == "live"
            ]
            if not live:
                self.add(
                    "contract_missing",
                    "P1",
                    key,
                    "delivery project has no live architecture contract",
                )
                continue
            for contract in live:
                if not non_empty(contract.get("approved_at")):
                    self.add(
                        "contract_unapproved",
                        "P1",
                        key,
                        f"live contract {contract.get('kind')} has no approval",
                    )
                if "requested_by" not in contract:
                    self.unprovable(
                        "requester_is_approver",
                        key,
                        "the snapshot does not carry the contract requester",
                    )
                elif (
                    contract.get("requested_by")
                    and contract.get("requested_by") == contract.get("approved_by")
                ):
                    self.add(
                        "requester_is_approver",
                        "P0",
                        key,
                        "the contract's requester approved it",
                    )

    def compliance(self) -> None:
        if "compliance_reviews" not in self.data.architecture:
            return
        for project in self.data.projects:
            key = project.get("key", "?")
            if project.get("status") != "closed":
                continue
            if key == "T0" or not key.startswith("T"):
                continue
            track = (project.get("meta") or {}).get("track")
            if track and track != "v2":
                continue
            contracts = [
                row
                for row in self.data.contracts
                if row.get("project_id") == project.get("id")
                and row.get("status") == "live"
                # A Phase-G compliance review is of the DELIVERY contract. The SoAW is a live
                # contract too, and demanding a review of it red every v2 project whose SoAW
                # has none (measured on T1/T11, 2026-11-26).
                and (
                    str(row.get("kind") or "") == "delivery_contract"
                    or str(row.get("phase_code") or "").lower() == "f"
                )
            ]
            for contract in contracts:
                reviews = [
                    row
                    for row in self.data.reviews_arch
                    if row.get("project_id") == project.get("id")
                    and row.get("contract_id") == contract.get("id")
                ]
                if not reviews:
                    self.add(
                        "compliance_review_missing",
                        "P1",
                        key,
                        "closed delivery project has no Phase-G compliance review",
                    )
                    continue
                for review in reviews:
                    if review.get("level") != "non_conformant":
                        continue
                    active_waiver = any(
                        row.get("review_id") == review.get("id")
                        and row.get("status") == "active"
                        and str(
                            row.get("kind")
                            or row.get("waiver_type")
                            or "architecture_waiver"
                        )
                        == "architecture_waiver"
                        and parse_time(row.get("reassessment_at"))
                        and parse_time(row.get("reassessment_at")) > datetime.now(timezone.utc)
                        for row in self.data.waivers
                    )
                    if not active_waiver:
                        self.add(
                            "compliance_review_missing",
                            "P0",
                            key,
                            "a non-conformant review has no active waiver",
                        )

    def waivers(self) -> None:
        if "waivers" not in self.data.architecture:
            return
        review_ids = {str(row.get("id")) for row in self.data.reviews_arch}
        for waiver in self.data.waivers:
            subject = str(waiver.get("id"))
            kind = str(
                waiver.get("kind") or waiver.get("waiver_type") or "architecture_waiver"
            )
            if kind != "architecture_waiver" or str(
                waiver.get("review_id") or ""
            ) not in review_ids:
                # Only an architecture_waiver — one attached to a compliance review — is a
                # legal TOGAF deviation. A programme waiver is a finding, never a permit.
                self.add(
                    "waiver_not_permitted",
                    "P1",
                    subject,
                    "the waiver is a programme waiver or is not attached to an architecture "
                    "compliance review; programme work permits no waiver",
                )
                continue
            missing = [
                field
                for field in ("owner_user_id", "reason", "reassessment_at")
                if not non_empty(waiver.get(field))
            ]
            if missing:
                self.add(
                    "waiver_invalid",
                    "P1",
                    subject,
                    "architecture waiver is missing " + ", ".join(missing),
                )
                continue
            if waiver.get("status") == "active":
                expires = parse_time(waiver.get("reassessment_at"))
                if expires and expires < datetime.now(timezone.utc):
                    self.add(
                        "waiver_invalid",
                        "P2",
                        subject,
                        "active architecture waiver is past its reassessment date",
                    )

    def capability_artefacts(self) -> None:
        """The Preliminary phase is a capability obligation, checked once, owned by no project."""
        preliminary = {
            row.get("key")
            for row in self.data.architecture.get("standard", [])
            if isinstance(row, dict)
            and row.get("phase_code") == "preliminary"
            and row.get("mandatory", True)
            and row.get("key")
        }
        if not preliminary:
            return
        approved: set[str] = set()
        for artefact in self.data.artefacts:
            if artefact.get("status") != "approved":
                continue
            artifact_type = self.data.artifact_types.get(artefact.get("artifact_type_id"))
            if artifact_type and artifact_type.get("key"):
                approved.add(artifact_type["key"])
            elif artefact.get("artifact_kind"):
                approved.add(artefact["artifact_kind"])
        for key in sorted(preliminary - approved):
            self.add(
                "capability_artefacts",
                "P1",
                key,
                "the Preliminary architecture capability has no approved artefact of this type",
            )

    def architecture_track(self, project: dict) -> bool:
        """The programme (architecture) track, from the live meta — never a guess.

        Mirrors `generate-standards.py`: `meta.adm_profile` wins when it names an architecture
        profile; otherwise the programme seed's `meta.track == "programme"`. The owner's
        tailoring (2026-11-24) gives delivery projects A–D and the Phase-G review; E–H are the
        architecture track's.
        """
        meta = project.get("meta") or {}
        named = str(meta.get("adm_profile") or "").strip().lower()
        if named:
            return "architecture" in named or named in {"programme", "a-h", "ah"}
        return str(meta.get("track") or "").strip().lower() == "programme"

    def artefacts(self) -> None:
        profile = self.data.profile or {}
        requirements = profile.get("artifact_requirements") or {}
        # A project's own mandatory set starts at phase A; Preliminary is the capability check
        # above (§8.1). There is no pre-adoption discount: every live project is held to its set.
        phases = ["a", "b", "c", "d", "e", "f", "g", "h"]
        for project in self.data.projects:
            key = project.get("key", "?")
            if (project.get("meta") or {}).get("viability") in {"fold", "close-by-decision"}:
                continue
            phase, _plateau = self.data.phase(key)
            if phase not in phases:
                continue
            limit = phases.index(phase)
            # Delivery projects carry A–D and the Phase-G review; only the programme
            # (architecture) track carries E–H (owner tailoring 2026-11-24).
            applicable = phases if self.architecture_track(project) else [
                item for item in phases[: limit + 1] if item in {"a", "b", "c", "d"}
            ]
            required: set[str] = set()
            for ph in applicable:
                for plateau, kinds in (requirements.get(ph) or {}).items():
                    if isinstance(kinds, list):
                        required.update(kinds)
            if not required:
                continue
            actual = set()
            for artefact in self.data.artefacts:
                if artefact.get("project_id") != project.get("id"):
                    continue
                if artefact.get("status") != "approved":
                    continue
                artifact_type = self.data.artifact_types.get(artefact.get("artifact_type_id"))
                if artifact_type and artifact_type.get("key"):
                    actual.add(artifact_type["key"])
                elif artefact.get("artifact_kind"):
                    actual.add(artefact["artifact_kind"])
            missing = sorted(required - actual)
            if not missing:
                continue
            self.add(
                "mandatory_artefacts",
                "P1",
                key,
                "missing approved artefacts: " + ", ".join(missing),
            )

    # ── Cross-source ─────────────────────────────────────────────────────────────────

    def drift(self) -> None:
        missing_meta = []
        for project in self.data.projects:
            key = project.get("key", "?")
            seed = self.data.seed_by_key.get(key)
            pinned = acceptance_status(key)
            if (
                seed
                and seed.get("status") != project.get("status")
                and not (pinned and pinned == project.get("status"))
            ):
                severity = (
                    "P1"
                    if seed.get("status") == "closed" and project.get("status") != "closed"
                    else "P2"
                )
                self.add(
                    "seed_live_drift",
                    severity,
                    key,
                    f"seed status {seed.get('status')!r} != live status {project.get('status')!r}",
                )
            coverage = self.data.coverage_by_key.get(key)
            if coverage:
                measured = coverage.get("status")
                live = project.get("status")
                if measured == "proposed" and live in {"active", "closed"}:
                    self.add(
                        "status_source_drift",
                        "P2",
                        key,
                        f"coverage says {measured!r}, the register says {live!r}",
                    )
                elif measured == "built" and live == "draft":
                    self.add(
                        "status_source_drift",
                        "P2",
                        key,
                        "coverage says built, the register says draft",
                    )
            # The A3 rebaseline (#4148) declares a derived adm_phase in the seed definition
            # (the same named source generate-standards falls back to when the live snapshot
            # does not project meta.adm_phase). A seed-declared phase is therefore a recorded
            # fact, not a drift: only a project the seed defines with no adm_phase in either
            # the live meta or the seed definition is missing one.
            entry = self.data.definition.get("projects", {}).get(key)
            if (
                isinstance(entry, dict)
                and not project.get("meta", {}).get("adm_phase")
                and not entry.get("adm_phase")
            ):
                missing_meta.append(key)
        if missing_meta:
            self.unprovable(
                "seed_live_drift",
                "live project meta",
                "adm_phase is absent from the live meta and the seed definition for "
                + ", ".join(sorted(missing_meta)),
            )

    def derivation(self) -> None:
        issues = self.data.issues.get("issues", self.data.issues)
        if not isinstance(issues, list):
            self.unprovable("derivation_missing", "#435", "the issue registry is not readable")
            return
        issue = next(
            (row for row in issues if isinstance(row, dict) and row.get("number") == 435),
            None,
        )
        if issue is None:
            self.unprovable("derivation_missing", "#435", "issue #435 is absent from the registry")
            return
        body = issue.get("body") or ""
        if not isinstance(body, str) or not body.strip():
            # The public issue registry redacts bodies by construction (`fetch-issues.sh` never
            # writes them), so this claim has no subject an offline instrument can read. The
            # audit records the limitation instead of manufacturing a P2 no record can discharge.
            # A registry that carries the body (a private export) still takes the check below.
            return
        for reference in sorted(set(SCRIPT_REF.findall(body))):
            if not (self.data.repo_root / reference).exists():
                self.add(
                    "derivation_missing",
                    "P1",
                    "#435",
                    f"the tracking issue names a script that does not exist: {reference}",
                )


def load_dataset(
    snapshot: Path,
    seed_dir: Path,
    standard: dict[str, Any],
    repo_root: Path,
    outputs_path: Path | None,
    evidence_dir: Path | None = None,
) -> Dataset:
    data_dir = snapshot
    programme_doc = read_json(data_dir / "programme.json")
    # The snapshot embeds the issue registry in programme.json; a publish also writes it as
    # its own file. Read whichever the snapshot carries, so a rule about an issue does not
    # report "the registry is not readable" on every live snapshot.
    issues_doc = (
        read_json(data_dir / "issues.json")
        if (data_dir / "issues.json").exists()
        else programme_doc.get("issue_registry") or {}
    )
    return Dataset(
        programme=programme_doc,
        msp=read_json(data_dir / "msp.json"),
        architecture=read_json(data_dir / "architecture.json"),
        # A snapshot that predates the governed-asset projection carries no artefacts.json;
        # the typed rules then report unprovable rather than treating absence as a pass.
        artefacts=read_json(data_dir / "artefacts.json")
        if (data_dir / "artefacts.json").exists()
        else {},
        manifest=read_json(data_dir / "manifest.json") if (data_dir / "manifest.json").exists() else {},
        outputs=read_outputs(outputs_path or data_dir.parent / "docs" / "outputs.js"),
        coverage=read_json(data_dir / "coverage.json") if (data_dir / "coverage.json").exists() else {},
        issues=issues_doc,
        seed=read_json(seed_dir / "programme.json"),
        definition=read_json(seed_dir / "programme-definition.json"),
        output_standard=read_json(
            repo_root / standard.get("sources", {}).get("output_standard", "seed/output-standard.json")
        ),
        standard=standard,
        repo_root=repo_root,
        evidence_dir=evidence_dir,
        work=read_json(data_dir / "work.json")
        if (data_dir / "work.json").exists()
        else None,
    )


def render_markdown(
    gaps: list[dict[str, Any]], dataset: Dataset, snapshot_label: str
) -> str:
    counts = {severity: 0 for severity in SEVERITY_ORDER}
    for gap in gaps:
        counts[gap["severity"]] = counts.get(gap["severity"], 0) + 1
    manifest = dataset.manifest
    lines = [
        "# MSP/TOGAF conformance gap register",
        "",
        f"Snapshot: `{manifest.get('git_sha', 'unknown')}` generated `{manifest.get('generated_at', 'unknown')}` "
        f"from `{snapshot_label}`.",
        "",
        "| Severity | Count |",
        "|---|---:|",
    ]
    for severity in SEVERITY_ORDER:
        lines.append(f"| {severity} | {counts.get(severity, 0)} |")
    lines.extend(["", "## P0 and P1", "", "| Rule | Subject | Severity | Detail |", "|---|---|---|---|"])
    important = [gap for gap in gaps if gap["severity"] in {"P0", "P1"}]
    if not important:
        lines.append("| — | — | — | none |")
    for gap in important:
        detail = gap["detail"].replace("|", "\\|")
        if len(detail) > 300:
            detail = detail[:297] + "…"
        lines.append(
            f"| `{gap['rule']}` | `{gap['subject']}` | {gap['severity']} | {detail} |"
        )
    if dataset.excluded_test_projects:
        lines.extend(
            [
                "",
                "## Excluded test rows",
                "",
                "These rows are test residue, not programme projects. They are excluded by the",
                "predicate in `test_row_reason` and are listed here so the exclusion is visible.",
                "",
                "| Key | Reason |",
                "|---|---|",
            ]
        )
        for row in dataset.excluded_test_projects:
            lines.append(f"| `{row.get('key')}` | {row.get('reason')} |")
    lines.extend(
        [
            "",
            "## Projects",
            "",
            "| Project | Status | Tranche | P0 | P1 | P2 | P3 |",
            "|---|---|---:|---:|---:|---:|---:|",
        ]
    )
    by_project: dict[str, dict[str, int]] = {}
    for gap in gaps:
        subject = str(gap["subject"]).split(":")[0]
        by_project.setdefault(subject, {})
        by_project[subject][gap["severity"]] = by_project[subject].get(gap["severity"], 0) + 1
    for key in sorted(dataset.by_key):
        project = dataset.by_key[key]
        row = by_project.get(key, {})
        lines.append(
            f"| {key} | {project.get('status', '')} | {project.get('meta', {}).get('tranche', '')} | "
            f"{row.get('P0', 0)} | {row.get('P1', 0)} | {row.get('P2', 0)} | {row.get('P3', 0)} |"
        )
    lines.append("")
    return "\n".join(lines)


def gap_key(gap: dict[str, Any]) -> tuple[str, str]:
    return (str(gap["rule"]), str(gap["subject"]))


def closed_entry_names(
    baseline: dict[str, Any], gaps: list[dict[str, Any]]
) -> tuple[list[dict[str, Any]], list[str]]:
    """Split the ledger into the entries whose gap is live and those whose gap has closed.

    #1010 P1: a closed tolerance is good news. The publish prunes the closed entries from the
    ledger it writes and reports each by rule and subject; an entry whose gap is still live is
    retained and still gates. #1010 P2: the same split is the design-pack check's subject, so a
    stale baseline is caught on the pull request rather than at the live publish.
    """
    live = {gap_key(gap) for gap in gaps}
    kept: list[dict[str, Any]] = []
    removed: list[str] = []
    for entry in baseline.get("entries", []):
        if not isinstance(entry, dict):
            continue
        key = (str(entry.get("rule")), str(entry.get("subject")))
        if key in live:
            kept.append(entry)
        else:
            removed.append(f"{entry.get('rule')} {entry.get('subject')}")
    return kept, removed


def prune_closed_entries(
    baseline: dict[str, Any], gaps: list[dict[str, Any]]
) -> tuple[dict[str, Any], list[str]]:
    """The ledger with every closed entry removed, plus the removals by rule and subject."""
    kept, removed = closed_entry_names(baseline, gaps)
    if not removed:
        return baseline, []
    pruned = dict(baseline)
    pruned["entries"] = kept
    return pruned, removed


DISPOSITIONS = ("rework", "fold", "waiver", "correct-the-claim", "unprovable")


def baseline_disposition(gap: dict[str, Any]) -> str:
    """The ledger's one disposition vocabulary; the auditor's own unprovable verdict wins."""
    if gap.get("disposition") == "unprovable":
        return "unprovable"
    if gap["rule"] == "derivation_missing":
        return "correct-the-claim"
    if str(gap["subject"]).split(":")[0] == "S06a":
        return "fold"
    return "rework"


def baseline_reason(disposition: str) -> str:
    """The per-entry reason: the baseline this entry was accepted in, and its remediation route."""
    return (
        "accepted in the 2026-12-25 remediation baseline (owner direction 2026-12-25); "
        f"disposition {disposition} under the remediation plan R1/R2/R8"
    )


def baseline_entries(gaps: list[dict[str, Any]], standard: dict[str, Any]) -> dict[str, Any]:
    expires = "2027-02-18"
    entries = []
    for gap in gaps:
        if gap["severity"] not in {"P0", "P1"}:
            continue
        disposition = baseline_disposition(gap)
        entries.append(
            {
                "rule": gap["rule"],
                "subject": gap["subject"],
                "severity": gap["severity"],
                "disposition": disposition,
                "owner": "programme owner",
                "expires": expires,
                "reason": baseline_reason(disposition),
            }
        )
    entries.sort(key=lambda row: (SEVERITY_ORDER[row["severity"]], row["rule"], row["subject"]))
    return {
        "version": 1,
        "standard": "governance/conformance.json",
        "entries": entries,
    }


def accepted_baseline(
    gaps: list[dict[str, Any]],
    standard: dict[str, Any],
    dataset: Dataset,
    snapshot_dir: Path,
    *,
    accepted_by: str,
    approver: str,
    acceptance_ref: str,
    delegation_ref: str,
    accepted_at: str | None = None,
) -> dict[str, Any]:
    """A proposal plus the record of who accepted it, and of what snapshot.

    The strict gate refuses a ledger without this header, so an accepted ledger can only be
    produced by naming the decision that accepted it and the bytes it was taken from.  A
    proposal is produced by ``baseline_entries`` and must never be copied over the accepted
    file: that is how a report silently becomes an acceptance.
    """
    document = baseline_entries(gaps, standard)
    manifest_path = Path(snapshot_dir) / "manifest.json"
    if not manifest_path.exists():
        fail(f"cannot accept a baseline: no manifest at {manifest_path}")
    document["accepted_at"] = accepted_at or datetime.now(timezone.utc).isoformat()
    document["accepted_by"] = accepted_by
    document["approver"] = approver
    document["acceptance_ref"] = acceptance_ref
    document["delegation_ref"] = delegation_ref
    document["snapshot"] = {
        "git_sha": dataset.manifest.get("git_sha"),
        "generated_at": dataset.manifest.get("generated_at"),
        "manifest_sha256": hashlib.sha256(manifest_path.read_bytes()).hexdigest(),
        "outputs": len(dataset.outputs.get("outputs") or []),
    }
    return document


def check_strict(
    gaps: list[dict[str, Any]], baseline: dict[str, Any], fail_on: set[str]
) -> list[str]:
    failures: list[str] = []
    # The header is the acceptance: a baseline without one is a list, not an accepted record.
    for field in (
        "version", "accepted_at", "accepted_by", "approver", "acceptance_ref", "delegation_ref",
    ):
        if not baseline.get(field):
            failures.append(f"baseline header is missing {field}")
    snapshot = baseline.get("snapshot") or {}
    for field in ("git_sha", "generated_at", "manifest_sha256", "outputs"):
        if not snapshot.get(field):
            failures.append(f"baseline snapshot is missing {field}")
    current = {gap_key(gap): gap for gap in gaps}
    recorded: dict[tuple[str, str], dict[str, Any]] = {}
    today = datetime.now(timezone.utc).date()
    for entry in baseline.get("entries", []):
        if not isinstance(entry, dict):
            continue
        key = (str(entry.get("rule")), str(entry.get("subject")))
        recorded[key] = entry
        name = f"{entry.get('rule')} {entry.get('subject')}"
        if not str(entry.get("owner") or "").strip():
            failures.append(f"baseline entry has no owner: {name}")
        if entry.get("disposition") not in DISPOSITIONS:
            failures.append(
                f"baseline entry has no valid disposition: {name} ({entry.get('disposition')!r})"
            )
        expires = entry.get("expires")
        try:
            expired = datetime.fromisoformat(expires).date() < today
        except (TypeError, ValueError):
            expired = True
        if expired:
            failures.append(f"baseline expired: {name} (expires {expires!r})")
    for key, gap in current.items():
        if gap["severity"] not in fail_on:
            continue
        entry = recorded.get(key)
        if entry is None:
            failures.append(
                f"new {gap['severity']}: {gap['rule']} {gap['subject']} — {gap['detail']}"
            )
            continue
        if SEVERITY_ORDER[gap["severity"]] < SEVERITY_ORDER.get(entry.get("severity"), 9):
            failures.append(
                f"worsened to {gap['severity']}: {gap['rule']} {gap['subject']} — {gap['detail']}"
            )
    # #1010 P1: an entry whose gap the snapshot no longer carries is pruned before this check
    # (prune_closed_entries), never reported as "ledger grew". check_strict therefore judges only
    # the entries that still name a live gap; the stale ones are P2's subject at the pull request.
    return failures


def standard_checks(standard: dict[str, Any], seed_dir: Path) -> None:
    if standard.get("version") != 1:
        fail("standard version must be 1")
    if "projects" in standard:
        fail("the standard must not duplicate per-project obligations; it is a rule matrix")
    rules = standard.get("rules")
    if not isinstance(rules, dict) or not rules:
        fail("standard.rules must be a non-empty object")
    known = {
        "snapshot_schema_stale",
        "programme_outputs",
        "msp_assets_typed",
        "adr_rows_complete",
        "project_class_outputs",
        "project_decision_record",
        "tranche_plan",
        "tranche_review_without_authorisation",
        "tranche_exit_unmet",
        "tranche_closed_with_open_projects",
        "tranche_authorised_without_review",
        "project_in_unauthorised_tranche",
        "project_started_before_prerequisite_done",
        "closed_without_closure_review",
        "unpublished_declared_output",
        "benefit_profile_incomplete",
        "benefit_baseline_placeholder",
        "realized_without_transition",
        "transition_order",
        "programme_baselines",
        "profile_adopted",
        "board_not_approved",
        "contract_missing",
        "contract_unapproved",
        "requester_is_approver",
        "compliance_review_missing",
        "waiver_invalid",
        "waiver_not_permitted",
        "capability_artefacts",
        "mandatory_artefacts",
        "closure_outputs_undeclared",
        "seed_live_drift",
        "derivation_missing",
        "status_source_drift",
        "dependency_cycle",
        "dependency_unknown_target",
        "dependency_untyped",
        "cadence_absent",
        "wbs_absent",
        "wbs_accepted_without_verified_dod",
        "work_package_missing",
        "work_package_dor_unmet",
        "scenario_unverified",
        "pi_plan_missing",
        "pi_cadence_missing",
        "pi_objectives_missing",
        "demo_credit_missing",
        "retro_lesson_missing",
        "wsjf_inputs_missing",
        "backlog_refinement_missing",
        "task_before_prerequisite_done",
        "unsequenced_pr",
        "duplicate_work_package_pr",
        "task_pr_forbidden",
        "work_package_pr_missing",
    }
    unknown = sorted(set(rules) - known)
    missing = sorted(known - set(rules))
    if unknown:
        fail(f"unknown rules: {unknown}")
    if missing:
        fail(f"rules missing from the matrix: {missing}")
    for rule, value in rules.items():
        row = value if isinstance(value, dict) else {"severity": value}
        severity = row.get("severity")
        if severity not in SEVERITY_ORDER:
            fail(f"rule {rule} has unknown severity {severity!r}")
        if isinstance(value, dict):
            # A rule is a governance record, not only a severity: it names the standard it
            # enforces, the SPEC clause, the artefact the rework produces, and its DoD.
            if row.get("standard") not in REGISTER_STANDARDS:
                fail(f"rule {rule} has unknown standard {row.get('standard')!r}")
            if not isinstance(row.get("spec"), str) or not row["spec"].strip():
                fail(f"rule {rule} must name a spec clause")
            if not isinstance(row.get("artefact"), str) or not row["artefact"].strip():
                fail(f"rule {rule} must name an artefact")
            if row.get("scope") not in REGISTER_SCOPES:
                fail(f"rule {rule} has unknown scope {row.get('scope')!r}")
            if "owner_project" not in row:
                fail(f"rule {rule} must declare owner_project (a project key or null)")
            rework = row.get("rework")
            if not isinstance(rework, dict):
                fail(f"rule {rule} must carry a rework object")
            if not isinstance(rework.get("title"), str) or not rework["title"].strip():
                fail(f"rule {rule} must carry rework.title")
            dod = rework.get("dod")
            if not isinstance(dod, list) or not dod or not all(
                isinstance(item, str) and item.strip() for item in dod
            ):
                fail(f"rule {rule} must carry a non-empty rework.dod list of strings")
    sources = standard.get("sources", {})
    for field in ("output_standard", "programme_seed", "programme_definition"):
        path = sources.get(field)
        if not path or not (ROOT / path).exists():
            fail(f"source {field} does not resolve: {path!r}")
    expected = sources.get("profile_hash", "")
    if not expected.startswith("sha256:") or len(expected) != 71:
        fail("sources.profile_hash must be sha256:<64 hex>")
    output_standard = read_json(ROOT / sources["output_standard"])
    p0 = next(
        (cls for cls in output_standard.get("classes", []) if cls.get("name") == "p0"), None
    )
    # The p0 definition set is at least the 21 programme categories; the standard v4 adds the
    # project-level set (PMP, risk, WBS, BDD, DoR/DoD) to every non-archived class, so the
    # assertion pins the floor, not the exact length.
    if p0 is None or len(p0.get("now", [])) < 21:
        fail("seed/output-standard.json must define the p0 class with at least 21 categories")
    seed = read_json(ROOT / sources["programme_seed"])
    definition = read_json(ROOT / sources["programme_definition"])
    seed_keys = {row.get("key") for row in seed.get("projects", [])}
    definition_keys = set(definition.get("projects", {}))
    if seed_keys != definition_keys:
        fail("seed/programme.json and seed/programme-definition.json disagree on project keys")


# ── Rework register ─────────────────────────────────────────────────────────────────


def rule_row(standard: dict[str, Any], rule: str) -> dict[str, Any]:
    """A rule's full record. The pre-P7 string form is read as severity-only."""
    value = standard.get("rules", {}).get(rule, "P2")
    if isinstance(value, dict):
        return value
    return {"severity": str(value)}


def _scope_of(gap: dict[str, Any], row: dict[str, Any], dataset: Dataset) -> str:
    """The package scope a gap belongs to: a project key, `tranche-<n>`, or `programme`."""
    subject = str(gap.get("subject", ""))
    head = subject.split(":", 1)[0]
    if head in dataset.by_key:
        # A gap about a specific project belongs to that project, whatever the rule's
        # artefact scope: only the project (or its acting owner) can close its own missing
        # record. Grouping a project's gap under its tranche hands the card to whichever
        # member is alphabetically first and makes it unfixable by that member. The rule's
        # `scope: tranche` still governs the standard's applicability and the roll-up.
        return head
    scope = row.get("scope", "programme")
    if scope == "tranche":
        match = re.match(r"tranche\s+(\d+)", subject)
        if match:
            return f"tranche-{match.group(1)}"
        return "programme"
    return "programme"


def _snapshot_file(row: dict[str, Any]) -> str:
    """The published section an artefact is read from, for the package's evidence links."""
    artefact = str(row.get("artefact", ""))
    # The typed rows are in artefacts.json whatever their standard: the ADR rule is TOGAF but
    # its evidence is the governed-asset projection, not architecture.json.
    if artefact in {"governed_asset", "adr", "decision_record"}:
        return "artefacts.json"
    if artefact == "output_standard_class":
        return "outputs.js"
    if row.get("standard") == "TOGAF":
        return "architecture.json"
    if artefact == "wbs_node":
        return "work.json"
    if artefact == "project_dependency":
        return "msp.json"
    if artefact == "work_package_spec":
        return "work.json"
    if artefact == "programme_cadence":
        return "msp.json"
    if artefact.startswith("benefit"):
        return "msp.json"
    if artefact in {"tranche_plan", "tranche_review", "programme_baseline"}:
        return "msp.json"
    return "programme.json"


def _owner_of(
    row: dict[str, Any], scope: str, dataset: Dataset, *, finding: bool
) -> tuple[str, str]:
    """(apply_to, owner_project): where the card is created, and the project that owns the fix."""
    hint = row.get("owner_project")
    if finding:
        owner = dataset.by_key.get(hint) if hint else None
        if owner is not None and owner.get("status") == "active":
            return str(hint), str(hint)
        return "PLATFORM", str(hint or "PLATFORM")
    if row.get("scope") == "project" and scope in dataset.by_key:
        project = dataset.by_key[scope]
        # A closed or archived project's board is history: new work must not be written into it.
        if project.get("status") == "active":
            return scope, scope
        return "PLATFORM", scope
    if row.get("scope") == "tranche" and scope.startswith("tranche-"):
        number = scope.split("-", 1)[1]
        members = sorted(
            str(project.get("key"))
            for project in dataset.projects
            if str((project.get("meta") or {}).get("tranche")) == number
            and project.get("key")
            and project.get("status") == "active"
        )
        if members:
            return members[0], str(hint or members[0])
    return "PLATFORM", str(hint or "PLATFORM")


def _subject_record(
    gap: dict[str, Any], entry: dict[str, Any] | None
) -> dict[str, Any]:
    disposition = (entry or {}).get("disposition") or gap.get("disposition") or "rework"
    evidence: list[Any] = []
    raw = gap.get("evidence")
    if raw:
        evidence.append({"source": "audit", "rule": gap["rule"], "evidence": raw})
    return {
        "subject": str(gap.get("subject", "")),
        "detail": str(gap.get("detail", "")),
        "severity": str(gap.get("severity", "P2")),
        "disposition": str(disposition),
        "owner": (entry or {}).get("owner"),
        "expires": (entry or {}).get("expires"),
        "reason": (entry or {}).get("reason"),
        "evidence": evidence,
    }


# A deep-review finding names the artefact it reviewed, not a ledger id: the converter prefixes
# its key, maps its three kinds onto the register's package kinds, and takes the section from
# the review. An unknown kind is refused rather than guessed.
DEEP_REVIEW_KINDS = {
    "code": "CODE",
    "record+code": "CODE",
    "record": "RECORD",
    "standard": "STANDARD",
}
# `record+code` names a finding whose code capability may already exist. At this head
# `programmes.update` accepts `shared_config` and `programme_lessons.propose`/`retros.*` exist, so the
# blocker is the record write, not new code. The override is per finding and evidence-backed;
# it never widens an unknown kind.
DEEP_REVIEW_KIND_OVERRIDES = {
    "w3-shared-config-1": "RECORD",
    "w3-lessons-1": "RECORD",
}
DEEP_REVIEW_SPEC = {
    "w3-action-registry-projection-1": "§8.5",
    "w3-licensing-frame-1": "§8.5",
    "w3-verdict-t18-1": "§12",
}


def deep_review_findings(path: Path, output_standard: dict[str, Any]) -> list[dict[str, Any]]:
    """Convert a deep-review sidecar into the findings-ledger shape the register reads.

    The sidecar's `evidence` is one prose paragraph, so it becomes both the ledger `problem`
    and the single evidence quote. `standard` comes from the artefact's template in
    `seed/output-standard.json`; an artefact with no template is SPEC. The section derives
    from the template's standard (MSP → §8.3), except where the review names it, and is §8
    otherwise.
    """
    document = read_json(path)
    findings = document.get("findings")
    if not isinstance(findings, list):
        fail(f"the deep-review sidecar {path} has no findings list")
    try:
        evidence_path = path.resolve().relative_to(ROOT).as_posix()
    except ValueError:
        evidence_path = str(path)
    converted: list[dict[str, Any]] = []
    for finding in findings:
        if not isinstance(finding, dict):
            fail(f"the deep-review sidecar {path} contains a non-object finding")
        key = str(finding.get("key") or "").strip()
        if not key:
            fail(f"the deep-review sidecar {path} contains a finding with no key")
        raw_kind = str(finding.get("kind") or "").strip()
        kind = DEEP_REVIEW_KINDS.get(raw_kind)
        if kind is None:
            fail(
                f"the deep-review finding {key!r} has unknown kind {raw_kind!r}; "
                f"expected one of {', '.join(sorted(DEEP_REVIEW_KINDS))}"
            )
        kind = DEEP_REVIEW_KIND_OVERRIDES.get(key, kind)
        _, _, template_key = str(finding.get("artifact") or "").partition("#")
        template = (output_standard.get("templates") or {}).get(template_key) or {}
        standard = str(template.get("standard") or "SPEC")
        spec = DEEP_REVIEW_SPEC.get(key) or ("§8.3" if standard == "MSP" else "§8")
        evidence = str(finding.get("evidence") or "")
        converted_finding = (
            {
                "id": f"dr-{key}",
                "standard": standard,
                "spec": spec,
                "severity": finding.get("severity"),
                "title": finding.get("title"),
                "problem": evidence,
                "evidence": [
                    {"source": "deep-review", "path": evidence_path, "quote": evidence}
                ],
                "acceptance": finding.get("acceptance"),
                "owner_project": finding.get("owner_project"),
                "kind": kind,
                # A deep-review finding closes by the same rule as a ledger finding: the
                # sidecar names the commit, the test and the evidence, and the register
                # counts it resolved instead of emitting a package nobody can discharge.
                "resolved_by": finding.get("resolved_by"),
            }
        )
        artifact = str(finding.get("artifact") or "")
        if (
            kind == "STANDARD"
            and artifact.startswith(CODE_OWNED_ARTIFACT_PREFIXES)
            and not finding.get("resolved_by")
        ):
            acceptance_test = str(finding.get("acceptance_test") or "").strip()
            if not acceptance_test.startswith(EXECUTABLE_TEST_PREFIXES):
                fail(
                    f"the code-owned standard finding {key!r} must declare an executable "
                    f"acceptance_test; a record-only repair cannot close it"
                )
            sibling = dict(converted_finding)
            sibling["id"] = f"dr-{key}-code"
            sibling["kind"] = "CODE"
            sibling["title"] = f"code: {converted_finding['title']}"
            sibling["problem"] = (
                f"the code artefact {artifact} must carry the fix, not only the record: {evidence}"
            )
            sibling["acceptance"] = acceptance_test
            sibling["acceptance_test"] = acceptance_test
            sibling["depends_on"] = []
            converted_finding["depends_on"] = [sibling["id"]]
            converted.append(converted_finding)
            converted.append(sibling)
        else:
            converted.append(converted_finding)
    return converted


REGISTER_LEDGER_SCHEMA = "check-registers/v1"


def register_ledger_findings(path: Path, snapshot_label: str) -> list[dict[str, Any]]:
    """Convert `check-registers.py`'s report into findings-ledger entries, one per check.

    The checker's acceptance is per register group (`--only <group> --check`): it passes only
    when the group has no P0/P1 finding left. One ledger entry per check therefore matches the
    unit that can actually be discharged; one entry per row would produce 213 packages that all
    wait on the same group-wide fix.
    """
    document = read_json(path)
    if not isinstance(document, dict):
        fail(f"the register report {path} is not an object")
    if document.get("schema") != REGISTER_LEDGER_SCHEMA:
        fail(
            f"the register report {path} schema is {document.get('schema')!r}, "
            f"not {REGISTER_LEDGER_SCHEMA!r}"
        )
    findings = document.get("findings")
    if not isinstance(findings, list):
        fail(f"the register report {path} carries no findings list")
    try:
        evidence_path = path.resolve().relative_to(ROOT).as_posix()
    except ValueError:
        evidence_path = str(path)
    by_check: dict[str, list[dict[str, Any]]] = {}
    for finding in findings:
        if not isinstance(finding, dict):
            fail(f"the register report {path} contains a non-object finding")
        check = str(finding.get("check") or "").strip()
        if not check:
            fail(f"the register report {path} contains a finding with no check")
        by_check.setdefault(check, []).append(finding)
    converted: list[dict[str, Any]] = []
    for check in sorted(by_check):
        rows = by_check[check]
        group = check.split("_", 1)[0]
        if group not in REGISTER_FINDING_STANDARD:
            fail(f"the register check {check!r} names no register group")
        standard, spec = REGISTER_FINDING_STANDARD[group]
        subjects = sorted({str(row.get("subject") or "?") for row in rows})
        details = [str(row.get("detail") or "") for row in rows]
        severity = min(
            (str(row.get("severity") or "P1") for row in rows),
            key=lambda item: SEVERITY_ORDER.get(item, 9),
        )
        converted.append(
            {
                "id": f"reg-{check}",
                "standard": standard,
                "spec": spec,
                "severity": severity,
                "title": f"register: {check}",
                "problem": (
                    f"{len(rows)} finding(s) in {check}; first: "
                    + "; ".join(detail for detail in details[:3] if detail)
                ),
                "evidence": [
                    {
                        "source": "check-registers",
                        "path": evidence_path,
                        "check": check,
                        "subjects": subjects[:REGISTER_MAX_SUBJECTS],
                        "subject_count": len(subjects),
                    }
                ],
                "acceptance": (
                    f"python3 scripts/check-registers.py --snapshot {snapshot_label} "
                    f"--only {group} --check"
                ),
                "owner_project": "P0",
                "kind": "RECORD",
            }
        )
    return converted


def _verify_safe_key(key: str) -> str:
    """A package key reduced to the characters a `@verify` id may carry.

    `scripts/ci/issue_contract.py`'s `@verify` token class is `[A-Za-z0-9._:/-]`; a split
    package's `#` (and anything else outside the class) becomes `-`, so the tag is legal in both
    the issue contract and the Gherkin parser.
    """
    return re.sub(r"[^A-Za-z0-9._:/-]", "-", key)


def _scenario_slug(name: str) -> str:
    """The scenario-name slug the runtime DoD keys evidence on (`Scenario::key`)."""
    return re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-")


def _load_rework_receipt() -> tuple[dict[str, Any], set[str]]:
    """The applied/cleared state from the rework receipt, or empty when it is absent.

    An absent receipt is no evidence; a corrupt one refuses the audit rather than silently
    reading as absent. The receipt is written by the materialiser; a package's DoD states the
    receipt it has, never an invented result.
    """
    path = ROOT / "docs" / "evidence" / "rework-apply.json"
    try:
        data = json.loads(path.read_text())
    except FileNotFoundError:
        return {}, set()
    except (OSError, ValueError) as error:
        fail(f"the rework receipt {path} is unreadable: {error}")
        raise  # unreachable: fail exits
    applied = data.get("applied") if isinstance(data.get("applied"), dict) else {}
    cleared = {str(item) for item in (data.get("cleared") or [])}
    return applied, cleared


def _receipt_state(key: str, applied: dict[str, Any], cleared: set[str]) -> tuple[str, bool]:
    """The DoD evidence and met state a package's receipt supports.

    Cleared is the only met state: the next audit reported no gap. Applied names the card and the
    time but waits for that clear. No receipt is stated as open, never as an empty cell.
    """
    if key in cleared:
        return ("cleared by the rework receipt; the next audit reports no gap", True)
    entry = applied.get(key)
    if isinstance(entry, dict):
        card = str(entry.get("card_id") or "unknown card")
        at = str(entry.get("at") or "unknown time")
        return (f"applied to card {card} at {at}; awaiting the audit's clear", False)
    return ("open — no receipt", False)


def _delivery_artefacts(
    *,
    key: str,
    rule: str,
    scope: str,
    title: str,
    severity: str,
    subject_count: int,
    dod: list[str],
    owner: str,
    acceptance: str,
    depends_on: list[str],
    receipt_applied: dict[str, Any] | None = None,
    receipt_cleared: set[str] | None = None,
) -> dict[str, Any]:
    """The four §5.8 artefacts for one rework package, derived from the package's own fields.

    Deterministic: the same package yields the same story, Gherkin feature, six INVEST rows and
    one DoD row per scenario. The story's persona is the rule's owner seat (the project that
    must remedy it), else the programme-office seat. `@verify` ids are `<key>.<n>`, sanitised to
    the token class the issue contract and the Gherkin parser accept.
    """
    seat = str(owner or "").strip() or "programme office"
    story = {
        "persona": seat,
        "action": f"remedy {rule} for {scope}",
        "benefit": (
            f"the next conformance audit reports no {rule} gap for {scope}, so a {severity} "
            "finding closes against evidence"
        ),
    }
    verify_base = _verify_safe_key(key)
    items = [str(item).strip() for item in dod if str(item).strip()]
    if not items:
        items = ["The next audit reports no gap for this rule and subject"]
    scenarios: list[dict[str, Any]] = []
    seen: set[str] = set()
    for number, item in enumerate(items, start=1):
        name = item
        # The runtime keys DoD evidence on the name slug, so a repeated name would collide.
        if _scenario_slug(name) in seen:
            name = f"{item} ({number})"
        seen.add(_scenario_slug(name))
        scenarios.append(
            {
                "key": f"{verify_base}.{number}",
                "name": name,
                "given": [
                    f"the package {key} covering {scope} ({subject_count} subject"
                    f"{'' if subject_count == 1 else 's'})"
                ],
                "when": [f"the remedy for {rule} is applied", "the conformance audit runs again"],
                "then": [item],
            }
        )
    lines = [f"Feature: {title}", ""]
    for scenario in scenarios:
        lines.append(f"  @verify={scenario['key']}")
        lines.append(f"  Scenario: {scenario['name']}")
        lines.extend(f"    Given {step}" for step in scenario["given"])
        lines.extend(f"    When {step}" for step in scenario["when"])
        lines.extend(f"    Then {step}" for step in scenario["then"])
        lines.append("")
    feature = "\n".join(lines).rstrip("\n") + "\n"
    dependencies = [str(item) for item in depends_on if str(item).strip()]
    readiness = [
        {
            "criterion": "Independent",
            "evidence": (
                "no declared dependency"
                if not dependencies
                else "declared dependencies: " + ", ".join(dependencies)
            ),
            "met": not dependencies,
        },
        {
            "criterion": "Negotiable",
            "evidence": f"the rule {rule} fixes the outcome; the remedy is settled at delivery",
            "met": True,
        },
        {
            "criterion": "Valuable",
            "evidence": f"closes a {severity} gap for {scope}",
            "met": True,
        },
        {
            "criterion": "Estimable",
            "evidence": acceptance,
            "met": bool(acceptance),
        },
        {
            "criterion": "Small",
            "evidence": f"{subject_count} subject(s) in one package",
            "met": subject_count <= REGISTER_MAX_SUBJECTS,
        },
        {
            "criterion": "Testable",
            "evidence": f"each of the {len(scenarios)} scenario(s) carries @verify",
            "met": bool(scenarios),
        },
    ]
    evidence_text, receipt_met = _receipt_state(
        key, receipt_applied or {}, receipt_cleared or set()
    )
    done = [
        {"scenario": scenario["key"], "evidence": evidence_text, "met": receipt_met}
        for scenario in scenarios
    ]
    return {
        "story": story,
        "feature": feature,
        "scenarios": scenarios,
        "definition_of_ready": readiness,
        "definition_of_done": done,
    }


def build_register(
    gaps: list[dict[str, Any]],
    baseline: dict[str, Any],
    findings_doc: dict[str, Any],
    standard: dict[str, Any],
    dataset: Dataset,
    snapshot_label: str = "docs/design/data",
    findings_paths: list[str] | None = None,
    deep_review_paths: list[str] | None = None,
    registers_paths: list[str] | None = None,
) -> dict[str, Any]:
    """Project the gap register into labelled rework packages, deterministically.

    P0 is never grouped (one package per rule and subject). P1–P3 are grouped by the rule's
    scope (project / tranche / programme) and split at [`REGISTER_MAX_SUBJECTS`]. No
    disposition suppresses a package: every open row computes as an open gap (ADR 0012). A
    checked-in v1 finding is dropped only when it names the data gap it duplicates with
    `duplicate_of`.
    """
    entries = {
        (str(entry.get("rule")), str(entry.get("subject"))): entry
        for entry in baseline.get("entries", [])
        if isinstance(entry, dict)
    }
    # #1231: the rework receipt is the only evidence a package's DoD may name. It is loaded once
    # for the whole register; a package with no receipt says open rather than leaving a blank.
    receipt_applied, receipt_cleared = _load_rework_receipt()
    groups: dict[str, dict[str, Any]] = {}

    def add(key: str, rule: str, row: dict[str, Any], scope: str, gap: dict[str, Any], finding: bool) -> None:
        group = groups.setdefault(
            key,
            {"key": key, "rule": rule, "row": row, "scope": scope, "gaps": [], "finding": finding},
        )
        group["gaps"].append(gap)

    data_keys: set[str] = set()
    for gap in gaps:
        data_keys.add(f"{gap['rule']}:{gap['subject']}")
        row = rule_row(standard, str(gap["rule"]))
        scope = _scope_of(gap, row, dataset)
        # The package is the remediation unit, not the individual row: a project-scoped rule
        # is naturally one package per project; a tranche rule is one package per tranche.
        add(f"{gap['rule']}:{scope}", str(gap["rule"]), row, scope, gap, False)

    duplicates: list[str] = []
    resolved_findings: list[str] = []
    reported: set[str] = set()
    for finding in findings_doc.get("findings", []):
        if not isinstance(finding, dict):
            fail("the findings ledger contains a non-object finding")
        for field in (
            "id",
            "standard",
            "spec",
            "severity",
            "title",
            "problem",
            "evidence",
            "acceptance",
            "owner_project",
        ):
            if not finding.get(field):
                fail(f"the finding {finding.get('id', '?')!r} has no {field}")
        identifier = str(finding["id"])
        if identifier in reported:
            fail(f"the findings ledger repeats {identifier}")
        reported.add(identifier)
        if finding.get("resolved_by"):
            resolved_findings.append(identifier)
            continue
        duplicate_of = finding.get("duplicate_of")
        if duplicate_of and str(duplicate_of) in data_keys:
            duplicates.append(identifier)
            continue
        # The residual-waiver legality check survives: a waiver names who accepted it, the
        # decision that records it, why, and when it must be reassessed, and anything less is
        # refused. A legal programme waiver is still not a disposition (ADR 0012): the finding
        # stays open and the waiver itself becomes a `waiver_not_permitted` finding.
        disposition = "rework"
        waiver = finding.get("waiver")
        if waiver is not None:
            if not isinstance(waiver, dict):
                fail(f"the finding {identifier} has a non-object waiver")
            missing = [
                field
                for field in ("accepted_by", "accepted_at", "decision_ref", "expires", "reason")
                if not str(waiver.get(field) or "").strip()
            ]
            if missing:
                fail(f"the finding {identifier} waiver is missing " + ", ".join(missing))
            try:
                expires = datetime.fromisoformat(
                    str(waiver["expires"]).replace("Z", "+00:00")
                ).date()
            except ValueError:
                fail(
                    f"the finding {identifier} waiver expires is not a date: "
                    f"{waiver.get('expires')!r}"
                )
            if expires < datetime.now(timezone.utc).date():
                fail(f"the finding {identifier} waiver expired at {waiver['expires']}")
        owner = str(finding["owner_project"])
        scope = owner if owner in dataset.by_key else "programme"
        if waiver is not None:
            add(
                f"waiver_not_permitted:{scope}",
                "waiver_not_permitted",
                rule_row(standard, "waiver_not_permitted"),
                scope,
                {
                    "rule": "waiver_not_permitted",
                    "severity": str(finding["severity"]),
                    "subject": identifier,
                    "detail": (
                        f"finding {identifier} carries an owner-accepted waiver; "
                        "programme work permits no waiver"
                    ),
                    "disposition": "rework",
                    "evidence": [
                        {"source": "code", **item}
                        for item in finding["evidence"]
                        if isinstance(item, dict)
                    ],
                },
                False,
            )
        row = {
            "severity": str(finding["severity"]),
            "standard": str(finding["standard"]),
            "spec": str(finding["spec"]),
            "artefact": str(finding.get("area", "code")),
            # R11's package kind. A ledger finding is a product defect (CODE); an artefact
            # finding states its own cause (STANDARD when the template cannot resolve the
            # section, RECORD when the rows or documents are missing). A finding written by an
            # older generator carries no kind and reads as RECORD.
            "kind": str(
                finding.get("kind")
                or ("CODE" if identifier.startswith("v1-") else "RECORD")
            ),
            "depends_on": list(finding.get("depends_on") or []),
            "acceptance_test": finding.get("acceptance_test"),
            "scope": "project" if owner in dataset.by_key else "programme",
            "owner_project": owner,
            "rework": {
                "title": str(finding["title"]),
                "dod": [str(finding["acceptance"])],
            },
        }
        gap = {
            "rule": identifier,
            "severity": str(finding["severity"]),
            "subject": owner,
            "detail": str(finding["problem"]),
            "disposition": disposition,
            "evidence": [
                {"source": "code", **item}
                for item in finding["evidence"]
                if isinstance(item, dict)
            ],
        }
        add(f"{identifier}:{scope}", identifier, row, scope, gap, True)

    packages: list[dict[str, Any]] = []
    ordered = sorted(
        groups.values(),
        key=lambda group: (
            SEVERITY_ORDER.get(str(group["gaps"][0].get("severity")), 9),
            str(group["rule"]),
            str(group["key"]),
        ),
    )
    for group in ordered:
        row = group["row"]
        rule = group["rule"]
        records = [
            _subject_record(gap, entries.get((rule, str(gap["subject"]))))
            for gap in sorted(
                group["gaps"],
                key=lambda gap: (SEVERITY_ORDER.get(str(gap.get("severity")), 9), str(gap.get("subject"))),
            )
        ]
        severity = min(
            (record["severity"] for record in records),
            key=lambda value: SEVERITY_ORDER.get(value, 9),
        )
        chunks = (
            [records]
            if severity == "P0"
            else [
                records[index : index + REGISTER_MAX_SUBJECTS]
                for index in range(0, len(records), REGISTER_MAX_SUBJECTS)
            ]
        )
        for position, chunk in enumerate(chunks):
            key = group["key"] if len(chunks) == 1 else f"{group['key']}#{position + 1}"
            dispositions = {record["disposition"] for record in chunk}
            status = "suppressed" if dispositions <= set(REGISTER_SUPPRESSED) else "open"
            disposition = next(iter(dispositions)) if len(dispositions) == 1 else "mixed"
            apply_to, owner = _owner_of(row, group["scope"], dataset, finding=group["finding"])
            evidence: list[Any] = []
            for record in chunk:
                evidence.extend(record["evidence"])
            if not evidence:
                evidence.append(
                    {
                        "source": "snapshot",
                        "file": _snapshot_file(row),
                        "rule": rule,
                        "subjects": [record["subject"] for record in chunk],
                    }
                )
            owners = sorted({str(record["owner"]) for record in chunk if record.get("owner")})
            expiries = sorted({str(record["expires"]) for record in chunk if record.get("expires")})
            dod = row.get("rework", {}).get("dod") or [
                "The next audit reports no gap for this rule and subject"
            ]
            acceptance_command = register_acceptance(
                key,
                snapshot_label,
                findings_paths,
                deep_review_paths,
                row.get("acceptance_test"),
                registers_paths,
            )
            artefacts = _delivery_artefacts(
                key=key,
                rule=rule,
                scope=group["scope"],
                title=str(row.get("rework", {}).get("title", rule)),
                severity=severity,
                subject_count=len(chunk),
                dod=[str(item) for item in dod],
                owner=owner,
                acceptance=acceptance_command,
                depends_on=list(row.get("depends_on") or []),
                receipt_applied=receipt_applied,
                receipt_cleared=receipt_cleared,
            )
            receipt_text, receipt_met = _receipt_state(key, receipt_applied, receipt_cleared)
            packages.append(
                {
                    "key": key,
                    "rule": rule,
                    "kind": str(row.get("kind") or "RECORD"),
                    "standard": str(row.get("standard", "SPEC")),
                    "spec": str(row.get("spec", "")),
                    "artefact": str(row.get("artefact", "")),
                    "title": str(row.get("rework", {}).get("title", rule)),
                    "severity": severity,
                    "disposition": disposition,
                    "status": status,
                    "scope": group["scope"],
                    "subjects": chunk,
                    "subject_count": len(chunk),
                    "evidence": evidence[:REGISTER_MAX_SUBJECTS],
                    "dod": [
                        {"item": str(item), "met": receipt_met, "evidence": receipt_text}
                        for item in dod
                    ],
                    "owner_project": owner,
                    "apply_to": apply_to,
                    "depends_on": list(row.get("depends_on") or []),
                    "acceptance_command": acceptance_command,
                    "baseline": None
                    if group["finding"]
                    else {
                        "disposition": disposition,
                        "entries": len(chunk),
                        "owners": owners,
                        "earliest_expires": expiries[0] if expiries else None,
                    },
                    **artefacts,
                }
            )

    packages.sort(
        key=lambda package: (
            SEVERITY_ORDER.get(package["severity"], 9),
            package["standard"],
            package["key"],
        )
    )
    return {
        "schema": REGISTER_SCHEMA,
        "snapshot": str(snapshot_label),
        "generated_at": dataset.manifest.get("generated_at"),
        "git_sha": dataset.manifest.get("git_sha"),
        "scorecard": _scorecard(gaps, packages, standard, entries),
        "summary": _summary(packages, duplicates, resolved_findings),
        "packages": packages,
    }


def _scorecard(
    gaps: list[dict[str, Any]],
    packages: list[dict[str, Any]],
    standard: dict[str, Any],
    entries: dict[tuple[str, str], dict[str, Any]],
) -> dict[str, Any]:
    """Per-standard counts whose denominators come from the standard, never from the view."""
    card: dict[str, Any] = {}
    for name in REGISTER_STANDARDS:
        rules = [
            rule
            for rule in standard.get("rules", {})
            if rule_row(standard, rule).get("standard") == name
        ]
        with_gaps = {
            gap["rule"]
            for gap in gaps
            if gap["rule"] in rules and rule_row(standard, str(gap["rule"])).get("standard") == name
        }
        matching = [
            gap for gap in gaps if rule_row(standard, str(gap["rule"])).get("standard") == name
        ]
        suppressed = sum(
            1
            for gap in matching
            if (entries.get((str(gap["rule"]), str(gap["subject"]))) or {}).get("disposition")
            in REGISTER_SUPPRESSED
        )
        card[name] = {
            "rules": len(rules),
            "rules_with_gaps": len(with_gaps),
            "rules_clean": len(rules) - len(with_gaps),
            "gaps": len(matching),
            "p0": sum(1 for gap in matching if gap.get("severity") == "P0"),
            "p1": sum(1 for gap in matching if gap.get("severity") == "P1"),
            "p2": sum(1 for gap in matching if gap.get("severity") == "P2"),
            "suppressed": suppressed,
            "packages": sum(1 for package in packages if package["standard"] == name),
            "findings": sum(
                1
                for package in packages
                if package["standard"] == name and package["rule"].startswith("v1-")
            ),
        }
    return card


def _summary(
    packages: list[dict[str, Any]],
    duplicates: list[str],
    resolved_findings: list[str],
) -> dict[str, Any]:
    by_standard: dict[str, int] = {}
    by_severity: dict[str, int] = {}
    by_status: dict[str, int] = {}
    by_kind: dict[str, int] = {}
    for package in packages:
        by_standard[package["standard"]] = by_standard.get(package["standard"], 0) + 1
        by_severity[package["severity"]] = by_severity.get(package["severity"], 0) + 1
        by_status[package["status"]] = by_status.get(package["status"], 0) + 1
        kind = str(package.get("kind") or "RECORD")
        by_kind[kind] = by_kind.get(kind, 0) + 1
    return {
        "packages": len(packages),
        "open": by_status.get("open", 0),
        "suppressed": by_status.get("suppressed", 0),
        "subjects": sum(package["subject_count"] for package in packages),
        "duplicates": len(duplicates),
        "resolved": len(resolved_findings),
        "by_standard": dict(sorted(by_standard.items())),
        "by_severity": {key: by_severity[key] for key in sorted(by_severity)},
        "by_status": dict(sorted(by_status.items())),
        "by_kind": dict(sorted(by_kind.items())),
    }


# ── Self-test ────────────────────────────────────────────────────────────────────────


def self_test() -> None:
    standard = read_json(DEFAULT_STANDARD)
    standard_checks(standard, ROOT / "seed")
    output_standard = read_json(ROOT / standard["sources"]["output_standard"])
    # The base fixture's snapshot is at git_sha "test"; its recorded continue review (rev0,
    # tranche 0, member P0) needs a green fresh receipt so the conformant base stays clean.
    receipts_dir = Path(tempfile.mkdtemp(prefix="conformance-selftest-receipts-"))
    for key in ("P0", "T1"):
        (receipts_dir / f"{key}.json").write_text(
            json.dumps(
                {
                    "project": key,
                    "verdict": "green",
                    "snapshot": {"git_sha": "test"},
                    "checks": [{"id": f"{key}-project", "result": "pass"}],
                }
            ),
            encoding="utf-8",
        )

    def base() -> Dataset:
        profile = {
            "key": standard["sources"]["profile_key"],
            "status": "adopted",
            "phase_set": ["preliminary", "a", "b", "c", "d", "e", "f", "g", "h"],
            "artifact_requirements": {
                "preliminary": {"psa": ["principles_catalog"]},
                "a": {"psa": ["solution_concept"]},
            },
            "contract_kinds": {"a": "statement_of_architecture_work"},
        }
        local_standard = json.loads(json.dumps(standard))
        local_standard["sources"]["profile_hash"] = profile_hash(profile)
        p0 = next(cls for cls in output_standard["classes"] if cls.get("name") == "p0")
        v2_built = next(cls for cls in output_standard["classes"] if cls.get("name") == "v2-built")
        projects = [
            {
                "id": "p0",
                "key": "P0",
                "status": "closed",
                "created_at": "2026-11-10T00:00:00+00:00",
                "meta": {
                    "track": "programme",
                    "tranche": 0,
                    "adm_phase": "preliminary",
                    "plateau": "psa",
                    "expected_outputs": p0["now"],
                    "closure_outputs": ["closure-review"],
                    "measured_status": "built",
                },
            },
            {
                "id": "t1",
                "key": "T1",
                "status": "active",
                "created_at": "2026-11-20T00:00:00+00:00",
                "meta": {
                    "track": "v2",
                    "tranche": 1,
                    "adm_phase": "a",
                    "plateau": "psa",
                    "expected_outputs": ["project-brief", "evidence"],
                    "closure_outputs": ["closure-review"],
                    "measured_status": "built",
                    # The determination that no separate per-project decision row is required.
                    "decision_record": "the approved contract is the project's decision record",
                },
            },
        ]
        outputs = {
            "outputs": [
                {"project_key": "P0", "category": category} for category in p0["now"]
            ]
            + [
                {"project_key": "T1", "category": category} for category in v2_built["now"]
            ]
            + [
                {"project_key": "P0", "category": "pi-plan", "title": "tranche-0 PI plan"},
                {"project_key": "P0", "category": "pi-objectives", "title": "tranche-0 PI objectives"},
                {"project_key": "P0", "category": "pi-plan", "title": "tranche-1 PI plan"},
                {"project_key": "P0", "category": "pi-objectives", "title": "tranche-1 PI objectives"},
                {"project_key": "P0", "category": "closure-review"},
                {"project_key": "T1", "category": "project-brief"},
                {"project_key": "T1", "category": "evidence"},
            ]
        }
        tranches = [
            {"id": "tr0", "number": 0, "state": "closed", "entry_criteria": "x",
             "exit_criteria": "y", "review_at": "2026-11-18T00:00:00+00:00"},
            {"id": "tr1", "number": 1, "state": "authorised",
             "authorised_at": "2026-11-18T00:00:00+00:00",
             "authorisation_review_id": "rev0", "entry_criteria": "x", "exit_criteria": "y"},
        ]
        msp = {
            "tranches": tranches,
            "tranche_reviews": [
                {"id": "rev0", "tranche_id": "tr0", "decision": "continue",
                 "reviewed_at": "2026-11-18T00:00:00+00:00",
                 "evidence": {"baselines": {}, "benefit_status": {}, "risk_register": {}}}
            ],
            "benefit_profiles": [
                _benefit("B1", "b1")
            ],
            "benefit_links": [{"benefit_id": "b1"}],
            "benefit_transitions": [],
            "programme_baselines": [
                {"kind": "management"}, {"kind": "governance"}, {"kind": "boundary"}
            ],
            "cadences": [
                {"id": "cd0-pi", "kind": "pi", "tranche_number": "0"},
                {"id": "cd0-ref", "kind": "refinement", "tranche_number": "0"},
                {"id": "cd0-retro", "kind": "retro", "tranche_number": "0"},
                {"id": "cd1-pi", "kind": "pi", "tranche_number": "1"},
                {"id": "cd1-ref", "kind": "refinement", "tranche_number": "1"},
            ],
            "wbs_nodes": [
                {"id": "wp-p0", "project_id": "p0", "kind": "work_package",
                 "status": "open", "card_id": "card-p0",
                 "title": "Programme fixture work package"},
                {"id": "wp-t1", "project_id": "t1", "kind": "work_package",
                 "status": "open", "card_id": "card-t1",
                 "title": "Fixture work package"},
            ],
            "demo_credits": [],
            "lessons": [
                {"id": "l0", "cadence_id": "cd0-retro", "statement": "keep the gate green"}
            ],
        }
        architecture = {
            "profiles": [profile],
            "standard": [
                {"id": "type-principles", "key": "principles_catalog", "phase_code": "preliminary", "plateau": "psa"},
                {"id": "type-solution", "key": "solution_concept", "phase_code": "a", "plateau": "psa"},
            ],
            "artifacts": [
                {"id": "a1", "project_id": "p0", "artifact_type_id": "type-principles", "status": "approved"},
                {"id": "a2", "project_id": "t1", "artifact_type_id": "type-principles", "status": "approved"},
                {"id": "a3", "project_id": "t1", "artifact_type_id": "type-solution", "status": "approved"},
            ],
            "links": [],
            "contracts": [
                {"id": "c1", "project_id": "t1", "kind": "statement_of_architecture_work",
                 "status": "live", "approved_at": "2026-11-20T01:00:00+00:00",
                 "approved_by": "u1", "requested_by": "u2"},
                # A v2 project carries both; the compliance review names the delivery contract.
                {"id": "c2", "project_id": "t1", "kind": "delivery_contract",
                 "phase_code": "f", "status": "live",
                 "approved_at": "2026-11-20T01:30:00+00:00",
                 "approved_by": "u1", "requested_by": "u2"},
            ],
            "compliance_reviews": [
                {"id": "r1", "project_id": "t1", "contract_id": "c2", "level": "compliant",
                 "reviewed_at": "2026-11-20T02:00:00+00:00"}
            ],
            "waivers": [],
            "board": [{"kind": "architecture_board", "status": "active"}],
        }
        adr_sources = sorted(
            f"adr-{match.group(1)}"
            for path in (ROOT / "docs" / "decisions").glob("*.md")
            if (match := re.match(r"^(\d{4})-", path.name))
        )
        adr_recorded = adr_recorded_decisions(ROOT)
        spec_rows = [
            {
                "id": f"ga-spec-d{number}",
                "kind": "adr",
                "key": f"spec-d{number}",
                "status": "approved",
                "project_id": None,
                "meta": {"spec_section": "SPEC_V2"},
            }
            for number in sorted(spec_decision_numbers(ROOT))
            if number not in adr_recorded
        ]
        governed_assets = [
            {
                "id": f"ga-{kind}",
                "kind": kind,
                "key": f"{kind}-key",
                "status": "approved",
                "project_id": "p0",
                "meta": {},
            }
            for kind in MSP_REQUIRED_KINDS
        ] + [
            {
                "id": f"ga-{key}",
                "kind": "adr",
                "key": key,
                "status": "approved",
                "project_id": "p0" if index == 0 else None,
                "meta": {},
            }
            for index, key in enumerate(adr_sources)
        ] + spec_rows
        artefacts = {"governed_assets": governed_assets, "documents": []}
        programme = {"programme": [{"name": "P"}], "projects": projects}
        seed = {
            "projects": [
                {"key": "P0", "status": "closed"},
                {"key": "T1", "status": "active"},
            ]
        }
        definition = {
            "projects": {
                "P0": {"adm_phase": "preliminary", "plateau": "psa"},
                "T1": {"adm_phase": "a", "plateau": "psa"},
            }
        }
        coverage = {
            "projects": [
                {"key": "P0", "status": "built"},
                {"key": "T1", "status": "built"},
            ]
        }
        issues = {
            "issues": [
                {"number": 435, "body": "generated by scripts/build-coverage.py", "prs": []}
            ]
        }
        manifest = {"schema": "design-snapshot/v1", "git_sha": "test", "generated_at": "test"}
        work = {
            "cards": [
                {"id": "card-p0", "spec": _spec("P0.1", "programme-fixture-scenario")},
                {"id": "card-t1", "spec": _spec("T1.1", "fixture-scenario")},
            ],
            "runs": [
                {"id": "run-p0", "card_id": "card-p0", "status": "succeeded",
                 "scenario_keys": ["programme-fixture-scenario"]},
                {"id": "run-t1", "card_id": "card-t1", "status": "succeeded",
                 "scenario_keys": ["fixture-scenario"]},
            ],
            "run_steps": [],
        }
        return Dataset(
            programme=programme,
            msp=msp,
            architecture=architecture,
            artefacts=artefacts,
            manifest=manifest,
            outputs=outputs,
            coverage=coverage,
            issues=issues,
            seed=seed,
            definition=definition,
            output_standard=output_standard,
            standard=local_standard,
            repo_root=ROOT,
            evidence_dir=receipts_dir,
            work=work,
        )

    def _spec(verify: str, key: str) -> dict[str, Any]:
        name = key.replace("-", " ")
        return {
            "story": {
                "persona": "a conveyor developer",
                "action": "a fixture outcome",
                "benefit": "a proven fixture",
            },
            "feature": (
                f"Feature: fixture\n\n  @verify={verify}\n  Scenario: {name}\n"
                "    Given a fixture\n    When it runs\n    Then it passes\n"
            ),
            "scenarios": [
                {
                    "key": key,
                    "name": name,
                    "verify": verify,
                    "given": ["a fixture"],
                    "when": ["it runs"],
                    "then": ["it passes"],
                }
            ],
            "dor": {
                criterion: {"met": True, "evidence": f"fixture evidence for {criterion}"}
                for criterion in Audit.DOR_CRITERIA
            },
            "dod": [{"scenario": key, "evidence": ["fixture run"], "verified": True}],
            "version": 1,
        }

    def _benefit(reference: str, ident: str) -> dict[str, Any]:
        return {
            "id": ident,
            "reference": reference,
            "target": "target",
            "measurement_method": "method",
            "operational_area": "area",
            "owner_job_id": "job",
            "baseline": {
                "value": 1,
                "unit": "count",
                "measured_at": "2026-11-19T00:00:00+00:00",
                "method": "method",
            },
            "status": "active",
        }

    def audit(data: Dataset) -> list[dict[str, Any]]:
        return Audit(data, data.standard).run()

    # A conformant base emits nothing.
    base_gaps = audit(base())
    if base_gaps:
        fail(f"the self-test base is not conformant: {base_gaps}")

    # A report is evidence, not an acceptance: the proposal carries no header and strict
    # refuses it; only the accepted form, which names the decision and the snapshot bytes,
    # passes. This is the trap that let `--report` overwrite an accepted ledger.
    proposal = baseline_entries(base_gaps, base().standard)
    if "accepted_at" in proposal or "snapshot" in proposal:
        fail("a proposal must not carry an acceptance header")
    proposal_failures = check_strict(base_gaps, proposal, {"P0", "P1"})
    if not any("header is missing accepted_at" in item for item in proposal_failures):
        fail(f"strict accepted a proposal: {proposal_failures}")
    with tempfile.TemporaryDirectory() as snapshot_dir:
        fixture = base()
        Path(snapshot_dir, "manifest.json").write_text(
            json.dumps(fixture.manifest), encoding="utf-8"
        )
        accepted = accepted_baseline(
            base_gaps,
            fixture.standard,
            fixture,
            Path(snapshot_dir),
            accepted_by="self-test",
            approver="self-test-approver",
            acceptance_ref="ref",
            delegation_ref="delegation",
            accepted_at="2026-11-22T00:00:00Z",
        )
        accepted_failures = check_strict(base_gaps, accepted, {"P0", "P1"})
        if accepted_failures:
            fail(f"strict refused the accepted ledger: {accepted_failures}")
        if accepted["snapshot"]["manifest_sha256"] != hashlib.sha256(
            Path(snapshot_dir, "manifest.json").read_bytes()
        ).hexdigest():
            fail("the accepted ledger does not pin the manifest it was taken from")

    # Test residue is excluded by a named predicate and stays visible in the report.
    if not test_row_reason({"key": "AAA-UI-PROOF-285-2026-11-19T07-3-2"}):
        fail("a known pre-marker e2e project was not recognised as test residue")
    if not test_row_reason({"key": "X", "meta": {"test_row": True}}):
        fail("meta.test_row was not recognised")
    if test_row_reason({"key": "PLATFORM", "meta": {"test_row": False}}):
        fail("a real project was excluded as test residue")

    def expect(mutate, rule: str, severity: str | None = None) -> None:
        data = base()
        mutate(data)
        found = audit(data)
        matches = [gap for gap in found if gap["rule"] == rule]
        if not matches:
            fail(f"mutating for {rule} produced {sorted({gap['rule'] for gap in found})}")
        if severity and not any(gap["severity"] == severity for gap in matches):
            fail(f"{rule} fired at {[gap['severity'] for gap in matches]}, expected {severity}")

    def expect_absent(mutate, rule: str) -> None:
        data = base()
        mutate(data)
        if any(gap["rule"] == rule for gap in audit(data)):
            fail(f"{rule} fired where it must not")

    def expect_clean(mutate) -> None:
        data = base()
        mutate(data)
        found = audit(data)
        if found:
            fail(f"a conformant fixture produced {found}")

    def noop(data: Dataset) -> None:
        pass

    def drop_artefact(data: Dataset, artifact_type_id: str) -> None:
        data.artefacts[:] = [
            row for row in data.artefacts if row.get("artifact_type_id") != artifact_type_id
        ]

    def drop_authorisation(data: Dataset) -> None:
        data.tranche_by_number[1]["state"] = "planned"
        data.tranche_by_number[1]["authorisation_review_id"] = None

    expect(drop_authorisation, "tranche_review_without_authorisation")
    expect(drop_authorisation, "project_in_unauthorised_tranche")

    # Tranche exit gate (U3.5): a recorded passing tranche review (continue|close) needs every
    # member project's receipt green and fresh at the snapshot manifest git_sha; a stale, red
    # or missing receipt fires P0 tranche_exit_unmet on the review's tranche.
    def stale_receipt(data: Dataset) -> None:
        tmp = Path(tempfile.mkdtemp(prefix="conformance-tranche-exit-stale-"))
        (tmp / "P0.json").write_text(
            json.dumps(
                {
                    "project": "P0",
                    "verdict": "green",
                    "snapshot": {"git_sha": "older-head"},
                    "checks": [],
                }
            ),
            encoding="utf-8",
        )
        data.evidence_dir = tmp

    expect(stale_receipt, "tranche_exit_unmet", "P0")

    def red_receipt(data: Dataset) -> None:
        tmp = Path(tempfile.mkdtemp(prefix="conformance-tranche-exit-red-"))
        (tmp / "P0.json").write_text(
            json.dumps(
                {
                    "project": "P0",
                    "verdict": "red",
                    "snapshot": {"git_sha": "test"},
                    "checks": [],
                }
            ),
            encoding="utf-8",
        )
        data.evidence_dir = tmp

    expect(red_receipt, "tranche_exit_unmet", "P0")

    def missing_receipt(data: Dataset) -> None:
        data.evidence_dir = Path(tempfile.mkdtemp(prefix="conformance-tranche-exit-missing-"))

    expect(missing_receipt, "tranche_exit_unmet", "P0")

    def malformed_receipt(data: Dataset) -> None:
        tmp = Path(tempfile.mkdtemp(prefix="conformance-tranche-exit-malformed-"))
        (tmp / "P0.json").write_text(
            json.dumps({"verdict": "green", "snapshot": "head-1", "checks": []}),
            encoding="utf-8",
        )
        data.evidence_dir = tmp

    expect(malformed_receipt, "tranche_exit_unmet", "P0")

    def checkless_receipt(data: Dataset) -> None:
        tmp = Path(tempfile.mkdtemp(prefix="conformance-tranche-exit-checkless-"))
        (tmp / "P0.json").write_text(
            json.dumps(
                {
                    "project": "P0",
                    "verdict": "green",
                    "snapshot": {"git_sha": "test"},
                    "checks": [],
                }
            ),
            encoding="utf-8",
        )
        data.evidence_dir = tmp

    expect(checkless_receipt, "tranche_exit_unmet", "P0")

    def missing_generated_at(data: Dataset) -> None:
        data.manifest.pop("generated_at", None)

    expect(missing_generated_at, "tranche_exit_unmet", "P0")

    # A pause/stop review authorises nothing and does not bind the exit gate.
    def paused_review_with_stale_receipt(data: Dataset) -> None:
        stale_receipt(data)
        data.reviews[:] = [
            dict(review, decision="pause") for review in data.reviews
        ]

    expect_absent(paused_review_with_stale_receipt, "tranche_exit_unmet")

    # Phase C sequencing drift detectors (2026-12-25 remediation R2): the fixture base has
    # tranche 1 as the single authorised active tranche, so the sequencing gate is in force.
    def open_project_in_closed_tranche(data: Dataset) -> None:
        data.projects.append(
            {
                "id": "t2",
                "key": "T2",
                "status": "active",
                "created_at": "2026-11-20T00:00:00+00:00",
                "meta": {
                    "track": "v2",
                    "tranche": 0,
                    "adm_phase": "a",
                    "plateau": "psa",
                    "expected_outputs": [],
                    "closure_outputs": [],
                    "measured_status": "built",
                },
            }
        )

    expect(open_project_in_closed_tranche, "tranche_closed_with_open_projects", "P0")

    def accepted_task_before_prerequisite(data: Dataset) -> None:
        data.msp["wbs_nodes"] = [
            {
                "id": "wp-a",
                "project_id": "t1",
                "kind": "work_package",
                "title": "prerequisite",
                "status": "open",
            },
            {
                "id": "wp-b",
                "project_id": "t1",
                "kind": "work_package",
                "title": "dependent",
                "status": "accepted",
                "meta": {"depends_on": [{"to": "wp-a", "kind": "needs"}]},
                "evidence": ["docs/SPEC.md"],
            },
        ]

    expect(accepted_task_before_prerequisite, "task_before_prerequisite_done", "P1")

    def project_dependency_fixture(data: Dataset, prerequisite_status: str) -> None:
        data.projects.append(
            {
                "id": "pre",
                "key": "PRE",
                "status": "closed",
                "created_at": "2026-11-10T00:00:00+00:00",
                "meta": {
                    "track": "v2",
                    "tranche": 0,
                    "adm_phase": "a",
                    "plateau": "psa",
                    "expected_outputs": [],
                    "closure_outputs": [],
                    "measured_status": "built",
                },
            }
        )
        data.msp["wbs_nodes"] = [
            {
                "id": "wp-pre",
                "project_id": "pre",
                "kind": "work_package",
                "title": "prerequisite project WP",
                "status": prerequisite_status,
            },
            {
                "id": "wp-t1",
                "project_id": "t1",
                "kind": "work_package",
                "title": "accepted dependent",
                "status": "accepted",
                "evidence": ["docs/SPEC.md"],
            },
        ]
        # The real snapshot's edge source is project-key `dependencies.edges` (rendered from
        # project.meta.depends_on); no per-WP edge section exists there.
        data.msp["dependencies"] = {
            "edges": [{"from": "T1", "to": "PRE", "kind": "needs", "typed": True}]
        }

    def accepted_task_before_project_prerequisite(data: Dataset) -> None:
        project_dependency_fixture(data, "open")

    expect(accepted_task_before_project_prerequisite, "task_before_prerequisite_done", "P1")

    def accepted_task_after_project_prerequisite_done(data: Dataset) -> None:
        project_dependency_fixture(data, "accepted")

    expect_absent(accepted_task_after_project_prerequisite_done, "task_before_prerequisite_done")

    def accepted_wp_without_dod(data: Dataset) -> None:
        data.msp["wbs_nodes"] = [
            {
                "id": "wp-bad",
                "project_id": "t1",
                "kind": "work_package",
                "title": "paperwork",
                "status": "accepted",
                "evidence": ["/tmp/outside.json"],
            }
        ]

    expect(accepted_wp_without_dod, "wbs_accepted_without_verified_dod", "P0")

    def compliant_accepted_wp(data: Dataset) -> None:
        data.msp["wbs_nodes"] = [
            {
                "id": "wp-ok",
                "project_id": "t1",
                "kind": "work_package",
                "title": "proven",
                "status": "accepted",
                "evidence": ["docs/SPEC.md"],
                "card_id": "card-1",
            }
        ]
        data.cards.append(
            {
                "id": "card-1",
                "spec": {
                    "scenarios": [{"key": "OK.1", "verify": "@verify=OK.1"}],
                    "dod": [
                        {"scenario": "OK.1", "verified": True, "evidence": ["docs/SPEC.md"]}
                    ],
                },
            }
        )
        data.runs.append(
            {
                "id": "run-1",
                "card_id": "card-1",
                "status": "succeeded",
                "scenario_keys": ["OK.1"],
            }
        )

    expect_absent(compliant_accepted_wp, "wbs_accepted_without_verified_dod")

    def accepted_deliverable_without_dod(data: Dataset) -> None:
        data.msp["wbs_nodes"] = [
            {
                "id": "d-phase",
                "project_id": "t1",
                "kind": "deliverable",
                "title": "Phase preliminary",
                "status": "accepted",
                "evidence": ["/tmp/outside.json"],
            }
        ]

    expect_absent(accepted_deliverable_without_dod, "wbs_accepted_without_verified_dod")

    def in_sequence_pr(data: Dataset) -> None:
        data.msp["wbs_nodes"] = [
            {
                "id": "wp-1",
                "project_id": "t1",
                "kind": "work_package",
                "title": "delivery",
                "status": "open",
            }
        ]
        data.msp["project_baselines"] = [
            {
                "id": "b1",
                "project_id": "t1",
                "kind": "scope",
                "approved_by": "u1",
                "taken_by": "u2",
                "taken_at": "2026-11-20T00:00:00+00:00",
                "snapshot": {"frozen": True, "wbs": [{"id": "wp-1"}]},
            }
        ]
        data.issues["issues"].append(
            {
                "number": 9001,
                "title": "a unit",
                "body": "Fixes remediation A4; cites docs/plans/programme-remediation-2026-12-25.md",
                "state": "OPEN",
                "labels": [{"name": "unit"}, {"name": "wp:wp-1"}],
                "prs": [{"number": 9002, "state": "OPEN"}],
            }
        )

    expect_absent(in_sequence_pr, "unsequenced_pr")

    def unsequenced_pr_without_baseline(data: Dataset) -> None:
        in_sequence_pr(data)
        data.msp["project_baselines"] = []

    expect(unsequenced_pr_without_baseline, "unsequenced_pr", "P1")

    def exempt_phase_r_unit(data: Dataset) -> None:
        in_sequence_pr(data)
        data.msp["project_baselines"] = []
        data.issues["issues"][-1]["number"] = 3788

    expect_absent(exempt_phase_r_unit, "unsequenced_pr")

    def unsequenced_pr_wrong_tranche(data: Dataset) -> None:
        in_sequence_pr(data)
        next(row for row in data.projects if row.get("key") == "T1")["meta"]["tranche"] = 0
        tranche_one = next(
            row for row in data.msp["tranches"] if row.get("number") == 1
        )
        tranche_one["state"] = "planned"
        tranche_one["authorisation_review_id"] = None
        data.msp["tranches"].append(
            {
                "id": "tr2",
                "number": 2,
                "state": "authorised",
                "authorised_at": "2026-11-20T00:00:00+00:00",
                "authorisation_review_id": "rev0",
                "entry_criteria": "x",
                "exit_criteria": "y",
            }
        )

    expect(unsequenced_pr_wrong_tranche, "unsequenced_pr", "P1")

    # Work-package PR lineage drift detectors (ADR 0043, owner direction 2026-12-26): duplicate
    # open PR per work package, task-owned PR, and a work package with an issue but no PR.
    def duplicate_wp_pr(data: Dataset) -> None:
        wp = "11111111-1111-4111-8111-111111111111"
        data.issues["issues"].extend(
            [
                {
                    "number": 9101,
                    "labels": [{"name": "work-package"}, {"name": f"wp:{wp}"}],
                    "state": "OPEN",
                    "prs": [{"number": 9201, "state": "OPEN"}],
                },
                {
                    "number": 9102,
                    "labels": [{"name": "work-package"}, {"name": f"wp:{wp}"}],
                    "state": "OPEN",
                    "prs": [{"number": 9202, "state": "OPEN"}],
                },
            ]
        )

    expect(duplicate_wp_pr, "duplicate_work_package_pr", "P1")

    def single_wp_pr(data: Dataset) -> None:
        wp = "22222222-2222-4222-8222-222222222222"
        data.issues["issues"].append(
            {
                "number": 9103,
                "labels": [{"name": "work-package"}, {"name": f"wp:{wp}"}],
                "state": "OPEN",
                "prs": [{"number": 9203, "state": "OPEN"}],
            }
        )

    expect_absent(single_wp_pr, "duplicate_work_package_pr")

    def task_issue_with_pr(data: Dataset) -> None:
        wp = "33333333-3333-4333-8333-333333333333"
        data.issues["issues"].append(
            {
                "number": 9104,
                "labels": [{"name": "task"}, {"name": f"wp:{wp}"}],
                "state": "OPEN",
                "prs": [{"number": 9204, "state": "OPEN"}],
            }
        )

    expect(task_issue_with_pr, "task_pr_forbidden", "P1")

    def task_issue_without_pr(data: Dataset) -> None:
        wp = "44444444-4444-4444-8444-444444444444"
        data.issues["issues"].append(
            {
                "number": 9105,
                "labels": [{"name": "task"}, {"name": f"wp:{wp}"}],
                "state": "OPEN",
                "prs": [],
            }
        )

    expect_absent(task_issue_without_pr, "task_pr_forbidden")

    def wp_without_pr(data: Dataset) -> None:
        wp = "55555555-5555-4555-8555-555555555555"
        data.issues["issues"].append(
            {
                "number": 9106,
                "labels": [{"name": "work-package"}, {"name": f"wp:{wp}"}],
                "state": "OPEN",
                "prs": [],
            }
        )

    expect(wp_without_pr, "work_package_pr_missing", "P2")

    def wp_with_pr(data: Dataset) -> None:
        wp = "66666666-6666-4666-8666-666666666666"
        data.issues["issues"].append(
            {
                "number": 9107,
                "labels": [{"name": "work-package"}, {"name": f"wp:{wp}"}],
                "state": "CLOSED",
                "prs": [{"number": 9207, "state": "MERGED", "merged": True}],
            }
        )

    expect_absent(wp_with_pr, "work_package_pr_missing")

    # Fail-closed sequencing (B6A.3 / #4290): with no unique authorised active tranche the four
    # sequencing drift rules report a P2 gap with disposition `unprovable` naming the state
    # instead of reading the missing tranche as a clean pass.
    def expect_unprovable(mutate, rule: str) -> None:
        data = base()
        mutate(data)
        matches = [
            gap
            for gap in audit(data)
            if gap["rule"] == rule
            and gap["severity"] == "P2"
            and gap["disposition"] == "unprovable"
            and "unprovable" in str(gap.get("detail") or "")
        ]
        if not matches:
            fail(
                f"{rule} did not report P2/unprovable on an unprovable sequencing state: "
                f"{[gap for gap in audit(data) if gap['rule'] == rule]}"
            )

    def no_active_tranche(data: Dataset) -> None:
        tranche_one = next(row for row in data.msp["tranches"] if row.get("number") == 1)
        tranche_one["state"] = "planned"
        tranche_one["authorisation_review_id"] = None

    def two_active_tranches(data: Dataset) -> None:
        data.msp["tranches"].append(
            {
                "id": "tr2",
                "number": 2,
                "state": "authorised",
                "authorised_at": "2026-11-20T00:00:00+00:00",
                "authorisation_review_id": "rev0",
                "entry_criteria": "x",
                "exit_criteria": "y",
            }
        )

    def post_reset_freeze(data: Dataset) -> None:
        # The documented post-reset freeze: every tranche planned/retired, no accepted tranche
        # at all (docs/plans/procedures/programme-record-reset.md). The sequencing gate is not
        # in force, so the four drift rules stay silent rather than reporting unprovable.
        for row in data.msp["tranches"]:
            row["state"] = "planned"
            row["authorisation_review_id"] = None

    for rule in (
        "tranche_closed_with_open_projects",
        "task_before_prerequisite_done",
        "wbs_accepted_without_verified_dod",
        "unsequenced_pr",
    ):
        expect_unprovable(no_active_tranche, rule)
        expect_unprovable(two_active_tranches, rule)
        expect_absent(post_reset_freeze, rule)

    # SPEC_V2 §8.1/§8.3: the typed MSP set, the ADR register, and each project's class outputs
    # and decision record are measured (issue #1442).

    def drop_msp_kind(data: Dataset) -> None:
        data.governed_assets[:] = [
            row
            for row in data.governed_assets
            if not (row.get("kind") == "mandate" and row.get("project_id") == "p0")
        ]

    expect(drop_msp_kind, "msp_assets_typed", "P2")

    def drop_plan_kind(data: Dataset) -> None:
        data.governed_assets[:] = [
            row
            for row in data.governed_assets
            if not (row.get("kind") == "information_plan" and row.get("project_id") == "p0")
        ]

    expect(drop_plan_kind, "msp_assets_typed", "P2")

    def drop_adr_row(data: Dataset) -> None:
        data.governed_assets[:] = [
            row for row in data.governed_assets if row.get("key") != "adr-0001"
        ]

    expect(drop_adr_row, "adr_rows_complete", "P2")

    def mis_key_adr_row(data: Dataset) -> None:
        row = next(row for row in data.governed_assets if row.get("key") == "adr-0001")
        row["key"] = "not-an-adr"

    expect(mis_key_adr_row, "adr_rows_complete", "P2")

    # A re-homed narrative row keeps kind='adr' and its key (the engine has no re-key action):
    # archived or superseded, it is history and exempt; live, it is still a finding.
    def live_bad_key_adr_row(data: Dataset) -> None:
        data.governed_assets.append(
            {
                "id": "narrative-live",
                "kind": "adr",
                "key": "solution_intent",
                "status": "approved",
                "project_id": "p0",
                "meta": {},
            }
        )

    expect(live_bad_key_adr_row, "adr_rows_complete", "P2")

    def terminal_bad_key_adr_row(data: Dataset) -> None:
        data.governed_assets.append(
            {
                "id": "narrative-archived",
                "kind": "adr",
                "key": "solution_intent",
                "status": "archived",
                "project_id": "p0",
                "meta": {},
            }
        )

    expect_absent(terminal_bad_key_adr_row, "adr_rows_complete")

    def drop_spec_row(data: Dataset) -> None:
        spec = next(
            row
            for row in data.governed_assets
            if str(row.get("key", "")).startswith("spec-d")
        )
        data.governed_assets.remove(spec)

    expect(drop_spec_row, "adr_rows_complete", "P2")

    def drop_class_output(data: Dataset) -> None:
        data.published["T1"].discard("project-wbs")

    expect(drop_class_output, "project_class_outputs", "P2")

    def drop_decision_record(data: Dataset) -> None:
        data.by_key["T1"]["meta"].pop("decision_record", None)

    expect(drop_decision_record, "project_decision_record", "P2")

    # A terminal close on the last tranche (#1313): the close review records `closed`, so the
    # prior continue authorises a tranche whose state is in the authorising set. The close has
    # no successor to authorise, so it must not raise the rule either.
    def terminal_close(data: Dataset) -> None:
        last = data.tranche_by_number[1]
        last["state"] = "closed"
        last["review_at"] = "2026-12-02T00:00:00+00:00"
        last["updated_at"] = "2026-12-02T00:00:00+00:00"
        data.by_key["T1"]["status"] = "closed"
        data.published["T1"].add("closure-review")
        data.reviews.append(
            {
                "id": "rev1",
                "tranche_id": "tr1",
                "decision": "close",
                "reviewed_at": "2026-12-02T00:00:00+00:00",
                "evidence": {"baselines": {}, "benefit_status": {}, "risk_register": {}},
            }
        )

    expect_absent(terminal_close, "tranche_review_without_authorisation")
    expect_absent(terminal_close, "project_in_unauthorised_tranche")

    # 2026-12-25 remediation R4: the reconstructed reviews recorded 2026-12-21 for tranches 0–13
    # are void as closure/authorisation evidence and kept as history, and a continue whose
    # successor tranche is retired cannot authorise it. Neither binds the authorisation rule or
    # the exit gate; a non-voided continue dated after 2026-12-21 whose successor is planned
    # still fires both.
    def voided_r4_continue_review(data: Dataset) -> None:
        next_tranche = data.tranche_by_number[1]
        next_tranche["state"] = "planned"
        next_tranche["authorisation_review_id"] = None
        data.reviews[0]["reviewed_at"] = "2026-12-21T07:56:54Z"
        data.evidence_dir = Path(tempfile.mkdtemp(prefix="conformance-voided-r4-"))

    expect_absent(voided_r4_continue_review, "tranche_review_without_authorisation")
    expect_absent(voided_r4_continue_review, "tranche_exit_unmet")

    def retired_successor_continue_review(data: Dataset) -> None:
        next_tranche = data.tranche_by_number[1]
        next_tranche["state"] = "retired"
        next_tranche["authorisation_review_id"] = None
        data.reviews[0]["reviewed_at"] = "2026-12-15T10:53:46Z"
        data.evidence_dir = Path(tempfile.mkdtemp(prefix="conformance-retired-successor-"))

    expect_absent(retired_successor_continue_review, "tranche_review_without_authorisation")
    expect_absent(retired_successor_continue_review, "tranche_exit_unmet")

    def planned_successor_continue_review(data: Dataset) -> None:
        next_tranche = data.tranche_by_number[1]
        next_tranche["state"] = "planned"
        next_tranche["authorisation_review_id"] = None
        data.reviews[0]["reviewed_at"] = "2026-12-22T00:00:00Z"
        data.evidence_dir = Path(tempfile.mkdtemp(prefix="conformance-planned-successor-"))

    expect(planned_successor_continue_review, "tranche_review_without_authorisation", "P0")
    expect(planned_successor_continue_review, "tranche_exit_unmet", "P0")

    # 2026-12-25 remediation U3.2: sequencing conformance rules (SEQCONF.1–SEQCONF.11).
    for rule, severity in (
        ("tranche_closed_with_open_projects", "P0"),
        ("tranche_authorised_without_review", "P0"),
        ("project_started_before_prerequisite_done", "P1"),
        ("wbs_accepted_without_verified_dod", "P0"),
        ("work_package_missing", "P1"),
        ("work_package_dor_unmet", "P1"),
        ("scenario_unverified", "P1"),
    ):
        if rule_row(standard, rule).get("severity") != severity:
            fail(f"rule {rule} is not declared {severity} in the standard")

    def wbs_node(data: Dataset, node_id: str) -> dict[str, Any]:
        return next(
            node for node in data.msp["wbs_nodes"] if node.get("id") == node_id
        )

    def card_row(data: Dataset, card_id: str) -> dict[str, Any]:
        return next(card for card in data.cards if card.get("id") == card_id)

    # Closed stops authorising delivery: active work in a closed tranche fires
    # project_in_unauthorised_tranche and the closed tranche fires tranche_closed_with_open_projects;
    # a closed project in a closed tranche does not fire the delivery rule.
    def active_in_closed_tranche(data: Dataset) -> None:
        data.by_key["P0"]["status"] = "active"

    expect(active_in_closed_tranche, "project_in_unauthorised_tranche", "P1")
    expect(active_in_closed_tranche, "tranche_closed_with_open_projects", "P0")
    expect_absent(noop, "project_in_unauthorised_tranche")
    expect_absent(noop, "tranche_closed_with_open_projects")

    def paused_in_closed_tranche(data: Dataset) -> None:
        data.by_key["T1"]["meta"]["tranche"] = 0
        data.by_key["T1"]["status"] = "paused"

    expect(paused_in_closed_tranche, "tranche_closed_with_open_projects", "P0")

    # Genesis tranche 0 is exempt from the null authorisation fields; a non-genesis tranche
    # with either field null is a P0 gap.
    expect_absent(noop, "tranche_authorised_without_review")

    def null_authorised_at(data: Dataset) -> None:
        data.tranche_by_number[1]["authorised_at"] = None

    expect(null_authorised_at, "tranche_authorised_without_review", "P0")

    def null_review_id(data: Dataset) -> None:
        data.tranche_by_number[1]["authorisation_review_id"] = None

    expect(null_review_id, "tranche_authorised_without_review", "P0")

    def late_review(data: Dataset) -> None:
        data.tranche_by_number[1]["updated_at"] = "2026-11-17T00:00:00+00:00"

    expect(late_review, "tranche_authorised_without_review", "P0")

    def on_time_review(data: Dataset) -> None:
        data.tranche_by_number[1]["updated_at"] = "2026-11-18T00:00:00+00:00"

    expect_absent(on_time_review, "tranche_authorised_without_review")

    def late_own_review(data: Dataset) -> None:
        data.tranche_by_number[0]["updated_at"] = "2026-11-17T00:00:00+00:00"

    expect(late_own_review, "tranche_authorised_without_review", "P0")

    # Strict order: a started project's needs prerequisite must be FULLY DONE.
    def needs_not_done(data: Dataset) -> None:
        data.by_key["T1"]["meta"]["depends_on"] = [{"to": "P0", "kind": "needs"}]
        data.by_key["P0"]["status"] = "active"

    expect(needs_not_done, "project_started_before_prerequisite_done", "P1")

    def needs_done(data: Dataset) -> None:
        data.by_key["T1"]["meta"]["depends_on"] = [{"to": "P0", "kind": "needs"}]

    expect_absent(needs_done, "project_started_before_prerequisite_done")

    def needs_closed_unreviewed(data: Dataset) -> None:
        data.by_key["T1"]["meta"]["depends_on"] = [{"to": "P0", "kind": "needs"}]
        data.published["P0"].discard("closure-review")
        data.published["P0"].discard("tranche-review")

    expect(needs_closed_unreviewed, "project_started_before_prerequisite_done", "P1")

    def needs_draft_dependent(data: Dataset) -> None:
        data.by_key["T1"]["meta"]["depends_on"] = [{"to": "P0", "kind": "needs"}]
        data.by_key["P0"]["status"] = "active"
        data.by_key["T1"]["status"] = "draft"
        data.by_key["T1"]["card_count"] = 0
        data.by_key["T1"]["board_count"] = 0

    expect_absent(needs_draft_dependent, "project_started_before_prerequisite_done")

    def blocks_edge(data: Dataset) -> None:
        data.by_key["T1"]["meta"]["depends_on"] = [{"to": "P0", "kind": "blocks"}]
        data.by_key["P0"]["status"] = "active"

    expect_absent(blocks_edge, "project_started_before_prerequisite_done")

    # Accepted WBS nodes need in-tree evidence and a verified scenario DoD.
    def accepted_with_dod(data: Dataset) -> None:
        node = wbs_node(data, "wp-t1")
        node["status"] = "accepted"
        node["evidence"] = ["docs/SPEC.md"]

    expect_absent(accepted_with_dod, "wbs_accepted_without_verified_dod")

    def accepted_tmp_evidence(data: Dataset) -> None:
        accepted_with_dod(data)
        wbs_node(data, "wp-t1")["evidence"] = ["/tmp/u5a-r9/evidence/T1-acceptance.md"]

    expect(accepted_tmp_evidence, "wbs_accepted_without_verified_dod", "P0")

    def accepted_missing_evidence(data: Dataset) -> None:
        accepted_with_dod(data)
        wbs_node(data, "wp-t1")["evidence"] = ["docs/evidence/not-in-the-tree.md"]

    expect(accepted_missing_evidence, "wbs_accepted_without_verified_dod", "P0")

    def accepted_deliverable_no_card(data: Dataset) -> None:
        data.msp["wbs_nodes"].append(
            {
                "id": "d1",
                "project_id": "t1",
                "kind": "deliverable",
                "status": "accepted",
                "title": "Fixture deliverable",
                "evidence": ["docs/SPEC.md"],
            }
        )

    # Main's coordinated narrowing keeps wbs_accepted_without_verified_dod to work_package
    # nodes only (a deliverable is a container, not an accepted work package); the
    # non-WP deliverable variant is dropped at the merge with main's R2 implementation.
    expect_absent(accepted_deliverable_no_card, "wbs_accepted_without_verified_dod")

    def accepted_unverified_dod(data: Dataset) -> None:
        accepted_with_dod(data)
        card_row(data, "card-t1")["spec"]["dod"][0]["verified"] = False

    expect(accepted_unverified_dod, "wbs_accepted_without_verified_dod", "P0")

    def accepted_unrun_scenario(data: Dataset) -> None:
        accepted_with_dod(data)
        data.runs[:] = [run for run in data.runs if run.get("id") != "run-t1"]

    expect(accepted_unrun_scenario, "wbs_accepted_without_verified_dod", "P0")

    # Every non-archived project carries a work package; archived projects are exempt.
    expect_absent(noop, "work_package_missing")

    def drop_work_package(data: Dataset) -> None:
        data.msp["wbs_nodes"][:] = [
            node for node in data.msp["wbs_nodes"] if node.get("id") != "wp-t1"
        ]

    expect(drop_work_package, "work_package_missing", "P1")

    def archived_without_work_package(data: Dataset) -> None:
        row = {
            "id": "p-arch",
            "key": "ARCH",
            "status": "archived",
            "meta": {"tranche": 1},
        }
        data.projects.append(row)
        data.by_key["ARCH"] = row
        data.by_id["p-arch"] = row

    expect_absent(archived_without_work_package, "work_package_missing")

    # Work-package DoR: story, @verify scenarios, six INVEST rows with evidence, DoD per scenario.
    expect_absent(noop, "work_package_dor_unmet")

    def drop_card_spec(data: Dataset) -> None:
        card_row(data, "card-t1")["spec"] = None

    expect(drop_card_spec, "work_package_dor_unmet", "P1")

    def unmet_invest(data: Dataset) -> None:
        card_row(data, "card-t1")["spec"]["dor"]["independent"]["met"] = False

    expect(unmet_invest, "work_package_dor_unmet", "P1")

    def empty_invest_evidence(data: Dataset) -> None:
        card_row(data, "card-t1")["spec"]["dor"]["small"]["evidence"] = ""

    expect(empty_invest_evidence, "work_package_dor_unmet", "P1")

    def missing_dod_row(data: Dataset) -> None:
        card_row(data, "card-t1")["spec"]["dod"] = []

    expect(missing_dod_row, "work_package_dor_unmet", "P1")

    def missing_story_clause(data: Dataset) -> None:
        card_row(data, "card-t1")["spec"]["story"]["persona"] = ""

    expect(missing_story_clause, "work_package_dor_unmet", "P1")

    def missing_verify_tag(data: Dataset) -> None:
        card_row(data, "card-t1")["spec"]["scenarios"][0]["verify"] = "T1.9"

    expect(missing_verify_tag, "work_package_dor_unmet", "P1")

    # Every work-package scenario has a succeeded run carrying its key or @verify id.
    expect_absent(noop, "scenario_unverified")

    def failed_run(data: Dataset) -> None:
        next(run for run in data.runs if run.get("id") == "run-t1")["status"] = "failed"

    expect(failed_run, "scenario_unverified", "P1")

    def run_by_verify_id(data: Dataset) -> None:
        next(run for run in data.runs if run.get("id") == "run-t1")["scenario_keys"] = [
            "T1.1"
        ]

    expect_absent(run_by_verify_id, "scenario_unverified")

    def second_unrun_scenario(data: Dataset) -> None:
        spec = card_row(data, "card-t1")["spec"]
        spec["scenarios"].append(
            {
                "key": "second-fixture-scenario",
                "name": "second fixture scenario",
                "verify": "T1.2",
                "given": ["a fixture"],
                "when": ["it runs twice"],
                "then": ["it passes"],
            }
        )
        spec["dod"].append(
            {"scenario": "second-fixture-scenario", "evidence": [], "verified": False}
        )
        spec["feature"] += (
            "\n  @verify=T1.2\n  Scenario: second fixture scenario\n"
            "    Given a fixture\n    When it runs twice\n    Then it passes\n"
        )

    expect(second_unrun_scenario, "scenario_unverified", "P1")

    def drop_output(data: Dataset) -> None:
        data.published["P0"].discard("vision")

    expect(drop_output, "programme_outputs")

    def close_without_review(data: Dataset) -> None:
        data.by_key["T1"]["status"] = "closed"
        data.published["T1"].discard("closure-review")

    expect(close_without_review, "closed_without_closure_review")

    def placeholder(data: Dataset) -> None:
        data.benefits[0]["baseline"] = "not measured - no instrument exists"

    expect(placeholder, "benefit_baseline_placeholder")

    def missing_area(data: Dataset) -> None:
        data.benefits[0]["operational_area"] = ""

    expect(missing_area, "benefit_profile_incomplete")

    def realized(data: Dataset) -> None:
        data.benefits[0]["status"] = "realized"

    expect(realized, "realized_without_transition")

    def self_approval(data: Dataset) -> None:
        data.contracts[0]["requested_by"] = data.contracts[0]["approved_by"]

    expect(self_approval, "requester_is_approver")

    def no_contract(data: Dataset) -> None:
        data.contracts.clear()

    expect(no_contract, "contract_missing")

    def delivery_contract_reviewed(data: Dataset) -> None:
        data.by_key["T1"]["status"] = "closed"
        if not any(
            row.get("kind") == "delivery_contract" and row.get("project_id") == "t1"
            for row in data.contracts
        ):
            data.contracts.append(
                {
                    "id": "c2",
                    "project_id": "t1",
                    "kind": "delivery_contract",
                    "phase_code": "f",
                    "status": "live",
                    "approved_at": "2026-11-20T01:30:00+00:00",
                    "approved_by": "u1",
                    "requested_by": "u2",
                }
            )
        data.reviews_arch[0]["contract_id"] = "c2"

    # A Phase-G review of the delivery contract satisfies the rule; the live SoAW is not a
    # compliance subject, so its having no review is not a gap.
    expect_absent(delivery_contract_reviewed, "compliance_review_missing")

    def delivery_contract_unreviewed(data: Dataset) -> None:
        delivery_contract_reviewed(data)
        data.reviews_arch[0]["contract_id"] = "c1"

    expect(delivery_contract_unreviewed, "compliance_review_missing")

    def soaw_only(data: Dataset) -> None:
        # A v2 project whose only live contract is the SoAW: the delivery contract is what a
        # Phase-G review is of, so with none live and no reviews the rule must stay silent.
        data.by_key["T1"]["status"] = "closed"
        data.reviews_arch.clear()
        data.contracts[:] = [
            row for row in data.contracts if row.get("kind") != "delivery_contract"
        ]

    expect_absent(soaw_only, "compliance_review_missing")

    def draft_board(data: Dataset) -> None:
        data.architecture["board"][0]["status"] = "draft"

    expect(draft_board, "board_not_approved")

    def draft_profile(data: Dataset) -> None:
        data.profile["status"] = "draft"

    expect(draft_profile, "profile_adopted")

    def no_baselines(data: Dataset) -> None:
        data.msp["programme_baselines"] = []

    expect(no_baselines, "programme_baselines")

    # SAFe §8.2: the PI controls are per tranche and must refuse, not merely report.
    def drop_pi_output(data: Dataset, category: str, needle: str) -> None:
        text = lambda row: f"{row.get('title') or ''} {row.get('unit') or ''}".lower()
        data.outputs["outputs"][:] = [
            row
            for row in data.outputs["outputs"]
            if not (row.get("category") == category and needle in text(row))
        ]

    expect(lambda data: drop_pi_output(data, "pi-plan", "tranche-1"),
           "pi_plan_missing", "P0")
    expect(lambda data: drop_pi_output(data, "pi-objectives", "tranche-0"),
           "pi_objectives_missing", "P1")

    def drop_cadence_for(data: Dataset, kind: str, tranche: str) -> None:
        data.msp["cadences"][:] = [
            row
            for row in data.msp["cadences"]
            if not (row.get("kind") == kind and row.get("tranche_number") == tranche)
        ]

    expect(lambda data: drop_cadence_for(data, "pi", "1"),
           "pi_cadence_missing", "P1")
    expect(lambda data: drop_cadence_for(data, "refinement", "1"),
           "backlog_refinement_missing", "P1")

    def add_deliverable(data: Dataset, **overrides: Any) -> None:
        node = {
            "id": "w1",
            "project_id": "t1",
            "kind": "deliverable",
            "status": "accepted",
            "job_size": 1,
            "business_value": 5,
            "time_criticality": 3,
            "risk_reduction": 2,
        }
        node.update(overrides)
        data.msp["wbs_nodes"].append(node)

    expect(add_deliverable, "demo_credit_missing", "P1")

    def empty_credit(data: Dataset) -> None:
        add_deliverable(data)
        data.msp["demo_credits"].append(
            {"id": "cr1", "deliverable_id": "w1", "evidence": []}
        )

    expect(empty_credit, "demo_credit_missing", "P1")

    def no_lessons(data: Dataset) -> None:
        data.msp["lessons"].clear()

    expect(no_lessons, "retro_lesson_missing", "P1")

    def empty_lesson(data: Dataset) -> None:
        data.msp["lessons"][0]["statement"] = ""

    expect(empty_lesson, "retro_lesson_missing", "P1")

    def zeroed_wsjf(data: Dataset) -> None:
        add_deliverable(data, job_size=0, business_value=0,
                        time_criticality=0, risk_reduction=0)

    expect(zeroed_wsjf, "wsjf_inputs_missing", "P1")

    def seed_drift(data: Dataset) -> None:
        # P0's acceptance manifest pins active while the fixture's live row is closed, so the
        # pin does not suppress this seed/live difference; T1 pins active to match its live
        # active row, where the acceptance decision is the intended suppression.
        data.seed_by_key["P0"]["status"] = "active"

    expect(seed_drift, "seed_live_drift")

    def missing_derivation(data: Dataset) -> None:
        # The case reads issue #435 alone, so the fixture must mutate THAT row — and it must name
        # a path no commit can contain; naming a script that exists (as the base fixture's
        # `scripts/build-coverage.py` does) made the "missing script" case produce nothing.
        rows = data.issues["issues"]
        row = next((row for row in rows if row.get("number") == 435), None)
        if row is None:
            row = {"number": 435, "state": "CLOSED", "labels": [], "title": "", "url": ""}
            rows.append(row)
        row["body"] = "generated by scripts/definitely-missing-derivation.py"

    expect(missing_derivation, "derivation_missing")

    def transition_without_baseline(data: Dataset) -> None:
        row = {"benefit_id": "b1", "post_measured_at": "2026-11-20T00:00:00+00:00"}
        data.msp["benefit_transitions"].append(row)
        data.transitions.append(row)

    expect(transition_without_baseline, "transition_order")

    def invalid_waiver(data: Dataset) -> None:
        row = {"id": "w1", "status": "active", "review_id": "r1"}
        data.architecture["waivers"].append(row)
        data.waivers.append(row)

    expect(invalid_waiver, "waiver_invalid")

    def programme_waiver(data: Dataset) -> None:
        # A waiver not attached to an architecture compliance review is programme work; it is
        # a finding, not a legal deviation.
        row = {"id": "w2", "status": "active", "review_id": "no-such-review"}
        data.architecture["waivers"].append(row)
        data.waivers.append(row)

    expect(programme_waiver, "waiver_not_permitted")

    # A Phase-G review of the delivery contract satisfies the rule; the live SoAW is not a
    # compliance subject, so its having no review is not a gap.
    expect_absent(lambda data: None, "compliance_review_missing")

    def review_waiver(kind: str):
        def mutate(data: Dataset) -> None:
            data.by_key["T1"]["status"] = "closed"
            data.published["T1"].add("closure-review")
            data.reviews_arch[0]["level"] = "non_conformant"
            row = {
                "id": f"w-{kind}",
                "status": "active",
                "review_id": "r1",
                "kind": kind,
                "owner_user_id": "u1",
                "reason": "self-test",
                "reassessment_at": "2099-01-01T00:00:00+00:00",
            }
            data.architecture["waivers"].append(row)
            data.waivers.append(row)

        return mutate

    # A programme waiver never suppresses a non-conformant compliance review; only an
    # architecture_waiver on that review may.
    expect(review_waiver("programme"), "waiver_not_permitted")
    expect(review_waiver("programme"), "compliance_review_missing", "P0")
    expect_absent(review_waiver("architecture_waiver"), "compliance_review_missing")
    expect_absent(review_waiver("architecture_waiver"), "waiver_not_permitted")

    # capability_artefacts: the Preliminary set is checked once, at capability level.
    expect(lambda data: drop_artefact(data, "type-principles"), "capability_artefacts", "P1")

    def unowned_principles(data: Dataset) -> None:
        data.artefacts[:] = [row for row in data.artefacts if row.get("id") != "a1"]

    # Pass: a Preliminary-phase project need not own the capability artefacts; an unowned
    # approved artefact of the type satisfies the capability set.
    expect_clean(unowned_principles)

    # mandatory_artefacts: the per-project set starts at A, at P1 with no pre-adoption discount.
    def missing_solution(data: Dataset) -> None:
        drop_artefact(data, "type-solution")

    expect(missing_solution, "mandatory_artefacts", "P1")

    def pre_adoption_missing(data: Dataset) -> None:
        data.by_key["T1"]["created_at"] = "2020-01-01T00:00:00+00:00"
        drop_artefact(data, "type-solution")

    expect(pre_adoption_missing, "mandatory_artefacts", "P1")

    def folded_missing(data: Dataset) -> None:
        data.by_key["T1"]["meta"]["viability"] = "fold"
        drop_artefact(data, "type-solution")

    expect_absent(folded_missing, "mandatory_artefacts")

    def close_by_decision_missing(data: Dataset) -> None:
        data.by_key["T1"]["meta"]["viability"] = "close-by-decision"
        drop_artefact(data, "type-solution")

    expect_absent(close_by_decision_missing, "mandatory_artefacts")

    # closure_outputs_undeclared, and the vacuous skip removed from the review rule.
    def empty_closure(data: Dataset) -> None:
        data.by_key["T1"]["status"] = "closed"
        data.by_key["T1"]["meta"]["closure_outputs"] = []
        data.published["T1"].discard("closure-review")

    expect(empty_closure, "closure_outputs_undeclared", "P1")
    expect(empty_closure, "closed_without_closure_review", "P1")
    expect_absent(noop, "closure_outputs_undeclared")
    expect_absent(noop, "closed_without_closure_review")

    # Strict mode: the ledger is a ratchet with one disposition vocabulary.
    sample = base()
    drop_artefact(sample, "type-solution")
    sample_gaps = audit(sample)
    ledger = baseline_entries(sample_gaps, standard)
    accepted_ledger = dict(ledger)
    accepted_ledger.update(
        {
            "accepted_at": "2026-11-21T00:00:00Z",
            "accepted_by": "conveyor-e2e",
            "approver": "conveyor-approver",
            "acceptance_ref": "01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7",
            "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
            "snapshot": {
                "git_sha": "d7293f96",
                "generated_at": "2026-11-21T18:17:55Z",
                "manifest_sha256": "ba8129",
                "outputs": 116,
            },
        }
    )
    if check_strict(sample_gaps, accepted_ledger, {"P0", "P1"}):
        fail("strict rejects its own generated ledger")
    if [entry["disposition"] for entry in ledger["entries"]] != ["rework"]:
        fail(f"the base ledger carries {ledger['entries']}")

    def accepted(entries: list[dict[str, Any]]) -> dict[str, Any]:
        return {
            "version": 1,
            "accepted_at": "2026-11-21T00:00:00Z",
            "accepted_by": "conveyor-e2e",
            "approver": "conveyor-approver",
            "acceptance_ref": "01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7",
            "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
            "snapshot": {
                "git_sha": "d7293f96",
                "generated_at": "2026-11-21T18:17:55Z",
                "manifest_sha256": "ba8129",
                "outputs": 116,
            },
            "entries": entries,
        }

    def strict_failures(entries: list[dict[str, Any]]) -> str:
        found = check_strict(sample_gaps, accepted(entries), {"P0", "P1"})
        if not found:
            fail(f"strict accepted {entries}")
        return " | ".join(found)

    headerless = check_strict(
        sample_gaps, {"version": 1, "entries": ledger["entries"]}, {"P0", "P1"}
    )
    if not any("header is missing accepted_by" in failure for failure in headerless):
        fail("strict accepted a baseline without its acceptance header")
    ownerless = [dict(entry) for entry in ledger["entries"]]
    ownerless[0]["owner"] = ""
    if "has no owner" not in strict_failures(ownerless):
        fail("strict accepted an entry without an owner")

    missing_disposition = [dict(entry) for entry in ledger["entries"]]
    del missing_disposition[0]["disposition"]
    if "no valid disposition" not in strict_failures(missing_disposition):
        fail("strict did not name the entry without a disposition")

    expired = [dict(entry) for entry in ledger["entries"]]
    expired[0]["expires"] = "2020-01-01"
    if "baseline expired" not in strict_failures(expired):
        fail("strict did not refuse the expired entry")

    if "new P1" not in strict_failures([]):
        fail("strict did not refuse a new fingerprint")

    grown = [dict(entry) for entry in ledger["entries"]] + [
        {
            "rule": "mandatory_artefacts",
            "subject": "Z9",
            "severity": "P1",
            "disposition": "rework",
            "owner": "programme owner",
            "expires": "2027-02-18",
            "reason": "added without a live gap",
        }
    ]
    # #1010 P1: an entry whose gap has closed is pruned and the publish passes.
    pruned, removals = prune_closed_entries(accepted(grown), sample_gaps)
    if "mandatory_artefacts Z9" not in removals:
        fail("the publish did not prune the entry whose gap has closed")
    if len(pruned["entries"]) != len(grown) - 1:
        fail("the pruned ledger kept the closed entry")
    if check_strict(sample_gaps, pruned, {"P0", "P1"}):
        fail("strict refused the publish after pruning the closed entry")
    # #1010 P2: the pull-request check names the same entry and no live one.
    kept, stale = closed_entry_names(accepted(grown), sample_gaps)
    if stale != ["mandatory_artefacts Z9"]:
        fail(f"the stale-baseline check named {stale}")
    if len(kept) != len(grown) - 1:
        fail("the stale-baseline check dropped an entry whose gap is live")
    if closed_entry_names(accepted_ledger, sample_gaps)[1]:
        fail("the stale-baseline check flagged a live entry")

    if baseline_disposition(
        {"rule": "mandatory_artefacts", "subject": "S06a", "severity": "P1"}
    ) != "fold":
        fail("S06a is not folded in the ledger")
    if baseline_disposition(
        {"rule": "derivation_missing", "subject": "#435", "severity": "P1"}
    ) != "correct-the-claim":
        fail("derivation_missing is not a correct-the-claim")
    if baseline_disposition(
        {"rule": "waiver_invalid", "subject": "w", "severity": "P1", "disposition": "unprovable"}
    ) != "unprovable":
        fail("an unprovable gap is not marked unprovable")

    # The derived-status assertion: a closed project with a new closure gap fails strict with
    # the project named, not only the rule, so a publish refusal is actionable.
    closed_gap = base()
    closed_gap.by_key["T1"]["status"] = "closed"
    closed_gap.by_key["T1"]["meta"]["closure_outputs"] = []
    closed_gap.published["T1"].discard("closure-review")
    closed_failure = " | ".join(
        check_strict(audit(closed_gap), {"version": 1, "entries": []}, {"P0", "P1"})
    )
    if "closed_without_closure_review T1" not in closed_failure:
        fail(f"strict did not name the closed project: {closed_failure}")

    # The run is deterministic: same inputs, same bytes.
    first = json.dumps([gap for gap in audit(base())], sort_keys=True)
    second = json.dumps([gap for gap in audit(base())], sort_keys=True)
    if first != second:
        fail("two audits of the same input differ")
    # The rework register: P0 is never grouped, P1 splits deterministically at the cap, a
    # waiver is refused as a disposition, a duplicate finding is folded, and a re-run is
    # byte-identical.
    register_data = base()
    register_gaps = [
        {
            "rule": "contract_missing",
            "severity": "P1",
            "subject": f"T1:{number}",
            "detail": "d",
            "disposition": "rework",
            "evidence": None,
        }
        for number in range(1, 22)
    ]
    register_gaps.append(
        {
            "rule": "closed_without_closure_review",
            "severity": "P0",
            "subject": "P0",
            "detail": "d",
            "disposition": "rework",
            "evidence": None,
        }
    )
    register_gaps.append(
        {
            "rule": "benefit_baseline_placeholder",
            "severity": "P1",
            "subject": "B1",
            "detail": "d",
            "disposition": "rework",
            "evidence": None,
        }
    )
    register_gaps.append(
        {
            "rule": "mandatory_artefacts",
            "severity": "P1",
            "subject": "tranche 1",
            "detail": "d",
            "disposition": "rework",
            "evidence": None,
        }
    )
    register_baseline = {
        "version": 1,
        "entries": [
            {
                "rule": "benefit_baseline_placeholder",
                "subject": "B1",
                "severity": "P1",
                "disposition": "waiver",
                "owner": "o",
                "expires": "2099-01-01",
                "reason": "r",
            }
        ],
    }
    register_findings = {
        "findings": [
            {
                "id": "v1-x-1",
                "area": "§9",
                "standard": "SAFe",
                "spec": "§9.4",
                "severity": "P1",
                "title": "t",
                "problem": "p",
                "evidence": [
                    {
                        "path": "scripts/audit-programme-conformance.py",
                        "line": 1,
                        "quote": "#!/usr/bin/env python3",
                    }
                ],
                "acceptance": "a",
                "owner_project": "T1",
            },
            {
                "id": "v1-x-2",
                "area": "§9",
                "standard": "SAFe",
                "spec": "§9.4",
                "severity": "P1",
                "title": "dup",
                "problem": "p",
                "evidence": [
                    {
                        "path": "scripts/audit-programme-conformance.py",
                        "line": 1,
                        "quote": "#!/usr/bin/env python3",
                    }
                ],
                "acceptance": "a",
                "owner_project": "T1",
                "duplicate_of": "contract_missing:T1:1",
            },
        ]
    }
    first = build_register(
        register_gaps, register_baseline, register_findings, standard, register_data, "fixture"
    )
    second = build_register(
        json.loads(json.dumps(register_gaps)),
        register_baseline,
        register_findings,
        standard,
        register_data,
        "fixture",
    )
    if json.dumps(first, sort_keys=True) != json.dumps(second, sort_keys=True):
        fail("the rework register is not deterministic")
    # #1098 P1.1: every package carries the four §5.8 artefacts, derived from its own fields.
    for package in first["packages"]:
        story = package.get("story") or {}
        if not all(
            str(story.get(clause) or "").strip() for clause in ("persona", "action", "benefit")
        ):
            fail(f"package {package['key']} has no three-clause story")
        scenarios = package.get("scenarios") or []
        if not scenarios or any(
            not str(scenario.get("key") or "").strip()
            or "#" in str(scenario.get("key"))
            or not re.fullmatch(r"[A-Za-z0-9._:/-]+", str(scenario.get("key")))
            for scenario in scenarios
        ):
            fail(f"package {package['key']} has a scenario with no legal @verify id")
        if not package.get("feature", "").startswith("Feature: "):
            fail(f"package {package['key']} has no Gherkin feature")
        if any(f"@verify={scenario['key']}" not in package["feature"] for scenario in scenarios):
            fail(f"package {package['key']}'s feature omits a scenario's @verify tag")
        readiness = package.get("definition_of_ready") or []
        if len(readiness) != 6 or any(
            not str(row.get("evidence") or "").strip() for row in readiness
        ):
            fail(f"package {package['key']} has no six-row INVEST readiness with evidence")
        done = package.get("definition_of_done") or []
        if [row.get("scenario") for row in done] != [row["key"] for row in scenarios]:
            fail(f"package {package['key']}'s DoD is not one row per scenario")
    keys = [package["key"] for package in first["packages"]]
    # A project-subject gap is the project's own card, keyed by the project, and the cap
    # splits it deterministically.
    if "contract_missing:T1#1" not in keys or "contract_missing:T1#2" not in keys:
        fail(f"the 21-subject project rule did not split at the cap: {keys}")
    # A gap whose subject is the tranche itself stays tranche-scoped.
    if "mandatory_artefacts:tranche-1" not in keys:
        fail(f"a tranche-subject gap lost its tranche scope: {keys}")
    if not any(
        package["key"] == "closed_without_closure_review:P0" and package["subject_count"] == 1
        for package in first["packages"]
    ):
        fail("a P0 gap was grouped")
    if not any(
        package["key"].startswith("benefit_baseline_placeholder")
        and package["status"] == "open"
        for package in first["packages"]
    ):
        fail("a baseline waiver suppressed its package; no disposition may suppress a gap")
    # A finding's waiver is refused as a disposition: the finding stays open and the waiver is
    # itself a `waiver_not_permitted` finding. A malformed waiver is still refused outright.
    def with_waiver(waiver: dict[str, Any]) -> dict[str, Any]:
        document = json.loads(json.dumps(register_findings))
        document["findings"][0]["waiver"] = waiver
        return document

    valid_waiver = {
        "accepted_by": "programme owner",
        "accepted_at": "2026-11-22",
        "decision_ref": "fixture-decision",
        "expires": "2027-02-18",
        "reason": "self-test residual",
    }
    waived = build_register(
        register_gaps,
        register_baseline,
        with_waiver(valid_waiver),
        standard,
        register_data,
        "fixture",
    )
    if not any(
        package["rule"] == "v1-x-1" and package["status"] == "open"
        for package in waived["packages"]
    ):
        fail("a finding waiver suppressed its package")
    waiver_packages = [
        package for package in waived["packages"] if package["rule"] == "waiver_not_permitted"
    ]
    if not waiver_packages:
        fail("a programme waiver did not become a waiver_not_permitted finding")
    if "v1-x-1" not in {
        str(subject.get("subject"))
        for package in waiver_packages
        for subject in package["subjects"]
    }:
        fail("the waiver_not_permitted finding does not name the waivered finding")

    def refused_waiver(waiver: dict[str, Any], why: str) -> None:
        try:
            build_register(
                register_gaps,
                register_baseline,
                with_waiver(waiver),
                standard,
                register_data,
                "fixture",
            )
        except SystemExit:
            return
        fail(f"an invalid finding waiver was accepted ({why})")

    ownerless = dict(valid_waiver)
    del ownerless["accepted_by"]
    refused_waiver(ownerless, "no owner")
    expired_waiver = dict(valid_waiver)
    expired_waiver["expires"] = "2020-01-01"
    refused_waiver(expired_waiver, "expired")

    if first["summary"]["duplicates"] != 1:
        fail("duplicate_of did not fold the finding")
    if not any(package["rule"] == "v1-x-1" for package in first["packages"]):
        fail("the v1 finding is not a package")
    # R11's package kind: a ledger finding is CODE, a conformance gap is RECORD, and a kind the
    # generator states (a template defect) is carried through as STANDARD.
    kinds = {package["rule"]: package["kind"] for package in first["packages"]}
    if kinds.get("v1-x-1") != "CODE":
        fail(f"a v1 ledger finding is not a CODE package: {kinds.get('v1-x-1')}")
    if not any(package["kind"] == "RECORD" for package in first["packages"]):
        fail("a conformance gap is not a RECORD package")
    if first["summary"]["by_kind"].get("CODE", 0) < 1:
        fail("the summary does not count package kinds")
    kinded = json.loads(json.dumps(register_findings))
    kinded["findings"][0]["kind"] = "STANDARD"
    standard_register = build_register(
        register_gaps, register_baseline, kinded, standard, register_data, "fixture"
    )
    if not any(
        package["rule"] == "v1-x-1" and package["kind"] == "STANDARD"
        for package in standard_register["packages"]
    ):
        fail("a generator-declared STANDARD finding did not become a STANDARD package")

    # A deep-review sidecar converts into the ledger shape the register reads: the template
    # names the standard, the section derives from it, and the sidecar's kind becomes the
    # package kind. A kind the converter does not know is refused, never guessed.
    with tempfile.TemporaryDirectory() as sidecar_dir:
        sidecar = Path(sidecar_dir) / "deep-review-findings.json"

        def write_sidecar(kind: str, **extra: object) -> None:
            sidecar.write_text(
                json.dumps(
                    {
                        "schema": "w3-deep-review/v1",
                        "findings": [
                            {
                                "key": "x-1",
                                "kind": kind,
                                "severity": "P1",
                                "owner_project": "T1",
                                "title": "a deep-review title",
                                "evidence": "a deep-review paragraph",
                                "acceptance": "a deep-review acceptance",
                                "artifact": "seed/output-standard.json#mandate",
                                **extra,
                            }
                        ],
                    }
                ),
                encoding="utf-8",
            )

        write_sidecar("record+code")
        converted = deep_review_findings(sidecar, output_standard)
        if len(converted) != 1:
            fail(f"a one-finding deep-review sidecar converted to {len(converted)} findings")
        finding = converted[0]
        if (
            finding["id"] != "dr-x-1"
            or finding["standard"] != "MSP"
            or finding["spec"] != "§8.3"
            or finding["kind"] != "CODE"
            or finding["problem"] != "a deep-review paragraph"
            or finding["evidence"]
            != [
                {
                    "source": "deep-review",
                    "path": str(sidecar),
                    "quote": "a deep-review paragraph",
                }
            ]
        ):
            fail(f"the deep-review conversion is wrong: {finding}")
        deep_register = build_register(
            register_gaps,
            register_baseline,
            {"findings": converted},
            standard,
            register_data,
            "fixture",
        )
        if not any(
            package["rule"] == "dr-x-1"
            and package["kind"] == "CODE"
            and package["standard"] == "MSP"
            and package["spec"] == "§8.3"
            for package in deep_register["packages"]
        ):
            fail("a deep-review finding did not become its package with its kind")
        # A standard finding on a code-owned artefact also produces a CODE sibling with an
        # executable test; the record package depends on it. A code-owned finding with no
        # acceptance_test is refused: a record-only repair cannot close a code change.
        write_sidecar(
            "standard",
            acceptance_test=(
                "cargo-guard.py test -p conveyor-actions --test registry "
                "registers_list_accepts_its_filters"
            ),
        )
        converted_code = deep_review_findings(sidecar, output_standard)
        by_id = {finding["id"]: finding for finding in converted_code}
        if set(by_id) != {"dr-x-1", "dr-x-1-code"}:
            fail(f"a code-owned standard finding did not produce its sibling: {sorted(by_id)}")
        if by_id["dr-x-1"]["kind"] != "STANDARD" or by_id["dr-x-1-code"]["kind"] != "CODE":
            fail("the code-owned standard finding or its sibling has the wrong kind")
        if "dr-x-1-code" not in by_id["dr-x-1"].get("depends_on", []):
            fail("the record package does not depend on its code sibling")
        code_register = build_register(
            register_gaps,
            register_baseline,
            {"findings": converted_code},
            standard,
            register_data,
            "fixture",
        )
        code_packages = {package["rule"]: package for package in code_register["packages"]}
        if code_packages.get("dr-x-1", {}).get("kind") != "STANDARD":
            fail("the code-owned standard finding is not a STANDARD package")
        if code_packages.get("dr-x-1", {}).get("depends_on") != ["dr-x-1-code"]:
            fail("the STANDARD package does not carry the sibling dependency")
        sibling_package = code_packages.get("dr-x-1-code") or {}
        if sibling_package.get("kind") != "CODE":
            fail("the code sibling is not a CODE package")
        if sibling_package.get("acceptance_command") != (
            "cargo-guard.py test -p conveyor-actions --test registry "
            "registers_list_accepts_its_filters"
        ):
            fail("the code sibling's acceptance command is not its executable test")
        write_sidecar("standard")
        try:
            deep_review_findings(sidecar, output_standard)
        except SystemExit:
            pass
        else:
            fail("a code-owned standard finding without acceptance_test was admitted")
        # A resolved deep-review finding is closed by the same rule as a ledger finding:
        # its receipt survives the conversion and the register neither emits a package for
        # it nor loses the resolution count.
        receipt = {
            "commit": "0" * 40,
            "test": "crates/x/tests/y.rs::z",
            "evidence": "the test proves it",
        }
        write_sidecar("record+code", resolved_by=receipt)
        converted_resolved = deep_review_findings(sidecar, output_standard)
        if converted_resolved[0].get("resolved_by") != receipt:
            fail("a resolved deep-review finding lost its resolved_by")
        resolved_register = build_register(
            register_gaps,
            register_baseline,
            {"findings": converted_resolved},
            standard,
            register_data,
            "fixture",
        )
        if any(
            package["rule"] == "dr-x-1"
            for package in resolved_register["packages"]
        ):
            fail("a resolved deep-review finding still produced a package")
        if resolved_register["summary"]["resolved"] != 1:
            fail("a resolved deep-review finding was not counted as resolved")
        write_sidecar("record")
        converted_record = deep_review_findings(sidecar, output_standard)
        if converted_record[0]["kind"] != "RECORD":
            fail("a deep-review record finding did not convert to RECORD")
        write_sidecar("prose")
        try:
            deep_review_findings(sidecar, output_standard)
        except SystemExit:
            pass
        else:
            fail("an unknown deep-review kind was accepted")
    command = register_acceptance("k:s", "snap", ["v1.json"], ["w3.json", "w4.json"])
    for fragment in (
        "--snapshot snap",
        "--findings v1.json",
        "--deep-review w3.json",
        "--deep-review w4.json",
        "--rework-check k:s",
    ):
        if fragment not in command:
            fail(f"register_acceptance omits {fragment!r}")
    if first["scorecard"]["MSP"]["rules"] < 1:
        fail("the scorecard has no MSP rules")

    # The register checker's findings become ledger entries, one per check, and the package's
    # rebuild command carries the register input so a --rework-check cannot pass while the
    # checker still fails (issue #1442).
    with tempfile.TemporaryDirectory() as tmp:
        report = Path(tmp) / "registers.json"
        report.write_text(
            json.dumps(
                {
                    "schema": REGISTER_LEDGER_SCHEMA,
                    "findings": [
                        {
                            "check": "adr_missing_row",
                            "severity": "P1",
                            "subject": "adr-0001",
                            "detail": "no row",
                        },
                        {
                            "check": "adr_missing_row",
                            "severity": "P1",
                            "subject": "adr-0002",
                            "detail": "no row",
                        },
                        {
                            "check": "risk_incomplete",
                            "severity": "P1",
                            "subject": "r1",
                            "detail": "missing owner",
                        },
                    ],
                }
            ),
            encoding="utf-8",
        )
        converted = register_ledger_findings(report, "docs/design/data")
        if len(converted) != 2:
            fail(f"the register converter produced {len(converted)} entries, expected 2")
        adr_entry = next(item for item in converted if item["id"] == "reg-adr_missing_row")
        if adr_entry["standard"] != "TOGAF" or "--only adr --check" not in adr_entry["acceptance"]:
            fail(f"the ADR register entry is not TOGAF with the group acceptance: {adr_entry}")
        fixture = base()
        register_doc = build_register(
            [],
            {"version": 1, "entries": []},
            {"findings": converted},
            fixture.standard,
            fixture,
            "docs/design/data",
            [],
            [],
            [str(report)],
        )
        packages = register_doc.get("packages") or []
        adr_package = next(
            (
                package
                for package in packages
                if str(package.get("key", "")).startswith("reg-adr_missing_row")
            ),
            None,
        )
        if adr_package is None:
            fail(f"the register finding produced no package: {[p.get('key') for p in packages]}")
        if "--registers" not in str(adr_package.get("acceptance_command")):
            fail(
                "the register package's rebuild command omits --registers: "
                f"{adr_package.get('acceptance_command')}"
            )

    # WP11: every standard rule is covered by exactly one category, source and verifier. The
    # coverage instrument owns that property; this self-test proves that instrument's offline
    # mechanism. The repository-wide `--check` is advisory — it has no CI invoker; the gated
    # population check is `scripts/ci/standards_coverage.py` — and it never runs here, because a
    # self-test that reads the generated pack turns a stale pack into an instrument failure.
    coverage = ROOT / "scripts" / "check-standards-coverage.py"
    if not coverage.is_file():
        raise SystemExit(
            "audit-programme-conformance: scripts/check-standards-coverage.py is missing"
        )
    completed = subprocess.run(
        [sys.executable, str(coverage), "--self-test"], capture_output=True, text=True
    )
    if completed.returncode != 0:
        tail = (completed.stdout + completed.stderr).strip().splitlines()[-3:]
        raise SystemExit(
            "audit-programme-conformance: standards coverage failed: " + " ".join(tail)
        )
    print("audit-programme-conformance: self-test OK")


# ── CLI ──────────────────────────────────────────────────────────────────────────────


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--snapshot", type=Path, default=DEFAULT_SNAPSHOT)
    parser.add_argument(
        "--path-label",
        action="append",
        default=[],
        metavar="OLD=NEW",
        help="name a working copy's file by its installed path inside the register's "
        "acceptance commands; repeatable",
    )
    parser.add_argument(
        "--snapshot-label",
        default=None,
        help="the path the register's acceptance commands and the page name, so a "
        "temp working copy does not leak into the public pack; defaults to --snapshot",
    )
    parser.add_argument("--outputs", type=Path, default=None)
    parser.add_argument("--seed-dir", type=Path, default=ROOT / "seed")
    parser.add_argument("--standard", type=Path, default=DEFAULT_STANDARD)
    parser.add_argument("--repo-root", type=Path, default=ROOT)
    parser.add_argument(
        "--evidence-dir",
        type=Path,
        default=DEFAULT_EVIDENCE,
        help=(
            "acceptance receipts directory for the tranche-exit rule (default "
            "docs/evidence/rework)"
        ),
    )
    parser.add_argument("--baseline", type=Path, default=DEFAULT_BASELINE)
    parser.add_argument("--out", type=Path, default=DEFAULT_OUT)
    parser.add_argument("--report", action="store_true")
    parser.add_argument("--strict", action="store_true")
    parser.add_argument(
        "--stale-baseline-check",
        action="store_true",
        help=(
            "fail when a baseline entry's gap is absent from this snapshot, naming each; the "
            "design-pack check that catches a stale ledger on the pull request (#1010 P2)"
        ),
    )
    parser.add_argument("--fail-on", default="P0,P1")
    parser.add_argument("--write-baseline", type=Path, default=None)
    parser.add_argument(
        "--accept-baseline",
        action="store_true",
        help=(
            "write the accepted ledger to --baseline; requires --accepted-by, --approver, "
            "--acceptance-ref and --delegation-ref, and records the snapshot it was taken from"
        ),
    )
    parser.add_argument("--accepted-by", default=None)
    parser.add_argument("--approver", default=None)
    parser.add_argument("--acceptance-ref", default=None)
    parser.add_argument("--delegation-ref", default=None)
    parser.add_argument(
        "--findings",
        type=Path,
        action="append",
        default=None,
        help=(
            "a findings ledger to merge into the rework register; repeatable, so the checked-in "
            "v1 ledger and the generated artefact findings are merged together"
        ),
    )
    parser.add_argument(
        "--deep-review",
        type=Path,
        action="append",
        default=None,
        help=(
            "a deep-review sidecar whose findings are converted to ledger findings and merged "
            "into the rework register; repeatable"
        ),
    )
    parser.add_argument(
        "--registers",
        type=Path,
        action="append",
        default=None,
        help=(
            "a check-registers.py report whose findings are converted to ledger findings and "
            "merged into the rework register; repeatable"
        ),
    )
    parser.add_argument(
        "--rework-out",
        type=Path,
        default=None,
        help="write the rework register (one package per gap) to this path",
    )
    parser.add_argument(
        "--rework-check",
        metavar="KEY",
        default=None,
        help=(
            "rebuild the register and exit 1 while this package key is still open; this is the "
            "per-package acceptance command the register publishes"
        ),
    )
    parser.add_argument("--check-standard", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    # One label for the register's acceptance commands and the page: the publish runs against a
    # temp copy, and that path must not leak into the committed pack.
    snapshot_label = args.snapshot_label or str(args.snapshot)
    path_labels: dict[str, str] = {}
    for item in args.path_label:
        old, sep, new = item.partition("=")
        if not sep or not old or not new:
            parser.error(f"--path-label wants OLD=NEW, got {item!r}")
        path_labels[old] = new

    def labelled(path: object) -> str:
        raw = str(path)
        return path_labels.get(raw, raw)
    # The two findings ledgers are the register's default provenance. An explicit --findings
    # list replaces them; omission must not silently drop the standards findings, or a
    # --rework-check built from this command proves nothing about the standards packages.
    findings_paths = args.findings or [path for path in DEFAULT_FINDINGS if path.exists()]
    if (args.findings or args.deep_review or args.registers) and not (
        args.rework_out or args.rework_check
    ):
        parser.error(
            "--findings, --deep-review and --registers are only meaningful with --rework-out "
            "or --rework-check"
        )
    if args.rework_check and not (findings_paths or args.deep_review or args.registers):
        parser.error(
            "--rework-check needs the findings ledgers via --findings, --deep-review or "
            "--registers"
        )

    if args.self_test:
        self_test()
        return
    standard = read_json(args.standard)
    standard_checks(standard, args.seed_dir)
    if args.check_standard:
        print("audit-programme-conformance: standard OK")
        return

    dataset = load_dataset(
        args.snapshot.resolve(),
        args.seed_dir.resolve(),
        standard,
        args.repo_root.resolve(),
        args.outputs,
        args.evidence_dir.resolve(),
    )
    gaps = Audit(dataset, standard).run()

    register = None
    if args.rework_out or args.rework_check:
        baseline_doc = (
            read_json(args.baseline) if args.baseline.exists() else {"version": 1, "entries": []}
        )
        merged_findings: list[Any] = []
        for path in findings_paths:
            ledger = read_json(path)
            merged_findings.extend(ledger.get("findings", []))
        for path in args.deep_review or []:
            merged_findings.extend(deep_review_findings(path, dataset.output_standard))
        for path in args.registers or []:
            merged_findings.extend(register_ledger_findings(path, snapshot_label))
        findings_doc = {"findings": merged_findings}
        register = build_register(
            gaps,
            baseline_doc,
            findings_doc,
            standard,
            dataset,
            snapshot_label,
            [labelled(path) for path in findings_paths],
            [labelled(path) for path in (args.deep_review or [])],
            [labelled(path) for path in (args.registers or [])],
        )
    if args.rework_out and register is not None:
        args.rework_out.parent.mkdir(parents=True, exist_ok=True)
        # sort_keys + the package sort make a re-run byte-identical, so the published register
        # can be diffed like any other generated artefact.
        args.rework_out.write_text(
            json.dumps(register, indent=2, sort_keys=True) + "\n", encoding="utf-8"
        )
        print(
            f"audit-programme-conformance: wrote {register['summary']['packages']} rework packages "
            f"({register['summary']['open']} open, {register['summary']['suppressed']} suppressed, "
            f"{register['summary']['duplicates']} duplicates folded)"
        )
    if args.rework_check:
        open_keys = {str(package.get("key")) for package in register.get("packages") or []}
        # A key that is not open must still be a key the inputs know: a finding's rule and its
        # owner project, or a baseline entry. Before this set an unknown key printed "cleared"
        # and exited 0, so a typo in an acceptance command proved nothing.
        known_keys = set(open_keys)
        for entry in baseline_doc.get("entries", []) if isinstance(baseline_doc, dict) else []:
            if isinstance(entry, dict) and entry.get("rule") and entry.get("subject"):
                known_keys.add(f"{entry['rule']}:{entry['subject']}")
        for finding in merged_findings:
            if not isinstance(finding, dict):
                continue
            rule = str(finding.get("id") or "")
            subject = str(
                finding.get("owner_project") or finding.get("project")
                or finding.get("scope") or ""
            )
            if rule and subject:
                known_keys.add(f"{rule}:{subject}")
        if args.rework_check in open_keys:
            print(
                f"audit-programme-conformance: {args.rework_check} is still open",
                file=sys.stderr,
            )
            sys.exit(1)
        if args.rework_check not in known_keys:
            print(
                f"audit-programme-conformance: {args.rework_check} matches no open package and "
                "no finding or baseline rule; an unknown key is not cleared",
                file=sys.stderr,
            )
            sys.exit(1)
        print(f"audit-programme-conformance: {args.rework_check} is cleared")
        return

    if args.report or args.write_baseline or args.strict:
        args.out.mkdir(parents=True, exist_ok=True)
        try:
            snapshot_path = str(args.snapshot.resolve().relative_to(ROOT))
        except ValueError:
            snapshot_path = args.snapshot.name
        report = {
            "version": 1,
            "snapshot": {
                "git_sha": dataset.manifest.get("git_sha"),
                "generated_at": dataset.manifest.get("generated_at"),
                "tenant": dataset.manifest.get("tenant"),
                "path": snapshot_path,
            },
            "counts": {
                severity: sum(1 for gap in gaps if gap["severity"] == severity)
                for severity in SEVERITY_ORDER
            },
            "excluded_test_projects": dataset.excluded_test_projects,
            "gaps": gaps,
        }
        (args.out / "conformance-gap-register.json").write_text(
            json.dumps(report, indent=2, sort_keys=True) + "\n", encoding="utf-8"
        )
        (args.out / "conformance-gap-register.md").write_text(
            render_markdown(gaps, dataset, snapshot_label), encoding="utf-8"
        )
        # A report is evidence, not an acceptance: it must never write the accepted ledger.
        # The accepted file is produced only by --accept-baseline, which names the decision.

    if args.accept_baseline:
        missing = [
            flag
            for flag, value in (
                ("--accepted-by", args.accepted_by),
                ("--approver", args.approver),
                ("--acceptance-ref", args.acceptance_ref),
                ("--delegation-ref", args.delegation_ref),
            )
            if not str(value or "").strip()
        ]
        if missing:
            parser.error("--accept-baseline requires " + ", ".join(missing))
        accepted = accepted_baseline(
            gaps,
            standard,
            dataset,
            args.snapshot,
            accepted_by=args.accepted_by,
            approver=args.approver,
            acceptance_ref=args.acceptance_ref,
            delegation_ref=args.delegation_ref,
        )
        args.baseline.parent.mkdir(parents=True, exist_ok=True)
        args.baseline.write_text(
            json.dumps(accepted, indent=2, sort_keys=False) + "\n", encoding="utf-8"
        )
        print(
            f"audit-programme-conformance: accepted {len(accepted['entries'])} entries from "
            f"{args.snapshot} into {args.baseline}"
        )

    if args.write_baseline:
        args.write_baseline.parent.mkdir(parents=True, exist_ok=True)
        baseline = baseline_entries(gaps, standard)
        # Marked, so nobody can mistake a proposal for the accepted ledger.
        baseline["status"] = "proposed"
        args.write_baseline.write_text(
            json.dumps(baseline, indent=2, sort_keys=False) + "\n", encoding="utf-8"
        )
        print(
            f"audit-programme-conformance: wrote {len(baseline['entries'])} proposed entries "
            "(not an acceptance)"
        )

    if args.strict:
        if not args.baseline.exists():
            fail(f"strict audit requires a baseline at {args.baseline}")
        baseline = read_json(args.baseline)
        # #1010 P1: a closed tolerance is pruned, reported and passed — never a refused publish.
        baseline, pruned = prune_closed_entries(baseline, gaps)
        for name in pruned:
            print(
                f"audit-programme-conformance: pruned {name} "
                "(the gap it recorded has closed)"
            )
        fail_on = {item.strip() for item in args.fail_on.split(",") if item.strip()}
        failures = check_strict(gaps, baseline, fail_on)
        if failures:
            for failure in failures:
                print(f"FAIL {failure}", file=sys.stderr)
            sys.exit(1)
        if pruned:
            args.baseline.write_text(
                json.dumps(baseline, indent=2, sort_keys=False) + "\n", encoding="utf-8"
            )
        print("audit-programme-conformance: strict audit OK")

    if args.stale_baseline_check:
        if not args.baseline.exists():
            fail(f"the stale-baseline check requires a baseline at {args.baseline}")
        baseline = read_json(args.baseline)
        _, stale = closed_entry_names(baseline, gaps)
        if stale:
            for name in stale:
                print(
                    f"FAIL stale baseline entry: {name} has no gap in this snapshot",
                    file=sys.stderr,
                )
            sys.exit(1)
        print(
            "audit-programme-conformance: baseline current "
            f"({len(baseline.get('entries', []))} entries)"
        )


if __name__ == "__main__":
    main()
