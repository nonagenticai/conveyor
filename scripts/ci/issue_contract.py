#!/usr/bin/env python3
"""The unit issue content contract — pure parsers only.

WHY THIS FILE EXISTS
--------------------
`scripts/ci/board.py` is the instrument: it reads GitHub, plans label moves and writes comments.
The parsing half of it is pure, and other readers need the same answer — the proof collector
cross-checks `Verify:` lines, and the public readiness derivation reads story/scenario facts. A
second parser would drift, so the rules live here once and `board.py` delegates to this module.

THE RULES (docs/plans/03-DELIVERY.md § "Issue content contract", SPEC_V2 §5.8)
-----------------------------------------------------------------------------
- Every contract section is present and non-empty.
- The `Programme` rows (tranche, brief, ADM phase/plateau, benefits) carry a value. A numeric
  Tranche resolves against the programme's tranche rows when a table/source is supplied
  (conveyor#3328): authorised or closed, with an `authorised_at` (or, only for a closed legacy
  tranche with `authorised_at: null`, the reconciliation's `authorised: true` plus a recorded
  review), a recorded review and no review-missing flag. A `review_missing` flag does not refuse
  a tranche whose `authorisation_review_id` names a `continue` review of the tranche itself or
  its previous tranche in the same programme -- the store's engine rule
  (`assert_project_tranche_authorised_tx`) -- or whose `authorisation_approval_id` names an
  approved `tranche.reopen` gate (the snapshot marks `authorisation_approval_approved`).
- Every `### P<n>` part carries a `Verify:` line.
- A unit created on/after `INVEST_SINCE` names the six INVEST criteria with its own evidence —
  a row that restates the template's generic explanation is not evidence.
- A unit created on/after `STORY_SINCE` carries one `## User story` (`As a …, I want …, so
  that …`) and, per part, a Gherkin `Scenario:` with a `@verify=<id>` tag; the Definition of done
  has one table row per scenario, keyed by that id.
- The public progress record publishes `readiness_summary` — the same derivations as counts and
  booleans under `unit-readiness/v1` — so it can show whether a unit uses the standard without
  publishing one word of its body.

FORWARD-ONLY
------------
The story and INVEST rules start at the date the contract gained them. An earlier issue is never
made unready retroactively, and `STORY_EXEMPT` names the open issues created under the old body
shape that must not be re-shaped while they are in flight.

This module has no network, git, clock or filesystem access. `board.py --self-test` is its matrix.
"""

from __future__ import annotations

import datetime as dt
import re

# The generated pure-Python target of `verify_route` (`proof/rules/verify_route.toml` compiled by
# `spec-ir rules` into `scripts/ci/verify_route_rules.py`). It imports nothing and does no I/O,
# so this module stays a pure parser; the decision precedence lives in the table, not in Python.
import verify_route_rules as _verify_route_rules

# `03-DELIVERY.md` § "Issue content contract": the programme context is required for issues
# created on/after this date; an earlier issue gains it at its next claim. Keep the two in step.
PROGRAMME_SINCE = dt.date(2026, 11, 18)
PROGRAMME_FIELDS = ("Tranche", "Brief", "ADM phase/plateau", "Benefits")

# The Programme `Tranche` cell resolution (conveyor#3328, ARMP3.2): a numeric tranche value is
# resolved against the programme's tranche rows. A tranche authorises delivery in states
# `authorised` and `closed`; it must also carry an authorisation record -- the row's
# `authorised_at`, or only for the closed legacy shape (tranches 0 and 14, which predate the
# column: `authorised_at: null`) the snapshot reconciliation's explicit `authorised: true` with
# a recorded review decision -- a recorded review and no review-missing flag. The recorded
# review includes the tranche's linked authorisation review: a `continue` review of the tranche
# itself or of the previous tranche (`number - 1`) in the same programme, exactly the rule
# `crates/store/src/spine.rs` `assert_project_tranche_authorised_tx` accepts. That link resolves
# a `review_missing` flag raised by the reconciliation snapshot (live tranche 17); with no
# resolving link the flag still refuses. An `authorised` row with `authorised_at: null` is never
# accepted by the reconciliation fallback. `pending #N` and other non-numeric values remain
# authored values; only a value that names a number is resolved.
TRANCHE_ACCEPTED_STATES = frozenset({"authorised", "closed"})
TRANCHE_NUMBER_RE = re.compile(r"^`?(\d+)`?(?=$|[\s(\[,;:—–-])")

# The programme placeholder rule's tightening (conveyor#3285, owner-approved contract
# accommodation): a placeholder dash carrying a trailing annotation (`— (no architecture
# change)`) is the template's blank dressed up, not a value — and the template itself taught
# that shape (30 open units carried it, measured 2026-12-21). Forward-only on the established
# terms, dated the day after the rule's own merge: a unit created earlier keeps the reading it
# was authored under (the #3267 body, the canonical shape, passes), and an honest none declares
# `none` with its reason (`none (no architecture change)`). conveyor#3320 extends the same
# strict reading to `to fill`, reusing UNDONE_DOD_CELLS so the programme door and the
# DoD-evidence door agree on what a blank is; #3285 recorded that shape as a deferred
# follow-up and the owner has since directed it be closed.
PROGRAMME_VALUES_SINCE = dt.date(2026, 12, 22)

# The INVEST Definition of Ready and the acceptance-criteria Definition of Done (owner direction
# 2026-11-28). Forward-only from the day the contract gained them: an issue created earlier is
# never made unready retroactively.
INVEST_SINCE = dt.date(2026, 11, 28)
INVEST_CRITERIA = ("Independent", "Negotiable", "Valuable", "Estimable", "Small", "Testable")

# The per-scenario DoD evidence cell must be filled (conveyor#2472, owner assignment 2026-12-13).
# A table of rows that all read `to fill` satisfied the shape and proved nothing. Forward-only on
# the same terms as INVEST, and dated the day after the unit's own merge: no lane already in
# flight when the rule lands is reddened by it.
DOD_EVIDENCE_SINCE = dt.date(2026, 12, 14)

# The BDD user story and Gherkin acceptance (SPEC_V2 §5.8, owner direction 2026-11-28). Same
# forward-only rule as INVEST.
STORY_SINCE = dt.date(2026, 11, 28)
# #930 predates the rule's merge; remove it when that issue closes.
STORY_EXEMPT = frozenset({930})

# The issue content contract's sections, in the template's order. Both `##` and `###` headings
# count: the Markdown template and older issues use h2, and a GitHub issue form renders every
# field as h3 (`### Goal`), so one parser must read both or the form could never satisfy it.
CONTRACT_SECTIONS = (
    "Goal",
    "Programme",
    "References",
    "Baseline",
    "User story",
    "Parts and acceptance criteria",
    "Dependencies",
    "Definition of ready",
    "Definition of done",
)
SECTION_RE = re.compile(r"^(#{2,3})\s+(.*?)\s*#*\s*$")
# A heading may carry a descriptive suffix after a separator that starts a new phrase:
# `Definition of Ready — INVEST`, `Acceptance criteria (Gherkin)`,
# `Definition of Done: one row per scenario`. The separator must follow whitespace, so
# `Definition of donegal` is not the `Definition of done` section.
HEADING_SEPARATOR_RE = re.compile(r"\s+(?:[(\[—–\-:/])")


def canonical_heading(text: str) -> str:
    """The section name without a descriptive suffix, lowercased."""
    text = text.strip().lower()
    match = HEADING_SEPARATOR_RE.search(text)
    return text[: match.start()].strip() if match else text
# A scenario's acceptance line, however it is emphasised: `Verify:` in the template, `**Verify:**`
# in most authored bodies. The leading emphasis markers are not part of the token.
VERIFY_RE = re.compile(r"^\s*[*_`]*verify\s*:", re.IGNORECASE)

# Every heading the unit template (and so the form) can carry. A same-level heading in this set
# ends the section it follows; any other same-level heading is an author's subheading.
KNOWN_SECTIONS = tuple(name.lower() for name in CONTRACT_SECTIONS) + (
    "plan / audit source",
    "claim",
    "current state (measured)",
    "out of scope",
    "deployment prerequisite",
    "open questions",
    "evidence at completion",
)

# One user story per unit, all three clauses non-blank. `re.S` lets an author wrap the sentence
# over lines without weakening the three-clause test.
STORY_RE = re.compile(r"As (?:an?|the)\b .+?,\s*I want .+?,\s*so that .+", re.I | re.S)
# A Gherkin scenario heading; `Scenario Outline` counts once (its examples expand at parse time).
SCENARIO_RE = re.compile(r"^\s*Scenario(?: Outline)?:\s*(.+?)\s*$", re.M | re.I)
# The tag that ties a scenario to its test or the issue's `Verify:` line. The id never contains a
# space, so the line rule above remains the only place the command itself appears.
VERIFY_TAG_RE = re.compile(r"@verify[=:]\s*([A-Za-z0-9._:/-]+)", re.I)
# A scenario tag is its own line; a mention inside prose or a command is not a second scenario.
TAG_LINE_RE = re.compile(r"^\s*(?:[-*+]\s+)?`?@verify[=:]\s*([A-Za-z0-9._:/-]+)`?\s*$", re.I)

# The route rule (conveyor#2512, owner assignment 2026-12-13): a scenario's `Verify:` must name a
# repository artifact the pipeline can execute and read at the head. Forward-only from the day
# after the rule's own merge, so no unit already in flight is reddened retroactively.
ROUTE_SINCE = dt.date(2026, 12, 15)
# The produced-acceptance gate (conveyor#2539): a `produced:`/`live:` scenario is ready only
# when the unit names the acceptance gate that will prove it after the merge
# (`acceptance-blocked-by #N`, an open issue). Forward-only from the day after the rule's own
# merge: #2539 is still open on 2026-12-15, so units created that day are not retroactively
# reddened.
PRODUCED_GATE_SINCE = dt.date(2026, 12, 16)
# The queue-regeneration guard (owner direction 2026-12-01: "the queue does not regenerate").
# A new unit joins an open work package or register row; a standalone unit only when none fits,
# with the reason in the body. Forward-only from the day after the rule lands so existing units
# are not reddened retroactively.
QUEUE_GUARD_SINCE = dt.date(2026, 12, 23)
PACKAGE_FIELD = "Package"
PACKAGE_LINK_RE = re.compile(r"^#(\d+)\b")
PACKAGE_NONE_RE = re.compile(r"^none(?:\s*(?:[—–:-]\s*(.*)|\(([^)]*)\)))?\s*$", re.IGNORECASE)
REPO_PATH_RE = re.compile(r"(?<![\w./-])([A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)+)(?::[A-Za-z0-9_<>.,-]+)?")
# Duplicate-scope scope is a repository *path*, not any slash: prose ratios (`and/or`, `N/A`) and
# dates (`2026/12/22`) must never create a candidate. A token counts only under a real repository
# root or with a file extension.
REPO_PATH_ROOTS = (
    ".claude/", ".github/", "apps/", "crates/", "docs/", "migrations/", "scripts/", "seed/",
)
FILE_EXTENSION_RE = re.compile(
    r"\.(?:py|sh|rs|md|json|jsonl|ya?ml|toml|ts|tsx|js|cjs|mjs|sql|html|css|txt|lock|svg|png|"
    r"wasm|proto|cfg|csv)$"
)
DATE_TOKEN_RE = re.compile(r"^\d{4}/\d{1,2}(?:/\d{1,2})?$")

# The `Verify:` line's command binding. The template puts the tag above the scenario and the
# `Verify:` line below its steps; both the DoR gate and the attestation read this one parser.
VERIFY_LINE_RE = re.compile(r"^\s*[*_`]*verify\s*:\s*(.+?)\s*$", re.IGNORECASE)
BACKTICKED = re.compile(r"`([^`]+)`")
# A `path::test` target (`crates/x/tests/a.rs::test_name`), as the issue template writes it.
TEST_TARGET_RE = re.compile(
    r"^(?P<path>[A-Za-z0-9_./-]+\.(?:rs|py|js|cjs|ts|sh|cpp))::"
    r"(?P<name>[A-Za-z0-9_@:=<>.,\[\]-]+)$"
)
HARNESS_RE = re.compile(
    r"^bash\s+scripts/ci/tests/(?P<file>[A-Za-z0-9_.-]+\.sh)(?:\s+(?P<filter>\S+))?$"
)
# `cargo test -p X --test name [filter]` and the local wrapper of the same call. The route is the
# JUnit corpus either way: the command names a test target, not a shell to run.
CARGO_TEST_RE = re.compile(r"^(?:\S*/)?cargo-guard\.py\s+test\b|^cargo\s+test\b")
# A repository script the attestation may execute: a named artifact under scripts/ (or the design
# pack's scripts), never inline code. `python3 -c`, `bash -c` and a heredoc are refused by design.
SCRIPT_RE = re.compile(
    r"^(?:python3?(?:\s+-I)?\s+(?:scripts|docs/design/scripts)/\S+"
    r"|node\s+docs/design/scripts/\S+"
    r"|bash\s+scripts/\S+"
    r"|(?:\./)?scripts/\S+)"
)
# A live/lean outcome proven by a job at the head, declared rather than executed here.
PRODUCED_RE = re.compile(r"^(?:live\s*:|produced\s*:)", re.IGNORECASE)

