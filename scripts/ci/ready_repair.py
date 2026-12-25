#!/usr/bin/env python3
"""ready_repair — the deterministic half of Definition of Ready (conveyor#2472).

A gate that only refuses turns every unready unit into a hand-written essay. This instrument
does the opposite: it runs the same parser the gates run (`issue_contract.py`, the single source
of truth) and derives everything that is mechanically derivable from the unit's own facts —

  * the Baseline line (`main@<sha>` at the moment it runs);
  * every cited path's resolution at that ref, and the ones that do not resolve;
  * the Tranche from the issue's label: an `M#` merqi project label for a merqi unit
    (decision #2450: never `T14`/`T15`/`T16`), or `T<n>` for a V2 slice project;
  * a `## Definition of done` table with one row per scenario, keyed by its `@verify` id and
    carrying the scenario's own `Verify:` command;
  * the `Blocker:` line when the label is `status:blocked` and the Dependencies table names it.

and prints, for the rest, the exact sentence a person must supply. It **never writes to GitHub**:
a bot editing the contract it checks defeats the gate. Its output is a patch a session or a
person applies, and the gate then re-reads the body.

Exit codes: 0 the unit is ready, 1 it has gaps (the report names the repair), 2 the instrument
could not see its subject.

    python3 scripts/ci/ready_repair.py --repo nonagenticai/conveyor --issue 2449
    python3 scripts/ci/ready_repair.py --body /tmp/issue.md --check
    python3 scripts/ci/ready_repair.py --self-test
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import issue_contract as contract  # noqa: E402 — after the path insert

REPO_ROOT = Path(__file__).resolve().parents[2]
VERIFY_LINE_RE = re.compile(r"^\s*[*_`]*verify\s*:\s*(.+?)\s*$", re.IGNORECASE)
BASELINE_RE = re.compile(r"main@([0-9a-f]{7,40})")
TRANCHE_LABEL_RE = re.compile(r"^T(\d+)$")
# The merqi project tranche placement (decision #2450; `docs/plans/00-INDEX.md`). A merqi or
# content unit carries its `M#` project label — never the V2 slice project-key labels
# `T14`/`T15`/`T16`, which belong to the slice projects (T15 = Tool authoring and BYO).
MERQI_TRANCHE = {
    "M0": "14",
    "M1": "14",
    "M2": "14",
    "M3": "15",
    "M4": "15",
    "M5A": "15",
    "M5B": "15",
    "M5C": "15",
    "M5T": "15",
    "M5V": "15",
    "M6": "15",
    "M7": "16",
    "M8": "15",
}
COLLIDING_SLICE_LABELS = frozenset({"T14", "T15", "T16"})
MERQI_SEGMENT_RE = re.compile(r"^(M\d+[A-Z]?)(?:[-.]|$)")
BACKTICKED = re.compile(r"`([^`]+)`")
# A path this repository owns. `#N`, a URL and a bare symbol are not references to resolve.
PATH_RE = re.compile(r"^(?:docs|scripts|crates|apps|proof|seed|\.github|\.claude)/")


def git(*args: str) -> str:
    """One git call, or '' when it fails: a repair never invents a fact it could not read."""
    try:
        out = subprocess.run(
            ["git", *args], cwd=REPO_ROOT, capture_output=True, text=True, timeout=20, check=False
        )
    except (OSError, subprocess.SubprocessError):
        return ""
    return out.stdout.strip() if out.returncode == 0 else ""


# One binding, one parser (conveyor#2512): the id → `Verify:` command scan lives in the contract
# module so the DoR route gate, this repair report and the attestation cannot disagree. These
# names stay as aliases for the callers that already import them from here.
_command_of = contract._command_of
scenario_verify_commands = contract.scenario_verify_commands
verify_route = contract.verify_route


def dod_skeleton(body: str) -> str:
    """A `## Definition of done` table with one row per scenario, from the parsed body."""
    commands = scenario_verify_commands(body)
    rows = ["## Definition of done", "", "| Scenario | Evidence | Verify |", "|---|---|---|"]
    for key in contract.scenario_verify_ids(body):
        command = commands.get(key, "")
        rows.append(f"| {key} | to fill | `{command}` |" if command else f"| {key} | to fill | |")
    return "\n".join(rows)


def cited_plans(body: str) -> list[str]:
    """The live `docs/**` paths cited as the unit's plan/audit source."""
    source = contract.section_lines(body, "Plan / audit source") or []
    cited = [hit for line in source for hit in BACKTICKED.findall(line)]
    live = [path for path in cited if (REPO_ROOT / path).exists()]
    # A Brief is a plan or audit document, never a code file the unit happens to cite.
    return [path for path in live if path.startswith("docs/")]


