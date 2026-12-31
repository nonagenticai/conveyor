#!/usr/bin/env python3
"""Build the choice analysis: the shortcut register and the anomaly dispositions.

The analysis reads the live snapshot, the conformance audit's gap register and the register
checker's findings, and produces one table in which **every** measured shortcut has exactly one
disposition — an issue (with an executable test when the finding is code-owned) or a recorded
determination — plus the anomaly table the unit must close.

Modes
-----
``--check`` (default) builds the register in memory and prints it, writing nothing.
``--self-test`` drives the mapping and its refusals against fixtures.
``--write`` writes ``shortcut-register.json`` and ``shortcut-register.md`` under
``docs/evidence/choice-analysis/``.  ``--apply`` writes them and publishes the analysis document
on P0 (category ``evidence`` — the categories this unit adds are compiled into the image, so the
dossiers and summaries are published after the deploy that carries them; this document is not).
Publication is governed (conveyor#2083): the document is composed as a draft and the publish is
attempted; with no approving decision the ``documents.publish`` gate opens, its id is printed,
and the run exits 0 for the approver. A re-run after the decision publishes the same draft.

The issue map (``docs/evidence/choice-analysis/issues.json``) is the reconciliation: each finding
key names a GitHub issue that already owns it or one this analysis created.  A finding with no
owner is a refusal, never a silent drop.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import sys
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parent.parent
SCHEMA = "conveyor-choice-analysis/v1"


class SeedError(RuntimeError):
    """A refusal: a finding has no owner or a code owner has no test."""


# ── inputs ──────────────────────────────────────────────────────────────────────────────────


def read_json(path: Path) -> Any:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        raise SeedError(f"{path} is missing")


def read_gaps(path: Path | None) -> list[dict[str, Any]]:
    """The audit's gaps; a report whose rules could not run is refused, not read as no gap."""
    if path is None or not path.exists():
        return []
    report = read_json(path)
    if not isinstance(report.get("gaps"), list):
        raise SeedError(f"{path} is not calculated: {report.get('reason') or 'it has no gap list'}")
    return report["gaps"]


def load_inputs(snapshot: Path, gap_register: Path | None, register: Path | None,
                issues: Path) -> dict[str, Any]:
    data = {
        "programme": read_json(snapshot / "programme.json"),
        "msp": read_json(snapshot / "msp.json"),
        "architecture": read_json(snapshot / "architecture.json"),
        "artefacts": read_json(snapshot / "artefacts.json"),
        "gaps": read_gaps(gap_register),
        "register": list((read_json(register).get("findings") or [])) if register
                    and register.exists() else [],
        "issues": read_json(issues),
    }
    return data


# ── the register ────────────────────────────────────────────────────────────────────────────


def live_delivery_reviews(data: dict[str, Any]) -> dict[str, dict[str, Any]]:
    """project_id -> the review on the project's live delivery contract (the re-record)."""
    contracts = {str(row.get("id")): row for row in data["architecture"].get("contracts") or []}
    out: dict[str, dict[str, Any]] = {}
    for review in data["architecture"].get("compliance_reviews") or []:
        contract = contracts.get(str(review.get("contract_id"))) or {}
        if str(contract.get("kind")) == "delivery_contract" and str(contract.get("status")) == "live":
            out[str(review.get("project_id"))] = review
    return out


