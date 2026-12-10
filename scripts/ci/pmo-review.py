#!/usr/bin/env python3
"""pmo-review.py — one PMO review card for the register rows due within the horizon.

WHY THIS EXISTS
---------------
The register's review dates are the PMO's assurance calendar
(`.claude/skills/pmo-lead/SKILL.md` § Procedure 5). On 2026-12-09 ninety-two issue rows that
#1157 had bulk-dated to 2026-12-08 crossed midnight and redded both merge-group gates fleet-wide
(#1943): the date had been set, but nothing scheduled the review. This script renders the due
cohort from the published register pack and maintains ONE open card naming it, so the review runs
on the calendar instead of after the red.

It never mutates the record: the card is its only GitHub write, and it issues no action and opens
no database. The card names the review's renewal act (`scripts/complete-risk-register.py --renew`,
conveyor#1980) so the due cohort is renewed from the calendar (#1986) — naming it, never running
it.

Exit codes: 0 rendered/updated, 2 the pack is missing or malformed, 3 a gh call failed.
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import tempfile
from datetime import date, timedelta
from pathlib import Path
from typing import Any

TITLE_PREFIX = "PMO register review — due by"

# The register checker's open states (`scripts/check-registers.py`): an issue is open only as
# `open`; `accepted` is a closure record. Keep these in step with that file.
OPEN_STATES = {
    "issue": {"open"},
    "risk": {"open", "assessed", "mitigating", "accepted"},
}


def fail(message: str) -> None:
    print(f"pmo-review: REFUSED — {message}", file=sys.stderr)
    sys.exit(2)


def as_date(value: Any) -> date | None:
    if value is None:
        return None
    try:
        return date.fromisoformat(str(value)[:10])
    except ValueError:
        return None


def load_pack(data_dir: Path) -> dict[str, Any]:
    path = data_dir / "msp.json"
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except OSError as error:
        fail(f"{path} is unreadable ({error}); materialise the pack with fetch-design-pack.sh")
    except json.JSONDecodeError as error:
        fail(f"{path} is not JSON ({error})")


def select(pack: dict[str, Any], today: date, horizon_days: int) -> tuple[list[dict[str, Any]], dict[str, int]]:
    """The open rows due by `today + horizon`, and the open-row totals per kind."""
    end = today + timedelta(days=horizon_days)
    due: list[dict[str, Any]] = []
    open_totals = {"issue": 0, "risk": 0}
    for item in pack.get("register_items") or []:
        kind = str(item.get("kind") or "")
        if kind not in OPEN_STATES or str(item.get("status")) not in OPEN_STATES[kind]:
            continue
        open_totals[kind] += 1
        reviewed = as_date(item.get("review_at"))
        if reviewed is not None and reviewed <= end:
            due.append(item)
    due.sort(key=lambda row: (str(row.get("review_at")), str(row.get("kind")), str(row.get("code") or row.get("title"))))
    return due, open_totals


def cell(value: Any) -> str:
    text = str(value if value is not None else "").strip()
    return text.replace("|", "\\|") or "—"


def render(
    due: list[dict[str, Any]],
    open_totals: dict[str, int],
    today: date,
    horizon_days: int,
    generated_at: str,
) -> tuple[str, str]:
    end = today + timedelta(days=horizon_days)
    title = f"{TITLE_PREFIX} {end.isoformat()}"
    counts = {"issue": 0, "risk": 0}
    overdue = {"issue": 0, "risk": 0}
    for row in due:
        kind = str(row.get("kind"))
        counts[kind] += 1
        reviewed = as_date(row.get("review_at"))
        if reviewed is not None and reviewed < today:
            overdue[kind] += 1

    lines = [
        "<!-- pmo-review-card -->",
        f"# PMO register review — rows due by {end.isoformat()}",
        "",
        f"Rendered {today.isoformat()} from the published register pack "
        f"(`docs/design/data/msp.json`, generated_at {cell(generated_at)}); horizon "
        f"{horizon_days} day(s). Maintained by `.github/workflows/pmo-review.yml` — do not edit "
        "this card by hand.",
        "",
        "**Procedure** (`pmo-lead`): read one scope with `registers.list`; re-date an open row with "
        "`registers.update` (`If-Match` and a `response` naming the evidence) and read it back with "
        "`registers.get`; close only on a recorded resolution. One bounded check per blocker; no "
        "watch loops. Never edit this card to change a date — the register is the record.",
        "",
        "**Renewal act** (`pmo-lead` Procedure 5): this card is the trigger — when its risk rows "
        "fall due, renew the cohort with `python3 scripts/complete-risk-register.py --renew "
        "--apply` (default look-ahead 14 day(s), `--lookahead-days` to widen; rows re-dated 180 "
        "day(s) out) and link the run's evidence "
        "`docs/evidence/register/<date>/risk-renewal.jsonl` in the review comment. This card never "
        "runs it: it is read-or-create only.",
        "",
        "| Kind | Due | Overdue | Open rows in the pack |",
        "|---|---|---|---|",
        f"| issue | {counts['issue']} | {overdue['issue']} | {open_totals['issue']} |",
        f"| risk | {counts['risk']} | {overdue['risk']} | {open_totals['risk']} |",
        "",
        "## Due rows",
        "",
    ]
    if due:
        lines += [
            "| Kind | Ref | Title | review_at | Status |",
            "|---|---|---|---|---|",
        ]
        for row in due:
            lines.append(
                "| "
                + " | ".join(
                    [
                        cell(row.get("kind")),
                        f"`{cell(row.get('code') or str(row.get('id') or '')[:8])}`",
                        cell(row.get("title")),
                        cell(row.get("review_at")),
                        cell(row.get("status")),
                    ]
                )
                + " |"
            )
    else:
        lines.append("No open register row is due within the horizon.")
    lines.append("")
    return title, "\n".join(lines)


def gh(args: list[str]) -> str:
    result = subprocess.run(["gh", *args], capture_output=True, text=True, check=False)
    if result.returncode != 0:
        print(f"pmo-review: gh {' '.join(args)} failed: {result.stderr.strip()}", file=sys.stderr)
        sys.exit(3)
    return result.stdout


def apply_card(repo: str, title: str, body: str) -> str:
    """Create, or update in place, the one open card. Returns the card's number or URL."""
    existing = json.loads(gh(["issue", "list", "--repo", repo, "--state", "open", "--limit", "200", "--json", "number,title"]))
    card = next((row for row in existing if str(row.get("title", "")).startswith(TITLE_PREFIX)), None)
    with tempfile.NamedTemporaryFile("w", encoding="utf-8", suffix=".md", delete=False) as handle:
        handle.write(body)
        body_path = handle.name
    try:
        if card is None:
            return gh(["issue", "create", "--repo", repo, "--title", title, "--body-file", body_path]).strip()
        number = str(card["number"])
        gh(["issue", "edit", number, "--repo", repo, "--title", title, "--body-file", body_path])
        return f"#{number}"
    finally:
        Path(body_path).unlink(missing_ok=True)


def main() -> None:
    parser = argparse.ArgumentParser(description="Render the PMO register review card for the due cohort.")
    parser.add_argument("--data", required=True, help="the materialised pack's data directory")
    parser.add_argument("--today", default=None, help="the review day (YYYY-MM-DD; default: today UTC)")
    parser.add_argument("--horizon-days", type=int, default=7, help="the review horizon in days (default 7)")
    parser.add_argument("--apply", action="store_true", help="create or update the one open card; the only GitHub write")
    parser.add_argument("--repo", default=None, help="owner/name (required with --apply)")
    args = parser.parse_args()

    today = date.today() if args.today is None else as_date(args.today)
    if today is None:
        fail(f"--today {args.today!r} is not a YYYY-MM-DD date")
    if args.apply and not args.repo:
        fail("--apply requires --repo")

    pack = load_pack(Path(args.data))
    due, open_totals = select(pack, today, args.horizon_days)
    generated_at = str(pack.get("generated_at") or "")
    title, body = render(due, open_totals, today, args.horizon_days, generated_at)

    if args.apply:
        where = apply_card(args.repo, title, body)
        print(f"pmo-review: {len(due)} due row(s) across issue/risk; card {where}")
    else:
        print(body)


if __name__ == "__main__":
    main()