def merqi_project(labels: set[str], plans: list[str]) -> str | None:
    """The merqi project key (`M#`) of a unit, from its label or its merqi brief path.

    A merqi unit is recognised by an `M#` project label or a `docs/plans/merqi/` brief. Its
    tranche comes only from that `M#` project key (decision #2450): the V2 slice project-key
    labels `T14`/`T15`/`T16` collide with merqi content work and are never its tranche source.
    """
    keys = sorted(label for label in labels if label in MERQI_TRANCHE)
    if keys:
        return keys[0]
    for path in plans:
        if not path.startswith("docs/plans/merqi/"):
            continue
        found: list[str] = []
        for segment in path.split("/")[3:]:
            match = MERQI_SEGMENT_RE.match(segment)
            if match and match.group(1) in MERQI_TRANCHE:
                found.append(match.group(1))
        if found:
            return found[-1]
    return None


def programme_rows(body: str, labels: set[str]) -> dict[str, str]:
    """The Programme fields that are derivable from the unit's labels, empty when not."""
    derived: dict[str, str] = {}
    plans = cited_plans(body)
    if plans:
        derived["Brief"] = f"`{plans[0]}` (the plan/audit source this unit implements)"
    project = merqi_project(labels, plans)
    if project is not None:
        derived["Tranche"] = MERQI_TRANCHE[project]
    else:
        # A genuine V2 slice-labelled unit keeps deriving its Tranche from its `T<n>` label.
        for label in labels:
            match = TRANCHE_LABEL_RE.match(label)
            if match:
                derived["Tranche"] = match.group(1)
                break
    return derived


def unresolved_references(body: str, ref: str) -> list[str]:
    """Every backticked `docs/**`, `scripts/**`, `crates/**` or `.github/**` path that does not
    resolve at `ref`. A path the body marks `to create` is the unit's own output and is skipped."""
    missing: list[str] = []
    for line in body.splitlines():
        if "to create" in line.lower():
            continue
        for hit in BACKTICKED.findall(line):
            # `path:symbol` and `path:868-869` cite the file; only the path is resolvable.
            path = hit.split(":", 1)[0]
            if not PATH_RE.match(path):
                continue
            if subprocess.run(
                ["git", "cat-file", "-e", f"{ref}:{path}"],
                cwd=REPO_ROOT, capture_output=True, check=False,
            ).returncode != 0:
                missing.append(path)
    return sorted(set(missing))


