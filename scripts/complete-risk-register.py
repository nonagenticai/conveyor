#!/usr/bin/env python3
"""Complete the conveyor risk register (conveyor#1483).

The register's source of record is two families of committed JSON:

* ``docs/evidence/rework/<project>/rework-content-<project>.json`` -> ``registers.risk`` — the
  135 project-risk entries. None carries an ``owner_job_id``.
* ``docs/evidence/record/inputs/risk-R*.json`` — the programme risks R1-R17 (R1-R14 are live).

The live rows are read with ``registers.get`` and written with ``registers.update`` through
``scripts/programme-record.py`` (ssh -> kubectl exec -> ``conveyor admin action invoke``), the
evidence-first operator transport. Every write names the version it read, reads the row back,
and a row that is already complete is not written again.

What "complete" means (``docs/SPEC_V2.md`` §5.5; ``scripts/check-registers.py`` ``check_risks``):

* an open/assessed/mitigating/accepted row carries ``probability``, ``impact``,
  ``owner_job_id``, a future ``review_at`` and a non-empty ``{cards, requirements, decisions}``
  link object;
* a programme risk's link object carries at least one entry (the engine's grammar, which
  ``check_risks`` reads after #1483's fix);
* an accepted row that is a rework placeholder ("No project-level risk row was recorded before
  this rework") is retired with a recorded ``response``, never left anonymously accepted.

The owner policy is explicit and auditable. The role text in ``meta.owner`` maps to one of the
organisation's 31 jobs; a row with no role text falls back to the accountable project owner
(``pm``), or ``programme_manager`` for a programme-scope row. The chosen basis is recorded in
``meta.owner_basis`` on the row.

Usage:

  python3 scripts/complete-risk-register.py --check --snapshot docs/design/data
  python3 scripts/complete-risk-register.py --plan  --snapshot docs/design/data
  python3 scripts/complete-risk-register.py --write-sources
  python3 scripts/complete-risk-register.py --apply --snapshot docs/design/data \\
      --evidence docs/evidence/register-1483-apply.jsonl
  python3 scripts/complete-risk-register.py --renew --plan --snapshot docs/design/data
  python3 scripts/complete-risk-register.py --renew --apply --snapshot docs/design/data \\
      --evidence docs/evidence/risk-renew.jsonl
  python3 scripts/complete-risk-register.py --self-test

``--apply`` requires ``CONVEYOR_SSH_KEY`` and ``CONVEYOR_HOST`` (the operator transport's own
contract). ``--check``, ``--plan``, ``--write-sources`` and ``--self-test`` never touch the estate.
"""

from __future__ import annotations

import argparse
import contextlib
import datetime as dt
import io
import json
import os
import pathlib
import subprocess
import sys
import tempfile
from typing import Any

ROOT = pathlib.Path(__file__).resolve().parent.parent
DEFAULT_SNAPSHOT = ROOT / "docs" / "design" / "data"
DEFAULT_EVIDENCE = ROOT / "docs" / "evidence" / "register-1483-apply.jsonl"

OPEN_RISK_STATES = {"open", "assessed", "mitigating", "accepted"}
PLACEHOLDER_TITLE = "No project-level risk row was recorded before this rework"
PLATFORM_PROJECT_ID = "01a1d039-0d39-79ce-84b6-1173b94bc67f"
PLACEHOLDER_RESPONSE = (
    "Archived: the row records that no project-level risk existed before the #526 rework, not a "
    "live risk. The programme's live risks are the 14 programme risk rows; this placeholder is "
    "retired by conveyor#1483."
)
HORIZON_DAYS = 180
# How far before its review date an open risk row is re-dated, so it never crosses while a
# merge group is being checked (conveyor#1980).
RENEWAL_LOOKAHEAD_DAYS = 14

# The owner policy. The role text recorded in `meta.owner` maps to one of the organisation's 22
# jobs; the list is ordered most-specific first. A row with no role text falls back to the
# accountable project owner (pm), or programme_manager for a programme-scope row.
OWNER_RULES: list[tuple[str, str]] = [
    ("programme architect", "architect"),
    ("release manager", "release_manager"),
    ("operations lead", "sre"),
    ("operators", "sre"),
    ("ui owner", "frontend_engineer"),
    ("tool platform owner", "platform_engineer"),
    ("platform owner", "platform_engineer"),
    ("scientific compute", "platform_engineer"),
    ("kata owner", "kata_facilitator"),
    ("coach seat", "kanban_coach"),
    ("platform security", "security_reviewer"),
    ("architecture board", "architect"),
    ("quality manager", "qa_engineer"),
    ("primacy decision", "product_owner"),
    ("conveyor-approver", "reviewer"),
    ("programme office", "programme_manager"),
    ("programme manager", "programme_manager"),
    ("programme owner", "programme_manager"),
    ("sro", "programme_manager"),
    ("bcm", "programme_manager"),
    ("t15 project", "pm"),
    ("t18 lane", "architect"),
]
DEFAULT_OWNER_KEY = "pm"
PROGRAMME_OWNER_KEY = "programme_manager"


