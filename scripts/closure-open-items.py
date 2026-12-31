#!/usr/bin/env python3
"""closure-open-items.py — every open item a published closure review records is carried.

A closed project may leave work behind; the closure record names it under `Open items`.  That
work is carried only when it resolves to exactly one of:

  issue:<n>         a tracked GitHub issue (open or closed) — named by the issue's References
                    for this review, or cited by the item's own text;
  decision:<id>     a recorded decision;
  historical:<why>  an explicit historical disposition, with the reason the review itself gives.

The carrier ledger is `docs/evidence/closure-open-items.json`; it is generated from the published
outputs (`--seed-out`) and then checked against them (`--check`).  A ledger row whose item text no
longer matches the published review fails, so an edit to a review cannot silently drop its carrier.
A review re-staged under a new output id is still carried: a page with no ledger row of its own is
matched by its normalised item texts, in order, to the seeded row that carries the same items.
`--seed-out` applies the same rule when it builds a fresh ledger: a review whose id is in no issue
body but whose whole item-text list matches a committed row exactly, in order and content, reuses
that row's carriers per item (an item that cites an issue keeps its citation); anything not
text-identical refuses.

    python3 scripts/closure-open-items.py --check
    python3 scripts/closure-open-items.py --check --seed docs/evidence/closure-open-items.json
    python3 scripts/closure-open-items.py --check --outputs /path/to/docs/design/docs
    python3 scripts/closure-open-items.py --check --registry /tmp/open-issues.json
    python3 scripts/closure-open-items.py --seed-out docs/evidence/closure-open-items.json \
        --issues /tmp/open-issues.json --outputs /path/to/docs/design/docs

An `issue:<n>` carrier must be an OPEN issue (#3042): `--seed-out` prefers OPEN qualified issues over
CLOSED ones (a `state` is read case-insensitively from each `--issues` entry; `MERGED` counts as
closed) and refuses an item whose selected carrier is not OPEN; `--check` resolves carrier state
from the embedded snapshot issue registry (`--registry`, default `docs/design/data/programme.json`
when present) first, then the offline owners supplement (`--owners`, default
`docs/evidence/closure-open-owners.json` when present, for open owner units created after the
registry snapshot), and exits 1, naming the review, item and carrier, when a carrier issue is
CLOSED in the registry or absent from both. With no retained registry or owners input, a carrier
fails closed rather than passing silently.

`--outputs` defaults to `docs/design/docs` (the built design pack).  When the pack is absent the
seed's own structure is still validated and a named SKIP says the text match could not run; in the
design-pack CI job the pack is present and the full check runs.

Exit: 0 all carried; 1 a review or item is uncarried; 2 usage/input error.
"""

from __future__ import annotations

import argparse
import contextlib
import glob
import html
import io
import json
import os
import re
import sys
import tempfile

DEFAULT_SEED = os.path.join("docs", "evidence", "closure-open-items.json")
DEFAULT_OUTPUTS = os.path.join("docs", "design", "docs")
DEFAULT_REGISTRY = os.path.join("docs", "design", "data", "programme.json")
DEFAULT_OWNERS = os.path.join("docs", "evidence", "closure-open-owners.json")
SCHEMA = 1

# A carrier is exactly one token.  No concatenation, no empty reason.
CARRIER_RE = re.compile(
    r"^(?:issue:[1-9][0-9]*"
    r"|decision:[A-Za-z0-9][A-Za-z0-9._/-]*"
    r"|historical:\S(?:.*\S)?)$"
)


def issue_is_open(state: object) -> bool:
    """Whether an issue/registry `state` is OPEN, case-insensitive; `MERGED` counts as closed."""
    return isinstance(state, str) and state.strip().upper() == "OPEN"


def load_registry_states(path: str) -> dict[int, object]:
    """Issue number -> state from the offline issue registry or owners supplement."""
    with open(path, encoding="utf-8") as handle:
        document = json.load(handle)
    rows = document.get("issues") if isinstance(document, dict) else document
    if rows is None and isinstance(document, dict):
        embedded = document.get("issue_registry")
        rows = embedded.get("issues") if isinstance(embedded, dict) else None
    if not isinstance(rows, list):
        raise ValueError(f"{path}: expected an issue registry with an 'issues' list")
    states: dict[int, object] = {}
    for row in rows:
        if not isinstance(row, dict) or "number" not in row:
            continue
        try:
            number = int(row["number"])
        except (TypeError, ValueError):
            continue
        states[number] = row.get("state")
    return states


def resolve_carrier_state(
    number: int,
    registry_states: dict[int, object] | None,
    owner_states: dict[int, object] | None,
) -> tuple[object, str | None]:
    """State and source for one issue carrier: registry first, then the owners supplement."""
    if registry_states is not None and number in registry_states:
        return registry_states[number], "registry"
    if owner_states is not None and number in owner_states:
        return owner_states[number], "owners supplement"
    return None, None