# The public readiness summary's schema (SPEC_V2 §5.8, D69): fixed vocabulary counts, never body
# text. The live issue registry carries one per `unit` row; the design view renders it.
READINESS_SCHEMA = "unit-readiness/v1"
# A DoD evidence cell the author has not filled yet, at any case and however trimmed.
UNDONE_DOD_CELLS = frozenset({"to fill", "—", "-"})

# The template's generic DoR text (`.github/ISSUE_TEMPLATE/unit.md`). A row whose evidence is the
# template's restatement is not the unit's own evidence. The comparison is on the evidence after the
# criterion, so a row that states the definition and then appends the unit's facts passes; only a
# row that is the definition alone (or the current template's `<…>` placeholder) fails.
TEMPLATE_DOR_PHRASES = (
    (
        "Independent",
        (
            "the unit lands without another unit's files; a real ordering is a typed dependency.",
            "the unit lands without another unit's files",
        ),
    ),
    (
        "Negotiable",
        (
            "the outcome is fixed; the implementation is settled at delivery, not in the brief.",
            "the implementation is settled at delivery",
        ),
    ),
    (
        "Valuable",
        (
            "the outcome maps to a benefit or removes a named gap.",
            "the outcome maps to a benefit or removes a named gap",
        ),
    ),
    (
        "Estimable",
        ("the baseline and every file are named.", "the baseline and every file are named"),
    ),
    ("Small", ("one issue, one branch, one PR.", "one issue, one branch, one PR")),
    (
        "Testable",
        (
            "every part has ≥1 bdd scenario with a `verify:` command or test target.",
            "every part has ≥1 bdd scenario",
        ),
    ),
)


def _criterion_line(line: str, criterion: str, *, table: bool = False):
    """The DoR label for `criterion`, anchored to the bold label at the row's start.

    The prose inside another criterion's evidence may contain the ordinary word (`…changes are
    small`); matching anywhere would attribute that row to the Small criterion.

    `table` is the PR contract's mode: a Markdown table's first cell (`| Independent | …`)
    carries the label. The issue parser keeps the bold-label rule, so its readiness detail and
    the Rust port stay exact.
    """
    if table:
        return re.search(
            rf"^\s*(?:[-*]\s*\[[ xX]\]\s*)?(?:\*\*{re.escape(criterion)}\*\*"
            rf"|\|\s*\*{{0,2}}{re.escape(criterion)}\*{{0,2}}\s*\|)",
            line,
            re.IGNORECASE,
        )
    return re.search(
        rf"^\s*(?:[-*]\s*\[[ xX]\]\s*)?\*\*{re.escape(criterion)}\*\*", line, re.IGNORECASE
    )

# A `### P<n>` part heading. The number is what the gaps name, so an author can find the block.
PART_RE = re.compile(r"(?m)^###\s+P(\d+)\b")
# Characters an `@verify` id may contain: a DoD cell must name the id as a token, not as the
# prefix of a longer one (`P1` must not be satisfied by a `P10` row).
ID_CHARS = "A-Za-z0-9._:/-"


def story_required(created: dt.date, number: int) -> bool:
    """Whether the story/Gherkin half of the contract applies to this issue.

    Forward-only: only units created on/after `STORY_SINCE`, and never an exempt number.
    """
    return created >= STORY_SINCE and number not in STORY_EXEMPT


def section_lines(
    body: str, heading: str, *, suffix: bool = False
) -> list[str] | None:
    """The lines under a `## Heading` or `### Heading`, or None when it is absent.

    The section ends at the next heading of the same or a shallower level, so an h3 section ends
    at the next `###` or `##`, and an h2 section ends at the next `##` or `#`.

    `suffix` is the PR contract's mode: it also accepts a heading that carries a descriptive
    suffix after a phrase separator (`Definition of Ready — INVEST`). The issue parser keeps the
    exact match, so its public readiness detail and the Rust port cannot drift.
    """
    lines = body.splitlines()
    wanted = heading.strip().lower()
    known = set(KNOWN_SECTIONS)
    for index, line in enumerate(lines):
        match = SECTION_RE.match(line)
        if not match:
            continue
        name = match.group(2).strip().lower()
        if name != wanted and not (suffix and canonical_heading(name) == wanted):
            continue
        level = len(match.group(1))
        content: list[str] = []
        for following in lines[index + 1 :]:
            next_match = SECTION_RE.match(following)
            if next_match:
                next_level = len(next_match.group(1))
                next_name = canonical_heading(next_match.group(2))
                # A shallower heading always ends the section. A heading at the same level ends
                # it only when it names another contract section: the issue form renders
                # `### Parts…` and the author's `### P1 — …` subheadings inside it must stay.
                # The canonical form makes a suffixed contract heading end the previous
                # section too (`Definition of Done — …` after `Definition of Ready — …`).
                if next_level < level or (next_level == level and next_name in known):
                    break
            content.append(following)
        return content
    return None


def _tranche_number_value(value: str) -> int | None:
    """The integer a Programme Tranche cell names at its start, or None."""
    match = TRANCHE_NUMBER_RE.match(value.strip())
    return int(match.group(1)) if match else None


def _tranche_reconciliation_row(table: dict, number: int, row: dict | None) -> dict | None:
    entries = table.get("tranche_reconciliation")
    if not isinstance(entries, list):
        return None
    for entry in entries:
        if not isinstance(entry, dict):
            continue
        if entry.get("number") is not None:
            try:
                if int(entry.get("number")) == number:
                    return entry
            except (TypeError, ValueError):
                pass
        if (
            row is not None
            and row.get("id") is not None
            and entry.get("id") is not None
            and str(entry.get("id")) == str(row.get("id"))
        ):
            return entry
    return None


def _tranche_flags(row: dict, recon: dict | None) -> set[str]:
    flags: set[str] = set()
    for container in (row, recon):
        if not isinstance(container, dict):
            continue
        raw = container.get("flags")
        if isinstance(raw, list):
            flags.update(str(item).strip().lower() for item in raw if str(item).strip())
        elif isinstance(raw, str) and raw.strip():
            flags.add(raw.strip().lower())
        for key in ("review_missing", "review-missing"):
            value = container.get(key)
            if value is True or (
                isinstance(value, str) and value.strip().lower() in {"true", "yes", "1"}
            ):
                flags.add("review_missing")
    return flags


def _tranche_authorisation_review(
    row: dict, tranches: list, reviews: list
) -> dict | None:
    """The review that authorises ``row``, resolved like the store's engine rule.

    ``row['authorisation_review_id']`` must name a ``continue`` review whose ``tranche_id`` is
    the tranche itself OR the previous tranche of the same programme (``number - 1``, with
    ``prev.programme_id = row.programme_id``; a missing ``programme_id`` fails closed exactly
    like SQL's NULL comparison). Tenant equality is checked whenever the projection carries
    ``tenant_id`` on any involved row (the snapshot omits it; a partial or differing
    ``tenant_id`` fails closed). This mirrors ``assert_project_tranche_authorised_tx`` in
    ``crates/store/src/spine.rs``. No link, a missing review, a non-``continue`` decision, or a
    review of an unrelated tranche resolves to None (fail closed).
    """
    linked_id = row.get("authorisation_review_id")
    if linked_id is None or (isinstance(linked_id, str) and not linked_id.strip()):
        return None
    review = None
    for candidate in reviews:
        if not isinstance(candidate, dict):
            continue
        if candidate.get("id") is not None and str(candidate.get("id")) == str(linked_id):
            review = candidate
            break
    if review is None:
        return None
    if str(review.get("decision") or "").strip() != "continue":
        return None
    review_tranche_id = review.get("tranche_id")
    if review_tranche_id is None:
        return None
    if not _same_tranche_tenant(row, review):
        return None
    if row.get("id") is not None and str(review_tranche_id) == str(row.get("id")):
        return review
    try:
        number = int(row.get("number"))
    except (TypeError, ValueError):
        return None
    row_programme = row.get("programme_id")
    if row_programme is None or (isinstance(row_programme, str) and not row_programme.strip()):
        return None
    for prev in tranches:
        if not isinstance(prev, dict):
            continue
        try:
            prev_number = int(prev.get("number"))
        except (TypeError, ValueError):
            continue
        if prev_number != number - 1:
            continue
        prev_programme = prev.get("programme_id")
        if prev_programme is None or (isinstance(prev_programme, str) and not prev_programme.strip()):
            continue
        if str(row_programme) != str(prev_programme):
            continue
        if not _same_tranche_tenant(row, review, prev):
            continue
        if prev.get("id") is not None and str(prev.get("id")) == str(review_tranche_id):
            return review
    return None


def _tranche_authorisation_approval(row: dict, recon: dict | None = None) -> bool:
    """Whether an approved ``tranche.reopen`` gate authorises ``row``.

    A genesis tranche reopened to ``authorised`` records the approving gate in
    ``authorisation_approval_id``; the snapshot projection sets
    ``authorisation_approval_approved`` only when that approval is approved, is gate
    ``tranche.reopen`` and names this tranche in ``meta.target`` (mirroring
    ``assert_project_tranche_authorised_tx``). Both the id and the flag are required so a
    bare boolean fails closed.
    """
    for container in (row, recon):
        if not isinstance(container, dict):
            continue
        approval_id = container.get("authorisation_approval_id")
        if approval_id is None or (isinstance(approval_id, str) and not approval_id.strip()):
            continue
        flag = container.get("authorisation_approval_approved")
        if flag is True or (
            isinstance(flag, str) and flag.strip().lower() in {"true", "yes", "1"}
        ):
            return True
    return False


def _tranche_tenant(row: dict) -> str | None:
    value = row.get("tenant_id")
    if value is None:
        return None
    text = str(value).strip()
    return text or None


def _same_tranche_tenant(*rows: dict) -> bool:
    """Tenant equality across the tranche row, its review and any previous tranche.

    The reconciliation snapshot omits ``tenant_id`` on every row (single-tenant projection), so
    all-absent passes. When any side carries a tenant the store's join requires every side to
    carry the same one: a missing or differing tenant fails closed.
    """
    tenants = [_tranche_tenant(row) for row in rows if isinstance(row, dict)]
    if not any(tenants):
        return True
    if any(tenant is None for tenant in tenants):
        return False
    return len(set(tenants)) == 1


def _tranche_has_review(row: dict, reviews: list, recon: dict | None) -> bool:
    tranche_id = row.get("id")
    number = row.get("number")
    for review in reviews:
        if not isinstance(review, dict):
            continue
        if tranche_id is not None and str(review.get("tranche_id")) == str(tranche_id):
            return True
        if number is not None:
            for key in ("tranche_number", "number"):
                if review.get(key) is not None:
                    try:
                        if int(review.get(key)) == int(number):
                            return True
                    except (TypeError, ValueError):
                        pass
    nested = row.get("reviews")
    if isinstance(nested, list) and nested:
        return True
    for key in ("review", "authorisation_review", "authorization_review"):
        value = row.get(key)
        if isinstance(value, (dict, list)) and value:
            return True
        if isinstance(value, str) and value.strip():
            return True
    if isinstance(recon, dict) and recon.get("review"):
        return True
    return False