class RegisterError(Exception):
    """A source, snapshot or transport error that refuses the run."""


# ── shared small helpers ────────────────────────────────────────────────────────


def non_empty(value: Any) -> bool:
    if value is None:
        return False
    if isinstance(value, str):
        return value.strip() != ""
    if isinstance(value, (list, tuple, dict, set)):
        return len(value) > 0
    return True


def as_date(value: Any) -> dt.date | None:
    if not isinstance(value, str) or not value.strip():
        return None
    try:
        return dt.date.fromisoformat(value.strip()[:10])
    except ValueError:
        return None


def detect_indent(text: str) -> int | None:
    for line in text.splitlines()[1:]:
        if line.startswith(" "):
            return len(line) - len(line.lstrip(" "))
    return None


def parse_json_output(stdout: str) -> dict[str, Any]:
    """The last top-level JSON object in a programme-record output.

    A read prints `== read: ACTION ==` before the row; a write prints the write output and then
    the read-back row. The evidence a caller wants is the last object.
    """
    stripped = stdout.strip()
    decoder = json.JSONDecoder()
    found: dict[str, Any] | None = None
    index = 0
    while index < len(stripped):
        if stripped[index] != "{":
            index += 1
            continue
        try:
            value, end = decoder.raw_decode(stripped[index:])
        except ValueError:
            index += 1
            continue
        if isinstance(value, dict):
            found = value
        index += end  # step past the whole object: its inner objects are not candidates
    if found is None:
        raise RegisterError(f"no JSON object in the transport output: {stripped[:300]!r}")
    return found


# ── the snapshot and the plan ───────────────────────────────────────────────────


def load_snapshot(snapshot: pathlib.Path) -> tuple[list[dict[str, Any]], dict[str, str]]:
    msp_path = snapshot / "msp.json"
    org_path = snapshot / "organisation.json"
    if not msp_path.is_file() or not org_path.is_file():
        raise RegisterError(
            f"no snapshot at {snapshot}; run `bash scripts/ci/fetch-design-pack.sh` first"
        )
    msp = json.loads(msp_path.read_text(encoding="utf-8"))
    org = json.loads(org_path.read_text(encoding="utf-8"))
    jobs = {str(job.get("key")): str(job.get("id")) for job in org.get("jobs") or []}
    rows = [
        row for row in msp.get("register_items") or [] if str(row.get("kind")) == "risk"
    ]
    return rows, jobs


def owner_for(row: dict[str, Any], jobs: dict[str, str]) -> tuple[str, str]:
    text = str((row.get("meta") or {}).get("owner") or "").strip()
    lowered = text.lower()
    for needle, key in OWNER_RULES:
        if needle in lowered:
            return jobs[key], f"meta.owner {text!r} -> the {key} job"
    if non_empty(row.get("programme_id")) or str(row.get("project_id") or "") == PLATFORM_PROJECT_ID:
        return (
            jobs[PROGRAMME_OWNER_KEY],
            "no named role on a programme-scope row -> the accountable programme job "
            f"({PROGRAMME_OWNER_KEY})",
        )
    return (
        jobs[DEFAULT_OWNER_KEY],
        f"no named role -> the accountable project owner ({DEFAULT_OWNER_KEY})",
    )


def plan_row(
    row: dict[str, Any], jobs: dict[str, str], today: dt.date, horizon: dt.date
) -> dict[str, Any] | None:
    """The patch that completes one row, or None when it is already complete."""
    if str(row.get("status") or "") not in OPEN_RISK_STATES:
        return None
    patch: dict[str, Any] = {}
    basis: str | None = None
    if not non_empty(row.get("owner_job_id")):
        owner, basis = owner_for(row, jobs)
        patch["owner_job_id"] = owner
    reviewed = as_date(row.get("review_at"))
    if reviewed is None or reviewed < today:
        patch["review_at"] = horizon.isoformat()
    if (
        str(row.get("title") or "").strip() == PLACEHOLDER_TITLE
        and str(row.get("status") or "") == "accepted"
        and not non_empty(row.get("response"))
    ):
        patch["status"] = "archived"
        patch["response"] = PLACEHOLDER_RESPONSE
        basis = basis or "the rework placeholder is retired with the reason recorded"
    if basis:
        meta = dict(row.get("meta") or {})
        meta["owner_basis"] = basis
        patch["meta"] = meta
    return patch or None