def repair_report(body: str, labels: set[str] | None = None) -> dict:
    """The gap list, the derivable repair and the items only a person can supply."""
    labels = labels or set()
    gaps = contract.contract_gaps(
        body, require_invest=True, require_story=True, require_evidence=True
    )
    # The baseline ref: a maintainer's clone has `origin/main`; a pull-request CI checkout has only
    # the synthetic merge ref, so the workflow fetches the PR's base branch under its own
    # remote-tracking name first (measured on #2472 at 8cdc24cf: without it the DORGATE.7b fixture
    # derived no Baseline and the job went red). The merge ref's parents are [base, head], so
    # neither parent can be taken as `main` without guessing; only a named ref is used. Never
    # invent one: an absent baseline stays absent and the gap stays named for a person.
    candidates: list[str] = []
    base = os.environ.get("GITHUB_BASE_REF", "").strip()
    if base:
        candidates.append(f"refs/remotes/origin/{base}")
    candidates += ["origin/main", "refs/remotes/origin/main", "main"]
    ref = ""
    sha = ""
    for candidate in candidates:
        sha = git("rev-parse", "--verify", candidate)
        if sha:
            ref = candidate
            break
    derived: dict[str, str] = {}
    if sha:
        derived["Baseline"] = f"- Code: `main@{sha[:10]}`, measured {dt.date.today()}."
    derived.update(programme_rows(body, labels))
    missing_paths = unresolved_references(body, ref) if sha else []
    if missing_paths:
        derived["Unresolved references"] = ", ".join(f"`{path}`" for path in missing_paths)
    commands = scenario_verify_commands(body)
    if commands:
        derived["Verify commands"] = ", ".join(f"{key} → `{cmd}`" for key, cmd in commands.items())
        derived["Proof routes"] = ", ".join(
            f"{key} → {route}" for key, (route, _detail) in
            ((key, verify_route(cmd)) for key, cmd in commands.items())
        )
    # What no instrument can supply: the story's value clause, the six INVEST evidence rows and
    # a scenario's Given/When/Then. Each gap is named with the sentence shape it wants.
    human: list[str] = []
    # The route rule is forward-only in the gate, so it is named here rather than folded into
    # `gaps`: an author sees what the next claim will refuse, on the unit that is being repaired.
    human.extend(contract.acceptance_gaps(body))
    merqi = merqi_project(labels, cited_plans(body))
    stale = sorted(labels & COLLIDING_SLICE_LABELS)
    if merqi is not None and stale:
        human.append(
            f"labels: this merqi unit ({merqi}) carries the V2 slice project-key label "
            f"{', '.join(stale)} — remove it and keep `{merqi}` (decision #2450)"
        )
    if any("User story" in gap for gap in gaps):
        human.append(
            "the user story: `As a <live actor>, I want <capability>, so that <observable "
            "benefit or named gap>` — the value clause is the author's, never derivable"
        )
    for gap in gaps:
        if gap.startswith("the DoR row for") or gap.startswith("the DoR does not name"):
            human.append(f"{gap} — supply this unit's own files, dependency or measured baseline")
        elif gap.startswith("the P") and "scenario" in gap:
            human.append(f"{gap} — write the Given/When/Then and the `Verify:` command")
        elif gap.startswith("the DoD row for") and "has no evidence" in gap:
            human.append(f"{gap} — fill it with the command, its result and the SHA at the PR head")
    return {
        "schema": "unit-ready-repair/v1",
        "ready": not gaps,
        "gaps": gaps,
        "derived": derived,
        "human": human,
        "dod_skeleton": dod_skeleton(body),
    }


def render(report: dict) -> str:
    lines: list[str] = []
    if report["ready"]:
        lines.append("ready: the content contract is complete; nothing to repair.")
        return "\n".join(lines)
    lines.append(f"not ready — {len(report['gaps'])} gap(s):")
    lines.extend(f"  - {gap}" for gap in report["gaps"])
    if report["derived"]:
        lines.append("")
        lines.append("derived (apply verbatim):")
        lines.extend(f"  {name}: {value}" for name, value in report["derived"].items())
    if report["human"]:
        lines.append("")
        lines.append("human (an instrument cannot supply these):")
        lines.extend(f"  - {item}" for item in report["human"])
    lines.append("")
    lines.append("suggested DoD table (one row per scenario; fill the evidence at the PR head):")
    lines.append(report["dod_skeleton"])
    return "\n".join(lines)


def load_body(args) -> tuple[str, set[str]] | None:
    if args.body:
        try:
            return Path(args.body).read_text(encoding="utf-8"), set()
        except OSError as error:
            print(f"ready_repair: {error}", file=sys.stderr)
            return None
    if args.issue is None or not args.repo:
        print("ready_repair: --issue needs --repo, or pass --body PATH", file=sys.stderr)
        return None
    try:
        out = subprocess.run(
            ["gh", "issue", "view", str(args.issue), "--repo", args.repo,
             "--json", "body,labels"],
            capture_output=True, text=True, timeout=60, check=False,
        )
    except (OSError, subprocess.SubprocessError) as error:
        print(f"ready_repair: {error}", file=sys.stderr)
        return None
    if out.returncode != 0:
        print(f"ready_repair: gh: {out.stderr.strip()}", file=sys.stderr)
        return None
    raw = json.loads(out.stdout)
    return raw.get("body") or "", {label["name"] for label in raw.get("labels", [])}