def _tranche_gaps(
    number: int,
    *,
    tranche_table=None,
    tranche_source: str | None = None,
    tranche_error: str | None = None,
) -> list[str]:
    if tranche_table is None:
        if tranche_source is None:
            # No tranche source configured: preserve the field-only parser all existing callers
            # use. A source that was configured but could not be read fails closed below.
            return []
        detail = f" ({tranche_error})" if tranche_error else ""
        return [
            f"`Programme` Tranche {number} cannot be resolved: tranche source "
            f"{tranche_source} is unreadable{detail}"
        ]
    if not isinstance(tranche_table, dict) or not isinstance(
        tranche_table.get("tranches"), list
    ):
        source = tranche_source or "tranche table"
        detail = f" ({tranche_error})" if tranche_error else ""
        return [
            f"`Programme` Tranche {number} cannot be resolved: tranche source "
            f"{source} is unreadable{detail}"
        ]
    row = None
    for entry in tranche_table.get("tranches") or []:
        if not isinstance(entry, dict):
            continue
        try:
            entry_number = int(entry.get("number"))
        except (TypeError, ValueError):
            continue
        if entry_number == number:
            row = entry
            break
    if row is None:
        return [f"`Programme` Tranche {number} is missing from the tranche table"]
    state = str(row.get("state") or "").strip()
    if state.lower() not in TRANCHE_ACCEPTED_STATES:
        # A record with NO accepted tranche at all is the post-reset freeze (the 2026-12-25
        # remediation U2 reset left every tranche `planned`) before the A4 re-baseline: the
        # sequencing gate is not in force until a tranche is authorised (active_tranche() ->
        # not in force), and this tranche-authorisation rule follows it instead of freezing
        # every unit's queue. A table with at least one accepted tranche still refuses a
        # planned/retired one (TRANCHE.2).
        if not any(
            str(entry.get("state") or "").strip().lower() in TRANCHE_ACCEPTED_STATES
            for entry in (tranche_table.get("tranches") or [])
            if isinstance(entry, dict)
        ):
            return []
        shown = state or "unknown"
        return [
            f"`Programme` Tranche {number} is {shown} "
            "(not an authorised or closed tranche)"
        ]
    recon = _tranche_reconciliation_row(tranche_table, number, row)
    flags = _tranche_flags(row, recon)
    reviews = tranche_table.get("tranche_reviews")
    reviews_list = reviews if isinstance(reviews, list) else []
    tranches = tranche_table.get("tranches")
    tranches_list = tranches if isinstance(tranches, list) else []
    # The store's engine rule (`assert_project_tranche_authorised_tx`): the tranche's
    # `authorisation_review_id` names a `continue` review of the tranche itself or its previous
    # tranche in the same programme, or its `authorisation_approval_id` names an approved
    # `tranche.reopen` gate. Either record authorises the tranche, so a `review_missing` flag
    # from the reconciliation snapshot does not refuse it on its own.
    authorisation_review = _tranche_authorisation_review(row, tranches_list, reviews_list)
    authorisation_approval = _tranche_authorisation_approval(row, recon)
    recorded_review = (
        authorisation_review is not None
        or authorisation_approval
        or _tranche_has_review(row, reviews_list, recon)
    )
    gaps: list[str] = []
    if any("review" in flag and "missing" in flag for flag in flags):
        if authorisation_review is None and not authorisation_approval:
            gaps.append(
                f"`Programme` Tranche {number} is {state} and review-missing "
                "(review_missing flag)"
            )
    elif not recorded_review:
        gaps.append(
            f"`Programme` Tranche {number} is {state} and review-missing "
            "(no recorded review)"
        )
    # Evidence of authorisation: the row's `authorised_at`, or -- only for a closed legacy
    # tranche whose `authorised_at` is null (live tranches 0 and 14 predate the column) -- the
    # snapshot reconciliation's explicit `authorised: true` with a recorded review decision.
    # An `authorised` state still requires its own `authorised_at`; a row/field `authorised`
    # flag never substitutes for it (docs/plans/03-DELIVERY.md § Issue content contract).
    authorised_at = row.get("authorised_at")
    authorised_at_present = bool(authorised_at) and not (
        isinstance(authorised_at, str) and not authorised_at.strip()
    )
    legacy_closed_authorised = (
        state.lower() == "closed"
        and not authorised_at_present
        and isinstance(recon, dict)
        and recon.get("authorised") is True
        and recorded_review
    )
    if not authorised_at_present and not legacy_closed_authorised:
        gaps.append(
            f"`Programme` Tranche {number} is {state} with no authorised_at"
        )
    return gaps


def programme_gaps(
    body: str,
    *,
    strict_values: bool = False,
    tranche_table=None,
    tranche_source: str | None = None,
    tranche_error: str | None = None,
) -> list[str]:
    """The programme fields this body is missing or leaves empty, and its Tranche resolution.

    `[]` means the section is present and all four rows carry a value. A body with no Programme
    heading returns every field name, so the report says what to add rather than only that
    something is absent. A row value of `—` (the template's ready-state placeholder) counts as
    empty: the template's own blank must not pass as a filled field.

    `strict_values` (conveyor#3285) closes the annotation loophole: under it a placeholder dash
    carrying any trailing annotation (`— (no architecture change)`) is still empty — the
    annotation is not content, and the blank must not pass by dressing — while an honest none
    declaration (`none`, optionally with a parenthetical reason) is a value. It reuses
    `UNDONE_DOD_CELLS` as the empty-value vocabulary (conveyor#3320), so `to fill` is empty here
    exactly as it is at the DoD-evidence door and the two doors cannot disagree. Forward-only:
    the gates that read this derive strictness from `PROGRAMME_VALUES_SINCE` and the issue's
    creation date, so a unit created earlier keeps the lenient reading it was authored under.

    When a numeric Tranche reaches `tranche_table` (the rendered programme snapshot's
    `tranches`, `tranche_reviews` and `tranche_reconciliation` arrays), it must resolve to an
    authorised or closed tranche with an authorisation record -- the row's `authorised_at`, or
    the reconciliation's explicit `authorised: true` with a recorded review for a closed legacy
    tranche whose `authorised_at` is null (tranches 0 and 14); an `authorised` state still
    requires `authorised_at` -- a recorded review and no review-missing flag; the returned gaps
    name the tranche number and its missing or refused state (conveyor #3328). The recorded
    review includes the tranche's linked authorisation review -- a `continue` review of the
    tranche itself or its previous tranche in the same programme (the store engine rule,
    `assert_project_tranche_authorised_tx`) -- which resolves a `review_missing` flag; an
    unlinked flag still refuses.
    A configured `tranche_source` with no readable table fails closed naming the source, and never
    returns a gap-free Programme for a numeric tranche. A table with no accepted tranche at all
    (every tranche `planned`: the post-reset freeze before the A4 re-baseline) leaves the rule
    not in force, matching the sequencing gate's not-in-force rule.
    """
    content = section_lines(body, "Programme")
    if content is None:
        return list(PROGRAMME_FIELDS)
    gaps: list[str] = []
    found: set[str] = set()
    tranche_value: str | None = None
    # The empty-value vocabulary. Lenient (a unit created before PROGRAMME_VALUES_SINCE) keeps
    # the historical `—`/`-` pair; strict (conveyor#3320) reuses UNDONE_DOD_CELLS — the same
    # set the DoD-evidence door reads — so the two doors cannot disagree on what a blank is.
    empty_values = UNDONE_DOD_CELLS if strict_values else {"—", "-"}
    for line in content:
        # Template rows: `| Field | Value |`. The heading row and the separator are skipped by
        # the field-name match; a value that is the placeholder or blank is a gap.
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if len(cells) != 2:
            continue
        field, value = cells
        if field not in PROGRAMME_FIELDS:
            continue
        found.add(field)
        if field == "Tranche" and value:
            tranche_value = value
        if not value or value in empty_values:
            gaps.append(field)
        elif strict_values and (value.startswith("—") or value.startswith("-")):
            # A placeholder dash dressed with an annotation: the blank must not pass by
            # decoration. An honest `none (reason)` does not start with a placeholder dash.
            gaps.append(field)
    for field in PROGRAMME_FIELDS:
        if field not in found:
            gaps.append(field)
    if tranche_value and "Tranche" not in gaps:
        number = _tranche_number_value(tranche_value)
        if number is not None:
            gaps.extend(
                _tranche_gaps(
                    number,
                    tranche_table=tranche_table,
                    tranche_source=tranche_source,
                    tranche_error=tranche_error,
                )
            )
    return gaps


def _dor_evidence(line: str, criterion: str, *, table: bool = False) -> str:
    """The text after the criterion's name and separator, or '' when the row has none.

    A PR table row's evidence is its second cell; an issue bullet's evidence is the rest after
    the criterion and its separator.
    """
    if table and line.strip().startswith("|"):
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        return cells[1] if len(cells) >= 2 else ""
    match = re.search(rf"\b{criterion}\b", line, re.IGNORECASE)
    rest = line[match.end():] if match else line
    separator = re.search(r"[—–:\-]", rest)
    return rest[separator.end():].strip() if separator else rest.strip()


def _normalise_evidence(text: str) -> str:
    text = text.replace("`", "").replace("*", "").lower()
    text = re.sub(r"\s+", " ", text).strip()
    return text.strip(" .;:")


def _dor_states(
    body: str, *, suffix: bool = False, table: bool = False
) -> dict[str, str]:
    """Per INVEST criterion: `missing`, `restatement` or `evidence`.

    The one derivation both the claim gate (`invest_gaps`) and the public readiness summary
    (`dor_criteria`) read, so a row can never be ready for one reader and not the other. A
    criterion is `missing` with no bold label, `restatement` when any labelled row carries the
    template's generic text (or its `<…>` placeholder), and `evidence` only when every labelled
    row names this unit's own facts.
    """
    content = section_lines(body, "Definition of ready", suffix=suffix)
    states = {criterion: "missing" for criterion in INVEST_CRITERIA}
    if content is None:
        return states
    for criterion, phrases in TEMPLATE_DOR_PHRASES:
        rows = [line for line in content if _criterion_line(line, criterion, table=table)]
        if not rows:
            continue
        state = "evidence"
        for line in rows:
            evidence = _dor_evidence(line, criterion, table=table)
            normalised = _normalise_evidence(evidence)
            if (
                not normalised
                or evidence.lstrip().startswith("<")
                or any(normalised == _normalise_evidence(phrase) for phrase in phrases)
            ):
                state = "restatement"
                break
        states[criterion] = state
    return states


def dor_criteria(body: str) -> dict[str, bool]:
    """The six INVEST tests, each evidenced by this unit's own facts (SPEC_V2 §5.8).

    The boolean view of `_dor_states` for readers that count rather than report: the public
    readiness summary publishes these, never the rows' text.
    """
    return {
        criterion.lower(): state == "evidence"
        for criterion, state in _dor_states(body).items()
    }


def invest_gaps(
    body: str, *, suffix: bool = False, table: bool = False
) -> list[str]:
    """The INVEST criteria the `## Definition of ready` section does not name, or only restates.

    A missing section is the larger defect `contract_gaps` already reports; this names the
    criteria a present section omits, and the rows whose evidence is the template's restatement
    instead of this unit's own facts. A row may state the definition and then append the unit's
    facts — only the definition alone (or the template's `<…>` placeholder) is a gap.
    """
    if section_lines(body, "Definition of ready", suffix=suffix) is None:
        return []
    states = _dor_states(body, suffix=suffix, table=table)
    missing = [criterion for criterion in INVEST_CRITERIA if states[criterion] == "missing"]
    gaps = [f"the DoR does not name INVEST: {', '.join(missing)}"] if missing else []
    for criterion in INVEST_CRITERIA:
        if states[criterion] == "restatement":
            gaps.append(f"the DoR row for {criterion} is the template's restatement, not evidence")
    return gaps


def story_gaps(body: str) -> list[str]:
    """The `## User story` section, present and in `As a …, I want …, so that …` form."""
    content = section_lines(body, "User story")
    if content is None:
        return ["`User story` section"]
    text = "\n".join(content).strip()
    if not text:
        return ["`User story` section is empty"]
    if not STORY_RE.search(text):
        return ["a `User story` in `As a …, I want …, so that …` form"]
    return []


def _tag_locations(text: str) -> list[tuple[int, str]]:
    """(offset, id) for every scenario tag — a whole line, never a mention inside prose.

    The tag is its own line above `Scenario:` (template and standard both say so), so `@verify=X`
    inside a sentence (`tests carrying `@verify=X``) or inside a `Verify:` command
    (`path::@verify=X`) is a reference, not a second scenario. Counting those as tags made one
    scenario look duplicated and demanded a DoD row for a scenario nobody wrote (measured on
    #2387 and #2381, 2026-12-13).
    """
    out: list[tuple[int, str]] = []
    offset = 0
    for line in text.splitlines(keepends=True):
        match = TAG_LINE_RE.match(line.rstrip("\n"))
        if match:
            out.append((offset + match.start(1), match.group(1)))
        offset += len(line)
    return out


def _part_blocks(body: str) -> list[tuple[str, str]]:
    """(P<n>, block text) for every part in `Parts and acceptance criteria`, in order.

    A section with no `### P<n>` heading is one block named `P1`, matching `contract_gaps`'
    treatment of a single-part brief. An absent Parts section has no blocks: the section gap
    names the larger defect.
    """
    parts = section_lines(body, "Parts and acceptance criteria")
    if parts is None:
        return []
    text = "\n".join(parts)
    headings = list(PART_RE.finditer(text))
    if not headings:
        return [("P1", text)] if text.strip() else []
    blocks: list[tuple[str, str]] = []
    for index, match in enumerate(headings):
        end = headings[index + 1].start() if index + 1 < len(headings) else len(text)
        blocks.append((f"P{match.group(1)}", text[match.start() : end]))
    return blocks