def payload_for(row: dict[str, Any], patch: dict[str, Any]) -> dict[str, Any]:
    """The registers.update input: the patch plus the row's full link object.

    `registers.update` re-validates `risk_missing` against the merged row and `validate_links`
    accepts only the {cards, requirements, decisions} object, so the object travels with every
    write (a no-op replacement when it is unchanged).
    """
    payload: dict[str, Any] = {"id": row["id"]}
    links = row.get("links")
    if isinstance(links, dict):
        payload["links"] = links
    elif isinstance(links, list):
        payload["links"] = {"cards": [], "requirements": links, "decisions": []}
    payload.update(patch)
    return payload


def pending(rows: list[dict[str, Any]], jobs: dict[str, str], today: dt.date, horizon: dt.date):
    planned = []
    remaining = []
    for row in rows:
        if str(row.get("status") or "") not in OPEN_RISK_STATES:
            continue
        patch = plan_row(row, jobs, today, horizon)
        if patch:
            planned.append((row, patch))
            continue
        missing = [
            field
            for field in ("probability", "impact", "owner_job_id", "review_at")
            if not non_empty(row.get(field))
        ]
        if str(row.get("status") or "") == "accepted" and not non_empty(row.get("response")):
            missing.append("response")
        if missing:
            remaining.append((row, missing))
    return planned, remaining


# ── sources ────────────────────────────────────────────────────────────────────


def source_files(root: pathlib.Path) -> list[tuple[pathlib.Path, str]]:
    """(path, kind) pairs: 'rework' carries registers.risk; 'programme' is a risk-R input."""
    found: list[tuple[pathlib.Path, str]] = []
    for path in sorted(root.glob("docs/evidence/rework/*/rework-content-*.json")):
        found.append((path, "rework"))
    for path in sorted(root.glob("docs/evidence/record/inputs/risk-R*.json")):
        found.append((path, "programme"))
    return found


def plan_source_entry(
    entry: dict[str, Any], jobs: dict[str, str], today: dt.date, horizon: dt.date
) -> dict[str, Any] | None:
    """The patch for a committed source entry (it has no id and no live status write)."""
    if str(entry.get("status") or "open") not in OPEN_RISK_STATES:
        return None
    patch: dict[str, Any] = {}
    basis: str | None = None
    if not non_empty(entry.get("owner_job_id")):
        owner, basis = owner_for(entry, jobs)
        patch["owner_job_id"] = owner
    reviewed = as_date(entry.get("review_at"))
    if reviewed is None or reviewed < today:
        patch["review_at"] = horizon.isoformat()
    if basis:
        meta = dict(entry.get("meta") or {})
        meta["owner_basis"] = basis
        patch["meta"] = meta
    return patch or None


def write_sources(
    root: pathlib.Path, jobs: dict[str, str], today: dt.date, horizon: dt.date
) -> list[tuple[pathlib.Path, int]]:
    changed: list[tuple[pathlib.Path, int]] = []
    for path, kind in source_files(root):
        text = path.read_text(encoding="utf-8")
        data = json.loads(text)
        if kind == "rework":
            registers = data.get("registers")
            if not isinstance(registers, dict):
                continue
            entries = registers.get("risk") or registers.get("risks") or []
            targets = [entry for entry in entries if isinstance(entry, dict)]
        else:
            targets = [data] if isinstance(data, dict) else []
        touched = 0
        for entry in targets:
            patch = plan_source_entry(entry, jobs, today, horizon)
            if patch:
                entry.update(patch)
                touched += 1
        if touched:
            indent = detect_indent(text)
            path.write_text(
                json.dumps(data, indent=indent, ensure_ascii=False) + "\n", encoding="utf-8"
            )
            changed.append((path, touched))
    return changed


# ── the operator transport ─────────────────────────────────────────────────────


def record(
    args: list[str], evidence: pathlib.Path | None = None, timeout: int = 120
) -> dict[str, Any]:
    command = [sys.executable, str(ROOT / "scripts" / "programme-record.py"), *args]
    if evidence is not None:
        command += ["--evidence", str(evidence)]
    completed = subprocess.run(command, capture_output=True, text=True, timeout=timeout)
    if completed.returncode != 0:
        message = (completed.stderr or completed.stdout or "").strip()
        raise RegisterError(f"programme-record exited {completed.returncode}: {message[-600:]}")
    return parse_json_output(completed.stdout)


def read_live(row_id: str) -> dict[str, Any]:
    return record(
        [
            "--action",
            "registers.get",
            "--input",
            json.dumps({"id": row_id}),
            "--read-action",
            "registers.get",
            "--read-input",
            json.dumps({"id": row_id}),
            "--quiet",
        ]
    )