# The reviews the sweep established as already closed or unrecoverable: their published output id
# -> the short reason taken from the review's own text.  These are used only when the item text
# names no issue.  A review that is neither named by an issue nor listed here refuses to seed.
HISTORICAL = {
    # Reviews landed in the current design-pack-live snapshot whose open items are recorded by
    # the review itself as unmet follow-ups outside the closed slice; no dedicated carrier issue
    # is cited in the review.
    "output-01a2662b-b828-705b-9c74-a630c85adbf6": "The S06 review records missing receipts and live proofs as unmet follow-ups outside the closed slice (review Open items).",
    "output-01a2662b-e3e3-7381-b141-436a1c82c81d": "The S14 review records two test-target gaps as follow-ups outside the closed slice (review Open items).",
    "output-01a2662c-68c7-756b-95b1-a32ca4ca2e29": "The S19 review records the two live proofs as blocked on a caller licence and not claimed (review Open items).",
    "output-01a26631-7fba-77fe-bc4f-71bd67b96f4b": "The choice-analysis review records the S18 follow-ups as programme backlog (review Open items).",
    "output-01a2759a-84de-767d-97b7-3fbac0b46b5b": "The T19F architecture-design review records the same follow-ups outside the closed slice (review Open items).",
    "output-01a2759a-8757-77dc-b5a4-4f5f4be7f08f": "The T11 architecture-design review records the same follow-ups outside the closed slice (review Open items).",
    "output-01a2759a-8979-76ce-ade5-330b653ed9b1": "The T2 architecture-design review records the same follow-ups outside the closed slice (review Open items).",
    "output-01a2759b-5c1a-7043-9a77-914359297daa": "The T20 architecture-artifact review records the same follow-ups outside the closed slice (review Open items).",
    "output-01a1ff31-9ce6-76cb-8bfc-1812a99646e3": (
        "Metrics 5-7 are not recoverable: metric 5 was captured once for CSR and never for SSR, "
        "metric 6 was skipped by the time-box, and metric 7's SSR set is stated, not averaged; "
        "re-running the spike would be a new project (review text)."
    ),
    "output-01a1ff39-b527-7056-a57f-300ed217f58d": (
        "The samples are dated 2026-11-07/08 and the live sources have moved on; a re-measurement "
        "is not recoverable from the estate and is not claimed (review text)."
    ),
    "output-01a21219-ccba-7349-ad69-53093e798c8c": (
        "No open delivery item is named by the issue record; the tranche authorisation is the #526 "
        "programme chain's separate act (review text)."
    ),
    "output-01a2121c-2155-7444-a8b9-842dff28cf56": (
        "Project closure is deferred to the tranche-6 review; this review closes the rework project, "
        "not the programme row (review Decision)."
    ),
    "output-01a219fb-d3d1-771a-b03c-345e9e6e8ebe": (
        "None owned by T3; the B3 benefit profile waits on T6's approved baseline (review text)."
    ),
    "output-01a21a10-2c1d-72de-8de6-52a6b55bfb09": (
        "The nine work packages are planning rows, not outstanding scope; the v1 verdict's 36 absent "
        "slices are the programme's backlog, carried on the rework board (review text)."
    ),
    "output-01a21a17-6427-71c1-af30-f74e08021058": (
        "None owned by T16; the tranche-4 review and the programme-level benefits are recorded "
        "separately (review text)."
    ),
    "output-01a2275d-7b31-765b-abb0-76da467e57c3": (
        "The review records the owner's decision D-S4-3: primacy is not claimed and the walk remains "
        "an alternative client (review text)."
    ),
    "output-01a2290d-6eb5-7392-93e1-450e2f0eca22": (
        "None in this project's scope; the push channel, progress percentage and statusMessage are "
        "separate units by the slice plan's boundary (review text)."
    ),
    "output-01a22b5b-bd8c-71af-be64-03ffb4a1c219": (
        "None in code; the two closure packages clear at the factory's steps 3, 8 and 11, and the "
        "tranche authorisation is the programme review's separate act (review text)."
    ),
    "output-01a22b68-5487-736e-a9f0-1b0cbe2e31cc": (
        "The open findings are a tracked P1 residue rather than a re-opening; the receipt is green "
        "once the cited packages land (review Decision)."
    ),
    # The re-authored successors of the 12 thin closure reviews (#2414): the review's Open items
    # section now states in prose that no item remains and names the receipts that closed them;
    # the parser reads that prose as one item, carried here by the review's own statement.
    "output-01a27afa-efa7-74d1-bcd1-c404428bbae9": (
        "No open rework item remains: the review records all six acceptance criteria passing on the "
        "recorded merges and T17 status closed (review text)."
    ),
    "output-01a27afa-f017-7235-8c70-77d43f0b5c7b": (
        "No open rework item remains: the review records all six acceptance criteria passing on the "
        "recorded merges and T17 status closed (review text)."
    ),
    "output-01a27afa-eec1-736d-b36f-a597a8c1ed7f": (
        "No open item remains: the review records the strict conformance publish delivered in PR "
        "#731 and the project closed live (review text)."
    ),
    "output-01a27afb-1ce9-7235-9a94-092cc09b302b": (
        "No open item remains: the review records the strict conformance publish delivered in PR "
        "#731 and the project closed live (review text)."
    ),
    "output-01a27afb-1cc7-7785-8fcc-4e9993c7f9c0": (
        "No open item remains: the review records the 2026-12-04 open items closed by the cited "
        "release, live-probe, rollback, search-eval and self-test receipts (review text)."
    ),
    "output-01a27afb-1cca-764c-bf65-ddcf29886147": (
        "No open item remains: the review records the 2026-12-04 open items closed by the cited "
        "release, live-probe, rollback, search-eval and self-test receipts (review text)."
    ),
    "output-01a27afb-82f3-708e-83ac-1a925065b919": (
        "No open item remains: the review records the live strata proof and the former items "
        "delivered by the cited receipts and tests (review text)."
    ),
    "output-01a27afb-84c4-77fc-9275-0aa1c9a08d4b": (
        "No open item remains: the review records the live strata proof and the former items "
        "delivered by the cited receipts and tests (review text)."
    ),
    "output-01a27afb-4c17-7163-b7f3-94e18036adcb": (
        "No open item remains: the review records unit #12 closed and the keep/revert clause met "
        "by the recorded verdict (review text)."
    ),
    "output-01a27afb-8171-721b-adb2-5b6f166459bd": (
        "No open item remains: the review records unit #12 closed and the keep/revert clause met "
        "by the recorded verdict (review text)."
    ),
    "output-01a27afb-4b14-7663-8f34-ce7285b75a8a": (
        "No open item remains: the review records the live model and laya proofs delivered and the "
        "former items delivered per the gate receipts (review text)."
    ),
    "output-01a27afb-4b9f-744c-ac28-a626a24ae4af": (
        "No open item remains: the review records the live model and laya proofs delivered and the "
        "former items delivered per the gate receipts (review text)."
    ),
    # The conformance closure-debt reviews generated on the 2026-12-29/30 live record (#4400):
    # the auto-generated closure review of a project lists its open audit gaps and standards
    # findings; no per-review issue carrier exists, so each item is carried as this explicit
    # historical disposition alongside the rework register and standards findings ledger.
    "output-01a26648-735f-73bf-a84f-192fe7ecfa37": (
        "Metrics 5-7 are not recoverable: metric 5 was captured once for CSR and never for SSR, metric 6 was skipped by the time-box, and metric 7's SSR set is stated, not averaged; re-running the spike would be a new project (review text)."
    ),
    "output-01a2936f-6c0c-75c1-938f-500d92eed3ac": (
        "The review is the conformance audit's closure listing generated on the live record; its open items are the recorded audit gaps and standards findings carried by the rework register and standards findings ledger, with no separate issue carrier (review text)."
    ),
    "output-01a2c201-097a-723b-9886-8d26a4223255": (
        "The review is the conformance audit's closure listing generated on the live record; its open items are the recorded audit gaps and standards findings carried by the rework register and standards findings ledger, with no separate issue carrier (review text)."
    ),
    "output-01a2c201-0a1b-77f0-9553-da44eee8844f": (
        "The review is the conformance audit's closure listing generated on the live record; its open items are the recorded audit gaps and standards findings carried by the rework register and standards findings ledger, with no separate issue carrier (review text)."
    ),
    "output-01a2c201-0a2e-7784-880d-4b490f9581be": (
        "The review is the conformance audit's closure listing generated on the live record; its open items are the recorded audit gaps and standards findings carried by the rework register and standards findings ledger, with no separate issue carrier (review text)."
    ),
    "output-01a2c201-0e1b-7774-a31d-9249801bf719": (
        "The review is the conformance audit's closure listing generated on the live record; its open items are the recorded audit gaps and standards findings carried by the rework register and standards findings ledger, with no separate issue carrier (review text)."
    ),
    "output-01a2c201-3968-761b-b6bf-02a0bcd5fede": (
        "The review is the conformance audit's closure listing generated on the live record; its open items are the recorded audit gaps and standards findings carried by the rework register and standards findings ledger, with no separate issue carrier (review text)."
    ),
    "output-01a2c201-3dfd-748f-8992-aad24fb130cd": (
        "The review is the conformance audit's closure listing generated on the live record; its open items are the recorded audit gaps and standards findings carried by the rework register and standards findings ledger, with no separate issue carrier (review text)."
    ),
    "output-01a2c201-3f3c-76b6-a9e0-86fa81180566": (
        "The review is the conformance audit's closure listing generated on the live record; its open items are the recorded audit gaps and standards findings carried by the rework register and standards findings ledger, with no separate issue carrier (review text)."
    ),
    "output-01a2c201-3fea-70f9-be8b-5c3225d3df0d": (
        "The review is the conformance audit's closure listing generated on the live record; its open items are the recorded audit gaps and standards findings carried by the rework register and standards findings ledger, with no separate issue carrier (review text)."
    ),
    "output-01a2c201-4117-7717-bf43-04d18c425d68": (
        "The review is the conformance audit's closure listing generated on the live record; its open items are the recorded audit gaps and standards findings carried by the rework register and standards findings ledger, with no separate issue carrier (review text)."
    ),
    "output-01a2c201-42f7-7269-b060-18f416e35f0d": (
        "The review is the conformance audit's closure listing generated on the live record; its open items are the recorded audit gaps and standards findings carried by the rework register and standards findings ledger, with no separate issue carrier (review text)."
    ),
    "output-01a2c201-795c-7748-9bff-fc6fd26dde3b": (
        "The review is the conformance audit's closure listing generated on the live record; its open items are the recorded audit gaps and standards findings carried by the rework register and standards findings ledger, with no separate issue carrier (review text)."
    ),
    "output-01a2c201-7edf-746c-8527-ab1cd2b7d60b": (
        "The review is the conformance audit's closure listing generated on the live record; its open items are the recorded audit gaps and standards findings carried by the rework register and standards findings ledger, with no separate issue carrier (review text)."
    ),
    "output-01a2c201-7fdc-7721-8a47-43052c35ab71": (
        "The review is the conformance audit's closure listing generated on the live record; its open items are the recorded audit gaps and standards findings carried by the rework register and standards findings ledger, with no separate issue carrier (review text)."
    ),
    "output-01a2c201-8165-771e-b27e-177f01aedf80": (
        "The review is the conformance audit's closure listing generated on the live record; its open items are the recorded audit gaps and standards findings carried by the rework register and standards findings ledger, with no separate issue carrier (review text)."
    ),
    "output-01a2c201-836b-73a3-ad7e-1be96a6e7018": (
        "The review is the conformance audit's closure listing generated on the live record; its open items are the recorded audit gaps and standards findings carried by the rework register and standards findings ledger, with no separate issue carrier (review text)."
    ),
    "output-01a2c201-84da-7672-8bb3-9aac7a039a1e": (
        "The review is the conformance audit's closure listing generated on the live record; its open items are the recorded audit gaps and standards findings carried by the rework register and standards findings ledger, with no separate issue carrier (review text)."
    ),
    "output-01a2c201-ae91-726c-8704-ce048eec1355": (
        "The review is the conformance audit's closure listing generated on the live record; its open items are the recorded audit gaps and standards findings carried by the rework register and standards findings ledger, with no separate issue carrier (review text)."
    ),
    "output-01a2c201-b4fa-74c5-87d7-0685aee7d520": (
        "The review is the conformance audit's closure listing generated on the live record; its open items are the recorded audit gaps and standards findings carried by the rework register and standards findings ledger, with no separate issue carrier (review text)."
    ),
    "output-01a2c201-b74d-77f7-a5c5-efc992d0ab69": (
        "The review is the conformance audit's closure listing generated on the live record; its open items are the recorded audit gaps and standards findings carried by the rework register and standards findings ledger, with no separate issue carrier (review text)."
    ),
    "output-01a2c201-b83c-728d-9ff7-661323fccde3": (
        "The review is the conformance audit's closure listing generated on the live record; its open items are the recorded audit gaps and standards findings carried by the rework register and standards findings ledger, with no separate issue carrier (review text)."
    ),
    "output-01a2c530-6940-73c1-b282-d7126f9f0c38": (
        "The review is the conformance audit's closure listing generated on the live record; its open items are the recorded audit gaps and standards findings carried by the rework register and standards findings ledger, with no separate issue carrier (review text)."
    ),
}

