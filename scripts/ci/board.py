#!/usr/bin/env python3
"""Check the issue board against the label contract in docs/plans/03-DELIVERY.md.

WHY THIS FILE EXISTS
--------------------
`docs/plans/03-DELIVERY.md` § "Labels and states" defines the states as a contract:

    ready   status:ready    open, no `## Claim` block, no live branch, no linked PR
    claimed status:claimed  branch pushed + claim comment, work in progress
    blocked status:blocked  the body carries a plain `Blocker: #N` naming an OPEN issue

The checkable clauses are the branch, the open PR, the `Blocker:` line and the Dependencies
table's `blocked-by` rows -- and until now none of them was checked. The `## Claim` block is
deliberately never read as a claim signal: a released claim usually leaves a stale body cell
behind, and re-claiming on that would be a worse failure than missing it. A release does clear
those cells (rule B), so the block it leaves behind names no branch.
The label is written by hand after the branch is pushed, so it is the step that gets
skipped, and a stale `status:ready` is a licence to start a second branch on work that
already exists. Measured on 2026-11-15: #137 and #140 carried `ready` with live branches
(repaired by hand at 15:47Z), then #149 and #151 were created as `ready` at 15:56Z/16:35Z
and claimed without the label moving; #121 and #122 stayed `blocked` on #120 after it
closed at 00:37:54Z.

`reap-stale-claims.sh` cannot catch any of this, by design: *a claim is a REMOTE BRANCH*,
so it reads branches and never labels. This reads the labels and the branches together.

THE RULES, AND WHICH OF THEM ACT
--------------------------------
A (acts)    `status:ready` + a live branch or an open PR -> `status:claimed`, one comment.
            A `status:ready` issue whose body names an open blocked-by (a `Blocker: #N` line
            or a Dependencies table `blocked-by` row) -> `status:blocked`, one comment: a ready
            issue is not claimable while a named blocker is open. Safe because each move is in
            ONE direction only. A check that could also move an issue back to `ready` would be
            able to steal a claim, which is a worse failure than the drift it repairs.
B (acts,    `status:blocked` whose EVERY named blocker is positively `closed` ->
   narrow)  `status:ready`, one comment, and the release clears the `## Claim` block's value
            cells (Branch, HEAD, Session, Updated, Adopted-from) so it names no stale branch.
            The contract's own clause is "naming an OPEN
            issue", so a block whose blockers are all closed is factually over. It never
            acts on a claimed issue, and never on a blocker whose state is `missing` or
            `unknown`: a typo or a failed lookup is not evidence of closure. Those, and a
            body with no conforming blocker line, are reported only; when the Dependencies
            table names an open `blocked-by`, the report names it as the concrete repair.
C (reports) `status:claimed` with no branch, no PR, and no update in 48 h — the reaper's
            two tests applied to the label. Reporting only: releasing a human's claim
            stays a human decision, which is also why the reaper defaults to report mode.
D (reports) the queue: an issue with a live `issue/<n>-*` branch or an open PR whose head is
            one, counted once per issue, with every lane named, its idle-ladder state, and the
            WIP cap's cap/count/over state. The owner withdrew the four-lane limit on
            2026-11-29 and asked for a WIP cap again on 2026-12-07: at fifty active lanes a new
            claim is refused by `--claim-check` and admitted only by an audited
            `--override-reason`. A `status:claimed` issue with neither is a reservation, not a
            lane. Reporting only for the queue itself: draining a lane is its owning session's
            decision, and the cap never closes an existing claim. Two live branches naming
            one issue are also reported as a duplicate lane; the report never `continue`s, so
            a duplicate branch cannot hide that issue's B, P or R gap and no claim is made.
P (reports) a `unit` issue created on or after PROGRAMME_SINCE with no `## Programme` section,
            or with a field row empty. The delivery contract makes the four programme fields
            (tranche, brief, ADM phase/plateau, benefits) part of the Definition of ready for
            issues created on/after that date; the report is how a skipped field is seen.
            Issues created before the change are exempt until claimed (forward-only rule).
R (reports) an open PR closing an issue created on/after DOR_GATE_SINCE whose body has
            issue-content-contract gaps, the gap `pr-contract` refuses on the PR. The PR
            gate holds every linked issue to the contract whether or not it carries `unit`;
            the board report names the gap before the PR's own job reds on it (#3377 P4).
L (reports) a status-label gap: an open `unit` issue carrying no `status:*` label, and an open
            non-unit issue carrying a `status:*` label. `03-DELIVERY.md` § "Labels and states"
            requires every deliverable to carry `unit` and one state label; a unit with no
            status label is invisible to `--label status:ready` pickup, and a status label on a
            non-unit breaks label-driven board reports. Reported only: which state label a
            stranded issue takes is a delivery decision.
Q (writes with --apply)
            the full issue content contract for one unit, on the event that changes the body:
            every contract section present, the Programme rows filled, and at least one
            `Verify:` line. For a unit created on/after STORY_SINCE (minus STORY_EXEMPT) also
            the `## User story`, a Gherkin `Scenario:` with `@verify` per part, and one DoD row
            per scenario. The `issue-dor` workflow runs it on `issues: opened, edited`; the
            heading parser accepts `##` and `###`, because the GitHub issue form renders h3.
            `--dor` also refuses a `status:ready` issue that names an open blocked-by: the
            pickup gate must not pass what rule A moves to `status:blocked`.

A rule's evidence is always printed. A wrong fix is silent; a printed verdict is not, and
the job summary is the record a later session reads.

USAGE
    board.py --repo nonagenticai/conveyor            # apply A and stale B, report C, D, L, P and R
    board.py --repo nonagenticai/conveyor --dry-run  # print the plan, write nothing
    board.py --repo nonagenticai/conveyor --dor N    # check issue N's Definition of ready
    board.py --repo nonagenticai/conveyor --contract N [--apply]
                                                     # the full issue content contract; --apply
                                                     # writes status:not-ready and one comment
    board.py --contract-body PATH [--tranche-table PATH]
                                                     # the same check over a body file (offline);
                                                     # --tranche-table resolves a numeric Programme
                                                     # Tranche against that snapshot/table; without
                                                     # a table the preview fails closed naming the
                                                     # missing tranche source
    board.py --repo nonagenticai/conveyor --claim-check N
                                                     # refuse claiming N while the active-lane
                                                     # count is at or above the WIP cap
    board.py --repo nonagenticai/conveyor --claim-check N --override-reason "..."
                                                     # admit the claim; `override: <reason>` is
                                                     # printed and the claim comment records it
    board.py --repo nonagenticai/conveyor --lane-count --json
                                                     # the same lane evidence as one JSON object
                                                     # (the branch claim guard's read-only input)
    board.py --self-test                             # fixtures only, no network, no git

EXIT CODES
    0  clean, or every fix applied; `--dor`/`--contract` found no gap; `--claim-check` admitted;
       `--lane-count` printed
    1  --dry-run found a fix pending, a fix failed, `--dor`/`--contract` found a gap, or
       `--claim-check` refused at the cap
    2  the instrument is broken (gh failed, git failed, malformed input)

The fallbacks are deliberately unlike the reaper's. This script fails OPEN on a lookup it
cannot complete, because the alternative -- relabelling on incomplete evidence -- edits a
shared board; it writes only on a positively-identified live branch/PR (rule A) or a
positively-closed blocker set (rule B).
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

# The pure parser half of this instrument. A sibling module, so other readers (the proof
# collector, the readiness derivation) parse a body exactly as the claim gate does.
sys.path.insert(0, str(Path(__file__).resolve().parent))
import contract_bundle  # noqa: E402 — `--bundle`: the issue facts from one file (#4588)
import issue_contract as contract  # noqa: E402 — after the path insert
import branch_model  # noqa: E402 — ADR 0044 project/tranche order (order_verdict)
import pr_contract as pr_contract_rules  # noqa: E402 — the PR contract's forward-only date
import sequencing as sequencing_rules  # noqa: E402 — the sequencing-record loader
import wip  # noqa: E402 — the WIP cap's single source (#1776 P3)

READY = "status:ready"
CLAIMED = "status:claimed"
BLOCKED = "status:blocked"
NEEDS_HUMAN = "status:needs-human"
UNIT = "unit"
STATUS_PREFIX = "status:"

# The contract constants and pure parsers live in `issue_contract.py`. These aliases keep the
# names this file, its CLI and its existing readers (`scripts/proof/collect_units.py`) already
# use; the rules, their docstrings and the forward-only dates are in that module.
PROGRAMME_SINCE = contract.PROGRAMME_SINCE
PROGRAMME_FIELDS = contract.PROGRAMME_FIELDS
INVEST_SINCE = contract.INVEST_SINCE
INVEST_CRITERIA = contract.INVEST_CRITERIA
STORY_SINCE = contract.STORY_SINCE
STORY_EXEMPT = contract.STORY_EXEMPT
ROUTE_SINCE = contract.ROUTE_SINCE
# `pr_contract.py`'s forward-only DoR-gate date: one source, so Rule R and the `pr-contract`
# job never disagree about which linked issues the contract covers (#3377 P4).
DOR_GATE_SINCE = pr_contract_rules.DOR_GATE_SINCE
CONTRACT_SECTIONS = contract.CONTRACT_SECTIONS
SECTION_RE = contract.SECTION_RE
VERIFY_RE = contract.VERIFY_RE
KNOWN_SECTIONS = contract.KNOWN_SECTIONS
section_lines = contract.section_lines
programme_gaps = contract.programme_gaps
invest_gaps = contract.invest_gaps
story_gaps = contract.story_gaps
scenario_gaps = contract.scenario_gaps
dod_gaps = contract.dod_gaps
contract_gaps = contract.contract_gaps
story_required = contract.story_required

# The label and the comment the event workflow applies (#780 P2). The marker makes the comment a
# single, updatable record rather than one new comment per edit.
DOR_LABEL = "status:not-ready"
DOR_MARKER = "<!-- issue-dor -->"
# The machine block the event workflow's comment carries, so a readiness metric needs no new
# store and no second API: the verdict is where the failure was already reported (#2472).
DOR_VERDICT_RE = re.compile(r"<!--\s*dor-verdict\s+(\{.*?\})\s*-->", re.S)
# The verdict schema the CLI prints with `--json` and the comment embeds verbatim.
CONTRACT_SCHEMA = "unit-contract/v1"
# The rendered programme snapshot the online contract check reads for the programme's tranche
# rows (`tranches`, `tranche_reviews`, `tranche_reconciliation`). The offline preview requires an
# explicit table path with `--tranche-table`; a missing or unreadable source fails closed naming
# the source and never reports a numeric tranche ready (conveyor#3328).
DEFAULT_TRANCHE_SOURCE = "docs/design/data/msp.json"
DEFAULT_SEQUENCING_SOURCE = sequencing_rules.DEFAULT_SOURCE
REPO_ROOT = Path(__file__).resolve().parents[2]

# `03-DELIVERY.md`: "A `status:blocked` issue carries a plain line STARTING `Blocker: #N`;
# a `Blocker:` mention inside prose or a checklist is not a blocker line." So the line must
# begin with the token -- that is what excludes the `- [x] ... `Blocker: #N` present.`
# checklists and mid-sentence prose.
#
# Only the RUN of issue references immediately after the colon are blockers. A reason follows
# them and routinely cites other issues as evidence ("the crate is on main (#45 merged), the
# publish mechanism is live (#98)"); counting those would keep a block alive on a number that
# was never a blocker, or report a stale block on one that only appeared in prose.
BLOCKER_LINE_RE = re.compile(
    r"^[ \t]*Blocker:[ \t]*((?:#\d+(?:[ \t]*[,/][ \t]*)?[ \t]*)+)", re.MULTILINE
)
ISSUE_REF_RE = re.compile(r"#(\d+)")

# The Dependencies table's typed rows: `| blocked-by | #151 | why | state |`. The cell match is
# anchored on the relation, so `| acceptance-blocked-by | ... |` is a different relation and is
# not a gate -- that row names a state, not this issue's blocker.
DEPENDENCY_BLOCKER_RE = re.compile(
    r"^\|\s*blocked-by\s*\|(.*?)\|", re.IGNORECASE | re.MULTILINE
)

# The `## Claim` block a released issue leaves behind: its value cells name a branch, a HEAD and
# a session that are no longer the issue's claim. Only an h2 `## Claim` is the block; the section
# ends at the next heading of level <= 2, so an author's h3 subheading does not end it.
CLAIM_HEADING_RE = re.compile(r"^##[ \t]+Claim[ \t]*$")
CLAIM_SECTION_END_RE = re.compile(r"^(#{1,2})[ \t]+\S")
CLAIM_FIELDS = ("Branch", "HEAD", "Session", "Updated", "Adopted-from")
CLAIM_ROW_RE = re.compile(
    r"^\|\s*(?:" + "|".join(re.escape(field) for field in CLAIM_FIELDS) + r")\s*\|"
)

STALE_CLAIM_HOURS = 48
# `03-DELIVERY.md` "Idle ladder": a lane with no push and no comment for 12 h is named for
# `status:blocked` + a handoff, at 24 h it is a reaper candidate, at 48 h it is adoptable by
# the next session. Rule C's 48 h case is the separate label-only claim, not a lane.
LANE_IDLE_HOURS = 12
LANE_REAPER_HOURS = 24
LANE_ADOPT_HOURS = 48
# `issue/<n>` or `issue/<n>-<slug>`: the shapes `branch_for`/`pr_for` already accept as naming
# an issue. A lane's evidence is that branch or an open PR on it -- never the label alone.
LANE_REF_RE = re.compile(r"^issue/(\d+)(?:-|$)")
# A work-package branch (ADR 0043): `wp/<project-key>-<wp8>-<slug>` where wp8 is the last 8
# hex characters of the WBS work_package node UUID. It is a lane for the WIP cap and the board
# report; the claim gate resolves it through `scripts/ci/work_package_claim.py`.
WP_LANE_REF_RE = re.compile(
    r"^wp/[A-Za-z0-9][A-Za-z0-9._-]*-[0-9a-f]{8}-[a-z0-9][a-z0-9-]*$"
)
LIMIT = "500"


# --------------------------------------------------------------------------- rules


def blockers_of(body: str) -> list[int]:
    """Issue numbers named by every line that starts with `Blocker:`.

    Union, not first-line-only: a body that carries two blocker lines has been edited, and
    whichever line is newer is the one a reader would believe -- so keeping the block alive
    while ANY named blocker is open is the direction that cannot invent a stale block.

    Empty list means the issue carries no conforming blocker line at all.
    """
    seen: list[int] = []
    for match in BLOCKER_LINE_RE.finditer(body):
        for number in ISSUE_REF_RE.findall(match.group(1)):
            value = int(number)
            if value not in seen:
                seen.append(value)
    return seen


def dependency_blockers(body: str) -> list[int]:
    """Issue numbers named by the Dependencies table's `blocked-by` rows, in body order.

    The typed dependency table is the other way the delivery contract names a gate, and a
    `blocked-by` row gates exactly as a `Blocker: #N` line does. `acceptance-blocked-by` is a
    different relation and is never read here. Deduped with the first position kept, so the
    evidence prints deterministically.
    """
    seen: list[int] = []
    for match in DEPENDENCY_BLOCKER_RE.finditer(body):
        for number in ISSUE_REF_RE.findall(match.group(1)):
            value = int(number)
            if value not in seen:
                seen.append(value)
    return seen


def all_blockers(body: str) -> list[int]:
    """Every named blocker: the `Blocker:` lines then the Dependencies rows, deduped in order."""
    merged: list[int] = []
    for number in [*blockers_of(body), *dependency_blockers(body)]:
        if number not in merged:
            merged.append(number)
    return merged


def open_blockers(body: str, blocker_state) -> list[int]:
    """The named blockers a lookup positively reports as open, in body order."""
    return [number for number in all_blockers(body) if blocker_state(number) == "open"]


def claim_block_cleared(body: str) -> tuple[str, bool]:
    """Clear the `## Claim` block's value cells; return (body, changed). Pure, idempotent.

    A release is the one moment the board may edit a body: the block names a branch, a HEAD and
    a session that are no longer the issue's claim, and leaving it behind invites a re-claim on
    cells that were true once. Only the value cells change -- the section's shape and every
    line outside it are untouched. No `## Claim` heading -> the body is returned unchanged;
    a second call makes no change, so re-running the release is harmless.
    """
    lines = body.split("\n")
    start = next(
        (index for index, line in enumerate(lines) if CLAIM_HEADING_RE.match(line)),
        None,
    )
    if start is None:
        return body, False
    end = len(lines)
    for index in range(start + 1, len(lines)):
        if CLAIM_SECTION_END_RE.match(lines[index]):
            end = index
            break
    changed = False
    for index in range(start + 1, end):
        if not CLAIM_ROW_RE.match(lines[index]):
            continue
        cells = lines[index].split("|")
        if len(cells) < 3 or cells[2].strip() == "—":
            continue
        cells[2] = " — "
        lines[index] = "|".join(cells)
        changed = True
    if not changed:
        return body, False
    return "\n".join(lines), True


def status_labels(labels) -> list[str]:
    """Every `status:*` label on an issue, sorted. Empty when the issue carries none."""
    return sorted(label for label in labels if label.startswith(STATUS_PREFIX))


def branches_for(number: int, branches) -> list[str]:
    """Every remote branch naming this issue, sorted. Two or more are a duplicate lane."""
    exact = f"issue/{number}"
    prefix = f"issue/{number}-"
    return sorted(
        name for name in branches if name == exact or name.startswith(prefix)
    )


def branch_for(number: int, branches) -> str | None:
    """The remote branch that names this issue, or None. `issue/155-board-contract`."""
    matches = branches_for(number, branches)
    return matches[0] if matches else None


def pr_for(number: int, prs) -> dict | None:
    """The open PR that closes this issue, or whose head branch names it."""
    for pr in prs:
        if number in pr["closes"]:
            return pr
    head_exact = f"issue/{number}"
    head_prefix = f"issue/{number}-"
    for pr in prs:
        if pr["head"] == head_exact or pr["head"].startswith(head_prefix):
            return pr
    return None


def lane_issue(ref: str) -> int | None:
    """The issue number a branch or PR head names (`issue/950-lane-cap`), or None."""
    match = LANE_REF_RE.match(ref)
    return int(match.group(1)) if match else None


def wp_lane_refs(branches, prs) -> list[str]:
    """Unique work-package branch refs (`wp/<project-key>-<wp8>-<slug>`) that are live lanes.

    A work-package branch names a work package, not an issue number, so it is returned as its
    ref rather than an int; the WIP cap counts it once per ref, like an issue lane. Pure over
    its inputs, like `active_lanes`, so the self-test needs no network.
    """
    refs = {
        ref
        for ref in [*branches, *(pr["head"] for pr in prs)]
        if isinstance(ref, str) and WP_LANE_REF_RE.match(ref)
    }
    return sorted(refs)


def pr_contract_issue_gaps(issue, tranche=None, issue_state=None) -> list[str]:
    """The issue-content contract gaps a PR closing this issue is held to (#3377 P4).

    `pr_contract.py` checks the linked issue created on/after DOR_GATE_SINCE whether or not it
    carries `unit`; the board's own `--contract` exempts a non-unit issue, so without this
    check a PR like #3358 can be stuck on `pr-contract` while the board report says nothing.
    The parser is the same `contract_gaps` and the same gate date and forward-only switches
    `pr_contract.py`'s DoR gate uses (`require_invest`, `require_story`, produced gates and the
    strict Programme values; the `Verify:` line routes are a PR-side rule and not part of it).
    `tranche` is the resolved tranche context (`tranche_table`/`tranche_source`/`tranche_error`);
    `issue_state(number)` resolves the produced-gate `acceptance-blocked-by` state, exactly as
    `pr_contract.py` passes its `_issue_state_lookup` (#3377).
    """
    created = issue["created"].date()
    if created < DOR_GATE_SINCE:
        return []
    require_produced = created >= contract.PRODUCED_GATE_SINCE
    tranche_kwargs = tranche or {}
    return contract_gaps(
        issue["body"],
        require_invest=True,
        require_story=True,
        require_produced_gates=require_produced,
        strict_programme_values=created >= contract.PROGRAMME_VALUES_SINCE,
        issue_state=issue_state if require_produced else None,
        tranche_table=tranche_kwargs.get("tranche_table"),
        tranche_source=tranche_kwargs.get("tranche_source"),
        tranche_error=tranche_kwargs.get("tranche_error"),
    )


def active_lanes(branches, prs, closed=()) -> list[int]:
    """Rule D's evidence: unique issue numbers with a live branch or an open PR on one.

    The union is deliberate: a lane usually produces both a branch and a PR, and the number
    is counted once. Labels are absent by design -- a `status:claimed` issue with neither a
    branch nor a PR is a reservation, not a lane. `closed` names lane numbers whose issue is
    positively CLOSED: that branch is residue, not a claim, so it stops counting (the reaper
    removes it; closing the issue is the proof). Pure over its inputs, so the self-test needs
    no network.
    """
    skip = set(closed)
    numbers: set[int] = set()
    for ref in [*branches, *(pr["head"] for pr in prs)]:
        number = lane_issue(ref)
        if number is not None and number not in skip:
            numbers.add(number)
    return sorted(numbers)


def residue_refs(branches, prs, closed) -> list[str]:
    """The branch/PR-head refs whose issue is CLOSED: residue the reaper may remove, never a
    lane. `--lane-count` names them so the reaper can find them without re-deriving the set.
    Pure over its inputs, like `active_lanes`."""
    skip = set(closed)
    refs = {
        ref for ref in [*branches, *(pr["head"] for pr in prs)] if lane_issue(ref) in skip
    }
    return sorted(refs)


def lane_idle_hours(number: int, issues, prs, now) -> float | None:
    """Hours since this lane's freshest evidence moved, or None when it carries no signal.

    Only what `plan` already loads is read -- no extra network call. The signals are the
    issue's `updatedAt` (a comment or label edit bumps it) and the open PR's `updatedAt` when
    the PR dict carries one (a push bumps it). The maximum, i.e. the most recent activity, is
    the lane's age; the minimum would report a lane as idle while it is being pushed.
    """
    stamps = []
    for issue in issues:
        if issue["number"] == number:
            stamps.append(issue["updated"])
            break
    pr = pr_for(number, prs)
    if pr:
        value = pr.get("updatedAt", pr.get("updated"))
        if value is not None:
            stamps.append(parse_ts(value) if isinstance(value, str) else value)
    if not stamps:
        return None
    return (now - max(stamps)).total_seconds() / 3600


def lane_ladder(hours: float | None) -> str | None:
    """The `03-DELIVERY.md` idle-ladder state for an idle age, or None below 12 h.

    Boundaries are inclusive: exactly 12 h is already named, exactly 48 h is already adoptable.
    """
    if hours is None:
        return None
    if hours >= LANE_ADOPT_HOURS:
        return f"{LANE_ADOPT_HOURS} h: adoptable"
    if hours >= LANE_REAPER_HOURS:
        return f"{LANE_REAPER_HOURS} h: reaper candidate"
    if hours >= LANE_IDLE_HOURS:
        return f"{LANE_IDLE_HOURS} h: status:blocked + handoff"
    return None


def lane_idles(numbers, issues, prs, now) -> list[dict]:
    """Rule D's idle list: every active lane at or past 12 h, with its ladder state.

    Under-12 h lanes are working lanes, not idle ones, and a lane whose age cannot be derived
    from the loaded inputs is left out rather than guessed -- an invented idle age would name
    a lane for a block it does not owe. Pure over its inputs, so the self-test needs no network.
    """
    idles = []
    for number in sorted(set(numbers)):
        hours = lane_idle_hours(number, issues, prs, now)
        state = lane_ladder(hours)
        if state is None:
            continue
        idles.append({"number": number, "hours": int(hours), "state": state})
    return idles


def lane_report(numbers) -> dict:
    """The queue report: the active lanes and the WIP cap's cap/count/over state.

    `numbers` is `active_lanes`' output; it is sorted and de-duplicated again so the report
    is deterministic whatever order the evidence arrived in. The cap is the owner's direction
    (2026-12-07, eight on 2026-12-08, twenty-four on 2026-12-10, thirty on 2026-12-13, fifty on
    2026-12-15, one hundred on 2026-12-30); `wip.cap_state`
    is the single source the
    report and the claim gate both read.
    """
    lanes = sorted(set(numbers))
    return {"numbers": lanes, **wip.cap_state(len(lanes))}


def lane_lines(lanes: dict, idles=()) -> list[str]:
    """The queue report: the count, the cap, every lane, and each lane's idle-ladder state.

    `idles` is `lane_idles`' output: each lane at or past 12 h is named with its ladder state
    so the board says what the lane owes (a block + handoff, reap, or adopt), not just a number.
    At or above the cap the report also names the claim gate and its audited override, so the
    queue shows why the next claim waits instead of refusing silently.
    """
    cap = f"cap {lanes['cap']}"
    if lanes["over"]:
        cap += f", over by {lanes['count'] - lanes['cap']}"
    elif lanes["at_cap"]:
        cap += ", at the cap — a new claim waits"
    lines = [f"## Queue — {lanes['count']} active lane(s) ({cap})"]
    for number in lanes["numbers"]:
        lines.append(f"- lane #{number}")
    if lanes["at_cap"]:
        lines.append(
            "- claim gate: `board.py --claim-check <n>` refuses; an audited "
            "`--override-reason \"<reason>\"` admits and is recorded in the claim comment"
        )
    for idle in idles:
        lines.append(
            f"- idle #{idle['number']} — {idle['hours']} h idle ({idle['state']})"
        )
    return lines


def claim_verdict(number: int, lanes, override: str | None = None) -> tuple[int, str]:
    """The WIP gate's verdict for issue `number`, pure over the active lane numbers.

    At or above `wip.LANE_CAP` a new claim is refused (exit 1) with the cap, the count, the
    lane numbers and the exact override flag named. An audited override admits it (exit 0) and
    the printed `override: <reason>` is what the claim comment records. Existing claims are
    honoured: this gates a claim, it never closes or releases a lane. A blank reason is
    malformed input (exit 2), not an override.
    """
    numbers = sorted(
        set(lanes),
        key=lambda lane: (isinstance(lane, str), lane if isinstance(lane, int) else 0, str(lane)),
    )
    state = wip.cap_state(len(numbers))
    named = ", ".join(
        f"#{lane}" if isinstance(lane, int) else str(lane) for lane in numbers
    ) or "none"
    if override is not None:
        reason = override.strip()
        if not reason:
            return 2, (
                f"claim #{number}: --override-reason carries an empty reason; "
                "an override must be audited"
            )
        return 0, (
            f"override: {reason}\n"
            f"claim #{number} allowed: {state['count']} active lane(s) against a cap of "
            f"{state['cap']} ({named}); the override is recorded in the claim comment."
        )
    if state["at_cap"]:
        return 1, (
            f"claim #{number} refused: {state['count']} active lane(s) at the cap of "
            f"{state['cap']} ({named}).\n"
            f"Existing claims are honoured; a new claim waits until the count is below "
            f"{state['cap']}.\n"
            "To admit this lane deliberately, re-run with "
            '--override-reason "<why this lane is admitted>".'
        )
    return 0, (
        f"claim #{number} allowed: {state['count']} active lane(s), below the cap of "
        f"{state['cap']} ({named})."
    )


# --------------------------------------------------------------------------- programme governance
# The 2026-12-22 programme structure audit (issue #3398) exposed the board gaps that are not
# label state: closed units with unfilled DoD evidence or no linked PR, closed issues still
# labelled `status:claimed`, open units without a milestone / T-label / rollup parent, units
# whose label or milestone contradicts the Programme Tranche row, rollups over the sub-issue
# threshold or wrongly parented under #784, tranches with no rollup, and closed tranches still
# carrying active projects. The rules are report-only: the planner (`board_repair.py`) turns
# them into exact dry-run commands and decisions; `board.py` never invents a repair or a
# snapshot figure. Rule ids use the G prefix so they never collide with the #3388 programme
# hierarchy / issue integrity lane.

PROGRAMME_ISSUE = 784
ROLLUP_LABEL = "rollup"
ROLLUP_CHILD_THRESHOLD = 90
GOVERNANCE_LIMIT = "5000"
PROGRAMME_PROGRESS_SOURCE = "docs/plans/PROGRAMME-PROGRESS.md"
GOVERNANCE_RULES = (
    "G1",   # closed unit with unfilled/missing DoD evidence
    "G2",   # closed issue still status:claimed
    "G3",   # closed unit with no linked PR
    "G4",   # open unit missing milestone
    "G5",   # open unit missing T-label
    "G6",   # open unit missing rollup parent
    "G7",   # unit label/milestone T-number contradicts Programme Tranche row
    "G8",   # rollup over the sub-issue threshold
    "G9",   # direct child of #784 that is a unit or a closed rollup
    "G10",  # tranche with no rollup
    "G11",  # closed tranche with active projects (snapshot)
    "G12",  # reconciliation status-count/total contradiction (snapshot)
)


def issue_state(issue) -> str:
    """The issue state as OPEN or CLOSED (fixtures may use `state` or `closed`)."""
    raw = issue.get("state")
    if raw is None:
        raw = "CLOSED" if issue.get("closed") else "OPEN"
    return str(raw).strip().upper()


def issue_milestone_title(issue) -> str | None:
    """The milestone title, accepting the string fixture or GitHub's {title} object."""
    value = issue.get("milestone")
    if not value:
        return None
    if isinstance(value, dict):
        value = value.get("title")
    text = str(value or "").strip()
    return text or None


def issue_parent_number(issue) -> int | None:
    """The sub-issue parent issue number, or None."""
    value = issue.get("parent")
    if isinstance(value, dict):
        value = value.get("number")
    if value in (None, ""):
        return None
    try:
        return int(value)
    except (TypeError, ValueError):
        return None


def tranche_numbers_in_labels(labels) -> list[int]:
    """Every `T<n>` tranche label number, in label order."""
    numbers: list[int] = []
    for label in labels or []:
        match = re.fullmatch(r"T(\d+)", str(label).strip())
        if match:
            numbers.append(int(match.group(1)))
    return numbers


def milestone_tranche_number(title) -> int | None:
    """The tranche number a milestone title names (`T15`, `Tranche 15`), or None."""
    if not title:
        return None
    match = re.match(r"^\s*T(?:ranche\s*)?(\d+)\b", str(title), re.IGNORECASE)
    return int(match.group(1)) if match else None


def programme_tranche_number(body: str) -> int | None:
    """The numeric Programme `Tranche` cell in an issue body, or None."""
    content = contract.section_lines(body or "", "Programme")
    if not content:
        return None
    for line in content:
        stripped = line.strip()
        if not stripped.startswith("|"):
            continue
        cells = [cell.strip() for cell in stripped.strip("|").split("|")]
        if len(cells) >= 2 and cells[0].strip("*` ").lower() == "tranche":
            return contract._tranche_number_value(cells[1])
    return None


def project_tranches(snapshot) -> dict[str, int | None]:
    """Project key -> tranche number (None: in no tranche), from the programme record.

    `T0`-`T20` are project keys as well as tranche labels, and most of those projects are in a
    tranche with another number (T15 is in tranche 12), so a `T<n>` label alone is ambiguous.
    """
    rows = (snapshot or {}).get("programme_projects") or []
    return {
        str(row["key"]): row["tranche"] if isinstance(row.get("tranche"), int) else None
        for row in rows if isinstance(row, dict) and row.get("key")
    }


def label_tranche_number(labels, milestone=None, projects=None) -> int | None:
    """The tranche the first T<n> label stands for.

    It is the tranche itself when the milestone is T<n> or another label names the project;
    otherwise T<n> can be the project key, and the project's tranche counts.
    """
    numbers = tranche_numbers_in_labels(labels)
    if not numbers:
        return None
    first, projects = numbers[0], projects or {}
    named = any(str(label) in projects and not tranche_numbers_in_labels([label])
                for label in labels)
    if named or first == milestone_tranche_number(milestone):
        return first
    tranche = projects.get(f"T{first}")
    return first if tranche is None else tranche


def unit_tranche_number(
    body: str, labels, milestone: str | None = None, projects: dict[str, int] | None = None
) -> int | None:
    """The unit's tranche: Programme row first, then a T<n> label, then the milestone.

    Explicit None checks, never `or`: tranche 0 is a real tranche (the programme board tooling
    tranche) and a falsy 0 would silently drop it or fall through to a later source.
    """
    body_tranche = programme_tranche_number(body)
    if body_tranche is not None:
        return body_tranche
    label_tranche = label_tranche_number(labels, milestone, projects)
    if label_tranche is not None:
        return label_tranche
    return milestone_tranche_number(milestone)


def _created_date(issue) -> dt.date | None:
    value = issue.get("created")
    if isinstance(value, dt.datetime):
        return value.date()
    if isinstance(value, dt.date):
        return value
    if isinstance(value, str) and value.strip():
        try:
            return parse_ts(value.strip()).date()
        except ValueError:
            return None
    return None


def closed_dod_gaps(body: str, created: dt.date | None = None) -> list[str]:
    """Unfilled (`to fill`/blank) or missing DoD evidence rows on a closed unit.

    A closed unit's Definition of done is the executed evidence, not the template. An existing
    DoD table whose evidence cells are still `to fill`/`—`/`-` is reported regardless of the unit's
    date; a missing table or missing scenario rows is reported forward-only from STORY_SINCE.
    """
    body = body or ""
    content = contract.section_lines(body, "Definition of done")
    gaps: list[str] = []
    if content is None:
        if created is not None and created >= contract.STORY_SINCE:
            gaps.append("no `## Definition of done` table")
        return gaps
    rows = contract._dod_detail(body)
    unfilled = [row["scenario"] or "(unnamed row)" for row in rows if not row["evidenced"]]
    if unfilled:
        gaps.append(
            "unfilled DoD evidence (`to fill`/blank) for: "
            + ", ".join(f"`{item}`" for item in unfilled)
        )
    if created is not None and created >= contract.STORY_SINCE:
        gaps.extend(contract.dod_gaps(body))
    return gaps


def pr_links_issue(pr: dict, number: int) -> bool:
    """Whether a PR (open, merged or closed) names this issue as one it closes."""
    for ref in pr.get("closes") or []:
        try:
            if int(ref) == number:
                return True
        except (TypeError, ValueError):
            if str(ref).strip().lstrip("#") == str(number):
                return True
    head = str(pr.get("head") or "")
    return lane_issue(head) == number


def is_rollup_issue(issue: dict) -> bool:
    labels = {str(label) for label in issue.get("labels") or []}
    return ROLLUP_LABEL in labels or bool(issue.get("rollup"))


def rollup_tranche_number(issue: dict) -> int | None:
    """The tranche a rollup issue belongs to (T-label, then title `T<n>`), or None."""
    numbers = tranche_numbers_in_labels(issue.get("labels") or [])
    if numbers:
        return numbers[0]
    match = re.match(r"^\s*T(\d+)\b", str(issue.get("title") or ""))
    return int(match.group(1)) if match else None


def rollup_children_map(issues) -> dict[int, list[int]]:
    """Parent issue number -> child issue numbers, from `parent` fields and explicit lists."""
    children: dict[int, set[int]] = {}
    for issue in issues:
        parent = issue_parent_number(issue)
        if parent is not None:
            children.setdefault(parent, set()).add(int(issue["number"]))
        for child in issue.get("children") or []:
            try:
                children.setdefault(int(issue["number"]), set()).add(int(child))
            except (TypeError, ValueError):
                continue
    return {parent: sorted(numbers) for parent, numbers in children.items()}


def rollup_child_count(issue: dict, children: dict[int, list[int]]) -> int:
    listed = len(children.get(int(issue["number"]), []))
    explicit = issue.get("child_count")
    try:
        explicit = int(explicit) if explicit is not None else 0
    except (TypeError, ValueError):
        explicit = 0
    return max(listed, explicit)


def normalize_programme_snapshot(data, source: str = "") -> dict:
    """Normalise an msp.json-shaped snapshot dict into the governance snapshot shape."""
    if isinstance(data, list):
        data = {"tranches": data}
    if not isinstance(data, dict):
        return {
            "source": source,
            "generated_at": None,
            "tranches": [],
            "tranche_reviews": [],
            "tranche_reconciliation": [],
        }
    def as_list(key):
        value = data.get(key)
        return value if isinstance(value, list) else []
    snapshot = {
        "source": source,
        "generated_at": data.get("generated_at"),
        "tranches": as_list("tranches"),
        "tranche_reviews": as_list("tranche_reviews") or as_list("reviews"),
        "tranche_reconciliation": as_list("tranche_reconciliation"),
    }
    if isinstance(data.get("programme_projects"), list):
        snapshot["programme_projects"] = data["programme_projects"]
    return snapshot


def parse_programme_progress_snapshot(text: str, source: str = "") -> dict:
    """Read the § 3 Tranches table of a PROGRAMME-PROGRESS.md dossier as a snapshot.

    The dossier is the tracked fallback when `docs/design/data/msp.json` is absent (the
    design-pack data directory is gitignored). Every figure comes from the dossier's own table;
    nothing is inferred that the dossier does not state.
    """
    generated_at = None
    match = re.search(r"generated\s+\*\*([^*]+)\*\*", text)
    if match:
        generated_at = match.group(1).strip()
    if not generated_at:
        match = re.search(r"(\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z)", text)
        if match:
            generated_at = match.group(1)
    tranches: list[dict] = []
    reconciliation: list[dict] = []
    reviews: list[dict] = []
    in_section = False
    for line in text.splitlines():
        if line.startswith("## 3. Tranches"):
            in_section = True
            continue
        if in_section and line.startswith("## "):
            break
        if not in_section or not line.strip().startswith("|"):
            continue
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if len(cells) < 8 or not re.fullmatch(r"\d+", cells[0].strip("`")):
            continue
        number = int(cells[0].strip("`"))
        state = cells[1].strip("` ")
        authorised_at = None if cells[2] in ("—", "-", "") else cells[2]
        review_at = None if cells[3] in ("—", "-", "") else cells[3]
        projects: dict[str, int] = {}
        for name, count in re.findall(
            r"(closed|active|draft|paused|archived|total)\s+(\d+)", cells[4]
        ):
            projects[name] = int(count)
        flags: list[str] = []
        flag_cell = cells[7].strip()
        if flag_cell.lower() not in ("", "none", "—", "-"):
            flags.extend(
                part.strip().strip("`")
                for part in re.split(r"[,\s]+", flag_cell)
                if part.strip()
            )
        for decision, date in re.findall(r"([a-z]+)\s*\((\d{4}-\d{2}-\d{2})\)", cells[6]):
            reviews.append(
                {
                    "tranche_number": number,
                    "tranche_id": None,
                    "decision": decision,
                    "reviewed_at": date,
                }
            )
        tranches.append(
            {
                "number": number,
                "state": state,
                "authorised_at": authorised_at,
                "review_at": review_at,
                "flags": flags,
            }
        )
        reconciliation.append(
            {
                "number": number,
                "declared_state": state,
                "authorised": state.lower() in contract.TRANCHE_ACCEPTED_STATES,
                "flags": flags,
                "projects": projects,
            }
        )
    return {
        "source": source,
        "generated_at": generated_at,
        "tranches": tranches,
        "tranche_reviews": reviews,
        "tranche_reconciliation": reconciliation,
    }


def load_snapshot_file(path: str | Path) -> dict:
    """Load a snapshot from an msp.json (or fixture JSON) or a PROGRAMME-PROGRESS.md file."""
    resolved = Path(path)
    if not resolved.is_absolute():
        resolved = REPO_ROOT / resolved
    text = resolved.read_text(encoding="utf-8")
    if resolved.suffix.lower() == ".json" or text.lstrip().startswith(("{", "[")):
        return normalize_programme_snapshot(json.loads(text), source=str(path))
    return parse_programme_progress_snapshot(text, source=str(path))


def load_programme_snapshot(
    msp_source: str | None = DEFAULT_TRANCHE_SOURCE,
    progress_source: str | None = PROGRAMME_PROGRESS_SOURCE,
) -> dict | None:
    """Read the design-pack snapshot when present: msp.json first, else the tracked dossier.

    Returns None when neither source is present (report-only: no fabricated snapshot rows).
    """
    for source, loader in (
        (msp_source, "json"),
        (progress_source, "progress"),
    ):
        if not source:
            continue
        path = Path(source)
        if not path.is_absolute():
            path = REPO_ROOT / path
        if not path.is_file():
            continue
        try:
            if loader == "json":
                data = json.loads(path.read_text(encoding="utf-8"))
                snapshot = normalize_programme_snapshot(data, source=str(source))
                sibling = path.parent / "programme.json"
                if sibling.is_file():
                    try:
                        programme = json.loads(sibling.read_text(encoding="utf-8"))
                        projects = []
                        for row in programme.get("projects") or []:
                            if not isinstance(row, dict):
                                continue
                            meta = row.get("meta") if isinstance(row.get("meta"), dict) else {}
                            projects.append(
                                {
                                    "key": row.get("key"),
                                    "status": row.get("status"),
                                    "tranche": meta.get("tranche"),
                                    "id": row.get("id"),
                                }
                            )
                        if projects:
                            snapshot["programme_projects"] = projects
                    except (OSError, json.JSONDecodeError, AttributeError):
                        pass
                return snapshot
            return parse_programme_progress_snapshot(
                path.read_text(encoding="utf-8"), source=str(source)
            )
        except (OSError, json.JSONDecodeError, ValueError):
            continue
    return None


def governance_reports(issues, prs=None, tranche=None, snapshot=None, programme_issue=PROGRAMME_ISSUE):
    """The G1-G12 programme structure reports, pure over the plain inputs.

    `issues` may carry OPEN and CLOSED rows; `prs` may be open, merged or closed. `tranche` is
    the resolved tranche context (tranche_table/tranche_reviews/tranche_reconciliation) and
    `snapshot` the parsed design-pack snapshot; either may be absent, in which case only the
    issue-derived rules run and the snapshot rules are reported as unobserved rather than
    fabricated.
    """
    issues = list(issues or [])
    prs = list(prs or [])
    reports: list[dict] = []
    children = rollup_children_map(issues)
    issues_by_number = {int(issue["number"]): issue for issue in issues}
    open_rollups: dict[int, int] = {}
    rollups_any_state: dict[int, int] = {}
    for issue in issues:
        if not is_rollup_issue(issue):
            continue
        tranche_number = rollup_tranche_number(issue)
        if tranche_number is None:
            continue
        rollups_any_state.setdefault(tranche_number, int(issue["number"]))
        if issue_state(issue) == "OPEN":
            open_rollups.setdefault(tranche_number, int(issue["number"]))

    projects = project_tranches(snapshot)

    # Rollup child count also honours child_count on the rollup row.
    for issue in issues:
        if not is_rollup_issue(issue):
            continue
        count = rollup_child_count(issue, children)
        if count <= ROLLUP_CHILD_THRESHOLD:
            continue
        listed = children.get(int(issue["number"]), [])
        overflow = listed[ROLLUP_CHILD_THRESHOLD:]
        reports.append(
            {
                "rule": "G8",
                "number": int(issue["number"]),
                "title": issue.get("title") or f"issue {issue['number']}",
                "why": (
                    f"rollup carries {count} direct sub-issues (threshold "
                    f"{ROLLUP_CHILD_THRESHOLD}); split the overflow into a new rollup"
                ),
                "data": {
                    "rollup": int(issue["number"]),
                    "count": count,
                    "threshold": ROLLUP_CHILD_THRESHOLD,
                    "tranche": rollup_tranche_number(issue),
                    "overflow": overflow,
                },
            }
        )

    for issue in issues:
        number = int(issue["number"])
        title = issue.get("title") or f"issue {number}"
        state = issue_state(issue)
        labels = list(issue.get("labels") or [])
        label_set = set(str(label) for label in labels)
        body = issue.get("body") or ""
        milestone = issue_milestone_title(issue)
        parent = issue_parent_number(issue)
        created = _created_date(issue)
        unit = UNIT in label_set

        if state == "CLOSED":
            if CLAIMED in label_set:
                reports.append(
                    {
                        "rule": "G2",
                        "number": number,
                        "title": title,
                        "why": "closed issue still carries `status:claimed`",
                        "data": {},
                    }
                )
            if unit:
                gaps = closed_dod_gaps(body, created)
                if gaps:
                    reports.append(
                        {
                            "rule": "G1",
                            "number": number,
                            "title": title,
                            "why": "closed unit DoD evidence: " + "; ".join(gaps),
                            "data": {"gaps": gaps},
                        }
                    )
            if not is_rollup_issue(issue) and not any(
                pr_links_issue(pr, number) for pr in prs
            ):
                reports.append(
                    {
                        "rule": "G3",
                        "number": number,
                        "title": title,
                        "why": "closed issue has no linked PR (no closing/merged PR names it)",
                        "data": {},
                    }
                )

        if unit:
            body_tranche = programme_tranche_number(body)
            label_tranches = tranche_numbers_in_labels(labels)
            milestone_tranche = milestone_tranche_number(milestone)
            if body_tranche is not None:
                project_labels = [
                    n for n in label_tranches
                    if n != body_tranche and projects.get(f"T{n}") == body_tranche
                ]
                wrong_labels = [
                    n for n in label_tranches if n != body_tranche and n not in project_labels
                ]
                # A milestone that names no tranche milestone ("Sprint 1") contradicts the
                # Programme Tranche row as much as a T-number that disagrees with it.
                milestone_wrong = (
                    milestone is not None and milestone_tranche != body_tranche
                )
                if wrong_labels or milestone_wrong:
                    reasons = [f"label T{n}" for n in wrong_labels]
                    if milestone_wrong:
                        if milestone_tranche is None:
                            reasons.append(
                                f"milestone {milestone!r} (not a T<n> tranche milestone)"
                            )
                        else:
                            reasons.append(f"milestone T{milestone_tranche}")
                    reports.append(
                        {
                            "rule": "G7",
                            "number": number,
                            "title": title,
                            "why": (
                                f"Programme Tranche is T{body_tranche} but "
                                + ", ".join(reasons)
                            ),
                            "data": {
                                "body_tranche": body_tranche,
                                "label_tranches": label_tranches,
                                "wrong_labels": wrong_labels,
                                "project_labels": project_labels,
                                "project_record": bool(projects),
                                "milestone": milestone,
                                "milestone_tranche": milestone_tranche,
                            },
                        }
                    )

        if state == "OPEN" and unit:
            # The derived tranche for a repair: body Programme row first, then label/milestone.
            derived_tranche = unit_tranche_number(body, labels, milestone, projects)
            if milestone is None:
                why_g4 = "open unit has no milestone (expected the tranche milestone T<n>)"
            elif milestone_tranche is None:
                why_g4 = (
                    f"open unit milestone {milestone!r} is not a T<n> tranche milestone"
                )
            else:
                why_g4 = None
            if why_g4 is not None:
                reports.append(
                    {
                        "rule": "G4",
                        "number": number,
                        "title": title,
                        "why": why_g4,
                        "data": {"tranche": derived_tranche, "milestone": milestone},
                    }
                )
            if not tranche_numbers_in_labels(labels):
                reports.append(
                    {
                        "rule": "G5",
                        "number": number,
                        "title": title,
                        "why": "open unit carries no T<n> tranche label",
                        "data": {"tranche": derived_tranche},
                    }
                )
            # A rollup parent must be an OPEN rollup issue; a unit directly under #784 is
            # reported by G9 instead (its move repair also unlinks it from #784).
            parent_issue = (
                issues_by_number.get(parent) if parent is not None else None
            )
            parent_is_open_rollup = (
                parent_issue is not None
                and is_rollup_issue(parent_issue)
                and issue_state(parent_issue) == "OPEN"
            )
            if not parent_is_open_rollup and parent != programme_issue:
                if parent is None:
                    why_g6 = (
                        "open unit has no rollup parent "
                        "(not a native sub-issue of a rollup)"
                    )
                else:
                    why_g6 = (
                        f"open unit parent #{parent} is not an open rollup issue "
                        "(a native sub-issue of a rollup is required)"
                    )
                reports.append(
                    {
                        "rule": "G6",
                        "number": number,
                        "title": title,
                        "why": why_g6,
                        "data": {"tranche": derived_tranche, "parent": parent},
                    }
                )

        if parent == programme_issue:
            if unit:
                unit_tranche = unit_tranche_number(body, labels, milestone, projects)
                reports.append(
                    {
                        "rule": "G9",
                        "number": number,
                        "title": title,
                        "why": f"unit is a direct child of programme issue #{programme_issue}",
                        "data": {
                            "parent": programme_issue,
                            "kind": "unit",
                            "tranche": unit_tranche,
                            "target_rollup": open_rollups.get(unit_tranche),
                        },
                    }
                )
            elif is_rollup_issue(issue) and state == "CLOSED":
                reports.append(
                    {
                        "rule": "G9",
                        "number": number,
                        "title": title,
                        "why": (
                            f"closed rollup is a direct child of programme issue "
                            f"#{programme_issue}"
                        ),
                        "data": {"parent": programme_issue, "kind": "closed-rollup"},
                    }
                )

    # G10 — every tranche has a rollup. Prefer the snapshot/tranche-table plan; fall back to the
    # tranche numbers the board's own units name.
    tranche_numbers: set[int] = set()
    table = tranche.get("tranche_table") if isinstance(tranche, dict) else None
    if isinstance(table, dict):
        for row in table.get("tranches") or []:
            if isinstance(row, dict):
                try:
                    tranche_numbers.add(int(row.get("number")))
                except (TypeError, ValueError):
                    pass
    if snapshot:
        for row in snapshot.get("tranches") or []:
            if isinstance(row, dict):
                try:
                    tranche_numbers.add(int(row.get("number")))
                except (TypeError, ValueError):
                    pass
    if not tranche_numbers:
        for issue in issues:
            if issue_state(issue) != "OPEN" or UNIT not in set(issue.get("labels") or []):
                continue
            body_tranche = programme_tranche_number(issue.get("body") or "")
            if body_tranche is not None:
                tranche_numbers.add(body_tranche)
            tranche_numbers.update(tranche_numbers_in_labels(issue.get("labels") or []))
            mill = milestone_tranche_number(issue_milestone_title(issue))
            if mill is not None:
                tranche_numbers.add(mill)
    tranche_states: dict[int, str] = {}
    for container in (table, snapshot):
        if isinstance(container, dict):
            rows = container.get("tranches") or []
            for row in rows:
                if isinstance(row, dict) and row.get("number") is not None:
                    try:
                        tranche_states[int(row["number"])] = str(row.get("state") or "").lower()
                    except (TypeError, ValueError):
                        pass
    for number in sorted(tranche_numbers):
        if number in open_rollups:
            continue
        closed_tranche = tranche_states.get(number, "") == "closed"
        # A closed tranche's rollup is normally closed with it (#1287 for T13): any rollup in
        # any state satisfies the "each tranche has a rollup" rule; an active tranche still
        # needs an open rollup to parent its units.
        if closed_tranche and number in rollups_any_state:
            continue
        reports.append(
            {
                "rule": "G10",
                "number": None,
                "ref": f"T{number}",
                "title": f"Tranche {number}",
                "why": (
                    f"tranche T{number} has no rollup issue"
                    if closed_tranche
                    else f"tranche T{number} has no open rollup issue"
                ),
                "data": {"tranche": number, "state": tranche_states.get(number)},
            }
        )

    # G11/G12 — snapshot reconciliation facts, report-only.
    recon_rows: list[dict] = []
    if snapshot:
        recon_rows = list(snapshot.get("tranche_reconciliation") or [])
    if not recon_rows and isinstance(table, dict):
        recon_rows = list(table.get("tranche_reconciliation") or [])
    for row in recon_rows:
        if not isinstance(row, dict):
            continue
        try:
            number = int(row.get("number"))
        except (TypeError, ValueError):
            continue
        declared = str(
            row.get("declared_state") or tranche_states.get(number) or ""
        ).lower()
        projects = row.get("projects") if isinstance(row.get("projects"), dict) else {}
        active = projects.get("active")
        try:
            active = int(active) if active is not None else None
        except (TypeError, ValueError):
            active = None
        if declared == "closed" and active:
            reports.append(
                {
                    "rule": "G11",
                    "number": None,
                    "ref": f"T{number}",
                    "title": f"Tranche {number}",
                    "why": (
                        f"closed tranche T{number} still carries {active} active project(s) "
                        "(reconciliation)"
                    ),
                    "data": {"tranche": number, "active": active, "projects": projects},
                }
            )
        if projects:
            status_keys = ("active", "archived", "closed", "draft", "paused")
            if all(key in projects for key in status_keys) and "total" in projects:
                try:
                    total = int(projects["total"])
                    count_sum = sum(int(projects[key]) for key in status_keys)
                except (TypeError, ValueError):
                    count_sum = total = None
                if total is not None and count_sum != total:
                    reports.append(
                        {
                            "rule": "G12",
                            "number": None,
                            "ref": f"T{number}",
                            "title": f"Tranche {number}",
                            "why": (
                                f"reconciliation status counts sum to {count_sum} but its "
                                f"total is {total}"
                            ),
                            "data": {
                                "tranche": number,
                                "sum": count_sum,
                                "total": total,
                            },
                        }
                    )
    return reports


def plan(issues, prs, branches, blocker_state, now, tranche=None, snapshot=None, governance=False):
    """Return (fixes, reports). Pure: every input is a plain value.

    `blocker_state(number)` is called at most once per distinct blocker and must return
    "open", "closed" or "missing". `tranche` is the resolved tranche context
    (`tranche_table`/`tranche_source`/`tranche_error`) for Rules P and R; absent, the parser
    keeps the field-only Programme check. With `governance=True` (or a `snapshot`), the
    G1-G12 programme structure reports run over all issues (open and closed) and all PRs
    (open, merged and closed); the state-machine rules A-D still run over open issues and
    open PRs only.
    """
    fixes, reports = [], []
    issues = list(issues)
    prs = list(prs)
    open_issues = [issue for issue in issues if issue_state(issue) == "OPEN"]
    open_prs = [
        pr
        for pr in prs
        if str(pr.get("state") or "OPEN").strip().upper() not in ("CLOSED", "MERGED")
    ]
    if governance or snapshot is not None:
        reports.extend(
            governance_reports(issues, prs, tranche=tranche, snapshot=snapshot)
        )
    for issue in open_issues:
        number = issue["number"]
        labels = set(issue["labels"])
        branch = branch_for(number, branches)
        pr = pr_for(number, open_prs)
        evidence = []
        if branch:
            evidence.append(f"branch `{branch}`")
        if pr:
            evidence.append(f"open PR #{pr['number']}")

        # Rule L: the status-label gap. Every deliverable carries `unit` and one `status:*`
        # label; a unit with no status label is invisible to `--label status:ready` pickup, and
        # a status label on a non-unit breaks label-driven board reports. Report only: never
        # let an earlier `continue` hide the gap, and never choose a state for the owner.
        statuses = status_labels(issue["labels"])
        if UNIT in labels and not statuses:
            reports.append(
                {
                    "rule": "L",
                    "number": number,
                    "title": issue["title"],
                    "why": (
                        f"`{UNIT}` issue carries no `status:*` label — invisible to "
                        f"`--label {READY}` pickup"
                    ),
                }
            )
        elif UNIT not in labels and statuses:
            reports.append(
                {
                    "rule": "L",
                    "number": number,
                    "title": issue["title"],
                    "why": (
                        "`status:*` label(s) on a non-unit issue (no `unit` label): "
                        + ", ".join(f"`{label}`" for label in statuses)
                    ),
                }
            )

        # Rule D also reports a duplicate lane: two live branches naming one issue mean two
        # sessions built the same card. Never claim it -- a human must say which branch is the
        # lane, and a claim made here would bless the duplicate. The report does NOT `continue`:
        # a duplicate branch is often also a blocked issue or a unit with a contract gap, and
        # the earlier `continue` hid those gaps (the rule L comment above says the same).
        matches = branches_for(number, branches)
        duplicate_lane = len(matches) >= 2
        if duplicate_lane:
            reports.append(
                {
                    "rule": "D",
                    "number": number,
                    "title": issue["title"],
                    "why": "duplicate live branches for this issue: "
                    + ", ".join(f"`{match}`" for match in matches),
                }
            )

        # Rule P: the programme context, resolved against the programme's tranche rows when a
        # tranche context is supplied. Forward-only: an issue created before the contract
        # changed is exempt (it gains the section at its next claim), and this rule never edits.
        # The placeholder tightening (#3285) is forward-only on its own date: a unit created
        # before it keeps the reading it was authored under. Computed before the fix branches so
        # a ready/blocked/duplicate-lane fix can never hide the gap.
        tranche_kwargs = tranche or {}
        if UNIT in labels and issue["created"].date() >= PROGRAMME_SINCE:
            gaps = programme_gaps(
                issue["body"],
                strict_values=issue["created"].date() >= contract.PROGRAMME_VALUES_SINCE,
                tranche_table=tranche_kwargs.get("tranche_table"),
                tranche_source=tranche_kwargs.get("tranche_source"),
                tranche_error=tranche_kwargs.get("tranche_error"),
            )
            if gaps:
                reports.append(
                    {
                        "rule": "P",
                        "number": number,
                        "title": issue["title"],
                        "why": "no `## Programme` section or empty field(s): " + ", ".join(gaps),
                    }
                )

        # Rule R: an open PR closing this issue is held to the issue-content contract by
        # `pr-contract` on/after DOR_GATE_SINCE, whether or not the issue carries `unit`.
        # Report the gap before the PR's own check reds on it (#3377 P4); it mirrors the
        # pr-contract DoR gate's tranche context and produced-gate issue-state lookup, and is
        # computed before the fix branches so no fix can hide it.
        if pr is not None:
            gaps = pr_contract_issue_gaps(
                issue, tranche=tranche, issue_state=blocker_state
            )
            if gaps:
                reports.append(
                    {
                        "rule": "R",
                        "number": number,
                        "title": issue["title"],
                        "why": (
                            f"open PR #{pr['number']} (head `{pr['head']}`) cannot pass "
                            "`pr-contract`; the issue-content contract has gaps: "
                            + ", ".join(gaps)
                        ),
                    }
                )

        # A ready issue whose body names an open blocked-by is not safe to claim. This runs
        # before the ready+evidence fix, so a branch or PR cannot turn a gated issue into a
        # claim. The block is cleared by rule B once every named blocker closes. A duplicate
        # lane is reported only: no rule-A fix is applied to it.
        if READY in labels and BLOCKED not in labels and not duplicate_lane:
            open_now = open_blockers(issue["body"], blocker_state)
            if open_now:
                fixes.append(
                    {
                        "rule": "A",
                        "number": number,
                        "title": issue["title"],
                        "to_blocked": True,
                        "blockers": open_now,
                        "evidence": [f"#{blocker} open" for blocker in open_now],
                    }
                )
                continue

        if READY in labels and evidence and not duplicate_lane:
            fixes.append(
                {
                    "number": number,
                    "title": issue["title"],
                    "branch": branch,
                    "pr": pr["number"] if pr else None,
                    "evidence": evidence,
                    # `status:blocked` is not claimable. When an issue somehow carries both, the
                    # dangerous label is `ready`: remove it, and leave the block exactly as it is
                    # rather than producing an issue with two state labels.
                    "blocked": BLOCKED in labels,
                }
            )
            continue

        if BLOCKED in labels:
            plain_blockers = blockers_of(issue["body"])
            if not plain_blockers:
                open_deps = [
                    blocker
                    for blocker in dependency_blockers(issue["body"])
                    if blocker_state(blocker) == "open"
                ]
                why = f"`{BLOCKED}` with no line starting `Blocker: #N`"
                if open_deps:
                    named_deps = ", ".join(f"#{blocker}" for blocker in open_deps)
                    why += (
                        f"; the Dependencies table names open blocked-by {named_deps} — "
                        "add a plain `Blocker: #N` line naming the open issue"
                    )
                reports.append(
                    {
                        "rule": "B",
                        "number": number,
                        "title": issue["title"],
                        "why": why,
                    }
                )
                continue
            # The typed `blocked-by` rows gate exactly as a `Blocker:` line does. Release only
            # when EVERY named blocker -- both shapes -- is positively closed, so a dependency
            # row cannot release a block that rule A then re-blocks (a flip-flop).
            blockers = all_blockers(issue["body"])
            states = {blocker: blocker_state(blocker) for blocker in blockers}
            named = ", ".join(f"#{b} {s}" for b, s in states.items())
            # A block is real while ANY named blocker is open.
            if any(state == "open" for state in states.values()):
                continue
            # A missing number is a typo or a transferred issue, not proof of closure; an
            # unknown state is a lookup that failed. Neither may release work, and the
            # missing case is reported because its fix is a body edit, not a wait.
            if any(state == "missing" for state in states.values()):
                reports.append(
                    {
                        "rule": "B",
                        "number": number,
                        "title": issue["title"],
                        "why": f"not released; a named blocker cannot be proven closed ({named})",
                    }
                )
                continue
            if any(state == "unknown" for state in states.values()):
                reports.append(
                    {
                        "rule": "B",
                        "number": number,
                        "title": issue["title"],
                        "why": (
                            "not released; a named blocker's state could not be "
                            f"determined ({named})"
                        ),
                    }
                )
                continue
            # Every named blocker is positively closed. Releasing a stale block is mechanical;
            # releasing a claim is still a human decision.
            if CLAIMED in labels:
                reports.append(
                    {
                        "rule": "B",
                        "number": number,
                        "title": issue["title"],
                        "why": (
                            f"every named blocker is closed ({named}), but the issue is "
                            f"`{CLAIMED}`; not released"
                        ),
                    }
                )
                continue
            fixes.append(
                {
                    "rule": "B",
                    "release": True,
                    "number": number,
                    "title": issue["title"],
                    "evidence": [
                        f"#{blocker} {state}" for blocker, state in states.items()
                    ],
                    # The release clears the `## Claim` block before the label moves, so the
                    # body no longer names the branch a previous claim pushed.
                    "body": issue["body"],
                }
            )
            continue

        if CLAIMED in labels and not evidence:
            age = now - issue["updated"]
            if age > dt.timedelta(hours=STALE_CLAIM_HOURS):
                hours = int(age.total_seconds() // 3600)
                reports.append(
                    {
                        "rule": "C",
                        "number": number,
                        "title": issue["title"],
                        "why": (
                            f"`{CLAIMED}` with no branch, no open PR, and no update in {hours} h"
                        ),
                    }
                )

    return fixes, reports


def comment_for(fix) -> str:
    """One comment per fix: what moved, on what evidence, and why it is not a mistake."""
    if fix.get("blocked"):
        head = (
            "Board contract check: the `status:ready` label is removed; the issue keeps "
            "`status:blocked`."
        )
    else:
        head = "Board contract check: `status:ready` -> `status:claimed`."
    return (
        f"{head}\n"
        "\n"
        f"This issue was labelled `{READY}` while {' and '.join(fix['evidence'])} "
        "proved the work is live. `docs/plans/03-DELIVERY.md` § \"Labels and states\" "
        f"defines `{READY}` as *open, no live branch, no linked PR — safe to claim*, so the "
        "label invited a second branch on work that already exists.\n"
        "\n"
        "Restored automatically by `scripts/ci/board.py`; no human action is needed. The "
        "issue is not free to claim."
    )


def release_comment_for(fix) -> str:
    """The release comment names the evidence that retired the block, not just the move."""
    named = ", ".join(fix["evidence"])
    return (
        f"Board contract check: `{BLOCKED}` -> `{READY}`.\n"
        "\n"
        f"Every issue named on this issue's `Blocker:` line is closed: {named}. "
        f"`docs/plans/03-DELIVERY.md` § \"Labels and states\" defines `{BLOCKED}` as the body "
        "carrying a plain `Blocker: #N` naming an OPEN issue, so the block no longer holds.\n"
        "\n"
        "Released automatically by `scripts/ci/board.py`; no human action is needed. The "
        "issue is free to claim."
    )


def blocked_comment_for(fix) -> str:
    """The block comment names the open blocker and why a ready issue is not claimable."""
    named = ", ".join(fix["evidence"])
    return (
        f"Board contract check: `{READY}` -> `{BLOCKED}`.\n"
        "\n"
        f"This issue was labelled `{READY}` while a named dependency is open: {named}. "
        f"`docs/plans/03-DELIVERY.md` § \"Labels and states\" defines `{READY}` as safe to "
        "claim, and a ready issue is not claimable while a `blocked-by` is open.\n"
        "\n"
        "Moved automatically by `scripts/ci/board.py`; no human action is needed. The issue "
        "returns to `status:ready` when every named blocker is closed."
    )


# --------------------------------------------------------------------------- inputs


def gh(*args: str) -> str:
    proc = subprocess.run(["gh", *args], capture_output=True, text=True)
    if proc.returncode != 0:
        raise RuntimeError(f"gh {' '.join(args)} failed: {proc.stderr.strip()}")
    return proc.stdout


def parse_ts(value: str) -> dt.datetime:
    return dt.datetime.fromisoformat(value.replace("Z", "+00:00"))


def load_issues(repo: str):
    raw = json.loads(
        gh(
            "issue", "list", "--repo", repo, "--state", "open", "--limit", LIMIT,
            "--json", "number,title,labels,createdAt,updatedAt,body",
        )
    )
    return [
        {
            "number": item["number"],
            "title": item["title"],
            "labels": [label["name"] for label in item["labels"]],
            "created": parse_ts(item["createdAt"]),
            "updated": parse_ts(item["updatedAt"]),
            "body": item.get("body") or "",
        }
        for item in raw
    ]


def load_prs(repo: str):
    raw = json.loads(
        gh(
            "pr", "list", "--repo", repo, "--state", "open", "--limit", LIMIT,
            "--json", "number,headRefName,closingIssuesReferences,updatedAt",
        )
    )
    return [
        {
            "number": item["number"],
            "head": item["headRefName"],
            "closes": [ref["number"] for ref in item.get("closingIssuesReferences") or []],
            # Rule D's idle age reads this; the requested field is on the same call, not a
            # second network call. Absent is tolerated so hand-built fixtures stay valid.
            "updatedAt": parse_ts(item["updatedAt"]) if item.get("updatedAt") else None,
        }
        for item in raw
    ]


def _issue_from_gh(item: dict) -> dict:
    """One GitHub issue payload normalised for the board's open and governance rules."""
    created = item.get("createdAt")
    updated = item.get("updatedAt")
    milestone = item.get("milestone")
    if isinstance(milestone, dict):
        milestone = milestone.get("title")
    parent = item.get("parent")
    if isinstance(parent, dict):
        parent = parent.get("number")
    return {
        "number": int(item["number"]),
        "title": item.get("title") or f"issue {item['number']}",
        "labels": [
            label.get("name") if isinstance(label, dict) else str(label)
            for label in (item.get("labels") or [])
        ],
        "created": parse_ts(created) if created else None,
        "updated": parse_ts(updated) if updated else None,
        "body": item.get("body") or "",
        "state": str(item.get("state") or "OPEN").upper(),
        "milestone": milestone,
        "parent": parent,
    }


def load_all_issues(repo: str) -> list[dict]:
    """Every open and closed issue with state, milestone and sub-issue parent (read-only)."""
    raw = json.loads(
        gh(
            "issue", "list", "--repo", repo, "--state", "all", "--limit", GOVERNANCE_LIMIT,
            "--json", "number,title,labels,createdAt,updatedAt,body,state,milestone,parent",
        )
    )
    return [_issue_from_gh(item) for item in raw]


def load_all_prs(repo: str) -> list[dict]:
    """Every open, merged and closed PR with its closing references (read-only)."""
    raw = json.loads(
        gh(
            "pr", "list", "--repo", repo, "--state", "all", "--limit", GOVERNANCE_LIMIT,
            "--json", "number,headRefName,closingIssuesReferences,updatedAt,state,mergedAt",
        )
    )
    return [
        {
            "number": item["number"],
            "head": item.get("headRefName") or "",
            "closes": [
                ref["number"] for ref in (item.get("closingIssuesReferences") or [])
            ],
            "updatedAt": parse_ts(item["updatedAt"]) if item.get("updatedAt") else None,
            "state": str(item.get("state") or "OPEN").upper(),
        }
        for item in raw
    ]


def load_branches() -> list[str]:
    proc = subprocess.run(
        ["git", "ls-remote", "--heads", "origin"], capture_output=True, text=True
    )
    if proc.returncode != 0:
        raise RuntimeError(f"git ls-remote failed: {proc.stderr.strip()}")
    marker = "refs/heads/"
    return [line.split(marker, 1)[1] for line in proc.stdout.splitlines() if marker in line]


# GraphQL aliases per state query. GitHub charges one point for the whole query (measured
# 2026-12-30), where the REST loop it replaces spent one request per lane.
LANE_STATE_BATCH = 100


def lane_state_query(repo: str, numbers) -> str:
    """One GraphQL query for the state of every number. An issue and a pull request share the
    number space and REST answered for both, so this does too."""
    owner, name = repo.split("/", 1)
    fields = " ".join(
        f"n{number}: issueOrPullRequest(number: {number}) "
        "{ ... on Issue { state } ... on PullRequest { state } }"
        for number in numbers
    )
    return (
        f"query {{ repository(owner: {json.dumps(owner)}, name: {json.dumps(name)}) "
        f"{{ {fields} }} }}"
    )


def closed_in_payload(raw: str, numbers) -> set[int]:
    """The numbers the state query's answer names as closed (a merged PR is closed, as in REST).

    A null alias is an unknown number: not evidence of closure, so it is not returned. An answer
    without a `repository` object says nothing about any lane and raises.
    """
    try:
        repository = (json.loads(raw).get("data") or {}).get("repository")
    except (json.JSONDecodeError, AttributeError):
        repository = None
    if not isinstance(repository, dict):
        raise RuntimeError("the lane state query returned no repository data")
    return {
        number
        for number in numbers
        if str((repository.get(f"n{number}") or {}).get("state")).upper() in ("CLOSED", "MERGED")
    }


def fetch_lane_states(query: str) -> str:
    """The raw answer. `gh` exits non-zero when one alias does not resolve but still prints the
    data for the others, so the payload decides, not the exit code."""
    proc = subprocess.run(
        ["gh", "api", "graphql", "-f", f"query={query}"], capture_output=True, text=True
    )
    if not proc.stdout.strip():
        raise RuntimeError(f"the lane state query failed: {proc.stderr.strip()}")
    return proc.stdout


def closed_lane_numbers(repo: str, numbers, open_numbers, fetch=fetch_lane_states) -> set[int]:
    """Lane numbers whose issue is POSITIVELY closed -- residue, not a claim.

    A number the caller already knows to be open costs nothing; the rest are read in one query
    per `LANE_STATE_BATCH`. This was one REST process per lane: 69 lookups took 59 s of a 65 s
    count on 2026-12-30, past the branch guard's 20 s, so the cap was not enforced. An unknown
    number is not evidence of closure: the lane stays counted. A query that fails as a whole
    raises RuntimeError, because counting every residue branch as a lane would refuse claims on
    an invented number.
    """
    unknown = sorted({number for number in numbers if number not in open_numbers})
    closed: set[int] = set()
    for start in range(0, len(unknown), LANE_STATE_BATCH):
        batch = unknown[start : start + LANE_STATE_BATCH]
        closed |= closed_in_payload(fetch(lane_state_query(repo, batch)), batch)
    return closed


def blocker_states(repo: str):
    """One REST lookup per distinct blocker, memoised. REST, never GraphQL: the budget is
    shared per account and `gh`'s GraphQL is what empties it."""
    cache: dict[int, str] = {}

    def state(number: int) -> str:
        if number not in cache:
            proc = subprocess.run(
                ["gh", "api", f"repos/{repo}/issues/{number}", "--jq", ".state"],
                capture_output=True,
                text=True,
            )
            # "unknown" is not "missing": a lookup that failed is not evidence that the blocker
            # closed. Rule B releases only on a positively closed set; a missing or unknown
            # blocker is reported and never released.
            cache[number] = proc.stdout.strip().lower() if proc.returncode == 0 else "unknown"
        return cache[number]

    return state


def claim_order_gaps(labels, sequencing_table) -> list[str]:
    """The ADR 0044 order gaps for a claim (`branch_model.order_verdict`); empty when in order.

    The project is resolved from the issue's labels — the one project-key label, else the
    project of a `wp:<uuid>` work-package label — and the order is the derived one: a project
    outside the authorised active tranche (when the sequencing gate is in force), a project
    whose project-level `needs` prerequisite is not complete, or a tranche whose
    `depends_on_tranches` prerequisite is not complete is refused with the gap named.
    """
    if not isinstance(sequencing_table, dict):
        return []
    names = sorted(
        {
            label.get("name") if isinstance(label, dict) else str(label)
            for label in labels or []
        }
        - {None, ""}
    )
    projects = [
        project for project in sequencing_table.get("projects") or [] if isinstance(project, dict)
    ]
    project_keys = {str(project.get("key")) for project in projects if project.get("key")}
    matches = sorted(name for name in names if name in project_keys)
    project_key: str | None = matches[0] if len(matches) == 1 else None
    if project_key is None:
        nodes = {
            str(node.get("id")): node
            for node in sequencing_table.get("wbs_nodes") or []
            if isinstance(node, dict) and node.get("id") is not None
        }
        projects_by_id = {
            str(project.get("id")): project
            for project in projects
            if project.get("id") is not None
        }
        for name in names:
            if not name.startswith("wp:"):
                continue
            node = nodes.get(name[3:])
            if node is None:
                continue
            owner = projects_by_id.get(str(node.get("project_id")))
            if owner is not None and owner.get("key"):
                project_key = str(owner.get("key"))
                break
    if project_key is None:
        return []
    tranche_number: int | None = None
    for row in sequencing_table.get("tranches") or []:
        if not isinstance(row, dict):
            continue
        try:
            number = int(row.get("number"))
        except (TypeError, ValueError):
            continue
        if any(
            str(project.get("key")) == project_key
            for project in branch_model.tranche_projects(sequencing_table, number)
        ):
            tranche_number = number
            break
    payload = branch_model.order_verdict(
        sequencing_table, project_key=project_key, tranche_number=tranche_number
    )
    return [f"`{gap['code']}`: {gap['message']}" for gap in payload.get("gaps") or []]


def claim_check(
    repo: str,
    number: int,
    override: str | None,
    tranche: dict | None = None,
    sequencing: dict | None = None,
) -> int:
    """`--claim-check N`: the WIP gate at claim time, over the same evidence as rule D.

    Loads the board exactly as the report does -- `load_issues`, `load_prs`, `load_branches`
    and `active_lanes` -- so the gate and the queue cannot disagree about what a lane is. A
    lane whose issue is closed is residue, not a claim, and is excluded before the count. A
    board that cannot be read is exit 2, never an assumed pass. The verdict and its message are
    `claim_verdict`'s; an admitted override prints its reason for the claim comment.

    The readiness verdict is read FIRST (#2472): an unready unit is refused with its gaps before
    the cap is consulted, because claiming it needs a repair, not a lane slot.

    `BOARD_CLAIM_ISSUE_JSON` and `BOARD_LANE_COUNT_JSON` are the documented test/emergency paths
    (the fixture matrix is offline), in the same spirit as `WIP_LANE_COUNT`.
    """
    pinned = os.environ.get("BOARD_CLAIM_ISSUE_JSON", "").strip()
    try:
        raw = (
            json.loads(pinned)
            if pinned
            else json.loads(
                gh(
                    "issue", "view", str(number), "--repo", repo,
                    "--json", "number,labels,createdAt,body",
                )
            )
        )
    except (RuntimeError, json.JSONDecodeError) as error:
        print(f"board: {error}", file=sys.stderr)
        return 2
    try:
        guard_issues = (
            open_package_issues(repo)
            if parse_ts(raw["createdAt"]).date() >= contract.QUEUE_GUARD_SINCE
            else None
        )
    except (RuntimeError, json.JSONDecodeError) as error:
        print(f"board: {error}", file=sys.stderr)
        return 2
    ready_code, gaps, message = readiness_verdict(
        repo,
        raw,
        check_blockers=True,
        tranche=tranche,
        open_issues=guard_issues,
        sequencing=sequencing,
        claim=True,
    )
    if ready_code != 0:
        print(message, file=sys.stderr if ready_code == 2 else sys.stdout)
        return ready_code
    # ADR 0044: the order of execution at claim time (project-level needs + tranche order),
    # derived from the programme record by branch_model.order_verdict.
    order_gaps = claim_order_gaps(raw.get("labels") or [], (sequencing or {}).get("sequencing_table"))
    if order_gaps:
        print(f"#{number}: not ready — out of order: {', '.join(order_gaps)}")
        return 1
    pinned_lanes = os.environ.get("BOARD_LANE_COUNT_JSON", "").strip()
    if pinned_lanes:
        try:
            data = json.loads(pinned_lanes)
            lanes = [int(ref.lstrip("#")) for ref in data.get("lanes", []) if str(ref).strip("#").isdigit()]
        except (json.JSONDecodeError, AttributeError) as error:
            print(f"board: {error}", file=sys.stderr)
            return 2
        code, message = claim_verdict(number, lanes, override)
        print(message, file=sys.stderr if code == 2 else sys.stdout)
        return code
    try:
        issues = load_issues(repo)
        prs = load_prs(repo)
        branches = load_branches()
        candidates = active_lanes(branches, prs)
        closed = closed_lane_numbers(repo, candidates, {issue["number"] for issue in issues})
    except (RuntimeError, json.JSONDecodeError) as error:
        print(f"board: {error}", file=sys.stderr)
        return 2
    code, message = claim_verdict(
        number, [*active_lanes(branches, prs, closed), *wp_lane_refs(branches, prs)], override
    )
    print(message, file=sys.stderr if code == 2 else sys.stdout)
    return code


def lane_count(repo: str) -> int:
    """`--lane-count`: the lane evidence as one JSON object, read-only.

    The same evidence and `active_lanes` as `--claim-check`, so the branch claim guard and the
    claim gate cannot disagree. The open issue list (with every body) is not loaded: the state
    query answers for every lane, open or closed. The two listings run side by side. A lane whose issue is closed is residue, not a claim: it is
    excluded from `count` and named in `residue` (branch refs) so the reaper can find it. A
    board that cannot be read is exit 2, never a silently small count.
    """
    try:
        with ThreadPoolExecutor(max_workers=2) as pool:
            pending_prs = pool.submit(load_prs, repo)
            pending_branches = pool.submit(load_branches)
            prs, branches = pending_prs.result(), pending_branches.result()
        closed = closed_lane_numbers(repo, active_lanes(branches, prs), ())
    except (RuntimeError, json.JSONDecodeError) as error:
        print(f"board: {error}", file=sys.stderr)
        return 2
    lanes = active_lanes(branches, prs, closed)
    wp_lanes = wp_lane_refs(branches, prs)
    state = wip.cap_state(len(lanes) + len(wp_lanes))
    print(
        json.dumps(
            {
                "schema": "lane-count/v1",
                "cap": state["cap"],
                "count": state["count"],
                "at_cap": state["at_cap"],
                "over": state["over"],
                "lanes": [f"#{number}" for number in lanes] + wp_lanes,
                "residue": residue_refs(branches, prs, closed),
            }
        )
    )
    return 0


def load_tranche_table(source: str) -> tuple[dict | None, str | None]:
    """Read the rendered programme snapshot or an explicit tranche table at SOURCE.

    Returns `(table, None)` on success and `(None, reason)` on any read, parse or shape error.
    The parser stays pure: this function is the only I/O, and its result is passed to
    `issue_contract.programme_gaps`. The accepted shape is the snapshot's object carrying
    `tranches` (required), `tranche_reviews` and `tranche_reconciliation` (optional arrays), or
    a bare JSON array of tranche rows.
    """
    path = Path(source)
    if not path.is_absolute():
        path = REPO_ROOT / path
    try:
        raw = path.read_text(encoding="utf-8")
    except OSError as error:
        return None, error.strerror or str(error)
    try:
        data = json.loads(raw)
    except json.JSONDecodeError as error:
        return None, f"invalid JSON at line {error.lineno}: {error.msg}"
    if isinstance(data, list):
        data = {"tranches": data}
    if not isinstance(data, dict):
        return None, "not a JSON object or array of tranches"
    tranches = data.get("tranches")
    if not isinstance(tranches, list):
        return None, "no `tranches` array"
    reviews = data.get("tranche_reviews")
    if reviews is None:
        reviews = data.get("reviews", [])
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


def tranche_context(source: str | None) -> dict | None:
    """Resolve a configured tranche source into the parser's keyword arguments.

    `None` means no source was configured (the legacy field-only check). A configured source is
    always resolved: an unreadable one yields a `None` table with its source label and error, so
    the contract gap fails closed naming the source.
    """
    if source is None:
        return None
    table, error = load_tranche_table(source)
    return {"tranche_table": table, "tranche_source": source, "tranche_error": error}


def online_tranche_context(explicit: dict | None) -> dict | None:
    """The one tranche context every online readiness mode uses (conveyor#3328).

    An explicit `--tranche-table` wins; otherwise the rendered programme snapshot at
    `DEFAULT_TRANCHE_SOURCE` is resolved once and passed to `--dor`, `--claim-check`,
    `--branch-claim`, `--not-ready`, `--dor-metrics` and `--contract` alike, so a unit can
    never be ready for one of them and not the others.
    """
    if explicit is not None:
        return explicit
    return tranche_context(DEFAULT_TRANCHE_SOURCE)


def sequencing_context(source: str | None) -> dict | None:
    """Resolve a sequencing source (snapshot directory or combined table) for the parser.

    `None` keeps the pre-sequencing behaviour (no sequencing check). A configured source that
    is unreadable yields a `None` table with its source and error so the gate fails closed
    naming the source, exactly like the tranche context.
    """
    if source is None:
        return None
    table, error = sequencing_rules.load_sequencing_table(source)
    return {
        "sequencing_table": table,
        "sequencing_source": source,
        "sequencing_error": error,
    }


def online_sequencing_context(explicit: dict | None) -> dict:
    """The one sequencing context every online readiness mode uses.

    An explicit `--sequencing-table` wins; otherwise the rendered programme snapshot at
    `DEFAULT_SEQUENCING_SOURCE` is resolved once and passed to `--dor`, `--claim-check`,
    `--branch-claim`, `--not-ready`, `--dor-metrics` and `--contract` alike, so a unit can never
    be ready for one of them and not the others.
    """
    if explicit is not None:
        return explicit
    return sequencing_context(DEFAULT_SEQUENCING_SOURCE) or {}


def with_named_package(
    repo: str, body: str, open_issues: list[dict] | None, issue_state=None, issue_labels=None
) -> list[dict] | None:
    """The open queue plus the work-package anchor that the unit's Package row names.

    The queue holds the open `unit` issues; an anchor carries `work-package` and usually not
    `unit`, so it is looked up by its number (from the bundle when that answers the facts).
    A lookup that fails adds nothing, and the row stays refused.
    """
    declared = (contract.package_declaration(body) or "").strip().strip("`").strip()
    link = contract.PACKAGE_LINK_RE.match(declared)
    if open_issues is None or not link:
        return open_issues
    number = int(link.group(1))
    if any(int(item.get("number", -1)) == number for item in open_issues):
        return open_issues
    if issue_state and issue_labels:
        is_open, labels = issue_state(number) == "open", issue_labels(number)
    elif os.environ.get("BOARD_OPEN_UNITS_JSON", "").strip():
        return open_issues
    else:
        try:
            row = json.loads(gh("api", f"repos/{repo}/issues/{number}"))
        except (RuntimeError, json.JSONDecodeError):
            return open_issues
        is_open = row.get("state") == "open" and "pull_request" not in row
        labels = contract.normalize_labels(row.get("labels"))
    if is_open and contract.WORK_PACKAGE_LABEL in labels:
        return [*open_issues, {"number": number}]
    return open_issues


def readiness_verdict(
    repo: str,
    raw: dict,
    check_blockers: bool = False,
    tranche: dict | None = None,
    open_issues: list[dict] | None = None,
    sequencing: dict | None = None,
    claim: bool = False,
    branch_ref: str | None = None,
    issue_state=None,
    issue_labels=None,
) -> tuple[int, list[str], str]:
    """The forward-only readiness verdict over one issue payload: (code, gaps, message).

    `--dor`, `--contract` and `--claim-check` all read this one derivation, so a unit can never
    be ready for one of them and not the others. `tranche` is a resolved `tranche_context`;
    absent, the parser keeps its field-only Programme check. `claim=True` is the claim moment
    (a task issue may not own a branch/PR); `branch_ref` feeds a `wp/<key>-<wp8>-<slug>`
    branch's work-package identity into the same checks when the issue has no `wp:` label.
    `issue_state` answers blocker states offline (`--bundle`); absent, they are read with `gh`.
    `issue_labels` does the same for the issue that the Package row names.
    """
    number = raw["number"]
    label_names = contract.normalize_labels(raw.get("labels"))
    labels = set(label_names)
    created = parse_ts(raw["createdAt"]).date()
    body = raw.get("body") or ""
    seq_kwargs = sequencing or {}
    if contract.TASK_LABEL in labels or contract.WORK_PACKAGE_LABEL in labels:
        # ADR 0043: a work-package anchor is the claimable WP unit and a task is a nested commit
        # on the work-package PR; neither is a `unit` delivery issue, and both are the new
        # structure whatever their creation date (the 289 anchors were created 2026-12-26,
        # before LINEAGE_SINCE, and are not legacy units). The anchor is exempt from the
        # unit-issue content contract; its four delivery artefacts live on the work-package PR.
        structure_gaps = contract_gaps(
            body,
            labels=label_names,
            sequencing_table=seq_kwargs.get("sequencing_table"),
            sequencing_source=seq_kwargs.get("sequencing_source"),
            sequencing_error=seq_kwargs.get("sequencing_error"),
            current=number,
            claim=claim,
        )
        if structure_gaps:
            return 1, structure_gaps, f"#{number}: not ready — {', '.join(structure_gaps)}"
        if contract.TASK_LABEL in labels:
            return 0, [], (
                f"#{number}: task issue nested under its work package; no delivery-unit contract."
            )
        return 0, [], (
            f"#{number}: work-package anchor; ready to claim — the four delivery artefacts "
            "live on the project PR."
        )
    if UNIT not in labels:
        return 0, [], f"#{number}: not a `{UNIT}` issue; no Programme requirement."
    if created < PROGRAMME_SINCE:
        return 0, [], (
            f"#{number}: created {created}, before {PROGRAMME_SINCE}; exempt (forward-only)."
        )
    lineage_on = created >= contract.LINEAGE_SINCE
    effective_labels = list(label_names)
    if branch_ref and not contract.wp_label_ids(effective_labels):
        # Only without a label: the label is the full id, the branch wp8 may be another's.
        for wp_id in sequencing_rules.wp_ids_from_branch(
            branch_ref, seq_kwargs.get("sequencing_table")
        ):
            effective_labels.append(f"wp:{wp_id}")
    require_produced_gates = created >= contract.PRODUCED_GATE_SINCE
    cached_states = None

    def acceptance_state(blocker: int) -> str:
        nonlocal cached_states
        if cached_states is None:
            cached_states = issue_state or blocker_states(repo)
        return cached_states(blocker)

    tranche_kwargs = tranche or {}
    gaps = contract_gaps(
        body,
        require_invest=created >= INVEST_SINCE,
        require_story=story_required(created, number),
        require_routes=created >= ROUTE_SINCE,
        require_produced_gates=require_produced_gates,
        strict_programme_values=created >= contract.PROGRAMME_VALUES_SINCE,
        require_package=created >= contract.QUEUE_GUARD_SINCE,
        open_issues=with_named_package(repo, body, open_issues, issue_state, issue_labels),
        current=number,
        issue_state=acceptance_state if require_produced_gates else None,
        tranche_table=tranche_kwargs.get("tranche_table"),
        tranche_source=tranche_kwargs.get("tranche_source"),
        tranche_error=tranche_kwargs.get("tranche_error"),
        labels=effective_labels,
        sequencing_table=seq_kwargs.get("sequencing_table"),
        sequencing_source=seq_kwargs.get("sequencing_source"),
        sequencing_error=seq_kwargs.get("sequencing_error"),
        require_lineage=lineage_on,
        claim=claim,
    )
    if gaps:
        return 1, gaps, f"#{number}: not ready — {', '.join(gaps)}"
    # The content contract is complete, but a ready issue that names an open blocked-by is not
    # claimable: rule A would move it to `status:blocked`, so the pickup gate must refuse it.
    if check_blockers and READY in labels:
        open_now = open_blockers(body, issue_state or blocker_states(repo))
        if open_now:
            named = ", ".join(f"#{blocker} open" for blocker in open_now)
            gap = f"an open blocker: {named}"
            return 1, [gap], f"#{number}: not ready — {gap}"
    return (
        0,
        [],
        f"#{number}: the Programme, INVEST, acceptance and story contract is complete; ready.",
    )


def contract_json(number: int, gaps: list[str], at: dt.datetime | None = None) -> dict:
    """The `unit-contract/v1` record the CLI prints and the not-ready comment carries."""
    moment = at or dt.datetime.now(dt.timezone.utc)
    return {
        "schema": CONTRACT_SCHEMA,
        "issue": number,
        "ready": not gaps,
        "gaps": list(gaps),
        "at": moment.replace(microsecond=0).isoformat().replace("+00:00", "Z"),
    }


def open_unit_issues(repo: str) -> list[dict]:
    """Every open `unit` issue with the fields the contract parser reads, in one API call.

    `--not-ready` and `--dor-metrics` are read-only instruments over the queue; neither may cost
    one request per issue, so the body comes from the list call (`--limit 200`, above the queue).
    `BOARD_OPEN_UNITS_JSON` pins the queue for the fixture matrix (offline tests and previews).
    """
    pinned = os.environ.get("BOARD_OPEN_UNITS_JSON", "").strip()
    if pinned:
        return json.loads(pinned)
    return json.loads(
        gh(
            "issue", "list", "--repo", repo, "--state", "open", "--label", UNIT,
            "--limit", "200", "--json", "number,title,labels,createdAt,body",
        )
    )


def open_package_issues(repo: str) -> list[dict]:
    """Every open unit issue and work-package anchor the Package guard may join.

    A work-package anchor carries `work-package` + `wp:<uuid>` rather than the legacy `unit`
    label, so the queue-regeneration package guard must read both label sets; the platform
    lane and readiness counts keep using `open_unit_issues` (units only).
    """
    pinned = os.environ.get("BOARD_OPEN_UNITS_JSON", "").strip()
    if pinned:
        return json.loads(pinned)
    rows: list[dict] = []
    seen: set[int] = set()
    for label in (UNIT, contract.WORK_PACKAGE_LABEL):
        for row in json.loads(
            gh(
                "issue", "list", "--repo", repo, "--state", "open", "--label", label,
                "--limit", "200", "--json", "number,title,labels,createdAt,body",
            )
        ):
            number = row.get("number")
            if isinstance(number, int) and number not in seen:
                seen.add(number)
                rows.append(row)
    return rows


def not_ready_rows(
    repo: str, tranche: dict | None = None, sequencing: dict | None = None
) -> list[dict]:
    """The open units whose contract has gaps, cheapest-to-repair first (#2472).

    `readiness_verdict` with `check_blockers=False`: an open blocker is a dependency fact, not a
    repair this queue orders. The sort is by gap count, then issue number, so the next readiness
    action is the top row rather than whichever number a session happened to open.
    """
    rows: list[dict] = []
    issues = open_unit_issues(repo)
    for issue in issues:
        code, gaps, _ = readiness_verdict(
            repo, issue, tranche=tranche, open_issues=issues, sequencing=sequencing
        )
        if code == 1:
            rows.append({"issue": issue["number"], "title": issue["title"], "gaps": gaps})
    rows.sort(key=lambda row: (len(row["gaps"]), row["issue"]))
    return rows


def gap_family(gap: str) -> str:
    """The criterion a gap belongs to, for the histogram that improves the DoR itself.

    A criterion that dominates the histogram is either badly written or missing a deterministic
    repair (`ready_repair.py`); the count is what makes that visible instead of anecdotal.
    """
    lowered = gap.lower()
    if "programme" in lowered and "rows" in lowered:
        return "programme-rows"
    if "section" in lowered:
        return "missing-section"
    if lowered.startswith("the dor") or "invest" in lowered:
        return "invest-dor"
    if lowered.startswith("the dod") or "dod row" in lowered:
        return "dod"
    if "story" in lowered:
        return "story"
    if "scenario" in lowered or "verify:" in lowered:
        return "acceptance"
    if "blocker" in lowered:
        return "blocker"
    return "other"


def not_ready_queue(
    repo: str,
    as_json: bool = False,
    tranche: dict | None = None,
    sequencing: dict | None = None,
) -> int:
    """`--not-ready`: print the readiness queue, ordered by fewest gaps."""
    try:
        rows = not_ready_rows(repo, tranche=tranche, sequencing=sequencing)
    except (RuntimeError, json.JSONDecodeError) as error:
        print(f"board: {error}", file=sys.stderr)
        return 2
    if as_json:
        print(json.dumps({"schema": "unit-not-ready/v1", "count": len(rows), "units": rows}))
        return 0
    if not rows:
        print("no open unit has a contract gap")
        return 0
    for row in rows:
        print(f"#{row['issue']}  {len(row['gaps'])} gap(s)  {row['title']}")
        for gap in row["gaps"]:
            print(f"    - {gap}")
    return 0


def dor_metrics(
    repo: str,
    as_json: bool = False,
    tranche: dict | None = None,
    sequencing: dict | None = None,
) -> int:
    """`--dor-metrics`: the readiness measure the DoR is improved against (CMMI-5, #2472).

    Reads the open unit queue once and reports the ready/not-ready split and the gap histogram.
    It is a measure of the queue as it stands, not a history: time-to-ready would need every
    verdict retained, and the not-ready comment is removed when the body is complete.
    """
    try:
        issues = open_unit_issues(repo)
    except (RuntimeError, json.JSONDecodeError) as error:
        print(f"board: {error}", file=sys.stderr)
        return 2
    histogram: dict[str, int] = {}
    not_ready = 0
    for issue in issues:
        code, gaps, _ = readiness_verdict(
            repo, issue, tranche=tranche, open_issues=issues, sequencing=sequencing
        )
        if code != 1:
            continue
        not_ready += 1
        for family in {gap_family(gap) for gap in gaps}:
            histogram[family] = histogram.get(family, 0) + 1
    report = {
        "schema": "unit-readiness-metrics/v1",
        "units": len(issues),
        "ready": len(issues) - not_ready,
        "not_ready": not_ready,
        "gap_histogram": dict(sorted(histogram.items(), key=lambda item: (-item[1], item[0]))),
    }
    if as_json:
        print(json.dumps(report))
        return 0
    print(f"open units: {report['units']}  ready: {report['ready']}  not ready: {not_ready}")
    for family, count in report["gap_histogram"].items():
        print(f"  {family}: {count}")
    return 0


def check_dor(
    repo: str,
    number: int,
    as_json: bool = False,
    tranche: dict | None = None,
    sequencing: dict | None = None,
    bundle_path: str | None = None,
) -> int:
    """`--dor N`: the Definition-of-ready half of the contract, for the pickup gate.

    Exit 1 names the missing section/fields; exit 0 means the issue may be claimed on this
    rule. Forward-only: an issue created before PROGRAMME_SINCE is exempt, the INVEST/DoD rows
    start at INVEST_SINCE, the per-scenario evidence at DOD_EVIDENCE_SINCE, and the
    story/Gherkin shape starts at STORY_SINCE (minus STORY_EXEMPT); a non-unit issue has no
    requirement. `bundle_path` answers every fact from one JSON file and calls no `gh` (#4588).
    """
    if bundle_path is not None:
        try:
            bundle = contract_bundle.Bundle.load(bundle_path, repo)
            raw = bundle.issue(number)
            guarded = parse_ts(raw["createdAt"]).date() >= contract.QUEUE_GUARD_SINCE
            code, gaps, message = readiness_verdict(
                repo,
                raw,
                check_blockers=True,
                tranche=tranche,
                open_issues=bundle.open_units() if guarded else None,
                sequencing=sequencing,
                issue_state=bundle.issue_state,
                issue_labels=bundle.issue_labels,
            )
        except (contract_bundle.MissingFact, ValueError) as error:
            print(f"board: bundle refused: {error}", file=sys.stderr)
            return 2
        print(json.dumps(contract_json(number, gaps if code == 1 else [])) if as_json else message)
        return code
    try:
        raw = json.loads(
            gh(
                "issue", "view", str(number), "--repo", repo,
                "--json", "number,labels,createdAt,body",
            )
        )
    except (RuntimeError, json.JSONDecodeError) as error:
        print(f"board: {error}", file=sys.stderr)
        return 2
    try:
        guard_issues = (
            open_package_issues(repo)
            if parse_ts(raw["createdAt"]).date() >= contract.QUEUE_GUARD_SINCE
            else None
        )
    except (RuntimeError, json.JSONDecodeError) as error:
        print(f"board: {error}", file=sys.stderr)
        return 2
    code, gaps, message = readiness_verdict(
        repo,
        raw,
        check_blockers=True,
        tranche=tranche,
        open_issues=guard_issues,
        sequencing=sequencing,
    )
    if as_json:
        print(json.dumps(contract_json(number, gaps if code == 1 else [])))
        return code
    print(message, file=sys.stderr if code == 2 else sys.stdout)
    return code


def contract_message(gaps: list[str], number: int = 0) -> str:
    """The one comment the event workflow posts (and later updates) on a not-ready body.

    The trailing machine block is the same `unit-contract/v1` record `--json` prints, so
    `--dor-metrics` reads the readiness history from the comments that already exist, with no
    second store (#2472).
    """
    record = json.dumps(contract_json(number, gaps))
    lines = [
        DOR_MARKER,
        'The issue body does not yet meet `docs/plans/03-DELIVERY.md` § "Issue content contract":',
        "",
        *[f"- {gap}" for gap in gaps],
        "",
        "Edit the issue; this comment is updated in place, and `status:not-ready` comes off when",
        "every item is present.",
        "",
        f"<!-- dor-verdict {record} -->",
    ]
    return "\n".join(lines)


def marked_comment(repo: str, number: int) -> int | None:
    """The id of the contract comment already on the issue, if any."""
    try:
        comments = json.loads(gh("api", f"repos/{repo}/issues/{number}/comments?per_page=100"))
    except (RuntimeError, json.JSONDecodeError):
        return None
    for comment in comments:
        if (comment.get("body") or "").startswith(DOR_MARKER):
            return int(comment["id"])
    return None


def mark_not_ready(repo: str, number: int, body: str) -> None:
    """Apply `status:not-ready` and upsert the one marked comment."""
    try:
        gh(
            "label", "create", DOR_LABEL, "--repo", repo, "--color", "B60205",
            "--description", "The issue body does not yet meet the content contract",
        )
    except RuntimeError:
        pass  # it already exists; creating it is an idempotent convenience
    gh("issue", "edit", str(number), "--repo", repo, "--add-label", DOR_LABEL)
    existing = marked_comment(repo, number)
    if existing is None:
        gh("issue", "comment", str(number), "--repo", repo, "--body", body)
    else:
        gh("api", "-X", "PATCH", f"repos/{repo}/issues/comments/{existing}", "-f", f"body={body}")


def clear_not_ready(repo: str, number: int) -> None:
    """Remove the label and the marked comment once the body is complete."""
    try:
        gh("issue", "edit", str(number), "--repo", repo, "--remove-label", DOR_LABEL)
    except RuntimeError:
        pass  # the label was not set
    existing = marked_comment(repo, number)
    if existing is not None:
        try:
            gh("api", "-X", "DELETE", f"repos/{repo}/issues/comments/{existing}")
        except RuntimeError:
            pass


def branch_claim(
    repo: str, ref: str, tranche: dict | None = None, sequencing: dict | None = None
) -> int:
    """`--branch-claim REF`: a lane was just created; name the gaps where the claim is read.

    The local hook refuses the claim in a session that has one; this runs server-side on the
    `create` event, so the comment and the label appear even for a client that never loaded the
    hook. It writes nothing when the unit is ready; a branch ref that names no unit is ignored.
    A `wp/<project-key>-<wp8>-<slug>` branch is resolved through its work-package node.
    """
    if (ref or "").strip().startswith("wp/"):
        return wp_branch_claim(repo, ref.strip(), sequencing)
    match = LANE_REF_RE.match(ref)
    if match is None:
        print(f"{ref}: not a unit lane; nothing to check")
        return 0
    number = int(match.group(1))
    try:
        raw = json.loads(
            gh(
                "issue", "view", str(number), "--repo", repo,
                "--json", "number,labels,createdAt,body",
            )
        )
    except (RuntimeError, json.JSONDecodeError):
        # The issue may not exist yet (a branch pushed before its issue): not this gate's error.
        print(f"#{number}: issue unreadable; the PR gate is the authority")
        return 0
    try:
        guard_issues = (
            open_package_issues(repo)
            if parse_ts(raw["createdAt"]).date() >= contract.QUEUE_GUARD_SINCE
            else None
        )
    except (RuntimeError, json.JSONDecodeError) as error:
        print(f"board: {error}", file=sys.stderr)
        return 2
    code, gaps, message = readiness_verdict(
        repo,
        raw,
        check_blockers=True,
        tranche=tranche,
        open_issues=guard_issues,
        sequencing=sequencing,
        claim=True,
    )
    if code == 1:
        try:
            mark_not_ready(repo, number, contract_message(gaps, number))
        except RuntimeError as error:
            print(f"board: {error}", file=sys.stderr)
            return 2
        print(f"{ref}: {message}; the repair is `python3 scripts/ci/ready_repair.py "
              f"--repo {repo} --issue {number}`")
        return 1
    print(f"{ref}: {message}")
    return code


def wp_branch_claim(repo: str, ref: str, sequencing: dict | None = None) -> int:
    """`--branch-claim wp/<project-key>-<wp8>-<slug>`: the work-package claim verdict (ADR 0043).

    The server-side half of the create-event check for a work-package branch. The local hook
    (`block-unready-claim.py`) runs the same instrument, `scripts/ci/work_package_claim.py`, so
    the two cannot disagree: the branch must resolve to an open work-package anchor issue
    (`work-package` + `wp:<uuid>` whose UUID ends with wp8, project-key label matching) and,
    when the sequencing gate is in force, belong to the authorised active tranche's accepted
    scope baseline with every `needs` prerequisite accepted. Exit 1 names the gaps; exit 2 is an
    unreadable anchor lookup (the workflow maps it to a failed run, as for a unit branch).
    """
    import work_package_claim as wp_claim  # the one work-package claim instrument

    parsed = wp_claim.parse_ref(ref)
    if parsed is None:
        print(f"{ref}: not a work-package branch; nothing to check")
        return 0
    try:
        anchors = wp_claim.load_anchors(repo)
    except (OSError, RuntimeError, ValueError, json.JSONDecodeError) as error:
        # Offline or unreadable anchor lookup: fall back to the WBS record table resolution
        # (`sequencing_rules.branch_work_package`, ADR 0043) so a fixture or record-only
        # caller still gets the branch's work-package verdict.
        table = (sequencing or {}).get("sequencing_table")
        resolved = sequencing_rules.branch_work_package(ref, table)
        if resolved is None:
            print(f"board: {error}", file=sys.stderr)
            return 2
        if resolved.get("error"):
            print(f"{ref}: not ready — {resolved['error']}")
            return 1
        if not resolved.get("wp_id"):
            candidates = ", ".join(resolved.get("candidates") or []) or "none"
            print(
                f"{ref}: not ready — names no unique WBS work_package node for project "
                f"{resolved['project_key']} wp8 {resolved['wp8']} (candidates: {candidates})"
            )
            return 1
        wp_id = resolved["wp_id"]
        gaps = contract.wp_baseline_gaps([f"wp:{wp_id}"], table)
        if gaps:
            print(f"{ref}: not ready — {', '.join(gaps)}")
            return 1
        print(
            f"{ref}: work package {wp_id} is in the authorised active tranche's accepted scope "
            "baseline; ready."
        )
        return 0
    seq = sequencing or {}
    record = wp_claim.verdict(
        ref,
        anchors,
        seq.get("sequencing_table"),
        sequencing_error=seq.get("sequencing_error"),
    )
    if record["ready"]:
        print(f"{ref}: work package {record['wp_id']} anchor #{record['anchor']} is ready")
        return 0
    print(f"{ref}: not ready — {'; '.join(record['gaps'])}")
    return 1


def check_contract(
    repo: str,
    number: int,
    apply: bool,
    as_json: bool = False,
    tranche: dict | None = None,
    sequencing: dict | None = None,
) -> int:
    """`--contract N`: the full issue content contract, on the event that changes the body.

    Exit 1 names every missing section/field; exit 0 means the body satisfies the contract. With
    `--apply` it also sets `status:not-ready` and one marked comment on a gap, and clears both
    when the body is complete. Forward-only like `--dor`: an issue created before PROGRAMME_SINCE
    is exempt, the story/Gherkin and INVEST halves start at their SINCE dates, and a non-unit
    issue has no contract requirement. `--json` adds the `unit-contract/v1` record, which the
    comment also embeds so a readiness metric needs no second store.
    """
    try:
        raw = json.loads(
            gh(
                "issue", "view", str(number), "--repo", repo,
                "--json", "number,labels,createdAt,body",
            )
        )
    except (RuntimeError, json.JSONDecodeError) as error:
        print(f"board: {error}", file=sys.stderr)
        return 2
    if tranche is None:
        tranche = tranche_context(DEFAULT_TRANCHE_SOURCE)
    try:
        guard_issues = (
            open_package_issues(repo)
            if parse_ts(raw["createdAt"]).date() >= contract.QUEUE_GUARD_SINCE
            else None
        )
    except (RuntimeError, json.JSONDecodeError) as error:
        print(f"board: {error}", file=sys.stderr)
        return 2
    code, gaps, message = readiness_verdict(
        repo, raw, tranche=tranche, open_issues=guard_issues, sequencing=sequencing
    )
    if gaps and apply:
        mark_not_ready(repo, number, contract_message(gaps, number))
        message = f"#{number}: not ready — {len(gaps)} gap(s) named in the issue comment."
    elif not gaps and apply:
        clear_not_ready(repo, number)
    if as_json:
        print(json.dumps(contract_json(number, gaps)))
        return code
    print(message, file=sys.stderr if code == 2 else sys.stdout)
    return code


# --------------------------------------------------------------------------- output


def emit(fixes, reports, dry_run: bool, repo: str, lanes: dict, idles=()) -> int:
    lines = [f"# Board contract — {repo}", ""]
    claims = [
        fix for fix in fixes if not fix.get("release") and not fix.get("to_blocked")
    ]
    releases = [fix for fix in fixes if fix.get("release")]
    to_blocked = [fix for fix in fixes if fix.get("to_blocked")]
    if claims:
        verb = "would restore" if dry_run else "restored"
        lines.append(f"## Rule A — {verb} {len(claims)} label(s)")
        for fix in claims:
            lines.append(
                f"- #{fix['number']} {fix['title']} — {' and '.join(fix['evidence'])}"
            )
    else:
        lines.append("## Rule A — no ready+live violation")
    lines.append("")
    if to_blocked:
        verb = "would block" if dry_run else "blocked"
        lines.append(
            f"## Rule A — {verb} {len(to_blocked)} ready issue(s) with an open blocker"
        )
        for fix in to_blocked:
            lines.append(
                f"- #{fix['number']} {fix['title']} — {' and '.join(fix['evidence'])}"
            )
        lines.append("")
    if releases:
        verb = "would release" if dry_run else "released"
        lines.append(f"## Rule B — {verb} {len(releases)} stale block(s)")
        for fix in releases:
            lines.append(
                f"- #{fix['number']} {fix['title']} — {' and '.join(fix['evidence'])}"
            )
    else:
        lines.append("## Rule B — no stale block")
    lines.append("")
    lines.extend(lane_lines(lanes, idles))
    lines.append("")
    if reports:
        lines.append(f"## Reported, not changed ({len(reports)})")
        for report in reports:
            number = report.get("number")
            if number is None:
                ref = report.get("ref") or report.get("title") or "programme"
                lines.append(f"- [{report['rule']}] {ref} — {report['why']}")
            else:
                lines.append(f"- [{report['rule']}] #{number} {report['title']} — {report['why']}")
    else:
        lines.append("## Reported, not changed — nothing to report")
    text = "\n".join(lines) + "\n"

    print(text)
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a", encoding="utf-8") as handle:
            handle.write(text)
    return 0


def apply(fixes, repo: str):
    """Apply rule A's two moves and a stale-block rule B. Returns (applied, failed) so the
    summary reports what actually happened -- a summary that claims a move it did not make is
    the same failure as a stale label."""
    applied, failed = [], []
    for fix in fixes:
        try:
            if fix.get("release"):
                # The body edit comes first: a released issue must not keep naming the branch
                # a previous claim pushed. A body that carries no `## Claim` block is a no-op.
                cleared, changed = claim_block_cleared(fix.get("body") or "")
                if changed:
                    gh(
                        "api", "-X", "PATCH",
                        f"repos/{repo}/issues/{fix['number']}",
                        "-f", f"body={cleared}",
                    )
                gh(
                    "issue", "edit", str(fix["number"]), "--repo", repo,
                    "--remove-label", BLOCKED, "--add-label", READY,
                )
                gh(
                    "issue", "comment", str(fix["number"]), "--repo", repo,
                    "--body", release_comment_for(fix),
                )
                outcome = "blocked -> ready"
            elif fix.get("to_blocked"):
                gh(
                    "issue", "edit", str(fix["number"]), "--repo", repo,
                    "--remove-label", READY, "--add-label", BLOCKED,
                )
                gh(
                    "issue", "comment", str(fix["number"]), "--repo", repo,
                    "--body", blocked_comment_for(fix),
                )
                outcome = "ready -> blocked"
            else:
                edit = [
                    "issue", "edit", str(fix["number"]), "--repo", repo,
                    "--remove-label", READY,
                ]
                if not fix.get("blocked"):
                    edit += ["--add-label", CLAIMED]
                gh(*edit)
                gh(
                    "issue", "comment", str(fix["number"]), "--repo", repo,
                    "--body", comment_for(fix),
                )
                outcome = "ready removed, block kept" if fix.get("blocked") else "ready -> claimed"
            applied.append(fix)
            print(f"fixed #{fix['number']}: {outcome}")
        except RuntimeError as error:
            failed.append((fix, str(error)))
            print(f"FAILED #{fix['number']}: {error}", file=sys.stderr)
    return applied, failed


# --------------------------------------------------------------------------- self-test


def self_test() -> int:
    """Fixture matrix. No network, no git, no clock."""
    now = dt.datetime(2026, 11, 15, 19, 0, tzinfo=dt.timezone.utc)

    def issue(number, labels, body="", age_hours=0, title=None, created=None, unit=True):
        # Fixtures model deliverables unless they say so: every unit carries `unit`, and the
        # rule L status-label fixtures opt out explicitly with `unit=False` (a non-unit issue).
        names = list(labels)
        if unit and UNIT not in names:
            names = [UNIT, *names]
        return {
            "number": number,
            "title": title or f"issue {number}",
            "labels": names,
            "created": created or now - dt.timedelta(days=30),
            "updated": now - dt.timedelta(hours=age_hours),
            "body": body,
        }

    # 777 is a lookup that could not be completed; anything absent never existed.
    # 3146 is the open blocked-by the 18 #3299-#3316 issues name in their Dependencies table
    # (measured 2026-12-22, #3377 P1).
    states = {120: "closed", 151: "open", 777: "unknown", 3146: "open"}

    def blocker_state(number):
        return states.get(number, "missing")

    blocked_body_3146 = (
        "## Dependencies\n\n"
        "| Relation | Issue | Why | State |\n|---|---|---|---|\n"
        "| blocked-by | #3146 | the PF-1 v5 catalogue lands first | open |\n"
    )
    blocked_18_issues = [
        issue(number, [BLOCKED], blocked_body_3146) for number in range(3299, 3317)
    ]
    blocked_18_repaired = [
        issue(
            number,
            [BLOCKED],
            f"Blocker: #3146 — the PF-1 v5 catalogue.\n{blocked_body_3146}",
        )
        for number in range(3299, 3317)
    ]

    cases = [
        # name, issues, prs, branches, expected fix numbers, expected report keys
        (
            "ready + pushed branch -> fix",
            [issue(149, [READY])],
            [],
            ["issue/149-work-store"],
            [149],
            [],
        ),
        (
            "ready + open PR by closing reference -> fix",
            [issue(151, [READY])],
            [{"number": 152, "head": "feature-x", "closes": [151]}],
            [],
            [151],
            [],
        ),
        (
            "ready + open PR by head branch name -> fix",
            [issue(151, [READY])],
            [{"number": 152, "head": "issue/151-programme-export", "closes": []}],
            [],
            [151],
            [],
        ),
        ("ready + nothing -> no action", [issue(6, [READY])], [], [], [], []),
        (
            "ready + Dependencies blocked-by open -> blocked fix",
            [
                issue(
                    1743,
                    [READY],
                    "## Dependencies\n\n"
                    "| Relation | Issue | Why | State |\n|---|---|---|---|\n"
                    "| blocked-by | #151 | the parser lands first | open |\n",
                )
            ],
            [], [], [1743], [],
        ),
        (
            "ready + Blocker line open -> blocked fix",
            [issue(95, [READY], "Blocker: #151\n")],
            [], [], [95], [],
        ),
        (
            "ready + Dependencies blocked-by closed -> no action",
            [
                issue(
                    1744,
                    [READY],
                    "## Dependencies\n\n"
                    "| Relation | Issue | Why | State |\n|---|---|---|---|\n"
                    "| blocked-by | #120 | landed | closed |\n",
                )
            ],
            [], [], [], [],
        ),
        (
            # Two live branches naming one issue are a duplicate lane: report it and never
            # claim it, because a claim would bless the duplicate.
            "two live branches for one issue -> report D",
            [issue(1720, [READY])],
            [],
            ["issue/1720-b08-engine-enablers", "issue/1720-blog-programme-build"],
            [], ["D:1720"],
        ),
        (
            # Two state labels is already invalid; resolve it without creating a third shape.
            "ready AND blocked + branch -> fix that keeps the block",
            [issue(72, [READY, BLOCKED], "Blocker: #151\n")],
            [], ["issue/72-plan-spine"],
            [72], [],
        ),
        (
            "claimed + branch -> no action",
            [issue(137, [CLAIMED])],
            [],
            ["issue/137-router-metrics"],
            [],
            [],
        ),
        (
            "blocked on an open issue -> no report",
            [issue(72, [BLOCKED], "Blocker: #151\n")],
            [], [], [], [],
        ),
        (
            "blocked naming a closed AND an open blocker -> no report",
            [issue(72, [BLOCKED], "Blocker: #120, #151 — the second still gates it.\n")],
            [], [], [], [],
        ),
        (
            "stale block, every named blocker closed -> release",
            [issue(121, [BLOCKED], "Blocker: #120 — the P0 seed unit.\n")],
            [], [], [121], [],
        ),
        (
            "stale block, closed + missing -> report only",
            [issue(123, [BLOCKED], "Blocker: #120, #999\n")],
            [], [], [], ["B:123"],
        ),
        (
            "stale block, closed + unknown -> report only",
            [issue(124, [BLOCKED], "Blocker: #120, #777\n")],
            [], [], [], ["B:124"],
        ),
        (
            "stale block on a claimed issue -> report only",
            [issue(125, [CLAIMED, BLOCKED], "Blocker: #120\n")],
            [], [], [], ["B:125"],
        ),
        (
            "blocked on a missing issue -> report",
            [issue(122, [BLOCKED], "Blocker: #999\n")],
            [], [], [], ["B:122"],
        ),
        (
            "blocked with no blocker line -> report",
            [issue(95, [BLOCKED], "prose mentions #120, not a blocker line")],
            [], [], [], ["B:95"],
        ),
        (
            "blocked, blocker not at line start (backticked) -> report",
            [issue(121, [BLOCKED], "`Blocker: #151`\n")],
            [], [], [], ["B:121"],
        ),
        (
            "blocked, blocker only in a checklist -> report",
            [issue(30, [BLOCKED], "- [x] Dependencies typed; `Blocker: #151` present.\n")],
            [], [], [], ["B:30"],
        ),
        (
            "blocker's reason cites other issues -> only the leading run counts",
            # #120 is closed; #999/#151 are cited in the reason. The block is #120 only, so it
            # releases even though an issue named in the prose is open.
            [issue(95, [BLOCKED], "Blocker: #120 — superseded by #999, see #151 too.\n")],
            [], [], [95], [],
        ),
        (
            "two blocker lines -> union, one open keeps the block",
            [issue(72, [BLOCKED], "Blocker: #120\nBlocker: #151 — corrected.\n")],
            [], [], [], [],
        ),
        (
            "blocker lookup failed -> report only",
            [issue(13, [BLOCKED], "Blocker: #777\n")],
            [], [], [], ["B:13"],
        ),
        (
            "claimed, no branch, stale -> report",
            [issue(6, [CLAIMED], age_hours=60)],
            [], [], [], ["C:6"],
        ),
        (
            "claimed, no branch, fresh -> no report",
            [issue(6, [CLAIMED], age_hours=2)],
            [], [], [], [],
        ),
        ("needs-human -> ignored", [issue(97, [NEEDS_HUMAN])], [], [], [], []),
        (
            # The contract is forward-only: an issue created before PROGRAMME_SINCE keeps its
            # historical body; it gains the section at its next claim.
            "unit created before the programme contract -> no report",
            [issue(280, [UNIT, READY])],
            [], [], [], [],
        ),
        (
            "unit created after the programme contract, no section -> report P",
            [issue(280, [UNIT, READY], created=now + dt.timedelta(days=4))],
            [], [], [], ["P:280"],
        ),
        (
            "unit created after the programme contract, section filled -> no report",
            [
                issue(
                    280,
                    [UNIT, READY],
                    body=(
                        "## Programme\n\n"
                        "| Field | Value |\n|---|---|\n"
                        "| Tranche | 1 |\n"
                        "| Brief | project-brief-p0 |\n"
                        "| ADM phase/plateau | A / PSA |\n"
                        "| Benefits | benefit-personal-throughput |\n"
                    ),
                    created=now + dt.timedelta(days=4),
                )
            ],
            [], [], [], [],
        ),
        (
            "unit created after the programme contract, empty Tranche -> report P",
            [
                issue(
                    280,
                    [UNIT, READY],
                    body=(
                        "## Programme\n\n"
                        "| Field | Value |\n|---|---|\n"
                        "| Tranche | — |\n"
                        "| Brief | pending #122 |\n"
                        "| ADM phase/plateau | — (no architecture change) |\n"
                        "| Benefits | enabling — no direct benefit |\n"
                    ),
                    created=now + dt.timedelta(days=4),
                )
            ],
            [], [], [], ["P:280"],
        ),
        (
            # QLBL.1: an open unit with no status:* label is reported by number; the ready
            # unit beside it is correctly labelled and stays unreported.
            "status label — an unlabelled unit is reported and a ready unit is not",
            [issue(998, []), issue(6, [READY])],
            [], [], [], ["L:998"],
        ),
        (
            # QLBL.2: a status:* label on an issue without `unit` is reported with the label.
            "status label — a status label on a non-unit issue is reported",
            [issue(3255, [CLAIMED], unit=False)],
            [], [], [], ["L:3255"],
        ),
        (
            # QLBL.3: every unit carries exactly one status label and no non-unit carries any.
            "status label — a clean board reports no status-label gap",
            [
                issue(1, [READY]),
                issue(2, [CLAIMED]),
                issue(3, [BLOCKED], "Blocker: #151\n"),
                issue(4, [NEEDS_HUMAN]),
                issue(5, [], unit=False),
            ],
            [], [], [], [],
        ),
        (
            # QBRD.1: the 18 live blocked issues #3299-#3316 carry no plain Blocker line; each
            # is reported B (the Dependencies row names #3146 as the repair).
            "blocked issues #3299-#3316 without a Blocker line -> report B for all 18",
            blocked_18_issues,
            [], [], [],
            [f"B:{number}" for number in range(3299, 3317)],
        ),
        (
            "blocked issues #3299-#3316 with Blocker: #3146 -> no report",
            blocked_18_repaired,
            [], [], [], [],
        ),
        (
            # QBRD.2: the two live duplicate-branch issues #2441 and #3352 are each reported D.
            "duplicate branches #2441/#3352 -> report D for both",
            [issue(2441, [CLAIMED]), issue(3352, [], unit=False)],
            [],
            [
                "issue/2441-batch-ten",
                "issue/2441-tenant-provisioning",
                "issue/3352-bash32-clean",
                "issue/3352-bash32-test-fixes",
            ],
            [], ["D:2441", "D:3352"],
        ),
        (
            "one live branch each for #2441/#3352 -> no report D",
            [issue(2441, [CLAIMED]), issue(3352, [], unit=False)],
            [],
            ["issue/2441-batch-ten", "issue/3352-bash32-clean"],
            [], [],
        ),
        (
            # A duplicate lane no longer `continue`s: a blocked issue with two branches reports
            # both D and B instead of hiding the B gap.
            "duplicate branches on a blocked issue -> report D and B",
            [issue(2441, [BLOCKED], blocked_body_3146)],
            [],
            ["issue/2441-batch-ten", "issue/2441-tenant-provisioning"],
            [], ["D:2441", "B:2441"],
        ),
        (
            # QBRD.3: #626 is a unit created 2026-11-23 (on/after PROGRAMME_SINCE) with no
            # Programme section; the four field names are named as gaps.
            "unit #626 without Programme -> report P",
            [
                issue(
                    626,
                    ["status:not-ready"],
                    "## Goal\nA request naming an unknown model is refused.\n",
                    created=dt.datetime(2026, 11, 23, 19, 58, 13, tzinfo=dt.timezone.utc),
                )
            ],
            [], [], [], ["P:626"],
        ),
        (
            "unit #626 with the four Programme fields -> no report P",
            [
                issue(
                    626,
                    ["status:not-ready"],
                    "## Programme\n\n| Field | Value |\n|---|---|\n"
                    "| Tranche | 13 |\n"
                    "| Brief | docs/plans/slices/S13-n8n-engine.md |\n"
                    "| ADM phase/plateau | none (router bug fix) |\n"
                    "| Benefits | enabling — honest router contract |\n",
                    created=dt.datetime(2026, 11, 23, 19, 58, 13, tzinfo=dt.timezone.utc),
                )
            ],
            [], [], [], [],
        ),
    ]

    failures = 0
    total = 0
    for name, issues, prs, branches, want_fixes, want_reports in cases:
        total += 1
        fixes, reports = plan(issues, prs, branches, blocker_state, now)
        got_fixes = [fix["number"] for fix in fixes]
        got_reports = [f"{report['rule']}:{report['number']}" for report in reports]
        if got_fixes == want_fixes and got_reports == want_reports:
            print(f"ok: {name}")
        else:
            failures += 1
            print(
                f"FAIL: {name} (fixes {got_fixes} != {want_fixes}, "
                f"reports {got_reports} != {want_reports})"
            )

    # QLBL.2: the non-unit report must name the stray status label, not just the issue number;
    # QLBL.1: the unlabelled-unit report names the issue and the missing status label; and a
    # board with no gap produces no rule-L report at all.
    non_unit_fixes, non_unit_reports = plan(
        [issue(3255, [CLAIMED], unit=False)], [], [], blocker_state, now
    )
    total += 1
    if (
        non_unit_fixes == []
        and len(non_unit_reports) == 1
        and non_unit_reports[0]["rule"] == "L"
        and non_unit_reports[0]["number"] == 3255
        and CLAIMED in non_unit_reports[0]["why"]
    ):
        print("ok: status label — the non-unit report names the stray status label")
    else:
        failures += 1
        print(f"FAIL: status label — non-unit report {non_unit_reports!r}")

    unlabelled_fixes, unlabelled_reports = plan(
        [issue(998, []), issue(6, [READY])], [], [], blocker_state, now
    )
    total += 1
    if (
        unlabelled_fixes == []
        and [(report["rule"], report["number"]) for report in unlabelled_reports]
        == [("L", 998)]
        and "status" in unlabelled_reports[0]["why"]
    ):
        print("ok: status label — the unlabelled-unit report names #998 and the missing label")
    else:
        failures += 1
        print(f"FAIL: status label — unlabelled-unit report {unlabelled_reports!r}")

    clean_fixes, clean_reports = plan(
        [
            issue(1, [READY]),
            issue(2, [CLAIMED]),
            issue(3, [BLOCKED], "Blocker: #151\n"),
            issue(4, [NEEDS_HUMAN]),
            issue(5, [], unit=False),
        ],
        [], [], blocker_state, now,
    )
    total += 1
    if clean_fixes == [] and not any(report["rule"] == "L" for report in clean_reports):
        print("ok: status label — a clean board emits no rule-L report")
    else:
        failures += 1
        print(f"FAIL: status label — clean board reports {clean_reports!r}")

    # QBRD.1 (#3377 P1): the 18 blocked issues without a Blocker line are reported B, and the
    # report names the Dependencies table's open #3146 as the concrete repair. A plain
    # `Blocker: #3146` line clears every report.
    qbrd1_fixes, qbrd1_reports = plan(blocked_18_issues, [], [], blocker_state, now)
    total += 1
    if (
        qbrd1_fixes == []
        and [(r["rule"], r["number"]) for r in qbrd1_reports]
        == [("B", n) for n in range(3299, 3317)]
        and all(
            "#3146" in r["why"] and "Blocker: #N" in r["why"] for r in qbrd1_reports
        )
    ):
        print(
            "ok: QBRD.1 the 18 blocked issues without Blocker are reported with the open "
            "blocked-by #3146"
        )
    else:
        failures += 1
        print(f"FAIL: QBRD.1 blocked reports {qbrd1_reports!r}")

    qbrd1_rep_fixes, qbrd1_rep_reports = plan(
        blocked_18_repaired, [], [], blocker_state, now
    )
    total += 1
    if qbrd1_rep_fixes == [] and qbrd1_rep_reports == []:
        print("ok: QBRD.1 repaired blocked issues with Blocker: #3146 emit no B report")
    else:
        failures += 1
        print(f"FAIL: QBRD.1 repaired reports {qbrd1_rep_reports!r}")

    # QBRD.2 (#3377 P2): duplicate live branches for #2441 and #3352 are reported D with every
    # branch named; resolving each to one live branch clears the report.
    qbrd2_branches = [
        "issue/2441-batch-ten",
        "issue/2441-tenant-provisioning",
        "issue/3352-bash32-clean",
        "issue/3352-bash32-test-fixes",
    ]
    qbrd2_fixes, qbrd2_reports = plan(
        [issue(2441, [CLAIMED]), issue(3352, [], unit=False)],
        [], qbrd2_branches, blocker_state, now,
    )
    total += 1
    if (
        qbrd2_fixes == []
        and [(r["rule"], r["number"]) for r in qbrd2_reports]
        == [("D", 2441), ("D", 3352)]
        and "issue/2441-batch-ten" in qbrd2_reports[0]["why"]
        and "issue/2441-tenant-provisioning" in qbrd2_reports[0]["why"]
        and "issue/3352-bash32-clean" in qbrd2_reports[1]["why"]
        and "issue/3352-bash32-test-fixes" in qbrd2_reports[1]["why"]
    ):
        print(
            "ok: QBRD.2 duplicate live branches #2441/#3352 are reported D naming both branches"
        )
    else:
        failures += 1
        print(f"FAIL: QBRD.2 duplicate reports {qbrd2_reports!r}")

    qbrd2_resolved_fixes, qbrd2_resolved_reports = plan(
        [issue(2441, [CLAIMED]), issue(3352, [], unit=False)],
        [],
        ["issue/2441-batch-ten", "issue/3352-bash32-clean"],
        blocker_state,
        now,
    )
    total += 1
    if qbrd2_resolved_fixes == [] and qbrd2_resolved_reports == []:
        print("ok: QBRD.2 one live branch per issue reports no D")
    else:
        failures += 1
        print(f"FAIL: QBRD.2 resolved reports {qbrd2_resolved_reports!r}")

    # QBRD.3 (#3377 P3): #626 lacks the Programme fields; a complete section clears the P report.
    qbrd3_fixes, qbrd3_reports = plan(
        [
            issue(
                626,
                ["status:not-ready"],
                "## Goal\nA request naming an unknown model is refused.\n",
                created=dt.datetime(2026, 11, 23, 19, 58, 13, tzinfo=dt.timezone.utc),
            )
        ],
        [], [], blocker_state, now,
    )
    total += 1
    if (
        qbrd3_fixes == []
        and [(r["rule"], r["number"]) for r in qbrd3_reports] == [("P", 626)]
        and "Programme" in qbrd3_reports[0]["why"]
    ):
        print("ok: QBRD.3 issue #626 without Programme fields is reported P")
    else:
        failures += 1
        print(f"FAIL: QBRD.3 #626 report {qbrd3_reports!r}")

    qbrd3_repaired_fixes, qbrd3_repaired_reports = plan(
        [
            issue(
                626,
                ["status:not-ready"],
                "## Programme\n\n| Field | Value |\n|---|---|\n"
                "| Tranche | 13 |\n"
                "| Brief | docs/plans/slices/S13-n8n-engine.md |\n"
                "| ADM phase/plateau | none (router bug fix) |\n"
                "| Benefits | enabling — honest router contract |\n",
                created=dt.datetime(2026, 11, 23, 19, 58, 13, tzinfo=dt.timezone.utc),
            )
        ],
        [], [], blocker_state, now,
    )
    total += 1
    if qbrd3_repaired_fixes == [] and qbrd3_repaired_reports == []:
        print("ok: QBRD.3 issue #626 with the four Programme fields reports no P")
    else:
        failures += 1
        print(f"FAIL: QBRD.3 repaired #626 report {qbrd3_repaired_reports!r}")

    # The Claim block's value cells are cleared on release, and only those cells. The section
    # ends at the next h2; a body with no Claim section is returned byte-identical; a second
    # pass is a no-op, so re-running the release is harmless.
    claim_body = (
        "## Claim\n\n"
        "| Field | Value |\n|---|---|\n"
        "| Branch | issue/121-p0-seed |\n"
        "| HEAD | 0123abc |\n"
        "| Session | session-1 |\n"
        "| Updated | 2026-11-15T10:00Z |\n"
        "| Adopted-from | issue/120-old |\n"
        "\n## Programme\n\n"
        "| Tranche | 1 |\n"
    )
    cleared, changed = claim_block_cleared(claim_body)
    total += 1
    if (
        changed
        and all(
            f"| {field} | — |" in cleared
            for field in ("Branch", "HEAD", "Session", "Updated", "Adopted-from")
        )
        and "| Tranche | 1 |" in cleared
    ):
        print("ok: claim block — every value cell is cleared, lines outside it untouched")
    else:
        failures += 1
        print(f"FAIL: claim block not cleared: changed={changed} body={cleared!r}")

    again, changed_again = claim_block_cleared(cleared)
    total += 1
    if again == cleared and not changed_again:
        print("ok: claim block — a second clear is a no-op")
    else:
        failures += 1
        print(f"FAIL: claim block clear is not idempotent: {again!r} changed={changed_again}")

    untouched = "## Programme\n\n| Tranche | 1 |\n"
    same, changed_none = claim_block_cleared(untouched)
    total += 1
    if same == untouched and not changed_none:
        print("ok: claim block — a body with no Claim section is unchanged")
    else:
        failures += 1
        print(f"FAIL: claim block touched a body with no section: {same!r}")

    # The Dependencies table's `blocked-by` rows gate; `acceptance-blocked-by` names a state and
    # is a different relation, so it must never become a blocker.
    dependency_body = (
        "## Dependencies\n\n"
        "| Relation | Issue | Why | State |\n|---|---|---|---|\n"
        "| acceptance-blocked-by | #120 | the acceptance command | closed |\n"
        "| blocked-by | #151 | the parser lands first | open |\n"
    )
    total += 1
    if dependency_blockers(dependency_body) == [151]:
        print("ok: dependencies — blocked-by is read, acceptance-blocked-by is ignored")
    else:
        failures += 1
        print(f"FAIL: dependency blockers {dependency_blockers(dependency_body)!r} != [151]")

    # The queue report: the count, every active lane, and the WIP cap's cap/count/over state.
    # The number is the owner's (2026-12-30: one hundred; fifty on 2026-12-15; thirty on 2026-12-13; twenty-four on 2026-12-10; eight on 2026-12-08; four on 2026-12-07),
    # and the
    # fixture is written against `wip.LANE_CAP` so the boundary can never drift from the gate
    # it mirrors. A lane is a live `issue/<n>-*` branch or an open PR on one, counted once per
    # issue -- never a label.
    cap = wip.LANE_CAP
    over_lanes = list(range(950, 950 + cap + 1))
    at_lanes = list(range(950, 950 + cap))
    lane_cases = [
        (f"{cap + 1} lanes -> count {cap + 1}, over the cap", over_lanes,
         {"numbers": over_lanes, "cap": cap, "count": cap + 1,
          "over": True, "at_cap": True}),
        (f"{cap} lanes -> count {cap}, at the cap", at_lanes,
         {"numbers": at_lanes, "cap": cap, "count": cap,
          "over": False, "at_cap": True}),
        ("two lanes -> count 2, below the cap", [950, 951],
         {"numbers": [950, 951], "cap": cap, "count": 2,
          "over": False, "at_cap": False}),
    ]
    for name, numbers, want in lane_cases:
        total += 1
        got = lane_report(numbers)
        if got == want:
            print(f"ok: rule D — {name}")
        else:
            failures += 1
            print(f"FAIL: rule D — {name}: {got!r} != {want!r}")

    # The closed-lane lookup: one query per batch however many lanes, never one per lane.
    asked: list[str] = []

    def fake_states(query: str) -> str:
        asked.append(query)
        return json.dumps(
            {
                "data": {
                    "repository": {
                        "n12": {"state": "CLOSED"},
                        "n13": {"state": "MERGED"},
                        "n14": {"state": "OPEN"},
                        "n15": None,
                    }
                },
                "errors": [{"type": "NOT_FOUND"}],
            }
        )

    def unreadable(raw: str) -> bool:
        try:
            closed_lane_numbers("o/r", [12], (), fetch=lambda _query: raw)
        except RuntimeError:
            return True
        return False

    found = closed_lane_numbers("o/r", [12, 13, 14, 15, 16], {16}, fetch=fake_states)
    small = len(asked)
    closed_lane_numbers("o/r", range(1000, 1000 + LANE_STATE_BATCH + 1), (), fetch=fake_states)
    state_cases = [
        ("closed and merged are residue; open and unknown stay lanes", found == {12, 13}),
        ("one query answers five lanes and skips the known-open one",
         small == 1 and "n15:" in asked[0] and "n16:" not in asked[0]),
        ("a batch and one more lane cost two queries", len(asked) - small == 2),
        ("no lane costs no query",
         closed_lane_numbers("o/r", [], (), fetch=lambda _query: "") == set()),
        ("an answer without data is an error, never a count",
         unreadable('{"data": null, "errors": [{"type": "RATE_LIMITED"}]}')
         and unreadable("<html>502</html>")),
    ]
    for name, passed in state_cases:
        total += 1
        if passed:
            print(f"ok: wip — {name}")
        else:
            failures += 1
            print(f"FAIL: wip — {name}: closed={found!r} queries={len(asked)}")

    # The count is evidence-only and de-duplicated: a branch and a PR on the same issue are
    # one lane, a non-`issue/` head is no lane, and an issue in neither input is a
    # reservation, not a lane.
    lanes = active_lanes(
        ["issue/950-lane-cap", "issue/951-second", "automation/refresh"],
        [
            {"number": 960, "head": "issue/951-second", "closes": []},
            {"number": 961, "head": "automation/refresh", "closes": []},
        ],
    )
    total += 1
    if lanes == [950, 951]:
        print("ok: rule D — unique issue numbers from branches and PR heads")
    else:
        failures += 1
        print(f"FAIL: rule D — lanes {lanes!r} != [950, 951]")

    # A lane whose issue is CLOSED is residue, not a claim (owner scope correction, #1926):
    # the branch and any PR on it stop counting, while an open issue's branch still counts.
    closed_branches = ["issue/950-lane-cap", "issue/12-old", "issue/1521-closed"]
    closed_prs = [{"number": 970, "head": "issue/1521-closed", "closes": []}]
    open_lanes = active_lanes(closed_branches, closed_prs, {12, 1521})
    total += 1
    if open_lanes == [950]:
        print("ok: wip — a closed-issue lane is not counted; an open-issue lane still is")
    else:
        failures += 1
        print(f"FAIL: wip — closed-issue filter {open_lanes!r} != [950]")

    residue = residue_refs(closed_branches, closed_prs, {12, 1521})
    total += 1
    if residue == ["issue/12-old", "issue/1521-closed"]:
        print("ok: wip — closed-issue branches are named as residue for the reaper")
    else:
        failures += 1
        print(f"FAIL: wip — residue {residue!r} != ['issue/12-old', 'issue/1521-closed']")

    # The printed report is the acceptance: the count, every lane, and the over-cap state are
    # named, so the queue shows the breach instead of hiding it.
    lane_text = "\n".join(lane_lines(lane_report(over_lanes)))
    total += 1
    if (
        f"{cap + 1} active lane(s)" in lane_text
        and f"cap {cap}, over by 1" in lane_text
        and all(f"lane #{n}" in lane_text for n in over_lanes)
    ):
        print("ok: rule D — the queue output names the count, every lane and the over-cap state")
    else:
        failures += 1
        print(f"FAIL: rule D — queue output {lane_text!r}")

    # At exactly the cap the report says a new claim waits and names the gate and its audited
    # override; it must not claim an excess it does not have.
    at_text = "\n".join(lane_lines(lane_report(at_lanes)))
    total += 1
    if (
        f"{cap} active lane(s)" in at_text
        and "at the cap — a new claim waits" in at_text
        and "--claim-check" in at_text
        and "--override-reason" in at_text
        and "over by" not in at_text
    ):
        print("ok: wip — the at-cap report names the claim gate and its audited override")
    else:
        failures += 1
        print(f"FAIL: wip — at-cap report {at_text!r}")

    # P3 (#1776): the WIP gate. One lane fewer than the cap admits the next claim; at the cap
    # it is refused and names the cap, the count, the lanes and the exact override flag; an
    # audited override admits it and prints the reason the claim comment records. A blank
    # reason is malformed input (exit 2), never a silent override.
    below_cap_lanes = at_lanes[:-1]
    override_reason = "rebalance by 2026-12-20: this lane unblocks #1214"
    wip_cases = [
        (f"{cap - 1} lanes -> claim allowed", below_cap_lanes, None, 0,
         ("claim #1777 allowed", f"{cap - 1} active lane(s)", f"cap of {cap}", "#950")),
        (f"{cap} lanes -> refused, the cap named", at_lanes, None, 1,
         ("claim #1777 refused", f"{cap} active lane(s)", f"cap of {cap}", "#950",
          f"#{at_lanes[-1]}", "--override-reason")),
        (f"{cap} lanes + override -> allowed, the reason printed",
         at_lanes, override_reason, 0,
         (f"override: {override_reason}", "claim #1777 allowed",
          "recorded in the claim comment")),
        (f"{cap} lanes + empty override -> malformed, exit 2",
         at_lanes, "", 2, ("empty reason",)),
    ]
    for name, lane_set, override, want_code, needles in wip_cases:
        total += 1
        code, message = claim_verdict(1777, lane_set, override)
        if code == want_code and all(needle in message for needle in needles):
            print(f"ok: wip — {name}")
        else:
            failures += 1
            print(
                f"FAIL: wip — {name}: exit {code} != {want_code} or a needle is missing: "
                f"{message!r}"
            )

    # Rule D's idle ladder. 12 h names the lane for `status:blocked` + a handoff, 24 h is a
    # reaper candidate, 48 h is adoptable; under 12 h is a working lane and is not listed. The
    # freshest signal wins -- a PR pushed after the issue's last comment means the lane moved --
    # and a lane with no timestamp at all is left out rather than guessed.
    idle_issues = [
        issue(950, [CLAIMED], age_hours=13),
        issue(951, [CLAIMED], age_hours=30),
        issue(952, [CLAIMED], age_hours=50),
        issue(953, [CLAIMED], age_hours=5),
        issue(954, [CLAIMED], age_hours=53),
    ]
    idle_prs = [
        {
            "number": 960,
            "head": "issue/954-ladder",
            "closes": [],
            "updatedAt": now - dt.timedelta(hours=20),
        }
    ]
    idles = lane_idles([950, 951, 952, 953, 954, 955], idle_issues, idle_prs, now)
    states_by_lane = {idle["number"]: (idle["hours"], idle["state"]) for idle in idles}
    total += 1
    if (
        states_by_lane.get(950) == (13, "12 h: status:blocked + handoff")
        and states_by_lane.get(951) == (30, "24 h: reaper candidate")
        and states_by_lane.get(952) == (50, "48 h: adoptable")
        and 953 not in states_by_lane
        and states_by_lane.get(954) == (20, "12 h: status:blocked + handoff")
        and 955 not in states_by_lane
    ):
        print(
            "ok: rule D — idle ladder 12/24/48 h, freshest signal wins, "
            "under-12 h and no-signal lanes omitted"
        )
    else:
        failures += 1
        print(f"FAIL: rule D — idle ladder {idles!r}")

    # The ladder boundaries are inclusive: exactly 12 h is already named, exactly 48 h already
    # adoptable. 11.9 h owes nothing.
    total += 1
    if (
        lane_ladder(12) == "12 h: status:blocked + handoff"
        and lane_ladder(24) == "24 h: reaper candidate"
        and lane_ladder(48) == "48 h: adoptable"
        and lane_ladder(11.9) is None
        and lane_ladder(None) is None
    ):
        print("ok: rule D — idle ladder boundaries are inclusive at 12/24/48 h")
    else:
        failures += 1
        print(
            "FAIL: rule D — ladder boundaries "
            f"{lane_ladder(12)!r} {lane_ladder(24)!r} {lane_ladder(48)!r} "
            f"{lane_ladder(11.9)!r} {lane_ladder(None)!r}"
        )

    # The printed report carries the idle lines under the unchanged count heading.
    idle_text = "\n".join(
        lane_lines(
            lane_report([950, 951]),
            lane_idles([950, 951], idle_issues, idle_prs, now),
        )
    )
    total += 1
    if (
        "2 active lane(s)" in idle_text
        and "- idle #950 — 13 h idle (12 h: status:blocked + handoff)" in idle_text
        and "- idle #951 — 30 h idle (24 h: reaper candidate)" in idle_text
        and "#952" not in idle_text
    ):
        print("ok: rule D — report names idle lanes with their ladder state")
    else:
        failures += 1
        print(f"FAIL: rule D — idle report {idle_text!r}")

    # QBRD.4 (#3377 P3): the four claimed lanes the 2026-12-22 dry-run named idle — #1923
    # (116 h), #2441 (119 h), #2679 (39 h) and #3122 (34 h) — carry their ladder state in the
    # queue output; 48 h+ is adoptable and 24-48 h is a reaper candidate.
    idle_live_issues = [
        issue(1923, [CLAIMED], age_hours=116),
        issue(2441, [CLAIMED], age_hours=119),
        issue(2679, [UNIT], age_hours=39),
        issue(3122, [CLAIMED], age_hours=34),
    ]
    live_idles = lane_idles([1923, 2441, 2679, 3122], idle_live_issues, [], now)
    live_idle_lines = "\n".join(
        lane_lines(lane_report([1923, 2441, 2679, 3122]), live_idles)
    )
    total += 1
    if (
        "- idle #1923 — 116 h idle (48 h: adoptable)" in live_idle_lines
        and "- idle #2441 — 119 h idle (48 h: adoptable)" in live_idle_lines
        and "- idle #2679 — 39 h idle (24 h: reaper candidate)" in live_idle_lines
        and "- idle #3122 — 34 h idle (24 h: reaper candidate)" in live_idle_lines
    ):
        print("ok: QBRD.4 idle lanes #1923/#2441/#2679/#3122 carry their ladder state")
    else:
        failures += 1
        print(f"FAIL: QBRD.4 idle lanes {live_idle_lines!r}")

    # The issue content contract (#780 P2). The GitHub form renders every field as `### Label`,
    # so a conforming body must parse at h3 as well as h2, and a part's `### P1` subheading must
    # not end its section. A missing section or Verify line is named field by field.
    programme = (
        "| Field | Value |\n|---|---|\n"
        "| Tranche | 1 |\n"
        "| Brief | project-brief-p0 |\n"
        "| ADM phase/plateau | — (no architecture change) |\n"
        "| Benefits | enabling — no direct benefit |\n"
    )

    def contract_body(level: str) -> str:
        sections = [
            ("Goal", "One outcome that is true after this lands."),
            ("Programme", programme),
            ("References", "| Kind | Reference | Resolves at |\n|---|---|---|"),
            ("Baseline", "- Code: `main@abc1234`, measured 2026-11-26"),
            (
                "User story",
                "As a delivery session, I want the unit contract enforced, so that a unit is "
                "ready before it is claimed.",
            ),
            (
                "Parts and acceptance criteria",
                "### P1 — the part\n"
                "- **P1.1** Given a state, when an act, then an outcome.\n"
                "  @verify=P1.1\n"
                "  Scenario: the part does its job\n"
                "    Given a state\n"
                "    When an act\n"
                "    Then an outcome\n"
                "  Verify: `true`",
            ),
            ("Dependencies", "| Relation | Issue | Why | State |\n|---|---|---|---|"),
            (
                "Definition of ready",
                "- [x] **Independent** — no `blocked-by`; the parser is one new file.\n"
                "- [x] **Negotiable** — the card fixes the checker's shape.\n"
                "- [x] **Valuable** — removes gap F2 in `07-BDD-DELIVERY.md`.\n"
                "- [x] **Estimable** — four files named in the card; baseline `main@a037cd90`.\n"
                "- [x] **Small** — four files and one PR for #934.\n"
                "- [x] **Testable** — `P1.1` runs `board.py --self-test`.",
            ),
            (
                "Definition of done",
                "| Acceptance scenario | Evidence at completion | Verify: |\n|---|---|---|\n"
                "| P1.1 | to fill | `true` |",
            ),
        ]
        return "\n\n".join(f"{level} {name}\n{text}" for name, text in sections)

    contract_cases = [
        ("conforming h2 body", contract_body("##"), []),
        ("conforming issue-form body (h3)", contract_body("###"), []),
        (
            "the template's fenced Gherkin and @verify-keyed DoD",
            contract_body("###")
            .replace(
                "- **P1.1** Given a state, when an act, then an outcome.\n"
                "  @verify=P1.1\n"
                "  Scenario: the part does its job\n"
                "    Given a state\n"
                "    When an act\n"
                "    Then an outcome\n"
                "  Verify: `true`",
                "```gherkin\n"
                "Feature: the part\n\n"
                "  @verify=P1.1\n"
                "  Scenario: the part does its job\n"
                "    Given a state\n"
                "    When an act\n"
                "    Then an outcome\n"
                "```\n\n"
                "Verify: `true` — P1.1",
            )
            .replace(
                "| P1.1 | to fill | `true` |",
                "| `@verify=P1.1` | to fill | `true` |",
            ),
            [],
        ),
        (
            "two parts, one Verify line",
            contract_body("###").replace(
                "  Verify: `true`",
                "  Verify: `true`\n\n### P2 — the second part\n"
                "- **P2.1** Given a state, when an act, then an outcome.",
            ),
            ["a `Verify:` line in every part"],
        ),
        (
            "two parts, each with a Verify line and a DoD row",
            contract_body("###")
            .replace(
                "  Verify: `true`",
                "  Verify: `true`\n\n### P2 — the second part\n"
                "- **P2.1** Given a state, when an act, then an outcome.\n"
                "  @verify=P2.1\n"
                "  Scenario: the second part does its job\n"
                "    Given a state\n"
                "    When an act\n"
                "    Then an outcome\n"
                "  Verify: `true`",
            )
            .replace(
                "| P1.1 | to fill | `true` |",
                "| P1.1 | to fill | `true` |\n| P2.1 | to fill | `true` |",
            ),
            [],
        ),
        (
            "a missing section",
            contract_body("###").replace("### Baseline", "### Base line"),
            ["`Baseline` section"],
        ),
        (
            "no Verify line",
            contract_body("###").replace("Verify:", "verify later"),
            ["a `Verify:` line"],
        ),
        (
            "an empty Programme value",
            contract_body("###").replace("| Tranche | 1 |", "| Tranche | — |"),
            ["`Programme` rows: Tranche"],
        ),
        (
            "an empty section",
            contract_body("###").replace(
                "### Baseline\n- Code: `main@abc1234`, measured 2026-11-26", "### Baseline"
            ),
            ["`Baseline` section is empty"],
        ),
        (
            "a DoR without the INVEST criteria",
            contract_body("###").replace("**Small**", "**Sized**"),
            ["the DoR does not name INVEST: Small"],
        ),
        (
            "a generic INVEST restatement",
            # The template's Small phrase keeps `PR` uppercase: the comparison is
            # case-insensitive, so this fixture catches a case-sensitive regression.
            contract_body("###").replace(
                "- [x] **Small** — four files and one PR for #934.",
                "- [x] **Small** — one issue, one branch, one PR.",
            ),
            ["the DoR row for Small is the template's restatement, not evidence"],
        ),
        (
            "a copied template placeholder in the DoR",
            contract_body("###").replace(
                "- [x] **Independent** — no `blocked-by`; the parser is one new file.",
                "- [x] **Independent** — <why this unit is independent: name its files, its "
                "typed dependency, if any.>",
            ),
            ["the DoR row for Independent is the template's restatement, not evidence"],
        ),
        (
            "a DoD with no acceptance rows",
            contract_body("###").replace(
                "| Acceptance scenario | Evidence at completion | Verify: |\n|---|---|---|\n"
                "| P1.1 | to fill | `true` |",
                "- [ ] One PR `Closes #N` merged",
            ),
            ["the DoD table names no `Verify:` column"],
        ),
        (
            "a missing user story",
            contract_body("###").replace("### User story", "### Story"),
            ["`User story` section"],
        ),
        (
            "a scenario with no @verify tag",
            contract_body("###").replace("  @verify=P1.1\n", ""),
            ["the P1 part has no Gherkin scenario with @verify"],
        ),
        (
            "a DoD without the scenario's row",
            contract_body("###").replace("\n| P1.1 | to fill | `true` |", ""),
            ["the DoD has no row for `P1.1`"],
        ),
    ]
    for name, text, wanted in contract_cases:
        total += 1
        gaps = contract_gaps(text, require_invest=True, require_story=True)
        joined = "; ".join(gaps)
        if all(item in joined for item in wanted) and (wanted or not gaps):
            print(f"ok: contract — {name}")
        else:
            failures += 1
            print(f"FAIL: contract — {name}: gaps {gaps!r}")

    # The queue-regeneration guard (owner direction 2026-12-01): a new unit joins an open work
    # package or says why none fits; a `none` that duplicates an open unit's referenced path is
    # refused naming that unit. Forward-only; existing units created earlier are exempt.
    package_body = contract_body("###").replace(
        "| Benefits | enabling — no direct benefit |",
        "| Benefits | enabling — no direct benefit |\n| Package | #3409 |",
    )
    open_fixture = [
        {
            "number": 3409,
            "body": "## References\n| Code | `scripts/ci/board.py` | main@abc |",
        }
    ]
    total += 1
    if not contract_gaps(
        package_body, require_invest=True, require_story=True,
        require_package=True, open_issues=open_fixture, current=9500,
    ):
        print("ok: queue guard — a unit linked to an open package passes")
    else:
        failures += 1
        print("FAIL: queue guard — linked package was refused")
    total += 1
    none_body = contract_body("###").replace(
        "| Benefits | enabling — no direct benefit |",
        "| Benefits | enabling — no direct benefit |\n"
        "| Package | none — no other open unit covers this record field |",
    )
    gaps = contract_gaps(
        none_body, require_invest=True, require_story=True,
        require_package=True, open_issues=open_fixture, current=9500,
    )
    if not gaps:
        print("ok: queue guard — an honest none with a reason passes")
    else:
        failures += 1
        print(f"FAIL: queue guard — honest none was refused: {gaps!r}")
    total += 1
    missing = contract_gaps(
        contract_body("###"), require_invest=True, require_story=True,
        require_package=True, open_issues=open_fixture, current=9500,
    )
    if any("Package" in gap for gap in missing):
        print("ok: queue guard — a new unit without a Package declaration is refused")
    else:
        failures += 1
        print(f"FAIL: queue guard — missing Package passed: {missing!r}")
    total += 1
    duplicate_body = (
        none_body
        + "\n\n## References (extra)\n| Code | `scripts/ci/board.py` | main@abc |\n"
    )
    gaps = contract_gaps(
        duplicate_body, require_invest=True, require_story=True,
        require_package=True, open_issues=open_fixture, current=9500,
    )
    if any("#3409" in gap for gap in gaps):
        print("ok: queue guard — a none that duplicates an open unit names the package")
    else:
        failures += 1
        print(f"FAIL: queue guard — duplicate scope not named: {gaps!r}")
    total += 1
    old_raw = {
        "number": 9501,
        "labels": [{"name": UNIT}],
        "createdAt": "2026-12-22T00:00:00Z",
        "body": contract_body("###"),
    }
    old_code, old_gaps, _ = readiness_verdict(
        "fixture/repo", old_raw, open_issues=open_fixture
    )
    if old_code in (0, 1) and not any("Package" in gap for gap in old_gaps):
        print("ok: queue guard is forward-only for units created before 2026-12-23")
    else:
        failures += 1
        print(f"FAIL: queue guard forward-only exemption: {old_code} {old_gaps!r}")
    total += 1
    closed_link = none_body.replace("Package | none", "Package | #9999")
    gaps = contract_gaps(
        closed_link, require_invest=True, require_story=True,
        require_package=True, open_issues=open_fixture, current=9500,
    )
    if any("#9999" in gap and "not an open" in gap for gap in gaps):
        print("ok: queue guard — a linked package that is not open is refused")
    else:
        failures += 1
        print(f"FAIL: queue guard — non-open package link passed: {gaps!r}")
    total += 1
    self_body = package_body.replace("#3409", "#9500")
    gaps = contract_gaps(
        self_body, require_invest=True, require_story=True,
        require_package=True, open_issues=open_fixture, current=9500,
    )
    if any("itself" in gap for gap in gaps):
        print("ok: queue guard — a self-referencing package is refused")
    else:
        failures += 1
        print(f"FAIL: queue guard — self-referencing package passed: {gaps!r}")
    total += 1
    no_reason = contract_body("###").replace(
        "| Benefits | enabling — no direct benefit |",
        "| Benefits | enabling — no direct benefit |\n| Package | none |",
    )
    gaps = contract_gaps(
        no_reason, require_invest=True, require_story=True,
        require_package=True, open_issues=open_fixture, current=9500,
    )
    if any("needs a reason" in gap for gap in gaps):
        print("ok: queue guard — a bare Package: none is refused")
    else:
        failures += 1
        print(f"FAIL: queue guard — bare none passed: {gaps!r}")
    total += 1
    prose_open = [
        {
            "number": 3409,
            "body": "prose with and/or, N/A and a date 2026/12/22 only",
        }
    ]
    prose_body = none_body + "\n\nProse only: and/or, N/A, measured 2026/12/22.\n"
    gaps = contract_gaps(
        prose_body, require_invest=True, require_story=True,
        require_package=True, open_issues=prose_open, current=9500,
    )
    if not gaps and not contract.referenced_paths("and/or N/A 2026/12/22"):
        print("ok: queue guard — prose slashes and dates are not duplicate scope")
    else:
        failures += 1
        print(f"FAIL: queue guard — prose slash became scope: {gaps!r}")
    total += 1
    found = contract.referenced_paths(
        "## References\n"
        "| Kind | Reference | Resolves at |\n"
        "|---|---|---|\n"
        "| Code | `scripts/ci/board.py` | main@abc |\n"
        "| Contract | `docs/plans/03-DELIVERY.md` | main@abc |\n"
        "| Code | `scripts/ci/gate-affected.sh` | main@abc |\n"
    )
    if found == {"scripts/ci/board.py"}:
        print("ok: queue guard — declared code scope is recognised and shared references are excluded")
    else:
        failures += 1
        print(f"FAIL: queue guard — scope paths wrong: {sorted(found)}")

    # The per-scenario DoD evidence (#2472): ten rows that all read `to fill` satisfy the shape
    # and prove nothing. The unfilled cell is a gap; a filled one is not.
    total += 1
    gaps = contract_gaps(
        contract_body("###"), require_invest=True, require_story=True, require_evidence=True
    )
    if "the DoD row for `P1.1` has no evidence" in gaps:
        print("ok: contract — an unfilled DoD evidence cell")
    else:
        failures += 1
        print(f"FAIL: contract — an unfilled DoD evidence cell: gaps {gaps!r}")
    total += 1
    filled = contract_body("###").replace(
        "| P1.1 | to fill | `true` |", "| P1.1 | `bash t.sh` exit 0 at abc1234 | `true` |"
    )
    gaps = contract_gaps(filled, require_invest=True, require_story=True, require_evidence=True)
    if "the DoD row for `P1.1`" not in "; ".join(gaps):
        print("ok: contract — a filled DoD evidence cell")
    else:
        failures += 1
        print(f"FAIL: contract — a filled DoD evidence cell: gaps {gaps!r}")

    # The programme placeholder rule (#3285): `— (annotation)` is the template's blank dressed
    # up, not a value. Strict (a unit created on/after PROGRAMME_VALUES_SINCE): a gap. An
    # honest `none (reason)`: a value. Lenient (a unit created earlier — the #3267 shape the
    # template itself taught): unchanged, forward-only.
    annotated = contract_body("###").replace(
        "| ADM phase/plateau | — (no architecture change) |",
        "| ADM phase/plateau | — (no architecture change; whatever an author likes) |",
    )
    total += 1
    gaps = contract_gaps(
        annotated, require_invest=True, require_story=True, strict_programme_values=True
    )
    if "`Programme` rows: ADM phase/plateau" in gaps:
        print("ok: contract — an annotated placeholder dash is not a filled value")
    else:
        failures += 1
        print(
            "FAIL: contract — an annotated placeholder dash is not a filled value: "
            f"gaps {gaps!r}"
        )
    total += 1
    honest_none = contract_body("###").replace(
        "| ADM phase/plateau | — (no architecture change) |",
        "| ADM phase/plateau | none (no architecture change) |",
    )
    gaps = contract_gaps(
        honest_none, require_invest=True, require_story=True, strict_programme_values=True
    )
    if not any("Programme" in gap for gap in gaps):
        print("ok: contract — an honest none declaration passes the strict rule")
    else:
        failures += 1
        print(
            "FAIL: contract — an honest none declaration passes the strict rule: "
            f"gaps {gaps!r}"
        )
    total += 1
    gaps = contract_gaps(contract_body("###"), require_invest=True, require_story=True)
    if not any("Programme" in gap for gap in gaps):
        print("ok: contract — a unit created before the rule date keeps the annotated value")
    else:
        failures += 1
        print(
            "FAIL: contract — a unit created before the rule date keeps the annotated value: "
            f"gaps {gaps!r}"
        )
    # The `to fill` placeholder (#3320): aligned with UNDONE_DOD_CELLS, the programme door and
    # the DoD-evidence door agree on what a blank is. The ADM row is set to the honest none so
    # the only strict gap under test is the `to fill` Tranche row. Strict (a unit created on/
    # after PROGRAMME_VALUES_SINCE): a gap. Lenient (forward-only): unchanged.
    to_fill = contract_body("###").replace(
        "| Tranche | 1 |", "| Tranche | to fill |"
    ).replace(
        "| ADM phase/plateau | — (no architecture change) |",
        "| ADM phase/plateau | none (no architecture change) |",
    )
    total += 1
    gaps = contract_gaps(
        to_fill, require_invest=True, require_story=True, strict_programme_values=True
    )
    if "`Programme` rows: Tranche" in gaps:
        print("ok: contract — a to-fill programme row is not a filled value")
    else:
        failures += 1
        print(
            "FAIL: contract — a to-fill programme row is not a filled value: "
            f"gaps {gaps!r}"
        )
    total += 1
    gaps = contract_gaps(to_fill, require_invest=True, require_story=True)
    if not any("Programme" in gap for gap in gaps):
        print("ok: contract — a unit created before the rule date keeps a to-fill row")
    else:
        failures += 1
        print(
            "FAIL: contract — a unit created before the rule date keeps a to-fill row: "
            f"gaps {gaps!r}"
        )
    # The Programme Tranche resolution (conveyor#3328): a numeric Tranche resolves against the
    # tranche rows; a missing/planned/retired/review-missing row is refused by number and state,
    # and an unreadable configured source fails closed naming the source.
    tranche_table = {
        "tranches": [
            {"id": "t0", "number": 0, "programme_id": "programme-main", "state": "closed",
             "authorised_at": "2026-11-17T00:00:00+00:00"},
            # The closed legacy shape (live tranches 0 and 14): authorised_at is null and the
            # snapshot reconciliation carries the explicit authorisation; never fabricate a
            # timestamp to accept it.
            {"id": "t12", "number": 12, "programme_id": "programme-main", "state": "closed", "authorised_at": None},
            {"id": "t14", "number": 14, "programme_id": "programme-main", "state": "closed", "authorised_at": None},
            {"id": "t15", "number": 15, "programme_id": "programme-main", "state": "authorised",
             "authorised_at": "2026-12-15T10:53:46+00:00"},
            {"id": "t16", "number": 16, "programme_id": "programme-main", "state": "planned", "authorised_at": None},
            # Live tranche 17 shape: the reconciliation still flags review_missing, but the
            # row's authorisation_review_id names a continue review of the previous tranche
            # (the store engine rule accepts it).
            {"id": "t17", "number": 17, "programme_id": "programme-main", "state": "authorised",
             "authorised_at": "2026-12-21T20:42:25+00:00",
             "authorisation_review_id": "r16"},
            {"id": "t18", "number": 18, "programme_id": "programme-main", "state": "retired", "authorised_at": None},
            {"id": "t19", "number": 19, "programme_id": "programme-main", "state": "authorised",
             "authorised_at": "2026-12-15T10:53:46+00:00"},
        ],
        "tranche_reviews": [
            {"id": "r0", "tranche_id": "t0", "decision": "continue"},
            {"id": "r12", "tranche_id": "t12", "decision": "continue"},
            {"id": "r16", "tranche_id": "t16", "decision": "continue"},
            {"id": "r19", "tranche_id": "t19", "decision": "continue"},
        ],
        "tranche_reconciliation": [
            {"number": 12, "authorised": True, "flags": []},
            {"number": 15, "flags": ["review_missing"]},
            {"number": 17, "authorised": True, "flags": ["review_missing"]},
            {"number": 19, "flags": ["review_missing"]},
        ],
    }

    def body_with_tranche(value: str) -> str:
        return contract_body("###").replace(
            "| Tranche | 1 |", f"| Tranche | {value} |"
        ).replace(
            "| ADM phase/plateau | — (no architecture change) |",
            "| ADM phase/plateau | none (no architecture change) |",
        )

    tranche_cases = [
        (
            "a closed, authorised, reviewed tranche is accepted",
            body_with_tranche("0"),
            {"tranche_table": tranche_table, "tranche_source": "fixture"},
            [],
        ),
        (
            "a missing tranche is refused by number",
            body_with_tranche("20"),
            {"tranche_table": tranche_table, "tranche_source": "fixture"},
            ["Tranche 20", "missing"],
        ),
        (
            "a planned tranche is refused by number and state",
            body_with_tranche("16"),
            {"tranche_table": tranche_table, "tranche_source": "fixture"},
            ["Tranche 16", "planned"],
        ),
        (
            "a retired tranche is refused by number and state",
            body_with_tranche("18"),
            {"tranche_table": tranche_table, "tranche_source": "fixture"},
            ["Tranche 18", "retired"],
        ),
        (
            "a closed tranche with no authorisation record is refused",
            body_with_tranche("14"),
            {"tranche_table": tranche_table, "tranche_source": "fixture"},
            ["Tranche 14", "no authorised_at"],
        ),
        (
            "a closed legacy tranche authorised by reconciliation is accepted",
            body_with_tranche("12"),
            {"tranche_table": tranche_table, "tranche_source": "fixture"},
            [],
        ),
        (
            "a review-missing tranche is refused by number",
            body_with_tranche("15"),
            {"tranche_table": tranche_table, "tranche_source": "fixture"},
            ["Tranche 15", "review-missing"],
        ),
        (
            "a review-missing flag refuses even with a review row",
            body_with_tranche("19"),
            {"tranche_table": tranche_table, "tranche_source": "fixture"},
            ["Tranche 19", "review-missing"],
        ),
        (
            "a review-missing flag is resolved by the linked previous-tranche continue review",
            body_with_tranche("17"),
            {"tranche_table": tranche_table, "tranche_source": "fixture"},
            [],
        ),
        (
            "an unreadable tranche source fails closed naming the source",
            body_with_tranche("0"),
            {
                "tranche_table": None,
                "tranche_source": "fixture-absent.json",
                "tranche_error": "No such file or directory",
            },
            ["fixture-absent.json", "unreadable"],
        ),
        (
            "a pending tranche value is not a numeric tranche",
            body_with_tranche("pending #1709"),
            {},
            [],
        ),
    ]
    for name, text, kwargs, wanted in tranche_cases:
        total += 1
        gaps = contract_gaps(
            text,
            require_invest=True,
            require_story=True,
            strict_programme_values=True,
            **kwargs,
        )
        joined = "; ".join(gaps)
        if all(item in joined for item in wanted) and (wanted or not gaps):
            print(f"ok: contract — {name}")
        else:
            failures += 1
            print(f"FAIL: contract — {name}: gaps {gaps!r}")

    # QBRD.5 (#3377 P4): PR #3358 closes #3352, whose measured 2026-12-22 body carries the
    # legacy `## BDD User Story` / `## Acceptance Criteria` shape and no contract sections, so
    # `pr-contract` refuses it. The legacy body fails the issue-content contract naming its
    # missing sections; a repaired contract-shaped body with the four BASH32 scenarios passes;
    # plan() reports the PR-linked gap as Rule R and clears it once #3352 is repaired.
    legacy_3352_body = (
        "## BDD User Story\n\n"
        "**As a** conveyor maintainer\n"
        "**I want** the three test harnesses to parse under bash 3.2.57\n"
        "**So that** they run on macOS system bash and in CI without bash 4+\n\n"
        "## Acceptance Criteria\n\n"
        "### Scenario: t12_acceptance_closure.sh parses under bash 3.2\n"
        "**Given** the file `scripts/ci/tests/t12_acceptance_closure.sh`\n"
        "**When** I run `/bin/bash -n scripts/ci/tests/t12_acceptance_closure.sh`\n"
        "**Then** the command exits with status 0 and produces no parse errors\n"
        "**@verify=BASH32-T12-PARSE**\n\n"
        "## INVEST Definition of Ready\n\n"
        "- **Independent**: standalone fix\n\n"
        "## Definition of Done\n\n"
        "| Scenario | Command | Result |\n|---|---|---|\n"
        "| BASH32-T12-PARSE | `/bin/bash -n scripts/ci/tests/t12_acceptance_closure.sh` | "
        "Pending |\n"
    )
    legacy_gaps = contract_gaps(
        legacy_3352_body, require_invest=True, require_story=True
    )
    legacy_joined = "; ".join(legacy_gaps)
    total += 1
    if (
        "`Goal` section" in legacy_joined
        and "`Programme` section" in legacy_joined
        and "`Programme` rows: Tranche, Brief, ADM phase/plateau, Benefits" in legacy_joined
        and "the DoD table names no `Verify:` column" in legacy_joined
    ):
        print(
            "ok: QBRD.5 legacy #3352 body fails the issue-content contract naming the "
            "missing sections"
        )
    else:
        failures += 1
        print(f"FAIL: QBRD.5 legacy #3352 gaps {legacy_gaps!r}")

    repaired_3352_body = (
        "## Goal\n"
        "Make the three test harnesses parse under bash 3.2.57.\n\n"
        "## Programme\n\n"
        "| Field | Value |\n|---|---|\n"
        "| Tranche | 0 |\n"
        "| Brief | docs/plans/03-DELIVERY.md |\n"
        "| ADM phase/plateau | none (no architecture change) |\n"
        "| Benefits | enabling — the harnesses parse under bash 3.2 |\n\n"
        "## References\n\n"
        "| Kind | Reference | Resolves at |\n|---|---|---|\n"
        "| Issue | #3352 | main@fb79df18003abbf387153a0df999ce1303783c61 |\n\n"
        "## Baseline\n"
        "- Code: `main@fb79df18003abbf387153a0df999ce1303783c61`, measured 2026-12-22.\n\n"
        "## User story\n"
        "As a conveyor maintainer, I want the three test harnesses to parse under bash 3.2.57, "
        "so that they run on macOS system bash and in CI without bash 4+.\n\n"
        "## Parts and acceptance criteria\n\n"
        "### P1 — t12_acceptance_closure.sh parses under bash 3.2\n"
        "@verify=BASH32-T12-PARSE\n"
        "Scenario: t12_acceptance_closure.sh parses under bash 3.2\n"
        "  Given the file `scripts/ci/tests/t12_acceptance_closure.sh`\n"
        "  When `/bin/bash -n scripts/ci/tests/t12_acceptance_closure.sh` runs\n"
        "  Then it exits 0 with no parse errors\n"
        "Verify: `bash scripts/ci/tests/board.sh BASH32-T12-PARSE`\n\n"
        "### P2 — t0_record_manifests.sh parses under bash 3.2\n"
        "@verify=BASH32-T0-PARSE\n"
        "Scenario: t0_record_manifests.sh parses under bash 3.2\n"
        "  Given the file `scripts/ci/tests/t0_record_manifests.sh`\n"
        "  When `/bin/bash -n scripts/ci/tests/t0_record_manifests.sh` runs\n"
        "  Then it exits 0 with no parse errors\n"
        "Verify: `bash scripts/ci/tests/board.sh BASH32-T0-PARSE`\n\n"
        "### P3 — t20_record_reconcile.sh parses under bash 3.2\n"
        "@verify=BASH32-T20-PARSE\n"
        "Scenario: t20_record_reconcile.sh parses under bash 3.2\n"
        "  Given the file `scripts/ci/tests/t20_record_reconcile.sh`\n"
        "  When `/bin/bash -n scripts/ci/tests/t20_record_reconcile.sh` runs\n"
        "  Then it exits 0 with no parse errors\n"
        "Verify: `bash scripts/ci/tests/board.sh BASH32-T20-PARSE`\n\n"
        "### P4 — the fixed harnesses still execute\n"
        "@verify=BASH32-RUNTIME\n"
        "Scenario: the fixed harnesses still execute\n"
        "  Given the three fixed test harnesses\n"
        "  When each test script runs on the test data\n"
        "  Then each exits 0 and produces the expected results\n"
        "Verify: `bash scripts/ci/tests/board.sh BASH32-RUNTIME`\n\n"
        "## Dependencies\n\n"
        "| Relation | Issue | Why | State |\n|---|---|---|---|\n"
        "| related | #3352 | this unit | open |\n\n"
        "## Definition of ready\n\n"
        "- [x] **Independent** — three test harness files; no blocked-by on another unit.\n"
        "- [x] **Negotiable** — the heredoc-to-variable pattern is fixed; edit placement is "
        "settled at delivery.\n"
        "- [x] **Valuable** — removes the bash 3.2 parse failure measured on macOS system "
        "bash.\n"
        "- [x] **Estimable** — three scripts listed with baseline "
        "main@fb79df18003abbf387153a0df999ce1303783c61.\n"
        "- [x] **Small** — three test harnesses, one branch and one PR for #3352.\n"
        "- [x] **Testable** — BASH32-T12-PARSE runs `/bin/bash -n` in the fixture matrix.\n\n"
        "## Definition of done\n\n"
        "| Acceptance scenario | Evidence at completion | Verify: |\n|---|---|---|\n"
        "| BASH32-T12-PARSE | to fill | `bash scripts/ci/tests/board.sh BASH32-T12-PARSE` |\n"
        "| BASH32-T0-PARSE | to fill | `bash scripts/ci/tests/board.sh BASH32-T0-PARSE` |\n"
        "| BASH32-T20-PARSE | to fill | `bash scripts/ci/tests/board.sh BASH32-T20-PARSE` |\n"
        "| BASH32-RUNTIME | to fill | `bash scripts/ci/tests/board.sh BASH32-RUNTIME` |\n"
    )
    repaired_gaps = contract_gaps(
        repaired_3352_body,
        require_invest=True,
        require_story=True,
        require_routes=True,
        require_produced_gates=True,
        strict_programme_values=True,
    )
    total += 1
    if repaired_gaps == []:
        print("ok: QBRD.5 repaired #3352 body passes the issue-content contract")
    else:
        failures += 1
        print(f"FAIL: QBRD.5 repaired #3352 gaps {repaired_gaps!r}")

    live_now = dt.datetime(2026, 12, 22, 8, 18, tzinfo=dt.timezone.utc)
    created_3352 = dt.datetime(2026, 12, 22, 7, 16, 31, tzinfo=dt.timezone.utc)
    prs_3358 = [
        {"number": 3358, "head": "issue/3352-bash32-clean", "closes": [3352]}
    ]
    legacy_3352_issue = {
        **issue(3352, [], legacy_3352_body, created=created_3352, unit=False),
        "updated": created_3352,
    }
    qbrd5_fixes, qbrd5_reports = plan(
        [legacy_3352_issue], prs_3358, [], blocker_state, live_now
    )
    total += 1
    if (
        qbrd5_fixes == []
        and [(r["rule"], r["number"]) for r in qbrd5_reports] == [("R", 3352)]
        and "#3358" in qbrd5_reports[0]["why"]
        and "`Goal` section" in qbrd5_reports[0]["why"]
    ):
        print(
            "ok: QBRD.5 open PR #3358 closing #3352 is reported R for the contract gap"
        )
    else:
        failures += 1
        print(f"FAIL: QBRD.5 PR #3358 reports {qbrd5_reports!r}")

    repaired_3352_issue = {
        **issue(
            3352,
            [CLAIMED],
            repaired_3352_body,
            created=created_3352,
            unit=True,
        ),
        "updated": created_3352,
    }
    qbrd5_ok_fixes, qbrd5_ok_reports = plan(
        [repaired_3352_issue],
        prs_3358,
        ["issue/3352-bash32-clean"],
        blocker_state,
        live_now,
    )
    total += 1
    if qbrd5_ok_fixes == [] and qbrd5_ok_reports == []:
        print(
            "ok: QBRD.5 repaired #3352 with one branch passes with no R or P report"
        )
    else:
        failures += 1
        print(f"FAIL: QBRD.5 repaired #3352 reports {qbrd5_ok_reports!r}")

    total += 1
    record = contract_json(7, ["x"])
    if (
        record["schema"] == CONTRACT_SCHEMA
        and record["issue"] == 7
        and record["ready"] is False
        and record["gaps"] == ["x"]
        and record["at"].endswith("Z")
    ):
        print("ok: contract — the unit-contract/v1 record")
    else:
        failures += 1
        print(f"FAIL: contract — the unit-contract/v1 record: {record!r}")

    # The comment is the only thing a human reads on the issue; it must name its evidence.
    fix = {"number": 149, "branch": "issue/149-work-store", "pr": 150,
           "evidence": ["branch `issue/149-work-store`", "open PR #150"]}
    body = comment_for(fix)
    for needle in ("status:claimed", "#150", "issue/149-work-store", "not free to claim"):
        total += 1
        if needle in body:
            print(f"ok: comment names {needle!r}")
        else:
            failures += 1
            print(f"FAIL: comment omits {needle!r}")

    # The release comment must name the closed blockers, not just the move.
    release = {"number": 121, "title": "the P0 seed unit", "evidence": ["#120 closed"]}
    body = release_comment_for(release)
    for needle in ("status:ready", "#120 closed", "free to claim"):
        total += 1
        if needle in body:
            print(f"ok: release comment names {needle!r}")
        else:
            failures += 1
            print(f"FAIL: release comment omits {needle!r}")

    # `apply()` is the half that moves the label; a planner-only fixture would not catch a
    # release fix that forgot to remove `status:blocked` or clear the Claim block. Record the
    # gh calls, write nothing; search the record, because the body PATCH comes before the edit.
    global gh
    recorded = []
    original = gh

    def recorder(*args):
        recorded.append(list(args))
        return ""

    gh = recorder
    try:
        applied, failed = apply(
            [{"rule": "B", "release": True, "number": 121, "title": "the P0 seed unit",
              "evidence": ["#120 closed"],
              "body": (
                  "## Claim\n\n| Field | Value |\n|---|---|\n"
                  "| Branch | issue/121-p0-seed |\n"
                  "| HEAD | 0123abc |\n"
              )}],
            "owner/repo",
        )
    finally:
        gh = original

    def first_index(predicate):
        return next((i for i, row in enumerate(recorded) if predicate(row)), None)

    patch_index = first_index(
        lambda row: row[:3] == ["api", "-X", "PATCH"]
        and any("| Branch | — |" in part for part in row)
    )
    label_index = first_index(
        lambda row: "--remove-label" in row
        and BLOCKED in row
        and "--add-label" in row
        and READY in row
    )
    total += 1
    if (
        not failed
        and applied
        and patch_index is not None
        and label_index is not None
        and patch_index < label_index
        and any("free to claim" in part for row in recorded for part in row)
    ):
        print("ok: release fix clears the claim block before removing blocked and adding ready")
    else:
        failures += 1
        print(f"FAIL: release fix did not clear the claim block first (recorded {recorded!r})")

    # The other rule A move: a ready issue with an open blocker loses `ready` and gains
    # `blocked`, and the comment names the open blocker.
    recorded.clear()
    gh = recorder
    try:
        applied, failed = apply(
            [{"rule": "A", "number": 1743, "title": "ready with an open dependency",
              "to_blocked": True, "blockers": [151], "evidence": ["#151 open"]}],
            "owner/repo",
        )
    finally:
        gh = original
    blocked_edit = next(
        (
            row for row in recorded
            if "--remove-label" in row
            and READY in row
            and "--add-label" in row
            and BLOCKED in row
        ),
        [],
    )
    total += 1
    if (
        not failed
        and applied
        and blocked_edit
        and any("#151" in part for row in recorded for part in row)
    ):
        print("ok: ready+open blocker moves to blocked and names #151")
    else:
        failures += 1
        print(f"FAIL: ready+open blocker did not move to blocked (recorded {recorded!r})")

    # A ready+blocked issue must lose `ready` without being claimed: `blocked` is not claimable,
    # and a fix that added `claimed` would leave two state labels on the issue.
    total += 1
    conflict, _ = plan(
        [issue(72, [READY, BLOCKED], "Blocker: #151\n")],
        [], ["issue/72-plan-spine"], blocker_state, now,
    )
    if conflict and conflict[0]["blocked"] and "keeps `status:blocked`" in comment_for(conflict[0]):
        print("ok: ready+blocked keeps the block instead of claiming it")
    else:
        failures += 1
        print("FAIL: ready+blocked would claim an issue that is still blocked")

    # Every online readiness mode resolves the same default tranche context (conveyor#3328):
    # readiness_verdict (the shared derivation of --dor/--claim-check/--branch-claim/--not-ready/
    # --dor-metrics) and the contract parser see the same Programme Tranche refusal.
    global DEFAULT_TRANCHE_SOURCE
    import tempfile as _tempfile

    with _tempfile.TemporaryDirectory() as tranche_tmp:
        fixture_path = os.path.join(tranche_tmp, "msp.json")
        with open(fixture_path, "w", encoding="utf-8") as handle:
            json.dump(tranche_table, handle)
        saved_source = DEFAULT_TRANCHE_SOURCE
        try:
            DEFAULT_TRANCHE_SOURCE = fixture_path
            default_ctx = online_tranche_context(None)
        finally:
            DEFAULT_TRANCHE_SOURCE = saved_source
    total += 1
    raw_issue = {
        "number": 9100,
        "labels": [{"name": "unit"}],
        "createdAt": "2026-12-22T00:00:00Z",
        "body": body_with_tranche("20"),
    }
    code, gaps, _ = readiness_verdict("fixture/repo", raw_issue, tranche=default_ctx)
    parser_gaps = contract_gaps(
        raw_issue["body"],
        require_invest=True,
        require_story=True,
        strict_programme_values=True,
        tranche_table=default_ctx.get("tranche_table"),
        tranche_source=default_ctx.get("tranche_source"),
        tranche_error=default_ctx.get("tranche_error"),
    )
    if code == 1 and any("Tranche 20" in gap for gap in gaps) and any(
        "Tranche 20" in gap for gap in parser_gaps
    ):
        print(
            "ok: contract — the online readiness default resolves the tranche source for "
            "readiness_verdict and the contract parser alike"
        )
    else:
        failures += 1
        print(
            f"FAIL: contract — online tranche default: readiness {gaps!r} vs parser "
            f"{parser_gaps!r}"
        )
    total += 1
    explicit_ctx = {"tranche_table": tranche_table, "tranche_source": "fixture"}
    if online_tranche_context(explicit_ctx) is explicit_ctx:
        print("ok: contract — an explicit --tranche-table overrides the default source")
    else:
        failures += 1
        print("FAIL: contract — explicit tranche table did not override the default source")

    # Offline preview with no configured tranche source fails closed naming the missing source
    # (conveyor#3328 finding 1): a numeric Tranche must never skip resolution.
    total += 1
    missing_ctx = {
        "tranche_table": None,
        "tranche_source": "--tranche-table",
        "tranche_error": "no tranche table supplied to --contract-body",
    }
    gaps = contract_gaps(
        body_with_tranche("20"),
        require_invest=True,
        require_story=True,
        strict_programme_values=True,
        tranche_table=missing_ctx["tranche_table"],
        tranche_source=missing_ctx["tranche_source"],
        tranche_error=missing_ctx["tranche_error"],
    )
    joined = "; ".join(gaps)
    if "--tranche-table" in joined and "unreadable" in joined and "Tranche 20" in joined:
        print(
            "ok: contract — the offline preview with no tranche source fails closed naming "
            "the missing source"
        )
    else:
        failures += 1
        print(f"FAIL: contract — missing offline tranche source: gaps {gaps!r}")

    fixture_ctx = {"tranche_table": tranche_table, "tranche_source": "fixture"}

    # Rule P and Rule R resolve the tranche through plan() (conveyor#3328 finding 3): a
    # missing tranche is reported P/R, and a valid one raises neither gap.
    late = dt.datetime(2026, 12, 22, 8, 18, tzinfo=dt.timezone.utc)
    invalid_p_issue = issue(
        9400, ["status:not-ready"], body_with_tranche("20"), created=late
    )
    p_fixes, p_reports = plan(
        [invalid_p_issue], [], [], blocker_state, late, tranche=fixture_ctx
    )
    total += 1
    if (
        p_fixes == []
        and [(r["rule"], r["number"]) for r in p_reports] == [("P", 9400)]
        and "Tranche 20" in p_reports[0]["why"]
        and "missing" in p_reports[0]["why"]
    ):
        print("ok: plan — Rule P resolves the tranche and reports a missing tranche 20")
    else:
        failures += 1
        print(f"FAIL: plan — Rule P tranche missing report {p_reports!r}")

    valid_p_issue = issue(
        9401, ["status:not-ready"], body_with_tranche("0"), created=late
    )
    p_fixes, p_reports = plan(
        [valid_p_issue], [], [], blocker_state, late, tranche=fixture_ctx
    )
    total += 1
    if p_fixes == [] and p_reports == []:
        print("ok: plan — Rule P accepts a valid tranche 0 with the supplied context")
    else:
        failures += 1
        print(f"FAIL: plan — Rule P valid tranche report {p_reports!r}")

    invalid_r_pr = [{"number": 9402, "head": "issue/9402-x", "closes": [9402]}]
    r_fixes, r_reports = plan(
        [invalid_p_issue | {"number": 9402}],
        invalid_r_pr,
        [],
        blocker_state,
        late,
        tranche=fixture_ctx,
    )
    total += 1
    if (
        r_fixes == []
        and [(r["rule"], r["number"]) for r in r_reports] == [("P", 9402), ("R", 9402)]
        and "Tranche 20" in r_reports[1]["why"]
    ):
        print("ok: plan — Rule R resolves the tranche through pr_contract_issue_gaps")
    else:
        failures += 1
        print(f"FAIL: plan — Rule R tranche report {r_reports!r}")

    # Rule R mirrors pr-contract's produced-gate issue_state lookup (conveyor#3377 finding 1):
    # an `acceptance-blocked-by` whose state is not "open" is a gap; an open gate is clean.
    def produced_body(blocker: int) -> str:
        body = body_with_tranche("0").replace(
            "  Verify: `true`", "  Verify: live: the endpoint answers"
        )
        return body.replace(
            "### Dependencies\n| Relation | Issue | Why | State |\n|---|---|---|---|",
            "### Dependencies\n| Relation | Issue | Why | State |\n|---|---|---|---|\n"
            f"| acceptance-blocked-by | #{blocker} | the gate | open |",
        )

    produced_unknown = issue(
        9410, [CLAIMED], produced_body(777), created=late
    )
    r_fixes, r_reports = plan(
        [produced_unknown],
        [{"number": 9411, "head": "issue/9410-x", "closes": [9410]}],
        [],
        blocker_state,
        late,
        tranche=fixture_ctx,
    )
    total += 1
    if (
        r_fixes == []
        and [(r["rule"], r["number"]) for r in r_reports] == [("R", 9410)]
        and "#777" in r_reports[0]["why"]
        and "not an open issue" in r_reports[0]["why"]
    ):
        print("ok: plan — Rule R passes the issue-state callable for the produced gate")
    else:
        failures += 1
        print(f"FAIL: plan — Rule R produced-gate report {r_reports!r}")

    produced_open = issue(9412, [CLAIMED], produced_body(151), created=late)
    r_fixes, r_reports = plan(
        [produced_open],
        [{"number": 9413, "head": "issue/9412-x", "closes": [9412]}],
        [],
        blocker_state,
        late,
        tranche=fixture_ctx,
    )
    total += 1
    if r_fixes == [] and r_reports == []:
        print("ok: plan — Rule R accepts a produced gate whose issue is open")
    else:
        failures += 1
        print(f"FAIL: plan — Rule R open produced gate report {r_reports!r}")

    # Rule B uses all_blockers() so a typed `blocked-by` dependency row gates release exactly
    # as a `Blocker:` line does (conveyor#3377 finding 2); it cannot flip-flop with Rule A.
    dep_body = (
        "## Dependencies\n\n"
        "| Relation | Issue | Why | State |\n|---|---|---|---|\n"
        "| blocked-by | #{dep} | the dependency | open |\n"
    )
    blocked_closed_plain_open_dep = issue(
        9420, [BLOCKED], "Blocker: #120\n" + dep_body.format(dep="#151")
    )
    b_fixes, b_reports = plan(
        [blocked_closed_plain_open_dep], [], [], blocker_state, now
    )
    total += 1
    if b_fixes == [] and b_reports == []:
        print(
            "ok: plan — Rule B keeps a block whose dependency blocker is open (no flip-flop)"
        )
    else:
        failures += 1
        print(f"FAIL: plan — Rule B open dependency roll {b_fixes!r} {b_reports!r}")

    blocked_closed_plain_missing_dep = issue(
        9421, [BLOCKED], "Blocker: #120\n" + dep_body.format(dep="#999")
    )
    b_fixes, b_reports = plan(
        [blocked_closed_plain_missing_dep], [], [], blocker_state, now
    )
    total += 1
    if (
        b_fixes == []
        and [(r["rule"], r["number"]) for r in b_reports] == [("B", 9421)]
        and "#999 missing" in b_reports[0]["why"]
    ):
        print("ok: plan — Rule B refuses release when a dependency blocker is missing")
    else:
        failures += 1
        print(f"FAIL: plan — Rule B missing dependency report {b_fixes!r} {b_reports!r}")

    blocked_closed_plain_unknown_dep = issue(
        9422, [BLOCKED], "Blocker: #120\n" + dep_body.format(dep="#777")
    )
    b_fixes, b_reports = plan(
        [blocked_closed_plain_unknown_dep], [], [], blocker_state, now
    )
    total += 1
    if (
        b_fixes == []
        and [(r["rule"], r["number"]) for r in b_reports] == [("B", 9422)]
        and "#777 unknown" in b_reports[0]["why"]
    ):
        print("ok: plan — Rule B refuses release when a dependency blocker is unknown")
    else:
        failures += 1
        print(f"FAIL: plan — Rule B unknown dependency report {b_fixes!r} {b_reports!r}")

    blocked_closed_plain_closed_dep = issue(
        9423, [BLOCKED], "Blocker: #120\n" + dep_body.format(dep="#120")
    )
    b_fixes, b_reports = plan(
        [blocked_closed_plain_closed_dep], [], [], blocker_state, now
    )
    total += 1
    if (
        [f["number"] for f in b_fixes] == [9423]
        and b_reports == []
        and b_fixes[0].get("release")
    ):
        print("ok: plan — Rule B releases only when the dependency blocker is also closed")
    else:
        failures += 1
        print(f"FAIL: plan — Rule B closed dependency release {b_fixes!r} {b_reports!r}")

    # Rules P and R are computed before the fix branches (conveyor#3377 finding 3): a
    # ready/duplicate/blocked fix path must not hide them behind a continue.
    no_programme = "### Goal\nOne outcome that is true after this lands.\n"
    branch_fix_issue = issue(9430, [READY], no_programme, created=late)
    p_fixes, p_reports = plan(
        [branch_fix_issue],
        [],
        ["issue/9430-x"],
        blocker_state,
        late,
        tranche=fixture_ctx,
    )
    total += 1
    if (
        [f["number"] for f in p_fixes] == [9430]
        and [(r["rule"], r["number"]) for r in p_reports] == [("P", 9430)]
    ):
        print("ok: plan — a ready+evidence fix does not hide the Rule P gap")
    else:
        failures += 1
        print(f"FAIL: plan — ready+evidence P gap {p_fixes!r} {p_reports!r}")

    pr_fix_issue = issue(9431, [READY], no_programme, created=late)
    p_fixes, p_reports = plan(
        [pr_fix_issue],
        [{"number": 9432, "head": "issue/9431-x", "closes": [9431]}],
        ["issue/9431-x"],
        blocker_state,
        late,
        tranche=fixture_ctx,
    )
    total += 1
    if (
        [f["number"] for f in p_fixes] == [9431]
        and [(r["rule"], r["number"]) for r in p_reports] == [("P", 9431), ("R", 9431)]
    ):
        print("ok: plan — a ready+evidence fix does not hide the Rule P and R gaps")
    else:
        failures += 1
        print(f"FAIL: plan — ready+evidence P/R gaps {p_fixes!r} {p_reports!r}")

    blocked_fix_issue = issue(
        9433, [READY], "Blocker: #151\n" + no_programme, created=late
    )
    p_fixes, p_reports = plan(
        [blocked_fix_issue], [], [], blocker_state, late, tranche=fixture_ctx
    )
    total += 1
    if (
        [f["number"] for f in p_fixes] == [9433]
        and p_fixes[0].get("to_blocked")
        and [(r["rule"], r["number"]) for r in p_reports] == [("P", 9433)]
    ):
        print("ok: plan — a ready+open-blocker fix does not hide the Rule P gap")
    else:
        failures += 1
        print(f"FAIL: plan — ready+open-blocker P gap {p_fixes!r} {p_reports!r}")

    duplicate_fix_issue = issue(9434, [READY], no_programme, created=late)
    d_fixes, d_reports = plan(
        [duplicate_fix_issue],
        [{"number": 9435, "head": "issue/9434-x", "closes": [9434]}],
        ["issue/9434-a", "issue/9434-b"],
        blocker_state,
        late,
        tranche=fixture_ctx,
    )
    total += 1
    if (
        d_fixes == []
        and [(r["rule"], r["number"]) for r in d_reports]
        == [("D", 9434), ("P", 9434), ("R", 9434)]
    ):
        print(
            "ok: plan — a duplicate branch report does not hide the Rule P and R gaps"
        )
    else:
        failures += 1
        print(f"FAIL: plan — duplicate-branch P/R gaps {d_fixes!r} {d_reports!r}")

    # ── programme governance rules G1-G12 (issue #3398, session 5) ─────────────────────────
    gov_now = dt.datetime(2026, 12, 22, 9, 0, tzinfo=dt.timezone.utc)
    gov_created = dt.datetime(2026, 12, 1, 9, 0, tzinfo=dt.timezone.utc)

    def gov_body(tranche: str) -> str:
        return (
            "## Programme\n\n"
            "| Field | Value |\n|---|---|\n"
            f"| Tranche | {tranche} |\n"
            "| Brief | docs/plans/03-DELIVERY.md |\n"
            "| ADM phase/plateau | none (no architecture change) |\n"
            "| Benefits | enabling |\n"
        )

    unfilled_dod = gov_body("15") + (
        "\n## Definition of done\n\n"
        "| Scenario | Evidence | Verify |\n|---|---|---|\n"
        "| `GD.1` | to fill | `bash scripts/ci/tests/x.sh GD.1` |\n"
    )
    filled_dod = gov_body("15") + (
        "\n## Definition of done\n\n"
        "| Scenario | Evidence | Verify |\n|---|---|---|\n"
        "| `GD.1` | `bash scripts/ci/tests/x.sh GD.1` passed exit 0 at abc1234 | "
        "`bash scripts/ci/tests/x.sh GD.1` |\n"
    )

    closed_unfilled = {
        **issue(9501, ["status:claimed"], unfilled_dod, created=gov_created),
        "state": "CLOSED",
    }
    closed_filled = {
        **issue(9502, [CLAIMED], filled_dod, created=gov_created),
        "state": "CLOSED",
    }
    closed_filled_linked = {
        **issue(9503, [], filled_dod, created=gov_created),
        "state": "CLOSED",
    }
    linked_pr = [{"number": 9603, "head": "issue/9503-x", "closes": [9503], "state": "MERGED"}]

    g_reports = governance_reports(
        [closed_unfilled, closed_filled, closed_filled_linked], linked_pr
    )
    total += 1
    if (
        [(r["rule"], r["number"]) for r in g_reports if r["rule"] == "G1"]
        == [("G1", 9501)]
        and any(r["rule"] == "G1" and "to fill" in r["why"] for r in g_reports)
    ):
        print("ok: governance — G1 reports a closed unit with `to fill` DoD evidence only")
    else:
        failures += 1
        print(f"FAIL: governance — G1 unfilled DoD {g_reports!r}")
    total += 1
    if (
        [(r["rule"], r["number"]) for r in g_reports if r["rule"] == "G2"]
        == [("G2", 9501), ("G2", 9502)]
        and not any(r["rule"] == "G2" and r["number"] == 9503 for r in g_reports)
    ):
        print("ok: governance — G2 reports closed issues still status:claimed only")
    else:
        failures += 1
        print(f"FAIL: governance — G2 closed claimed {g_reports!r}")
    total += 1
    if (
        [(r["rule"], r["number"]) for r in g_reports if r["rule"] == "G3"]
        == [("G3", 9501), ("G3", 9502)]
        and not any(r["rule"] == "G3" and r["number"] == 9503 for r in g_reports)
    ):
        print("ok: governance — G3 reports closed units with no linked PR only")
    else:
        failures += 1
        print(f"FAIL: governance — G3 no linked PR {g_reports!r}")

    # G4/G5/G6: incomplete open unit vs complete open unit (with rollup + tranche table).
    incomplete_unit = {**issue(9510, [], gov_body("15"), created=gov_created)}
    complete_unit = {
        **issue(9511, ["T15"], filled_dod, created=gov_created),
        "milestone": "T15",
        "parent": 2415,
    }
    rollup_2415 = {
        **issue(2415, ["rollup", "T15"], title="T15 — tranche rollup", unit=False),
        "state": "OPEN",
    }
    tranche_ctx = {
        "tranche_table": {
            "tranches": [{"number": 15, "state": "authorised", "authorised_at": "x"}],
            "tranche_reviews": [{"tranche_number": 15, "decision": "continue"}],
            "tranche_reconciliation": [],
        }
    }
    g_reports = governance_reports(
        [incomplete_unit, complete_unit, rollup_2415], [], tranche=tranche_ctx
    )
    total += 1
    if (
        [(r["rule"], r["number"]) for r in g_reports]
        == [("G4", 9510), ("G5", 9510), ("G6", 9510)]
    ):
        print("ok: governance — G4/G5/G6 report missing milestone, T-label and rollup parent only")
    else:
        failures += 1
        print(f"FAIL: governance — G4/G5/G6 {g_reports!r}")
    total += 1
    if "T15" not in complete_unit["labels"] or complete_unit.get("milestone") != "T15":
        failures += 1
    else:
        print("ok: governance — a complete open unit raises no G4/G5/G6 gap")

    # G7: label/milestone contradiction vs the Programme Tranche row.
    wrong_unit = {
        **issue(9512, ["T9"], filled_dod, created=gov_created),
        "milestone": "T9",
        "parent": 2415,
    }
    g_reports = [
        r for r in governance_reports([wrong_unit, rollup_2415], [])
        if r["rule"] == "G7"
    ]
    total += 1
    if (
        [(r["rule"], r["number"]) for r in g_reports] == [("G7", 9512)]
        and "T9" in g_reports[0]["why"]
        and "T15" in g_reports[0]["why"]
    ):
        print("ok: governance — G7 reports a label/milestone that contradicts Programme Tranche")
    else:
        failures += 1
        print(f"FAIL: governance — G7 contradiction {g_reports!r}")

    # G8: rollup over the 90-child threshold; 90 is clean.
    over_rollup = {
        **issue(1290, ["rollup"], title="Programme backlog (rollup)", unit=False),
        "children": list(range(10001, 10092)),
    }
    at_rollup = {
        **issue(1291, ["rollup"], title="At threshold (rollup)", unit=False),
        "children": list(range(10101, 10191)),
    }
    g_reports = governance_reports([over_rollup, at_rollup], [])
    total += 1
    if (
        [(r["rule"], r["number"]) for r in g_reports if r["rule"] == "G8"]
        == [("G8", 1290)]
        and len(g_reports[0]["data"]["overflow"]) == 1
    ):
        print("ok: governance — G8 reports a rollup over 90 direct sub-issues and 90 is clean")
    else:
        failures += 1
        print(f"FAIL: governance — G8 threshold {g_reports!r}")

    # G9: direct child of #784 that is a unit or a closed rollup (open rollup is valid).
    direct_unit = {
        **issue(9520, ["T15"], filled_dod, created=gov_created),
        "milestone": "T15",
        "parent": 784,
    }
    closed_rollup = {
        **issue(3384, ["rollup"], title="T0 — closed archive", unit=False),
        "state": "CLOSED",
        "parent": 784,
    }
    open_rollup = {
        **issue(2415, ["rollup", "T15"], unit=False),
        "state": "OPEN",
        "parent": 784,
    }
    g_reports = governance_reports(
        [direct_unit, closed_rollup, open_rollup, rollup_2415],
        [],
        tranche=tranche_ctx,
    )
    total += 1
    g9 = [(r["rule"], r["number"]) for r in g_reports if r["rule"] == "G9"]
    if g9 == [("G9", 9520), ("G9", 3384)]:
        print("ok: governance — G9 reports units and closed rollups directly under #784")
    else:
        failures += 1
        print(f"FAIL: governance — G9 direct children {g9!r}")

    # G10: tranche rollup-less (T16 in the table without a rollup).
    ctx_two = {
        "tranche_table": {
            "tranches": [
                {"number": 15, "state": "authorised", "authorised_at": "x"},
                {"number": 16, "state": "planned"},
            ],
            "tranche_reviews": [],
            "tranche_reconciliation": [],
        }
    }
    g_reports = governance_reports([rollup_2415], [], tranche=ctx_two)
    total += 1
    if [(r["rule"], r.get("ref")) for r in g_reports] == [("G10", "T16")]:
        print("ok: governance — G10 reports a tranche with no rollup (T16) only")
    else:
        failures += 1
        print(f"FAIL: governance — G10 rollup-less {g_reports!r}")
    rollup_t16 = {
        **issue(2447, ["rollup", "T16"], title="T16 — tranche rollup", unit=False),
        "state": "OPEN",
    }
    g_reports = governance_reports([rollup_2415, rollup_t16], [], tranche=ctx_two)
    total += 1
    if g_reports == []:
        print("ok: governance — a rollup for every tranche raises no G10")
    else:
        failures += 1
        print(f"FAIL: governance — G10 clean {g_reports!r}")

    # T0 is a real tranche, never falsy (finding 5): a T0 unit derives tranche 0 from its
    # Programme row (or T0 label/milestone) and G9 resolves the open T0 rollup #1285.
    ctx_zero = {
        "tranche_table": {
            "tranches": [{"number": 0, "state": "authorised", "authorised_at": "x"}],
            "tranche_reviews": [],
            "tranche_reconciliation": [],
        }
    }
    t0_unit = {
        **issue(9530, [], gov_body("`0` — T0 programme board tooling"),
                created=gov_created),
    }
    rollup_t0 = {
        **issue(1285, ["rollup", "T0"], title="T0 — tranche rollup", unit=False),
        "state": "OPEN",
    }
    t0_direct = {
        **issue(9531, ["T0"], gov_body("0"), created=gov_created),
        "milestone": "T0",
        "parent": 784,
    }
    g_reports = governance_reports([t0_unit, t0_direct, rollup_t0], [], tranche=ctx_zero)
    total += 1
    g_reports_0456 = [
        (r["rule"], r["number"], (r.get("data") or {}).get("tranche"))
        for r in g_reports if r["rule"] in ("G4", "G5", "G6")
    ]
    g9_t0 = [r for r in g_reports if r["rule"] == "G9" and r["number"] == 9531]
    if (
        g_reports_0456 == [("G4", 9530, 0), ("G5", 9530, 0), ("G6", 9530, 0)]
        and len(g9_t0) == 1
        and g9_t0[0]["data"]["tranche"] == 0
        and g9_t0[0]["data"]["target_rollup"] == 1285
    ):
        print("ok: governance — T0 units derive tranche 0 and resolve the T0 rollup #1285")
    else:
        failures += 1
        print(f"FAIL: governance — T0 derivation {g_reports!r}")

    # G10: a closed tranche with an existing closed rollup is satisfied (T13 + #1287); an active
    # tranche with only a closed rollup still lacks an open rollup.
    ctx_closed = {
        "tranche_table": {
            "tranches": [
                {"number": 13, "state": "closed"},
                {"number": 14, "state": "authorised"},
                {"number": 15, "state": "authorised"},
            ],
            "tranche_reviews": [],
            "tranche_reconciliation": [],
        }
    }
    closed_rollup_t13 = {
        **issue(1287, ["rollup", "T13"], title="T13 — tranche rollup", unit=False),
        "state": "CLOSED",
        "parent": 784,
    }
    closed_rollup_t15 = {
        **issue(2415, ["rollup", "T15"], title="T15 — tranche rollup", unit=False),
        "state": "CLOSED",
    }
    g_reports = governance_reports(
        [closed_rollup_t13, closed_rollup_t15], [], tranche=ctx_closed
    )
    total += 1
    if [(r["rule"], r.get("ref")) for r in g_reports if r["rule"] == "G10"] == [
        ("G10", "T14"), ("G10", "T15")
    ]:
        print("ok: governance — G10 accepts a closed rollup for a closed tranche and requires an open one otherwise")
    else:
        failures += 1
        print(f"FAIL: governance — G10 closed rollup {g_reports!r}")

    # G4/G6/G7 tightened to the delivery contract: a non-tranche milestone ("Sprint 1") is
    # reported by G4 and contradicts the Programme Tranche (G7); a non-rollup or closed-rollup
    # parent is reported by G6 (a unit directly under #784 stays G9's).
    plain_issue = {
        **issue(9999, [], title="ordinary issue", unit=False),
        "state": "OPEN",
    }
    sprint_unit = {
        **issue(9532, ["T15"], filled_dod, created=gov_created),
        "milestone": "Sprint 1",
        "parent": 2415,
    }
    non_rollup_parent_unit = {
        **issue(9533, ["T15"], filled_dod, created=gov_created),
        "milestone": "T15",
        "parent": 9999,
    }
    closed_rollup_parent_unit = {
        **issue(9534, ["T15"], filled_dod, created=gov_created),
        "milestone": "T15",
        "parent": 2416,
    }
    closed_rollup_2416 = {
        **issue(2416, ["rollup", "T15"], title="T15 — old rollup", unit=False),
        "state": "CLOSED",
    }
    g_reports = governance_reports(
        [
            sprint_unit,
            non_rollup_parent_unit,
            closed_rollup_parent_unit,
            plain_issue,
            closed_rollup_2416,
            rollup_2415,
        ],
        [],
        tranche=tranche_ctx,
    )
    total += 1
    reported = {
        (r["rule"], r["number"]): r["why"] for r in g_reports
        if r["rule"] in ("G4", "G6", "G7")
    }
    if (
        "Sprint 1" in reported.get(("G4", 9532), "")
        and "Sprint 1" in reported.get(("G7", 9532), "")
        and "not an open rollup" in reported.get(("G6", 9533), "")
        and "not an open rollup" in reported.get(("G6", 9534), "")
        and ("G6", 9532) not in reported
        and ("G7", 9533) not in reported
    ):
        print("ok: governance — G4/G7 flag a non-tranche milestone and G6 requires an open rollup parent")
    else:
        failures += 1
        print(f"FAIL: governance — G4/G6/G7 tightened {g_reports!r}")

    # G11/G12: snapshot closed tranche with active projects + count contradiction; clean both ways.
    snapshot_bad = normalize_programme_snapshot(
        {
            "generated_at": "2026-12-21T08:18:20Z",
            "tranches": [
                {"number": 14, "state": "closed"},
                {"number": 15, "state": "authorised"},
            ],
            "tranche_review": [],
            "tranche_reviews": [],
            "tranche_reconciliation": [
                {
                    "number": 14,
                    "declared_state": "closed",
                    "projects": {
                        "closed": 1, "active": 5, "draft": 0, "paused": 1,
                        "archived": 0, "total": 6,
                    },
                },
                {
                    "number": 15,
                    "declared_state": "authorised",
                    "projects": {
                        "closed": 0, "active": 14, "draft": 1, "paused": 1,
                        "archived": 0, "total": 14,
                    },
                },
            ],
        },
        source="fixture",
    )
    g_reports = [
        r for r in governance_reports([], [], snapshot=snapshot_bad)
        if r["rule"] in ("G11", "G12")
    ]
    total += 1
    if (
        [(r["rule"], r.get("ref")) for r in g_reports]
        == [("G11", "T14"), ("G12", "T14"), ("G12", "T15")]
        and "5 active" in g_reports[0]["why"]
    ):
        print("ok: governance — G11/G12 report closed active tranche and reconciliation sum/total")
    else:
        failures += 1
        print(f"FAIL: governance — G11/G12 bad snapshot {g_reports!r}")
    snapshot_clean = normalize_programme_snapshot(
        {
            "generated_at": "2026-12-22T00:00:00Z",
            "tranches": [{"number": 14, "state": "authorised"}],
            "tranche_reviews": [],
            "tranche_reconciliation": [
                {
                    "number": 14,
                    "declared_state": "authorised",
                    "projects": {
                        "closed": 1, "active": 5, "draft": 0, "paused": 1,
                        "archived": 0, "total": 7,
                    },
                }
            ],
        },
        source="fixture",
    )
    g_reports = [
        r for r in governance_reports([], [], snapshot=snapshot_clean)
        if r["rule"] in ("G11", "G12")
    ]
    total += 1
    if g_reports == []:
        print("ok: governance — a reopened tranche with consistent counts raises no G11/G12")
    else:
        failures += 1
        print(f"FAIL: governance — clean snapshot {g_reports!r}")

    # The tracked dossier fallback parses the same facts from PROGRAMME-PROGRESS.md.
    progress_fixture = """# Programme progress
snapshot generated **2026-12-21T08:18:20Z**
## 3. Tranches

| Tranche | State | authorised_at | review_at | Projects (reconciliation) | Snapshot projects | Review decision(s) | Flags |
|---|---|---|---|---|---|---|---|
| 0 | `closed` | — | 2026-11-17T00:00:00+00:00 | closed 3, active 5, draft 0, paused 0, archived 0, total 8 | P0 | continue (2026-12-21) | none |
| 15 | `authorised` | 2026-12-15T10:53:46+00:00 | — | closed 0, active 14, draft 1, paused 1, archived 0, total 14 | ASSET | — | review_missing |
"""
    parsed = parse_programme_progress_snapshot(progress_fixture, source="fixture.md")
    total += 1
    if (
        parsed["generated_at"] == "2026-12-21T08:18:20Z"
        and len(parsed["tranches"]) == 2
        and parsed["tranches"][1]["state"] == "authorised"
        and parsed["tranches"][1]["flags"] == ["review_missing"]
        and parsed["tranche_reconciliation"][0]["projects"]["active"] == 5
        and any(r.get("tranche_number") == 0 and r.get("decision") == "continue"
                for r in parsed["tranche_reviews"])
    ):
        print("ok: governance — the PROGRAMME-PROGRESS dossier fallback parses tranches/reviews")
    else:
        failures += 1
        print(f"FAIL: governance — progress parse {parsed!r}")

    # plan() with governance=True runs G rules over all issues and keeps state rules on open only.
    gov_fixes, gov_reports = plan(
        [closed_filled_linked, closed_unfilled],
        linked_pr,
        [],
        blocker_state,
        gov_now,
        snapshot=snapshot_bad,
        governance=True,
    )
    total += 1
    rules = {r["rule"] for r in gov_reports}
    state_rules_absent = not ({"A", "B", "C", "D", "L", "P", "R", "Q"} & rules)
    if gov_fixes == [] and {"G1", "G2", "G11", "G12"} <= rules and state_rules_absent:
        print("ok: governance — plan() reports G rules for closed issues without state-rule fixes")
    else:
        failures += 1
        print(f"FAIL: governance — plan governance mixed {gov_fixes!r} {sorted(rules)!r}")

    print(f"\n{total - failures} passing, {failures} failing")
    return 1 if failures else 0


# --------------------------------------------------------------------------- main


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--repo", help="owner/name, e.g. nonagenticai/conveyor")
    parser.add_argument("--dry-run", action="store_true", help="print the plan, write nothing")
    parser.add_argument("--self-test", action="store_true", help="run the fixture matrix")
    parser.add_argument(
        "--dor", type=int, metavar="N", help="check issue N's Programme Definition of ready"
    )
    parser.add_argument(
        "--bundle",
        metavar="FILE",
        help="with --dor: read every issue fact from one contract-bundle/v1 JSON file, no `gh`",
    )
    parser.add_argument(
        "--contract",
        type=int,
        metavar="N",
        help="check issue N against the full issue content contract",
    )
    parser.add_argument(
        "--contract-body",
        metavar="PATH",
        help="the same contract check over a body file (offline; tests and previews)",
    )
    parser.add_argument(
        "--open-issues",
        metavar="PATH",
        help=(
            "with --contract-body: a JSON list of open unit issues (number/body) used by the "
            "queue-regeneration package guard"
        ),
    )
    parser.add_argument(
        "--issue-number",
        type=int,
        metavar="N",
        help=(
            "with --contract-body: the issue number being previewed; a `Package: #N` linking "
            "the issue to itself is refused"
        ),
    )
    parser.add_argument(
        "--issue-created",
        metavar="YYYY-MM-DD",
        help=(
            "with --contract-body: the issue's creation date; an issue created on/after "
            "2026-12-27 is checked against the work-package PR lineage contract (ADR 0043)"
        ),
    )
    parser.add_argument(
        "--tranche-table",
        metavar="PATH",
        help=(
            "the programme tranche table (rendered msp.json snapshot or a fixture) used to "
            "resolve a numeric Programme Tranche; an unreadable source fails closed naming it"
        ),
    )
    parser.add_argument(
        "--sequencing-table",
        metavar="PATH",
        help=(
            "the programme sequencing record (snapshot dir holding msp.json + programme.json, "
            "or a combined fixture JSON) used by the sequencing gate; an unreadable source "
            "fails closed naming it"
        ),
    )
    parser.add_argument(
        "--labels",
        metavar="PATH",
        help=(
            "with --contract-body: a JSON array (or one-per-line file) of the issue's labels, "
            "for the `wp:<uuid>` sequencing check"
        ),
    )
    parser.add_argument(
        "--apply",
        action="store_true",
        help="with --contract: set status:not-ready and one marked comment, or clear them",
    )
    parser.add_argument(
        "--claim-check",
        type=int,
        metavar="N",
        help=(
            "refuse a claim for issue N while the active-lane count is at or above the WIP cap"
        ),
    )
    parser.add_argument(
        "--override-reason",
        metavar="TEXT",
        help="with --claim-check: the audited reason that admits an over-cap claim",
    )
    parser.add_argument(
        "--lane-count",
        action="store_true",
        help="print the active-lane count, cap, lanes and closed-issue residue as one JSON object",
    )
    parser.add_argument(
        "--governance",
        action="store_true",
        help=(
            "also load closed issues, all PRs and the design-pack snapshot and report the "
            "G1-G12 programme structure rules (report-only)"
        ),
    )
    parser.add_argument(
        "--snapshot",
        metavar="PATH",
        help=(
            "a design-pack snapshot (msp.json or PROGRAMME-PROGRESS.md) for the G11/G12 "
            "reconciliation reports; defaults to docs/design/data/msp.json, then the dossier"
        ),
    )
    parser.add_argument(
        "--not-ready",
        action="store_true",
        help="print the open units whose content contract has gaps, fewest gaps first",
    )
    parser.add_argument(
        "--branch-claim",
        metavar="REF",
        help="a branch ref just created (e.g. issue/2472-x): name the unit's gaps where claimed",
    )
    parser.add_argument(
        "--dor-metrics",
        action="store_true",
        help="print the open queue's ready/not-ready split and the DoR gap histogram",
    )
    parser.add_argument(
        "--json",
        action="store_true",
        help=(
            "emit the mode's machine record: lane-count, contract, contract-body, dor, "
            "not-ready or dor-metrics"
        ),
    )
    args = parser.parse_args()

    if args.self_test:
        return self_test()
    json_modes = (
        args.lane_count,
        args.not_ready,
        args.dor_metrics,
        args.contract is not None,
        args.contract_body is not None,
        args.dor is not None,
    )
    if args.json and not any(json_modes):
        parser.error(
            "--json requires one of --lane-count, --not-ready, --dor-metrics, --contract, "
            "--contract-body or --dor"
        )
    explicit_tranche = (
        tranche_context(args.tranche_table) if args.tranche_table else None
    )
    # Every online readiness mode shares the same resolved tranche context (conveyor#3328).
    online_tranche = online_tranche_context(explicit_tranche)
    explicit_sequencing = (
        sequencing_context(args.sequencing_table) if args.sequencing_table else None
    )
    if explicit_sequencing is not None:
        online_sequencing = explicit_sequencing
    elif args.tranche_table:
        # `--tranche-table` may name the real rendered snapshot (`docs/design/data/msp.json`,
        # the issue-dor workflow passes it): its directory carries programme.json too, so the
        # sequencing record is that snapshot directory. Only a fixture table that is not the
        # snapshot's `msp.json` is the hermetic offline mode (sequencing runs there only when
        # `--sequencing-table` names its record too).
        tranche_path = Path(args.tranche_table).expanduser()
        if not tranche_path.is_absolute():
            tranche_path = REPO_ROOT / tranche_path
        if tranche_path.name == "msp.json":
            online_sequencing = sequencing_context(str(tranche_path.parent))
        else:
            online_sequencing = {}
    else:
        online_sequencing = online_sequencing_context(None)
    if args.contract_body is not None:
        try:
            with open(args.contract_body, encoding="utf-8") as handle:
                # Offline there is no creation date to apply the forward-only exemptions to, so
                # the preview checks the full current contract: the shape a new unit must carry.
                # The placeholder tightening (#3285) is part of that shape — an annotated `—
                # (…)` is refused here too, so an author never learns it at the claim gate.
                # The DoD evidence cell is deliberately not required here: it is filled at the PR
                # head, and `pr_contract.py` refuses it unfilled where it can be judged (#2472).
                # The tranche table is supplied explicitly (--tranche-table). Without one the
                # offline preview has no configured source and fails closed naming the missing
                # tranche source rather than skipping tranche resolution; an unreadable supplied
                # table fails closed naming the source too.
                tranche_kwargs = explicit_tranche or {
                    "tranche_table": None,
                    "tranche_source": "--tranche-table",
                    "tranche_error": "no tranche table supplied to --contract-body",
                }
                open_issues = None
                if args.open_issues:
                    with open(args.open_issues, encoding="utf-8") as open_handle:
                        open_issues = json.load(open_handle)
                labels = []
                if args.labels:
                    with open(args.labels, encoding="utf-8") as label_handle:
                        raw_labels = label_handle.read()
                    try:
                        parsed_labels = json.loads(raw_labels)
                    except json.JSONDecodeError:
                        parsed_labels = raw_labels.splitlines()
                    if not isinstance(parsed_labels, list):
                        raise ValueError(
                            "labels file must be a JSON array or one label per line"
                        )
                    labels = contract.normalize_labels(parsed_labels)
                seq_kwargs = {}
                require_lineage = False
                if args.issue_created:
                    try:
                        require_lineage = (
                            dt.date.fromisoformat(args.issue_created)
                            >= contract.LINEAGE_SINCE
                        )
                    except ValueError as date_error:
                        raise ValueError(
                            f"--issue-created: {date_error}"
                        ) from date_error
                sequencing_on = bool(args.labels or args.sequencing_table)
                if sequencing_on:
                    if explicit_sequencing is not None:
                        seq_kwargs = explicit_sequencing
                    elif online_sequencing:
                        # The resolved online context applies here too: `--contract-body` with
                        # `--tranche-table .../msp.json` (the real snapshot) reads its sibling
                        # programme.json, exactly as the online modes do.
                        seq_kwargs = online_sequencing
                    else:
                        seq_kwargs = {
                            "sequencing_table": None,
                            "sequencing_source": "--sequencing-table",
                            "sequencing_error": "no sequencing table supplied to --contract-body",
                        }
                gaps = contract_gaps(
                    handle.read(),
                    require_invest=True,
                    require_story=True,
                    require_routes=True,
                    require_produced_gates=True,
                    strict_programme_values=True,
                    require_package=open_issues is not None,
                    open_issues=open_issues,
                    current=args.issue_number,
                    tranche_table=tranche_kwargs.get("tranche_table"),
                    tranche_source=tranche_kwargs.get("tranche_source"),
                    tranche_error=tranche_kwargs.get("tranche_error"),
                    labels=labels if (sequencing_on or require_lineage) else None,
                    sequencing_table=seq_kwargs.get("sequencing_table"),
                    sequencing_source=seq_kwargs.get("sequencing_source"),
                    sequencing_error=seq_kwargs.get("sequencing_error"),
                    require_lineage=require_lineage,
                )
        except (OSError, json.JSONDecodeError, ValueError) as error:
            print(f"board: {error}", file=sys.stderr)
            return 2
        if args.json:
            print(json.dumps(contract_json(0, gaps)))
            return 1 if gaps else 0
        if gaps:
            print(f"not ready — missing {', '.join(gaps)}")
            return 1
        print("the issue content contract is complete")
        return 0
    if not args.repo:
        parser.error("--repo is required unless --self-test or --contract-body")
    if args.bundle is not None and args.dor is None:
        parser.error("--bundle requires --dor")
    if args.override_reason is not None and args.claim_check is None:
        parser.error("--override-reason requires --claim-check")
    if args.lane_count:
        return lane_count(args.repo)
    if args.branch_claim is not None:
        return branch_claim(
            args.repo, args.branch_claim, tranche=online_tranche, sequencing=online_sequencing
        )
    if args.not_ready:
        return not_ready_queue(
            args.repo, args.json, tranche=online_tranche, sequencing=online_sequencing
        )
    if args.dor_metrics:
        return dor_metrics(
            args.repo, args.json, tranche=online_tranche, sequencing=online_sequencing
        )
    if args.claim_check is not None:
        return claim_check(
            args.repo,
            args.claim_check,
            args.override_reason,
            tranche=online_tranche,
            sequencing=online_sequencing,
        )
    if args.contract is not None:
        # The online contract check reads the rendered programme snapshot by default and fails
        # closed naming it when unreadable; --tranche-table overrides the source explicitly.
        return check_contract(
            args.repo,
            args.contract,
            args.apply,
            args.json,
            tranche=online_tranche,
            sequencing=online_sequencing,
        )
    if args.dor is not None:
        return check_dor(
            args.repo,
            args.dor,
            args.json,
            tranche=online_tranche,
            sequencing=online_sequencing,
            bundle_path=args.bundle,
        )

    try:
        # --snapshot alone also reports the governance rules (plan() sets governance when a
        # snapshot is present), so it needs every open/closed issue and PR too — never only
        # the open board, which would silently omit the closed rows G1-G3 and G9 report.
        if args.governance or args.snapshot:
            issues = load_all_issues(args.repo)
            prs = load_all_prs(args.repo)
        else:
            issues = load_issues(args.repo)
            prs = load_prs(args.repo)
        branches = load_branches()
    except (RuntimeError, json.JSONDecodeError) as error:
        print(f"board: {error}", file=sys.stderr)
        return 2

    snapshot = None
    if args.snapshot:
        try:
            snapshot = load_snapshot_file(args.snapshot)
        except (OSError, ValueError, json.JSONDecodeError) as error:
            print(f"board: snapshot: {error}", file=sys.stderr)
            return 2
    elif args.governance:
        snapshot = load_programme_snapshot()

    now = dt.datetime.now(dt.timezone.utc)
    fixes, reports = plan(
        issues,
        prs,
        branches,
        blocker_states(args.repo),
        now,
        tranche=online_tranche,
        snapshot=snapshot,
        governance=args.governance or args.snapshot is not None,
    )
    # The queue report reads the same branch and PR evidence twice: once per issue above, and
    # once as the lane set. It is report-only, so it never adds a fix and never changes the exit
    # code. A lane on a closed issue is residue, not a claim, and is excluded exactly as the
    # claim gate and `--lane-count` exclude it.
    # The idle ladder reads the same `now` and the same issue/PR timestamps: no extra call.
    open_issues = [issue for issue in issues if issue_state(issue) == "OPEN"]
    open_prs = [
        pr
        for pr in prs
        if str(pr.get("state") or "OPEN").strip().upper() not in ("CLOSED", "MERGED")
    ]
    candidates = active_lanes(branches, open_prs)
    try:
        closed = closed_lane_numbers(
            args.repo, candidates, {issue["number"] for issue in open_issues}
        )
    except RuntimeError as error:
        # The queue section is a report: it must not stop the board's fixes.
        print(f"board: {error}; closed-issue lanes are counted below", file=sys.stderr)
        closed = set()
    lane_numbers = active_lanes(branches, open_prs, closed)
    lanes = lane_report(lane_numbers)
    idles = lane_idles(lane_numbers, open_issues, open_prs, now)

    if args.dry_run:
        emit(fixes, reports, True, args.repo, lanes, idles)
        return 1 if fixes else 0

    applied, failed = apply(fixes, args.repo)
    for fix, error in failed:
        reports.append(
            {"rule": "A", "number": fix["number"], "title": fix["title"],
             "why": f"fix failed: {error}"}
        )
    emit(applied, reports, False, args.repo, lanes, idles)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
