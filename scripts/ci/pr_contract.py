#!/usr/bin/env python3
"""The PR-body delivery contract — the unit's four artefacts, carried on its pull request.

WHY THIS FILE EXISTS
--------------------
`scripts/ci/issue_contract.py` makes the unit ISSUE carry the story, the Gherkin acceptance, the
INVEST Definition of Ready and the per-scenario Definition of Done. That proves the brief was
ready; it does not prove the delivered pull request used it. Measured 2026-12-02 on the last five
merged unit PRs: story 0/5, Gherkin 0/5, INVEST 1/5, DoD 2/5. The rule was self-attested in
`issue-deliver`, which no required context reads. This check reads the PR body against the issue
it closes, and the required `checks` context carries the verdict.

THE RULES (docs/plans/03-DELIVERY.md § "Issue content contract"; SPEC_V2 §5.8)
-----------------------------------------------------------------------------
- The PR body names its unit issue: `Closes #N`.
- The body carries the issue's `## User story`, the issue's Gherkin scenarios (every issue
  `@verify` id on a `Scenario:` with `Given`/`When`/`Then`), the six INVEST rows with evidence in
  `## Definition of ready`, and a `## Definition of done` table with one row per issue `@verify`
  id whose evidence cell is filled.
- BINDING (#1475): every issue `@verify` id resolves to a test file in the PR tree carrying the
  literal id, or to a cited, successful recorded run. An id bound by no test and no run is
  refused; so is an id bound by more than one distinct test file (ambiguous). The audit measured
  188/1,402 ids strictly resolved and 183 issues at zero.
- EVIDENCE (#1475): a DoD row is satisfied only by a command, a passing result and the PR head
  SHA — wherever those sit in the row (the template's Command/Result/SHA columns or one evidence
  cell). `done`, a placeholder or a bare word is refused. The audit measured the old rule
  accepting any non-empty string (`dod_gaps`, pre-2026-12-04).
- FORWARD-ONLY: a linked issue created before `CONTRACT_SINCE` (2026-12-02) is skipped with a
  statement, never reddened retroactively. A PR naming no issue (a small fix) is not applicable.
- Every missing artefact or key is named in the report, so one edit fixes the body.

The issue-side definitions are `issue_contract.py`'s. This module adds only the PR-side rules and
never forks the story, scenario or INVEST definitions.

CLI (offline; the workflow fetches the bodies and passes the checked-out tree):
    pr_contract.py --pr-body PATH --issue-body PATH --issue-created YYYY-MM-DD [--issue-number N]
                   [--tree PATH] [--head-sha SHA] [--repo OWNER/NAME] [--runs PATH]
Exit 0 pass or not applicable, 1 contract gaps (each named), 2 unreadable input.
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import re
import subprocess
import sys
from pathlib import Path
from typing import Any

import issue_contract as contract

# Owner direction 2026-12-02 (#1233): the PR carries the issue's four artefacts. Forward-only —
# an issue created before this date is checked by nothing retroactively.
CONTRACT_SINCE = dt.date(2026, 12, 2)

# The unit issue a PR closes. The template puts `Closes #N` on the first line; the match is
# case-insensitive and unanchored so a body that wraps it still links.
CLOSES_RE = re.compile(r"\bCloses\s+#(\d+)\b", re.IGNORECASE)

# The scenario section may be the PR template's `## Acceptance criteria` or the issue's
# `## Parts and acceptance criteria`, copied verbatim.
SCENARIO_SECTIONS = ("Acceptance criteria", "Parts and acceptance criteria")


def linked_issue(pr_body: str) -> int | None:
    """The issue number named by the PR body's closing reference, or None."""
    match = CLOSES_RE.search(pr_body)
    return int(match.group(1)) if match else None


def _normalise_text(text: str) -> str:
    """One comparison form for a story copied between two Markdown documents."""
    text = text.replace("`", "").replace("*", "").replace("_", "")
    text = re.sub(r"\s+", " ", text).strip()
    return text.rstrip(" .;:")


def _section_text(body: str, *names: str) -> str | None:
    """The joined content of the first heading in `names` that the body carries.

    The PR mode accepts a descriptive suffix (`Acceptance criteria (Gherkin)`); the issue
    parser's exact mode is unchanged.
    """
    for name in names:
        content = contract.section_lines(body, name, suffix=True)
        if content is not None:
            return "\n".join(content)
    return None