CODE_RE = re.compile(r"<code[^>]*>(.*?)</code>", re.S)
TAG_RE = re.compile(r"<[^>]+>")

# The closed set: the `## Open items` body is empty, or exactly `none` / `no open items`
# (case-insensitive, one optional trailing period).  This is `scripts/ci/tests/closure_reviews.sh`'s
# `is_none` and the server close gate's `closure_review_items_are_none`, so the ledger agrees with
# both.  Anything else — a numbered list, a sentence, a mixed section, the standard's authoring
# placeholder — is an open item.
NONE_RE = re.compile(r"^(?:none|no open items)\.?$", re.IGNORECASE)
# A re-authored review states "None." and then explains how each former item closed; that
# whole paragraph is still the explicit no-open-items statement, not one item. A numbered
# paragraph in the section keeps the section open (the self-test holds both cases).  The match
# is a prefix because the review's own prose follows the statement ("None owned by T3. The
# programme-level benefit waits on T6."; "No open items are recorded against ...").
NONE_STATEMENT_RE = re.compile(r"^(?:none\b|no open items\b)", re.IGNORECASE)


def normalise(fragment: str) -> str:
    """Strip markup and collapse whitespace, keeping inline code legible."""
    fragment = CODE_RE.sub(
        lambda m: "`" + html.unescape(TAG_RE.sub("", m.group(1))) + "`", fragment
    )
    return re.sub(r"\s+", " ", html.unescape(TAG_RE.sub(" ", fragment))).strip()


def extract_section(source: str, heading: str) -> str | None:
    match = re.search(
        r"<h2[^>]*>\s*" + re.escape(heading) + r"\s*</h2>(.*?)(?=<h2|</main>|</body>|\Z)",
        source,
        re.IGNORECASE | re.S,
    )
    return match.group(1) if match else None


def is_none_section(body: str) -> bool:
    """Whether the section's whole text is the documented no-open-items state.

    HTML entities and whitespace the pack produces are normalised first, so `<p>&nbsp;None.</p>`
    and `<p>none</p>` both read as zero items.
    """
    text = normalise(body)
    return not text or bool(NONE_RE.match(text))


def is_no_item_statement(text: str) -> bool:
    """Whether one item/paragraph is the review's explicit no-open-items statement."""
    return bool(NONE_STATEMENT_RE.match(normalise(text)))


def dedupe_items(items: list[str]) -> list[str]:
    """Drop case-insensitive duplicate item texts, keeping the first spelling and order."""
    seen: set[str] = set()
    unique: list[str] = []
    for item in items:
        key = item.strip().lower()
        if not key or key in seen or is_no_item_statement(item):
            continue
        seen.add(key)
        unique.append(item)
    return unique