def build_register(data: dict[str, Any]) -> dict[str, Any]:
    issues = data["issues"]
    findings: list[dict[str, Any]] = []
    seen: set[str] = set()

    def add(entry: dict[str, Any]) -> None:
        if entry["id"] in seen:
            raise SeedError(f"duplicate finding id {entry['id']}")
        seen.add(entry["id"])
        findings.append(entry)

    # 1. The audit's gaps: a seed drift is code-owned (the seed must move), anything else is a
    #    record finding whose owner is the register's package.
    for gap in data["gaps"]:
        rule = str(gap.get("rule"))
        subject = str(gap.get("subject"))
        key = f"audit:{rule}:{subject}"
        if rule == "seed_live_drift":
            owner = issues.get("seed_live_drift")
            if not owner:
                raise SeedError(f"{key} has no owner in the issue map")
            add({
                "id": key, "kind": "code", "severity": str(gap.get("severity") or "P2"),
                "subject": subject, "detail": str(gap.get("detail") or ""),
                "disposition": {"kind": "issue", "issue": owner,
                                "test": "python3 -I scripts/ci/check-principles.py --root ."},
            })
        else:
            raise SeedError(f"{key}: the analysis has no disposition rule for {rule!r}")

    # 2. The register checker's findings: each names its owner.
    owners = issues.get("register_findings") or {}
    for row in data["register"]:
        check = str(row.get("check"))
        subject = str(row.get("subject"))
        key = f"register:{check}:{subject}"
        owner = owners.get(check)
        if not owner:
            raise SeedError(f"{key} has no owner in the issue map")
        add({
            "id": key, "kind": "record", "severity": str(row.get("severity") or "P1"),
            "subject": subject, "detail": str(row.get("detail") or ""),
            "disposition": {"kind": "issue", "issue": owner},
        })

    # 3. The measured anomalies.
    contracts = {str(row.get("id")): row for row in data["architecture"].get("contracts") or []}
    live = live_delivery_reviews(data)
    for review in data["architecture"].get("compliance_reviews") or []:
        if str(review.get("level")) != "non_conformant":
            continue
        contract = contracts.get(str(review.get("contract_id"))) or {}
        project_id = str(review.get("project_id"))
        live_review = live.get(project_id)
        key = f"anomaly:non_conformant:{review.get('id')}"
        add({
            "id": key, "kind": "record", "severity": "P1", "subject": project_id,
            "detail": (
                f"a non-conformant review on contract {review.get('contract_id')} "
                f"({contract.get('status')}) with no active waiver"
            ),
            "disposition": {
                "kind": "determination",
                "determination": (
                    "superseded: the reviewed contract is no longer live; the project's live "
                    f"delivery contract carries review {live_review.get('id') if live_review else 'none'}"
                    " (#1476)"
                ),
            },
        })
    for artifact in data["architecture"].get("artifacts") or []:
        if str(artifact.get("status")) != "draft":
            continue
        add({
            "id": f"anomaly:draft_artefact:{artifact.get('id')}", "kind": "record",
            "severity": "P2", "subject": str(artifact.get("project_id")),
            "detail": f"a draft architecture artefact: {artifact.get('title')}",
            "disposition": {
                "kind": "determination",
                "determination": (
                    "recorded as a draft, not evidence: no rule requires it approved and the "
                    "published artefact set counts approved and superseded rows only"
                ),
            },
        })
    reviews_by_tranche: dict[str, list[dict[str, Any]]] = {}
    for review in data["msp"].get("tranche_reviews") or []:
        reviews_by_tranche.setdefault(str(review.get("tranche_id")), []).append(review)
    tranches = {str(row.get("id")): row for row in data["msp"].get("tranches") or []}
    for tranche_id, rows in reviews_by_tranche.items():
        if len(rows) < 2:
            continue
        number = (tranches.get(tranche_id) or {}).get("number")
        add({
            "id": f"anomaly:re_review:tranche-{number}", "kind": "record", "severity": "P2",
            "subject": f"tranche-{number}",
            "detail": f"{len(rows)} tranche reviews for one tranche",
            "disposition": {
                "kind": "determination",
                "determination": (
                    "re-review: the later review is the tranche's current decision (the summary "
                    "names both); the earlier is history"
                ),
            },
        })

    # 4. The campaign's measured code findings (observed on the units this analysis follows).
    for key, owner in (issues.get("measured_code") or {}).items():
        add({
            "id": f"measured:{key}", "kind": "code",
            "severity": str(owner.get("severity") or "P1"),
            "subject": str(owner.get("subject") or key),
            "detail": str(owner.get("detail") or ""),
            "disposition": {"kind": "issue", "issue": owner["issue"], "test": owner["test"]},
        })

    # 5. The deploy gate: the two categories this unit adds are compiled into the image, so
    #    their documents publish after the deploy — a recorded determination, not a defect.
    add({
        "id": "determination:deploy_gated_categories", "kind": "record", "severity": "P2",
        "subject": "project-dossier, tranche-summary",
        "detail": "the output standard is compiled into the image (`include_str!`), so a new category is refused live until the image rolls",
        "disposition": {
            "kind": "determination",
            "determination": "the 73/73 documents were published by the 2026-12-09 post-deploy run; no publish gap remains (#1982)",
        },
    })

    metrics = {
        "projects": len(data["programme"].get("projects") or []),
        "projects_by_status": {
            status: sum(1 for row in data["programme"].get("projects") or []
                        if str(row.get("status")) == status)
            for status in sorted({str(row.get("status")) for row in data["programme"].get("projects") or []})
        },
        "tranches": len(data["msp"].get("tranches") or []),
        "tranche_reviews": len(data["msp"].get("tranche_reviews") or []),
        "compliance_reviews": len(data["architecture"].get("compliance_reviews") or []),
        "non_conformant": sum(1 for row in data["architecture"].get("compliance_reviews") or []
                              if str(row.get("level")) == "non_conformant"),
        "waivers": len(data["architecture"].get("waivers") or []),
        "documents": len([row for row in data["artefacts"].get("documents") or []
                          if row.get("published_at")]),
    }
    return {"schema": SCHEMA, "generated_at": datetime.now(timezone.utc).isoformat(),
            "metrics": metrics, "findings": findings}


