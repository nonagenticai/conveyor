#!/usr/bin/env python3
"""Shared tranche-exit gate: membership, member receipts and the ready verdict.

One implementation backs both `scripts/check-tranche-exit.py` (the CLI the programme-manager
route and `scripts/programme-record.py` run).
(rule `tranche_exit_unmet`). A tranche is ready only when the snapshot manifest is a real
snapshot (non-empty `git_sha` and non-empty `generated_at`; when an expected head sha is
supplied, `git_sha` equals it), it has at least one member project (in the snapshot's
`programme.json`, matched on `meta.tranche`), and every member's latest acceptance receipt is
green at that `git_sha`.

A receipt counts as green only when:

- it is a JSON object whose `snapshot` is an object carrying a non-empty `git_sha` equal to the
  snapshot manifest's `git_sha` (a green receipt from another head, or with no sha, is stale);
- its `verdict` is `"green"`; and
- its `checks` is a non-empty list carrying at least one check whose `result` is `"pass"`.

A member with no receipt, an unreadable/malformed receipt, a stale receipt, a red receipt or a
green receipt with no passing check is not green. Malformed shapes are reported as named red
members; they never raise.

A member declared in `docs/plans/architecture/standing-projects.json` stays open by an owner
decision. It owes the same receipt and, on top, the package rule of `scripts/standing_projects.py`.
A declaration that cannot be trusted refuses every exit.

Also resolves a tranche number from a snapshot's `msp.json` for the act gate: by the tranche
id (`tranches.review` input `id`) or by the review id (`tranches.authorise` input `review_id`).
"""

from __future__ import annotations

import json
import sys
from pathlib import Path
from typing import Any, Callable

if str(Path(__file__).resolve().parent) not in sys.path:
    sys.path.insert(0, str(Path(__file__).resolve().parent))
import standing_projects  # noqa: E402

SCHEMA = "tranche-exit/v1"
GATED_REVIEW_DECISIONS = ("continue", "close")
ROOT = Path(__file__).resolve().parents[1]


def receipt_label(evidence_dir: Path | str, key: str) -> str:
    """Where a missing receipt was looked for, as the published record may carry it.

    The reason text is copied into the derived rework register and the published pack, so it is
    repo-relative when the evidence directory is inside the checkout and never an absolute
    checkout path: a developer home directory or `/home/runner` trips check-data's home-path
    scan, and the reader cannot use a path from another machine anyway.
    """
    path = (Path(evidence_dir) / f"{key}.json").resolve()
    try:
        return str(path.relative_to(ROOT))
    except ValueError:
        directory = Path(evidence_dir).name or "rework"
        return f"{directory}/{key}.json"


def members(projects: list[dict[str, Any]], tranche: int) -> list[dict[str, Any]]:
    """The snapshot's member projects for one tranche, sorted by project key."""
    found = [
        project
        for project in projects
        if isinstance(project, dict)
        and str((project.get("meta") or {}).get("tranche")) == str(tranche)
    ]
    return sorted(found, key=lambda project: str(project.get("key") or ""))


def manifest_problems(
    manifest: Any, expect_sha: str | None = None
) -> list[str]:
    """Why the snapshot manifest cannot prove a fresh exit (empty list when it can)."""
    if not isinstance(manifest, dict):
        return ["snapshot manifest is not a JSON object"]
    problems: list[str] = []
    sha = str(manifest.get("git_sha") or "").strip()
    if not sha:
        problems.append("snapshot manifest has no git_sha")
    elif expect_sha is not None and sha != str(expect_sha).strip():
        problems.append(f"snapshot is at {sha}, expected {expect_sha}")
    if not str(manifest.get("generated_at") or "").strip():
        problems.append("snapshot manifest has no generated_at")
    return problems


def _check_pass(checks: Any) -> tuple[bool, str]:
    if not isinstance(checks, list) or not checks:
        return False, "green receipt carries no checks"
    if not any(
        isinstance(check, dict)
        and str(check.get("result") or "").lower() == "pass"
        for check in checks
    ):
        return False, "green receipt carries no passing check"
    return True, ""


def judge_members(
    member_rows: list[dict[str, Any]],
    head_sha: str,
    receipt_for: Callable[[str], dict[str, Any] | None],
    missing_reason: Callable[[str], str] | None = None,
    problems: list[str] | None = None,
) -> dict[str, Any]:
    """Judge one tranche's members at `head_sha`. Pure; the caller supplies the receipt reader.

    `problems` are snapshot-manifest problems (from `manifest_problems`): any problem makes the
    tranche not ready even when every readable receipt looks green.
    """
    manifest_problems_list = list(problems or [])
    head = str(head_sha or "").strip()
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
        snapshot = receipt.get("snapshot")
        if snapshot is None:
            sha = ""
        elif isinstance(snapshot, dict):
            sha = str(snapshot.get("git_sha") or "").strip()
        else:
            row.update(state="red", reason="receipt malformed: snapshot is not an object")
            rows.append(row)
            continue
        verdict = receipt.get("verdict")
        row["receipt_sha"] = sha
        row["verdict"] = verdict
        checks = receipt.get("checks")
        if not sha:
            row.update(state="stale", reason="receipt names no snapshot.git_sha")
        elif not head:
            row.update(
                state="stale",
                reason=f"receipt is at {sha} but the snapshot manifest has no git_sha",
            )
        elif sha != head:
            row.update(
                state="stale",
                reason=f"receipt is at {sha}, the snapshot is at {head}",
            )
        elif verdict != "green":
            row.update(state="red", reason=f"verdict {verdict!r}")
        else:
            ok, reason = _check_pass(checks)
            if ok:
                row.update(state="green", reason=f"{len(checks)} checks")
            else:
                row.update(state="red", reason=reason)
        rows.append(row)
    return _verdict(rows, head, manifest_problems_list)