def apply(rows: list[dict[str, Any]], jobs: dict[str, str], today: dt.date, horizon: dt.date,
          evidence: pathlib.Path, limit: int | None) -> int:
    if not os.environ.get("CONVEYOR_SSH_KEY") or not os.environ.get("CONVEYOR_HOST"):
        raise RegisterError(
            "the live apply needs CONVEYOR_SSH_KEY and CONVEYOR_HOST (the operator transport)"
        )
    evidence.parent.mkdir(parents=True, exist_ok=True)
    evidence.touch()
    updated = skipped = 0
    open(evidence, "a", encoding="utf-8").close()
    for index, row in enumerate(rows):
        if limit is not None and (updated + skipped) >= limit:
            break
        live = read_live(str(row["id"]))
        patch = plan_row(live, jobs, today, horizon)
        receipt: dict[str, Any] = {
            "row_id": live.get("id"),
            "code": live.get("code"),
            "title": live.get("title"),
            "version": live.get("version"),
            "before": {
                "owner_job_id": live.get("owner_job_id"),
                "review_at": live.get("review_at"),
                "status": live.get("status"),
                "response": live.get("response"),
            },
        }
        if patch is None:
            skipped += 1
            receipt["outcome"] = "already-complete"
        else:
            payload = payload_for(live, patch)
            with tempfile.NamedTemporaryFile(
                "w", encoding="utf-8", suffix=".json", delete=False
            ) as handle:
                json.dump(payload, handle)
                payload_path = handle.name
            try:
                written = record(
                    [
                        "--action",
                        "registers.update",
                        "--input",
                        f"@{payload_path}",
                        "--read-action",
                        "registers.get",
                        "--read-input",
                        json.dumps({"id": live["id"]}),
                        "--if-match",
                        str(live.get("version")),
                        "--quiet",
                    ],
                    evidence=evidence,
                )
            finally:
                os.unlink(payload_path)
            for field, expected in patch.items():
                if field == "meta":
                    continue
                actual = written.get(field)
                if actual != expected:
                    receipt["outcome"] = "read-back-mismatch"
                    receipt["expected"] = patch
                    receipt["read_back"] = written
                    with evidence.open("a", encoding="utf-8") as out:
                        out.write(json.dumps(receipt) + "\n")
                    raise RegisterError(
                        f"{live.get('code') or live.get('id')}: {field} read back as {actual!r}, "
                        f"expected {expected!r}"
                    )
            if "meta" in patch and written.get("meta") != patch["meta"]:
                receipt["outcome"] = "read-back-mismatch"
                receipt["expected_meta"] = patch["meta"]
                receipt["read_back_meta"] = written.get("meta")
                with evidence.open("a", encoding="utf-8") as out:
                    out.write(json.dumps(receipt) + "\n")
                raise RegisterError(
                    f"{live.get('code') or live.get('id')}: meta read back differently"
                )
            updated += 1
            receipt["outcome"] = "updated"
            receipt["patch"] = patch
            receipt["read_back_version"] = written.get("version")
        with evidence.open("a", encoding="utf-8") as out:
            out.write(json.dumps(receipt) + "\n")
        if (updated + skipped) % 20 == 0:
            print(
                f"apply: {updated} updated / {skipped} already complete "
                f"({updated + skipped}/{len(rows)})",
                flush=True,
            )
    print(f"apply: {updated} updated / {skipped} already complete", flush=True)
    return 0


# ── renewal (conveyor#1980) ────────────────────────────────────────────────────


def renewal_plan(
    rows: list[dict[str, Any]], today: dt.date, lookahead_days: int
) -> list[dict[str, Any]]:
    """The open risk rows whose review date falls at or before the look-ahead cutoff.

    A null ``review_at`` is out of scope: that row is ``risk_incomplete``, not overdue.
    """
    cutoff = today + dt.timedelta(days=lookahead_days)
    selected: list[dict[str, Any]] = []
    for row in rows:
        if str(row.get("status") or "") not in OPEN_RISK_STATES:
            continue
        reviewed = as_date(row.get("review_at"))
        if reviewed is not None and reviewed <= cutoff:
            selected.append(row)
    return selected


