#!/usr/bin/env python3
"""Work-package claim check for a `wp/<project-key>-<wp8>-<slug>` branch (ADR 0043).

WHY THIS FILE EXISTS
--------------------
ADR 0043 (`docs/decisions/0043-work-package-pr-lineage.md`) makes a work package the unit of
delivery: one branch `wp/<project-key>-<wp8>-<slug>` (wp8 = the last 8 hex characters of the
WBS `work_package` node UUID, `work_package_lineage.short_id`), one PR, closed against a work-package anchor issue that carries
the `work-package` label and its `wp:<uuid>` label. The legacy claim gate binds a claim to a
`unit` issue through `issue/<n>-*` (`scripts/ci/board.py --contract`), and the local hooks only
matched that branch shape (measured 2026-12-27, `docs/evidence/lineage/todo-surfacing-audit-
2026-12-27.md` Check 2 G3): a `wp/` branch bypassed `block-unready-claim.py` and
`block-over-cap-lane.py`, and `block-unissued-pr.py` denied a `wp/` PR head outright.

This module is the one work-package claim instrument the local hook
(`.claude/hooks/block-unready-claim.py`), the server-side board workflow
(`.github/workflows/board.yml` -> `board.py --branch-claim`) and the offline harness
(`scripts/ci/tests/work_package_claim.sh`) all read. It answers two questions:

1. Does the branch resolve to an OPEN work-package anchor issue (`work-package` + `wp:<uuid>`
   whose UUID ends with the branch `wp8`, and the anchor carries the branch's project-key
   label)? When the branch short form fits several work packages, the claim is refused with
   their full ids, and `--wp <uuid>` says which one is meant.
2. When the sequencing gate is in force (exactly one tranche in state `authorised` or
   `in_review`), is the work package in that tranche's accepted scope baseline with every
   `needs` prerequisite accepted? The pure rule is `issue_contract.wp_baseline_gaps`; when no
   unique active tranche exists the gate is not in force and reports no gap (same rule as the
   sequencing gate, #3788).

PURE BY CONSTRUCTION: no network, git or clock in `claim_gaps`/`verdict`; the CLI is the only
I/O (the `gh issue list` call or a `--anchors` fixture, and the `sequencing` record loader).

CLI:
    work_package_claim.py --ref wp/<project-key>-<wp8>-<slug> [--repo OWNER/NAME] [--json]
    work_package_claim.py --ref ... --anchors anchors.json [--sequencing PATH] [--json]
    work_package_claim.py --self-test

Exit codes: 0 ready, 1 gaps (not ready), 2 unreadable input or usage error.
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import subprocess
import sys
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))
import issue_contract as contract  # noqa: E402 — the pure sequencing rule
import sequencing as sequencing_rules  # noqa: E402 — the one sequencing-record loader
import work_package_lineage as lineage  # noqa: E402 — the one wp branch parser

SCHEMA = "work-package-claim/v1"
REPO = "nonagenticai/conveyor"
DEFAULT_SOURCE = sequencing_rules.DEFAULT_SOURCE
WORK_PACKAGE_LABEL = "work-package"
WP_PREFIX = "wp:"
# A GitHub search cannot find the last 8 characters of an id, so all anchors are read and matched here.
# An answer that reaches the limit may be cut off: it is refused, because it could hide the anchor.
ANCHOR_LIMIT = 2000


def _labels(issue: Any) -> list[str]:
    """The label names of an issue payload (gh `{name}` objects or plain strings)."""
    raw = (issue or {}).get("labels") if isinstance(issue, dict) else None
    names: list[str] = []
    for label in raw or []:
        if isinstance(label, dict):
            name = label.get("name")
        else:
            name = label
        if isinstance(name, str) and name.strip():
            names.append(name.strip())
    return names


def _state(issue: Any) -> str:
    value = (issue or {}).get("state") if isinstance(issue, dict) else None
    return str(value or "").strip().upper()


def _wp_ids(labels: list[str]) -> list[str]:
    return [
        label[len(WP_PREFIX):].strip().lower()
        for label in labels
        if label.lower().startswith(WP_PREFIX) and len(label) > len(WP_PREFIX)
    ]


def parse_ref(ref: str) -> dict[str, Any] | None:
    """The parsed wp branch (`kind == "wp"`), or None for any other ref shape."""
    parsed = lineage.parse_branch(ref)
    if parsed is None or parsed.get("kind") != "wp":
        return None
    return parsed


def _in_project(issue: Any, project: str) -> bool:
    return any(label.lower() == project.lower() for label in _labels(issue))


def _fits(parsed: dict[str, Any], wp_id: str, wp: str | None = None) -> bool:
    named = (wp or "").strip().lower()
    return lineage.branch_fits(parsed, wp_id) and (not named or wp_id.lower() == named)


def matching_anchors(ref: str, anchors: Any, wp: str | None = None) -> list[dict[str, Any]]:
    """The anchor issues (`work-package` + `wp:<uuid>`) that the id in `ref` fits.

    Pure over its inputs. A branch with the full id fits that package only. Should the last
    8 characters fit several anchors, then `anchor_gaps` refuses to choose unless `wp` names
    the one meant.
    """
    parsed = parse_ref(ref)
    if parsed is None:
        return []
    out: list[dict[str, Any]] = []
    for issue in anchors or []:
        if not isinstance(issue, dict):
            continue
        labels = _labels(issue)
        if WORK_PACKAGE_LABEL not in labels:
            continue
        if not any(_fits(parsed, wp_id, wp) for wp_id in _wp_ids(labels)):
            continue
        out.append(issue)
    return out


def old_form(parsed: dict[str, Any], anchors: Any) -> list[str]:
    """The open packages of the project whose first 8 characters the branch shows: for the message only."""
    return sorted({
        wp_id
        for issue in anchors or []
        if isinstance(issue, dict) and _state(issue) in ("", "OPEN")
        for labels in [_labels(issue)]
        if WORK_PACKAGE_LABEL in labels and parsed["project_key"].lower() in [label.lower() for label in labels]
        for wp_id in _wp_ids(labels)
        if not parsed["wp_id"] and wp_id.startswith(parsed["wp8"].lower())
    })


def anchor_gaps(ref: str, anchors: Any, wp: str | None = None) -> list[str]:
    """Why `ref` has no usable work-package anchor (empty when it resolves to an open one)."""
    parsed = parse_ref(ref)
    if parsed is None:
        return [
            f"`{ref}` is not a work-package branch `wp/<project-key>-<wp8>-<slug>` (ADR 0043)"
        ]
    project = parsed["project_key"]
    wp8 = parsed["wp8"].lower()
    matches = matching_anchors(ref, anchors, wp)
    if not matches:
        gap = (
            f"no work-package anchor issue (label `{WORK_PACKAGE_LABEL}` + `wp:{wp or '…' + wp8}`) "
            f"exists for project {project} wp8 {wp8}"
        )
        older = old_form(parsed, anchors)
        if older:
            gap += (
                "; a branch shows the last 8 characters of the id, these are the first 8. Name it "
                + " or ".join(f"`wp/{project}-{lineage.short_id(wp_id)}-<slug>` (`wp:{wp_id}`)" for wp_id in older)
            )
        return [gap]
    open_matches = [issue for issue in matches if _state(issue) in ("", "OPEN")]
    if not open_matches:
        numbers = ", ".join(
            f"#{issue.get('number')}" for issue in matches if issue.get("number") is not None
        )
        return [f"work-package anchor {numbers or wp8} is closed, not open"]
    project_matches = [issue for issue in open_matches if _in_project(issue, project)]
    if not project_matches:
        numbers = ", ".join(
            f"#{issue.get('number')}" for issue in open_matches if issue.get("number") is not None
        )
        return [
            f"work-package anchor {numbers or wp8} does not carry the project-key label "
            f"`{project}` for branch `{ref}`"
        ]
    # A closed anchor counts too: the branch may be meant for that one, and the claim would then
    # be judged on another work package.
    fitting = {
        wp_id: issue
        for issue in matches
        if _in_project(issue, project)
        for wp_id in _wp_ids(_labels(issue))
        if _fits(parsed, wp_id, wp)
    }
    if len(fitting) > 1:
        listed = ", ".join(
            f"wp:{wp_id} (#{issue.get('number')})" for wp_id, issue in sorted(fitting.items())
        )
        return [
            f"`{wp8}` fits {len(fitting)} work packages of {project}: {listed}; name the full id "
            "of the one meant (`--wp <uuid>`, or `WP_ID=<uuid>` before the git command)"
        ]
    return []


def resolve_anchor(ref: str, anchors: Any, wp: str | None = None) -> dict[str, Any] | None:
    """The open anchor issue for `ref` (with its project-key label matching), or None."""
    if anchor_gaps(ref, anchors, wp):
        return None
    parsed = parse_ref(ref)
    assert parsed is not None
    for issue in matching_anchors(ref, anchors, wp):
        if _state(issue) in ("", "OPEN") and _in_project(issue, parsed["project_key"]):
            return issue
    return None


def claim_gaps(
    ref: str, anchors: Any, sequencing_table: Any = None, wp: str | None = None
) -> list[str]:
    """The work-package claim gaps for `ref`: anchor resolution, then sequencing when in force."""
    gaps = anchor_gaps(ref, anchors, wp)
    if gaps:
        return gaps
    anchor = resolve_anchor(ref, anchors, wp)
    parsed = parse_ref(ref)
    assert parsed is not None
    labels = [
        f"wp:{wp_id}"
        for wp_id in _wp_ids(_labels(anchor))
        if _fits(parsed, wp_id, wp)
    ]
    if not labels:
        return [f"work-package anchor #{anchor.get('number')} carries no `wp:<uuid>` label"]
    gaps.extend(contract.wp_baseline_gaps(labels, sequencing_table))
    return list(dict.fromkeys(gaps))


def verdict(
    ref: str,
    anchors: Any,
    sequencing_table: Any = None,
    *,
    sequencing_error: str | None = None,
    at: dt.datetime | None = None,
    wp: str | None = None,
) -> dict[str, Any]:
    """The `work-package-claim/v1` record for `ref` over the given anchor and sequencing inputs."""
    gaps = claim_gaps(ref, anchors, sequencing_table, wp)
    anchor = resolve_anchor(ref, anchors, wp)
    parsed = parse_ref(ref)
    wp_id = None
    if anchor is not None and parsed is not None:
        wp_id = next(
            (value for value in _wp_ids(_labels(anchor)) if _fits(parsed, value, wp)), None
        )
    moment = at or dt.datetime.now(dt.timezone.utc)
    record: dict[str, Any] = {
        "schema": SCHEMA,
        "ref": ref,
        "ready": not gaps,
        "gaps": gaps,
        "anchor": anchor.get("number") if isinstance(anchor, dict) else None,
        "wp_id": wp_id,
        "project": parsed["project_key"] if parsed else None,
        "at": moment.replace(microsecond=0).isoformat().replace("+00:00", "Z"),
    }
    if sequencing_error:
        record["sequencing_error"] = sequencing_error
    return record


def load_anchors(repo: str, fixture: str | None = None) -> list[dict[str, Any]]:
    """The anchor issues from a fixture file/env pin, or `gh issue list` (raises on failure)."""
    if fixture:
        with open(fixture, encoding="utf-8") as handle:
            data = json.load(handle)
    else:
        pinned = os.environ.get("WP_CLAIM_ANCHORS_JSON", "").strip()
        if pinned:
            data = json.loads(pinned)
        else:
            out = subprocess.run(
                [
                    "gh", "issue", "list",
                    "--repo", repo,
                    "--state", "all",
                    "--label", WORK_PACKAGE_LABEL,
                    "--limit", str(ANCHOR_LIMIT),
                    "--json", "number,labels,state",
                ],
                capture_output=True,
                text=True,
                timeout=60,
                check=False,
            )
            if out.returncode != 0:
                raise RuntimeError(
                    f"gh issue list failed (exit {out.returncode}): "
                    f"{(out.stderr or '').strip()[:200]}"
                )
            data = json.loads(out.stdout or "[]")
            if len(data) >= ANCHOR_LIMIT:
                raise ValueError(f"{len(data)} anchors read, which is the limit; the list may be incomplete")
    if isinstance(data, dict):
        data = data.get("issues") or []
    if not isinstance(data, list):
        raise ValueError("the anchor fixture is not a JSON list")
    return data


def load_sequencing(path: str | None) -> tuple[Any, str | None]:
    """The sequencing table and its read error (None when readable or not configured)."""
    source = path or os.environ.get("WP_CLAIM_SEQUENCING_JSON", "").strip() or DEFAULT_SOURCE
    table, error = sequencing_rules.load_sequencing_table(source)
    return table, error


def _self_test() -> int:
    """Offline fixture matrix: the anchor and sequencing rules over fixed inputs."""
    anchors = [
        {
            "number": 3861,
            "state": "OPEN",
            "labels": [
                {"name": "work-package"},
                {"name": "ARCH-BIZ"},
                {"name": "wp:b9e20b7d-9223-5649-b4a8-8c8900d7ae4c"},
            ],
        },
        {
            "number": 3900,
            "state": "CLOSED",
            "labels": [
                {"name": "work-package"},
                {"name": "T0"},
                {"name": "wp:01234567-0000-0000-0000-000089abcdef"},
            ],
        },
    ]
    failures = 0

    def check(name: str, ok: bool) -> None:
        nonlocal failures
        print(f"{'ok' if ok else 'FAIL'}: {name}")
        if not ok:
            failures += 1

    ready = verdict("wp/ARCH-BIZ-00d7ae4c-architecture-contract", anchors)
    check("anchored branch is ready", ready["ready"] and ready["anchor"] == 3861)
    missing = verdict("wp/ARCH-BIZ-deadbeef-example", anchors)
    check("missing anchor is refused", not missing["ready"] and "no work-package anchor" in missing["gaps"][0])
    closed = verdict("wp/T0-89abcdef-example", anchors)
    check("closed anchor is refused", not closed["ready"] and "closed" in closed["gaps"][0])
    wrong_project = verdict("wp/OTHER-00d7ae4c-example", anchors)
    check("project-key mismatch is refused", not wrong_project["ready"])
    not_wp = verdict("issue/4166-x", anchors)
    check("legacy issue branch is not a wp claim", not not_wp["ready"] and "not a work-package branch" in not_wp["gaps"][0])
    shared = anchors + [
        {
            "number": 3862,
            "state": "OPEN",
            "labels": [
                {"name": "work-package"},
                {"name": "ARCH-BIZ"},
                {"name": "wp:aaaaaaaa-0000-4000-8000-111100d7ae4c"},
            ],
        }
    ]
    ambiguous = verdict("wp/ARCH-BIZ-00d7ae4c-example", shared)
    check(
        "a short id shared by two packages is refused with both full ids",
        not ambiguous["ready"]
        and "wp:b9e20b7d-9223-5649-b4a8-8c8900d7ae4c (#3861)" in ambiguous["gaps"][0]
        and "wp:aaaaaaaa-0000-4000-8000-111100d7ae4c (#3862)" in ambiguous["gaps"][0],
    )
    chosen = verdict("wp/ARCH-BIZ-00d7ae4c-example", shared, wp="aaaaaaaa-0000-4000-8000-111100d7ae4c")
    check("--wp names the one meant", chosen["ready"] and chosen["anchor"] == 3862)
    return 1 if failures else 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--repo", default=REPO, help="owner/name (default nonagenticai/conveyor)")
    parser.add_argument("--ref", help="the wp/<project-key>-<wp8>-<slug> branch ref")
    parser.add_argument("--wp", help="the full work-package id, when several share the branch wp8")
    parser.add_argument("--anchors", help="an offline JSON list of anchor issues")
    parser.add_argument("--sequencing", help="the sequencing record (snapshot dir or JSON)")
    parser.add_argument("--json", action="store_true", help="emit the work-package-claim/v1 record")
    parser.add_argument("--self-test", action="store_true", help="run the offline fixture matrix")
    args = parser.parse_args(argv)

    if args.self_test:
        return _self_test()
    if not args.ref:
        parser.error("--ref is required unless --self-test")
    parsed = parse_ref(args.ref)
    if parsed is None:
        print(
            f"{args.ref}: not a work-package branch `wp/<project-key>-<wp8>-<slug>` (ADR 0043)",
            file=sys.stderr,
        )
        return 2
    try:
        anchors = load_anchors(args.repo, args.anchors)
    except (OSError, RuntimeError, ValueError, json.JSONDecodeError) as error:
        print(f"work_package_claim: anchors unreadable: {error}", file=sys.stderr)
        return 2
    table, error = load_sequencing(args.sequencing)
    record = verdict(args.ref, anchors, table, sequencing_error=error, wp=args.wp)
    if args.json:
        print(json.dumps(record))
    elif record["ready"]:
        print(
            f"{args.ref}: work package {record['wp_id']} anchor #{record['anchor']} is ready"
        )
    else:
        print(f"{args.ref}: not ready — {'; '.join(record['gaps'])}")
    return 0 if record["ready"] else 1


if __name__ == "__main__":
    sys.exit(main())