def _verdict(rows: list[dict[str, Any]], head: str, problems: list[str]) -> dict[str, Any]:
    """The tranche verdict over judged member rows."""
    bad = [row for row in rows if row["state"] != "green"]
    blocking = list(problems)
    blocking.extend(f"{row['key']}: {row['state']} — {row['reason']}" for row in bad)
    if not rows:
        blocking.append("the tranche has no members in the snapshot")
    return {
        "schema": SCHEMA,
        "snapshot_sha": head,
        "members": rows,
        "ready": bool(rows) and not bad and not problems,
        "blocking": blocking,
    }


def _standing_member_problems(
    key: str,
    entry: dict[str, Any],
    projects: list[Any],
    member_rows: list[dict[str, Any]],
    tranche: int,
) -> list[str]:
    """Why a declared project's live row cannot be matched to its declaration.

    The package rule runs on the member row that carries the declared key. A missing, renamed,
    duplicated or moved row would drop the rule without a trace, so each one refuses the exit.
    """

    def declared_row(project: Any) -> bool:
        return isinstance(project, dict) and (
            str(project.get("key")) == key or str(project.get("id")) == entry["project_id"]
        )

    if entry["tranche"] != tranche:
        if any(declared_row(project) for project in member_rows):
            return [
                f"{key} is declared standing in tranche {entry['tranche']}, "
                "but the live row names another tranche"
            ]
        return []
    rows = [project for project in projects if declared_row(project)]
    if len(rows) != 1:
        return [f"{key} is declared standing in this tranche, but {len(rows)} live rows match it"]
    if str(rows[0].get("key")) != key or str(rows[0].get("id")) != entry["project_id"]:
        return [f"{key} is declared standing, but its live key and project id do not both match"]
    if not any(declared_row(project) for project in member_rows):
        return [
            f"{key} is declared standing in tranche {tranche}, "
            "but the live row names another tranche"
        ]
    return []


def _apply_standing(
    row: dict[str, Any], entry: dict[str, Any], project: dict[str, Any], snapshot: Path | None
) -> None:
    """Add the standing-project rule to a member row; it can refuse a green row, never lift one."""
    standing = standing_projects.judge(entry, project, snapshot)
    row["standing"] = standing
    reasons = list(standing["problems"])
    if row["state"] != "green":
        reasons.insert(0, f"receipt {row['state']}: {row['reason']}")
    elif reasons:
        row["state"] = "red"
    else:
        ongoing = ", ".join(standing["ongoing_titles"]) or "none"
        reasons = [
            f"{len(standing['delivered'])} delivered package(s) accepted; ongoing service work: "
            f"{ongoing}; {row['reason']}"
        ]
    row["reason"] = f"{standing['label']} — " + "; ".join(reasons)


def judge_snapshot_docs(
    manifest: Any,
    programme: Any,
    evidence_dir: Path,
    tranche: int,
    expect_sha: str | None = None,
    snapshot: Path | None = None,
) -> dict[str, Any]:
    """Judge a tranche from snapshot documents and an evidence directory.

    `snapshot` is the directory the documents came from. A declared standing member needs it for
    its work packages and is refused without it.
    """
    problems = manifest_problems(manifest, expect_sha)
    head = (
        str(manifest.get("git_sha") or "").strip()
        if isinstance(manifest, dict)
        else ""
    )
    projects = (programme or {}).get("projects") if isinstance(programme, dict) else []
    evidence = Path(evidence_dir)

    def receipt_for(key: str) -> dict[str, Any] | None:
        path = evidence / f"{key}.json"
        if not path.exists():
            return None
        return json.loads(path.read_text(encoding="utf-8"))

    def missing(key: str) -> str:
        return f"no receipt at {receipt_label(evidence, key)}"

    try:
        declared = standing_projects.load_declaration()
    except standing_projects.DeclarationError as error:
        declared = {}
        problems.append(f"the standing-project declaration is refused: {error}")
    member_rows = members(projects or [], tranche)
    by_key = {str(project.get("key")): project for project in member_rows}
    for key, entry in declared.items():
        problems.extend(_standing_member_problems(key, entry, projects or [], member_rows, tranche))
    report = judge_members(member_rows, head, receipt_for, missing, problems)
    for row in report["members"]:
        if row["key"] in declared:
            _apply_standing(row, declared[row["key"]], by_key[row["key"]], snapshot)
    report = _verdict(report["members"], head, problems)
    report["tranche"] = tranche
    return report


def judge_snapshot(
    snapshot: Path,
    evidence_dir: Path,
    tranche: int,
    expect_sha: str | None = None,
) -> dict[str, Any]:
    """Judge a tranche from a snapshot directory and an evidence directory."""
    manifest = json.loads((snapshot / "manifest.json").read_text(encoding="utf-8"))
    programme = json.loads((snapshot / "programme.json").read_text(encoding="utf-8"))
    return judge_snapshot_docs(
        manifest, programme, evidence_dir, tranche, expect_sha, snapshot=Path(snapshot)
    )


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