def renew(
    rows: list[dict[str, Any]],
    today: dt.date,
    lookahead_days: int,
    horizon: dt.date,
    evidence: pathlib.Path,
    limit: int | None,
) -> int:
    """Re-date every open risk row whose review falls inside the look-ahead window.

    Mirrors ``apply``: the live row is read, the write names the version it read, the row is
    read back at the horizon and a receipt is appended. A write the transport refuses is
    receipted as ``refused`` with its error and the next row is tried — never a blind retry.
    """
    if not os.environ.get("CONVEYOR_SSH_KEY") or not os.environ.get("CONVEYOR_HOST"):
        raise RegisterError(
            "the live renew needs CONVEYOR_SSH_KEY and CONVEYOR_HOST (the operator transport)"
        )
    evidence.parent.mkdir(parents=True, exist_ok=True)
    evidence.touch()
    cutoff = today + dt.timedelta(days=lookahead_days)
    selected = renewal_plan(rows, today, lookahead_days)
    renewed = skipped = refused = 0
    for row in selected:
        if limit is not None and (renewed + skipped + refused) >= limit:
            break
        live = read_live(str(row["id"]))
        receipt: dict[str, Any] = {
            "row_id": live.get("id"),
            "code": live.get("code"),
            "title": live.get("title"),
            "version": live.get("version"),
            "before": {"review_at": live.get("review_at")},
        }
        reviewed = as_date(live.get("review_at"))
        if reviewed is None or reviewed > cutoff:
            skipped += 1
            receipt["outcome"] = "already-renewed"
            with evidence.open("a", encoding="utf-8") as out:
                out.write(json.dumps(receipt) + "\n")
            continue
        patch = {"review_at": horizon.isoformat()}
        receipt["patch"] = patch
        payload = payload_for(live, patch)
        with tempfile.NamedTemporaryFile(
            "w", encoding="utf-8", suffix=".json", delete=False
        ) as handle:
            json.dump(payload, handle)
            payload_path = handle.name
        try:
            written = record(
                [
                    "--action",
                    "registers.update",
                    "--input",
                    f"@{payload_path}",
                    "--read-action",
                    "registers.get",
                    "--read-input",
                    json.dumps({"id": live["id"]}),
                    "--if-match",
                    str(live.get("version")),
                    "--quiet",
                ],
                evidence=evidence,
            )
        except RegisterError as error:
            refused += 1
            receipt["outcome"] = "refused"
            receipt["error"] = str(error)
            with evidence.open("a", encoding="utf-8") as out:
                out.write(json.dumps(receipt) + "\n")
            continue
        finally:
            os.unlink(payload_path)
        if as_date(written.get("review_at")) != horizon:
            receipt["outcome"] = "read-back-mismatch"
            receipt["read_back"] = written
            with evidence.open("a", encoding="utf-8") as out:
                out.write(json.dumps(receipt) + "\n")
            raise RegisterError(
                f"{live.get('code') or live.get('id')}: review_at read back as "
                f"{written.get('review_at')!r}, expected {horizon.isoformat()!r}"
            )
        renewed += 1
        receipt["outcome"] = "renewed"
        receipt["read_back_version"] = written.get("version")
        with evidence.open("a", encoding="utf-8") as out:
            out.write(json.dumps(receipt) + "\n")
        if (renewed + skipped + refused) % 20 == 0:
            print(
                f"renew: {renewed} renewed / {skipped} already renewed / {refused} refused "
                f"({renewed + skipped + refused}/{len(selected)})",
                flush=True,
            )
    print(
        f"renew: {renewed} renewed / {skipped} already renewed / {refused} refused",
        flush=True,
    )
    return 0


# ── self-test ──────────────────────────────────────────────────────────────────