def _section_text_any_heading(body: str, name: str) -> str | None:
    """The content under `name`, ended by the next heading of the same or a shallower level.

    The PR side needs this stricter boundary: `## Scenario evidence` and `## Checks` are not
    contract sections, and the DoD check must not read a later evidence table as its own. A DoD
    row missing from the DoD table is not satisfied by a row in `## Scenario evidence`.
    """
    lines = body.splitlines()
    wanted = name.strip().lower()
    for index, line in enumerate(lines):
        match = contract.SECTION_RE.match(line)
        if not match or contract.canonical_heading(match.group(2)) != wanted:
            continue
        level = len(match.group(1))
        content: list[str] = []
        for following in lines[index + 1 :]:
            next_match = contract.SECTION_RE.match(following)
            if next_match and len(next_match.group(1)) <= level:
                break
            content.append(following)
        return "\n".join(content)
    return None


def _story_section(body: str) -> str | None:
    """The `## User story` block, ended by the next heading whatever its name.

    `issue_contract.section_lines` ends a section only at a heading it knows; the PR template's
    `## Acceptance criteria` is not one, so the story would otherwise swallow every scenario
    below it. The story is one paragraph, so any same-or-shallower heading ends it.
    """
    lines = body.splitlines()
    for index, line in enumerate(lines):
        match = contract.SECTION_RE.match(line)
        if not match or match.group(2).strip().lower() != "user story":
            continue
        level = len(match.group(1))
        content: list[str] = []
        for following in lines[index + 1 :]:
            next_match = contract.SECTION_RE.match(following)
            if next_match and len(next_match.group(1)) <= level:
                break
            content.append(following)
        return "\n".join(content)
    return None


def story_gaps(pr_body: str, issue_body: str) -> list[str]:
    """The PR's `## User story`: present, whole, and the issue's own story."""
    section = _story_section(pr_body)
    if section is None:
        return ["`User story` section"]
    text = " ".join(line.strip() for line in section.splitlines() if line.strip())
    if not text:
        return ["`User story` section is empty"]
    gaps: list[str] = []
    if not contract.STORY_RE.search(text):
        gaps.append("a `User story` in `As a …, I want …, so that …` form")
    issue_story = _story_section(issue_body) or ""
    if issue_story and _normalise_text(text) != _normalise_text(issue_story):
        gaps.append("the PR's `User story` does not match the issue's")
    return gaps


def _scenario_section_gaps(section: str) -> tuple[list[str], set[str]]:
    """Per-scenario shape gaps and the `@verify` keys, over one Gherkin section.

    The key is the nearest `@verify` tag above the `Scenario:` line — the shape both the issue
    template and the PR template use — so a tag in another section cannot satisfy it.
    """
    headings = list(contract.SCENARIO_RE.finditer(section))
    tags = list(contract.VERIFY_TAG_RE.finditer(section))
    gaps: list[str] = []
    keys: set[str] = set()
    for index, match in enumerate(headings):
        end = headings[index + 1].start() if index + 1 < len(headings) else len(section)
        key = ""
        for tag in tags:
            if tag.start() > match.start():
                break
            key = tag.group(1)
        name = match.group(1).strip()
        if key:
            keys.add(key)
        else:
            gaps.append(f"a `@verify` tag on the scenario `{name}`")
        segment = section[match.end() : end]
        missing = [
            keyword
            for keyword in ("Given", "When", "Then")
            if not re.search(
                rf"^\s*{keyword}\b", segment, re.IGNORECASE | re.MULTILINE
            )
        ]
        if missing:
            gaps.append(f"the {'/'.join(missing)} step of `{name}`")
    return gaps, keys


def scenario_gaps(pr_body: str, issue_ids: list[str]) -> list[str]:
    """The Gherkin section, well-formed, with one tagged scenario for every issue `@verify` id."""
    section = _section_text(pr_body, *SCENARIO_SECTIONS)
    if section is None:
        return ["`Acceptance criteria` section with the issue's Gherkin scenarios"]
    gaps, keys = _scenario_section_gaps(section)
    for verify_id in issue_ids:
        if verify_id not in keys:
            gaps.append(f"a Gherkin scenario for `{verify_id}`")
    return gaps