def scenario_gaps(body: str) -> list[str]:
    """Parts without a Gherkin scenario, a `@verify` tag, or the three step keywords.

    A `Scenario:` line alone is not acceptance: each scenario needs `Given`, `When` and `Then`
    (the `@verify` tag is on the line above it, so the step check starts after the name line).
    """
    gaps: list[str] = []
    for part, block in _part_blocks(body):
        scenarios = list(SCENARIO_RE.finditer(block))
        tags = len(_tag_locations(block))
        if not scenarios or tags < len(scenarios):
            gaps.append(f"the {part} part has no Gherkin scenario with @verify")
            continue
        for index, match in enumerate(scenarios):
            end = scenarios[index + 1].start() if index + 1 < len(scenarios) else len(block)
            segment = block[match.end() : end]
            missing = [
                keyword
                for keyword in ("Given", "When", "Then")
                if not re.search(rf"^\s*{keyword}\b", segment, re.IGNORECASE | re.MULTILINE)
            ]
            if missing:
                gaps.append(
                    f"the {part} part's scenario has no {'/'.join(missing)} step"
                )
    return gaps


def scenario_verify_ids(body: str) -> list[str]:
    """The distinct `@verify` ids of the parts' scenarios, in body order."""
    ids: list[str] = []
    for _part, block in _part_blocks(body):
        for _pos, value in _tag_locations(block):
            if value not in ids:
                ids.append(value)
    return ids


def _command_of(raw: str) -> str:
    """The command a `Verify:` line carries: the first backticked span, else the leading clause.

    The template appends commentary after the command (`— CIIMG.1 and CIIMG.2 are tagged in that
    file`), so a repair that echoed the whole line would put prose into the evidence cell.
    """
    hits = BACKTICKED.findall(raw)
    if hits:
        return hits[0].strip()
    return re.split(r"\s+—\s+|\s+\(\s*", raw)[0].strip().strip("`").strip()


def scenario_verify_commands(body: str) -> dict[str, str]:
    """Each `@verify` id mapped to the `Verify:` command that proves it.

    The template puts every tag above its scenario and every `Verify:` line after the part's
    block, so the tags and the lines share one order: a line binds the earliest tag that has no
    command yet. A line that names one of the unassigned ids — a `— FACT.2` suffix, or the id as
    the command's own argument (`bash scripts/ci/tests/x.sh FACT.2`) — binds that id instead, so a
    reordered part is still read correctly. One parser: the DoR's route gate, the repair report and
    the attestation all read this binding.

    The earlier "most recent tag" rule bound every line of a two-scenario part to its last tag and
    left the first scenario with no proof at all (measured against the template's own shape,
    2026-12-13); the DoR's route gate then refused a body the template teaches.
    """
    commands: dict[str, str] = {}
    order: list[str] = []
    for line in body.splitlines():
        # A `Verify:` line is read before any tag on it: the command often embeds the id
        # (`crates/x/e2e/y.spec.ts::@verify=W1.2`), and treating that line as a tag swallowed
        # the very command it carried (measured on #2381, 2026-12-13).
        verify = VERIFY_LINE_RE.match(line)
        if not verify:
            tag = TAG_LINE_RE.match(line.rstrip("\n"))
            if tag and tag.group(1) not in order:
                order.append(tag.group(1))
            continue
        raw = verify.group(1)
        unassigned = [value for value in order if value not in commands]
        named = next((value for value in unassigned if _cell_names(raw, value)), None)
        target = named or (unassigned[0] if unassigned else None)
        if target is not None:
            commands[target] = _command_of(raw)
    return commands


def verify_route(command: str) -> tuple[str, str]:
    """(route, detail) for one `Verify:` command — the single classifier every consumer reads.

    The routes are the proof a command can carry at the head: `test:rust` (a nextest node in the
    shard JUnit), `test:web` (a Playwright test in the web job's JUnit), `harness` (a
    `scripts/ci/tests/*.sh` run that prints `ok: <id>`), `script` (a repository script executed
    and read by its exit code) and `produced` (a live/lean record produced by a job at the head).
    Anything else is `refused` with the exact repair: an acceptance must be a repository artifact.

    The regexes above are the fact extractor only: the precedence is the decision table
    `proof/rules/verify_route.toml`, compiled by `spec-ir rules` into the pure-Python
    `scripts/ci/verify_route_rules.py` (`decide(**facts)`). This function maps the returned outcome
    name to its `(route, detail)` tuple; the detail templates stay here, byte-for-byte.
    """
    cmd = (command or "").strip().strip("`").strip()
    target = TEST_TARGET_RE.match(cmd)
    ext = target.group("path").rsplit(".", 1)[-1].lower() if target else ""
    if target is None:
        test_target = "none"
    elif ext == "rs":
        test_target = "rs"
    elif ext in {"ts", "js"}:
        test_target = "ts_js"
    else:
        test_target = "other"
    outcome = _verify_route_rules.decide(
        empty=not cmd,
        produced=bool(PRODUCED_RE.match(cmd)),
        test_target=test_target,
        harness=bool(HARNESS_RE.match(cmd)),
        cargo_test=bool(CARGO_TEST_RE.match(cmd)),
        cargo_test_has_target=bool(re.search(r"(?:^|\s)--test[\s=]\S+", cmd)),
        script=bool(SCRIPT_RE.match(cmd)),
    )
    if outcome == "RefusedEmpty":
        return ("refused", "no `Verify:` command on the scenario")
    if outcome == "Produced":
        return ("produced", cmd)
    if outcome == "TestRustTarget":
        return ("test:rust", cmd)
    if outcome == "TestWebTarget":
        return ("test:web", cmd)
    if outcome == "RefusedTargetCorpus":
        return (
            "refused",
            f"`{cmd}` names a `.`{ext}` target the pipeline has no executed corpus for; cite a "
            "`scripts/ci/tests/*.sh` harness instead",
        )
    if outcome == "Harness":
        return ("harness", cmd)
    if outcome == "CargoTestTarget":
        return ("test:rust", cmd)
    if outcome == "RefusedCargoNoTarget":
        return (
            "refused",
            f"`{cmd}` names no test target, so no executed node can prove the scenario; add "
            "`--test <target>` or cite `path::test`",
        )
    if outcome == "Script":
        return ("script", cmd)
    if outcome == "RefusedInline":
        return (
            "refused",
            f"`{cmd}` is inline code or prose, not a repository artifact; move the acceptance into a "
            "`scripts/ci/tests/*.sh` harness that prints `ok: <id>` and cite that",
        )
    raise AssertionError(f"verify_route_rules returned unknown outcome {outcome!r}")


def duplicate_verify_ids(body: str) -> list[str]:
    """Every `@verify` id two scenarios share, in body order.

    `scenario_verify_ids` de-duplicates because the DoD has one row per id; this is the other
    half: two scenarios behind one id leaves the second with no row of its own, so the gate names
    it instead of silently losing it.
    """
    seen: list[str] = []
    duplicates: list[str] = []
    for _part, block in _part_blocks(body):
        for _pos, value in _tag_locations(block):
            if value in seen and value not in duplicates:
                duplicates.append(value)
            else:
                seen.append(value)
    return duplicates


ACCEPTANCE_BLOCKED_RE = re.compile(
    r"^\|\s*acceptance-blocked-by\s*\|\s*#(?P<number>\d+)", re.IGNORECASE
)


def acceptance_blocker(body: str) -> int | None:
    """The issue number the Dependencies table names on its `acceptance-blocked-by` row."""
    for line in body.splitlines():
        match = ACCEPTANCE_BLOCKED_RE.match(line.strip())
        if match:
            return int(match.group("number"))
    return None


def produced_gate_gaps(body: str, issue_state=None) -> list[str]:
    """Every `produced`/`live` scenario with no open acceptance gate (empty = pass).

    A produced acceptance cannot be proven before the merge (conveyor#2512): the unit's
    Dependencies table must name `acceptance-blocked-by #N` and #N must be an open issue, so the
    acceptance gate that closes the row after the merge is recorded on the unit (conveyor#2539).
    A `test:web` scenario may pass in the web job's JUnit without a gate, but a deferred
    `test:web` row relies on the same gate, so when the unit declares one it must also be open.
    `issue_state(number)` returns "open", "closed" or "unknown"; absent, only the declaration is
    checked (the offline body check cannot query GitHub).
    """
    commands = scenario_verify_commands(body)
    blocker = acceptance_blocker(body)
    gaps: list[str] = []
    for verify_id in scenario_verify_ids(body):
        route, _detail = verify_route(commands.get(verify_id, ""))
        if route == "produced":
            if blocker is None:
                gaps.append(
                    f"the scenario `{verify_id}` has a `produced` acceptance with no closing gate: "
                    "name `acceptance-blocked-by #N` in the Dependencies table so the open issue "
                    "that will prove it after the merge is recorded"
                )
                continue
        elif route == "test:web":
            if blocker is None:
                continue
        else:
            continue
        if issue_state is not None:
            state = issue_state(blocker)
            if state != "open":
                gaps.append(
                    f"the scenario `{verify_id}` names `acceptance-blocked-by #{blocker}`, "
                    f"which is {state}, not an open issue: name the open gate that will prove "
                    "the deferred acceptance"
                )
    return gaps


def acceptance_gaps(
    body: str,
    issue_state=None,
    require_produced_gate: bool = False,
) -> list[str]:
    """Every scenario whose acceptance is unprovable or shares its id (empty = pass).

    This is the DoR half of conveyor#2512: an acceptance that no route can prove is not a
    Definition of Ready, however confidently its INVEST row asserts "Testable". Forward-only via
    `ROUTE_SINCE`. With `require_produced_gate`, a `produced` scenario must also name its open
    acceptance gate (conveyor#2539); a produced route is never also reported as a route gap.
    """
    gaps = [f"the `@verify` id `{dup}` is shared by more than one scenario" for dup in duplicate_verify_ids(body)]
    commands = scenario_verify_commands(body)
    for verify_id in scenario_verify_ids(body):
        route, detail = verify_route(commands.get(verify_id, ""))
        if route == "refused":
            gaps.append(f"the scenario `{verify_id}` has no provable acceptance: {detail}")
    if require_produced_gate:
        gaps.extend(produced_gate_gaps(body, issue_state))
    return gaps


def _cell_names(cell: str, value: str) -> bool:
    """Whether the cell names this `@verify` id as a whole token."""
    pattern = rf"(?<![{ID_CHARS}]){re.escape(value)}(?![{ID_CHARS}])"
    return re.search(pattern, cell) is not None


def dod_gaps(body: str) -> list[str]:
    """The acceptance-criteria rows the `## Definition of done` section is missing.

    The DoD is an acceptance-criteria table: one row per scenario, and every scenario's
    `@verify` id must appear in its row's first cell. A prose checklist is not the DoD the
    contract requires.
    """
    content = section_lines(body, "Definition of done")
    if content is None:
        return []
    first_cells: list[str] = []
    header_seen = False
    has_verify = False
    for line in content:
        stripped = line.strip()
        if not stripped.startswith("|"):
            continue
        cells = [cell.strip() for cell in stripped.strip("|").split("|")]
        if cells and all(re.fullmatch(r":?-{3,}:?", cell) for cell in cells):
            continue
        if not header_seen:
            header_seen = True
            has_verify = any("verify" in cell.lower() for cell in cells)
            continue
        first_cells.append(cells[0] if cells else "")
    gaps: list[str] = []
    if not has_verify:
        gaps.append("the DoD table names no `Verify:` column")
    for verify_id in scenario_verify_ids(body):
        if not any(_cell_names(cell, verify_id) for cell in first_cells):
            gaps.append(f"the DoD has no row for `{verify_id}`")
    return gaps


def _dod_counts(body: str) -> dict[str, int]:
    """The DoD table's data rows, and how many carry a filled evidence cell.

    Counts every table in the section, each table's first row as its header (the `Evidence`
    column when a header names one, else the second cell). A cell still reading `to fill`, `—`
    or `-` is unfilled: a template row must not read as evidence.
    """
    content = section_lines(body, "Definition of done")
    if content is None:
        return {"rows": 0, "evidenced": 0}
    tables: list[list[list[str]]] = []
    current: list[list[str]] = []
    for line in content:
        stripped = line.strip()
        if stripped.startswith("|"):
            current.append([cell.strip() for cell in stripped.strip("|").split("|")])
        elif current:
            tables.append(current)
            current = []
    if current:
        tables.append(current)
    rows = 0
    evidenced = 0
    for table in tables:
        header = table[0] if table else []
        evidence_index = next(
            (index for index, cell in enumerate(header) if "evidence" in cell.lower()), 1
        )
        for cells in table[1:]:
            if cells and all(re.fullmatch(r":?-{3,}:?", cell) for cell in cells):
                continue
            rows += 1
            value = cells[evidence_index] if evidence_index < len(cells) else ""
            normalised = _normalise_evidence(value)
            if normalised and normalised not in UNDONE_DOD_CELLS:
                evidenced += 1
    return {"rows": rows, "evidenced": evidenced}