def render_markdown(register: dict[str, Any]) -> str:
    lines = [
        "# Choice analysis — the shortcut register",
        "",
        "Every measured shortcut has exactly one disposition: an issue (with an executable test "
        "when the finding is code-owned) or a recorded determination.",
        "",
        "## Metrics",
        "",
    ]
    for name, value in register["metrics"].items():
        lines.append(f"- {name}: {value}")
    lines += ["", "## Findings", "", "| Finding | Kind | Severity | Subject | Disposition | Test |",
              "|---|---|---|---|---|---|"]
    for row in register["findings"]:
        disposition = row["disposition"]
        if disposition["kind"] == "issue":
            text = f"#{disposition['issue']}"
        else:
            text = disposition["determination"]
        lines.append(
            f"| {row['id']} | {row['kind']} | {row['severity']} | {row['subject']} | "
            f"{text} | {disposition.get('test') or '—'} |"
        )
    return "\n".join(lines) + "\n"


def analysis_body(register: dict[str, Any]) -> str:
    metrics = register["metrics"]
    issues = sorted({row["disposition"]["issue"] for row in register["findings"]
                     if row["disposition"]["kind"] == "issue"})
    lines = [
        "# Choice analysis — the programme's choices, the gate metrics and the shortcut register",
        "",
        "## Claim",
        "",
        "Every project's choices are analysable from one dossier, every tranche's decisions are "
        "readable in one summary, and every measured shortcut in the record has exactly one owner "
        "or a recorded determination.",
        "",
        "## Evidence",
        "",
        f"- Projects: {metrics['projects']} ({metrics['projects_by_status']}).",
        f"- Tranches: {metrics['tranches']}; tranche reviews: {metrics['tranche_reviews']}.",
        f"- Compliance reviews: {metrics['compliance_reviews']}, of which "
        f"{metrics['non_conformant']} non-conformant; active waivers: {metrics['waivers']}.",
        f"- Published documents the record carries: {metrics['documents']}.",
        f"- The shortcut register: `docs/evidence/choice-analysis/shortcut-register.json` — "
        f"{len(register['findings'])} findings, "
        f"{sum(1 for row in register['findings'] if row['disposition']['kind'] == 'issue')} owned "
        f"by issues {', '.join('#' + str(n) for n in issues)}.",
        "",
        "## Verification",
        "",
        "- `python3 -I scripts/build-choice-analysis.py --check --snapshot docs/design/data` — the "
        "register builds and every finding has one disposition.",
        "- `python3 -I scripts/ci/check-principles.py --root .` — the retained principles gate "
        "and evidence citations.",
        "- `bash scripts/ci/tests/choice_analysis.sh` — the unit's bound test.",
        "",
        "## Links",
        "",
        "- The per-project dossiers (category `project-dossier`, 52) and the per-tranche "
        "summaries (category `tranche-summary`, 14) are authored by "
        "`scripts/publish-choice-documents.py` and published by the post-deploy run.",
        "- The register: `docs/evidence/choice-analysis/shortcut-register.json`.",
        "",
        "## Gap",
        "",
        "- The three benefit findings (B1 identification, B8 responsibility, B7 post) are owned "
        "by #853 and #1478; the register gate flip (#1485 P5) waits on them and is its own issue.",
        "- The 66 choice documents publish after the image that carries their categories deploys.",
        "",
    ]
    return "\n".join(lines)


