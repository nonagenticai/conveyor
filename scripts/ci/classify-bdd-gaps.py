#!/usr/bin/env python3
"""The BDD-gap census — one evidence class for every closed `unit` issue (conveyor#1474).

WHY THIS FILE EXISTS
--------------------
The 2026-12-04 claim audit measured the delivery record: of 608 closed `unit` issues, 390 carry
no `## User story`, 389 carry neither a `Scenario:` nor a `@verify` tag, and the tranche-review
input aggregated all of them as delivered. A unit without acceptance criteria cannot be read as
compliant by any review, and the missing artefacts need a named, evidence-derived repair path.

This classifier assigns every closed unit exactly one class — `compliant`, `repairable`,
`unverifiable` or `proof-refused` — from GitHub facts the unit already has: its body, the pull
requests that closed it, and the certified proof report's failing-unit table. It writes the
committed report the next session (the backfill, #1486) consumes, posts one machine-generated
repair record per repairable unit, and builds the tranche-review input so a no-story unit can no
longer be counted as compliant.

CLASSES (precedence is significant; exactly one applies)
--------------------------------------------------------
- `proof-refused` — the latest certified report refuses the unit's delivery model. Owned by the
  proof-bundle unit (#1472); this census only classifies it.
- `compliant` — a `## User story` in `As a …, I want …, so that …` form, at least one
  `Scenario:`, and at least one `@verify` tag.
- `repairable` — the BDD fields are missing but evidence exists: a pull request closed the unit,
  or a `Verify:` line names a test path that exists in the tree.
- `unverifiable` — neither: no story, no Gherkin, and no PR or test evidence.

CLI
---
    classify-bdd-gaps.py --check
        Reconcile the committed report against the live closed population (the acceptance
        command for scenario bdd-gap.1). Exit 1 naming every drift.
    classify-bdd-gaps.py --report
        Write docs/evidence/units/bdd-gap.json and the review input (bdd-gap.3's builder).
    classify-bdd-gaps.py --report --check
        Verify the committed report and the review input: the compliant count excludes every
        unit without a story and a scenario, and the gap counts sit beside the total.
    classify-bdd-gaps.py --backfill [--dry-run]
        Post exactly one `<!-- bdd-backfill -->` record per repairable unit (idempotent).
    classify-bdd-gaps.py --backfill --check
        Verify one record per repairable unit and that the report's repairable count equals
        the records written (scenario bdd-gap.2).
    --fixture PATH
        Offline input: {"issues": [...], "certified_refused": {...}}. No network, no clock.
        `--backfill` without `--dry-run` is refused in fixture mode: a fixture number must
        never write to a live issue.

Exit: 0 pass, 1 gaps, 2 unreadable input or usage.
"""

from __future__ import annotations

import argparse
import datetime as dt
import glob
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path
from typing import Any

import issue_contract as contract

ROOT = Path(__file__).resolve().parents[2]
REPORT_PATH = ROOT / "docs" / "evidence" / "units" / "bdd-gap.json"
REVIEW_INPUT_PATH = ROOT / "docs" / "evidence" / "tranche-review" / "inputs" / "bdd-gap.json"
CERTIFIED_GLOB = "docs/evidence/units/*-certified/report.md"
BACKFILL_MARKER = "<!-- bdd-backfill -->"
REPORT_SCHEMA = "conveyor.bdd-gap/1"
REVIEW_SCHEMA = "conveyor.bdd-gap-review/1"

# A test path a `Verify:` line can name: a path inside a test directory, or a test-named file.
# A source file in a `Verify:` line is not test evidence; the suffix alone is too weak.
TEST_FILE_RE = re.compile(
    r"^(?:test_.*\.(?:py|sh|rs|ts|tsx|js|jsx)|.*_test\.(?:py|rs|ts|tsx|js|jsx)|.*\.(?:test|spec)\.(?:ts|tsx|js|jsx))$",
    re.I,
)
TEST_DIRS = frozenset({"tests", "test", "__tests__", "e2e"})
CARGO_TEST_RE = re.compile(r"cargo\s+test\b.*--test\s+([\w-]+)")

CLASSES = ("compliant", "repairable", "unverifiable", "proof-refused")


