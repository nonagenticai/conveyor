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
- BINDING (#1475, #2054): every issue `@verify` id resolves to a test file that *tags* the
  literal id (`@verify=<id>`), or to a cited, successful recorded run. A prose mention is not a
  binding — that distinction is the unit's own audit finding (1,214 name-only tags).
- CHANGE-SCOPED (#2054): the binding must come from the change. A unique binding inside the
  files this pull request adds or modifies passes; a tie inside them fails; no binding inside
  them passes only on a cited successful recorded run. Measured on PR #2050: an id whose only
  tag was in an unrelated, unchanged e2e spec was certified, and the PR's own test carried no
  tag at all, so the gate proved evidence that did not exist. When the changed set is not
  supplied and cannot be derived from git, the whole-tree rule below applies and the report says
  so — the CI job always supplies it.
- A tree-wide tie (`ambiguous verify id <id>: N bindings`) is refused unless exactly one of the
  bindings is in this change.
- EVIDENCE (#1475): a DoD row is satisfied only by the parts in `EVIDENCE_RULES` — a filled
  evidence cell, a command, a passing result and a SHA the PR carries (its head or any commit
  on it, so a later push that does not change the tested code does not invalidate the evidence)
  — wherever they sit in the row
  (the template's Command/Result/SHA columns or one evidence cell). The report names each part
  the row is missing; `to fill`, a placeholder or a bare word is refused. The audit measured the
  old rule accepting any non-empty string (`dod_gaps`, pre-2026-12-04).
- FORWARD-ONLY: a linked issue created before `CONTRACT_SINCE` (2026-12-02) is skipped with a
  statement, never reddened retroactively. A PR naming no issue (a small fix) is not applicable.
- Every missing artefact or key is named in the report, so one edit fixes the body.
- ADR 0044 HIERARCHY TARGET (`--head-ref`/`--base-ref`, `--record`): a work-package head
  `wp/<project-key>-<wp8>-<slug>` must target `project/<KEY>` (`wp/` -> `main` is refused
  `wrong_base`); a `project/<KEY>` or `tranche/<n>-<slug>` head is a roll-up PR and is delegated to
  `branch_model.rollup_verdict` — its base, the project/tranche completeness
  and the `Rolls-up: project <KEY>` / `Rolls-up: tranche <n>` marker. A tranche PR
  repeats `Closes #N` for every open issue its projects closed (`tranche_issue_left_open`); those were
  judged in the PR that brought them. An urgent fix (`pr_route.py`) waits for no tranche, no package
  before it and no project PR. A legacy
  `issue/<n>-<slug>` head still targets `main`. Without `--head-ref`/`--base-ref` (an older
  caller) the target check is not applied.

The issue-side definitions are `issue_contract.py`'s. This module adds only the PR-side rules and
never forks the story, scenario or INVEST definitions.

CLI (offline; the workflow fetches the bodies and passes the checked-out tree):
    pr_contract.py --pr-body PATH --issue-body PATH --issue-created YYYY-MM-DD [--issue-number N]
                   [--issue-labels PATH] [--sequencing-table PATH]
                   [--tree PATH] [--changed-files PATH] [--head-sha SHA] [--repo OWNER/NAME]
                   [--runs PATH] [--head-ref REF] [--base-ref REF] [--record PATH]
    pr_contract.py --bundle FILE [--tree PATH] [--tranche-table PATH] [--sequencing-table PATH]
                   [--record PATH]    every issue/PR fact from one JSON file, no `gh`
                                      (contract_bundle.py, #4588)
    pr_contract.py --facts FILE [--tree PATH] [--record PATH] ...
                                      the live facts of `pr_facts.py`, as the CI job reads them:
                                      EVERY issue the pull request closes is judged, and all must pass
Exit 0 pass or not applicable, 1 contract gaps (each named), 2 unreadable input.
"""

from __future__ import annotations

import argparse
import contextlib
import copy
import datetime as dt
import io
import json
import os
import re
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path
from typing import Any, Callable, Iterable

# This module's own directory carries `issue_contract`. CI and the harnesses run from the repo
# root, and an isolated (`-I`) interpreter does not put the script directory on `sys.path`; the
# same pattern as `board.py`, so the contract runs under either invocation.
sys.path.insert(0, str(Path(__file__).resolve().parent))

import branch_model  # noqa: E402  (ADR 0044 hierarchy: PR target and roll-up verdicts)
import contract_bundle  # `--bundle`: the issue and PR facts from one file (#4588)
import issue_contract as contract
import pr_facts
import pr_route
import sequencing as sequencing_rules
import work_package_lineage as lineage

# Owner direction 2026-12-02 (#1233): the PR carries the issue's four artefacts. Forward-only —
# an issue created before this date is checked by nothing retroactively.
CONTRACT_SINCE = dt.date(2026, 12, 2)

# The rendered programme snapshot the Programme Tranche check resolves against (conveyor#3328):
# the same default source `board.py --contract` reads, so both doors refuse an unauthorised
# tranche alike. `--tranche-table` overrides it for fixtures.
ROOT = Path(__file__).resolve().parents[2]
DEFAULT_TRANCHE_SOURCE = "docs/design/data/msp.json"
DEFAULT_SEQUENCING_SOURCE = sequencing_rules.DEFAULT_SOURCE

# The sequencing half of the PR contract (2026-12-25 remediation R2, Phase C): a PR whose
# linked issue's work package is outside the authorised active tranche's accepted scope baseline
# is refused. Forward-only from the day after the rule's merge, so no lane already in flight is
# reddened retroactively (the same convention as DOR_GATE_SINCE).
SEQUENCING_SINCE = dt.date(2026, 12, 27)

# The work-package PR lineage contract (ADR 0043, accepted 2026-12-26): one PR per work
# package (`duplicate_work_package_pr`) and a task issue never owns a PR (`task_pr_forbidden`).
# Forward-only by the PR creation instant `2026-12-27T00:00:00Z` (same boundary as
# `work_package_lineage.EFFECTIVE_SINCE_TS`): an in-flight PR created before it is grandfathered.
LINEAGE_SINCE = dt.date(2026, 12, 27)


def load_issue_labels(path: Path) -> list[str]:
    """Read the linked issue's labels from a JSON array or a one-per-line file.

    Accepts GitHub's `[{"name": ...}]`, a JSON array of strings, or plain lines. Raises
    `ValueError` on an unreadable or malformed file.
    """
    try:
        raw = path.read_text(encoding="utf-8")
    except OSError as error:
        raise ValueError(error.strerror or str(error)) from error
    try:
        parsed = json.loads(raw)
    except json.JSONDecodeError:
        parsed = raw.splitlines()
    if not isinstance(parsed, list):
        raise ValueError("labels file must be a JSON array or one label per line")
    return contract.normalize_labels(parsed)


def load_tranche_table(path: Path) -> tuple[dict | None, str | None]:
    """Read the rendered programme snapshot or a bare tranche array into the parser's table.

    Returns `(table, None)` on success and `(None, reason)` on any read, parse or shape error
    so the contract gap fails closed naming the source.
    """
    try:
        raw = path.read_text(encoding="utf-8")
    except OSError as error:
        return None, error.strerror or str(error)
    try:
        data = json.loads(raw)
    except json.JSONDecodeError as error:
        return None, f"invalid JSON: {error.msg}"
    if isinstance(data, list):
        data = {"tranches": data}
    if not isinstance(data, dict):
        return None, "not a JSON object or array of tranches"
    tranches = data.get("tranches")
    if not isinstance(tranches, list):
        return None, "no `tranches` array"
    reviews = data.get("tranche_reviews", [])
    if reviews is None:
        reviews = []
    if not isinstance(reviews, list):
        return None, "`tranche_reviews` is not an array"
    reconciliation = data.get("tranche_reconciliation", [])
    if reconciliation is None:
        reconciliation = []
    if not isinstance(reconciliation, list):
        return None, "`tranche_reconciliation` is not an array"
    return {
        "tranches": tranches,
        "tranche_reviews": reviews,
        "tranche_reconciliation": reconciliation,
    }, None

# The already-ready rule at the merge gate (#2472): a unit whose Definition of Ready still has
# gaps cannot land, whatever happened at its claim. Forward-only from the day after the unit
# that adds it merges, so a lane already in flight is never reddened by a rule it predates.
DOR_GATE_SINCE = dt.date(2026, 12, 14)

# The unit issue a PR closes. The template puts `Closes #N` on the first line; the match is
# case-insensitive and unanchored so a body that wraps it still links.
CLOSES_RE = re.compile(r"\bCloses\s+#(\d+)\b", re.IGNORECASE)

# A line that is only a closing reference (`Closes #N`, optionally with punctuation or several
# refs). Placed under the story paragraph it is delivery metadata, not story text: measured on
# PR #3558, where `Closes #3533.` on the line after the story made the story compare unequal to
# the issue's and failed the whole body contract.
CLOSING_LINE_RE = re.compile(
    r"^\s*Closes\s+#\d+(?:[\s,]+#\d+)*\.?\s*$", re.IGNORECASE
)

# The scenario section may be the PR template's `## Acceptance criteria` or the issue's
# `## Parts and acceptance criteria`, copied verbatim.
SCENARIO_SECTIONS = ("Acceptance criteria", "Parts and acceptance criteria")


def closed_numbers(pr_body: str, repo: str = "nonagenticai/conveyor") -> list[int]:
    """Every issue of `repo` the PR body closes, in the words GitHub reads (`pr_facts.py`)."""
    return [
        number
        for where, number in pr_facts.body_keywords(pr_body, repo)
        if where.lower() == repo.lower()
    ]


def linked_issue(pr_body: str) -> int | None:
    """The issue number named by the PR body's closing reference, or None."""
    match = CLOSES_RE.search(pr_body)
    return int(match.group(1)) if match else None


# ── ADR 0044: the hierarchical PR target and the roll-up verdict ────────────────────────────

# The programme record `branch_model` reads for the target/roll-up check: the same rendered
# snapshot the sequencing check reads (`docs/design/data`), overridable with `--record`.
DEFAULT_RECORD_SOURCE = DEFAULT_SEQUENCING_SOURCE


def load_branch_record(source: str | None) -> tuple[dict | None, str | None]:
    """Load the programme record for `branch_model` (snapshot directory or combined JSON).

    Returns `(record, None)` or `(None, reason)`. An unreadable record fails closed naming the
    source on a roll-up PR; it never silently skips the hierarchy check.
    """
    label = source or DEFAULT_RECORD_SOURCE
    path = Path(label)
    if not path.is_absolute():
        path = ROOT / label
    try:
        return branch_model.load_record(path), None
    except (OSError, ValueError) as error:
        return None, str(error)


def branch_target_gaps(
    pr_body: str,
    head_ref: str,
    base_ref: str,
    record: dict | None = None,
    record_source: str | None = None,
    record_error: str | None = None,
    created_at: str | None = None,
) -> list[str]:
    """The ADR 0044 PR-target and roll-up gaps for one head/base pair (empty = valid).

    A `wp/<project-key>-<wp8>-<slug>` head has no PR (`package_pr_retired`), except one opened before
    `branch_model.PACKAGE_PR_UNTIL`, which targets `project/<KEY>`; a `project/<KEY>` or `tranche/<n>-<slug>` head is a roll-up and is
    delegated to `branch_model.rollup_verdict` (target, completeness, `Rolls-up:` marker); a
    legacy `issue/<n>-<slug>` head targets `main` (grandfathered). `record=None` keeps the
    shape-only target check and fails closed on a roll-up.
    """
    if not head_ref or not base_ref:
        return []
    if head_ref.startswith(("automation/", "dependabot/", "fix/")):
        # Outside the hierarchy: they target main, and `pr_route.py` decides who may use them.
        if base_ref == branch_model.MAIN:
            return []
        return [f"`wrong_base`: {head_ref} must target main, not {base_ref}"]
    head = branch_model.parse_branch(head_ref)
    if head is not None and head["kind"] in ("project", "tranche"):
        if record is None:
            detail = f" ({record_error})" if record_error else ""
            source = record_source or DEFAULT_RECORD_SOURCE
            return [
                f"`branch_record_unreadable`: programme record {source} is unreadable{detail}"
            ]
        payload = branch_model.rollup_verdict(record, head_ref, base_ref, body=pr_body)
    else:
        payload = branch_model.target_verdict(head_ref, base_ref, record)
        payload["gaps"] += [gap.as_dict() for gap in branch_model.package_pr_gaps(head_ref, created_at)]
    return [f"`{gap['code']}`: {gap['message']}" for gap in payload.get("gaps") or []]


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
    # A closing-reference line after the story is metadata, not story text (PR #3558). Only a
    # line that is *only* a closing reference is dropped; the story itself is untouched.
    story_lines = [
        line for line in section.splitlines() if not CLOSING_LINE_RE.match(line)
    ]
    text = " ".join(line.strip() for line in story_lines if line.strip())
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


# ── #1475: the id binds a tagged test; the row carries a resolvable result ──────────────────

# The repo's test vocabulary. A source file is not a binding; only a file the runner would
# execute can carry the id of an executed test.
TEST_FILE_RE = re.compile(
    r"^(?:test_.*\.(?:py|sh|rs|ts|tsx|js|jsx|cjs)|.*_test\.(?:py|rs|ts|tsx|js|jsx|cjs)"
    r"|.*\.(?:test|spec)\.(?:ts|tsx|js|jsx|cjs))$",
    re.I,
)
# The design-pack's browser and console proofs are `check-*.cjs` scripts under
# docs/design/scripts, executed by scripts/ci/design-pack.sh and the console workflow. They are
# test scripts, not prose, so a tag in one is a binding (#1916 could not satisfy the contract
# without this: its only proof was the removed mock surface checker, and a `Recorded run:` needs an
# overall-success run that cannot exist before `pr-contract` passes).
DESIGN_PROOF_RE = re.compile(r"^docs/design/scripts/check-[^/]+\.cjs$", re.I)
TEST_DIRS = frozenset({"tests", "test", "__tests__", "e2e"})
# The interpreter and tool caches a test run leaves beside the source. A file inside one is a
# copy or a compiled form of a source test, so a tag it carries is not a second binding.
# Measured 2026-12-09 on the #1942 lane (PR #1973): after a run of
# `scripts/proof/tests/test_proof_waivers.py`, its `tests/__pycache__/*.pyc` bound RENDERKEY.1
# a second time and the local check reported "the tag appears in 2" — an ambiguity the clean
# CI checkout cannot see (#1990).
SKIP_DIRS = frozenset(
    {
        ".git",
        "node_modules",
        "target",
        ".worktrees",
        "dist",
        "build",
        "__pycache__",
        ".pytest_cache",
        ".mypy_cache",
        ".ruff_cache",
        ".hypothesis",
    }
)
MAX_TEST_BYTES = 1_000_000

# A command a DoD row can name: a backticked span, or a cell that starts with a known runner.
RUNNER_RE = re.compile(
    r"^(?:\$ )?(?:bash|sh|python3?|cargo|node|npm|pnpm|yarn|bun|make|go|uv|just|deno)\b",
    re.I,
)
# A passing result. `pass` also matches `passed`; `exit 0`, `green` and `success` are the others.
SUCCESS_RE = re.compile(r"(?i)\b(?:exit\s*0|pass(?:ed)?|green|success(?:ful)?)\b|✅")
# A cited recorded run: `Recorded run: <url|id>`. The run is the fallback for an id no test tags.
RECORDED_RUN_RE = re.compile(r"(?im)^\s*[*_`]*Recorded run:\s*(\S+)")
RUN_ID_RE = re.compile(r"(?:actions/runs/)?(\d{6,})")
# A backticked span that only restates the table's header is not a command.
PLACEHOLDER_SPANS = frozenset({"command", "test", "done", "result", "sha"})


def is_test_path(relative: str) -> bool:
    if DESIGN_PROOF_RE.match(relative):
        return True
    parts = relative.split("/")
    if any(part in TEST_DIRS for part in parts[:-1]):
        return True
    return bool(TEST_FILE_RE.match(parts[-1]))


def test_files(tree: Path) -> dict[str, str]:
    """Every test file in the tree, relative path -> text.

    Generated trees are pruned during the walk, not after it: CI passes the whole workspace and
    `target/` alone is large enough that walking it would dominate the check.
    """
    found: dict[str, str] = {}
    for root, dirs, names in os.walk(tree):
        dirs[:] = sorted(part for part in dirs if part not in SKIP_DIRS)
        for name in names:
            path = Path(root, name)
            relative = path.relative_to(tree).as_posix()
            if not is_test_path(relative):
                continue
            try:
                if path.stat().st_size > MAX_TEST_BYTES:
                    continue
                found[relative] = path.read_text(encoding="utf-8", errors="ignore")
            except OSError:
                continue
    return found


def _design_proof_tags(text: str) -> list[str]:
    """The ids a design proof *declares*: a tag on a comment line, never one inside a fixture
    string. Fixture data embedded in a checker can carry a `@verify` tag; counting that
    as a tag would make SPEC.1 ambiguous with `crates/store/tests/snapshot_scope.rs` (#1930).
    """
    tags: list[str] = []
    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith(("//", "/*", "*")):
            tags.extend(contract.VERIFY_TAG_RE.findall(stripped))
    return tags


def verify_bindings(tree: Path) -> dict[str, tuple[str, ...]]:
    """Every `@verify` id a test *tags*, mapped to the file(s) carrying the tag.

    The tag is the binding; a prose mention is not — that is the unit's own audit finding (1,214
    tags were name-only because presence anywhere counted). The tag vocabulary is
    `issue_contract.VERIFY_TAG_RE`'s, so the issue parser and this resolver cannot disagree.
    A design proof (`check-*.cjs` under docs/design/scripts) binds only a tag it declares in a
    comment — its fixture strings are data, not test declarations (#1930).
    """
    bindings: dict[str, set[str]] = {}
    for relative, text in test_files(tree).items():
        tags = (
            _design_proof_tags(text)
            if DESIGN_PROOF_RE.match(relative)
            else contract.VERIFY_TAG_RE.findall(text)
        )
        for verify_id in tags:
            bindings.setdefault(verify_id, set()).add(relative)
    return {verify_id: tuple(sorted(paths)) for verify_id, paths in bindings.items()}


def _issue_state_lookup(repo: str):
    """Memoised `gh api` issue-state lookup for the produced-acceptance gate (conveyor#2539).

    Returns "open", "closed" or "unknown"; a lookup that cannot complete is never evidence that
    the gate is open.
    """
    cache: dict[int, str] = {}

    def state(number: int) -> str:
        if number not in cache:
            command = [
                "gh", "api", f"repos/{repo}/issues/{number}", "--jq", ".state"
            ]
            result = subprocess.run(command, capture_output=True, text=True, check=False)
            cache[number] = (
                result.stdout.strip().lower() if result.returncode == 0 else "unknown"
            )
        return cache[number]

    return state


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


def _cited_run_state(pr_body: str, repo: str, runs: Path | None) -> tuple[bool, str]:
    """Whether a cited recorded run succeeded, and the citation summary for a failure report."""
    recorded = _recorded_runs(pr_body, repo, runs)
    succeeded = any(conclusion == "success" for _, conclusion in recorded)
    cited = ", ".join(f"{run_id} {conclusion}" for run_id, conclusion in recorded)
    return succeeded, cited


def verify_resolution_gaps(
    issue_ids: list[str],
    tree: Path,
    pr_body: str,
    repo: str,
    runs: Path | None,
    changed_files: frozenset[str] | None = None,
) -> list[str]:
    """Every issue `@verify` id binds one tagged test this change carries, or a recorded run.

    With `changed_files`, the binding must come from the change (#2054): a unique binding inside
    the changed files passes even when the id also appears elsewhere; a tie inside them is
    refused; no binding inside them passes only on a cited successful recorded run — a lone tag
    in a file this pull request does not touch is not evidence (PR #2050). Without the changed
    set the whole-tree rule applies: an unbound id may fall back to a cited run, an ambiguous id
    may not (the test that would execute is not identifiable, so no run can stand in for one).
    """
    if not issue_ids:
        return []
    bindings = verify_bindings(tree)
    gaps: list[str] = []
    if changed_files is None:
        unbound = [verify_id for verify_id in issue_ids if not bindings.get(verify_id)]
        ambiguous = [
            (verify_id, bindings[verify_id])
            for verify_id in issue_ids
            if len(bindings.get(verify_id, ())) > 1
        ]
        if unbound:
            succeeded, cited = _cited_run_state(pr_body, repo, runs)
            if not succeeded:
                if cited:
                    gaps.extend(
                        f"a successful recorded run for `{verify_id}` (cited runs: {cited})"
                        for verify_id in unbound
                    )
                else:
                    gaps.extend(
                        f"a tagged test for `{verify_id}` in the PR tree"
                        for verify_id in unbound
                    )
        for verify_id, paths in ambiguous:
            gaps.append(
                f"ambiguous verify id `{verify_id}`: {len(paths)} bindings "
                f"({', '.join(paths[:3])})"
            )
        return gaps

    unbound: list[str] = []
    untouched: list[tuple[str, str]] = []
    for verify_id in issue_ids:
        bindings_here = bindings.get(verify_id, ())
        inside = [path for path in bindings_here if path in changed_files]
        if len(inside) == 1:
            continue
        if len(inside) > 1:
            gaps.append(
                f"one tagged test for `{verify_id}` among the files this pull request changes "
                f"(the tag appears in {len(inside)}: {', '.join(inside[:3])})"
            )
            continue
        if not bindings_here:
            unbound.append(verify_id)
            continue
        if len(bindings_here) == 1:
            untouched.append((verify_id, bindings_here[0]))
            continue
        gaps.append(
            f"ambiguous verify id `{verify_id}`: {len(bindings_here)} bindings "
            f"({', '.join(bindings_here[:3])})"
        )
    if unbound or untouched:
        succeeded, cited = _cited_run_state(pr_body, repo, runs)
        if not succeeded:
            for verify_id in unbound:
                if cited:
                    gaps.append(
                        f"a successful recorded run for `{verify_id}` (cited runs: {cited})"
                    )
                else:
                    gaps.append(
                        f"a tagged test for `{verify_id}` in a file this pull request changes"
                    )
            for verify_id, path in untouched:
                gaps.append(
                    f"`{verify_id}` is tagged only in `{path}`, which this pull request does "
                    f"not change; tag it in a test this PR adds or changes, or cite a "
                    f"successful recorded run"
                )
    return gaps


@dataclass(frozen=True)
class EvidenceRow:
    """One Definition-of-done row as the evidence rules see it."""

    cells: tuple[str, ...]
    value: str
    ref_shas: tuple[str, ...]

    @property
    def text(self) -> str:
        return " | ".join(self.cells)


def _names_command(row: EvidenceRow) -> bool:
    for span in re.findall(r"`([^`\n]+)`", row.text):
        inner = span.strip()
        if not inner or re.fullmatch(r"<[^>]*>", inner):
            continue
        if inner.lower() in PLACEHOLDER_SPANS:
            continue
        return True
    return any(RUNNER_RE.match(cell.strip()) for cell in row.cells if cell.strip())


def _names_reference_sha(row: EvidenceRow) -> bool:
    """Whether the row names any commit the PR carries: its head or any commit on it.

    The evidence records *when* it was produced. A later push that does not change the tested
    code — a merge of main, a body edit, a docs commit — must not invalidate it, and the strict
    head rule was the single largest recurring red (measured 2026-12-07: 3 of 10 open PRs). The
    reference set is the PR's own commits, so a foreign SHA still fails.
    """
    refs = tuple(ref.lower() for ref in row.ref_shas if ref)
    if not refs:
        return False
    for token in re.findall(r"\b[0-9a-f]{7,40}\b", row.text, re.I):
        token = token.lower()
        if any(ref.startswith(token) or token.startswith(ref) for ref in refs):
            return True
    return False


@dataclass(frozen=True)
class EvidenceRule:
    """One required part of a DoD evidence row; `gap` is what the report names when it fails."""

    gap: str
    holds: Callable[[EvidenceRow], bool]


# The one rule table the DoD check reads. A row is satisfied only when every rule holds, and the
# report names each missing part in this order. `filled` is first so `to fill` is named as such,
# not as three deeper failures.
EVIDENCE_RULES = (
    EvidenceRule("a filled evidence cell", lambda row: not _is_unfilled(row.value)),
    EvidenceRule("a command", _names_command),
    EvidenceRule("a passing result", lambda row: bool(SUCCESS_RE.search(row.text))),
    EvidenceRule("the PR head SHA or any commit on it", _names_reference_sha),
)


def evidence_gaps(row: EvidenceRow) -> list[str]:
    """The evidence parts this DoD row is missing, in the rule table's order (empty = pass)."""
    return [rule.gap for rule in EVIDENCE_RULES if not rule.holds(row)]


def _join_gaps(gaps: list[str]) -> str:
    if len(gaps) <= 1:
        return "".join(gaps)
    return f"{', '.join(gaps[:-1])} and {gaps[-1]}"


def dod_gaps(
    pr_body: str, issue_ids: list[str], ref_shas: tuple[str, ...] = ()
) -> list[str]:
    """One `## Definition of done` row per issue `@verify` id, its evidence resolvable."""
    section = _section_text_any_heading(pr_body, "Definition of done")
    if section is None:
        return ["`Definition of done` section with one evidence row per scenario"]
    # Per id, the smallest set of missing evidence parts across its rows (empty = satisfied):
    # one satisfying row satisfies the id, and the report names what the best row still lacks.
    found: dict[str, list[str]] = {}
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
        missing = evidence_gaps(EvidenceRow(tuple(cells), value, ref_shas))
        first = cells[0] if cells else ""
        for verify_id in issue_ids:
            if not contract._cell_names(first, verify_id):
                continue
            current = found.get(verify_id)
            if current is None or len(missing) < len(current):
                found[verify_id] = missing
    gaps: list[str] = []
    for verify_id in issue_ids:
        if verify_id not in found:
            gaps.append(f"a Definition-of-done row for `{verify_id}`")
        elif found[verify_id]:
            gaps.append(
                f"{_join_gaps(found[verify_id])} in the "
                f"Definition-of-done row for `{verify_id}`"
            )
    return gaps


def _normalise_command(command: str) -> str:
    """A `Verify:` command as it is compared: emphasis and whitespace only, never semantics."""
    return " ".join(command.replace("`", "").replace("*", "").split())


def verify_consistency_gaps(issue_body: str, pr_body: str) -> list[str]:
    """Every PR DoD row whose `Verify` is not the command the issue declared (#2512).

    The issue is the contract; the PR is the evidence. Without this comparison a session can
    restate the DoD with a trivially passing command at the head, and the attested id proves a
    different thing than the one the DoR admitted.
    """
    issued = contract.scenario_verify_commands(issue_body)
    gaps: list[str] = []
    for row in contract._dod_detail(pr_body):
        declared = issued.get(row["scenario"])
        if declared is None:
            continue
        if row.get("verify_column") is False:
            # The table names no Verify column (the old PR-template shape): there is nothing to
            # compare, and the Result cell is never read as the Verify command (#3561).
            continue
        stated = row.get("verify") or ""
        if not stated:
            gaps.append(f"a `Verify` command in the Definition-of-done row for `{row['scenario']}`")
            continue
        if _normalise_command(stated) != _normalise_command(declared):
            gaps.append(
                f"`unit_scenario_rewritten`: the Definition-of-done row for `{row['scenario']}` "
                f"verifies `{stated}` but the issue declares `{declared}`"
            )
    return gaps


def contract_gaps(
    pr_body: str,
    issue_body: str,
    tree: Path | None = None,
    head_sha: str | None = None,
    commit_shas: Iterable[str] = (),
    repo: str = "nonagenticai/conveyor",
    runs: Path | None = None,
    changed_files: frozenset[str] | None = None,
    require_evidence: bool = False,
    require_routes: bool = False,
    anchor: bool = False,
) -> list[str]:
    """Every artefact or key the PR body owes the linked issue and does not carry.

    `anchor=True` marks the linked issue as a `work-package` anchor (ADR 0043): an anchor
    object, not a unit delivery issue, whose body carries no story, Gherkin, INVEST or DoD.
    The four delivery artefacts live on the work-package PR body, so the scenarios the PR owes
    evidence for are the PR body's own `@verify` ids.
    """
    issue_ids = contract.scenario_verify_ids(issue_body)
    if anchor and not issue_ids:
        # The anchor body declares no scenarios: the ids are the PR body's own `@verify` tags
        # on its `Acceptance criteria` scenarios, in document order.
        section = _section_text(pr_body, *SCENARIO_SECTIONS)
        if section is not None:
            _, keys = _scenario_section_gaps(section)
            ordered = [
                tag.group(1)
                for tag in contract.VERIFY_TAG_RE.finditer(section)
                if tag.group(1) in keys
            ]
            issue_ids = list(dict.fromkeys(ordered))
    gaps: list[str] = []
    if require_evidence:
        # The DoD's evidence is filled where it can be judged — on the PR body at the head, never
        # on the issue at authoring time (#2472). `scenario_attest.py` proves it was executed.
        gaps.extend(f"`unit_dod_unfilled`: {gap}" for gap in contract.dod_evidence_gaps(pr_body))
    if require_routes:
        gaps.extend(verify_consistency_gaps(issue_body, pr_body))
    if not issue_ids:
        gaps.append("Gherkin `@verify` ids on the linked issue to evidence")
    gaps.extend(story_gaps(pr_body, issue_body))
    gaps.extend(scenario_gaps(pr_body, issue_ids))
    gaps.extend(invest_gaps(pr_body))
    refs = tuple(dict.fromkeys(([head_sha] if head_sha else []) + list(commit_shas)))
    gaps.extend(dod_gaps(pr_body, issue_ids, refs))
    gaps.extend(
        verify_resolution_gaps(
            issue_ids, tree or Path("."), pr_body, repo, runs, changed_files
        )
    )
    return gaps


def pr_scenario_ids(pr_body: str) -> list[str]:
    """The `@verify` ids of a work-package PR's own Gherkin scenarios, in body order."""
    section = _section_text(pr_body, *SCENARIO_SECTIONS)
    if section is None:
        return []
    ids: list[str] = []
    tags = list(contract.VERIFY_TAG_RE.finditer(section))
    for match in contract.SCENARIO_RE.finditer(section):
        key = ""
        for tag in tags:
            if tag.start() > match.start():
                break
            key = tag.group(1)
        if key and key not in ids:
            ids.append(key)
    return ids


def work_package_pr_gaps(
    pr_body: str,
    tree: Path | None = None,
    head_sha: str | None = None,
    commit_shas: Iterable[str] = (),
    repo: str = "nonagenticai/conveyor",
    runs: Path | None = None,
    changed_files: frozenset[str] | None = None,
    require_evidence: bool = False,
) -> list[str]:
    """The four delivery artefacts a work-package PR carries in its own body (design G2).

    A work-package anchor issue is not a `unit` issue: its body carries the hierarchy binding,
    and the story, Gherkin `@verify` scenarios, INVEST Definition of Ready and per-scenario
    Definition of done live on the work-package PR body. The PR's own `@verify` ids are the
    keys the DoD rows and the changed-test binding resolve against.
    """
    gaps: list[str] = []
    if require_evidence:
        gaps.extend(f"`unit_dod_unfilled`: {gap}" for gap in contract.dod_evidence_gaps(pr_body))
    gaps.extend(story_gaps(pr_body, ""))
    section = _section_text(pr_body, *SCENARIO_SECTIONS)
    pr_ids = pr_scenario_ids(pr_body)
    if section is None:
        gaps.append("`Acceptance criteria` section with the work package's Gherkin scenarios")
    else:
        shape_gaps, _keys = _scenario_section_gaps(section)
        gaps.extend(shape_gaps)
        if not pr_ids:
            gaps.append(
                "a Gherkin scenario with a `@verify` tag in the work package's acceptance "
                "criteria"
            )
    gaps.extend(invest_gaps(pr_body))
    refs = tuple(dict.fromkeys(([head_sha] if head_sha else []) + list(commit_shas)))
    gaps.extend(dod_gaps(pr_body, pr_ids, refs))
    gaps.extend(
        verify_resolution_gaps(
            pr_ids, tree or Path("."), pr_body, repo, runs, changed_files
        )
    )
    return gaps


def _parse_utc(value: Any) -> dt.datetime | None:
    """Parse an ISO-8601 instant (Z or offset) to UTC; None when absent or malformed."""
    if not isinstance(value, str) or not value.strip():
        return None
    text = value.strip()
    if text.endswith(("Z", "z")):
        text = text[:-1] + "+00:00"
    try:
        parsed = dt.datetime.fromisoformat(text)
    except ValueError:
        return None
    if parsed.tzinfo is None:
        parsed = parsed.replace(tzinfo=dt.timezone.utc)
    return parsed.astimezone(dt.timezone.utc)


def load_pr_file(path: Path) -> dict:
    """Read one PR fixture JSON object (number, head_ref, created_at, labels, body, state)."""
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise ValueError(str(error)) from error
    if not isinstance(data, dict):
        raise ValueError("PR file must be a JSON object")
    return data


def load_prs_file(path: Path) -> list[dict]:
    """Read a JSON array of PR objects (the open PR list) for duplicate-WP detection."""
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise ValueError(str(error)) from error
    if not isinstance(data, list):
        raise ValueError("PRs file must be a JSON array")
    return [row for row in data if isinstance(row, dict)]


def _pr_from_event() -> dict | None:
    """The pull_request object of the Actions event payload, when running in CI."""
    event_path = os.environ.get("GITHUB_EVENT_PATH", "").strip()
    if not event_path:
        return None
    try:
        payload = json.loads(Path(event_path).read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return None
    pr = payload.get("pull_request") if isinstance(payload, dict) else None
    if not isinstance(pr, dict):
        return None
    head = pr.get("head")
    labels = [
        label.get("name") if isinstance(label, dict) else label
        for label in (pr.get("labels") or [])
    ]
    return {
        "number": pr.get("number"),
        "head_ref": head.get("ref") if isinstance(head, dict) else pr.get("head_ref"),
        "created_at": pr.get("created_at"),
        "labels": [label for label in labels if isinstance(label, str)],
        "body": pr.get("body") or "",
        "state": pr.get("state"),
        "merged_at": pr.get("merged_at"),
    }


def _resolve_pr(args: argparse.Namespace, pr_body: str) -> tuple[dict, bool]:
    """The PR metadata dict and whether it came from the Actions event payload."""
    from_event = False
    if args.pr_file:
        row = load_pr_file(Path(args.pr_file))
    else:
        event_pr = _pr_from_event()
        from_event = event_pr is not None
        row = event_pr if event_pr is not None else {}
    row = dict(row)
    if args.pr_number is not None:
        row["number"] = args.pr_number
    if args.pr_ref:
        row["head_ref"] = args.pr_ref
    if args.pr_created:
        row["created_at"] = args.pr_created
    row.setdefault("labels", [])
    row["body"] = pr_body
    return row, from_event


def _fetch_open_prs(repo: str, query: str = "state=open") -> list[dict] | None:
    """The repository's PRs for a query, the open ones by default (number, head_ref, body, labels,
    state) via gh, or None."""
    command = [
        "gh",
        "api",
        "--paginate",
        f"repos/{repo}/pulls?{query}&per_page=100",
        "--jq",
        ".[] | {number, head_ref: .head.ref, head_repo: .head.repo.full_name, base_ref: .base.ref, title, body, labels: [.labels[].name], "
        "state: .state, created_at: .created_at, merged_at: .merged_at}",
    ]
    try:
        result = subprocess.run(
            command, capture_output=True, text=True, timeout=60, check=False
        )
    except (OSError, subprocess.SubprocessError):
        return None
    if result.returncode != 0:
        return None
    rows: list[dict] = []
    decoder = json.JSONDecoder()
    text = result.stdout.strip()
    position = 0
    while position < len(text):
        while position < len(text) and text[position].isspace():
            position += 1
        if position >= len(text):
            break
        try:
            obj, position = decoder.raw_decode(text, position)
        except json.JSONDecodeError:
            return None
        if isinstance(obj, list):
            rows.extend(row for row in obj if isinstance(row, dict))
        elif isinstance(obj, dict):
            rows.append(obj)
    return rows


def _bundle_inputs(args: argparse.Namespace, work: Path) -> contract_bundle.Bundle:
    """Point every file argument at the bundle's facts, so no later step needs `gh` (#4588)."""
    bundle = contract_bundle.Bundle.load(args.bundle, args.repo)
    pull = bundle.need("pull_request", kind=dict)
    body = pull.get("body") or ""

    def write(name: str, text: str) -> str:
        path = work / name
        path.write_text(text, encoding="utf-8")
        return str(path)

    args.pr_body = write("pr.md", body)
    args.pr_file = write("pr.json", json.dumps(bundle.pr_row(pull, "pull_request")))
    args.changed_files = write("changed.txt", "\n".join(bundle.counted("changed_files")))
    args.commit_shas = write("commits.txt", "\n".join(bundle.counted("commits")))
    args.head_sha = bundle.need("pull_request", "head", "sha")
    args.head_ref = bundle.need("pull_request", "head", "ref")
    args.base_ref = bundle.need("pull_request", "base", "ref")
    linked = linked_issue(body)
    if linked is None:
        args.issue_body = args.pr_body
        return bundle
    issue = bundle.issue(linked)
    args.issue_number = linked
    args.issue_created = issue["createdAt"][:10]
    args.issue_body = write("issue.md", issue["body"])
    args.issue_labels = write("labels.json", json.dumps(contract_bundle.label_names(issue["labels"])))
    runs = {}
    for citation in RECORDED_RUN_RE.findall(body):
        match = RUN_ID_RE.search(citation)
        if match:
            runs[match.group(1)] = bundle.need("runs", match.group(1))
    args.runs = write("runs.json", json.dumps(runs))
    others = [bundle.pr_row(row, "open_pull_requests") for row in bundle.objects("open_pull_requests")]
    try:
        every_issue = _judges_every_issue(bundle.need("pull_request", "created_at"))
    except ValueError as error:
        raise contract_bundle.MissingFact(f"`pull_request.created_at`: {error}") from error
    enriched = _enrich_pr_wp_labels(
        args.repo, others, every_issue=every_issue, labels_of=bundle.issue_labels
    )
    args.prs = write("prs.json", json.dumps(enriched))
    return bundle


def _pr_row(pull: dict) -> dict:
    """The pull request in the shape `--pr-file` and `_fetch_open_prs` use."""
    return {
        "number": pull["number"],
        "head_ref": pull["head"]["ref"],
        "created_at": pull["created_at"],
        "labels": [label["name"] for label in pull["labels"]],
        "body": pull.get("body") or "",
        "state": pull["state"],
        "merged_at": pull.get("merged_at"),
    }


def _judges_every_issue(created_at: str | None) -> bool:
    """Whether a PR created then is judged on every issue it closes; a PR not opened yet is."""
    return created_at is None or pr_facts.when(created_at) >= pr_facts.EVERY_ISSUE_SINCE


def _enrich_pr_wp_labels(
    repo: str, prs: list[dict], *, every_issue: bool = False, labels_of=None
) -> list[dict]:
    """Attach each open PR's linked-issue `wp:` labels so duplicate detection sees its WP.

    A legacy `issue/<anchor>-<slug>` PR carries its work-package identity on the anchor issue
    (ADR 0043), so the open-PR list is enriched from the labels of the first issue each PR
    closes. `every_issue` reads all of them: a PR from before the start is not refused for it.
    `labels_of` answers from a bundle instead of `gh` and raises on an issue it does not carry.
    """
    cache: dict[int, list[str]] = {}
    enriched: list[dict] = []
    for pr in prs:
        row = dict(pr)
        if not lineage._wp_ids_of_pr(row):  # noqa: SLF001 — shared pure matcher
            linked_issues = closed_numbers(str(row.get("body") or ""), repo)
            for linked in linked_issues if every_issue else linked_issues[:1]:
                if linked not in cache and labels_of is not None:
                    cache[linked] = labels_of(linked)
                if linked not in cache:
                    labels: list[str] = []
                    try:
                        result = subprocess.run(
                            [
                                "gh", "api", f"repos/{repo}/issues/{linked}",
                                "--jq", "[.labels[].name]",
                            ],
                            capture_output=True, text=True, timeout=30, check=False,
                        )
                        parsed = json.loads(result.stdout) if result.returncode == 0 else []
                        if isinstance(parsed, list):
                            labels = [str(name) for name in parsed if isinstance(name, str)]
                    except (OSError, subprocess.SubprocessError, json.JSONDecodeError):
                        labels = []
                    cache[linked] = labels
                existing = contract.normalize_labels(row.get("labels"))
                for name in cache[linked]:
                    if name.startswith(contract.WP_LABEL_PREFIX) and name not in existing:
                        existing.append(name)
                row["labels"] = existing
        enriched.append(row)
    return enriched


ISSUE_HEADING_RE = re.compile(r"^##\s+(?:issue\s+)?#(\d+)\b", re.IGNORECASE)
HEADING2_RE = re.compile(r"^##?\s")
FENCE_RE = re.compile(r"^ {0,3}(?:`{3,}|~{3,})")


def issue_part(pr_body: str, number: int) -> str | None:
    """The `## #<number>…` part of a body that closes several issues, to the next `##` heading."""
    part: list[str] | None = None
    fenced = False
    for line in pr_body.splitlines():
        if FENCE_RE.match(line):
            fenced = not fenced
        elif not fenced and HEADING2_RE.match(line):
            if part is not None:
                break
            match = ISSUE_HEADING_RE.match(line)
            if match and int(match.group(1)) == number:
                part = []
                continue
        if part is not None:
            part.append(line)
    return None if part is None else "\n".join(part)


def nested_task_gaps(issue: dict, part: str, args: argparse.Namespace, changed: frozenset[str]) -> list[str]:
    """What the PR owes a task issue closed beside its anchor (ADR 0043).

    The four artefacts belong to the work package, so the task owes only what it declares itself:
    a scenario and evidence for each `@verify` id in its own body.
    """
    ids = contract.scenario_verify_ids(issue.get("body") or "")
    if not ids:
        return []
    shas = Path(args.commit_shas).read_text(encoding="utf-8").split()
    return (
        scenario_gaps(part, ids)
        + dod_gaps(part, ids, tuple(shas))
        + verify_resolution_gaps(
            ids, Path(args.tree), part, args.repo, Path(args.runs) if args.runs else None, changed
        )
    )


def package_anchors(repo: str) -> dict[str, list[dict]]:
    """Every anchor issue by the work package it carries: number, state and body."""
    found: dict[str, list[dict]] = {}
    for row in pr_facts.gh_rows(
            "the package anchors", f"repos/{repo}/issues?labels={contract.WORK_PACKAGE_LABEL}&state=all&per_page=100",
            "--jq", ".[] | select(.pull_request == null) | {number, state, body, labels: [.labels[].name]} | tojson"):
        for wp_id in contract.wp_label_ids(row["labels"]):
            found.setdefault(wp_id.lower(), []).append(row)
    return found


def tranche_closing(repo: str, tranche: str) -> dict[int, tuple[int, bool]]:
    """Every issue the work of a tranche closes: the pull request that names it, and whether it is open.

    GitHub closes an issue only from a pull request into the default branch, so the closing words of a
    project PR do nothing until the tranche PR repeats them. The anchors of the listed packages count too.
    Raises `pr_facts.Unreadable` when GitHub does not answer.
    """
    def landed(base: str) -> list[dict]:
        rows = _fetch_open_prs(repo, f"state=closed&base={base}")
        if rows is None:
            raise pr_facts.Unreadable(f"the pull requests into {base} cannot be read")
        return [row for row in rows if row["merged_at"] and not row["head_ref"].startswith("sync/")]

    named: dict[int, int] = {}
    packages: dict[str, int] = {}
    into = landed(tranche)
    for project in sorted({row["head_ref"] for row in into if row["head_ref"].startswith("project/")}):
        into += landed(project)
    for row in into:
        for number in closed_numbers(f"{row['body'] or ''}\n\n{row['title'] or ''}", repo):
            named.setdefault(number, row["number"])
        if row["head_ref"].startswith("project/"):
            packages.update({entry["id"]: row["number"] for entry in lineage.package_list(row["body"])[0]})
    known = package_anchors(repo) if packages else {}
    states = {}
    for wp_id, by in packages.items():
        for anchor in known.get(wp_id, []):
            named.setdefault(anchor["number"], by)
            states[anchor["number"]] = anchor["state"]
    return {
        number: (by, (states.get(number) or pr_facts.gh_object(f"issue #{number}", f"repos/{repo}/issues/{number}")["state"]) == "open")
        for number, by in named.items()}


def _mark_repairs(repo: str, prs: list[dict]) -> None:
    """Mark the open pull requests that are urgent repairs. One whose issue cannot be read is not marked."""
    for row in prs:
        named = pr_route.ISSUE_HEAD_RE.match(row["head_ref"])
        if row["state"] != "open" or named is None or pr_route.urgent_reason(row.get("body")) is None:
            continue
        with contextlib.suppress(pr_facts.Unreadable):
            issue = pr_facts.gh_object(f"issue #{named[1]}", f"repos/{repo}/issues/{named[1]}")
            row["urgent"] = pr_route.urgent_repair(row["head_ref"], row["base_ref"], row["body"], issue["body"]) is not None


def _judge(args: argparse.Namespace, work: Path) -> int:
    """The PR's own rules once, then every issue it closes. All must pass."""
    facts = pr_facts.load(args.facts)
    pull, issues, elsewhere = (
        facts["pull_request"], facts["closing_issues"], facts["closing_elsewhere"]
    )
    body, head_ref, base_ref = pull.get("body") or "", pull["head"]["ref"], pull["base"]["ref"]
    changed = frozenset(facts["changed_files"])
    args.repo = facts["repo"]

    def write(name: str, text: str) -> str:
        path = work / name
        path.write_text(text, encoding="utf-8")
        return str(path)

    record, record_error = load_branch_record(args.record)
    every_issue = _judges_every_issue(pull.get("created_at"))
    # A batch is exempt from `docs_only_pr` because it lands several units, not because of its name.
    exempt = head_ref.startswith(("project/", "tranche/")) or branch_model.is_sync(head_ref, base_ref) or (
        is_batch_branch(head_ref) and (len(issues) > 1 or not every_issue)
    )
    pr_gaps = ([] if exempt else docs_only_pr_gaps(changed, None)) + branch_target_gaps(
        body, head_ref, base_ref, record=record,
        record_source=args.record or DEFAULT_RECORD_SOURCE, record_error=record_error,
        created_at=pull.get("created_at"),
    )
    pr_gaps += [
        f"`closes_other_repository`: {name} cannot be judged here; link it without a closing keyword"
        for name in (elsewhere if every_issue else ())
    ]
    below: dict[int, tuple[int, bool]] = {}
    if head_ref.startswith("tranche/"):
        try:
            below = tranche_closing(args.repo, head_ref)
        except pr_facts.Unreadable as error:
            pr_gaps.append(f"`tranche_issues_unreadable`: {error}")
        left = sorted({number for number, (_, is_open) in below.items() if is_open} - {row["number"] for row in issues})
        if left:
            pr_gaps.append(
                "`tranche_issue_left_open`: GitHub closes an issue only from a PR into main, so these would stay open after "
                "the merge. Add to the body: " + ", ".join(f"Closes #{number}" for number in left))
    if not issues:
        if pr_gaps:
            print(f"not carried — missing: {'; '.join(pr_gaps)}")
            return 1
        print("the PR closes no issue; the branch target and roll-up rules pass")
        return 0

    urgent = pr_route.urgent_fix(facts)[0]

    def listed_work(ref: str, base: str, text: str | None, source: str | None) -> list[int] | None:
        """The issues of the one-time list entry that a branch of this repository brings."""
        entry = pr_route.on_list(ref, base, text) if source == facts["repo"] else None
        return entry and entry["issues"]

    listed_ref = listed_work(head_ref, base_ref, body, (pull["head"]["repo"] or {}).get("full_name"))
    args.pr_body = write("pr.md", body)
    args.changed_files = write("changed.txt", "\n".join(sorted(changed)))
    args.commit_shas = write("commits.txt", "\n".join(row["sha"] for row in facts["commits"]))
    args.head_sha = pull["head"]["sha"]
    args.pr_file = write("pr.json", json.dumps({
        **_pr_row(pull),
        "urgent": urgent,
        "listed": listed_ref,
        "closes": [row["number"] for row in issues],
        "closes_open": [row["number"] for row in issues if row.get("state") == "open"],
    }))
    others = _fetch_open_prs(args.repo)
    if others is not None and base_ref.startswith("project/"):
        # A package that already reached the project branch is not delivered twice (#4626).
        landed = _fetch_open_prs(args.repo, f"state=closed&base={base_ref}")
        others = None if landed is None else others + [row for row in landed if row.get("merged_at")]
    if others is None:
        pr_gaps.append("`work_package_pr_list_unreadable`: the PR list is unreadable")
    else:
        _mark_repairs(args.repo, others)
        for row in others:
            row["listed"] = listed_work(row["head_ref"], row["base_ref"], row["body"], row.get("head_repo"))
            if listed_ref and row["listed"] == listed_ref and row["number"] != pull["number"] and row["state"] == "open":
                pr_gaps.append(f"`duplicate_work_package_pr`: PR #{row['number']} ({row['head_ref']}) already brings this work of the "
                               "one-time list; put this work on its branch")
        enriched = _enrich_pr_wp_labels(args.repo, others, every_issue=every_issue)
        args.prs = write("prs.json", json.dumps(enriched))

    labels = {row["number"]: [label["name"] for label in row["labels"]] for row in issues}
    anchors = {
        wp_id: number
        for number, names in labels.items()
        if contract.WORK_PACKAGE_LABEL in names
        for wp_id in contract.wp_label_ids(names)
    }
    report: list[str] = []
    refused: list[str] = []
    worst = 0
    for row in issues:
        number, names = row["number"], labels[row["number"]]
        part = issue_part(body, number)
        anchor = next((anchors[wp] for wp in contract.wp_label_ids(names) if wp in anchors), None)
        if number in below:
            # Its artefacts and tests were judged in the pull request that brought the work into the tranche.
            code, said = 0, f"judged in PR #{below[number][0]}; the tranche only closes it"
        elif contract.TASK_LABEL in names and anchor is not None:
            # A task lands inside its work package's PR; without the anchor `task_pr_forbidden` holds.
            text = part or issue_part(body, anchor) or body
            gaps = nested_task_gaps(row, text, args, changed)
            code = 1 if gaps else 0
            said = f"not carried — missing: {'; '.join(gaps)}" if gaps else f"a task of anchor #{anchor}"
        else:
            one = copy.copy(args)
            one.urgent = urgent and pr_route.urgent_reason(row.get("body")) == pr_route.urgent_reason(body)
            one.issue_number, one.issue_created = number, row["created_at"][:10]
            one.issue_body = write(f"issue-{number}.md", row.get("body") or "")
            one.issue_labels = write(f"labels-{number}.json", json.dumps(names))
            one.pr_part = None if part is None else write(f"part-{number}.md", part)
            heard = io.StringIO()
            with contextlib.redirect_stdout(heard), contextlib.redirect_stderr(heard):
                code = _check(one)
            said = heard.getvalue().strip()
            if code and part is None and len(issues) > 1:
                said += f"; a body that closes several issues carries each one's artefacts under `## #{number}`"
        if code and not every_issue and row is not issues[0]:
            report.append(f"NOTICE issue #{number} would refuse a PR opened from {pr_facts.EVERY_ISSUE_SINCE:%Y-%m-%d}: {said}")
            continue
        if code:
            refused.append(f"#{number}")
            worst = max(worst, code)
        report.append(f"{'REFUSED' if code else 'ok'} issue #{number}: {said}")
    if pr_gaps:
        print(f"not carried — missing: {'; '.join(pr_gaps)}")
        worst = max(worst, 1)
    if len(issues) == 1 and not pr_gaps:
        print(said)
        return worst
    if refused:
        print(f"pr-contract refuses {', '.join(refused)}, of {len(issues)} issues this PR closes")
    print("\n".join(sorted(report, key=lambda line: line.startswith("ok"))))
    return worst


def lineage_pr_gaps(
    issue_labels: list[str],
    issue_number: int | None,
    pr: dict,
    sequencing_table: dict | None,
    other_prs: list[dict] | None,
) -> list[str]:
    """ADR 0043 work-package identity and task-PR refusal at the PR gate, and one open
    PR per project at a time (ADR 0044).

    The work-package identity is the full id: the anchor issue's `wp:<uuid>` labels and the PR
    body/labels. A `wp/<project-key>-<wp8>-<slug>` head never supplies it, because several work
    packages may share the wp8. The body of such a PR names the work package by its full id, as
    the server requires at acceptance, or it is refused `work_package_id_missing`. A `task` issue
    owning a PR is refused `task_pr_forbidden`; an open sibling PR naming the same work package
    or the same project is refused `duplicate_work_package_pr` through
    `work_package_lineage.multiplicity_gaps`. The project key is read
    from the head branch (`project/<KEY>`, `wp/<KEY>-…`), the linked issue and PR labels, the
    Programme `Project` row and each `wp:<uuid>` work package through the sequencing table.
    """
    gaps: list[str] = []
    labels = contract.normalize_labels(issue_labels)
    wp_ids = contract.wp_label_ids(labels)
    for wp_id in lineage._wp_ids_of_pr(pr):  # noqa: SLF001 — shared pure extractor
        if wp_id not in wp_ids:
            wp_ids.append(wp_id)
    head = sequencing_rules.branch_work_package(str(pr.get("head_ref") or ""), sequencing_table)
    named = [value.lower() for value in lineage.named_work_packages(str(pr.get("body") or ""))]
    branch = lineage.parse_branch(str(pr.get("head_ref") or ""))
    fitting = (
        [wp_id for wp_id in wp_ids if branch and not lineage.branch_contradicts(branch, wp_id)]
        if head
        else []
    )
    if head is not None and not any(wp_id.lower() in named for wp_id in fitting):
        listed = ", ".join(
            f"wp:{wp_id}" for wp_id in (fitting or head.get("candidates") or [])
        )
        gaps.append(
            f"`work_package_id_missing`: head {pr.get('head_ref')} carries only the short form "
            "of a work-package id, which several work packages may share, and the PR body names "
            "none that fits — put the full `wp:<uuid>` in its Programme `Work package` row"
            + (f" (known: {listed})" if listed else "")
        )
    if contract.TASK_LABEL in labels:
        target = f"wp:{wp_ids[0]}" if wp_ids else "its work package"
        gaps.append(
            f"`task_pr_forbidden`: issue #{issue_number} is a task; it may not own a PR/branch "
            f"— commit it on the project PR for {target}"
        )
    project_keys: list[str] = []
    for key in lineage.project_keys_of_labels(labels, sequencing_table):
        if key not in project_keys:
            project_keys.append(key)
    for wp_id in wp_ids:
        key = lineage.project_key_of_wp(wp_id, sequencing_table)
        if key and key not in project_keys:
            project_keys.append(key)
    for key in lineage.pr_project_keys(pr, sequencing_table):
        if key not in project_keys:
            project_keys.append(key)
    if other_prs is not None and (wp_ids or project_keys):
        pr_ident = dict(pr)
        ident_labels = list(contract.normalize_labels(pr.get("labels")))
        for wp_id in wp_ids:
            name = f"wp:{wp_id}"
            if name not in ident_labels:
                ident_labels.append(name)
        pr_ident["labels"] = ident_labels
        if wp_ids:
            for wp_id in wp_ids:
                for gap in lineage.multiplicity_gaps(
                    {"wp_id": wp_id, "project_keys": project_keys},
                    pr_ident,
                    (),
                    other_prs,
                    record=sequencing_table,
                ):
                    gaps.append(f"`{gap.code}`: {gap.message}")
        else:
            for gap in lineage.multiplicity_gaps(
                {"project_keys": project_keys},
                pr_ident,
                (),
                other_prs,
                record=sequencing_table,
            ):
                gaps.append(f"`{gap.code}`: {gap.message}")
    return list(dict.fromkeys(gaps))


# Owner directive 2026-12-28: a docs-only PR is refused early (the PreToolUse hook
# `.claude/hooks/block-docs-only-pr.py` refuses it before CI runner time is spent) and its docs
# fold into the PR of the project's code change or an open batch PR. This is the CI-side
# backstop: a docs-only PR that slips past the hook is refused `docs_only_pr` here. The
# predicate is the hook's — documentation-only is `docs/**`, any `*.md`/`*.txt`, or a `README`
# file, and never a path under a code prefix or a `Cargo.*`/`Dockerfile` file.
DOCS_ONLY_CODE_PREFIXES = (
    "crates/",
    "apps/",
    "scripts/",
    ".github/",
    ".claude/",
    "seed/",
    "migrations/",
)


def is_docs_only_path(path: str) -> bool:
    """True when one changed path is documentation-only."""
    clean = path.strip()
    while clean.startswith("./"):
        clean = clean[2:]
    if not clean:
        return False
    if clean.startswith(DOCS_ONLY_CODE_PREFIXES):
        return False
    base = clean.rsplit("/", 1)[-1]
    if base.startswith("Cargo.") or base == "Dockerfile" or base.startswith("Dockerfile."):
        return False
    return (
        clean.startswith("docs/")
        or base.endswith(".md")
        or base.endswith(".txt")
        or base == "README"
        or base.startswith("README.")
    )


def is_batch_branch(ref: str | None) -> bool:
    """A batch or roll-up head branch: `batch` in the name, or a `project/`/`tranche/` head."""
    if not ref:
        return False
    name = ref.strip()
    if name.startswith("refs/heads/"):
        name = name[len("refs/heads/") :]
    if ":" in name:  # `--head owner:branch`
        name = name.split(":", 1)[1]
    if "/" in name and name.split("/", 1)[0] in ("origin", "upstream"):
        name = name.split("/", 1)[1]
    low = name.lower()
    return "batch" in low or low.startswith("project/") or low.startswith("tranche/")


def docs_only_pr_gaps(
    changed_files: frozenset[str] | None, head_ref: str | None
) -> list[str]:
    """`docs_only_pr`: every changed path is documentation and the head is no batch/roll-up.

    No changed-file list (or an empty one) says nothing: no gap. A head branch containing
    `batch` or starting `project/` / `tranche/` is exempt, and a diff touching any code path
    is not docs-only. Mirrors `.claude/hooks/block-docs-only-pr.py`.
    """
    if not changed_files or is_batch_branch(head_ref):
        return []
    if not all(is_docs_only_path(path) for path in changed_files):
        return []
    sample = ", ".join(sorted(changed_files)[:5])
    return [
        "`docs_only_pr`: every changed path is documentation"
        f" ({sample}); docs-only PRs are refused — fold the docs into the PR of the project's"
        " code change or into an open batch PR. The ci-manager will close docs-only PRs on"
        " sight"
    ]


def _pr_head_ref(args: argparse.Namespace) -> str | None:
    """The PR's head branch ref for the docs-only exemption (`--head-ref`/`--pr-ref`/pr-file).

    Falls back to the tree's checked-out branch when the caller supplied no ref (the local
    `pr_body_check.sh` wrapper checks out the PR head); a detached HEAD names no branch.
    """
    if args.head_ref:
        return args.head_ref
    if args.pr_ref:
        return args.pr_ref
    if args.pr_file:
        try:
            row = load_pr_file(Path(args.pr_file))
        except ValueError:
            return None
        value = row.get("head_ref")
        if isinstance(value, str):
            return value
    try:
        out = subprocess.run(
            ["git", "-C", str(args.tree), "rev-parse", "--abbrev-ref", "HEAD"],
            capture_output=True,
            text=True,
            timeout=10,
            check=False,
        )
    except (OSError, subprocess.SubprocessError):
        return None
    if out.returncode != 0:
        return None
    name = out.stdout.strip()
    return name if name and name != "HEAD" else None


def changed_files_from_git(tree: Path) -> frozenset[str] | None:
    """The files this branch changes against `origin/main`, or None when git cannot say.

    The CI job passes the pull request's own file list (`--changed-files`); this is the local
    half, so a session's gate run means what CI will mean. A fixture tree is not a repository
    and a shallow CI checkout has no merge base: both return None, and the caller reports that
    the whole-tree rule applies.
    """
    try:
        base = subprocess.run(
            ["git", "-C", str(tree), "merge-base", "origin/main", "HEAD"],
            capture_output=True,
            text=True,
            timeout=30,
            check=False,
        )
        if base.returncode != 0 or not base.stdout.strip():
            return None
        diff = subprocess.run(
            ["git", "-C", str(tree), "diff", "--name-only", f"{base.stdout.strip()}..HEAD"],
            capture_output=True,
            text=True,
            timeout=60,
            check=False,
        )
    except (OSError, subprocess.SubprocessError):
        return None
    if diff.returncode != 0:
        return None
    return frozenset(line.strip() for line in diff.stdout.splitlines() if line.strip())


# The arguments the facts file or a bundle replaces: passing one beside it would make the source ambiguous.
FACT_ARGUMENTS = (
    "pr-body", "issue-body", "issue-number", "issue-created", "issue-labels", "changed-files",
    "head-sha", "commit-shas", "runs", "head-ref", "base-ref", "pr-file", "pr-created",
    "pr-number", "pr-ref", "prs",
)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--pr-body", metavar="PATH", help="file holding the pull request body"
    )
    parser.add_argument(
        "--issue-body", metavar="PATH", help="file holding the linked issue body"
    )
    parser.add_argument(
        "--bundle",
        metavar="FILE",
        help="one contract-bundle/v1 JSON file with every issue and PR fact; replaces the "
        "per-fact arguments and calls no `gh` (contract_bundle.py)",
    )
    parser.add_argument(
        "--facts",
        metavar="FILE",
        help="one pr-facts/v1 JSON file of live facts (pr_facts.py); judges every issue the pull "
        "request closes and replaces the per-fact arguments",
    )
    parser.set_defaults(pr_part=None)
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
        "--changed-files",
        metavar="PATH",
        help="a file of the paths the pull request adds or modifies, one per line; a scenario's "
        "tagged test must be one of them unless the body cites a successful recorded run "
        "(#2054). Derived from git when absent and possible",
    )
    parser.add_argument(
        "--head-sha",
        metavar="SHA",
        help="the PR head SHA the Definition-of-done evidence must name",
    )
    parser.add_argument(
        "--commit-shas",
        metavar="PATH",
        help="a file of PR commit SHAs (one per line); a DoD row may name any of them, "
        "so a later push does not invalidate evidence produced at an earlier commit",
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
    parser.add_argument(
        "--tranche-table",
        metavar="PATH",
        help="rendered programme snapshot for the Programme Tranche check "
        f"(default {DEFAULT_TRANCHE_SOURCE})",
    )
    parser.add_argument(
        "--issue-labels",
        metavar="PATH",
        help="the linked issue's labels (JSON array or one per line) for the sequencing check",
    )
    parser.add_argument(
        "--sequencing-table",
        metavar="PATH",
        help="sequencing record (snapshot dir or combined JSON) for the active-tranche check "
        f"(default {DEFAULT_SEQUENCING_SOURCE})",
    )
    parser.add_argument(
        "--head-ref",
        metavar="REF",
        help="the PR's head branch (ADR 0044 hierarchy target: wp/ -> project/<KEY>, "
        "project/<KEY> or tranche/<n>-<slug> -> roll-up, issue/<n>-<slug> -> main)",
    )
    parser.add_argument(
        "--base-ref",
        metavar="REF",
        help="the PR's base branch (baseRefName); with --head-ref enables the hierarchy target "
        "and roll-up check",
    )
    parser.add_argument(
        "--record",
        metavar="PATH",
        help="programme record for the hierarchy check (snapshot dir or combined JSON; "
        f"default {DEFAULT_RECORD_SOURCE})",
    )
    parser.add_argument(
        "--pr-file",
        metavar="PATH",
        help="PR fixture JSON (number, head_ref, created_at, labels, body, state) for the "
        "work-package lineage gate; in CI the pull_request webhook payload is read instead",
    )
    parser.add_argument(
        "--pr-created",
        metavar="ISO",
        help="the PR creation timestamp (defaults to the PR file / Actions event payload); "
        "a PR created before 2026-12-27T00:00:00Z is grandfathered",
    )
    parser.add_argument("--pr-number", type=int, help="the pull request number")
    parser.add_argument("--pr-ref", metavar="REF", help="the pull request head branch ref")
    parser.add_argument(
        "--prs",
        metavar="PATH",
        help="JSON array of the repository's open PRs (number, head_ref, labels, body, state) "
        "for duplicate work-package PR detection; in CI the live open PR list is read instead",
    )
    args = parser.parse_args(argv)
    route = "bundle" if args.bundle is not None else "facts" if args.facts is not None else None
    if args.bundle is not None and args.facts is not None:
        parser.error("pass --bundle or --facts, not both")
    if route is None:
        if args.pr_body is None or args.issue_body is None:
            parser.error("--pr-body and --issue-body are required without --bundle or --facts")
        return _check(args)
    supplied = [name for name in FACT_ARGUMENTS if getattr(args, name.replace("-", "_")) is not None]
    if supplied:
        parser.error(f"--{route} carries --{', --'.join(supplied)}; do not pass both")
    try:
        with tempfile.TemporaryDirectory(prefix="pr-contract.") as work:
            if route == "bundle":
                return _check(args, _bundle_inputs(args, Path(work)))
            return _judge(args, Path(work))
    except contract_bundle.MissingFact as error:
        print(f"pr-contract: bundle refused: {error}", file=sys.stderr)
        return 2
    except (pr_facts.Unreadable, KeyError, TypeError) as error:
        if route == "bundle":
            raise
        print(f"pr-contract: unreadable facts: {type(error).__name__}: {error}", file=sys.stderr)
        return 2


def _check(args: argparse.Namespace, bundle: contract_bundle.Bundle | None = None) -> int:
    """The verdict over one issue; `bundle` answers what would otherwise be a `gh` call."""
    try:
        pr_body = Path(args.pr_body).read_text(encoding="utf-8")
        # With several closed issues, the artefacts are read in the issue's own part of the body.
        pr_part = Path(args.pr_part).read_text(encoding="utf-8") if args.pr_part else pr_body
        issue_body = Path(args.issue_body).read_text(encoding="utf-8")
        commit_shas = (
            tuple(
                line.strip()
                for line in Path(args.commit_shas).read_text(encoding="utf-8").splitlines()
                if line.strip() and not line.lstrip().startswith("#")
            )
            if args.commit_shas
            else ()
        )
    except (OSError, UnicodeDecodeError) as error:
        print(f"pr-contract: {error}", file=sys.stderr)
        return 2

    try:
        since = dt.date.fromisoformat(args.since)
        created = dt.date.fromisoformat(args.issue_created) if args.issue_created else None
    except ValueError as error:
        print(f"pr-contract: {error}", file=sys.stderr)
        return 2

    changed_files: frozenset[str] | None
    if args.changed_files:
        try:
            changed_files = frozenset(
                line.strip()
                for line in Path(args.changed_files).read_text(encoding="utf-8").splitlines()
                if line.strip() and not line.lstrip().startswith("#")
            )
        except (OSError, UnicodeDecodeError) as error:
            print(f"pr-contract: {error}", file=sys.stderr)
            return 2
    else:
        changed_files = changed_files_from_git(Path(args.tree))
        if changed_files is None:
            print(
                "pr-contract: changed-file scope unavailable (no --changed-files and no git "
                "merge base); the whole-tree binding rule applies",
                file=sys.stderr,
            )

    # ADR 0044 hierarchy target: with the PR's head and base refs supplied, a work-package PR
    # must target project/<KEY> and a project/tranche roll-up PR is judged by
    # branch_model.rollup_verdict (a roll-up PR carries no `Closes #N`).
    branch_gaps: list[str] = []
    if args.head_ref and args.base_ref:
        try:
            created_at = _resolve_pr(args, pr_body)[0].get("created_at")
        except ValueError:
            created_at = None  # `--pr-file` is refused below; without a date a package PR is refused here
        record, record_error = load_branch_record(args.record)
        branch_gaps = branch_target_gaps(
            pr_body,
            args.head_ref,
            args.base_ref,
            record=record,
            record_source=args.record or DEFAULT_RECORD_SOURCE,
            record_error=record_error,
            created_at=created_at,
        )

    # Owner directive 2026-12-28: a docs-only PR is refused before any issue check, whether or
    # not it carries a `Closes #N` (a docs-only PR often names none).
    # `_judge` has already judged the PR's own rules; they are not repeated per issue.
    docs_only_gaps = [] if args.facts else docs_only_pr_gaps(changed_files, _pr_head_ref(args))

    linked = linked_issue(pr_body)
    named = {linked, *closed_numbers(pr_body, args.repo)}
    if (
        args.issue_number is not None
        and linked is not None
        and not args.facts
        and args.issue_number not in named
    ):
        print(
            "not carried — missing: the PR body closes "
            f"#{linked}, not #{args.issue_number}"
        )
        return 1
    number = args.issue_number if args.issue_number is not None else linked
    if number is None:
        early_gaps = docs_only_gaps + branch_gaps
        if early_gaps:
            print(f"not carried — missing: {'; '.join(early_gaps)}")
            return 1
        if args.head_ref and args.base_ref:
            print(
                "the PR carries no `Closes #N`; the hierarchy target and roll-up contract pass"
            )
            return 0
        print("the PR names no `Closes #N`: the PR contract covers unit work; not applicable")
        return 0
    if created is None:
        print("pr-contract: --issue-created is required when the PR names an issue", file=sys.stderr)
        return 2
    issue = f"issue #{number}"
    if created < since:
        early_gaps = docs_only_gaps + branch_gaps
        if early_gaps:
            print(f"not carried — missing: {'; '.join(early_gaps)}")
            return 1
        print(
            f"{issue} was created {created.isoformat()}, before the PR contract "
            f"({since.isoformat()}); skipped"
        )
        return 0
    issue_labels: list[str] = []
    if args.issue_labels:
        try:
            issue_labels = load_issue_labels(Path(args.issue_labels))
        except ValueError as error:
            print(f"pr-contract: --issue-labels: {error}", file=sys.stderr)
            return 2
    # ADR 0043: a `work-package` anchor issue is an anchor object, not a unit delivery issue —
    # its body carries no story, Gherkin, INVEST or DoD (the four delivery artefacts live on the
    # work-package PR body), so the issue-body DoR gate does not apply to it. The PR-side
    # contract below (story, the PR body's Gherkin ids, INVEST, per-scenario DoD evidence and
    # the verify bindings) and the work-package lineage verdict do.
    issue_label_names = contract.normalize_labels(issue_labels)
    is_anchor = contract.WORK_PACKAGE_LABEL in issue_label_names
    try:
        pr_meta, pr_from_event = _resolve_pr(args, pr_body)
        other_prs: list[dict] | None = (
            load_prs_file(Path(args.prs)) if args.prs else None
        )
    except ValueError as error:
        print(f"pr-contract: {error}", file=sys.stderr)
        return 2
    pr_created = _parse_utc(pr_meta.get("created_at"))
    if pr_created is not None:
        lineage_enforced = pr_created >= lineage.EFFECTIVE_SINCE_DT
    else:
        # The 289 anchors were created 2026-12-26 (before LINEAGE_SINCE) but are the ADR 0043
        # structure, not legacy units: a PR closing an anchor is a work-package PR.
        lineage_enforced = created >= LINEAGE_SINCE or is_anchor
    open_prs_error = ""
    if other_prs is None and pr_from_event:
        fetched = _fetch_open_prs(args.repo)
        if fetched is None:
            open_prs_error = (
                "the open PR list is unreadable; cannot check for a second PR for the "
                "work package"
            )
        else:
            other_prs = _enrich_pr_wp_labels(args.repo, fetched)
    sequencing_table: dict | None = None
    sequencing_error: str | None = None
    sequencing_source: str | None = None
    sequencing_gaps: list[str] = []
    if created >= SEQUENCING_SINCE or lineage_enforced or is_anchor:
        sequencing_source = args.sequencing_table or DEFAULT_SEQUENCING_SOURCE
        sequencing_path = Path(sequencing_source)
        if not sequencing_path.is_absolute() and not args.sequencing_table:
            sequencing_path = ROOT / DEFAULT_SEQUENCING_SOURCE
        sequencing_table, sequencing_error = sequencing_rules.load_sequencing_table(
            sequencing_path
        )
    urgent = getattr(args, "urgent", False)
    if created >= SEQUENCING_SINCE or is_anchor:
        sequencing_gaps = [
            f"`unit_unsequenced`: {gap}"
            for gap in contract.sequencing_gaps(
                issue_body,
                issue_labels,
                sequencing_table,
                issue_number=number,
                sequencing_source=None if sequencing_table is not None else sequencing_source,
                sequencing_error=sequencing_error if sequencing_table is None else None,
            )
        ]
        if sequencing_gaps and urgent and sequencing_table is not None:
            # Something broken on live does not wait for its tranche; its package must still be approved.
            sequencing_gaps = [
                f"`unit_unsequenced`: {gap}" for gap in contract.repair_gaps(issue_labels, sequencing_table)
            ]
    lineage_gaps_list: list[str] = []
    if lineage_enforced:
        if open_prs_error:
            lineage_gaps_list.append(f"`work_package_pr_list_unreadable`: {open_prs_error}")
        lineage_gaps_list.extend(
            lineage_pr_gaps(
                issue_labels, number, pr_meta, sequencing_table, other_prs
            )
        )
    # The Definition of Ready is read at the PR, not only at the claim (#2472): a unit edited into
    # shape for the PR is ready; one claimed while unready cannot land. Forward-only on its own
    # date, so a lane in flight when the rule lands is never reddened by it.
    dor_gaps: list[str] = []
    if created >= DOR_GATE_SINCE and not is_anchor:
        produced_state = (
            (bundle.issue_state if bundle else _issue_state_lookup(args.repo))
            if created >= contract.PRODUCED_GATE_SINCE
            else None
        )
        tranche_source = args.tranche_table or DEFAULT_TRANCHE_SOURCE
        tranche_path = Path(tranche_source)
        if not tranche_path.is_absolute() and not args.tranche_table:
            tranche_path = ROOT / DEFAULT_TRANCHE_SOURCE
        tranche_table, tranche_error = load_tranche_table(tranche_path)
        dor_gaps = [
            f"`unit_dor_unmet`: {gap}"
            for gap in contract.contract_gaps(
                issue_body,
                require_invest=True,
                require_story=True,
                require_produced_gates=created >= contract.PRODUCED_GATE_SINCE,
                strict_programme_values=created >= contract.PROGRAMME_VALUES_SINCE,
                issue_state=produced_state,
                tranche_table=None if urgent else tranche_table,
                tranche_source=None if urgent else tranche_source,
                tranche_error=tranche_error,
            )
        ]
    if is_anchor:
        # A work-package anchor is not a unit issue: the four delivery artefacts live on the
        # work-package PR body (design G2), so the PR is checked against its own story, Gherkin
        # `@verify` scenarios, INVEST DoR and per-scenario DoD — never against the anchor body.
        artefact_gaps = work_package_pr_gaps(
            pr_part,
            tree=Path(args.tree),
            head_sha=args.head_sha,
            commit_shas=commit_shas,
            repo=args.repo,
            runs=Path(args.runs) if args.runs else None,
            changed_files=changed_files,
            require_evidence=created >= DOR_GATE_SINCE,
        )
    else:
        artefact_gaps = contract_gaps(
            pr_part,
            issue_body,
            tree=Path(args.tree),
            head_sha=args.head_sha,
            commit_shas=commit_shas,
            repo=args.repo,
            runs=Path(args.runs) if args.runs else None,
            changed_files=changed_files,
            require_evidence=created >= DOR_GATE_SINCE,
            # The issue's `Verify:` is the accepted command (#2512); forward-only on its own date.
            require_routes=created >= contract.ROUTE_SINCE,
            anchor=is_anchor,
        )
    gaps = (
        docs_only_gaps
        + branch_gaps
        + dor_gaps
        + sequencing_gaps
        + lineage_gaps_list
        + artefact_gaps
    )
    if gaps:
        print(f"not carried — missing: {'; '.join(gaps)}")
        return 1
    print(f"the PR carries the delivery contract for {issue}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