def readiness_summary(body: str) -> dict:
    """The public-safe readiness of one unit body (SPEC_V2 §5.8, D69).

    Fixed-vocabulary values only — counts and booleans — so the published registry can show
    whether a unit carries the story/Gherkin/INVEST/DoD standard without a word of the body.
    `parts` counts the `### P` blocks, `scenarios` the `Scenario:` lines across the Parts
    section, and `verified` caps each part's `@verify` tags at its scenario count (the same
    measure `scenario_gaps` refuses below). The DoR booleans and DoD counts share the gate's
    own derivation, so the public record and the claim gate can never disagree.
    """
    parts_text = "\n".join(section_lines(body, "Parts and acceptance criteria") or [])
    scenarios = 0
    verified = 0
    for _part, block in _part_blocks(body):
        count = len(SCENARIO_RE.findall(block))
        scenarios += count
        verified += min(count, len(_tag_locations(block)))
    return {
        "schema": READINESS_SCHEMA,
        "story": not story_gaps(body),
        "parts": len(PART_RE.findall(parts_text)),
        "scenarios": scenarios,
        "verified": verified,
        "dor": dor_criteria(body),
        "dod": _dod_counts(body),
    }


READINESS_DETAIL_SCHEMA = "unit-readiness-detail/v1"


def _story_text(body: str) -> str:
    """The `## User story` sentence, whitespace-normalised to one line ('' when absent)."""
    content = section_lines(body, "User story") or []
    return " ".join(line.strip() for line in content if line.strip())


def _scenario_steps(segment: str) -> dict[str, list[str]]:
    """The Given/When/Then steps of one scenario, `And`/`But` joining the current group."""
    steps: dict[str, list[str]] = {"given": [], "when": [], "then": []}
    target: list[str] | None = None
    for line in segment.splitlines():
        match = re.match(r"^\s*(Given|When|Then|And|But)\b(.*)$", line, re.IGNORECASE)
        if not match:
            continue
        keyword = match.group(1).lower()
        if keyword in steps:
            target = steps[keyword]
        if target is not None:
            target.append(match.group(2).strip())
    return steps


def _scenario_detail(body: str) -> list[dict]:
    """Each scenario's stable key, name, part and steps, in body order.

    The key is the nearest `@verify` tag above the scenario (the tag line precedes it in the
    template), so a renamed scenario keeps the pairing a human wrote. No tag leaves the key '':
    the contract gate refuses it; the public record withholds the key rather than inventing one.
    """
    scenarios: list[dict] = []
    for part, block in _part_blocks(body):
        headings = list(SCENARIO_RE.finditer(block))
        tags = _tag_locations(block)
        for index, match in enumerate(headings):
            end = headings[index + 1].start() if index + 1 < len(headings) else len(block)
            key = ""
            for pos, value in tags:
                if pos > match.start():
                    break
                key = value
            scenarios.append(
                {
                    "key": key,
                    "name": match.group(1).strip(),
                    "part": part,
                    **_scenario_steps(block[match.end() : end]),
                }
            )
    return scenarios


def _invest_detail(body: str) -> list[dict]:
    """The six INVEST rows with this unit's evidence and whether the gate reads it as met."""
    content = section_lines(body, "Definition of ready") or []
    states = _dor_states(body)
    rows: list[dict] = []
    for criterion in INVEST_CRITERIA:
        line = next((line for line in content if _criterion_line(line, criterion)), None)
        rows.append(
            {
                "criterion": criterion,
                "evidence": _dor_evidence(line, criterion) if line else "",
                "met": states[criterion] == "evidence",
            }
        )
    return rows


def _scenario_cell(cell: str) -> str:
    """A DoD row's first cell as its `@verify` id: emphasis and the tag prefix removed."""
    value = cell.replace("`", "").replace("*", "").strip()
    value = re.sub(r"^@verify\s*[=:]\s*", "", value, flags=re.IGNORECASE)
    return value.strip()


def _dod_detail(body: str) -> list[dict]:
    """The DoD table's rows: the scenario id, its evidence cell, its `Verify` cell, and whether
    the evidence is filled.

    The `Verify` cell is what the merge gate compares with the issue's own `Verify:` line: the
    command cannot be weakened between the issue and the pull request (conveyor#2512).
    """
    content = section_lines(body, "Definition of done")
    if content is None:
        return []
    rows: list[dict] = []
    header = True
    evidence_index = 1
    # No Verify column means no Verify command: the old PR template's `Result` column (or any
    # other column) must never be read as the declared Verify command (conveyor#3561). Callers
    # that compare routes skip a row whose table carries no Verify column.
    verify_index: int | None = None
    for line in content:
        stripped = line.strip()
        if not stripped.startswith("|"):
            header = True
            continue
        cells = [cell.strip() for cell in stripped.strip("|").split("|")]
        if cells and all(re.fullmatch(r":?-{3,}:?", cell) for cell in cells):
            continue
        if header:
            header = False
            evidence_index = next(
                (index for index, cell in enumerate(cells) if "evidence" in cell.lower()), 1
            )
            verify_index = next(
                (index for index, cell in enumerate(cells) if "verify" in cell.lower()),
                None,
            )
            continue
        value = cells[evidence_index] if evidence_index < len(cells) else ""
        verify = (
            cells[verify_index]
            if verify_index is not None and verify_index < len(cells)
            else ""
        )
        normalised = _normalise_evidence(value)
        rows.append(
            {
                "scenario": _scenario_cell(cells[0] if cells else ""),
                "evidence": value,
                "evidenced": bool(normalised) and normalised not in UNDONE_DOD_CELLS,
                "verify": _command_of(verify) if verify else "",
                "verify_column": verify_index is not None,
            }
        )
    return rows


def dod_evidence_gaps(body: str) -> list[str]:
    """DoD rows a scenario carries but whose evidence cell is unfilled.

    The row's presence is `dod_gaps`'s question; this is the second door: a table of ten rows that
    all read `to fill` satisfies the shape and proves nothing. A row filled with the template's
    placeholder (`to fill`, `—`, `-`) is the same as an empty one. The evidence is *attested* at
    the PR head by `scripts/ci/scenario_attest.py`; this check only refuses the vacuous table at
    the issue, where the author can still fix it. Forward-only with `DOD_EVIDENCE_SINCE`.
    """
    rows = {row["scenario"]: row for row in _dod_detail(body)}
    gaps: list[str] = []
    for key, row in rows.items():
        if not row["evidenced"]:
            gaps.append(f"the DoD row for `{key}` has no evidence")
    return gaps


PRODUCER_TOKEN_RE = re.compile(r"\bproducer\s*[:=]\s*`?([A-Za-z0-9._-]+)`?", re.IGNORECASE)
PRODUCED_AT_TOKEN_RE = re.compile(
    r"\b(?:produced[_\s-]?at|head(?:_sha)?|sha)\s*[:=]\s*`?([0-9a-f]{7,40})`?", re.IGNORECASE
)
DEFERRED_SINCE_TOKEN_RE = re.compile(
    r"\bdeferred(?:[\s_-]+since)?\s*[:=]\s*`?(\d{4}-\d{2}-\d{2})`?", re.IGNORECASE
)


def _route_detail(body: str) -> list[dict]:
    """Per scenario: its id, the route its `Verify:` maps to, and the command when refused.

    Public vocabulary only — a route name and the id; the body's prose never enters the record.
    For a `produced` scenario the DoD evidence cell's typed citation (`producer=…`, `head=…`,
    `deferred-since=…`) is carried so the unit panel can render the producer, the sha it was
    produced at and the deferral's age (conveyor#2539). The age is derived from `deferred_since`
    by the panel, never baked in as a clock value (this module has no clock).
    """
    commands = scenario_verify_commands(body)
    evidence_by_id = {row["scenario"]: row["evidence"] for row in _dod_detail(body)}
    rows: list[dict] = []
    for verify_id in scenario_verify_ids(body):
        route, detail = verify_route(commands.get(verify_id, ""))
        row = {"id": verify_id, "route": route}
        if route == "refused":
            row["reason"] = detail
        if route == "produced":
            evidence = evidence_by_id.get(verify_id, "")
            producer = PRODUCER_TOKEN_RE.search(evidence)
            if producer:
                row["producer"] = producer.group(1)
            produced_at = PRODUCED_AT_TOKEN_RE.search(evidence)
            if produced_at:
                row["produced_at"] = produced_at.group(1)
            since = DEFERRED_SINCE_TOKEN_RE.search(evidence)
            if since:
                row["deferred_since"] = since.group(1)
        rows.append(row)
    return rows


def readiness_detail(body: str) -> dict:
    """The unit's four typed artefacts, safe to publish (SPEC_V2 §5.8, D69).

    The body's story sentence, every scenario's Given/When/Then with its `@verify` key, the six
    INVEST rows with their evidence, and the DoD rows. A field the parser cannot read is empty,
    never guessed. `readiness_summary` stays the counts view of the same parse; this is the
    detail the unit page renders. The body itself and any author identity never enter the result.
    """
    return {
        "schema": READINESS_DETAIL_SCHEMA,
        "story": _story_text(body),
        "scenarios": _scenario_detail(body),
        "invest": _invest_detail(body),
        "dod": _dod_detail(body),
        # The proof route each scenario's `Verify:` maps to (conveyor#2512): the panel states
        # whether the acceptance is executable, not only that it was written.
        "routes": _route_detail(body),
    }


# Reference-row kinds whose paths or commands are the unit's deliverable scope. Contract, Spec,
# Plan, Audit, Document, Data, Evidence, Issue and other reference kinds are citations, never
# package scope: every template-shaped body cites the same delivery contract and specs.
SCOPE_REFERENCE_KINDS = (
    "code", "test", "workflow", "script", "hook", "template", "migration", "seed", "config",
    "harness", "tool",
)
# Shared process/reference surfaces cited by many unrelated open units: markdown documents,
# automation roots, and the gate runner entry points every unit runs or names in its DoD. A
# match on one of these is not duplicate package scope (conveyor#3564).
NON_SCOPE_ROOTS = ("docs/", ".claude/", ".github/", ".githooks/", ".ci/")
SHARED_GATE_ENTRYPOINTS = frozenset({
    "scripts/ci/gate.sh",
    "scripts/ci/gate-affected.sh",
    "scripts/ci/preflight-affected-tests.sh",
})
REFERENCES_HEADING_RE = re.compile(r"^##\s+References\b", re.IGNORECASE)
SECTION_HEADING_RE = re.compile(r"^#{1,2}\s+\S")


def _scope_reference_kind(kind: str) -> bool:
    value = kind.strip("`* ").lower()
    return any(value.startswith(prefix) for prefix in SCOPE_REFERENCE_KINDS)


def _normalize_scope_path(token: str) -> str:
    token = token.strip()
    token = token.split("::", 1)[0].split(":", 1)[0]
    if token.startswith("./"):
        token = token[2:]
    return token.rstrip("/")


def referenced_paths(body: str) -> set[str]:
    """The deliverable scope paths a unit body declares (conveyor#3564).

    Only deliverable-kind rows of the `## References` table count (Code, Test, Workflow, Script,
    Hook, Template, Migration, Seed, Config, Harness, Tool). Contract/Spec/Plan/Audit/Document
    rows, the Programme table, prose and DoD/Verify commands are references, not scope — every
    template-shaped body cites `docs/plans/03-DELIVERY.md` and the gate command, so scanning the
    whole body matched every open unit. Markdown documents, the shared automation roots and the
    gate runner entry points every unit runs are excluded from scope too. Leading `./` is
    removed without stripping dot-directories (`.github/`, `.claude/`), and `::test`/`:line`
    suffixes are dropped.
    """
    paths: set[str] = set()
    in_references = False
    for line in (body or "").splitlines():
        stripped = line.strip()
        if REFERENCES_HEADING_RE.match(stripped):
            in_references = True
            continue
        if in_references and SECTION_HEADING_RE.match(stripped):
            in_references = False
            continue
        if not in_references or not stripped.startswith("|"):
            continue
        cells = [cell.strip() for cell in stripped.strip("|").split("|")]
        if len(cells) < 2 or not cells[0] or set(cells[0]) <= set("-: "):
            continue
        if not _scope_reference_kind(cells[0]):
            continue
        for match in REPO_PATH_RE.findall(cells[1]):
            token = _normalize_scope_path(match)
            if not token or " " in token:
                continue
            if token.startswith(("www.", "http", "github.com")):
                continue
            if "/" not in token or DATE_TOKEN_RE.match(token):
                continue
            if token.endswith(".md") or token.startswith(NON_SCOPE_ROOTS):
                continue
            if token in SHARED_GATE_ENTRYPOINTS:
                continue
            if not (token.startswith(REPO_PATH_ROOTS) or FILE_EXTENSION_RE.search(token)):
                continue
            paths.add(token)
    return paths


