#!/usr/bin/env python3
"""Shared tranche-exit gate: membership, member receipts and the ready verdict.

One implementation backs both `scripts/check-tranche-exit.py` (the CLI the programme-manager
route and `scripts/programme-record.py` run) and `scripts/audit-programme-conformance.py`
(rule `tranche_exit_unmet`). A tranche is ready only when it has at least one member project
(in the snapshot's `programme.json`, matched on `meta.tranche`) and every member's latest
acceptance receipt is green at the snapshot manifest's `git_sha`.

A receipt is fresh only when its `snapshot.git_sha` equals the snapshot manifest's `git_sha`;
a green receipt from an older head is stale and proves nothing about this one. A member with
no receipt, or an unreadable receipt, is not green.

Also resolves a tranche number from a snapshot's `msp.json` for the act gate: by the tranche
id (`tranches.review` input `id`) or by the review id (`tranches.authorise` input `review_id`).
"""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any, Callable

SCHEMA = "tranche-exit/v1"
GATED_REVIEW_DECISIONS = ("continue", "close")


def members(projects: list[dict[str, Any]], tranche: int) -> list[dict[str, Any]]:
    """The snapshot's member projects for one tranche, sorted by project key."""
    found = [
        project
        for project in projects
        if isinstance(project, dict)
        and str((project.get("meta") or {}).get("tranche")) == str(tranche)
    ]
    return sorted(found, key=lambda project: str(project.get("key") or ""))


def judge_members(
    member_rows: list[dict[str, Any]],
    head_sha: str,
    receipt_for: Callable[[str], dict[str, Any] | None],
    missing_reason: Callable[[str], str] | None = None,
) -> dict[str, Any]:
    """Judge one tranche's members at `head_sha`. Pure; the caller supplies the receipt reader."""
    rows: list[dict[str, Any]] = []
    for project in member_rows:
        key = str(project.get("key") or "?")
        row: dict[str, Any] = {"key": key, "status": project.get("status")}
        try:
            receipt = receipt_for(key)
        except Exception as error:  # an unreadable receipt is not green
            row.update(state="red", reason=f"receipt unreadable: {error}")
            rows.append(row)
            continue
        if receipt is None:
            row.update(
                state="missing",
                reason=(missing_reason(key) if missing_reason else "no receipt"),
            )
            rows.append(row)
            continue
        if not isinstance(receipt, dict):
            row.update(state="red", reason="receipt is not a JSON object")
            rows.append(row)
            continue
        sha = str((receipt.get("snapshot") or {}).get("git_sha") or "")
        verdict = receipt.get("verdict")
        row["receipt_sha"] = sha
        row["verdict"] = verdict
        if sha != head_sha:
            row.update(
                state="stale",
                reason=f"receipt is at {sha or 'no sha'}, the snapshot is at {head_sha}",
            )
        elif verdict != "green":
            row.update(state="red", reason=f"verdict {verdict!r}")
        else:
            row.update(state="green", reason=f"{len(receipt.get('checks') or [])} checks")
        rows.append(row)
    bad = [row for row in rows if row["state"] != "green"]
    return {
        "schema": SCHEMA,
        "snapshot_sha": head_sha,
        "members": rows,
        "ready": not bad and bool(rows),
        "blocking": [f"{row['key']}: {row['state']} — {row['reason']}" for row in bad]
        or ([] if rows else ["the tranche has no members in the snapshot"]),
    }


def judge_snapshot(snapshot: Path, evidence_dir: Path, tranche: int) -> dict[str, Any]:
    """Judge a tranche from a snapshot directory and an evidence directory (CLI semantics)."""
    manifest = json.loads((snapshot / "manifest.json").read_text(encoding="utf-8"))
    programme = json.loads((snapshot / "programme.json").read_text(encoding="utf-8"))
    return judge_snapshot_docs(manifest, programme, evidence_dir, tranche)


def judge_snapshot_docs(
    manifest: dict[str, Any],
    programme: dict[str, Any],
    evidence_dir: Path,
    tranche: int,
) -> dict[str, Any]:
    head = str(manifest.get("git_sha") or "")
    evidence = Path(evidence_dir)

    def receipt_for(key: str) -> dict[str, Any] | None:
        path = evidence / f"{key}.json"
        if not path.exists():
            return None
        return json.loads(path.read_text(encoding="utf-8"))

    def missing(key: str) -> str:
        return f"no receipt at {evidence / (key + '.json')}"

    report = judge_members(
        members((programme or {}).get("projects") or [], tranche),
        head,
        receipt_for,
        missing,
    )
    report["tranche"] = tranche
    return report


def resolve_tranche_number(
    snapshot: Path,
    *,
    tranche_id: str | None = None,
    review_id: str | None = None,
) -> int:
    """Resolve the tranche number a review/authorise act targets from the snapshot's msp.json.

    Raises ValueError (fail closed) when the snapshot or the referenced row is missing.
    """
    msp_path = Path(snapshot) / "msp.json"
    if not msp_path.exists():
        raise ValueError(f"{msp_path} is missing; cannot resolve the reviewed tranche")
    try:
        msp = json.loads(msp_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise ValueError(f"{msp_path} is unreadable: {error}") from error
    if not isinstance(msp, dict):
        raise ValueError(f"{msp_path} is not a JSON object")
    tranches = {
        str(row.get("id")): row
        for row in (msp.get("tranches") or [])
        if isinstance(row, dict) and row.get("id")
    }
    if review_id is not None:
        review = next(
            (
                row
                for row in (msp.get("tranche_reviews") or [])
                if isinstance(row, dict) and str(row.get("id")) == str(review_id)
            ),
            None,
        )
        if review is None:
            raise ValueError(f"review {review_id} is not in {msp_path}")
        tranche_id = str(review.get("tranche_id") or "")
        if not tranche_id:
            raise ValueError(f"review {review_id} names no tranche id")
    if tranche_id is None:
        raise ValueError("a tranche id or a review id is required to resolve the tranche")
    tranche = tranches.get(str(tranche_id))
    if tranche is None:
        raise ValueError(f"tranche {tranche_id} is not in {msp_path}")
    number = tranche.get("number")
    if number is None:
        raise ValueError(f"tranche {tranche_id} has no number in {msp_path}")
    try:
        return int(number)
    except (TypeError, ValueError) as error:
        raise ValueError(f"tranche {tranche_id} has a non-numeric number {number!r}") from error