def extract_items(body: str) -> list[str]:
    """The section's items, in document order: list items, else table rows, else paragraphs.

    An explicit no-open-items statement is the *absence* of items, not one item: the closed set is
    checked against the section's whole text, so `None.` in a paragraph or a list is still zero,
    and a paragraph that states `None.` and then explains how the former items closed is dropped.
    Items are deduplicated case-insensitively within the section.
    """
    if is_none_section(body):
        return []
    items = [normalise(m) for m in re.findall(r"<li[^>]*>(.*?)</li>", body, re.S)]
    items = dedupe_items([item for item in items if item])
    if items:
        return items
    rows = [
        normalise(row)
        for row in re.findall(r"<tr[^>]*>(.*?)</tr>", body, re.S)
        if "<td" in row  # skip a header row
    ]
    rows = dedupe_items([row for row in rows if row])
    if rows:
        return rows
    paragraphs = [normalise(m) for m in re.findall(r"<p[^>]*>(.*?)</p>", body, re.S)]
    paragraphs = [paragraph for paragraph in paragraphs if paragraph]
    return dedupe_items(paragraphs)


def load_reviews(outputs_dir: str) -> list[dict]:
    """Every published closure-review output, with its open items.

    Re-staged generations repeat the same items under a new page id.  The ledger carries each
    item text once across the whole record, compared case-insensitively; a later page keeps only
    the items not already carried by an earlier page (and therefore may carry none).
    """
    reviews: list[dict] = []
    seen_items: set[str] = set()
    pattern = os.path.join(outputs_dir, "output-*.html")
    for path in sorted(glob.glob(pattern)):
        with open(path, encoding="utf-8") as handle:
            source = handle.read()
        if 'data-provenance-kind="closure-review"' not in source:
            continue
        title_match = re.search(r"<h1[^>]*>(.*?)</h1>", source, re.S)
        if title_match:
            title = normalise(title_match.group(1))
        else:
            doc_title = re.search(r"<title[^>]*>(.*?)</title>", source, re.S)
            title = normalise(doc_title.group(1)) if doc_title else ""
            title = re.sub(r"\s*·\s*conveyor documents$", "", title)
        body = extract_section(source, "Open items")
        parsed = extract_items(body) if body is not None else []
        items: list[str] = []
        for item in parsed:
            key = item.strip().lower()
            if key in seen_items:
                continue
            seen_items.add(key)
            items.append(item)
        reviews.append(
            {
                "review": os.path.splitext(os.path.basename(path))[0],
                "title": title,
                "items": items,
            }
        )
    return reviews


def carrier_error(carrier: object) -> str | None:
    if not isinstance(carrier, str) or not carrier:
        return "no carrier"
    if not CARRIER_RE.match(carrier):
        return f"carrier {carrier!r} is not issue:<n>, decision:<id> or historical:<reason>"
    return None


def load_seed(path: str) -> dict:
    with open(path, encoding="utf-8") as handle:
        seed = json.load(handle)
    if not isinstance(seed, dict) or not isinstance(seed.get("reviews"), list):
        raise ValueError(f"{path}: expected an object with a 'reviews' list")
    return seed


def check(
    seed_path: str,
    outputs_dir: str | None,
    explicit_seed: bool,
    registry_path: str | None = None,
    owners_path: str | None = None,
) -> int:
    try:
        seed = load_seed(seed_path)
    except (OSError, ValueError) as exc:
        print(f"FAIL: carrier ledger unreadable: {exc}", file=sys.stderr)
        return 1

    registry_states: dict[int, object] | None = None
    if registry_path is not None:
        try:
            registry_states = load_registry_states(registry_path)
        except (OSError, ValueError) as exc:
            print(f"FAIL: issue registry unreadable: {exc}", file=sys.stderr)
            return 2
    owner_states: dict[int, object] | None = None
    if owners_path is not None:
        try:
            owner_states = load_registry_states(owners_path)
        except (OSError, ValueError) as exc:
            print(f"FAIL: owners supplement unreadable: {exc}", file=sys.stderr)
            return 2

    errors: list[str] = []
    rows: dict[str, dict] = {}
    for row in seed["reviews"]:
        review = row.get("review") if isinstance(row, dict) else None
        if not isinstance(review, str) or not review:
            errors.append("FAIL: a ledger row has no 'review' id")
            continue
        if review in rows:
            errors.append(f"FAIL: {review} :: duplicate ledger row")
            continue
        rows[review] = row

    reviews = (
        load_reviews(outputs_dir)
        if outputs_dir and os.path.isdir(outputs_dir)
        else []
    )
    published = {review["review"]: review for review in reviews}
    with_items = {key: value for key, value in published.items() if value["items"]}

    def ledger_texts(row: dict) -> list[str] | None:
        """The row's normalised item texts, in order, or None when it has no items list."""
        seeded = row.get("items")
        if not isinstance(seeded, list):
            return None
        return [
            normalise(entry.get("text", "")) if isinstance(entry, dict) else ""
            for entry in seeded
        ]

    # A review re-staged under a new page id keeps its items but gains no ledger row: the carrier
    # is the item text itself.  A seeded row's texts, in order, carry a page with equal texts, and
    # a seeded row is satisfied when its texts are published on another page with items.
    texts_to_row: dict[tuple[str, ...], str] = {}
    for review, row in rows.items():
        texts = ledger_texts(row)
        if texts is not None:
            texts_to_row.setdefault(tuple(texts), review)
    published_texts = {
        tuple(published_row["items"]) for published_row in with_items.values()
    }

    # The tracked tree carries docs/design/docs' source half but not the built output-*.html
    # pages; no output is a named SKIP, never a ledger full of stale rows.
    if reviews:
        for review, published_row in with_items.items():
            row = rows.get(review)
            if row is None:
                if tuple(published_row["items"]) in texts_to_row:
                    continue
                errors.append(
                    f"FAIL: {review} :: has {len(published_row['items'])} open items "
                    "but no carrier ledger row"
                )
                continue
            texts = ledger_texts(row)
            if texts is None:
                errors.append(f"FAIL: {review} :: ledger row has no items list")
                continue
            if len(texts) != len(published_row["items"]):
                errors.append(
                    f"FAIL: {review} :: ledger has {len(texts)} items, "
                    f"the review has {len(published_row['items'])}"
                )
            for position, (text, item) in enumerate(
                zip(texts, published_row["items"]), start=1
            ):
                if text != normalise(item):
                    errors.append(
                        f"FAIL: {review} :: item {position} text no longer matches the "
                        f"review: ledger {text!r} vs review {normalise(item)!r}"
                    )
        for review in sorted(set(rows) - set(with_items)):
            texts = ledger_texts(rows[review])
            if texts is not None and tuple(texts) in published_texts:
                continue  # carried by a page re-staged under another review id
            if review in published:
                if texts == []:
                    continue  # an explicit None./no-open-items review keeps its empty row
                errors.append(
                    f"FAIL: {review} :: ledger row exists but the review has no open items"
                )
            else:
                errors.append(f"FAIL: {review} :: ledger row has no published review")
    else:
        print(
            f"SKIP: no built closure-review outputs at {outputs_dir or DEFAULT_OUTPUTS}; "
            "the ledger's item text is not compared with the published outputs"
        )

    item_count = 0
    for review, row in rows.items():
        seeded = row.get("items")
        if not isinstance(seeded, list):
            errors.append(f"FAIL: {review} :: ledger row has no items list")
            continue
        for position, entry in enumerate(seeded, start=1):
            item_count += 1
            if not isinstance(entry, dict):
                errors.append(f"FAIL: {review} :: item {position} is not an object")
                continue
            text = entry.get("text")
            label = normalise(text) if isinstance(text, str) else f"item {position}"
            carrier = entry.get("carrier")
            problem = carrier_error(carrier)
            if problem:
                errors.append(f"FAIL: {review} :: {label} :: {problem}")
                continue
            if carrier.startswith("issue:"):
                if registry_states is None and owner_states is None:
                    errors.append(
                        f"FAIL: {review} :: {label} :: carrier {carrier} cannot be resolved: "
                        "no retained registry or owners supplement supplied"
                    )
                    continue
                number = int(carrier.split(":", 1)[1])
                state, source = resolve_carrier_state(number, registry_states, owner_states)
                if state is None:
                    errors.append(
                        f"FAIL: {review} :: {label} :: carrier {carrier} is absent from "
                        f"the registry and owners supplement"
                    )
                elif not issue_is_open(state):
                    errors.append(
                        f"FAIL: {review} :: {label} :: carrier {carrier} is {state} in "
                        f"the {source}, not OPEN"
                    )

    for line in errors:
        print(line, file=sys.stderr)
    if errors:
        print(
            f"closure open items: {len(errors)} failure(s) across "
            f"{len(rows)} seeded reviews",
            file=sys.stderr,
        )
        return 1

    if explicit_seed:
        print(f"{len(rows)} seeded reviews, {item_count} items, 0 unclassified")
    else:
        print(
            f"closure open items: {item_count} items carried across {len(rows)} reviews"
        )
    return 0