def run(command: list[str], stdin: str | None = None) -> str:
    result = subprocess.run(command, input=stdin, text=True, capture_output=True, check=False)
    if result.returncode != 0:
        raise SystemExit(f"{' '.join(command)}: {result.stderr.strip()}")
    return result.stdout


def gh_json(args: list[str]) -> Any:
    """One `gh` call rendered as JSON (pagination is the caller's shape)."""
    return json.loads(run(["gh", *args]))


def flatten_pages(pages: Any) -> list:
    """`gh api --paginate --slurp` returns a list of pages; flatten arrays and items."""
    flat: list = []
    for page in pages:
        if isinstance(page, list):
            flat.extend(page)
        elif isinstance(page, dict) and isinstance(page.get("items"), list):
            flat.extend(page["items"])
        else:
            flat.append(page)
    return flat


# ── live GitHub facts ───────────────────────────────────────────────────────────────────────

ISSUES_QUERY = """query($owner: String!, $name: String!, $endCursor: String) {
  repository(owner: $owner, name: $name) {
    issues(states: CLOSED, labels: ["unit"], first: 100, after: $endCursor) {
      pageInfo { hasNextPage endCursor }
      nodes {
        number
        title
        state
        createdAt
        closedAt
        body
        closedByPullRequestsReferences(first: 10) { nodes { number } }
      }
    }
  }
}"""


def live_issues(repo: str) -> list[dict[str, Any]]:
    """Every closed `unit` issue with the pull requests that closed it, paginated."""
    owner, _, name = repo.partition("/")
    pages = gh_json(
        [
            "api",
            "graphql",
            "--paginate",
            "--slurp",
            "-f",
            f"query={ISSUES_QUERY}",
            "-f",
            f"owner={owner}",
            "-f",
            f"name={name}",
        ]
    )
    nodes: list[dict[str, Any]] = []
    for page in pages:
        try:
            issues = page["data"]["repository"]["issues"]
        except (KeyError, TypeError):
            raise SystemExit(f"unexpected GraphQL page: {str(page)[:200]}")
        for node in issues.get("nodes") or []:
            pulls = [
                ref["number"]
                for ref in (node.get("closedByPullRequestsReferences") or {}).get("nodes") or []
                if isinstance(ref, dict) and "number" in ref
            ]
            nodes.append(
                {
                    "number": node["number"],
                    "title": node.get("title") or "",
                    "body": node.get("body") or "",
                    "closed_at": node.get("closedAt") or "",
                    "pulls": pulls,
                }
            )
    return sorted(nodes, key=lambda issue: issue["number"])


def unit_comments(repo: str, number: int) -> list[str]:
    """The issue's comments, oldest first."""
    pages = gh_json(
        [
            "api",
            f"repos/{repo}/issues/{number}/comments",
            "--paginate",
            "--slurp",
        ]
    )
    return [
        (comment.get("body") or "")
        for comment in flatten_pages(pages)
        if isinstance(comment, dict)
    ]


def post_comment(repo: str, number: int, body: str) -> None:
    run(
        ["gh", "issue", "comment", str(number), "--repo", repo, "--body-file", "-"],
        stdin=body,
    )


# ── local facts ─────────────────────────────────────────────────────────────────────────────


def load_fixture(path: Path) -> dict[str, Any]:
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise SystemExit(f"classify-bdd-gaps: {path}: {error}")
    issues = []
    for row in data.get("issues") or []:
        issues.append(
            {
                "number": int(row["number"]),
                "title": row.get("title") or "",
                "body": row.get("body") or "",
                "closed_at": row.get("closed_at") or "",
                "pulls": [int(n) for n in row.get("pulls") or []],
            }
        )
    refused = {
        int(number): [str(rule) for rule in rules]
        for number, rules in (data.get("certified_refused") or {}).items()
    }
    return {"issues": sorted(issues, key=lambda issue: issue["number"]), "refused": refused}


def latest_certified(root: Path) -> Path | None:
    matches = sorted(root.glob(CERTIFIED_GLOB))
    return matches[-1] if matches else None


