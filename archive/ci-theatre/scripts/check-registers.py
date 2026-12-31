#!/usr/bin/env python3
"""Check the programme registers against the snapshot and the sources.

The registers are mechanisms, not documents (SPEC_V2 §8.3–§8.4): a risk is a row with
probability, impact, an owner and a review date; an issue is an owned, review-dated record
while it is open (#1157); an ADR is a governed asset whose content hash matches its source
file and whose supersession graph is acyclic; a benefit has the six field groups, a baseline
measured before its transition, a post-transition measurement, and a five-level map. This
checker reads the *snapshot* (never the live database) and the repository sources, and
returns findings — it never writes a row.

Usage:
    python3 scripts/check-registers.py --snapshot docs/design/data
    python3 scripts/check-registers.py --snapshot /tmp/snap/data --out /tmp/registers.json
    python3 scripts/check-registers.py --check            # every group — CI's gate (#1557)
    python3 scripts/check-registers.py --check --only issue  # one group — a diagnostic scope
    python3 scripts/check-registers.py --self-test

Verdicts are honest about what the projection cannot show: the governed-asset projection
currently omits `meta`, so a content hash or decider it cannot see is reported as
`adr_meta_not_projected` (a P1), never as a pass.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import subprocess
import sys
import tempfile
from datetime import date, datetime, timezone
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_SNAPSHOT = ROOT / "docs" / "design" / "data"

ADR_FILE = re.compile(r"^(?P<number>\d{4})-(?P<slug>.+)\.md$")
ADR_KEY = re.compile(r"^adr-(?P<number>\d{4})$")
OPEN_RISK_STATES = {"open", "assessed", "mitigating", "accepted"}
# The issue register's open state is exactly `open` (#1157): `accepted` is a closure record
# (a retrospective exception), `closed` and `cancelled` are terminal. Keep this in step with
# `OPEN_ISSUE_STATE` in `crates/actions/src/spine/mod.rs`.
OPEN_ISSUE_STATES = {"open"}
# The issue register's closed status vocabulary (#1157), mirroring `ISSUE_STATES` in
# crates/actions/src/spine/mod.rs. The column is free text (0044 has no CHECK): a status outside
# this set is a finding, not a silently exempt row.
ISSUE_STATES = {"open", "accepted", "cancelled", "closed"}
ADR_STATES = {
    # The register's own lifecycle plus the governed-asset states a row passes through: a
    # decision under authoring is `draft`/`in_review`, not a defect.
    "proposed", "accepted", "approved", "superseded", "rejected", "deprecated",
    "draft", "in_review", "archived",
}

SEVERITY_ORDER = {"P0": 0, "P1": 1, "P2": 2}

# #4325: the owner-accepted conformance baseline (`docs/evidence/conformance-baseline.json`)
# records the P0/P1 gaps accepted for rework. A P0/P1 finding the baseline names with a live
# entry (an unexpired `expires`) is accepted, not a gate failure; any other P0/P1 finding still
# fails `--check`. `check-registers` names the benefits-map gap `benefit_map_incomplete` where
# the conformance audit records the same gap as `benefit_profile_incomplete` (missing
# benefits-map edge) — the alias `check-evidence-ratchet.py` and STD.2 carry.
ACCEPTED_BASELINE = Path("docs") / "evidence" / "conformance-baseline.json"
REGISTER_RULE_ALIASES = {"benefit_map_incomplete": "benefit_profile_incomplete"}


def finding(check: str, severity: str, subject: str, detail: str) -> dict[str, str]:
    return {"check": check, "severity": severity, "subject": subject, "detail": detail}


def non_empty(value: Any) -> bool:
    if value is None:
        return False
    if isinstance(value, str):
        return value.strip() != ""
    if isinstance(value, (list, tuple, dict, set)):
        return len(value) > 0
    return True


def as_date(value: Any) -> date | None:
    if not isinstance(value, str) or not value.strip():
        return None
    try:
        return date.fromisoformat(value.strip()[:10])
    except ValueError:
        return None


def load_json(path: Path) -> Any:
    return json.loads(path.read_text(encoding="utf-8"))


def accepted_baseline_subjects(
    repo_root: Path, today: date, baseline: Path | str | None = None
) -> set[tuple[str, str]]:
    """The (rule, subject) pairs the owner-accepted conformance baseline carries while live.

    A missing or unreadable baseline accepts nothing: the gate stays strict. A live entry is one
    with a non-empty `expires` on or after today; an expired entry accepts nothing.
    """
    try:
        path = Path(baseline) if baseline else repo_root / ACCEPTED_BASELINE
        document = load_json(path)
    except (OSError, json.JSONDecodeError):
        return set()
    if not isinstance(document, dict):
        return set()
    accepted: set[tuple[str, str]] = set()
    for entry in document.get("entries") or []:
        if not isinstance(entry, dict):
            continue
        expires = str(entry.get("expires") or "")
        if not expires or expires < today.isoformat():
            continue
        accepted.add((str(entry.get("rule") or ""), str(entry.get("subject") or "")))
    return accepted


def finding_is_accepted(item: dict[str, str], accepted: set[tuple[str, str]]) -> bool:
    check = str(item.get("check") or "")
    subject = str(item.get("subject") or "")
    if (check, subject) in accepted:
        return True
    alias = REGISTER_RULE_ALIASES.get(check)
    return alias is not None and (alias, subject) in accepted


# ── risk register ───────────────────────────────────────────────────────────────


def risk_links(raw: Any) -> list[dict[str, Any]]:
    """The link entries a risk row carries, in either grammar.

    `registers.update` stores links as the object `{cards, requirements, decisions}` — its
    `validate_links` refuses anything else (`crates/actions/src/spine/mod.rs`). The register's
    own rule (`risk_missing`) counts a non-empty array in that object as a link, and the live
    programme risks carry exactly that shape. Older rows and the self-test fixtures carry a bare
    list of entries. Normalise both here: a dict entry is kept, a string entry becomes a
    `relates_to` target, and an entry naming a risk by `target` keeps its `kind` so an
    `escalated_from` edge is still resolved by `item_id` when one is present.
    """
    if isinstance(raw, list):
        return [entry for entry in raw if isinstance(entry, dict)]
    if not isinstance(raw, dict):
        return []
    out: list[dict[str, Any]] = []
    for key in ("cards", "requirements", "decisions"):
        entries = raw.get(key)
        if not isinstance(entries, list):
            continue
        for entry in entries:
            if isinstance(entry, dict):
                out.append(entry)
            elif isinstance(entry, str) and entry.strip():
                out.append({"kind": "relates_to", "target": entry.strip()})
    return out


def check_risks(items: list[dict[str, Any]], today: date) -> list[dict[str, str]]:
    out: list[dict[str, str]] = []
    risks = [row for row in items if str(row.get("kind")) == "risk"]
    by_id = {str(row.get("id")): row for row in risks}
    for row in risks:
        if str(row.get("status")) not in OPEN_RISK_STATES:
            continue
        subject = str(row.get("code") or row.get("title") or row.get("id"))
        missing = [
            name
            for name in ("probability", "impact", "owner_job_id", "review_at")
            if not non_empty(row.get(name))
        ]
        if not non_empty(row.get("links")):
            missing.append("links")
        if missing:
            out.append(
                finding(
                    "risk_incomplete",
                    "P1",
                    subject,
                    f"open risk missing {', '.join(missing)}",
                )
            )
        reviewed = as_date(row.get("review_at"))
        if reviewed is not None and reviewed < today:
            out.append(
                finding(
                    "risk_review_overdue",
                    "P1",
                    subject,
                    f"review_at {reviewed.isoformat()} is before {today.isoformat()}",
                )
            )
        if str(row.get("status")) == "accepted" and not non_empty(row.get("response")):
            out.append(
                finding(
                    "risk_acceptance_unjustified",
                    "P1",
                    subject,
                    "an accepted risk carries no response/rationale",
                )
            )
        if non_empty(row.get("programme_id")):
            links = risk_links(row.get("links"))
            escalations = [link for link in links if link.get("kind") == "escalated_from"]
            # A programme risk is either an escalation aggregate (an escalated_from edge to the
            # project risk it aggregates) or a direct programme risk (a relates_to link to what
            # it threatens — a benefit, a project, a tranche). An unlinked risk is the finding;
            # forcing an escalation edge where no project risk exists would be fiction.
            if not links:
                out.append(
                    finding(
                        "risk_unlinked",
                        "P1",
                        subject,
                        "a programme risk carries no link (escalated_from a project risk, or "
                        "relates_to what it threatens)",
                    )
                )
                continue
            if not escalations:
                continue
            for link in escalations:
                target = by_id.get(str(link.get("item_id")))
                if target is None:
                    out.append(
                        finding(
                            "risk_escalation_unresolved",
                            "P1",
                            subject,
                            f"escalated_from item {link.get('item_id')} is not a risk row",
                        )
                    )
                elif str(target.get("status")) not in OPEN_RISK_STATES:
                    out.append(
                        finding(
                            "risk_escalation_closed",
                            "P1",
                            subject,
                            f"escalated_from risk {link.get('item_id')} is closed",
                        )
                    )
    return out


# ── issue register ──────────────────────────────────────────────────────────────


def check_issues(items: list[dict[str, Any]], today: date) -> list[dict[str, str]]:
    """An open issue is an owned, review-dated record (#1157) — the risk rule's shape
    without probability, impact or the link requirement. A terminal row is exempt."""
    out: list[dict[str, str]] = []
    for row in items:
        if str(row.get("kind")) != "issue":
            continue
        subject = str(row.get("code") or row.get("title") or row.get("id"))
        status = str(row.get("status"))
        # The action's closed vocabulary (#1157): the column is free text, so an unknown status
        # would otherwise be neither work nor terminal and silently escape the rule.
        if status not in ISSUE_STATES:
            out.append(
                finding(
                    "issue_status_invalid",
                    "P1",
                    subject,
                    f"issue status {status!r} is not open, accepted, cancelled or closed",
                )
            )
            continue
        if status not in OPEN_ISSUE_STATES:
            continue
        owner = row.get("owner_job_id") or (row.get("meta") or {}).get("owner")
        missing: list[str] = []
        if not non_empty(owner):
            missing.append("owner_job_id or meta.owner")
        if not non_empty(row.get("review_at")):
            missing.append("review_at")
        if missing:
            out.append(
                finding(
                    "issue_incomplete",
                    "P1",
                    subject,
                    f"open issue missing {', '.join(missing)}",
                )
            )
        reviewed = as_date(row.get("review_at"))
        if reviewed is not None and reviewed < today:
            out.append(
                finding(
                    "issue_review_overdue",
                    "P1",
                    subject,
                    f"review_at {reviewed.isoformat()} is before {today.isoformat()}",
                )
            )
    return out


# ── ADR register ────────────────────────────────────────────────────────────────


def check_adrs(
    rows: list[dict[str, Any]], decisions_dir: Path, contracts: list[dict[str, Any]]
) -> list[dict[str, str]]:
    out: list[dict[str, str]] = []
    files: dict[str, Path] = {}
    for path in sorted(decisions_dir.glob("*.md")):
        match = ADR_FILE.match(path.name)
        if not match:
            continue
        number = match.group("number")
        if number in files:
            out.append(
                finding(
                    "adr_duplicate_file",
                    "P0",
                    f"adr-{number}",
                    f"two source files claim ADR {number}: {files[number].name} and {path.name}",
                )
            )
        files[number] = path

    adr_rows = [row for row in rows if str(row.get("kind")) == "adr"]

    def is_spec_row(row: dict[str, Any]) -> bool:
        """A SPEC_V2 D## decision row, not a file-backed ADR: identified by its meta or key."""
        meta = row.get("meta") or {}
        return bool(meta.get("spec_section")) or str(row.get("key") or "").startswith("spec-d")

    spec_rows = [row for row in adr_rows if is_spec_row(row)]
    adr_rows = [row for row in adr_rows if not is_spec_row(row)]
    for row in spec_rows:
        key = str(row.get("key") or "")
        if not re.fullmatch(r"spec-d\d+", key):
            out.append(finding("adr_bad_key", "P1", key or str(row.get("id")),
                               "a SPEC decision row's key is not spec-dNN"))
        if str(row.get("status") or "") not in ADR_STATES:
            out.append(finding("adr_status_invalid", "P1", key,
                               f"status {row.get('status')!r} is not a register status"))
    # An archived row is history, not a register entry: a superseded key (a renumbering, a
    # re-key migration) is kept for the audit trail and never re-checked against today's file.
    adr_rows = [row for row in adr_rows if str(row.get("status")) != "archived"]
    row_by_number: dict[str, list[dict[str, Any]]] = {}
    for row in adr_rows:
        match = ADR_KEY.match(str(row.get("key") or ""))
        if not match:
            out.append(
                finding(
                    "adr_bad_key",
                    "P1",
                    str(row.get("key") or row.get("id")),
                    "an ADR row's key is not adr-NNNN",
                )
            )
            continue
        row_by_number.setdefault(match.group("number"), []).append(row)
    for number, entries in row_by_number.items():
        if len(entries) > 1:
            out.append(
                finding(
                    "adr_duplicate_row",
                    "P0",
                    f"adr-{number}",
                    f"{len(entries)} governed-asset rows claim ADR {number}",
                )
            )

    for number, path in files.items():
        if number not in row_by_number:
            out.append(
                finding(
                    "adr_missing_row",
                    "P1",
                    f"adr-{number}",
                    f"{path.name} has no governed_asset(kind='adr') row",
                )
            )
    for number in row_by_number:
        if number not in files:
            out.append(
                finding(
                    "adr_orphan_row",
                    "P1",
                    f"adr-{number}",
                    "an ADR row has no source file under docs/decisions",
                )
            )

    projected_meta = any(isinstance(row.get("meta"), dict) for row in adr_rows)
    if adr_rows and not projected_meta:
        out.append(
            finding(
                "adr_meta_not_projected",
                "P1",
                "snapshot.governed_assets",
                "the governed-asset projection omits meta, so content hash, decider and "
                "decided_at cannot be assessed (crates/store/src/snapshot.rs:338)",
            )
        )
    if projected_meta:
        for number, path in files.items():
            for row in row_by_number.get(number, []):
                meta = row.get("meta") or {}
                expected = hashlib.sha256(path.read_bytes()).hexdigest()
                if meta.get("content_sha256") != expected:
                    out.append(
                        finding(
                            "adr_content_mismatch",
                            "P1",
                            f"adr-{number}",
                            "meta.content_sha256 does not match the source file",
                        )
                    )
                status = str(row.get("status") or "")
                if status not in ADR_STATES:
                    out.append(
                        finding(
                            "adr_status_invalid",
                            "P1",
                            f"adr-{number}",
                            f"status {status!r} is not a register status",
                        )
                    )
                if status in {"accepted", "approved"}:
                    if not non_empty(meta.get("decided_at")) or not non_empty(
                        meta.get("deciders")
                    ):
                        out.append(
                            finding(
                                "adr_decider_missing",
                                "P1",
                                f"adr-{number}",
                                "an accepted ADR records no decider or decided_at",
                            )
                        )

    # Supersession graph: every edge resolves, and the graph is acyclic.
    id_to_number = {
        str(row.get("id")): number
        for number, entries in row_by_number.items()
        for row in entries
    }
    edges: dict[str, str] = {}
    for number, entries in row_by_number.items():
        for row in entries:
            for field, reverse in (("supersedes_id", False), ("superseded_by_id", True)):
                target_id = row.get(field)
                if not non_empty(target_id):
                    continue
                if str(target_id) not in id_to_number:
                    out.append(
                        finding(
                            "adr_supersession_dangling",
                            "P1",
                            f"adr-{number}",
                            f"{field} {target_id} is not an ADR row",
                        )
                    )
                    continue
                source, target = (
                    (number, id_to_number[str(target_id)])
                    if not reverse
                    else (id_to_number[str(target_id)], number)
                )
                edges[source] = target
    state: dict[str, int] = {}

    def visit(node: str) -> bool:
        state[node] = 1
        nxt = edges.get(node)
        if nxt is not None:
            if state.get(nxt) == 1:
                return True
            if state.get(nxt, 0) == 0 and visit(nxt):
                return True
        state[node] = 2
        return False

    for node in list(edges):
        if state.get(node, 0) == 0 and visit(node):
            out.append(
                finding(
                    "adr_supersession_cycle",
                    "P0",
                    f"adr-{node}",
                    "the supersession graph contains a cycle",
                )
            )
            break

    # Contracts must cite the ADRs they rest on — or the projection must say it cannot see them.
    if contracts and not any("links" in contract or "meta" in contract for contract in contracts):
        out.append(
            finding(
                "contract_citations_not_projected",
                "P2",
                "snapshot.contracts",
                "the contract projection omits links/meta, so ADR citations cannot be assessed",
            )
        )
    return out


# ── benefits register ───────────────────────────────────────────────────────────


def profile_groups(profile: dict[str, Any]) -> dict[str, bool]:
    baseline = profile.get("baseline")
    placeholder = isinstance(baseline, str) and baseline.strip().lower().startswith(
        "not measured"
    )
    return {
        "identification": all(
            non_empty(profile.get(field))
            for field in ("reference", "description", "category", "objectives",
                          "observable_outcome")
        ),
        "performance": (
            not placeholder
            and all(
                non_empty(profile.get(field))
                for field in ("kpis", "baseline", "target", "measurement_method")
            )
        ),
        "cost": non_empty(profile.get("cost")),
        "conditions": all(
            non_empty(profile.get(field)) for field in ("capabilities", "preconditions")
        ),
        "uncertainty": non_empty(profile.get("risks")),
        "responsibility": all(
            non_empty(profile.get(field))
            for field in ("owner_job_id", "benefit_owner_job_id", "operational_area")
        ),
    }


def check_benefits(
    profiles: list[dict[str, Any]],
    links: list[dict[str, Any]],
    measurements: list[dict[str, Any]],
    transitions: list[dict[str, Any]],
    realisation: list[dict[str, Any]],
) -> list[dict[str, str]]:
    out: list[dict[str, str]] = []
    links_by_benefit: dict[str, list[dict[str, Any]]] = {}
    for link in links:
        links_by_benefit.setdefault(str(link.get("benefit_id")), []).append(link)
    measurements_by_benefit: dict[str, list[dict[str, Any]]] = {}
    for row in measurements:
        measurements_by_benefit.setdefault(str(row.get("benefit_id")), []).append(row)
    transitions_by_benefit: dict[str, list[dict[str, Any]]] = {}
    for row in transitions:
        transitions_by_benefit.setdefault(str(row.get("benefit_id")), []).append(row)
    realisation_by_reference = {str(row.get("reference")): row for row in realisation}

    for profile in profiles:
        reference = str(profile.get("reference") or profile.get("id"))
        benefit_id = str(profile.get("id"))
        subject = reference
        groups = profile_groups(profile)
        missing = [name for name, ok in groups.items() if not ok]
        if missing:
            out.append(
                finding(
                    "benefit_group_incomplete",
                    "P1",
                    subject,
                    f"missing field group(s): {', '.join(missing)}",
                )
            )
        baseline = profile.get("baseline")
        if isinstance(baseline, str) and baseline.strip().lower().startswith("not measured"):
            out.append(
                finding(
                    "benefit_baseline_placeholder",
                    "P1",
                    subject,
                    "the baseline is a placeholder, not a measurement",
                )
            )

        mapped = links_by_benefit.get(benefit_id, [])
        complete = [
            link
            for link in mapped
            if all(
                non_empty(link.get(field))
                for field in (
                    "output_ref",
                    "capability_ref",
                    "operational_outcome",
                    "benefit_id",
                    "strategic_objective",
                )
            )
        ]
        if not complete:
            out.append(
                finding(
                    "benefit_map_incomplete",
                    "P1",
                    subject,
                    "no benefit_link completes output → capability → outcome → benefit → objective",
                )
            )

        rows = measurements_by_benefit.get(benefit_id, [])
        baseline_rows = [row for row in rows if str(row.get("kind")) == "baseline"]
        post_rows = [row for row in rows if str(row.get("kind")) == "post"]
        if not isinstance(baseline, str) or not baseline.strip().lower().startswith(
            "not measured"
        ):
            if not baseline_rows:
                out.append(
                    finding(
                        "benefit_baseline_unmeasured",
                        "P1",
                        subject,
                        "a stated baseline has no baseline measurement row",
                    )
                )
        for transition in transitions_by_benefit.get(benefit_id, []):
            enacted = as_date(transition.get("enacted_at"))
            if enacted is None:
                continue
            posts = [row for row in post_rows if as_date(row.get("measured_at")) is not None]
            if not posts:
                out.append(
                    finding(
                        "benefit_post_missing",
                        "P1",
                        subject,
                        "the transition was enacted and no post measurement exists",
                    )
                )
            elif all(as_date(row.get("measured_at")) < enacted for row in posts):
                out.append(
                    finding(
                        "benefit_post_before_enact",
                        "P1",
                        subject,
                        "every post measurement predates the transition's enacted_at",
                    )
                )

        state = str((realisation_by_reference.get(reference) or {}).get("state") or "")
        if state == "realised" and not post_rows:
            out.append(
                finding(
                    "benefit_realised_without_post",
                    "P0",
                    subject,
                    "the benefit is recorded realised with no post-transition measurement",
                )
            )

    # The owner's 2026-11-26 decision retires the token-spend KPI (recorded on #853 and in
    # docs/evidence/v1-conformance-findings.json: the "Programme appraisal" ADR records
    # quality-with-least-rework as the programme measure and B7's target is the meetings
    # benefit). The register therefore no longer demands a profile carrying "tokens per accepted
    # deliverable": `profile_groups`' performance group already requires a non-empty `kpis`
    # field, so dropping the retired demand loses no completeness check.
    return out


# ── driver ─────────────────────────────────────────────────────────────────────


def run_checks(
    snapshot: Path,
    repo_root: Path,
    today: date | None = None,
    only: set[str] | None = None,
    accepted_baseline: Path | str | None = None,
) -> dict[str, Any]:
    today = today or datetime.now(timezone.utc).date()
    msp = load_json(snapshot / "msp.json")
    artefacts = load_json(snapshot / "artefacts.json")
    architecture = load_json(snapshot / "architecture.json")
    # `only` narrows the strict verdict to one register group for a diagnostic run without
    # inheriting the other registers' findings (#1157); CI's gate is the full check (#1557).
    # The counts stay whole-snapshot; the findings are scoped.
    selected = {"issue", "risk", "adr", "benefit"} if only is None else only
    findings: list[dict[str, str]] = []
    if "issue" in selected:
        findings += check_issues(msp.get("register_items") or [], today)
    if "risk" in selected:
        findings += check_risks(msp.get("register_items") or [], today)
    if "adr" in selected:
        findings += check_adrs(
            artefacts.get("governed_assets") or [],
            repo_root / "docs" / "decisions",
            architecture.get("contracts") or [],
        )
    if "benefit" in selected:
        findings += check_benefits(
            msp.get("benefit_profiles") or [],
            msp.get("benefit_links") or [],
            msp.get("benefit_measurements") or [],
            msp.get("benefit_transitions") or [],
            msp.get("benefit_realisation") or [],
        )
    findings.sort(key=lambda item: (SEVERITY_ORDER[item["severity"]], item["check"], item["subject"]))
    accepted = accepted_baseline_subjects(repo_root, today, accepted_baseline)
    p0_p1 = [item for item in findings if item["severity"] in ("P0", "P1")]
    accepted_count = sum(1 for item in p0_p1 if finding_is_accepted(item, accepted))
    counts = {
        "findings": len(findings),
        "P0": sum(1 for item in findings if item["severity"] == "P0"),
        "P1": sum(1 for item in findings if item["severity"] == "P1"),
        "P2": sum(1 for item in findings if item["severity"] == "P2"),
        "accepted": accepted_count,
        "unaccepted": len(p0_p1) - accepted_count,
        "risks": len([row for row in (msp.get("register_items") or []) if row.get("kind") == "risk"]),
        "issues": len(
            [row for row in (msp.get("register_items") or []) if row.get("kind") == "issue"]
        ),
        "open_issues": len(
            [
                row
                for row in (msp.get("register_items") or [])
                if row.get("kind") == "issue" and str(row.get("status")) in OPEN_ISSUE_STATES
            ]
        ),
        "adr_rows": len(
            [row for row in (artefacts.get("governed_assets") or []) if row.get("kind") == "adr"]
        ),
        "benefit_profiles": len(msp.get("benefit_profiles") or []),
        "benefit_measurements": len(msp.get("benefit_measurements") or []),
    }
    return {
        "schema": "check-registers/v1",
        "generated_at": datetime.now(timezone.utc).isoformat(),
        "snapshot": str(snapshot),
        "summary": counts,
        "findings": findings,
    }


def human(report: dict[str, Any]) -> str:
    counts = report["summary"]
    head = (
        f"check-registers: {counts['findings']} finding(s) — P0 {counts['P0']} / "
        f"P1 {counts['P1']} / P2 {counts['P2']}"
    )
    if counts.get("accepted"):
        head += f" ({counts['accepted']} accepted by the conformance baseline)"
    lines = [
        head,
        f"  risks {counts['risks']} · issues {counts['issues']} (open {counts['open_issues']}) · "
        f"adr rows {counts['adr_rows']} · benefits {counts['benefit_profiles']} · "
        f"measurements {counts['benefit_measurements']}",
    ]
    for item in report["findings"][:40]:
        lines.append(
            f"  {item['severity']}  {item['check']}  {item['subject']}: {item['detail']}"
        )
    if len(report["findings"]) > 40:
        lines.append(f"  … {len(report['findings']) - 40} more")
    return "\n".join(lines)


# ── self-test ──────────────────────────────────────────────────────────────────


def self_test() -> int:
    passed = 0

    def expect(condition: bool, label: str) -> None:
        nonlocal passed
        if not condition:
            raise SystemExit(f"self-test: FAIL — {label}")
        passed += 1

    def checks(report: dict[str, Any]) -> set[str]:
        return {item["check"] for item in report["findings"]}

    today = date(2026, 11, 22)
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        snapshot = root / "snap"
        snapshot.mkdir()
        (root / "docs" / "decisions").mkdir(parents=True)
        (root / "docs" / "decisions" / "0001-first.md").write_text("# ADR 1\n", encoding="utf-8")
        digest = hashlib.sha256((root / "docs" / "decisions" / "0001-first.md").read_bytes()).hexdigest()

        good_risk = {
            "id": "r1", "kind": "risk", "code": "R1", "status": "open",
            "probability": "high", "impact": 4, "owner_job_id": "j1",
            "review_at": "2027-01-01", "links": ["https://example/1"], "response": None,
            "programme_id": None, "project_id": "p1",
        }
        good_issue = {
            "id": "i1", "kind": "issue", "code": "I1", "status": "open",
            "meta": {"owner": "the programme office"}, "owner_job_id": None,
            "review_at": "2027-01-01", "programme_id": None, "project_id": "p1",
        }
        good_profile = {
            "id": "b1", "reference": "B1", "description": "Auditable decisions",
            "category": "strategic", "objectives": ["o"], "observable_outcome": "out",
            "kpis": ["k"], "baseline": "10 decisions", "target": "every choice",
            "measurement_method": "count", "cost": {"amount": 1}, "capabilities": ["c"],
            "preconditions": ["p"], "risks": ["r"], "owner_job_id": "j1",
            "benefit_owner_job_id": "j2", "operational_area": "ops",
        }
        good_link = {
            "benefit_id": "b1", "output_ref": "o", "capability_ref": "c",
            "operational_outcome": "out", "strategic_objective": "s",
        }
        good_measure = {"benefit_id": "b1", "kind": "baseline", "actual_value": "10",
                        "measured_at": "2026-11-01", "measurement_method": "count"}
        good_kpi = {
            **good_profile, "id": "b7", "reference": "B7",
            "description": "Tokens per accepted deliverable",
            "objectives": ["reduce token spend per accepted deliverable"],
            "observable_outcome": "token spend per accepted deliverable falls",
            "baseline": "788206 tokens per deliverable",
            "target": "20% below the baseline",
            "measurement_method": "inference ledger over accepted deliverables",
        }
        good_kpi_link = {**good_link, "benefit_id": "b7"}
        good_kpi_measure = {**good_measure, "benefit_id": "b7"}
        adr_row = {
            "id": "a1", "kind": "adr", "key": "adr-0001", "status": "approved",
            "meta": {"content_sha256": digest, "decided_at": "2026-11-01", "deciders": ["x"]},
            "supersedes_id": None, "superseded_by_id": None,
        }

        def write(risks=None, profiles=None, links=None, measures=None,
                  transitions=None, realisation=None, adrs=None, contracts=None,
                  issues=None):
            (snapshot / "msp.json").write_text(json.dumps({
                "register_items": (risks or []) + (issues or []),
                "benefit_profiles": profiles or [],
                "benefit_links": links or [],
                "benefit_measurements": measures or [],
                "benefit_transitions": transitions or [],
                "benefit_realisation": realisation or [],
            }), encoding="utf-8")
            (snapshot / "artefacts.json").write_text(json.dumps({
                "governed_assets": adrs if adrs is not None else [adr_row],
            }), encoding="utf-8")
            (snapshot / "architecture.json").write_text(json.dumps({
                "contracts": contracts or [],
            }), encoding="utf-8")

        write(risks=[good_risk], profiles=[good_profile, good_kpi],
              links=[good_link, good_kpi_link],
              measures=[good_measure, good_kpi_measure],
              issues=[good_issue],
              realisation=[{"reference": "B1", "state": "on_track"},
                           {"reference": "B7", "state": "on_track"}])
        report = run_checks(snapshot, root, today)
        expect(not checks(report), "the good fixture passes")

        # The owner's 2026-11-26 decision retires the token-spend KPI (#853). A B7 profile that
        # records another measure instead is complete, and the retired token-spend expectation
        # must never re-enter the rule: this case fails if the old "token"+"deliverable" demand
        # is restored, because it carries neither word.
        retired_kpi_profile = {
            **good_kpi,
            "description": "The meetings benefit",
            "objectives": ["hold every planned tranche review"],
            "observable_outcome": "every planned tranche review is held",
            "baseline": "10 reviews",
            "target": "every planned review",
            "measurement_method": "count of held reviews",
        }
        write(profiles=[good_profile, retired_kpi_profile],
              links=[good_link, good_kpi_link],
              measures=[good_measure, good_kpi_measure],
              realisation=[{"reference": "B1", "state": "on_track"},
                           {"reference": "B7", "state": "on_track"}])
        report = run_checks(snapshot, root, today)
        expect("benefit_kpi_unrecorded" not in checks(report),
               "the retired token-spend KPI is not demanded (owner decision 2026-11-26, #853)")

        write(risks=[{**good_risk, "owner_job_id": None}])
        report = run_checks(snapshot, root, today)
        expect("risk_incomplete" in checks(report), "a risk without an owner is refused")

        write(risks=[{**good_risk, "review_at": "2026-01-01"}])
        report = run_checks(snapshot, root, today)
        expect("risk_review_overdue" in checks(report), "an overdue review is refused")

        write(risks=[{**good_risk, "programme_id": "p", "links": ["x"]}])
        report = run_checks(snapshot, root, today)
        expect("risk_unlinked" in checks(report), "a programme risk needs a link")
        write(risks=[{**good_risk, "programme_id": "p",
                      "links": [{"kind": "relates_to", "target": "benefit/B1"}]}])
        report = run_checks(snapshot, root, today)
        expect("risk_unlinked" not in checks(report),
               "a direct programme risk with a relates_to link is operated")

        # The engine's grammar is the object {cards, requirements, decisions}
        # (`validate_links` in crates/actions/src/spine/mod.rs); the live programme risks carry
        # it. A non-empty array in that object is a link, and a string entry is a relates_to
        # target. This is the shape R1-R14 carry, so the rule must read it.
        write(risks=[{**good_risk, "programme_id": "p",
                      "links": {"cards": [], "decisions": [],
                                "requirements": [{"kind": "relates_to", "target": "benefit/B1"}]}}])
        report = run_checks(snapshot, root, today)
        expect("risk_unlinked" not in checks(report),
               "the object link grammar is read as a link")
        write(risks=[{**good_risk, "programme_id": "p",
                      "links": {"cards": [], "decisions": [], "requirements": ["benefit/B1"]}}])
        report = run_checks(snapshot, root, today)
        expect("risk_unlinked" not in checks(report),
               "a string requirement is a relates_to target")
        write(risks=[{**good_risk, "programme_id": "p",
                      "links": {"cards": [], "decisions": [], "requirements": []}}])
        report = run_checks(snapshot, root, today)
        expect("risk_unlinked" in checks(report), "an empty object carries no link")
        # An escalated_from entry keeps its kind in the object grammar and resolves by item_id.
        write(risks=[good_risk,
                     {**good_risk, "id": "r2", "code": "R2", "programme_id": "p",
                      "links": {"cards": [], "decisions": [],
                                "requirements": [{"kind": "escalated_from", "item_id": "r1"}]}}])
        report = run_checks(snapshot, root, today)
        expect("risk_escalation_unresolved" not in checks(report),
               "an escalated_from entry resolves its item_id through the object grammar")
        write(risks=[good_risk,
                     {**good_risk, "id": "r2", "code": "R2", "programme_id": "p",
                      "links": {"cards": [], "decisions": [],
                                "requirements": [{"kind": "escalated_from", "item_id": "nope"}]}}])
        report = run_checks(snapshot, root, today)
        expect("risk_escalation_unresolved" in checks(report),
               "an unresolved escalated_from entry is a finding")

        write(issues=[{**good_issue, "meta": {}, "owner_job_id": None}])
        report = run_checks(snapshot, root, today)
        expect("issue_incomplete" in checks(report), "an issue without an owner is refused")

        write(issues=[{**good_issue, "review_at": None}])
        report = run_checks(snapshot, root, today)
        expect("issue_incomplete" in checks(report), "an issue without a review date is refused")

        write(issues=[{**good_issue, "status": "accepted", "meta": {},
                       "owner_job_id": None, "review_at": None}])
        report = run_checks(snapshot, root, today)
        expect(not checks(report), "a terminal issue needs no owner and no review date")

        write(issues=[{**good_issue, "review_at": "2026-01-01"}])
        report = run_checks(snapshot, root, today)
        expect("issue_review_overdue" in checks(report), "an overdue issue review is refused")

        # The scoped strict verdict: `--only issue` cannot inherit the risk findings. It is a
        # diagnostic scope, not CI's gate (#1557).
        write(risks=[{**good_risk, "owner_job_id": None}], issues=[good_issue])
        report = run_checks(snapshot, root, today, only={"issue"})
        expect(not checks(report), "--only issue ignores a bad risk")
        write(risks=[good_risk], issues=[{**good_issue, "meta": {}}])
        report = run_checks(snapshot, root, today, only={"issue"})
        expect("issue_incomplete" in checks(report), "--only issue still refuses a bad issue")

        write(adrs=[])
        report = run_checks(snapshot, root, today)
        expect("adr_missing_row" in checks(report), "a source ADR without a row is refused")

        write(adrs=[{**adr_row, "meta": {**adr_row["meta"], "content_sha256": "0" * 64}}])
        report = run_checks(snapshot, root, today)
        expect("adr_content_mismatch" in checks(report), "a content-hash mismatch is refused")

        write(adrs=[{**adr_row, "supersedes_id": "a1"}])
        report = run_checks(snapshot, root, today)
        expect("adr_supersession_cycle" in checks(report), "a supersession cycle is refused")

        write(profiles=[{**good_profile, "target": ""}], links=[good_link],
              measures=[good_measure], realisation=[{"reference": "B1", "state": "on_track"}])
        report = run_checks(snapshot, root, today)
        expect("benefit_group_incomplete" in checks(report), "a benefit without a target is refused")

        write(profiles=[{**good_profile, "baseline": "not measured - placeholder"}],
              links=[good_link], measures=[good_measure],
              realisation=[{"reference": "B1", "state": "unbaselined"}])
        report = run_checks(snapshot, root, today)
        expect("benefit_baseline_placeholder" in checks(report), "a placeholder baseline is refused")

        write(profiles=[good_profile], links=[good_link],
              measures=[{"benefit_id": "b1", "kind": "post", "actual_value": "1",
                         "measured_at": "2026-10-01"}],
              transitions=[{"benefit_id": "b1", "enacted_at": "2026-11-01"}],
              realisation=[{"reference": "B1", "state": "realised"}])
        report = run_checks(snapshot, root, today)
        expect("benefit_post_before_enact" in checks(report), "a post before enact is refused")
        expect("benefit_realised_without_post" not in checks(report),
               "a post row exists, so realised is not the no-post finding")

        write(profiles=[good_profile], links=[good_link], measures=[good_measure],
              realisation=[{"reference": "B1", "state": "realised"}])
        report = run_checks(snapshot, root, today)
        expect("benefit_realised_without_post" in checks(report),
               "a realised benefit with no post row is refused")

        # The issue status vocabulary (#1157): the column is free text (0044 has no CHECK), so
        # an unknown status is a finding, not a silently exempt row.
        write(issues=[{**good_issue, "status": "in_progress", "meta": {},
                       "owner_job_id": None, "review_at": None}])
        report = run_checks(snapshot, root, today)
        expect("issue_status_invalid" in checks(report), "an unknown issue status is a finding")

        # The CLI's own exit path — the exact command CI runs. A clean issue register exits 0
        # even while another register is red; a bad issue register exits 1.
        script = str(Path(__file__).resolve())
        write(risks=[{**good_risk, "owner_job_id": None}], issues=[good_issue])
        clean = subprocess.run(
            [sys.executable, script, "--snapshot", str(snapshot), "--repo-root", str(root),
             "--check", "--only", "issue"],
            capture_output=True, text=True, timeout=120,
        )
        expect(clean.returncode == 0,
               "--only issue's CLI exits 0 on a clean issue register with a bad risk")
        write(risks=[good_risk], issues=[{**good_issue, "meta": {}}])
        dirty = subprocess.run(
            [sys.executable, script, "--snapshot", str(snapshot), "--repo-root", str(root),
             "--check", "--only", "issue"],
            capture_output=True, text=True, timeout=120,
        )
        expect(dirty.returncode == 1, "--only issue's CLI exits 1 on a bad issue register")

        # The full-scope CLI path — the exact command CI runs (#1557): a clean four-group
        # snapshot exits 0; a bad risk exits 1 without `--only`.
        write(risks=[good_risk], issues=[good_issue])
        clean_all = subprocess.run(
            [sys.executable, script, "--snapshot", str(snapshot), "--repo-root", str(root),
             "--check"],
            capture_output=True, text=True, timeout=120,
        )
        expect(clean_all.returncode == 0, "the full check's CLI exits 0 on four clean groups")
        write(risks=[{**good_risk, "owner_job_id": None}], issues=[good_issue])
        dirty_all = subprocess.run(
            [sys.executable, script, "--snapshot", str(snapshot), "--repo-root", str(root),
             "--check"],
            capture_output=True, text=True, timeout=120,
        )
        expect(dirty_all.returncode == 1, "the full check's CLI exits 1 on a bad risk")

        # #4325: a P0/P1 finding the owner-accepted conformance baseline names with a live entry
        # is accepted, not a gate failure; an expired entry accepts nothing, and the
        # benefit_map_incomplete -> benefit_profile_incomplete alias resolves.
        baseline = root / "docs" / "evidence" / "conformance-baseline.json"
        baseline.parent.mkdir(parents=True, exist_ok=True)
        write(risks=[{**good_risk, "owner_job_id": None}], issues=[good_issue])
        baseline.write_text(json.dumps({"entries": [
            {"rule": "risk_incomplete", "subject": "R1", "expires": "2099-01-01"}]}),
            encoding="utf-8")
        accepted_all = subprocess.run(
            [sys.executable, script, "--snapshot", str(snapshot), "--repo-root", str(root),
             "--check"],
            capture_output=True, text=True, timeout=120,
        )
        expect(accepted_all.returncode == 0,
               "a P1 finding the live accepted baseline names exits 0")
        baseline.write_text(json.dumps({"entries": [
            {"rule": "risk_incomplete", "subject": "R1", "expires": "2000-01-01"}]}),
            encoding="utf-8")
        expired_all = subprocess.run(
            [sys.executable, script, "--snapshot", str(snapshot), "--repo-root", str(root),
             "--check"],
            capture_output=True, text=True, timeout=120,
        )
        expect(expired_all.returncode == 1,
               "an expired baseline entry does not accept the finding")
        write(profiles=[good_profile], links=[], measures=[good_measure],
              realisation=[{"reference": "B1", "state": "on_track"}])
        baseline.write_text(json.dumps({"entries": [
            {"rule": "benefit_profile_incomplete", "subject": "B1", "expires": "2099-01-01"}]}),
            encoding="utf-8")
        alias_all = subprocess.run(
            [sys.executable, script, "--snapshot", str(snapshot), "--repo-root", str(root),
             "--check"],
            capture_output=True, text=True, timeout=120,
        )
        expect(alias_all.returncode == 0,
               "the benefit_map_incomplete alias accepts the baseline entry")
        baseline.write_text(json.dumps({"entries": [
            {"rule": "risk_incomplete", "subject": "R1", "expires": "2099-01-01"}]}),
            encoding="utf-8")
        other_all = subprocess.run(
            [sys.executable, script, "--snapshot", str(snapshot), "--repo-root", str(root),
             "--check"],
            capture_output=True, text=True, timeout=120,
        )
        expect(other_all.returncode == 1,
               "a finding the baseline does not name still fails --check")
        baseline.unlink()

    print(f"check-registers: self-test OK ({passed} checks)")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--snapshot", default=str(DEFAULT_SNAPSHOT))
    parser.add_argument("--repo-root", default=str(ROOT))
    parser.add_argument("--out")
    parser.add_argument(
        "--check",
        action="store_true",
        help="exit 1 on any P0/P1 finding not covered by a live accepted conformance-baseline entry",
    )
    parser.add_argument(
        "--only",
        action="append",
        choices=["issue", "risk", "adr", "benefit"],
        help="check only this register group (repeatable; a diagnostic scope — CI runs the full check)",
    )
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument(
        "--accepted-baseline",
        help="path to the owner-accepted conformance baseline (default: %s)" % ACCEPTED_BASELINE,
    )
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    snapshot = Path(args.snapshot)
    if not snapshot.exists():
        print(f"check-registers: snapshot {snapshot} does not exist", file=sys.stderr)
        return 2
    report = run_checks(
        snapshot,
        Path(args.repo_root),
        only=set(args.only) if args.only else None,
        accepted_baseline=args.accepted_baseline,
    )
    if args.out:
        Path(args.out).parent.mkdir(parents=True, exist_ok=True)
        Path(args.out).write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(human(report), file=sys.stderr)
    print(json.dumps(report, indent=2))
    if args.check and report["summary"].get("unaccepted", report["summary"]["P0"] + report["summary"]["P1"]):
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