def issue_qualifications(issues: list[dict], review_id: str) -> list[tuple[int, int]]:
    """The issues whose body names `review_id`, best first.

    A reference row is the issue's declared input when its Kind is `Document`; a `Doc` or `Live`
    row is a citation.  An OPEN issue (#3042) is preferred over a CLOSED one whatever its rank or
    number; then the declared input, then the lowest issue number, so the choice is deterministic
    and reproducible.  `state` is read case-insensitively from the issue entry; `MERGED` counts as
    closed.
    """
    qualified: list[tuple[bool, int, int]] = []
    for issue in issues:
        body = issue.get("body") or ""
        if review_id not in body:
            continue
        kinds = set()
        for line in body.splitlines():
            if review_id in line and "|" in line:
                cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
                if cells:
                    kinds.add(cells[0])
        rank = 2 if "Document" in kinds else 1 if "Doc" in kinds else 0
        qualified.append(
            (issue_is_open(issue.get("state")), rank, int(issue["number"]))
        )
    qualified.sort(key=lambda triple: (not triple[0], -triple[1], triple[2]))
    return [(rank, number) for _, rank, number in qualified]


def committed_carriers(
    ledger_path: str | None,
) -> dict[tuple[str, ...], tuple[str, list[dict]]]:
    """The committed ledger's rows keyed by their normalised item texts, in order.

    A re-staged review is published under a new output id that appears in no issue body, but its
    items are text-identical, in order and content, to the row that already carries the original
    generation; that row's carriers can be reused per item.  A missing ledger is no fallback; a
    ledger that cannot be read is an error, never a silently empty map.
    """
    if not ledger_path or not os.path.exists(ledger_path):
        return {}
    seed = load_seed(ledger_path)
    carriers: dict[tuple[str, ...], tuple[str, list[dict]]] = {}
    for row in seed["reviews"]:
        if not isinstance(row, dict) or not isinstance(row.get("review"), str):
            continue
        seeded = row.get("items")
        if not isinstance(seeded, list):
            continue
        entries = [entry for entry in seeded if isinstance(entry, dict)]
        if len(entries) != len(seeded):
            continue
        texts: list[str] = []
        usable = True
        for entry in entries:
            text = entry.get("text")
            if not isinstance(text, str):
                usable = False
                break
            texts.append(normalise(text))
        if usable:
            carriers.setdefault(tuple(texts), (row["review"], entries))
    return carriers


def committed_review_carriers(
    ledger_path: str | None,
) -> dict[str, dict[str, dict]]:
    """The committed ledger's carrier rows by review id, then by normalised item text.

    A review whose published item list changed length or wording still reuses the recorded
    carrier for an item whose text is unchanged (or whose wording was re-wrapped) when the row
    carries the same review id.
    """
    if not ledger_path or not os.path.exists(ledger_path):
        return {}
    seed = load_seed(ledger_path)
    carriers: dict[str, dict[str, dict]] = {}
    for row in seed["reviews"]:
        if not isinstance(row, dict) or not isinstance(row.get("review"), str):
            continue
        seeded = row.get("items")
        if not isinstance(seeded, list):
            continue
        by_text: dict[str, dict] = {}
        for entry in seeded:
            if not isinstance(entry, dict) or not isinstance(entry.get("text"), str):
                continue
            by_text.setdefault(normalise(entry["text"]).strip().lower(), entry)
        if by_text:
            carriers[row["review"]] = by_text
    return carriers