def package_declaration(body: str) -> str | None:
    """The raw `Package:` value from the Programme table or a standalone Package line."""
    for line in (body or "").splitlines():
        match = re.match(r"^\s*\|\s*Package\s*\|\s*(.*?)\s*\|\s*$", line, re.IGNORECASE)
        if match:
            return match.group(1).strip()
        match = re.match(r"^\s*[*_`]*Package[*_`]*\s*:\s*(.+?)\s*$", line, re.IGNORECASE)
        if match:
            return match.group(1).strip()
    return None


def package_gaps(
    body: str,
    open_issues: list[dict] | None = None,
    *,
    current: int | None = None,
) -> list[str]:
    """The queue-regeneration guard: package declaration and duplicate-scope check.

    A new unit declares `Package: #<n>` (an open unit/work package) or `Package: none — <reason>`.
    When it declares `none`, any open unit that shares a declared deliverable scope path is a
    duplicate candidate and the gap names it. Scope is `referenced_paths`: deliverable-kind rows
    of the References table minus documents, automation roots and shared gate entry points.
    This is a pure function; `board.py` supplies the open queue.
    """
    raw = package_declaration(body)
    if raw is None or not raw.strip() or raw.strip().strip("`").strip() in UNDONE_DOD_CELLS:
        return [
            "a `Package` declaration: `Package: #<n>` naming the open unit/work package it "
            "joins, or `Package: none — <reason>`"
        ]
    value = raw.strip().strip("`").strip()
    link = PACKAGE_LINK_RE.match(value)
    if link:
        number = int(link.group(1))
        if current is not None and number == int(current):
            return [f"`Package` #{number} names the issue itself"]
        if open_issues is not None and not any(
            int(item.get("number", -1)) == number for item in open_issues
        ):
            return [f"`Package` #{number} is not an open unit/work package"]
        return []
    none = PACKAGE_NONE_RE.match(value)
    if none:
        reason = (none.group(1) or none.group(2) or "").strip()
        if not reason:
            return ["`Package: none` needs a reason: `Package: none — <why no package fits>`"]
        if open_issues is not None:
            mine = referenced_paths(body)
            candidates: list[tuple[int, list[str]]] = []
            for item in open_issues:
                number = int(item.get("number", -1))
                if current is not None and number == int(current):
                    continue
                shared = mine & referenced_paths(item.get("body") or "")
                if shared:
                    candidates.append((number, sorted(shared)))
            if candidates:
                named = ", ".join(
                    f"#{number} ({', '.join(paths[:3])})" for number, paths in candidates[:5]
                )
                return [
                    "`Package: none` duplicates open unit/work package scope: "
                    f"{named} — join it with `Package: #<n>` or record why none fits"
                ]
        return []
    return [
        f"`Package` value {value!r} must be `#<n>` naming an open unit/work package or "
        "`none — <reason>`"
    ]



# ── Sequencing gate: claim / PR / audit (Phase C mechanics, 2026-12-25 remediation R2) ──
#
# A unit issue is claimable only when its work package belongs to the authorised active
# tranche's accepted scope baseline and every `needs` prerequisite work package is accepted.
# The sequencing record travels as a plain dict (no I/O here; `scripts/ci/sequencing.py` loads
# it): the programme's tranche rows, projects, WBS nodes, project baselines and the optional
# typed work-package `needs` edges. For the units listed in `PHASE_R_GATE_REPAIR_UNITS` only the
# active-tranche condition lapses; those in `OPEN_PREREQUISITE_UNITS` may also have open
# prerequisites. The gate is in force only when the record establishes exactly one active tranche
# (state `authorised` or `in_review`); before the A4 re-baseline sets one it reports not-in-force
# rather than freezing the queue.
ACTIVE_TRANCHE_STATES = frozenset({"authorised", "in_review"})
WP_LABEL_PREFIX = "wp:"
# Work-package PR lineage (ADR 0043, accepted 2026-12-26; scripts/ci/work_package_lineage.py).
# Forward-only from the day the model takes effect: an issue created before this date keeps the
# pre-lineage contract, so work in flight when the adoption lands is never reddened.
LINEAGE_SINCE = dt.date(2026, 12, 27)
WORK_PACKAGE_LABEL = "work-package"
TASK_LABEL = "task"
UUID_IN_RE = re.compile(
    r"[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}"
)
# The plan exempts only Phase R gate-repair units; #4675 and later entries name the owner direction
# that added them. The exemption is an explicit allowlist of the existing unit
# issues (2026-12-25 remediation U3.1-U3.5 and R2) — never a text match: a brief that merely cites
# the remediation plan or says "remediation A4" does not bypass the gate.
# The 2026-12-31 owner-direction entry for 4675 (Telegram channel connector security hardening,
# stop-the-bleed) was added to the allowlist without a work package; its change is merged.
# In the readiness and PR checks (`sequencing_gaps`) an entry lifts one condition: that the brief's
# Tranche and the work package's project are the active tranche. The work package must still be in
# its own project's accepted scope baseline with accepted `needs` prerequisites, except for
# `OPEN_PREREQUISITE_UNITS` below. Without a unique active tranche an entry is exempt (#4290).
# The order step of the online claim (`board.py:claim_order_gaps`) does not read this list.
PHASE_R_GATE_REPAIR_UNITS = frozenset(
    {
        3733,  # U3.1 verify-project behavioural checks
        3734,  # U3.5 tranche-exit gate
        3735,  # U3.4 studio evidence-based completion
        3736,  # U3.2 sequencing conformance rules
        3737,  # U3.3 claims proof
        3788,  # R2 sequencing enforcement mechanics
        4290,  # B6a gate repairs (Python) — scope_coverage alignment, fail-closed sequencing, G9
        4675,  # owner direction 2026-12-31: Telegram channel connector security hardening (stop-the-bleed)
        # owner direction 2026-12-31 (14:36Z): one-time exception straight to main for these units
        4593,
        4628,
        4630,
        4633,
    }
)
# Asked whether these four units may go to main although the work packages they build on are not
# accepted yet, the owner chose "Yes, let them go" (2026-12-31). For them alone a recorded
# `needs` prerequisite may have the status `open`; any other status or an absent one is refused.
# Remove a unit here and above once it is merged.
OPEN_PREREQUISITE_UNITS = frozenset({4593, 4628, 4630, 4633})


def open_prerequisites_allowed(issue_number) -> bool:
    """Whether this unit issue may go ahead of `needs` prerequisites whose status is still `open`."""
    try:
        return int(issue_number) in OPEN_PREREQUISITE_UNITS
    except (TypeError, ValueError):
        return False


def phase_r_exempt(issue_number) -> bool:
    """Whether this unit issue is allowlisted: the active-tranche condition lapses for it."""
    try:
        number = int(issue_number)
    except (TypeError, ValueError):
        return False
    return number in PHASE_R_GATE_REPAIR_UNITS


def normalize_labels(labels) -> list[str]:
    """Label names from GitHub label objects or plain strings."""
    names: list[str] = []
    for label in labels or []:
        if isinstance(label, str):
            name = label.strip()
        elif isinstance(label, dict) and isinstance(label.get("name"), str):
            name = label["name"].strip()
        else:
            continue
        if name:
            names.append(name)
    return names


def wp_label_ids(labels) -> list[str]:
    """The `<uuid>` suffixes of the issue's `wp:<uuid>` labels, in label order."""
    ids: list[str] = []
    for name in normalize_labels(labels):
        if not name.startswith(WP_LABEL_PREFIX):
            continue
        value = name[len(WP_LABEL_PREFIX):].strip()
        if value and value not in ids:
            ids.append(value)
    return ids


def _int_value(value) -> int | None:
    if isinstance(value, bool):
        return None
    if isinstance(value, int):
        return value
    if isinstance(value, str):
        text = value.strip().strip("`").strip()
        if re.fullmatch(r"-?\d+", text):
            return int(text)
    return None


def _tranche_rows(sequencing_table) -> list[dict]:
    rows = (sequencing_table or {}).get("tranches") if isinstance(sequencing_table, dict) else None
    return [row for row in rows or [] if isinstance(row, dict)]


def post_reset_freeze(sequencing_table) -> bool:
    """Whether the record is the documented post-reset freeze: no tranche is accepted at all.

    The 2026-12-25 remediation reset left every tranche `planned` (or `retired` where it left
    the plan) and froze the record until the A4 re-baseline authorises tranche 0
    (docs/plans/procedures/programme-record-reset.md). With no tranche in an accepted state
    (`authorised` or `closed`) the sequencing gate is NOT in force -- the same rule
    `_tranche_gaps` and `programme_gaps` already apply. A record that has at least one accepted
    tranche but no unique authorised active tranche (several authorised, or closed/planned with
    none active) is NOT the freeze: its state is genuinely unprovable and the gate fails closed
    (#4290). An empty or non-table record is never the freeze.
    """
    rows = _tranche_rows(sequencing_table)
    if not rows:
        return False
    return not any(
        str(row.get("state") or "").strip().lower() in TRANCHE_ACCEPTED_STATES
        for row in rows
    )


def active_tranche(sequencing_table) -> tuple[int | None, str]:
    """The unique active programme tranche number, or (None, reason).

    The active tranches are the rows in state `authorised` or `in_review`; MSP allows one active
    tranche at a time. Zero or several leaves the state unprovable and the reason names the
    measured state; `sequencing_gaps` fails closed on it unless the record is the documented
    post-reset freeze (`post_reset_freeze`), where the gate is not in force.
    """
    active: list[int] = []
    for row in _tranche_rows(sequencing_table):
        state = str(row.get("state") or "").strip().lower()
        if state not in ACTIVE_TRANCHE_STATES:
            continue
        number = _int_value(row.get("number"))
        if number is not None and number not in active:
            active.append(number)
    active.sort()
    if len(active) == 1:
        return active[0], ""
    if not active:
        return None, "no tranche is in state authorised|in_review"
    listed = ", ".join(str(number) for number in active)
    return (
        None,
        f"{len(active)} tranches are authorised ({listed}); expected exactly one active tranche",
    )


def sequencing_state(sequencing_table) -> dict:
    """The sequencing gate's activation state for a programme record.

    The gate is in force only with exactly one authorised active tranche. The documented
    post-reset freeze (no accepted tranche at all) reports not-in-force; any other record
    without a unique active tranche is unprovable and fails closed in `sequencing_gaps`.
    """
    active, reason = active_tranche(sequencing_table)
    if active is None and post_reset_freeze(sequencing_table):
        return {
            "in_force": False,
            "active_tranche": None,
            "reason": "the post-reset freeze: no tranche is authorised or closed "
            "(awaiting the A4 re-baseline)",
            "frozen": True,
        }
    return {"in_force": active is not None, "active_tranche": active, "reason": reason}


def _project_lookup(sequencing_table) -> dict[str, dict]:
    projects = (sequencing_table or {}).get("projects") if isinstance(sequencing_table, dict) else None
    return {
        str(row.get("id")): row
        for row in projects or []
        if isinstance(row, dict) and row.get("id") is not None
    }


def _tranche_number_by_id(sequencing_table) -> dict[str, int]:
    numbers: dict[str, int] = {}
    for row in _tranche_rows(sequencing_table):
        if row.get("id") is None:
            continue
        number = _int_value(row.get("number"))
        if number is not None:
            numbers[str(row.get("id"))] = number
    return numbers


def _project_tranche_number(project: dict, tranche_by_id: dict[str, int]) -> int | None:
    meta = project.get("meta") if isinstance(project.get("meta"), dict) else {}
    number = _int_value(meta.get("tranche"))
    if number is None:
        number = _int_value(project.get("tranche"))
    if number is None and project.get("tranche_id") is not None:
        number = tranche_by_id.get(str(project.get("tranche_id")))
    return number


def _wbs_nodes(sequencing_table) -> dict[str, dict]:
    nodes = (sequencing_table or {}).get("wbs_nodes") if isinstance(sequencing_table, dict) else None
    return {
        str(row.get("id")): row
        for row in nodes or []
        if isinstance(row, dict) and row.get("id") is not None
    }