def invest_gaps(pr_body: str) -> list[str]:
    """The six INVEST rows, each with this unit's own evidence (the issue contract's rule)."""
    if contract.section_lines(pr_body, "Definition of ready", suffix=True) is None:
        return ["`Definition of ready` section with the six INVEST rows"]
    return contract.invest_gaps(pr_body, suffix=True, table=True)


def _evidence_index(header: list[str]) -> int:
    """The evidence cell's column: a header naming `Evidence`, else the second column."""
    return next(
        (index for index, cell in enumerate(header) if "evidence" in cell.lower()), 1
    )


def _is_unfilled(value: str) -> bool:
    """Whether a DoD cell is still empty or the template's placeholder."""
    normalised = contract._normalise_evidence(value)
    if not normalised or normalised in contract.UNDONE_DOD_CELLS:
        return True
    return bool(re.fullmatch(r"<[^>]*>", normalised)) or any(
        token in normalised for token in ("<command>", "<sha>", "<result>")
    )


# ── #1475: the id binds a test; the row carries resolvable evidence ─────────────────────────

# A test file's path, by the repo's test vocabulary. A source file is not a binding.
TEST_FILE_RE = re.compile(
    r"^(?:test_.*\.(?:py|sh|rs|ts|tsx|js|jsx)|.*_test\.(?:py|rs|ts|tsx|js|jsx)"
    r"|.*\.(?:test|spec)\.(?:ts|tsx|js|jsx))$",
    re.I,
)
TEST_DIRS = frozenset({"tests", "test", "__tests__", "e2e"})
SKIP_DIRS = frozenset({".git", "node_modules", "target", ".worktrees", "dist", "build"})
MAX_TEST_BYTES = 1_000_000

# A command a DoD row can name: a backticked span, or a cell that starts with a known runner.
RUNNER_RE = re.compile(
    r"^(?:\$ )?(?:bash|sh|python3?|cargo|node|npm|pnpm|yarn|bun|make|go|uv|just|deno)\b",
    re.I,
)
# A passing result. `pass` also matches `passed`; `exit 0`, `green` and `success` are the others.
SUCCESS_RE = re.compile(r"(?i)\b(?:exit\s*0|pass(?:ed)?|green|success(?:ful)?)\b|✅")
# A cited recorded run: `Recorded run: <url|id>`. The run is the fallback for an id no test binds.
RECORDED_RUN_RE = re.compile(r"(?im)^\s*[*_`]*Recorded run:\s*(\S+)")
RUN_ID_RE = re.compile(r"(?:actions/runs/)?(\d{6,})")


def is_test_path(relative: str) -> bool:
    parts = relative.split("/")
    if any(part in TEST_DIRS for part in parts[:-1]):
        return True
    return bool(TEST_FILE_RE.match(parts[-1]))


def test_files(tree: Path) -> dict[str, str]:
    """Every test file in the tree, relative path -> text (bounded; generated dirs skipped)."""
    found: dict[str, str] = {}
    for path in tree.rglob("*"):
        if not path.is_file():
            continue
        relative = path.relative_to(tree).as_posix()
        if any(part in SKIP_DIRS for part in relative.split("/")[:-1]):
            continue
        if not is_test_path(relative):
            continue
        try:
            if path.stat().st_size > MAX_TEST_BYTES:
                continue
            found[relative] = path.read_text(encoding="utf-8", errors="ignore")
        except OSError:
            continue
    return found


def _has_command(text: str, cells: list[str]) -> bool:
    for span in re.findall(r"`([^`\n]+)`", text):
        inner = span.strip()
        if not inner or re.fullmatch(r"<[^>]*>", inner):
            continue
        if inner.lower() in {"command", "test", "done", "result", "sha"}:
            continue
        return True
    return any(RUNNER_RE.match(cell.strip()) for cell in cells if cell.strip())


def _has_head_sha(text: str, head_sha: str | None) -> bool:
    if not head_sha:
        return False
    head = head_sha.lower()
    for token in re.findall(r"\b[0-9a-f]{7,40}\b", text, re.I):
        token = token.lower()
        if head.startswith(token) or token.startswith(head):
            return True
    return False