def build_seed(
    outputs_dir: str,
    issues_path: str | None,
    ledger_path: str | None = DEFAULT_SEED,
    registry_states: dict[int, object] | None = None,
    owner_states: dict[int, object] | None = None,
) -> tuple[dict, list[str]]:
    reviews = load_reviews(outputs_dir)
    issues: list[dict] = []
    if issues_path:
        with open(issues_path, encoding="utf-8") as handle:
            issues = json.load(handle)
        if not isinstance(issues, list):
            raise ValueError(f"{issues_path}: expected a JSON list of issues")
    committed = committed_carriers(ledger_path)
    committed_by_review = committed_review_carriers(ledger_path)
    snapshot_states: dict[int, object] = {}
    for issue in issues:
        if not isinstance(issue, dict) or "number" not in issue:
            continue
        try:
            snapshot_states[int(issue["number"])] = issue.get("state")
        except (TypeError, ValueError):
            continue
    have_resolver = registry_states is not None or owner_states is not None

    def state_of(number: int) -> object:
        if have_resolver:
            state, _source = resolve_carrier_state(number, registry_states, owner_states)
            return state
        return snapshot_states.get(number)

    uncarried: list[str] = []
    rows: list[dict] = []
    for review in reviews:
        review_id = review["review"]
        qualified = issue_qualifications(issues, review_id)
        numbers = [number for _, number in qualified]
        open_numbers = [number for number in numbers if issue_is_open(state_of(number))]
        ranks = {number: rank for rank, number in qualified}
        citations_by_item = [
            [int(number) for number in re.findall(r"#(\d+)", text)]
            for text in review["items"]
        ]
        # A review whose id is in no issue body but whose whole item-text list matches a committed
        # row exactly is a re-staged generation: its non-citing items reuse that row's carriers,
        # per position; an item that cites an issue keeps its citation (the existing precedence).
        fallback = (
            committed.get(tuple(review["items"])) if not numbers else None
        )
        items: list[dict] = []
        committed_for_review = committed_by_review.get(review_id, {})
        for position, text in enumerate(review["items"]):
            citations = citations_by_item[position]
            committed_entry = committed_for_review.get(normalise(text).strip().lower())
            committed_historical = (
                committed_entry.get("carrier")
                if isinstance(committed_entry, dict)
                and str(committed_entry.get("carrier", "")).startswith("historical:")
                else None
            )
            if committed_historical:
                # A recorded delivered/historical disposition is not reopened by an issue body
                # that later starts naming the review: the committed record is the evidence.
                carrier = committed_historical
                evidence = (
                    "the committed ledger row for this review carries this item; "
                    "historical disposition retained"
                )
            elif numbers:
                if not open_numbers:
                    chosen = next((n for n in citations if n in numbers), numbers[0])
                    uncarried.append(
                        f"UNCARRIED {review_id} :: {text} :: selected carrier issue "
                        f"#{chosen} is not OPEN (state {state_of(chosen)!r})"
                    )
                    continue
                chosen = next((n for n in citations if n in open_numbers), open_numbers[0])
                if chosen in citations:
                    evidence = f"the item text cites issue #{chosen}"
                else:
                    rank = ranks[chosen]
                    kind = {2: "Document", 1: "Doc"}.get(rank, "table")
                    evidence = f"issue #{chosen}'s {kind} References name {review_id}"
                carrier = f"issue:{chosen}"
            elif citations and any(issue_is_open(state_of(n)) for n in citations):
                # An item text that cites a closed issue falls through to the review's
                # explicit historical disposition (when it has one) instead of refusing.
                chosen = next(n for n in citations if issue_is_open(state_of(n)))
                carrier = f"issue:{chosen}"
                evidence = f"the item text cites issue #{chosen}"
            elif review_id in HISTORICAL:
                reason = HISTORICAL[review_id]
                carrier = f"historical:{reason}"
                evidence = "the review text records no actionable carrier"
            elif fallback is not None:
                source_review, source_entries = fallback
                carrier = source_entries[position].get("carrier")
                source_evidence = source_entries[position].get("evidence", "")
                problem = carrier_error(carrier)
                if problem:
                    # A committed row's bad carrier is never laundered into a fresh ledger.
                    uncarried.append(
                        f"UNCARRIED {review_id} :: {text} :: committed carrier is "
                        f"unusable: {problem}"
                    )
                    continue
                if carrier.startswith("issue:"):
                    number = int(carrier.split(":", 1)[1])
                    if not issue_is_open(state_of(number)):
                        uncarried.append(
                            f"UNCARRIED {review_id} :: {text} :: selected carrier issue "
                            f"#{number} is not OPEN (state {state_of(number)!r})"
                        )
                        continue
                evidence = (
                    f"the review's item texts match committed ledger row {source_review}; "
                    f"carrier reused ({source_evidence})"
                )
            elif review_id in committed_by_review and (
                normalise(text).strip().lower() in committed_by_review[review_id]
            ):
                entry = committed_by_review[review_id][normalise(text).strip().lower()]
                carrier = entry.get("carrier")
                source_evidence = entry.get("evidence", "")
                problem = carrier_error(carrier)
                if problem:
                    uncarried.append(
                        f"UNCARRIED {review_id} :: {text} :: committed carrier is "
                        f"unusable: {problem}"
                    )
                    continue
                if carrier.startswith("issue:"):
                    number = int(carrier.split(":", 1)[1])
                    if not issue_is_open(state_of(number)):
                        uncarried.append(
                            f"UNCARRIED {review_id} :: {text} :: selected carrier issue "
                            f"#{number} is not OPEN (state {state_of(number)!r})"
                        )
                        continue
                evidence = (
                    f"the committed ledger row for {review_id} carries this item; "
                    f"carrier reused ({source_evidence})"
                )
            else:
                uncarried.append(f"UNCARRIED {review_id} :: {text}")
                continue
            items.append({"text": text, "carrier": carrier, "evidence": evidence})
        rows.append(
            {
                "review": review_id,
                "title": review["title"],
                "items": items,
            }
        )
    seed = {
        "schema": SCHEMA,
        "generated_from": (
            "the published closure-review outputs in docs/design/docs; carriers from the "
            "package-A issue References, each review's own text, and a committed row's carriers "
            "where a re-staged review's item texts match it exactly (2026-12-13)"
        ),
        "reviews": rows,
    }
    return seed, uncarried


def seed_out(
    path: str,
    outputs_dir: str,
    issues_path: str | None,
    registry_path: str | None = None,
    owners_path: str | None = None,
) -> int:
    if not os.path.isdir(outputs_dir):
        print(f"FAIL: no design pack at {outputs_dir}", file=sys.stderr)
        return 2
    registry_states: dict[int, object] | None = None
    if registry_path is not None:
        try:
            registry_states = load_registry_states(registry_path)
        except (OSError, ValueError) as exc:
            print(f"FAIL: issue registry unreadable: {exc}", file=sys.stderr)
            return 2
    owner_states: dict[int, object] | None = None
    if owners_path is not None:
        try:
            owner_states = load_registry_states(owners_path)
        except (OSError, ValueError) as exc:
            print(f"FAIL: owners supplement unreadable: {exc}", file=sys.stderr)
            return 2
    try:
        seed, uncarried = build_seed(
            outputs_dir,
            issues_path,
            registry_states=registry_states,
            owner_states=owner_states,
        )
    except (OSError, ValueError) as exc:
        print(f"FAIL: cannot build the ledger: {exc}", file=sys.stderr)
        return 2
    if uncarried:
        for line in uncarried:
            print(line, file=sys.stderr)
        print(
            f"FAIL: {len(uncarried)} open item(s) have no evidence-backed carrier; "
            "nothing was written",
            file=sys.stderr,
        )
        return 1
    if registry_states is not None or owner_states is not None:
        invalid: list[str] = []
        for row in seed["reviews"]:
            for entry in row["items"]:
                carrier = entry.get("carrier", "")
                if not carrier.startswith("issue:"):
                    continue
                number = int(carrier.split(":", 1)[1])
                state, source = resolve_carrier_state(
                    number, registry_states, owner_states
                )
                label = normalise(entry.get("text", ""))
                if state is None:
                    invalid.append(
                        f"FAIL: {row['review']} :: {label} :: carrier {carrier} is "
                        f"absent from the registry and owners supplement"
                    )
                elif not issue_is_open(state):
                    invalid.append(
                        f"FAIL: {row['review']} :: {label} :: carrier {carrier} is "
                        f"{state} in the {source}, not OPEN"
                    )
        if invalid:
            for line in invalid:
                print(line, file=sys.stderr)
            print(
                f"FAIL: {len(invalid)} selected issue carrier(s) are not OPEN; "
                "nothing was written",
                file=sys.stderr,
            )
            return 1
    with open(path, "w", encoding="utf-8") as handle:
        json.dump(seed, handle, indent=2, ensure_ascii=False)
        handle.write("\n")
    items = sum(len(row["items"]) for row in seed["reviews"])
    print(f"wrote {path}: {len(seed['reviews'])} reviews, {items} items")
    return 0