def _accepted_scope_baseline(sequencing_table, project_id) -> dict | None:
    """The project's latest accepted scope baseline, or None.

    Accepted means kind `scope`, a frozen snapshot, an `approved_by` distinct from its taker
    where the taker is recorded. Later baselines win by `taken_at`/`created_at`, then id.
    """
    rows = (sequencing_table or {}).get("project_baselines") if isinstance(sequencing_table, dict) else None
    candidates: list[dict] = []
    for row in rows or []:
        if not isinstance(row, dict):
            continue
        if str(row.get("project_id")) != str(project_id):
            continue
        if str(row.get("kind") or "").strip().lower() != "scope":
            continue
        approved = row.get("approved_by")
        if not (isinstance(approved, str) and approved.strip()):
            continue
        taken_by = row.get("taken_by")
        if (
            isinstance(taken_by, str)
            and taken_by.strip()
            and approved.strip() == taken_by.strip()
        ):
            continue
        snapshot = row.get("snapshot")
        if not isinstance(snapshot, dict) or snapshot.get("frozen") is not True:
            continue
        candidates.append(row)
    if not candidates:
        return None
    return max(
        candidates,
        key=lambda row: (
            str(row.get("taken_at") or row.get("created_at") or ""),
            str(row.get("id") or ""),
        ),
    )


def _baseline_wbs_ids(baseline: dict | None) -> set[str]:
    snapshot = baseline.get("snapshot") if isinstance(baseline, dict) else None
    rows = snapshot.get("wbs") if isinstance(snapshot, dict) else None
    ids: set[str] = set()
    for row in rows or []:
        if isinstance(row, dict):
            value = row.get("id") or row.get("wbs_id") or row.get("node_id")
            if value is not None:
                ids.add(str(value))
        elif isinstance(row, str):
            ids.add(row)
    return ids


def wp_needs_edges(sequencing_table) -> dict[str, list[str]]:
    """Typed `needs` prerequisite edges between work packages: dependent -> prerequisite ids.

    Read from an optional top-level `wbs_dependencies` array (`{from, to, kind}`, kind `needs`)
    and from each WBS node's `meta.depends_on`/`depends_on` (`{to, kind: needs}`) or `needs` list.
    Every edge object must carry an explicit `needs` kind (a missing/null kind is ignored, never
    defaulted — the same rule project/meta edges follow); a bare string in a `needs` list is
    typed by its field name, while an untyped `depends_on` string is not a `needs` edge.
    """
    edges: dict[str, list[str]] = {}

    def add(dependent, prerequisite) -> None:
        if dependent is None or prerequisite is None:
            return
        source = str(dependent)
        target = str(prerequisite)
        if not source or not target or source == target:
            return
        bucket = edges.setdefault(source, [])
        if target not in bucket:
            bucket.append(target)

    table = sequencing_table if isinstance(sequencing_table, dict) else {}
    for edge in table.get("wbs_dependencies") or []:
        if not isinstance(edge, dict):
            continue
        kind = str(edge.get("kind") or "").strip().lower()
        if kind != "needs":
            continue
        add(
            edge.get("from") or edge.get("source") or edge.get("node") or edge.get("dependent"),
            edge.get("to") or edge.get("target") or edge.get("prerequisite") or edge.get("needs"),
        )
    for node in table.get("wbs_nodes") or []:
        if not isinstance(node, dict) or node.get("id") is None:
            continue
        meta = node.get("meta") if isinstance(node.get("meta"), dict) else {}
        for container in (node, meta):
            for field in ("needs", "depends_on"):
                items = container.get(field)
                if not isinstance(items, list):
                    continue
                for item in items:
                    if isinstance(item, str):
                        kind = field if field == "needs" else None
                        target = item
                    elif isinstance(item, dict):
                        kind = str(item.get("kind") or "").strip().lower()
                        target = (
                            item.get("to")
                            or item.get("project")
                            or item.get("prerequisite")
                            or item.get("id")
                        )
                    else:
                        continue
                    if kind == "needs":
                        add(node.get("id"), target)
    return edges


def project_needs_edges(sequencing_table) -> dict[str, list[str]]:
    """Project-key `needs` prerequisite edges: dependent project key -> prerequisite keys.

    The real snapshot's edge source is `msp.dependencies.edges` (`{from, to, kind}` over
    project keys; `crates/store/src/snapshot.rs` renders it from `project.meta.depends_on`),
    so the sequencing record reads that section first and each project's `meta.depends_on`
    typed `needs` entries as the fallback. Untyped string declarations are not `needs` edges.
    """
    edges: dict[str, list[str]] = {}

    def add(dependent, prerequisite) -> None:
        if dependent is None or prerequisite is None:
            return
        source = str(dependent).strip()
        target = str(prerequisite).strip()
        if not source or not target or source == target:
            return
        bucket = edges.setdefault(source, [])
        if target not in bucket:
            bucket.append(target)

    table = sequencing_table if isinstance(sequencing_table, dict) else {}
    dependencies = table.get("dependencies")
    if isinstance(dependencies, dict):
        for edge in dependencies.get("edges") or []:
            if not isinstance(edge, dict):
                continue
            if str(edge.get("kind") or "").strip().lower() != "needs":
                continue
            add(edge.get("from"), edge.get("to"))
    for project in table.get("projects") or []:
        if not isinstance(project, dict) or not project.get("key"):
            continue
        meta = project.get("meta") if isinstance(project.get("meta"), dict) else {}
        for item in meta.get("depends_on") or []:
            if not isinstance(item, dict):
                continue
            if str(item.get("kind") or "").strip().lower() != "needs":
                continue
            add(project.get("key"), item.get("to") or item.get("project"))
    return edges


def wp_prerequisite_gaps(
    wp_id, sequencing_table, *, label: str | None = None, allow_open: bool = False
) -> list[str]:
    """Why a work package's `needs` prerequisites are not accepted (empty = accepted).

    Reads both edge sources: direct work-package `needs` edges (`wbs_dependencies` / node
    `meta.depends_on`/`needs`) and the real project-key `needs` edges in the snapshot's
    `dependencies.edges` (every work-package node of a prerequisite project must be accepted).
    `allow_open=True` (`OPEN_PREREQUISITE_UNITS`) also passes the status `open`: any other status,
    an absent prerequisite and a prerequisite project without work packages are still gaps.
    """
    if not isinstance(sequencing_table, dict):
        return []
    nodes = _wbs_nodes(sequencing_table)
    projects = _project_lookup(sequencing_table)
    subject = label or f"work package {wp_id}"
    node = nodes.get(str(wp_id))
    if node is None:
        return [f"{subject} is absent from the WBS record"]

    def status_of(row: dict) -> str:
        return str(row.get("status") or "").strip().lower()

    passing = {"accepted", "open"} if allow_open else {"accepted"}
    gaps: list[str] = []
    for prerequisite in wp_needs_edges(sequencing_table).get(str(wp_id), []):
        pre_node = nodes.get(prerequisite)
        if pre_node is None:
            gaps.append(
                f"`needs` prerequisite work package {prerequisite} for {subject} is absent "
                "from the WBS record"
            )
            continue
        if status_of(pre_node) not in passing:
            title = pre_node.get("title") or prerequisite
            gaps.append(
                f"`needs` prerequisite work package {prerequisite} ({title}) for {subject} "
                f"is {pre_node.get('status') or 'unknown'}, not accepted"
            )
    project = projects.get(str(node.get("project_id")))
    project_key = project.get("key") if isinstance(project, dict) else None
    if project_key:
        projects_by_key = {
            str(row.get("key")): row for row in projects.values() if row.get("key")
        }
        for prerequisite_key in project_needs_edges(sequencing_table).get(str(project_key), []):
            prerequisite_project = projects_by_key.get(str(prerequisite_key))
            if prerequisite_project is None:
                gaps.append(
                    f"`needs` prerequisite project {prerequisite_key} for {subject} is absent "
                    "from the programme record"
                )
                continue
            prerequisite_wps = sorted(
                (
                    row
                    for row in nodes.values()
                    if str(row.get("project_id")) == str(prerequisite_project.get("id"))
                    and str(row.get("kind") or "").strip().lower() == "work_package"
                ),
                key=lambda row: str(row.get("id")),
            )
            if not prerequisite_wps:
                gaps.append(
                    f"`needs` prerequisite project {prerequisite_key} for {subject} has no "
                    "work_package node whose acceptance can be verified"
                )
                continue
            for pre_node in prerequisite_wps:
                if status_of(pre_node) in passing:
                    continue
                title = pre_node.get("title") or pre_node.get("id")
                gaps.append(
                    f"`needs` prerequisite work package {pre_node.get('id')} ({title}) of "
                    f"prerequisite project {prerequisite_key} for {subject} is "
                    f"{pre_node.get('status') or 'unknown'}, not accepted"
                )
    return list(dict.fromkeys(gaps))


def wp_baseline_gaps(
    labels, sequencing_table, *, any_tranche: bool = False, open_prerequisites: bool = False
) -> list[str]:
    """Why the issue's `wp:<uuid>` labels are outside the active tranche's accepted baseline.

    Empty when the sequencing gate is not in force (no unique active tranche) or every work
    package passes: belongs to a project in the authorised active tranche, is listed in that
    project's accepted scope baseline, and every `needs` prerequisite work package is accepted.
    `any_tranche=True` (an allowlisted unit) drops only the active-tranche condition: the
    baseline is the work package's own project's in either case. `open_prerequisites=True` lets
    its recorded `needs` prerequisites still be `open`.
    """
    if not isinstance(sequencing_table, dict):
        return []
    active, _reason = active_tranche(sequencing_table)
    if active is None:
        return []
    nodes = _wbs_nodes(sequencing_table)
    projects = _project_lookup(sequencing_table)
    tranche_by_id = _tranche_number_by_id(sequencing_table)
    wp_ids = wp_label_ids(labels)
    if not wp_ids:
        return [
            "no `wp:<uuid>` work-package label binding the unit to a work package in the "
            f"authorised active tranche {active}'s accepted scope baseline"
        ]
    gaps: list[str] = []
    for wp_id in wp_ids:
        label = f"{WP_LABEL_PREFIX}{wp_id}"
        node = nodes.get(wp_id)
        if node is None:
            gaps.append(f"`{label}` names no WBS node in the sequencing record")
            continue
        kind = str(node.get("kind") or "").strip().lower()
        if kind != "work_package":
            gaps.append(
                f"`{label}` names a WBS {kind or 'unknown'} node, not a work_package"
            )
            continue
        project = projects.get(str(node.get("project_id")))
        if project is None:
            gaps.append(
                f"work package `{label}` belongs to project {node.get('project_id')!r}, "
                "which is not in the programme record"
            )
            continue
        project_key = project.get("key") or node.get("project_id")
        project_tranche = _project_tranche_number(project, tranche_by_id)
        if project_tranche is None:
            gaps.append(
                f"work package `{label}` belongs to project {project_key}, whose tranche is "
                "not recorded"
            )
            continue
        if project_tranche != active and not any_tranche:
            gaps.append(
                f"work package `{label}` belongs to project {project_key} in tranche "
                f"{project_tranche}, not the authorised active tranche {active}"
            )
            continue
        baseline = _accepted_scope_baseline(sequencing_table, node.get("project_id"))
        if baseline is None:
            gaps.append(
                f"project {project_key} has no accepted scope baseline (approved, frozen, "
                f"kind=scope) for work package `{label}`"
            )
            continue
        if wp_id not in _baseline_wbs_ids(baseline):
            baseline_id = baseline.get("id") or "accepted scope baseline"
            gaps.append(
                f"work package `{label}` is not in project {project_key}'s accepted scope "
                f"baseline ({baseline_id})"
            )
            continue
        gaps.extend(
            wp_prerequisite_gaps(
                wp_id, sequencing_table, label=f"`{label}`", allow_open=open_prerequisites
            )
        )
    return list(dict.fromkeys(gaps))


def _programme_work_package_value(body: str) -> str | None:
    """The raw value of the Programme table's Work package row, or None."""
    content = section_lines(body or "", "Programme")
    if not content:
        return None
    for line in content:
        stripped = line.strip()
        if not stripped.startswith("|"):
            continue
        cells = [cell.strip() for cell in stripped.strip("|").split("|")]
        if len(cells) == 2 and cells[0].strip("`* ").lower() in {"work package", "work_package", "wp"}:
            return cells[1]
    return None


def issue_work_package_identity(body: str, labels=None) -> dict:
    """The issue's work-package identity and lineage labels (ADR 0043).

    A delivery issue is a work-package anchor carrying a `wp:<uuid>` identity (a `wp:<uuid>`
    label, or the Programme `Work package` row) or a `task` issue (`task` + `wp:<uuid>`) nested
    under one.
    """
    names = normalize_labels(labels)
    wp_ids = wp_label_ids(names)
    row_value = _programme_work_package_value(body or "")
    match = UUID_IN_RE.search(row_value or "")
    row_id = match.group(0) if match else None
    return {
        "labels": names,
        "wp_ids": wp_ids,
        "row_id": row_id,
        "task": TASK_LABEL in names,
        "anchor": WORK_PACKAGE_LABEL in names,
        "unit": "unit" in names,
    }