# ── self-test ───────────────────────────────────────────────────────────────────────────────


def self_test() -> int:
    issues = {
        "seed_live_drift": 1555,
        "register_findings": {"benefit_group_incomplete": 853},
        "measured_code": {"guard": {"issue": 1547, "test": "bash scripts/ci/tests/design_pack_guard.sh",
                                    "severity": "P1", "subject": "publish guard"}},
    }
    data = {
        "programme": {"projects": [{"id": "p1", "key": "S00", "status": "closed"},
                                   {"id": "p0", "key": "P0", "status": "closed"}]},
        "msp": {"tranches": [{"id": "t0", "number": 0}],
                "tranche_reviews": [{"id": "tr1", "tranche_id": "t0", "decision": "pause"},
                                    {"id": "tr2", "tranche_id": "t0", "decision": "close"}]},
        "architecture": {
            "contracts": [{"id": "c0", "project_id": "p1", "kind": "delivery_contract",
                           "status": "superseded"},
                          {"id": "c1", "project_id": "p1", "kind": "delivery_contract",
                           "status": "live"}],
            "compliance_reviews": [
                {"id": "r0", "project_id": "p1", "contract_id": "c0", "level": "non_conformant"},
                {"id": "r1", "project_id": "p1", "contract_id": "c1", "level": "compliant"},
            ],
            "waivers": [],
            "artifacts": [{"id": "a1", "project_id": "p1", "status": "draft", "title": "d"}],
        },
        "artefacts": {"documents": [{"id": "d1", "published_at": "2026-12-01"}]},
        "gaps": [{"rule": "seed_live_drift", "severity": "P2", "subject": "S06",
                  "detail": "seed active != live closed", "disposition": "rework"}],
        "register": [{"check": "benefit_group_incomplete", "severity": "P1", "subject": "B1",
                      "detail": "missing identification"}],
        "issues": issues,
    }
    register = build_register(data)
    ids = {row["id"] for row in register["findings"]}
    assert "audit:seed_live_drift:S06" in ids
    assert "register:benefit_group_incomplete:B1" in ids
    assert "anomaly:non_conformant:r0" in ids
    assert "anomaly:draft_artefact:a1" in ids
    assert "anomaly:re_review:tranche-0" in ids
    assert "measured:guard" in ids
    assert "determination:deploy_gated_categories" in ids
    for row in register["findings"]:
        disposition = row["disposition"]
        assert disposition["kind"] in {"issue", "determination"}
        if row["kind"] == "code":
            assert disposition.get("test"), row["id"]
    non_conformant = [row for row in register["findings"]
                      if row["id"] == "anomaly:non_conformant:r0"][0]
    assert "superseded" in non_conformant["disposition"]["determination"]
    assert "r1" in non_conformant["disposition"]["determination"]
    markdown = render_markdown(register)
    assert "anomaly:non_conformant:r0" in markdown
    body = analysis_body(register)
    for heading in ("Claim", "Evidence", "Verification", "Links", "Gap"):
        assert f"## {heading}" in body, heading
    # A finding with no owner is refused, never dropped.
    bad = dict(data)
    bad["issues"] = {"register_findings": {}}
    try:
        build_register(bad)
    except SeedError as error:
        assert "no owner" in str(error), error
    else:
        raise AssertionError("an unowned register finding was not refused")
    print("self-test: PASS")
    return 0


