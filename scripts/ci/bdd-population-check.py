#!/usr/bin/env python3
"""The BDD population checker — the closed record proves behaviour, not shape (conveyor#1486).

WHY THIS FILE EXISTS
--------------------
The #1474 census classes every closed `unit` issue and the #1486 backfill authors the missing
acceptance sets. This instrument is the independent read: it derives, from the live issue bodies
and the delivered trees, whether every closed unit carries a complete acceptance set whose
`@verify` ids each bind exactly one test at the unit's evidence commit — or a recorded waiver —
so a unit can no longer read compliant on a filled template alone.

THE RULES (each maps to one scenario of #1486)
----------------------------------------------
- `authored` — a `repairable` unit carries a story in the three-clause form, one Gherkin scenario
  with Given/When/Then and a `@verify` per part, six evidenced INVEST rows and a Definition-of-done
  row per scenario whose evidence cell is filled. A `compliant` unit carries the first two.
- `bound` — a `@verify` id occurs in exactly one test file at the unit's evidence commit (the
  merge commit, or main for a path-only unit). Zero or several hits are not a binding.
- `waived` — a unit (or one of its ids) carries a waiver file with a reason; `approved_by`,
  `approved_at` and `approval_url` must be present, and a waiver is refused where the id binds.
- `accounted` — authored-or-compliant, every id bound-or-waived, every DoD row filled. A unit that
  is neither is `unaccounted` and is named.

CLI
---
    bdd-population-check.py --class authored|waived|unaccounted
    bdd-population-check.py --check-resolution
    bdd-population-check.py --check-waivers
    bdd-population-check.py --audit
    bdd-population-check.py --report PATH
    --repo OWNER/NAME --units PATH --main SHA --waivers DIR --fixture PATH

Exit: 0 pass, 1 gaps, 2 unreadable input or usage.
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import importlib.util
import json
import re
import subprocess
import sys
from pathlib import Path
from typing import Any

# `python3 -I` removes the script's directory from sys.path.
sys.path.insert(0, str(Path(__file__).resolve().parent))

import issue_contract as contract  # noqa: E402
import pr_contract  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
CENSUS_PATH = ROOT / "docs" / "evidence" / "units" / "bdd-gap.json"
RECON_PATH = ROOT / "docs" / "evidence" / "units" / "bdd-reconciliation.json"
WAIVER_DIR = ROOT / "docs" / "evidence" / "units" / "waivers"
SCHEMA = "conveyor.bdd-reconciliation/1"


def run(command: list[str], allow_one: bool = False) -> str:
    result = subprocess.run(command, text=True, capture_output=True, check=False)
    if result.returncode != 0 and not (allow_one and result.returncode == 1):
        raise SystemExit(f"{' '.join(command)}: {result.stderr.strip()[:400]}")
    return result.stdout


def read_json(path: Path) -> Any:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise SystemExit(f"bdd-population-check: {path}: {error}")


def write_json(path: Path, value: Any) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def load_census_module():
    path = Path(__file__).with_name("classify-bdd-gaps.py")
    spec = importlib.util.spec_from_file_location("classify_bdd_gaps", path)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(module)
    return module


class Facts:
    def __init__(self, repo: str, root: Path, fixture: dict[str, Any] | None = None):
        self.repo = repo
        self.root = root
        self.fixture = fixture
        self._issues: dict[int, dict[str, Any]] | None = None
        self._grep: dict[tuple[str, str], list[str]] = {}
        self._texts: dict[str, dict[str, str]] = {}
        self._order: list[str] = []

    def issues(self) -> dict[int, dict[str, Any]]:
        if self._issues is not None:
            return self._issues
        if self.fixture is not None:
            self._issues = {int(row["number"]): row for row in self.fixture.get("issues") or []}
            return self._issues
        census = load_census_module()
        self._issues = {row["number"]: row for row in census.live_issues(self.repo)}
        return self._issues

    def texts(self, sha: str) -> dict[str, str]:
        """Every test file at `sha` and its text, loaded once per commit (LRU of three)."""
        if sha in self._texts:
            self._order.remove(sha)
            self._order.append(sha)
            return self._texts[sha]
        if self.fixture is not None:
            texts = dict((self.fixture.get("trees") or {}).get(sha) or {})
            texts = {path: text for path, text in texts.items() if pr_contract.is_test_path(path)}
        else:
            listing = run(["git", "-C", str(self.root), "ls-tree", "-r", "--name-only", sha])
            paths = [path for path in listing.splitlines() if pr_contract.is_test_path(path)]
            texts = {}
            if paths:
                request = "\n".join(f"{sha}:{path}" for path in paths) + "\n"
                result = subprocess.run(
                    ["git", "-C", str(self.root), "cat-file", "--batch"],
                    input=request.encode(), capture_output=True, check=False,
                )
                data = result.stdout
                index = 0
                for path in paths:
                    newline = data.find(b"\n", index)
                    if newline == -1:
                        break
                    header = data[index:newline].split(b" ")
                    index = newline + 1
                    if len(header) != 3 or header[1] != b"blob":
                        continue
                    size = int(header[2])
                    texts[path] = data[index : index + size].decode("utf-8", "ignore")
                    index += size + 1
        self._texts[sha] = texts
        self._order.append(sha)
        while len(self._order) > 3:
            self._texts.pop(self._order.pop(0), None)
        return texts

    def test_hits(self, sha: str, token: str) -> list[str]:
        key = (sha, token)
        if key in self._grep:
            return self._grep[key]
        hits = sorted(path for path, text in self.texts(sha).items() if token in text)
        self._grep[key] = hits
        return hits


def waiver_for(waivers: Path, number: int, fixture: dict[str, Any] | None) -> dict[str, Any] | None:
    if fixture is not None:
        record = (fixture.get("waivers") or {}).get(str(number))
        return record if isinstance(record, dict) else None
    path = waivers / f"{number}.json"
    if not path.is_file():
        return None
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return {"schema": "", "unit": number, "gaps": [], "broken": True}


def waived_tags(waiver: dict[str, Any] | None) -> set[str]:
    tags: set[str] = set()
    for gap in (waiver or {}).get("gaps") or []:
        for tag in gap.get("tags") or []:
            tags.add(str(tag))
    return tags


def build_record(
    facts: Facts,
    census_row: dict[str, Any],
    audit_row: dict[str, Any],
    waiver: dict[str, Any] | None,
    main_sha: str,
    repairs: list[dict[str, Any]] | None = None,
) -> dict[str, Any]:
    number = int(census_row["number"])
    cls = census_row["class"]
    issue = facts.issues().get(number) or {"body": "", "title": "", "pulls": []}
    body = issue.get("body") or ""
    merge_sha = (audit_row.get("merge_sha") or [None])[0] if audit_row else None
    evidence_sha = merge_sha or main_sha
    story = not contract.story_gaps(body)
    scenario = not contract.scenario_gaps(body)
    invest = not contract.invest_gaps(body)
    dod = not contract.dod_gaps(body)
    ids = contract.scenario_verify_ids(body)
    needed_ids = {str(issue_id) for issue_id in ids}
    dod_rows = contract.readiness_detail(body).get("dod") or []
    filled = all(row["evidenced"] for row in dod_rows) if dod_rows else False
    waived = waived_tags(waiver)
    # A bound id's row must name the command, a passing result and the merge SHA (P3.1); a
    # waived id's row is covered by the waiver instead.
    deep_gaps: list[str] = []
    for row in dod_rows:
        row_text = row.get("evidence") or ""
        scenario = row.get("scenario") or ""
        if not row.get("evidenced"):
            continue
        bound_row = bool(merge_sha) and scenario in needed_ids and scenario not in waived
        evidence_row = pr_contract.EvidenceRow(
            cells=(row_text,),
            value=row_text,
            ref_shas=(merge_sha,) if merge_sha else (),
        )
        if bound_row and not (
            pr_contract._names_command(evidence_row)
            and pr_contract.SUCCESS_RE.search(row_text)
            and pr_contract._names_reference_sha(evidence_row)
        ):
            deep_gaps.append(scenario or "an unnamed scenario")
    if cls == "compliant":
        authored = story and scenario and bool(ids)
    elif cls == "repairable":
        authored = story and scenario and invest and dod and bool(ids) and filled and not deep_gaps
    else:
        authored = False
    waived = waived_tags(waiver)
    tags: list[dict[str, Any]] = []
    for tag in ids:
        hits = facts.test_hits(evidence_sha, tag)
        if len(hits) == 1:
            tags.append({"id": tag, "state": "bound", "path": hits[0]})
        elif tag in waived:
            tags.append({"id": tag, "state": "waived"})
        else:
            tags.append({"id": tag, "state": "unresolved"})
    unit_waived = bool(waiver and waiver.get("gaps"))
    if cls in {"unverifiable", "proof-refused"}:
        accounted = unit_waived
    else:
        accounted = authored and all(tag["state"] in {"bound", "waived"} for tag in tags)
        if cls == "repairable" and not tags:
            accounted = False
    reasons: list[str] = []
    if cls == "repairable":
        for name, ok in (("story", story), ("scenario", scenario), ("INVEST", invest), ("DoD", dod)):
            if not ok:
                reasons.append(f"the {name} is missing or not in contract form")
        if dod and not filled:
            reasons.append("a Definition-of-done row carries an empty evidence cell")
        for scenario in deep_gaps:
            reasons.append(f"the DoD row for `{scenario}` lacks a command, a passing result or the merge SHA")
    if cls == "compliant" and not (story and scenario):
        reasons.append("a compliant unit lost its story or scenario")
    for tag in tags:
        if tag["state"] == "unresolved":
            reasons.append(f"`{tag['id']}` binds no single test and carries no waiver")
    if cls in {"unverifiable", "proof-refused"} and not unit_waived:
        reasons.append("the unit carries no waiver")
    return {
        "unit": number,
        "class": cls,
        "authored": authored,
        "tags": tags,
        "dod": {"rows": len(dod_rows), "filled": filled},
        "waiver": (
            {
                "present": unit_waived,
                "status": waiver.get("status") if waiver else None,
                "approved_by": waiver.get("approved_by") if waiver else None,
                "approved_at": waiver.get("approved_at") if waiver else None,
                "approval_url": waiver.get("approval_url") if waiver else None,
                "tags": sorted(waived),
                # Only a `tags` gap claims that a tag binds nothing; a binding/execution/unit
                # gap lists ids whose *execution* is unproven and that may legitimately bind.
                "tag_claims": sorted(
                    {
                        str(tag)
                        for gap in (waiver or {}).get("gaps") or []
                        if gap.get("kind") == "tags"
                        for tag in gap.get("tags") or []
                    }
                ),
            }
            if waiver
            else {"present": False}
        ),
        "accounted": accounted,
        "reasons": reasons,
        "repairs": repairs or [],
    }


def waiver_signed(record: dict[str, Any]) -> bool:
    waiver = record.get("waiver") or {}
    return bool(
        waiver.get("present")
        and waiver.get("approved_by")
        and waiver.get("approved_at")
        and waiver.get("approval_url")
    )


def population_digest(records: list[dict[str, Any]]) -> str:
    numbers = ",".join(str(record["unit"]) for record in records)
    return "sha256:" + hashlib.sha256(numbers.encode("utf-8")).hexdigest()


def build_report(records: list[dict[str, Any]], repo: str, main_sha: str, measured_at: str) -> dict[str, Any]:
    counts: dict[str, int] = {}
    for record in records:
        counts[record["class"]] = counts.get(record["class"], 0) + 1
    authored = sum(1 for record in records if record["authored"])
    waived = sum(1 for record in records if record["waiver"].get("present"))
    bound = sum(1 for record in records for tag in record["tags"] if tag["state"] == "bound")
    waived_tags = sum(1 for record in records for tag in record["tags"] if tag["state"] == "waived")
    unaccounted = [record["unit"] for record in records if not record["accounted"]]
    return {
        "schema": SCHEMA,
        "repo": repo,
        "main": main_sha,
        "measured_at": measured_at,
        "population": {"count": len(records), "digest": population_digest(records)},
        "counts": counts,
        "accounted": {
            "authored": authored,
            "waived_units": waived,
            "bound_tags": bound,
            "waived_tags": waived_tags,
            "unaccounted": unaccounted,
        },
        "units": records,
    }


def evaluate(args: argparse.Namespace) -> tuple[list[dict[str, Any]], str]:
    census = read_json(Path(args.census))
    fixture = read_json(Path(args.fixture)) if args.fixture else None
    facts = Facts(args.repo, Path(args.root), fixture)
    if fixture is not None:
        audit = {int(k): v for k, v in (fixture.get("units") or {}).items()}
        main_sha = fixture.get("main_sha") or "fixture"
    else:
        audit = {int(row["issue"]): row for row in read_json(Path(args.units))}
        main_sha = args.main or run(["git", "-C", args.root, "rev-parse", "origin/main"]).strip()
    repairs_path = Path(args.repairs)
    repairs: dict[int, list[dict[str, Any]]] = {}
    if repairs_path.is_file():
        for key, rows in (read_json(repairs_path).get("units") or {}).items():
            repairs[int(key)] = list(rows)
    records: list[dict[str, Any]] = []
    live = facts.issues()
    census_rows = {int(row["number"]): row for row in census.get("units") or []}
    ordered = sorted(live)[args.offset :]
    if args.limit:
        ordered = ordered[: args.limit]
    for number in ordered:
        row = census_rows.get(number)
        if row is None:
            # Drift: a unit closed after the census snapshot is classified with the same rules.
            census_mod = load_census_module()
            row = census_mod.classify(live[number], {}, Path(args.root))
        waiver = waiver_for(Path(args.waivers), number, fixture)
        records.append(
            build_record(
                facts, row, audit.get(number, {}), waiver, main_sha,
                repairs.get(number) or [],
            )
        )
    return records, main_sha


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--repo", default="nonagenticai/conveyor")
    parser.add_argument("--root", default=str(ROOT))
    parser.add_argument("--census", default=str(CENSUS_PATH))
    parser.add_argument(
        "--units",
        default=str(Path.home() / ".cache/conveyor-claim-audit/2026-12-04/out/units.json"),
        help="the audit snapshot: per unit, its merge SHA and CI verdict",
    )
    parser.add_argument("--main", help="the evidence commit for path-only units")
    parser.add_argument("--waivers", default=str(WAIVER_DIR))
    parser.add_argument("--reconciliation", default=str(RECON_PATH))
    parser.add_argument("--repairs", default=str(ROOT / "docs" / "evidence" / "units" / "bdd-repairs.json"))
    parser.add_argument("--fixture", help="offline data: issues, units, trees, waivers, main_sha")
    parser.add_argument("--class", dest="class_name", choices=("authored", "waived", "unaccounted"))
    parser.add_argument("--check-resolution", action="store_true")
    parser.add_argument("--check-waivers", action="store_true")
    parser.add_argument("--audit", action="store_true")
    parser.add_argument("--report", metavar="PATH")
    parser.add_argument("--offset", type=int, default=0)
    parser.add_argument("--limit", type=int, default=0)
    args = parser.parse_args(argv)
    if not any((args.class_name, args.check_resolution, args.check_waivers, args.audit, args.report)):
        parser.error("choose --class, --check-resolution, --check-waivers, --audit or --report")

    records, main_sha = evaluate(args)

    if args.class_name == "authored":
        unauthored = [r["unit"] for r in records if r["class"] == "repairable" and not r["authored"]]
        unaccounted = [r["unit"] for r in records if not r["accounted"]]
        if unauthored:
            print(f"unauthored: {len(unauthored)} repairable unit(s): {unauthored[:20]}")
        if unaccounted:
            print(f"unaccounted: {len(unaccounted)} unit(s): {unaccounted[:20]}")
        if unauthored or unaccounted:
            return 1
        counted = sum(1 for r in records if r["authored"])
        print(f"authored: {counted} closed unit(s) carry a complete acceptance set; zero unaccounted")
        return 0
    if args.class_name == "waived":
        waivers = [r for r in records if r["waiver"].get("present")]
        unsigned = [r["unit"] for r in waivers if not waiver_signed(r)]
        if unsigned:
            for number in unsigned[:20]:
                record = next(r for r in waivers if r["unit"] == number)
                print(f"waiver #{number}: {record['waiver']}")
            print(f"unsigned waivers: {len(unsigned)}")
            return 1
        print(f"waived: {len(waivers)} unit(s), every waiver names its approver, date and approval")
        return 0
    if args.class_name == "unaccounted":
        unaccounted = [r for r in records if not r["accounted"]]
        for record in unaccounted[:20]:
            print(f"unaccounted #{record['unit']} ({record['class']}): {'; '.join(record['reasons'][:3])}")
        if unaccounted:
            print(f"unaccounted: {len(unaccounted)}")
            return 1
        print(f"accounted: every one of the {len(records)} closed units is authored or waived")
        return 0
    if args.check_resolution:
        unresolved = [
            (r["unit"], tag["id"])
            for r in records
            for tag in r["tags"]
            if tag["state"] == "unresolved"
        ]
        for unit, tag in unresolved[:20]:
            print(f"unresolved: #{unit} `{tag}` binds no single test and carries no waiver")
        if unresolved:
            print(f"unresolved: {len(unresolved)} tag(s)")
            return 1
        bound = sum(1 for r in records for tag in r["tags"] if tag["state"] == "bound")
        waived = sum(1 for r in records for tag in r["tags"] if tag["state"] == "waived")
        print(f"resolved: {bound} tag(s) bind one test; {waived} carry a waiver; zero unresolved")
        return 0
    if args.check_waivers:
        errors: list[str] = []
        for record in records:
            if not record["waiver"].get("present"):
                continue
            if not waiver_signed(record):
                errors.append(f"#{record['unit']} waiver is unsigned")
            bound = {tag["id"] for tag in record["tags"] if tag["state"] == "bound"}
            covered = set(record["waiver"].get("tag_claims") or []) & bound
            if covered:
                errors.append(f"#{record['unit']} waives a tag that binds: {sorted(covered)[:3]}")
        for error in errors[:20]:
            print(f"waiver: {error}")
        if errors:
            print(f"waivers: {len(errors)} defect(s)")
            return 1
        print(f"waivers: every one of the {sum(1 for r in records if r['waiver'].get('present'))} waivers is signed and names only unbound ids")
        return 0
    if args.report:
        measured_at = dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
        report = build_report(records, args.repo, main_sha, measured_at)
        write_json(Path(args.report), report)
        print(
            f"wrote {args.report}: {report['population']['count']} closed units, "
            f"{report['accounted']['authored']} authored, {report['accounted']['waived_units']} waived, "
            f"{len(report['accounted']['unaccounted'])} unaccounted"
        )
        return 0 if not report["accounted"]["unaccounted"] else 1
    if args.audit:
        committed = read_json(Path(args.reconciliation))
        errors: list[str] = []
        recorded = {int(row["unit"]): row for row in committed.get("units") or []}
        live = {row["unit"]: row for row in records}
        for number in sorted(set(live) - set(recorded)):
            errors.append(f"unit #{number} is closed but absent from the reconciliation")
        for number in sorted(set(recorded) - set(live)):
            errors.append(f"unit #{number} is in the reconciliation but not closed")
        for number in sorted(set(live) & set(recorded)):
            if bool(live[number]["accounted"]) != bool(recorded[number].get("accounted")):
                errors.append(f"unit #{number} is accounted={live[number]['accounted']} live, {recorded[number].get('accounted')} recorded")
            bound = {tag["id"] for tag in live[number]["tags"] if tag["state"] == "bound"}
            for repair in live[number].get("repairs") or []:
                if repair.get("new") not in bound:
                    errors.append(f"unit #{number} repair `{repair.get('new')}` does not bind a test")
        counts = committed.get("counts") or {}
        if sum(int(value) for value in counts.values()) != len(recorded):
            errors.append("the recorded class counts do not sum to its unit rows")
        if int((committed.get("population") or {}).get("count", -1)) != len(recorded):
            errors.append("the recorded population count disagrees with its rows")
        for error in errors[:20]:
            print(f"not reconciled: {error}")
        if errors:
            print(f"audit: {len(errors)} drift(s)")
            return 1
        print(f"audit: {len(recorded)} closed units reconcile; zero drift")
        return 0
    return 0


if __name__ == "__main__":
    sys.exit(main())