def self_test() -> int:
    passed = 0

    def expect(condition: bool, label: str) -> None:
        nonlocal passed
        if not condition:
            raise SystemExit(f"self-test: FAIL — {label}")
        passed += 1

    today = dt.date(2026, 12, 4)
    horizon = today + dt.timedelta(days=HORIZON_DAYS)
    jobs = {
        "architect": "j-architect",
        "release_manager": "j-release",
        "sre": "j-sre",
        "frontend_engineer": "j-frontend",
        "platform_engineer": "j-platform",
        "kata_facilitator": "j-kata",
        "kanban_coach": "j-coach",
        "security_reviewer": "j-security",
        "qa_engineer": "j-qa",
        "product_owner": "j-product",
        "reviewer": "j-reviewer",
        "programme_manager": "j-programme",
        "pm": "j-pm",
        "programme_office": "j-office",
    }
    expect(jobs["pm"] == "j-pm", "the fixture jobs resolve")
    expect(
        owner_for({"meta": {"owner": "the programme architect (conveyor-e2e)"}}, jobs)[0]
        == "j-architect",
        "the programme architect maps to the architect job",
    )
    expect(
        owner_for({"meta": {"owner": "the SRO"}}, jobs)[0] == "j-programme",
        "the SRO maps to the programme job",
    )
    expect(
        owner_for({"programme_id": "p", "meta": {}}, jobs)[0] == "j-programme",
        "a programme-scope row with no role maps to the programme job",
    )
    expect(
        owner_for({"project_id": "other", "meta": {}}, jobs)[0] == "j-pm",
        "a project row with no role maps to the accountable project owner",
    )

    base = {
        "id": "r1",
        "kind": "risk",
        "code": "R1",
        "status": "open",
        "probability": "H",
        "impact": 4,
        "owner_job_id": None,
        "review_at": "2026-01-01",
        "links": {"cards": ["c1"], "requirements": [], "decisions": []},
        "meta": {"owner": "the release manager"},
        "response": None,
        "project_id": "p1",
    }
    patch = plan_row(base, jobs, today, horizon)
    expect(patch is not None, "an incomplete row gets a patch")
    expect(patch["owner_job_id"] == "j-release", "the owner is assigned from the role text")
    expect(patch["review_at"] == horizon.isoformat(), "the review date moves to the horizon")
    expect(patch["meta"]["owner_basis"].startswith("meta.owner"), "the owner basis is recorded")
    expect(
        plan_row({**base, "owner_job_id": "j-release", "review_at": horizon.isoformat()}, jobs, today, horizon)
        is None,
        "a complete row is not written again",
    )
    placeholder = {
        **base,
        "id": "p1",
        "status": "accepted",
        "title": PLACEHOLDER_TITLE,
        "links": {"cards": ["c1"], "requirements": [], "decisions": []},
    }
    patch = plan_row(placeholder, jobs, today, horizon)
    expect(patch is not None and patch["status"] == "archived", "the placeholder is archived")
    expect(patch["response"] == PLACEHOLDER_RESPONSE, "the placeholder records its response")
    expect(
        plan_row({**placeholder, "status": "mitigated"}, jobs, today, horizon) is None,
        "a terminal row is exempt",
    )
    planned, remaining = pending([base], jobs, today, horizon)
    expect(len(planned) == 1 and not remaining, "the plan covers the open row")

    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        (root / "docs/evidence/rework/tranche-0").mkdir(parents=True)
        (root / "docs/evidence/record/inputs").mkdir(parents=True)
        rework = root / "docs/evidence/rework/tranche-0/rework-content-S05.json"
        rework.write_text(
            json.dumps(
                {
                    "registers": {
                        "risk": [
                            {
                                "title": "A risk",
                                "status": "open",
                                "probability": "H",
                                "impact": 4,
                                "review_at": "2026-01-01",
                                "meta": {"owner": "the programme architect"},
                                "links": {"cards": ["c1"], "requirements": [], "decisions": []},
                            }
                        ]
                    }
                },
                indent=2,
            )
            + "\n",
            encoding="utf-8",
        )
        risk = root / "docs/evidence/record/inputs/risk-R1.json"
        risk.write_text(
            json.dumps(
                {
                    "kind": "risk",
                    "code": "R1",
                    "status": "open",
                    "owner_job_id": "j-programme",
                    "review_at": "2026-11-29",
                    "probability": "H",
                    "impact": 5,
                    "links": {"cards": [], "requirements": ["benefit/B3"], "decisions": []},
                },
                indent=1,
            )
            + "\n",
            encoding="utf-8",
        )
        changed = write_sources(root, jobs, today, horizon)
        expect(len(changed) == 2, "both source families are rewritten")
        rewritten = json.loads(rework.read_text(encoding="utf-8"))
        entry = rewritten["registers"]["risk"][0]
        expect(entry["owner_job_id"] == "j-architect", "the source entry gains an owner")
        expect(entry["review_at"] == horizon.isoformat(), "the source review date moves")
        programme = json.loads(risk.read_text(encoding="utf-8"))
        expect(programme["review_at"] == horizon.isoformat(), "the programme input is refreshed")
        expect(write_sources(root, jobs, today, horizon) == [], "a second source write is a no-op")

    # ── renewal (conveyor#1980) ──
    renewal_today = dt.date(2026, 12, 9)
    renewal_horizon = renewal_today + dt.timedelta(days=HORIZON_DAYS)
    expect(RENEWAL_LOOKAHEAD_DAYS == 14, "the look-ahead window is 14 days")
    near = {
        "id": "r-near",
        "kind": "risk",
        "code": "RN1",
        "title": "Near",
        "status": "open",
        "version": 7,
        "review_at": "2026-12-11",
        "links": {"cards": ["c1"], "requirements": [], "decisions": []},
    }
    far = {
        **near,
        "id": "r-far",
        "code": "RN2",
        "title": "Far",
        "version": 3,
        "review_at": "2027-01-31",
        "links": {"cards": ["c2"], "requirements": [], "decisions": []},
    }
    closed = {
        **near,
        "id": "r-closed",
        "code": "RN3",
        "title": "Closed",
        "version": 4,
        "status": "mitigated",
        "review_at": "2026-12-01",
        "links": {"cards": ["c3"], "requirements": [], "decisions": []},
    }
    undated = {**near, "id": "r-undated", "code": "RN4", "title": "Undated", "review_at": None}
    rows = [near, far, closed, undated]
    selected = renewal_plan(rows, renewal_today, RENEWAL_LOOKAHEAD_DAYS)
    expect(
        [row["id"] for row in selected] == ["r-near"],
        "only the open row inside the look-ahead is selected",
    )

    saved_env = {key: os.environ.get(key) for key in ("CONVEYOR_SSH_KEY", "CONVEYOR_HOST")}
    real_record, real_read_live = record, read_live
    os.environ["CONVEYOR_SSH_KEY"] = "self-test-key"
    os.environ["CONVEYOR_HOST"] = "self-test-host"
    try:
        with tempfile.TemporaryDirectory() as tmp:
            # (a) the near row is selected, its write names the version it read and it reads
            # back at the horizon; (b) the far, closed and undated rows get no write.
            evidence = pathlib.Path(tmp) / "renew.jsonl"
            live = {row["id"]: dict(row) for row in rows}
            calls: list[list[str]] = []

            def stub_read_live(row_id: str) -> dict[str, Any]:
                return dict(live[row_id])

            def stub_record(
                args: list[str],
                evidence: pathlib.Path | None = None,
                timeout: int = 120,
            ) -> dict[str, Any]:
                calls.append(list(args))
                payload_path = pathlib.Path(args[args.index("--input") + 1][1:])
                payload = json.loads(payload_path.read_text(encoding="utf-8"))
                updated = dict(live[str(payload["id"])])
                updated.update({key: value for key, value in payload.items() if key != "id"})
                live[str(payload["id"])] = updated
                return dict(updated)

            globals()["read_live"] = stub_read_live
            globals()["record"] = stub_record
            expect(
                renew(
                    rows, renewal_today, RENEWAL_LOOKAHEAD_DAYS, renewal_horizon, evidence, None
                )
                == 0,
                "the renewal run succeeds",
            )
            expect(
                live["r-near"]["review_at"] == renewal_horizon.isoformat(),
                "the in-window row is renewed to the horizon",
            )
            updates = [call for call in calls if call[:2] == ["--action", "registers.update"]]
            expect(len(updates) == 1, "exactly one write is attempted")
            expect(
                updates[0][updates[0].index("--if-match") + 1] == "7",
                "the write carries the version it read",
            )
            expect(
                updates[0][updates[0].index("--read-action") + 1] == "registers.get",
                "the write reads the row back",
            )
            for row_id, expected_at in (
                ("r-far", "2027-01-31"),
                ("r-closed", "2026-12-01"),
                ("r-undated", None),
            ):
                expect(
                    live[row_id]["review_at"] == expected_at,
                    f"{row_id} is outside the window and untouched",
                )
            receipts = [
                json.loads(line)
                for line in evidence.read_text(encoding="utf-8").splitlines()
                if line.strip()
            ]
            expect(
                len(receipts) == 1 and receipts[0]["outcome"] == "renewed",
                "the renewal is receipted",
            )
            expect(receipts[0]["before"]["review_at"] == "2026-12-11", "the before date is kept")
            expect(
                receipts[0]["patch"]["review_at"] == renewal_horizon.isoformat(),
                "the patch date is kept",
            )
            expect(receipts[0]["read_back_version"] == 7, "the read-back version is kept")

            # (c) a refused write is receipted and the row is left unchanged.
            refused_live = {"r-near": dict(near)}
            refused_evidence = pathlib.Path(tmp) / "renew-refused.jsonl"

            def failing_record(
                args: list[str],
                evidence: pathlib.Path | None = None,
                timeout: int = 120,
            ) -> dict[str, Any]:
                raise RegisterError("programme-record exited 1: version conflict")

            globals()["read_live"] = lambda row_id: dict(refused_live[row_id])
            globals()["record"] = failing_record
            expect(
                renew(
                    [near],
                    renewal_today,
                    RENEWAL_LOOKAHEAD_DAYS,
                    renewal_horizon,
                    refused_evidence,
                    None,
                )
                == 0,
                "a refused write does not abort the run",
            )
            expect(
                refused_live["r-near"]["review_at"] == "2026-12-11",
                "a refused write leaves the row unchanged",
            )
            refused = [
                json.loads(line)
                for line in refused_evidence.read_text(encoding="utf-8").splitlines()
                if line.strip()
            ]
            expect(
                len(refused) == 1 and refused[0]["outcome"] == "refused",
                "the refusal is receipted",
            )
            expect("version conflict" in refused[0]["error"], "the receipt carries the error")

            # (d) the plan names the selected row and nothing else.
            snapshot = pathlib.Path(tmp) / "snapshot"
            snapshot.mkdir()
            (snapshot / "msp.json").write_text(
                json.dumps({"register_items": rows}), encoding="utf-8"
            )
            (snapshot / "organisation.json").write_text(json.dumps({"jobs": []}), encoding="utf-8")
            globals()["record"] = real_record
            globals()["read_live"] = real_read_live
            printed = io.StringIO()
            with contextlib.redirect_stdout(printed):
                code = main(
                    ["--renew", "--plan", "--snapshot", str(snapshot), "--today", "2026-12-09"]
                )
            text = printed.getvalue()
            expect(code == 0, "the renewal plan exits 0")
            expect(
                "RN1" in text and "2026-12-11" in text and renewal_horizon.isoformat() in text,
                "the plan names the selected row, its date and the horizon",
            )
            expect(
                "RN2" not in text and "RN3" not in text and "RN4" not in text,
                "the plan excludes the out-of-window, terminal and undated rows",
            )
    finally:
        globals()["record"] = real_record
        globals()["read_live"] = real_read_live
        for key, value in saved_env.items():
            if value is None:
                os.environ.pop(key, None)
            else:
                os.environ[key] = value

    print(f"complete-risk-register: self-test OK ({passed} checks)")
    return 0