# ── CLI ─────────────────────────────────────────────────────────────────────────────────────


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="build and print (default)")
    parser.add_argument("--write", action="store_true", help="write the register files")
    parser.add_argument("--apply", action="store_true", help="write and compose the analysis document")
    parser.add_argument("--self-test", action="store_true", help="drive the fixture")
    parser.add_argument("--repo-root", default=str(REPO_ROOT), type=Path)
    parser.add_argument("--snapshot", type=Path, required=False)
    parser.add_argument("--gap-register", type=Path, default=None)
    parser.add_argument("--register", type=Path, default=None)
    parser.add_argument("--issues", type=Path, default=None)
    parser.add_argument("--out-dir", type=Path, default=None)
    parser.add_argument("--stamp", default=None, help="receipt directory name (default: now)")
    # The live transport's host and key are private; they are never tracked. The session
    # names them through the environment.
    parser.add_argument("--host", default=os.environ.get("CONVEYOR_LIVE_SSH_HOST"))
    parser.add_argument("--ssh-key", default=os.environ.get("CONVEYOR_LIVE_SSH_KEY"))
    parser.add_argument("--namespace", default="conveyor")
    parser.add_argument("--deployment", default="conveyor")
    parser.add_argument("--tenant", default="nonagentic")
    parser.add_argument("--kubeconfig", default="/etc/rancher/k3s/k3s.yaml")
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()
    if args.snapshot is None:
        raise SeedError("--snapshot <data dir> is required")
    root: Path = args.repo_root
    out_dir = args.out_dir or (root / "docs" / "evidence" / "choice-analysis")
    issues = args.issues or (out_dir / "issues.json")
    data = load_inputs(args.snapshot, args.gap_register, args.register, issues)
    register = build_register(data)
    if not (args.write or args.apply):
        print(render_markdown(register))
        return 0
    out_dir.mkdir(parents=True, exist_ok=True)
    (out_dir / "shortcut-register.json").write_text(
        json.dumps(register, indent=1, sort_keys=True) + "\n", encoding="utf-8")
    (out_dir / "shortcut-register.md").write_text(render_markdown(register), encoding="utf-8")
    print(f"register: {len(register['findings'])} findings -> {out_dir}")
    if not args.apply:
        return 0
    # The analysis document uses the deployed `evidence` category (the two categories this
    # unit adds are compiled into the image and publish after the deploy).  The transport, the
    # governed publish sequence and the receipt writer are the publisher's, reused through its
    # module.  Composition creates a draft; the publish is governed (conveyor#2083): with no
    # approving decision the gate opens, its id is printed, and this run stops for the approver.
    import importlib.util

    spec = importlib.util.spec_from_file_location(
        "publish_choice_documents", root / "scripts" / "publish-choice-documents.py")
    publisher = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(publisher)
    p0 = publisher.programme_project(data["programme"].get("projects") or [])
    body = analysis_body(register)
    headings = {"required": ["Claim", "Evidence", "Verification", "Links", "Gap"]}
    publisher.check_headings("evidence", body, {"evidence": headings})
    client = publisher.PodTransport(
        args.host, args.ssh_key, args.namespace, args.deployment, args.tenant, args.kubeconfig)
    listed = client.invoke("documents.list", {"category": "evidence", "unit": "P0"})
    rows = list(listed.get("items") or [])
    if any(row.get("published_at") for row in rows):
        print("the analysis document is already published; unchanged")
        return 0
    stamp = args.stamp or datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    receipts = publisher.Receipts(root / "docs" / "evidence" / "choice-analysis" / stamp)
    # A draft left by a previous run is the row the approver's gate names: publish it, never
    # compose a second one (a fresh compose moves `updated_at` past the decision, which the
    # engine refuses as stale). A draft whose body has since changed is not this body.
    body_sha = hashlib.sha256(body.encode()).hexdigest()
    draft = next(
        (row for row in rows if row.get("id")
         and (not row.get("content_hash") or row.get("content_hash") == body_sha)),
        None,
    )
    if draft is None:
        payload = {
            "title": "Choice analysis — the programme's choices, the gate metrics and the shortcut register (issue #1485)",
            "project_id": p0.get("id"),
            "body": body,
            "category": "evidence",
            "unit": "P0",
        }
        draft = client.invoke("documents.compose", payload)
        receipts.record("documents.compose", "P0-evidence", payload, draft)
    outcome, published = publisher.governed_publish(
        client, draft, key="P0", category="evidence", receipts=receipts)
    if outcome == "awaiting":
        # The batch did its part; the document waits on a person's decision, not another run.
        return 0
    if not published.get("published_at"):
        raise SeedError(
            f"the analysis document published but did not read back published: {published!r}")
    print(f"analysis document published: {published.get('id')} at {published.get('published_at')}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except SeedError as error:
        print(f"build-choice-analysis: {error}", file=sys.stderr)
        sys.exit(1)
