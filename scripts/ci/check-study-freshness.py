#!/usr/bin/env python3
"""check-study-freshness.py — the live public record's §5 figures against the newest study evidence.

WHY THIS EXISTS
---------------
The study page (`docs/design/Program_Architecture_and_Benefits_Realization.md` §5) asserts figures
measured at one instant and recorded in `docs/evidence/study-snapshot-<date>/figures.json`. Twice
the page silently carried stale counts (#1594: 2026-11-24 figures; #1637: 2026-12-05 figures after
the record moved), and #1705 moved the record again sixteen minutes after a fresh measure. Nothing
recomputed the study against the live record, so the staleness was discovered by hand.

This checker recomputes the same figures from the live public snapshot
(`/design/data/snapshot.js`, the deployed pack's projection of the record) and compares them with
the newest committed evidence. A difference is a loud failure that names the figure, both values,
the evidence directory and the re-measure procedure — the documented response is a session
re-measure, never an edited baseline.

The derivation is `docs/evidence/study-snapshot-2026-12-06/README.md` § Derivation: every figure is
a count over the snapshot's four sections; none is typed from memory. The record stamp
(`generated_at`/`git_sha`) is reported as a secondary signal: it says whether the published record
has been rebuilt since the measure, but only a figure difference fails the check.

Exit codes: 0 parity, 1 drift, 2 the check could not run (unreachable record, no evidence).
"""

from __future__ import annotations

import argparse
import json
import re
import sys
import urllib.error
import urllib.request
from collections import Counter
from pathlib import Path
from typing import Any

LIVE_URL = "https://conveyor.nonagentic.ai/design/data/snapshot.js"
WRAPPER = re.compile(r"window\.CONVEYOR_SNAPSHOT\s*=\s*")

REMEASURE = (
    "re-measure with the documented procedure: take a fresh snapshot of the live record "
    "(scripts/snapshot-live.sh), derive the figures per the evidence README's Derivation table, "
    "and commit a new docs/evidence/study-snapshot-<date>/ with its README; update the study "
    "page §5 from the new evidence"
)


def fail(message: str) -> None:
    print(f"check-study-freshness: REFUSED — {message}", file=sys.stderr)
    sys.exit(2)


def load_text(path: str) -> str:
    if path.startswith("http://") or path.startswith("https://"):
        # The public edge refuses the default Python-urllib user agent (403); name the client.
        request = urllib.request.Request(
            path,
            headers={
                "User-Agent": "conveyor-study-freshness/1 (+https://github.com/nonagenticai/conveyor)",
                "Accept": "application/javascript, text/javascript, */*",
            },
        )
        try:
            with urllib.request.urlopen(request, timeout=60) as response:  # noqa: S310 — fixed https URL or a caller's fixture
                return response.read().decode("utf-8")
        except (urllib.error.URLError, TimeoutError) as error:
            fail(f"the live record is unreachable ({path}): {error}")
    try:
        return Path(path).read_text(encoding="utf-8")
    except OSError as error:
        fail(f"the snapshot cannot be read ({path}): {error}")


def parse_snapshot(text: str) -> dict[str, Any]:
    """Accept the served `window.CONVEYOR_SNAPSHOT = {…}` wrapper or a raw JSON snapshot."""
    match = WRAPPER.search(text)
    body = text[match.end():] if match else text
    body = body.strip().rstrip(";").strip()
    try:
        snapshot = json.loads(body)
    except json.JSONDecodeError as error:
        fail(f"the snapshot is not JSON: {error}")
    for section in ("programme", "msp", "architecture", "artefacts"):
        if not isinstance(snapshot.get(section), dict):
            fail(f"the snapshot has no {section!r} section")
    return snapshot


def newest_evidence(root: Path) -> Path | None:
    parent = root / "docs" / "evidence"
    candidates = sorted(
        (path for path in parent.glob("study-snapshot-*") if (path / "figures.json").is_file()),
        key=lambda path: path.name,
    )
    return candidates[-1] if candidates else None


def grouped(values: list[Any]) -> dict[str, int]:
    """Count non-null values, sorted — the evidence's `{"value": count}` shape."""
    counter = Counter(value for value in values if value is not None)
    return {str(key): counter[key] for key in sorted(counter)}


def grouped_with_unset(values: list[Any]) -> dict[str, int]:
    """As [`grouped`], but a null is the category `unset`, not a row to drop.

    The draft project has no ADM phase or programme stage yet; a distribution that silently
    omitted it would undercount the record (the #1750 re-measure's convention, agreed
    2026-12-07). Only the two real dimensions use this: `legacy_meta_plateau` is a signal that
    a *legacy value* exists, so its count stays value-only and reads `{}` when clean.
    """
    counter = Counter("unset" if value is None else value for value in values)
    return {str(key): counter[key] for key in sorted(counter)}