def certified_refused(root: Path) -> tuple[dict[int, list[str]], list[dict[str, Any]], str]:
    """The failing-unit table of the latest committed certified report.

    The table follows the `**N completed unit(s) fail the model.**` marker and ends at the first
    non-table line after it. Each row names the unit and the model rules it broke. A `#pr-N` row
    is a pull request the proof model treats as a unit; it is recorded but cannot carry a closed
    issue's class.
    """
    path = latest_certified(root)
    if path is None:
        return {}, [], ""
    text = path.read_text(encoding="utf-8")
    marker = re.search(r"\*\*\d+ completed unit\(s\) fail the model\.\*\*", text)
    refused: dict[int, list[str]] = {}
    refs: list[dict[str, Any]] = []
    if marker:
        started = False
        for line in text[marker.end() :].splitlines():
            stripped = line.strip()
            if not stripped.startswith("|"):
                if started:
                    break
                continue
            started = True
            row = re.match(
                r"\| `nonagenticai/conveyor#(pr-)?(\d+)` \| (.+?) \|$", stripped
            )
            if row:
                rules = [rule.strip() for rule in row.group(3).split(",") if rule.strip()]
                ref = f"#pr-{row.group(2)}" if row.group(1) else f"#{row.group(2)}"
                refs.append({"ref": ref, "rules": rules})
                if not row.group(1):
                    refused[int(row.group(2))] = rules
    relative = str(path.relative_to(root)) if path.is_relative_to(root) else str(path)
    return refused, refs, relative


# ── classification ─────────────────────────────────────────────────────────────────────────


def story_present(body: str) -> bool:
    """A `## User story` section whose paragraph is the three-clause form."""
    lines = body.splitlines()
    for index, line in enumerate(lines):
        match = contract.SECTION_RE.match(line)
        if not match or contract.canonical_heading(match.group(2)) != "user story":
            continue
        level = len(match.group(1))
        content: list[str] = []
        for following in lines[index + 1 :]:
            next_match = contract.SECTION_RE.match(following)
            if next_match and len(next_match.group(1)) <= level:
                break
            content.append(following)
        text = " ".join(part.strip() for part in content if part.strip())
        return bool(contract.STORY_RE.search(text))
    return False


def is_test_path(candidate: str) -> bool:
    parts = candidate.split("/")
    if any(part in TEST_DIRS for part in parts[:-1]):
        return True
    return bool(TEST_FILE_RE.match(parts[-1]))


def verify_paths(body: str, root: Path) -> list[str]:
    """The test paths a `Verify:` line names that exist in the tree."""
    found: list[str] = []
    for line in body.splitlines():
        if not contract.VERIFY_RE.match(line):
            continue
        for raw in re.findall(r"[\w./-]+\.[A-Za-z0-9]+", line):
            candidate = raw.rstrip(".,;:)`'\"")
            if candidate.startswith(("./", "/")):
                candidate = candidate.lstrip("./")
            if not is_test_path(candidate):
                continue
            if (root / candidate).is_file() and candidate not in found:
                found.append(candidate)
        for name in CARGO_TEST_RE.findall(line):
            for path in root.glob(f"crates/*/tests/{name}.rs"):
                relative = str(path.relative_to(root))
                if relative not in found:
                    found.append(relative)
    return found


def classify(issue: dict[str, Any], refused: dict[int, list[str]], root: Path) -> dict[str, Any]:
    number = issue["number"]
    body = issue["body"]
    story = story_present(body)
    scenario = contract.SCENARIO_RE.search(body) is not None
    verify = contract.VERIFY_TAG_RE.search(body) is not None
    paths = verify_paths(body, root)
    missing: list[str] = []
    if not story:
        missing.append("User story")
    if not scenario:
        missing.append("Gherkin scenario")
    if not verify:
        missing.append("@verify tag")
    row: dict[str, Any] = {
        "number": number,
        "class": "",
        "story": story,
        "scenario": scenario,
        "verify": verify,
        "missing": missing,
        "evidence": {"pull_requests": list(issue["pulls"]), "verify_paths": paths},
    }
    if number in refused:
        row["class"] = "proof-refused"
        row["proof_rules"] = refused[number]
    elif story and scenario and verify:
        row["class"] = "compliant"
    elif issue["pulls"] or paths:
        row["class"] = "repairable"
    else:
        row["class"] = "unverifiable"
    return row