def self_test() -> int:
    body = "\n".join(
        [
            "## Plan / audit source",
            "- `docs/plans/03-DELIVERY.md` § Issue content contract.",
            "",
            "## Parts and acceptance criteria",
            "### P1 — the thing",
            "```gherkin",
            "@verify=RT.1",
            "Scenario: the thing happens",
            "  Given a fact",
            "  When it is read",
            "  Then it is true",
            "",
            "Verify: `bash scripts/ci/tests/rt.sh RT.1`",
            "```",
        ]
    )
    failures = total = 0

    def check(name: str, condition: bool, detail: str = "") -> None:
        nonlocal failures, total
        total += 1
        if condition:
            print(f"ok: {name}")
        else:
            failures += 1
            print(f"FAIL: {name}{': ' + detail if detail else ''}")

    commands = scenario_verify_commands(body)
    check("the Verify command binds to its scenario", commands.get("RT.1") == "bash scripts/ci/tests/rt.sh RT.1", repr(commands))
    skeleton = dod_skeleton(body)
    check("the DoD skeleton has one row per scenario", "| RT.1 |" in skeleton and "RT.1`" in skeleton, skeleton)
    rows = programme_rows(body, {"unit", "T7"})
    check("the Tranche derives from the label", rows.get("Tranche") == "7", repr(rows))
    check("a genuine V2 slice unit still derives its Tranche from T<n>",
          programme_rows(body, {"unit", "T15"}).get("Tranche") == "15",
          repr(programme_rows(body, {"unit", "T15"})))
    check("a merqi M# project label derives its Tranche, never a colliding T label",
          programme_rows(body, {"unit", "M5A", "T14"}).get("Tranche") == "15",
          repr(programme_rows(body, {"unit", "M5A", "T14"})))
    merqi_m7 = body.replace(
        "docs/plans/03-DELIVERY.md", "docs/plans/merqi/M0/briefs/M7-cutover-decommission.md"
    )
    check("a merqi unit with only a colliding T15 label derives from its merqi brief (M7 -> 16)",
          programme_rows(merqi_m7, {"unit", "T15"}).get("Tranche") == "16",
          repr(programme_rows(merqi_m7, {"unit", "T15"})))
    merqi_report = repair_report(merqi_m7, {"unit", "M7", "T15"})
    check("a merqi unit carrying a V2 slice label is named for relabelling",
          any("V2 slice project-key label" in item for item in merqi_report["human"]),
          repr(merqi_report["human"]))
    check("the Brief derives from a live cited path", "docs/plans/03-DELIVERY.md" in rows.get("Brief", ""), repr(rows))
    check("an unresolvable path is named", "scripts/ci/does-not-exist.sh" in unresolved_references(
        "see `scripts/ci/does-not-exist.sh`", "origin/main"
    ))
    report = repair_report(body, {"unit", "T7"})
    check("the report is never ready on this body", report["ready"] is False)
    check("the report names the story as a human item", any("user story" in item for item in report["human"]), repr(report["human"]))
    check("the schema is stable", report["schema"] == "unit-ready-repair/v1")
    print(f"{total - failures} passing, {failures} failing")
    return 1 if failures else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--repo", help="owner/name")
    parser.add_argument("--issue", type=int, metavar="N", help="repair issue N")
    parser.add_argument("--body", metavar="PATH", help="repair a body file (offline)")
    parser.add_argument("--check", action="store_true", help="report only; never emit a patch")
    parser.add_argument("--json", action="store_true", help="print the unit-ready-repair/v1 record")
    parser.add_argument("--self-test", action="store_true", help="run the fixture matrix")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    loaded = load_body(args)
    if loaded is None:
        return 2
    body, labels = loaded
    report = repair_report(body, labels)
    if args.json:
        print(json.dumps(report))
    else:
        print(render(report))
    return 0 if report["ready"] else 1


if __name__ == "__main__":
    sys.exit(main())