def figures(snapshot: dict[str, Any]) -> dict[str, Any]:
    """The §5 figures, recomputed by the evidence README's Derivation table."""
    programme = snapshot["programme"]
    msp = snapshot["msp"]
    architecture = snapshot["architecture"]
    artefacts = snapshot["artefacts"]

    projects = programme.get("projects") or []
    project_ids = {project.get("id") for project in projects}
    metas = [project.get("meta") or {} for project in projects]
    contracts = architecture.get("contracts") or []
    reviews = architecture.get("compliance_reviews") or []
    reviewed_contracts = {review.get("contract_id") for review in reviews}
    live_contracts = [contract for contract in contracts if contract.get("status") == "live"]
    live_projects = {
        contract.get("project_id")
        for contract in live_contracts
        if contract.get("project_id") in project_ids
    }

    tranches = msp.get("tranches") or []
    numbers = sorted(
        tranche["number"] for tranche in tranches if isinstance(tranche.get("number"), int)
    )
    tranche_reviews = msp.get("tranche_reviews") or []

    profiles = msp.get("benefit_profiles") or []
    realisation = msp.get("benefit_realisation") or []

    register_items = msp.get("register_items") or []
    registers: dict[str, dict[str, int]] = {}
    for kind in sorted({item.get("kind") for item in register_items if item.get("kind")}):
        registers[kind] = grouped(
            [item.get("status") for item in register_items if item.get("kind") == kind]
        )

    assets = artefacts.get("governed_assets") or []
    documents = artefacts.get("documents") or []
    published = [doc for doc in documents if doc.get("published_at")]
    realization_plans = sorted(
        (
            {"key": asset.get("key"), "status": asset.get("status")}
            for asset in assets
            if asset.get("kind") == "benefits_realization_plan"
        ),
        key=lambda plan: plan["key"] or "",
    )
    strategies_approved = sum(
        1
        for asset in assets
        if str(asset.get("kind") or "").endswith("_strategy")
        and asset.get("status") == "approved"
    )
    plan_kinds = (
        "benefits_realization_plan",
        "information_plan",
        "communications_plan",
        "quality_plan",
        "resource_plan",
        "programme_plan",
    )
    plans_approved = sorted(
        str(asset.get("kind"))
        for asset in assets
        if asset.get("kind") in plan_kinds and asset.get("status") == "approved"
    )
    # #2033: the guide-paired plan documents carry their standard categories, and the four
    # categories are in scope for the coverage gate. Each count is the published documents on
    # the record carrying that category, so the §5 sentence about them is measured, not typed.
    plan_document_categories = (
        "information-plan",
        "communications-plan",
        "quality-plan",
        "resource-plan",
    )

    p0 = next((project for project in projects if project.get("key") == "P0"), None)
    if p0 is None:
        fail("the snapshot has no P0 project")
    p0_meta = p0.get("meta") or {}
    expected_outputs = p0_meta.get("expected_outputs") or []
    closure_outputs = p0_meta.get("closure_outputs") or []
    p0_published_categories = {
        doc.get("category")
        for doc in published
        if doc.get("project_id") == p0.get("id")
    }
    published_outputs = [name for name in expected_outputs if name in p0_published_categories]
    missing_outputs = [name for name in expected_outputs if name not in p0_published_categories]

    stream_matrix = msp.get("stream_matrix") or {}

    iterations = architecture.get("iterations") or []
    dependencies = msp.get("benefit_dependencies") or []
    bindings = msp.get("plan_bindings") or []

    review_decisions = Counter(
        review.get("decision") for review in tranche_reviews if review.get("decision")
    )
    reviews_figure: dict[str, Any] = {"total": len(tranche_reviews)}
    reviews_figure.update({str(key): review_decisions[key] for key in sorted(review_decisions)})

    return {
        "projects": {
            "total": len(projects),
            "status": grouped([project.get("status") for project in projects]),
            "adm_phase": grouped_with_unset([meta.get("adm_phase") for meta in metas]),
            "programme_stage": grouped_with_unset(
                [project.get("programme_stage") for project in projects]
            ),
            "legacy_meta_plateau": grouped([meta.get("plateau") for meta in metas]),
        },
        "tranches": {
            "total": len(tranches),
            "numbers": [numbers[0], numbers[-1]] if numbers else [],
            "states": grouped([tranche.get("state") for tranche in tranches]),
            "reviews": reviews_figure,
        },
        "benefits": {
            "profiles": len(profiles),
            "status": grouped([profile.get("status") for profile in profiles]),
            "links": len(msp.get("benefit_links") or []),
            "measurements": len(msp.get("benefit_measurements") or []),
            "transitions": len(msp.get("benefit_transitions") or []),
            "realisation": grouped([row.get("state") for row in realisation]),
        },
        "contracts": {
            "total": len(contracts),
            "live": len(live_contracts),
            "superseded": sum(1 for contract in contracts if contract.get("status") == "superseded"),
            "kinds": grouped([contract.get("kind") for contract in contracts]),
            "compliance_reviews": len(reviews),
            "levels": grouped([review.get("level") for review in reviews]),
            "live_without_compliance_review": sum(
                1 for contract in live_contracts if contract.get("id") not in reviewed_contracts
            ),
            "projects_with_live_contract": len(live_projects),
            "projects_without_live_contract": len(project_ids - live_projects),
            "projects_without_live_contract_keys": sorted(
                project["key"]
                for project in projects
                if project.get("id") not in live_projects and project.get("key")
            ),
        },
        "registers": registers,
        "artefacts": {
            "governed_assets": len(assets),
            "documents": len(documents),
            "documents_published": len(published),
            "strategies_approved": strategies_approved,
            "realization_plans": realization_plans,
            "plans_approved": plans_approved,
            "plan_documents": {
                category: sum(1 for doc in published if doc.get("category") == category)
                for category in plan_document_categories
            },
        },
        "p0_definition_set": {
            "declared_outputs": len(expected_outputs),
            "published_outputs": len(published_outputs),
            "missing_outputs": missing_outputs,
            "closure_outputs": closure_outputs,
            "closure_outputs_published": {
                name: name in p0_published_categories for name in closure_outputs
            },
        },
        "streams": {
            "streams": len(stream_matrix.get("streams") or []),
            "cells": len(stream_matrix.get("cells") or []),
            "tranches": len(stream_matrix.get("tranches") or []),
            "unassigned": len(stream_matrix.get("unassigned") or []),
        },
        "iterations": {"total": len(iterations), "focus_cells": sum(len(row.get("focus") or []) for row in iterations)},
        "benefit_dependencies": {"total": len(dependencies)},
        "plan_bindings": {"total": len(bindings)},
    }