def population_digest(rows: list[dict[str, Any]]) -> str:
    numbers = ",".join(str(row["number"]) for row in rows)
    return "sha256:" + hashlib.sha256(numbers.encode("utf-8")).hexdigest()


def build_report(
    rows: list[dict[str, Any]],
    repo: str,
    measured_at: str,
    certified: str,
    certified_refs: list[dict[str, Any]],
) -> dict[str, Any]:
    counts = {name: 0 for name in CLASSES}
    for row in rows:
        counts[row["class"]] += 1
    population = {row["number"] for row in rows}
    outside = []
    for entry in certified_refs:
        ref = str(entry["ref"])
        if ref.startswith("#pr-"):
            outside.append({"ref": ref, "reason": "a pull request, not an issue"})
            continue
        try:
            number = int(ref.lstrip("#"))
        except ValueError:
            outside.append({"ref": ref, "reason": "unparseable table row"})
            continue
        if number not in population:
            outside.append(
                {"ref": ref, "reason": "not a closed issue labelled `unit`"}
            )
    return {
        "schema": REPORT_SCHEMA,
        "repo": repo,
        "measured_at": measured_at,
        "source": {
            "population": "closed issues labelled `unit` (repository.issues, issues only)",
            "certified_report": certified,
            "classifier": "scripts/ci/classify-bdd-gaps.py",
        },
        "certified": {
            "refused_total": len(certified_refs),
            "refused_in_population": len(certified_refs) - len(outside),
            "refused_outside_population": outside,
        },
        "population": {"count": len(rows), "digest": population_digest(rows)},
        "counts": counts,
        "units": rows,
    }


def build_review_input(report: dict[str, Any], report_path: Path) -> dict[str, Any]:
    compliant = [row["number"] for row in report["units"] if row["class"] == "compliant"]
    gaps = {
        name: report["counts"][name]
        for name in ("repairable", "unverifiable", "proof-refused")
    }
    try:
        source_report = str(report_path.relative_to(ROOT))
    except ValueError:
        source_report = str(report_path)
    return {
        "schema": REVIEW_SCHEMA,
        "measured_at": report["measured_at"],
        "source_report": source_report,
        "total": report["population"]["count"],
        "compliant": len(compliant),
        "compliant_units": compliant,
        "gaps": gaps,
    }


# ── modes ───────────────────────────────────────────────────────────────────────────────────


def resolve_population(
    args: argparse.Namespace, root: Path
) -> tuple[list[dict[str, Any]], dict[int, list[str]], str, list[dict[str, Any]]]:
    if args.fixture:
        fixture = load_fixture(Path(args.fixture))
        refs = [
            {"ref": f"#{number}", "rules": rules}
            for number, rules in sorted(fixture["refused"].items())
        ]
        return fixture["issues"], fixture["refused"], "fixture:" + args.fixture, refs
    refused, refs, certified = certified_refused(root)
    return live_issues(args.repo), refused, certified, refs