def self_test() -> int:
    """Fixtures for the closed set: the same cases `closure_reviews.sh` and the close gate hold."""
    closed = [
        "",
        "None.",
        "none",
        "No open items.",
        "no open items.",
        "NONE.",
        "<p>None.</p>",
        "<p>&nbsp;No open items.&nbsp;</p>",
        "<ul><li>None.</li></ul>",
        "<p>None. The open items recorded at the decision were closed by the later receipts; no open item remains.</p>",
        "<p>None.</p><p>No open items are recorded against the S05 closure: all gates pass.</p>",
        "<p>None owned by T3. The B3 benefit profile waits on T6's approved baseline.</p>",
    ]
    open_texts = [
        "<ol><li>the sandbox proof has no receipt</li></ol>",
        "<ol><li>the seed row is stale</li></ol>",
        "<p>The release receipt is absent.</p>",
        "<p>None.</p><p>1. one leftover</p>",
        "<p>What remains, with an owner and a next step; <code>none</code> when nothing does.</p>",
    ]
    failures: list[str] = []
    for body in closed:
        items = extract_items(body)
        if items:
            failures.append(f"closed set {body!r} yielded {items!r}")
    for body in open_texts:
        if not extract_items(body):
            failures.append(f"open text {body!r} yielded no item")
    if [item.lower() for item in extract_items(
        "<ol><li>Alpha item</li><li>alpha ITEM</li><li>Beta item</li></ol>"
    )] != ["alpha item", "beta item"]:
        failures.append("items were not deduplicated case-insensitively within a section")
    page = (
        '<main class="doc-body"><h1>Review</h1><h2>Open items</h2><p>None.</p></main>'
        "<footer><p>Rendered from source at build time.</p></footer>"
    )
    body = extract_section(page, "Open items")
    if body is None or extract_items(body):
        failures.append("the closed set before </main> leaked the footer as an item")

    # RESEED.2: a re-staged review (a page id in no issue body) reuses a committed row's carriers
    # when its whole item-text list matches exactly; a text-different item still refuses.
    with tempfile.TemporaryDirectory() as tmp:
        outputs = os.path.join(tmp, "pack")
        os.makedirs(outputs)

        def write_review(review_id: str, items_html: str) -> None:
            with open(
                os.path.join(outputs, f"output-{review_id}.html"), "w", encoding="utf-8"
            ) as handle:
                handle.write(
                    '<!doctype html><html><body><main class="doc-body" '
                    'data-provenance-kind="closure-review"><h1>Closure Review</h1>'
                    f"<h2>Open items</h2>{items_html}</main></body></html>"
                )

        write_review("restaged", "<ol><li>alpha</li><li>beta</li></ol>")
        write_review("clean", "<p>None.</p>")
        ledger_path = os.path.join(tmp, "committed.json")
        with open(ledger_path, "w", encoding="utf-8") as handle:
            json.dump(
                {
                    "reviews": [
                        {
                            "review": "output-original",
                            "items": [
                                {"text": "alpha", "carrier": "issue:11", "evidence": "e"},
                                {"text": "beta", "carrier": "decision:D-1", "evidence": "e"},
                            ],
                        }
                    ]
                },
                handle,
            )
        issues_path = os.path.join(tmp, "issues.json")
        with open(issues_path, "w", encoding="utf-8") as handle:
            json.dump([{"number": 11, "state": "OPEN"}], handle)
        seeded, uncarried = build_seed(outputs, issues_path, ledger_path)
        restaged = next(
            (row for row in seeded["reviews"] if row["review"] == "output-restaged"), None
        )
        if uncarried or restaged is None:
            failures.append(
                f"a text-identical re-staged review was not carried: {uncarried!r}"
            )
        elif [item["carrier"] for item in restaged["items"]] != ["issue:11", "decision:D-1"]:
            failures.append(
                "the re-staged review did not reuse the committed carriers: "
                f"{restaged['items']!r}"
            )
        clean = next(
            (row for row in seeded["reviews"] if row["review"] == "output-clean"), None
        )
        if clean is None or clean["items"] != []:
            failures.append(
                f"a None. review was not included with an empty item list: {clean!r}"
            )

        write_review("restaged-different", "<ol><li>alpha</li><li>beta changed</li></ol>")
        _, uncarried_different = build_seed(outputs, issues_path, ledger_path)
        if not any(
            line.startswith("UNCARRIED output-restaged-different")
            for line in uncarried_different
        ):
            failures.append(
                "a text-different item was not refused: " + repr(uncarried_different)
            )

    # OWNER.1-3 (#3042): an OPEN qualified issue beats a lower-numbered CLOSED/MERGED carrier;
    # --seed-out refuses an item whose selected carrier is not OPEN; --check refuses a CLOSED or
    # absent issue carrier in the registry, naming the review, item and carrier.
    with tempfile.TemporaryDirectory() as tmp:
        outputs = os.path.join(tmp, "owner-pack")
        os.makedirs(outputs)
        with open(
            os.path.join(outputs, "output-owner.html"), "w", encoding="utf-8"
        ) as handle:
            handle.write(
                '<!doctype html><html><body><main class="doc-body" '
                'data-provenance-kind="closure-review"><h1>Closure Review</h1>'
                "<h2>Open items</h2><ol><li>omega item</li></ol></main></body></html>"
            )
        ref = "| Document | output-owner | main@abc |"
        issues_path = os.path.join(tmp, "owner-issues.json")
        with open(issues_path, "w", encoding="utf-8") as handle:
            json.dump(
                [
                    {"number": 10, "state": "CLOSED", "body": ref},
                    {"number": 5, "state": "MERGED", "body": ref},
                    {"number": 20, "state": "open", "body": ref},
                ],
                handle,
            )
        seeded, uncarried = build_seed(outputs, issues_path, None)
        owner = next(
            (row for row in seeded["reviews"] if row["review"] == "output-owner"), None
        )
        if uncarried or owner is None:
            failures.append(
                f"OWNER.1 an OPEN qualified carrier was not selected: {uncarried!r}"
            )
        elif [item["carrier"] for item in owner["items"]] != ["issue:20"]:
            failures.append(
                "OWNER.1 an OPEN qualified issue did not beat the lower-numbered "
                f"CLOSED/MERGED carriers: {owner['items']!r}"
            )

        closed_issues = os.path.join(tmp, "closed-issues.json")
        with open(closed_issues, "w", encoding="utf-8") as handle:
            json.dump(
                [
                    {"number": 10, "state": "CLOSED", "body": ref},
                    {"number": 5, "state": "MERGED", "body": ref},
                ],
                handle,
            )
        _, closed_uncarried = build_seed(outputs, closed_issues, None)
        if not any(
            line.startswith("UNCARRIED output-owner") and "not OPEN" in line
            for line in closed_uncarried
        ):
            failures.append(
                "OWNER.2 a CLOSED carrier was not refused by --seed-out: "
                + repr(closed_uncarried)
            )

        ledger_path = os.path.join(tmp, "owner-ledger.json")
        with open(ledger_path, "w", encoding="utf-8") as handle:
            json.dump(
                {
                    "reviews": [
                        {
                            "review": "output-owner",
                            "items": [
                                {
                                    "text": "omega item",
                                    "carrier": "issue:20",
                                    "evidence": "e",
                                }
                            ],
                        }
                    ]
                },
                handle,
            )
        registry_path = os.path.join(tmp, "owner-registry.json")
        with open(registry_path, "w", encoding="utf-8") as handle:
            json.dump({"issues": [{"number": 20, "state": "CLOSED"}]}, handle)
        stderr = io.StringIO()
        with contextlib.redirect_stderr(stderr):
            code = check(ledger_path, None, False, registry_path)
        message = stderr.getvalue()
        if code != 1 or not all(
            needle in message for needle in ("output-owner", "omega item", "issue:20")
        ):
            failures.append(
                "OWNER.2 --check did not refuse a CLOSED registry carrier naming "
                f"review, item and carrier: code={code} message={message!r}"
            )

        with open(registry_path, "w", encoding="utf-8") as handle:
            json.dump({"issues": []}, handle)
        stderr = io.StringIO()
        with contextlib.redirect_stderr(stderr):
            code = check(ledger_path, None, False, registry_path)
        message = stderr.getvalue()
        if code != 1 or not all(
            needle in message for needle in ("output-owner", "omega item", "absent")
        ):
            failures.append(
                "OWNER.3 --check did not refuse an absent registry carrier naming "
                f"review, item and carrier: code={code} message={message!r}"
            )

        # OWNER.4 (#3042 adjustment): the offline owners supplement carries open owner units
        # created after the registry snapshot; the registry still wins where both name a number.
        owners_path = os.path.join(tmp, "closure-open-owners.json")
        with open(owners_path, "w", encoding="utf-8") as handle:
            json.dump({"issues": [{"number": 20, "state": "OPEN"}]}, handle)
        stderr = io.StringIO()
        with contextlib.redirect_stderr(stderr):
            code = check(ledger_path, None, False, registry_path, owners_path)
        message = stderr.getvalue()
        if code != 0:
            failures.append(
                "OWNER.4 --check refused a carrier OPEN in the owners supplement: "
                f"code={code} message={message!r}"
            )

        with open(registry_path, "w", encoding="utf-8") as handle:
            json.dump({"issues": [{"number": 20, "state": "CLOSED"}]}, handle)
        stderr = io.StringIO()
        with contextlib.redirect_stderr(stderr):
            code = check(ledger_path, None, False, registry_path, owners_path)
        message = stderr.getvalue()
        if code != 1 or not all(
            needle in message for needle in ("output-owner", "omega item", "registry")
        ):
            failures.append(
                "OWNER.4 the registry did not win over the owners supplement for a "
                f"CLOSED carrier: code={code} message={message!r}"
            )

        # The resolver order is the same when building a seed: registry first, then supplement.
        resolver_issues = os.path.join(tmp, "resolver-issues.json")
        with open(resolver_issues, "w", encoding="utf-8") as handle:
            json.dump(
                [
                    {"number": 10, "state": "OPEN", "body": ref},
                    {"number": 20, "state": "CLOSED", "body": ref},
                ],
                handle,
            )
        seeded_resolved, resolution_uncarried = build_seed(
            outputs,
            resolver_issues,
            None,
            registry_states={10: "CLOSED"},
            owner_states={20: "OPEN"},
        )
        resolved_owner = next(
            (row for row in seeded_resolved["reviews"] if row["review"] == "output-owner"),
            None,
        )
        if resolution_uncarried or resolved_owner is None:
            failures.append(
                "OWNER.4 build_seed refused the registry/supplement resolved carrier: "
                f"{resolution_uncarried!r}"
            )
        elif [item["carrier"] for item in resolved_owner["items"]] != ["issue:20"]:
            failures.append(
                "OWNER.4 build_seed did not resolve registry first then the owners "
                f"supplement: {resolved_owner['items']!r}"
            )

    for failure in failures:
        print(f"FAIL: self-test — {failure}", file=sys.stderr)
    if failures:
        return 1
    print(
        "ok: closure-open-items self-test — None. is zero items; a numbered item is one; "
        "a re-staged review reuses its committed carriers; an OPEN qualified carrier "
        "beats a CLOSED one; a CLOSED or absent carrier is refused; the registry wins "
        "over the owners supplement"
    )
    return 0


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="check the carrier ledger")
    parser.add_argument(
        "--self-test",
        action="store_true",
        help="run the closed-set fixtures (None. is zero items, a numbered item is one)",
    )
    parser.add_argument("--seed", help=f"the ledger to check (default {DEFAULT_SEED})")
    parser.add_argument(
        "--outputs",
        default=None,
        help=f"the built design pack (default {DEFAULT_OUTPUTS}; a missing pack is a named SKIP)",
    )
    parser.add_argument("--seed-out", help="write the ledger from the published outputs")
    parser.add_argument(
        "--issues",
        help="a JSON list of {number, body, state} for the issues that carry reviews "
        "(--seed-out)",
    )
    parser.add_argument(
        "--registry",
        default=None,
        help=(
            "a retained issue registry (default docs/design/data/programme.json embedded "
            "issue_registry when present); every issue:<n> carrier resolves here first and "
            "must be OPEN"
        ),
    )
    parser.add_argument(
        "--owners",
        default=None,
        help=(
            "the offline owners supplement (default docs/evidence/closure-open-owners.json when "
            "present) consulted after --registry for open owner units newer than the registry"
        ),
    )
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()

    if not args.check and not args.seed_out:
        parser.error("one of --check or --seed-out is required")

    outputs_dir = args.outputs if args.outputs is not None else DEFAULT_OUTPUTS

    def configured(explicit: str | None, default: str) -> str | None:
        if explicit is not None:
            return explicit or None
        return default if os.path.exists(default) else None

    if args.seed_out:
        if not os.path.isdir(outputs_dir):
            print(f"FAIL: no design pack at {outputs_dir}", file=sys.stderr)
            return 2
        return seed_out(
            args.seed_out,
            outputs_dir,
            args.issues,
            configured(args.registry, DEFAULT_REGISTRY),
            configured(args.owners, DEFAULT_OWNERS),
        )

    seed_path = args.seed or DEFAULT_SEED
    return check(
        seed_path,
        outputs_dir,
        explicit_seed=args.seed is not None,
        registry_path=configured(args.registry, DEFAULT_REGISTRY),
        owners_path=configured(args.owners, DEFAULT_OWNERS),
    )


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