def leaves(value: Any, prefix: str = "") -> dict[str, Any]:
    """Flatten a figure document to leaf paths; a list is one leaf (it is compared whole)."""
    if isinstance(value, dict):
        flat: dict[str, Any] = {}
        for key, child in value.items():
            flat.update(leaves(child, f"{prefix}.{key}" if prefix else key))
        return flat
    return {prefix: value}


def compare(evidence: Any, live: Any, prefix: str = "") -> list[str]:
    """Every difference between the evidence's figures and the live recomputation.

    The walk is structural, not over the evidence's leaves alone: a category that appears on
    the live record but not in the evidence (a new status bucket, a new register kind) is a
    difference and must be named — a leaf-only walk would silently pass it.
    """
    gaps: list[str] = []
    if isinstance(evidence, dict) and isinstance(live, dict):
        for key in sorted(set(evidence) | set(live)):
            path = f"{prefix}.{key}" if prefix else key
            if key not in live:
                gaps.append(f"{path}: absent from the live record (evidence {evidence[key]!r})")
            elif key not in evidence:
                gaps.append(f"{path}: live {live[key]!r}, absent from the evidence")
            else:
                gaps.extend(compare(evidence[key], live[key], path))
        return gaps
    if evidence != live:
        gaps.append(f"{prefix}: live {live!r}, evidence {evidence!r}")
    return gaps


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--live", action="store_true", help=f"fetch the live record ({LIVE_URL})")
    parser.add_argument(
        "--live-url",
        default=LIVE_URL,
        help="the live record's URL (the fixture serves a snapshot locally through the same path)",
    )
    parser.add_argument("--snapshot", help="a snapshot file (the served JS wrapper or raw JSON)")
    parser.add_argument("--evidence", help="an evidence directory (default: the newest study-snapshot-*)")
    parser.add_argument("--repo-root", default=".", help="the repository root for the evidence search")
    args = parser.parse_args(argv)

    if not args.live and not args.snapshot:
        parser.error("one of --live or --snapshot is required")

    root = Path(args.repo_root).resolve()
    # Print the evidence path as the caller gave it: resolving it would rewrite /var → /private/var
    # on macOS and the fixture (and a person reading the alarm) greps for the named directory.
    evidence_dir = Path(args.evidence) if args.evidence else newest_evidence(root)
    if evidence_dir is None:
        fail(f"no docs/evidence/study-snapshot-*/figures.json under {root}")
    try:
        evidence = json.loads((evidence_dir / "figures.json").read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        fail(f"the evidence figures cannot be read ({evidence_dir}/figures.json): {error}")
    if not isinstance(evidence.get("figures"), dict):
        fail(f"{evidence_dir}/figures.json carries no figures object")

    source = args.live_url if args.live else args.snapshot
    snapshot = parse_snapshot(load_text(source))
    live_figures = figures(snapshot)

    gaps = compare(evidence["figures"], live_figures)
    if gaps:
        print(
            f"DRIFT: the live record's figures differ from {evidence_dir.name} "
            f"({len(gaps)} figure(s)):"
        )
        for gap in gaps:
            print(f"  {gap}")
        print(f"evidence: {evidence_dir}")
        print(f"live record: generated_at {snapshot.get('generated_at')} · git_sha {str(snapshot.get('git_sha'))[:9]}")
        print(f"measured_at {evidence.get('measured_at')}")
        print(REMEASURE)
        return 1

    print(
        f"study freshness: parity — {len(leaves(evidence['figures']))} figures match "
        f"{evidence_dir.name} (measured_at {evidence.get('measured_at')})"
    )
    print(
        f"live record: generated_at {snapshot.get('generated_at')} · "
        f"git_sha {str(snapshot.get('git_sha'))[:9]} — the stamp is a secondary signal; "
        f"only a figure difference fails"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