def write_json(path: Path, value: dict[str, Any]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def load_json(path: Path) -> dict[str, Any]:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise SystemExit(f"classify-bdd-gaps: {path}: {error}")


def check_report(args: argparse.Namespace, root: Path) -> int:
    """bdd-gap.1 — the committed report reconciles to the closed population."""
    issues, refused, _, _ = resolve_population(args, root)
    rows = [classify(issue, refused, root) for issue in issues]
    report_path = Path(args.report_path)
    committed = load_json(report_path)
    errors: list[str] = []
    units = committed.get("units") or []
    by_number = {int(row["number"]): row for row in units}
    live_numbers = {row["number"] for row in rows}
    report_numbers = {int(row["number"]) for row in units}
    for number in sorted(live_numbers - report_numbers):
        errors.append(f"unit #{number} is closed but absent from the report")
    for number in sorted(report_numbers - live_numbers):
        errors.append(f"unit #{number} is in the report but is not a closed unit")
    for row in rows:
        recorded = by_number.get(row["number"])
        if recorded is not None and recorded.get("class") != row["class"]:
            errors.append(
                f"unit #{row['number']} reads {recorded.get('class')!r} in the report, "
                f"live evidence says {row['class']!r}"
            )
    counts = committed.get("counts") or {}
    for name in CLASSES:
        counted = sum(1 for row in units if row.get("class") == name)
        if int(counts.get(name, -1)) != counted:
            errors.append(
                f"count {name!r} is {counts.get(name)!r} in the report, {counted} rows carry it"
            )
    if sum(int(counts.get(name, 0)) for name in CLASSES) != len(units):
        errors.append(
            f"the four class counts sum to {sum(int(counts.get(name, 0)) for name in CLASSES)}, "
            f"not the report's {len(units)} units"
        )
    if int((committed.get("population") or {}).get("count", -1)) != len(units):
        errors.append("the report's population count disagrees with its unit rows")
    for row in units:
        if row.get("class") not in CLASSES:
            errors.append(f"unit #{row.get('number')} carries no valid class")
    if errors:
        for error in errors[:40]:
            print(f"not reconciled: {error}")
        if len(errors) > 40:
            print(f"not reconciled: … and {len(errors) - 40} more")
        return 1
    print(
        f"reconciled: {len(units)} closed units — "
        + ", ".join(f"{name} {counts[name]}" for name in CLASSES)
    )
    return 0


def check_review_input(args: argparse.Namespace) -> int:
    """bdd-gap.3 — the review input never counts a no-story/no-scenario unit as compliant."""
    report = load_json(Path(args.report_path))
    review = load_json(Path(args.review_input_path))
    errors: list[str] = []
    units = {int(row["number"]): row for row in report.get("units") or []}
    total = int(report.get("population", {}).get("count", -1))
    if int(review.get("total", -1)) != total:
        errors.append(f"review total {review.get('total')!r} != report total {total}")
    listed = [int(number) for number in review.get("compliant_units") or []]
    if int(review.get("compliant", -1)) != len(listed):
        errors.append(
            f"review compliant {review.get('compliant')!r} != {len(listed)} listed units"
        )
    if int(review.get("compliant", -1)) != int(report.get("counts", {}).get("compliant", -2)):
        errors.append("review compliant count != report compliant count")
    for number in listed:
        row = units.get(number)
        if row is None:
            errors.append(f"review lists #{number}, which the report does not carry")
        elif not (row.get("story") and row.get("scenario") and row.get("verify")):
            errors.append(f"review counts #{number} compliant without a story, scenario and @verify")
        elif row.get("class") != "compliant":
            errors.append(f"review counts #{number} compliant but the report classes it {row.get('class')!r}")
    for number, row in units.items():
        if row.get("class") == "compliant" and number not in listed:
            errors.append(f"compliant unit #{number} is absent from the review input")
        if not (row.get("story") and row.get("scenario")) and number in listed:
            errors.append(f"no-story/no-scenario unit #{number} is counted compliant")
    gaps = review.get("gaps") or {}
    gap_names = ("repairable", "unverifiable", "proof-refused")
    if any(name not in gaps for name in gap_names):
        errors.append("review input omits one of the gap counts")
    elif int(review.get("compliant", 0)) + sum(int(gaps[name]) for name in gap_names) != total:
        errors.append("review compliant + gaps does not sum to the total")
    if errors:
        for error in errors[:40]:
            print(f"not reconciled: {error}")
        return 1
    print(
        f"review input: {review['compliant']} compliant of {total}; "
        + ", ".join(f"{name} {gaps[name]}" for name in gap_names)
    )
    return 0


def backfill_record(row: dict[str, Any]) -> str:
    evidence = []
    pulls = row["evidence"].get("pull_requests") or []
    if pulls:
        evidence.append("PR " + ", ".join(f"#{number}" for number in pulls))
    paths = row["evidence"].get("verify_paths") or []
    if paths:
        evidence.append("Verify path " + ", ".join(f"`{path}`" for path in paths))
    missing = "; ".join(row.get("missing") or []) or "—"
    return (
        f"{BACKFILL_MARKER}\n"
        f"BDD backfill record for conveyor#{row['number']} (class: repairable).\n\n"
        f"Missing: {missing}\n"
        f"Evidence: {'; '.join(evidence) or '—'}\n\n"
        "This record names what the delivery record lacks. It does not author an acceptance\n"
        "set; the backfill unit (#1486) consumes it. Source: scripts/ci/classify-bdd-gaps.py\n"
        "(conveyor#1474).\n"
    )


def backfill(args: argparse.Namespace, root: Path) -> int:
    """bdd-gap.2 P1 — post one record per repairable unit (idempotent)."""
    issues, refused, _, _ = resolve_population(args, root)
    rows = [classify(issue, refused, root) for issue in issues]
    if args.fixture and not args.dry_run:
        raise SystemExit(
            "classify-bdd-gaps: refusing to comment on live issues from a fixture; "
            "use --dry-run"
        )
    posted = present = 0
    for row in rows:
        if row["class"] != "repairable":
            continue
        record = backfill_record(row)
        if args.dry_run:
            print(f"--- conveyor#{row['number']}")
            print(record)
            continue
        if any(BACKFILL_MARKER in body for body in unit_comments(args.repo, row["number"])):
            present += 1
            continue
        post_comment(args.repo, row["number"], record)
        posted += 1
    if not args.dry_run:
        print(f"backfill: {posted} record(s) posted, {present} already present")
    return 0


def check_backfill(args: argparse.Namespace, root: Path) -> int:
    """bdd-gap.2 P2 — one record per repairable unit, report count == records."""
    issues, refused, _, _ = resolve_population(args, root)
    rows = [classify(issue, refused, root) for issue in issues]
    report = load_json(Path(args.report_path))
    errors: list[str] = []
    recorded = 0
    for row in rows:
        if row["class"] != "repairable":
            continue
        if args.fixture:
            errors.append(
                f"unit #{row['number']}: fixture mode cannot verify live records; "
                "run the live command"
            )
            continue
        bodies = unit_comments(args.repo, row["number"])
        matches = [body for body in bodies if BACKFILL_MARKER in body]
        if len(matches) != 1:
            errors.append(
                f"unit #{row['number']} carries {len(matches)} backfill records, expected one"
            )
        else:
            recorded += 1
    expected = int((report.get("counts") or {}).get("repairable", -1))
    if expected != recorded:
        errors.append(
            f"the report names {expected} repairable units, {recorded} carry a record"
        )
    if errors:
        for error in errors[:40]:
            print(f"not reconciled: {error}")
        return 1
    print(f"backfill records: {recorded} repairable units each carry exactly one record")
    return 0


def write_report(args: argparse.Namespace, root: Path) -> int:
    issues, refused, certified, refs = resolve_population(args, root)
    rows = [classify(issue, refused, root) for issue in issues]
    measured_at = args.now or dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    report_path = Path(args.report_path)
    report = build_report(rows, args.repo, measured_at, certified, refs)
    write_json(report_path, report)
    write_json(Path(args.review_input_path), build_review_input(report, report_path))
    counts = report["counts"]
    print(
        f"wrote {args.report_path} and {args.review_input_path}: "
        f"{report['population']['count']} closed units — "
        + ", ".join(f"{name} {counts[name]}" for name in CLASSES)
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--repo", default="nonagenticai/conveyor")
    parser.add_argument("--root", default=str(ROOT), help="the tree a Verify path resolves in")
    parser.add_argument("--fixture", help="offline input JSON; disables every network call")
    parser.add_argument("--report", action="store_true", help="write the report and review input")
    parser.add_argument("--backfill", action="store_true", help="post the repair records")
    parser.add_argument("--check", action="store_true", help="verify rather than write")
    parser.add_argument("--dry-run", action="store_true", help="print records, post nothing")
    parser.add_argument("--report-path", default=str(REPORT_PATH))
    parser.add_argument("--review-input-path", default=str(REVIEW_INPUT_PATH))
    parser.add_argument("--now", help="pinned measured_at for a fixture run")
    args = parser.parse_args(argv)
    root = Path(args.root)
    if args.report and args.backfill:
        parser.error("--report and --backfill are separate modes")
    if args.report and args.check:
        return check_review_input(args)
    if args.report:
        return write_report(args, root)
    if args.backfill and args.check:
        return check_backfill(args, root)
    if args.backfill:
        return backfill(args, root)
    if args.check:
        return check_report(args, root)
    parser.error("choose --report, --backfill or --check")


if __name__ == "__main__":
    sys.exit(main())