# ── CLI ────────────────────────────────────────────────────────────────────────


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--snapshot", type=pathlib.Path, default=DEFAULT_SNAPSHOT)
    parser.add_argument("--root", type=pathlib.Path, default=ROOT)
    parser.add_argument("--today", help="YYYY-MM-DD; defaults to the UTC date")
    parser.add_argument("--horizon-days", type=int, default=HORIZON_DAYS)
    parser.add_argument("--evidence", type=pathlib.Path, default=DEFAULT_EVIDENCE)
    parser.add_argument("--limit", type=int, help="apply at most N writes (a pilot)")
    parser.add_argument("--check", action="store_true", help="offline: the plan covers the gaps")
    parser.add_argument("--plan", action="store_true", help="print the per-row plan")
    parser.add_argument("--write-sources", action="store_true", help="complete the source JSON")
    parser.add_argument("--apply", action="store_true", help="write the live rows")
    parser.add_argument(
        "--renew", action="store_true", help="re-date open rows inside the look-ahead window"
    )
    parser.add_argument("--lookahead-days", type=int, default=RENEWAL_LOOKAHEAD_DAYS)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()

    today = dt.date.fromisoformat(args.today) if args.today else dt.datetime.now(dt.timezone.utc).date()
    horizon = today + dt.timedelta(days=args.horizon_days)

    if args.renew:
        rows, _jobs = load_snapshot(args.snapshot)
        selected = renewal_plan(rows, today, args.lookahead_days)
        cutoff = today + dt.timedelta(days=args.lookahead_days)
        if args.plan:
            print(
                f"renew: {len(selected)} open risk rows review at or before {cutoff}; "
                f"the horizon is {horizon.isoformat()}"
            )
            for row in selected:
                print(
                    f"  {row.get('code') or row.get('id')}: review_at {row.get('review_at')} "
                    f"-> {horizon.isoformat()}"
                )
            return 0
        if args.apply:
            return renew(rows, today, args.lookahead_days, horizon, args.evidence, args.limit)
        parser.print_usage()
        return 2

    if args.write_sources:
        rows, jobs = load_snapshot(args.snapshot)
        changed = write_sources(args.root, jobs, today, horizon)
        for path, touched in changed:
            print(f"source: {path.relative_to(args.root)} — {touched} entries completed")
        print(f"write-sources: {len(changed)} files changed")
        return 0

    rows, jobs = load_snapshot(args.snapshot)
    planned, remaining = pending(rows, jobs, today, horizon)
    if args.plan or args.check:
        print(
            f"plan: {len(rows)} risk rows; {len(planned)} need completion; "
            f"{len(remaining)} remain incomplete after the plan"
        )
        for row, patch in planned:
            fields = ", ".join(sorted(patch))
            print(f"  {row.get('code') or row.get('id')}: {fields}")
        for row, missing in remaining:
            print(f"  UNRESOLVED {row.get('code') or row.get('id')}: {', '.join(missing)}")
        if args.check and remaining:
            return 1
        return 0
    if args.apply:
        return apply(rows, jobs, today, horizon, args.evidence, args.limit)
    parser.print_usage()
    return 2


if __name__ == "__main__":
    try:
        raise SystemExit(main(sys.argv[1:]))
    except RegisterError as error:
        sys.stderr.write(f"complete-risk-register: {error}\n")
        raise SystemExit(1)