def is_work_package_anchor(labels) -> bool:
    """Whether the labels mark a work-package anchor (`work-package` + `wp:<uuid>`)."""
    names = normalize_labels(labels)
    return WORK_PACKAGE_LABEL in names and bool(wp_label_ids(names))


def lineage_gaps(
    body: str,
    labels=None,
    *,
    sequencing_table=None,
    claim: bool = False,
) -> list[str]:
    """ADR 0043 work-package lineage gaps for a work-package anchor, task or new unit.

    A delivery issue must be a work-package anchor (carrying a `wp:<uuid>` identity) or a `task`
    issue (`task` + `wp:<uuid>`) nested under one. A task is a commit on the work-package PR: it
    may not be claimed as its own branch or PR (`claim=True` at the claim gate). Anchors and
    tasks are the ADR 0043 structure whatever their creation date (the 289 anchors were created
    2026-12-26, before LINEAGE_SINCE) and are never legacy units.

    The WBS-node check follows the sequencing gate's in-force rule: with zero or several active
    tranches the gate is not in force and the record's WBS (which lags the A3 plan until A4
    records it) must not freeze the queue.
    """
    info = issue_work_package_identity(body, labels)
    if not (info["task"] or info["anchor"] or info["unit"]):
        return []
    gaps: list[str] = []
    if info["task"] and info["anchor"]:
        gaps.append(
            "both `task` and `work-package` labels: an issue is either the work-package anchor "
            "or a task nested under one"
        )
    if info["task"]:
        if not info["wp_ids"]:
            gaps.append(
                "a `task` issue must carry a `wp:<uuid>` label nesting it under its work package"
            )
        if claim:
            target = f"wp:{info['wp_ids'][0]}" if info["wp_ids"] else "its work package"
            gaps.append(
                "a `task` issue may not own a branch or PR — commit it on the project PR "
                f"for {target}"
            )
        return gaps
    identity = info["wp_ids"] or ([info["row_id"]] if info["row_id"] else [])
    if not identity:
        gaps.append(
            "no work-package identity: a unit issue must be a work-package anchor carrying "
            "`wp:<uuid>` (or a `task` issue nested under one)"
        )
        return gaps
    if sequencing_table is not None:
        active, _reason = active_tranche(sequencing_table)
        if active is not None:
            nodes = _wbs_nodes(sequencing_table)
            for wp_id in identity:
                node = nodes.get(str(wp_id))
                if node is None:
                    gaps.append(f"`wp:{wp_id}` names no WBS node in the sequencing record")
                    continue
                kind = str(node.get("kind") or "").strip().lower()
                if kind != "work_package":
                    gaps.append(
                        f"`wp:{wp_id}` names a WBS {kind or 'unknown'} node, not a work_package"
                    )
    return gaps


def repair_gaps(labels, sequencing_table) -> list[str]:
    """What an urgent repair still owes the programme record (`pr_route.py`, owner decision 2026-12-31).

    It waits neither for its tranche nor for the packages before it. Its work package must exist and be in
    the approved scope of its project.
    """
    nodes, projects = _wbs_nodes(sequencing_table), _project_lookup(sequencing_table)
    gaps: list[str] = []
    wp_ids = wp_label_ids(labels)
    if not wp_ids:
        gaps.append("no `wp:<uuid>` label binds this repair to a work package")
    for wp_id in wp_ids:
        label, node = f"`{WP_LABEL_PREFIX}{wp_id}`", nodes.get(wp_id)
        if node is None or str(node.get("kind") or "").strip().lower() != "work_package":
            gaps.append(f"{label} names no WBS node of kind work_package in the sequencing record")
            continue
        project = projects.get(str(node.get("project_id")), {})
        baseline = _accepted_scope_baseline(sequencing_table, node.get("project_id"))
        if baseline is None:
            gaps.append(f"project {project.get('key') or node.get('project_id')} has no accepted scope baseline for {label}")
        elif wp_id not in _baseline_wbs_ids(baseline):
            gaps.append(f"{label} is not in the accepted scope baseline of project {project.get('key') or node.get('project_id')}")
    return gaps


def _programme_tranche_value(body: str) -> str | None:
    """The raw value of the Programme table's Tranche row, or None."""
    content = section_lines(body or "", "Programme")
    if not content:
        return None
    for line in content:
        stripped = line.strip()
        if not stripped.startswith("|"):
            continue
        cells = [cell.strip() for cell in stripped.strip("|").split("|")]
        if len(cells) == 2 and cells[0].strip("`* ").lower() == "tranche":
            return cells[1]
    return None


def sequencing_gaps(
    body: str,
    labels=None,
    sequencing_table=None,
    *,
    issue_number: int | None = None,
    sequencing_source: str | None = None,
    sequencing_error: str | None = None,
) -> list[str]:
    """The sequencing gate's gaps for a claim or PR over one issue brief and labels.

    `sequencing_table=None` with no configured source keeps the pre-sequencing contract intact
    (callers without a programme record). A configured but unreadable source fails closed
    naming it. For an allowlisted unit issue (`issue_number` in `PHASE_R_GATE_REPAIR_UNITS`) only
    the active-tranche condition lapses: its Tranche and its work package's project may be of
    another tranche; every other check still applies, except that a unit in
    `OPEN_PREREQUISITE_UNITS` may have open `needs` prerequisites. A brief that merely mentions the
    remediation plan is not allowlisted. With no unique authorised active tranche the state is
    unprovable and the gate fails closed: it returns a gap naming the measured tranche state
    rather than an empty list, except for an allowlisted unit (#4290). The other
    exception is the documented post-reset freeze (`post_reset_freeze`: no tranche is authorised
    or closed at all), where the gate is not in force and returns no gap
    (docs/plans/procedures/programme-record-reset.md). Otherwise the Programme Tranche must be
    the active tranche and every `wp:<uuid>` work package must belong to the active tranche's
    accepted scope baseline with accepted `needs` prerequisites (direct work-package edges and
    the real project-key `dependencies.edges`).
    """
    if sequencing_table is None and sequencing_source is None:
        return []
    if sequencing_table is None:
        detail = f" ({sequencing_error})" if sequencing_error else ""
        return [
            f"programme sequencing record {sequencing_source} is unreadable{detail}"
        ]
    if not isinstance(sequencing_table, dict):
        source = sequencing_source or "sequencing table"
        return [f"programme sequencing record {source} is unreadable (not a JSON object)"]
    any_tranche = phase_r_exempt(issue_number)
    active, reason = active_tranche(sequencing_table)
    if active is None:
        if any_tranche or post_reset_freeze(sequencing_table):
            # An allowlisted unit, or the documented post-reset freeze: every tranche planned/retired,
            # awaiting A4.
            return []
        return [
            "the programme sequencing state is unprovable: "
            + (reason or "no unique authorised active tranche")
            + "; the sequencing gate fails closed until exactly one tranche is authorised"
        ]
    gaps: list[str] = []
    value = _programme_tranche_value(body or "")
    number = _tranche_number_value(value) if value else None
    if number is None:
        gaps.append(
            f"`Programme` Tranche {value!r} does not resolve to the authorised active "
            f"tranche {active}"
        )
    elif number != active and not any_tranche:
        gaps.append(
            f"`Programme` Tranche {number} is not the authorised active tranche {active}"
        )
    gaps.extend(
        wp_baseline_gaps(
            labels or [],
            sequencing_table,
            any_tranche=any_tranche,
            open_prerequisites=open_prerequisites_allowed(issue_number),
        )
    )
    return gaps


def contract_gaps(
    body: str,
    require_invest: bool = False,
    require_story: bool = False,
    require_evidence: bool = False,
    require_routes: bool = False,
    require_produced_gates: bool = False,
    strict_programme_values: bool = False,
    require_package: bool = False,
    open_issues: list[dict] | None = None,
    current: int | None = None,
    issue_state=None,
    tranche_table=None,
    tranche_source: str | None = None,
    tranche_error: str | None = None,
    labels=None,
    sequencing_table=None,
    sequencing_source: str | None = None,
    sequencing_error: str | None = None,
    require_lineage: bool = False,
    claim: bool = False,
) -> list[str]:
    """Every section or field the issue content contract requires and this body lacks.

    A gap names the missing thing, not a rule number: the report is posted on the issue, where a
    reader has the body in front of them. `require_invest`, `require_story`, `require_evidence`,
    `require_routes`, `require_produced_gates` and `strict_programme_values` are the forward-only
    switches; the CLI derives each from the issue's creation date. `issue_state(number)` resolves
    an acceptance gate's state for the produced gate; absent, only its declaration is checked.
    `tranche_table`, `tranche_source` and `tranche_error` carry the programme snapshot / explicit
    tranche table to `programme_gaps` (conveyor#3328); an unreadable source fails closed.
    """
    names = normalize_labels(labels) if labels is not None else []
    if WORK_PACKAGE_LABEL in names or TASK_LABEL in names:
        # ADR 0043: a work-package anchor is the claimable WP unit, not a `unit` delivery
        # issue — the four delivery artefacts live on the work-package PR body (design G2). A
        # `task` issue is a nested commit on the work-package PR and never a delivery unit.
        # Both are the new structure whatever their creation date: the 289 anchors were created
        # 2026-12-26, before LINEAGE_SINCE, and are not legacy units.
        structure_gaps = lineage_gaps(
            body, labels, sequencing_table=sequencing_table, claim=claim
        )
        if TASK_LABEL in names:
            return structure_gaps
        structure_gaps.extend(
            sequencing_gaps(
                body,
                labels or [],
                sequencing_table,
                issue_number=current,
                sequencing_source=sequencing_source,
                sequencing_error=sequencing_error,
            )
        )
        return structure_gaps
    gaps: list[str] = []
    for name in CONTRACT_SECTIONS:
        # The story is conditionally required; `story_gaps` owns its presence and shape so an
        # issue created before STORY_SINCE is never made unready by this loop.
        if name == "User story" and not require_story:
            continue
        content = section_lines(body, name)
        if content is None:
            gaps.append(f"`{name}` section")
        elif not "\n".join(content).strip():
            gaps.append(f"`{name}` section is empty")
    missing = programme_gaps(
        body,
        strict_values=strict_programme_values,
        tranche_table=tranche_table,
        tranche_source=tranche_source,
        tranche_error=tranche_error,
    )
    missing_fields = [item for item in missing if item in PROGRAMME_FIELDS]
    if missing_fields:
        gaps.append(f"`Programme` rows: {', '.join(missing_fields)}")
    gaps.extend(item for item in missing if item not in PROGRAMME_FIELDS)
    parts = section_lines(body, "Parts and acceptance criteria")
    # One `Verify:` per `###` part — 03-DELIVERY's DoR says the acceptance is per part, and it
    # is the rule `DeliveryModel.lean`'s `partsVerified` certifies. A body with no `###` part is
    # measured as one block, so a single-part brief still needs its line; a body with no Parts
    # section lacks it too (the section gap above names the larger defect).
    if parts is None:
        gaps.append("a `Verify:` line in every part of `Parts and acceptance criteria`")
    else:
        blocks = re.split(r"(?m)^###\s+", "\n".join(parts))[1:] or ["\n".join(parts)]
        if not all(
            any(VERIFY_RE.match(line) for line in block.splitlines()) for block in blocks
        ):
            gaps.append("a `Verify:` line in every part of `Parts and acceptance criteria`")
    if require_invest:
        gaps.extend(invest_gaps(body))
        gaps.extend(dod_gaps(body))
    if require_evidence:
        gaps.extend(dod_evidence_gaps(body))
    if require_routes:
        gaps.extend(
            acceptance_gaps(
                body, issue_state=issue_state, require_produced_gate=require_produced_gates
            )
        )
    elif require_produced_gates:
        gaps.extend(produced_gate_gaps(body, issue_state))
    if require_story:
        gaps.extend(story_gaps(body))
        gaps.extend(scenario_gaps(body))
    if require_package:
        gaps.extend(package_gaps(body, open_issues, current=current))
    if require_lineage and labels is not None:
        gaps.extend(
            lineage_gaps(
                body,
                labels,
                sequencing_table=sequencing_table,
                claim=claim,
            )
        )
    if labels is not None or sequencing_table is not None or sequencing_source is not None:
        gaps.extend(
            sequencing_gaps(
                body,
                labels or [],
                sequencing_table,
                issue_number=current,
                sequencing_source=sequencing_source,
                sequencing_error=sequencing_error,
            )
        )
    return gaps