def _live_run_conclusion(repo: str, run_id: str) -> str:
    command = ["gh", "api", f"repos/{repo}/actions/runs/{run_id}", "--jq", ".conclusion"]
    result = subprocess.run(command, capture_output=True, text=True, check=False)
    return result.stdout.strip() if result.returncode == 0 else "unresolved"


def _recorded_runs(body: str, repo: str, runs: Path | None) -> list[tuple[str, str]]:
    """The cited recorded runs and their conclusions (offline fixture, else the GitHub API)."""
    fixture: Any = None
    if runs is not None:
        try:
            fixture = json.loads(runs.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            fixture = {}
    recorded: list[tuple[str, str]] = []
    for citation in RECORDED_RUN_RE.findall(body):
        match = RUN_ID_RE.search(citation)
        if not match:
            recorded.append((citation, "unresolved"))
            continue
        run_id = match.group(1)
        if fixture is None:
            conclusion = _live_run_conclusion(repo, run_id)
        elif isinstance(fixture, dict):
            conclusion = str(fixture.get(run_id, "unresolved"))
        else:
            conclusion = next(
                (
                    str(row.get("conclusion", "unresolved"))
                    for row in fixture
                    if isinstance(row, dict) and str(row.get("id")) == run_id
                ),
                "unresolved",
            )
        recorded.append((run_id, conclusion))
    return recorded


def verify_resolution_gaps(
    issue_ids: list[str],
    tree: Path,
    pr_body: str,
    repo: str,
    runs: Path | None,
) -> list[str]:
    """Every issue `@verify` id binds one test in the tree, or a cited successful run."""
    if not issue_ids:
        return []
    texts = test_files(tree)
    unresolved: list[str] = []
    ambiguous: list[tuple[str, list[str]]] = []
    for verify_id in issue_ids:
        hits = sorted(relative for relative, text in texts.items() if verify_id in text)
        if len(hits) == 1:
            continue
        if len(hits) > 1:
            ambiguous.append((verify_id, hits))
        else:
            unresolved.append(verify_id)
    gaps: list[str] = []
    if unresolved:
        recorded = _recorded_runs(pr_body, repo, runs)
        if not any(conclusion == "success" for _, conclusion in recorded):
            if recorded:
                cited = ", ".join(f"{run_id} {conclusion}" for run_id, conclusion in recorded)
                gaps.extend(
                    f"a successful recorded run for `{verify_id}` (cited runs: {cited})"
                    for verify_id in unresolved
                )
            else:
                gaps.extend(
                    f"a test carrying `{verify_id}` in the PR tree" for verify_id in unresolved
                )
    for verify_id, hits in ambiguous:
        gaps.append(
            f"one test for `{verify_id}` (the id appears in {len(hits)}: {', '.join(hits[:3])})"
        )
    return gaps


def dod_gaps(
    pr_body: str, issue_ids: list[str], head_sha: str | None = None
) -> list[str]:
    """One `## Definition of done` row per issue `@verify` id, its evidence resolvable."""
    section = _section_text_any_heading(pr_body, "Definition of done")
    if section is None:
        return ["`Definition of done` section with one evidence row per scenario"]
    found: dict[str, bool] = {}
    header: list[str] | None = None
    for line in section.splitlines():
        stripped = line.strip()
        if not stripped.startswith("|"):
            header = None
            continue
        cells = [cell.strip() for cell in stripped.strip("|").split("|")]
        if cells and all(re.fullmatch(r":?-{3,}:?", cell) for cell in cells):
            continue
        if header is None:
            header = cells
            continue
        index = _evidence_index(header)
        value = cells[index] if index < len(cells) else ""
        row_text = " | ".join(cells)
        evidenced = (
            not _is_unfilled(value)
            and _has_command(row_text, cells)
            and bool(SUCCESS_RE.search(row_text))
            and _has_head_sha(row_text, head_sha)
        )
        first = cells[0] if cells else ""
        for verify_id in issue_ids:
            if contract._cell_names(first, verify_id):
                found[verify_id] = found.get(verify_id, False) or evidenced
    gaps: list[str] = []
    for verify_id in issue_ids:
        if verify_id not in found:
            gaps.append(f"a Definition-of-done row for `{verify_id}`")
        elif not found[verify_id]:
            gaps.append(
                f"a command, a passing result and the PR head SHA in the "
                f"Definition-of-done row for `{verify_id}`"
            )
    return gaps


def contract_gaps(
    pr_body: str,
    issue_body: str,
    tree: Path | None = None,
    head_sha: str | None = None,
    repo: str = "nonagenticai/conveyor",
    runs: Path | None = None,
) -> list[str]:
    """Every artefact or key the PR body owes the linked issue and does not carry."""
    issue_ids = contract.scenario_verify_ids(issue_body)
    gaps: list[str] = []
    if not issue_ids:
        gaps.append("Gherkin `@verify` ids on the linked issue to evidence")
    gaps.extend(story_gaps(pr_body, issue_body))
    gaps.extend(scenario_gaps(pr_body, issue_ids))
    gaps.extend(invest_gaps(pr_body))
    gaps.extend(dod_gaps(pr_body, issue_ids, head_sha))
    gaps.extend(verify_resolution_gaps(issue_ids, tree or Path("."), pr_body, repo, runs))
    return gaps


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--pr-body", required=True, metavar="PATH", help="file holding the pull request body"
    )
    parser.add_argument(
        "--issue-body", required=True, metavar="PATH", help="file holding the linked issue body"
    )
    parser.add_argument("--issue-number", type=int, help="the linked issue number, for the report")
    parser.add_argument(
        "--issue-created",
        metavar="YYYY-MM-DD",
        help="the linked issue's creation date (required when the PR names an issue)",
    )
    parser.add_argument(
        "--since",
        default=CONTRACT_SINCE.isoformat(),
        metavar="YYYY-MM-DD",
        help="the date the PR contract starts (default 2026-12-02; tests may pin it)",
    )
    parser.add_argument(
        "--tree",
        default=".",
        metavar="PATH",
        help="the checked-out PR tree every `@verify` id must bind a test in",
    )
    parser.add_argument(
        "--head-sha",
        metavar="SHA",
        help="the PR head SHA the Definition-of-done evidence must name",
    )
    parser.add_argument(
        "--repo",
        default="nonagenticai/conveyor",
        metavar="OWNER/NAME",
        help="the repository a cited recorded run resolves in",
    )
    parser.add_argument(
        "--runs",
        metavar="PATH",
        help="offline recorded-run fixture: {run_id: conclusion} or [{id, conclusion}]",
    )
    args = parser.parse_args(argv)

    try:
        pr_body = Path(args.pr_body).read_text(encoding="utf-8")
        issue_body = Path(args.issue_body).read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as error:
        print(f"pr-contract: {error}", file=sys.stderr)
        return 2

    try:
        since = dt.date.fromisoformat(args.since)
        created = dt.date.fromisoformat(args.issue_created) if args.issue_created else None
    except ValueError as error:
        print(f"pr-contract: {error}", file=sys.stderr)
        return 2

    linked = linked_issue(pr_body)
    if args.issue_number is not None and linked is not None and linked != args.issue_number:
        print(
            "not carried — missing: the PR body closes "
            f"#{linked}, not #{args.issue_number}"
        )
        return 1
    number = args.issue_number if args.issue_number is not None else linked
    if number is None:
        print("the PR names no `Closes #N`: the PR contract covers unit work; not applicable")
        return 0
    if created is None:
        print("pr-contract: --issue-created is required when the PR names an issue", file=sys.stderr)
        return 2
    issue = f"issue #{number}"
    if created < since:
        print(
            f"{issue} was created {created.isoformat()}, before the PR contract "
            f"({since.isoformat()}); skipped"
        )
        return 0
    gaps = contract_gaps(
        pr_body,
        issue_body,
        tree=Path(args.tree),
        head_sha=args.head_sha,
        repo=args.repo,
        runs=Path(args.runs) if args.runs else None,
    )
    if gaps:
        print(f"not carried — missing: {'; '.join(gaps)}")
        return 1
    print(f"the PR carries the delivery contract for {issue}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
