#!/usr/bin/env python3
"""closure-open-items.py — every closure review's open item resolves to a carrier.

A closure review records what the closure could not claim. Those items must not disappear
with the project: each one is carried by a tracked issue (`issue #N`, open or closed), a
recorded decision (`decision <id>` — the published review whose Decision section disposes of
the item, or an explicit decision it cites), or an explicit historical disposition
(`historical <reason>` — a limitation of the historical record or a deliberate boundary).

The check reads the published closure-review outputs (`docs/design/docs/output-*.html`,
provenance kind `closure-review`, materialised from the design pack by
`scripts/ci/fetch-design-pack.sh`) and the committed ledger
(`docs/evidence/closure-open-items.json`). It refuses, naming the review id and the item:

  * an item with no carrier,
  * an item the ledger does not seed,
  * a seeded item whose text changed (the ledger is a disposition of *that* text),
  * a seeded item the corpus no longer carries.

Usage:
  python3 scripts/closure-open-items.py --check
  python3 scripts/closure-open-items.py --check --seed docs/evidence/closure-open-items.json
  python3 scripts/closure-open-items.py --write --seed docs/evidence/closure-open-items.json

`--write` regenerates the ledger from the corpus with the deterministic classifier below;
the ledger is generated, never hand-edited. Exit codes: 0 every item carried; 1 refused;
2 the corpus or the ledger is absent (the remedy is named).
"""

from __future__ import annotations

import argparse
import hashlib
import html as html_lib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_CORPUS = ROOT / "docs" / "design" / "docs"
DEFAULT_SEED = ROOT / "docs" / "evidence" / "closure-open-items.json"
SCHEMA = "closure-open-items/v1"
KINDS = ("issue", "decision", "historical")

# --- carriers ---------------------------------------------------------------------------

ISSUE_RE = re.compile(r"#(\d+)")
# An explicit recorded decision: "decision Q1", D61/D62 (SPEC_V2), D-S4-3, an owner ruling,
# an owner direction, the programme approver, or a standing delegation.
DECISION_EXPLICIT_RE = re.compile(
    r"\bdecision\s*\(?([A-Za-z0-9][\w.:-]*)\)?"
    r"|\b(D-[A-Z0-9]+-\d+)\b"
    r"|\bD\d{1,2}\b"
    r"|standing delegation"
    r"|owner ruling \d{4}-\d{2}-\d{2}"
    r"|owner direction \d{4}-\d{2}-\d{2}"
    r"|by the (?:programme )?approver"
)
# The review's Decision section carries the open items: the section names them as open,
# carried, held, owned, registered, or to be disposed. A review whose decision does not
# speak to its open items carries nothing.
DECISION_CARRY_RE = re.compile(
    r"open items?"
    r"|carried|carries|carry"
    r"|remain(?:s)? open|remain with|remain a|remain fixtures"
    r"|dispos(?:e|ed|al)"
    r"|\bgaps?\b"
    r"|owned by|owner"
    r"|registered|recorded"
    r"|scope"
    r"|authoris"
    r"|conditional"
    r"|not claimed",
    re.IGNORECASE,
)
# An explicit historical disposition: a limitation of the historical record, a concluded
# event, or a deliberate boundary. "Unbuilt"/"no test" alone is open work, not history.
HISTORICAL_RE = re.compile(
    r"not recoverable"
    r"|retrospective"
    r"|superseded|rejected"
    r"|\bstale\b"
    r"|no earlier closure record"
    r"|not claimed|Neither is claimed|no improvement is claimed|does not claim|does not assert"
    r"|not asserted|not exercised|not re-run|not re-verified|not re-scoped"
    r"|not counted|not measured"
    r"|no recorded (?:run )?receipt|no recorded measurement|receipt is absent"
    r"|absent, not merely unrecorded"
    r"|does not exist|did not exist|never existed|document existed"
    r"|by design"
    r"|not part of|not evidence for|is not evidence|never in .{0,30}scope"
    r"|outside .{0,30}scope|not a .{0,20}gap|belong to the tool platform"
    r"|closed by|answered by|now derives zero"
    r"|recorded rather than|was retired|is retired"
    r"|has no ## Gate|does not test|property holds"
    r"|unavailable until|never zero|not a stored roll-up|is an API parameter"
    r"|not in the tree|not reproduced|not final",
    re.IGNORECASE,
)
# Negative dispositions ("None owned by T3", "No open delivery item") are historical.
NEGATIVE_RE = re.compile(
    r"(?:^|[.!?]\s+)(?:None owned|None in|No open (?:delivery|P0|item))"
)
# An item that names its owner/next step is disposed by the review's recorded decision.
OWNER_RE = re.compile(
    r"owner\s*:|owned by|is owned|\bowns\b|next step\s*:"
    r"|carried by|carried on|\bcarries\b"
    r"|reconciled by|belongs? to|remain[s]? with"
    r"|is .{0,40}?(?:unit|mechanism|scope|act|chain)s?\b"
    r"|registered as|recorded as [A-Z0-9][A-Z0-9-]+|remains registered"
    r"|\bT\d+ (?:adds|owns|carries)\b"
    r"|\|\s*[A-Za-z][\w -]+\s*\|"  # a table row with an Owner column
    r"|\b[ST]\d{2}[a-z]?-[RI]\d+\b"  # a rework-register risk/issue code
    r"|\bv1-[a-z0-9-]+-[a-z0-9-]+\b",  # a v1 rework package code
    re.IGNORECASE,
)

# A carrier the corpus cannot derive: the tracked issue the programme opened for the one item
# the classifier correctly refused (conveyor#2088's own review; the item is conveyor#2150).
# Keyed by review id and seeded item hash, so `--write` still reproduces the ledger exactly.
CARRIER_OVERRIDES = {
    ("01a1ff47-7d5c-7431-9a56-63b73c739d92", "8e98c206c0d40cd0"): {
        "kind": "issue",
        "ref": "#2150",
        "basis": "the tracked issue opened for this residual",
    },
}

# --- html -------------------------------------------------------------------------------

TAG_RE = re.compile(r"<[^>]+>", re.S)
H1_RE = re.compile(r"<h1[^>]*>(.*?)</h1>", re.S)
LI_RE = re.compile(r"<li[^>]*>(.*?)</li>", re.S)
TR_RE = re.compile(r"<tr>(.*?)</tr>", re.S)
CELL_RE = re.compile(r"<t[dh][^>]*>(.*?)</t[dh]>", re.S)
P_RE = re.compile(r"<p[^>]*>(.*?)</p>", re.S)
OUTPUT_RE = re.compile(r"output-([0-9a-f-]{36})\.html$")


def norm(fragment: str) -> str:
    return re.sub(r"\s+", " ", html_lib.unescape(TAG_RE.sub(" ", fragment))).strip()


def section(page: str, name: str) -> str | None:
    pattern = re.compile(
        r"<h2[^>]*>\s*" + name.replace(" ", r"\s+") + r"\s*</h2>"
        r"(.*?)(?=<h2[^>]*>|<p class=\"output-feedback\"|</main>)",
        re.S,
    )
    match = pattern.search(page)
    return match.group(1) if match else None


def parse_review(path: Path) -> dict | None:
    page = path.read_text(encoding="utf-8")
    if 'data-provenance-kind="closure-review"' not in page:
        return None
    rid = OUTPUT_RE.search(path.name)
    if not rid:
        raise SystemExit(f"closure-open-items: cannot read a review id from {path}")
    title_match = H1_RE.search(page)
    title = norm(title_match.group(1)) if title_match else ""
    items: list[str] = []
    open_section = section(page, "Open items")
    if open_section is not None:
        listed = LI_RE.findall(open_section)
        if listed:
            items = [norm(li) for li in listed]
        else:
            rows = TR_RE.findall(open_section)
            if rows:
                for row in rows:
                    cells = [norm(c) for c in CELL_RE.findall(row)]
                    if cells and cells[0].lower() != "item":
                        items.append(" | ".join(cells))
            else:
                items = [norm(p) for p in P_RE.findall(open_section) if norm(p)]
    decision = section(page, "Decision")
    return {
        "id": rid.group(1),
        "title": title,
        "decision": norm(decision) if decision is not None else "",
        "items": [item for item in items if item],
    }


def corpus(corpus_dir: Path) -> list[dict]:
    files = sorted(corpus_dir.glob("output-*.html"))
    reviews = [r for r in (parse_review(f) for f in files) if r is not None]
    return sorted(reviews, key=lambda r: r["id"])


def item_hash(text: str) -> str:
    return hashlib.sha256(text.encode("utf-8")).hexdigest()[:16]


# --- classifier -------------------------------------------------------------------------


def classify(review: dict, item: str) -> dict | None:
    """Resolve one item to a carrier, or None when it genuinely has none."""
    override = CARRIER_OVERRIDES.get((review["id"], item_hash(item)))
    if override is not None:
        return dict(override)
    issues = ISSUE_RE.findall(item)
    if issues:
        return {
            "kind": "issue",
            "ref": ", ".join(f"#{n}" for n in issues),
            "basis": "the item cites the tracked issue",
        }
    explicit = DECISION_EXPLICIT_RE.search(item)
    if explicit:
        return {
            "kind": "decision",
            "ref": explicit.group(0).strip(),
            "basis": "the item cites a recorded decision",
        }
    negative = NEGATIVE_RE.search(item)
    if negative:
        return {
            "kind": "historical",
            "ref": re.sub(r"^[.!?]\s*", "", negative.group(0)).strip(),
            "basis": "the item records a negative disposition (no such item)",
        }
    # An item that names its owner/next step is disposed by the review's recorded decision,
    # which is the published document carrying it.
    if review["decision"] and OWNER_RE.search(item):
        return {
            "kind": "decision",
            "ref": review["id"],
            "basis": "the review's Decision section carries the item; the item names its owner",
        }
    historical = HISTORICAL_RE.search(item)
    if historical:
        return {
            "kind": "historical",
            "ref": historical.group(0).strip(),
            "basis": "the item records a historical limitation or deliberate boundary",
        }
    if review["decision"] and DECISION_CARRY_RE.search(review["decision"]):
        return {
            "kind": "decision",
            "ref": review["id"],
            "basis": "the review's recorded decision carries its open items",
        }
    return None


def build_ledger(reviews: list[dict]) -> dict:
    rows = []
    for review in reviews:
        if not review["items"]:
            continue
        rows.append(
            {
                "id": review["id"],
                "title": review["title"],
                "decision": bool(review["decision"]),
                "items": [
                    {
                        "sha256": item_hash(item),
                        "text": item,
                        "carrier": classify(review, item),
                    }
                    for item in review["items"]
                ],
            }
        )
    return {
        "schema": SCHEMA,
        "corpus": "docs/design/docs/output-*.html provenance-kind=closure-review",
        "reviews": rows,
    }


# --- check ------------------------------------------------------------------------------


def load_ledger(path: Path) -> dict:
    try:
        ledger = json.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        raise SystemExit(
            f"closure-open-items: no ledger at {path} — generate it with "
            f"`python3 scripts/closure-open-items.py --write --seed {path}`"
        )
    if ledger.get("schema") != SCHEMA:
        raise SystemExit(f"closure-open-items: {path} is not a {SCHEMA} ledger")
    return ledger


def check(reviews: list[dict], ledger: dict) -> int:
    seeded = {row["id"]: row for row in ledger.get("reviews", [])}
    live = {review["id"]: review for review in reviews}
    refusals: list[str] = []
    items = 0
    unclassified = 0
    carried = 0

    for rid, review in live.items():
        if not review["items"]:
            continue
        row = seeded.get(rid)
        if row is None:
            refusals.append(
                f"REFUSED {rid} ({review['title']}): review has open items but no ledger row"
            )
            unclassified += len(review["items"])
            items += len(review["items"])
            continue
        entries = {entry["sha256"]: entry for entry in row.get("items", [])}
        for item in review["items"]:
            items += 1
            h = item_hash(item)
            entry = entries.get(h)
            if entry is None:
                refusals.append(
                    f"REFUSED {rid} ({review['title']}): open item is not seeded: {item}"
                )
                unclassified += 1
                continue
            carrier = entry.get("carrier")
            kind = (carrier or {}).get("kind")
            ref = (carrier or {}).get("ref", "")
            if kind not in KINDS or not ref:
                refusals.append(
                    f"REFUSED {rid} ({review['title']}): open item has no carrier "
                    f"(issue #N, decision <id>, historical <reason>): {item}"
                )
                unclassified += 1
                continue
            if kind == "issue" and not ISSUE_RE.search(ref):
                refusals.append(
                    f"REFUSED {rid} ({review['title']}): issue carrier {ref!r} is not #N: {item}"
                )
                unclassified += 1
                continue
            if kind == "decision" and ref == rid and not review["decision"]:
                refusals.append(
                    f"REFUSED {rid} ({review['title']}): the cited decision is the review, "
                    f"but the review has no Decision section: {item}"
                )
                unclassified += 1
                continue
            carried += 1
        stale = [entry for h, entry in entries.items() if h not in {item_hash(i) for i in review["items"]}]
        for entry in stale:
            refusals.append(
                f"REFUSED {rid} ({review['title']}): seeded item is no longer in the review: "
                f"{entry.get('text', '')}"
            )
            unclassified += 1

    for rid, row in seeded.items():
        if rid not in live and row.get("items"):
            refusals.append(
                f"REFUSED {rid} ({row.get('title', '')}): seeded review is absent from the corpus"
            )
            unclassified += len(row["items"])
            items += len(row["items"])

    if refusals:
        for line in refusals:
            print(line, file=sys.stderr)
        print(
            f"closure open items: {len(live)} reviews, {items} items, {unclassified} unclassified "
            f"({carried} carried)",
            file=sys.stderr,
        )
        return 1
    print(
        f"closure open items: {len(seeded)} seeded reviews, {items} items, "
        f"{carried} carried, 0 unclassified"
    )
    return 0


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true", help="refuse any uncarried open item")
    mode.add_argument("--write", action="store_true", help="regenerate the seeded ledger")
    parser.add_argument("--seed", type=Path, default=DEFAULT_SEED, help="the ledger path")
    parser.add_argument("--corpus", type=Path, default=DEFAULT_CORPUS, help="the published outputs")
    args = parser.parse_args(argv)

    if not list(args.corpus.glob("output-*.html")):
        print(
            f"closure-open-items: no published outputs in {args.corpus} — materialise the "
            "design pack with `bash scripts/ci/fetch-design-pack.sh`",
            file=sys.stderr,
        )
        return 2
    reviews = corpus(args.corpus)
    if not reviews:
        print(
            f"closure-open-items: no closure-review outputs in {args.corpus}",
            file=sys.stderr,
        )
        return 2

    if args.write:
        ledger = build_ledger(reviews)
        args.seed.parent.mkdir(parents=True, exist_ok=True)
        args.seed.write_text(json.dumps(ledger, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
        seeded = sum(1 for row in ledger["reviews"] if row["items"])
        items = sum(len(row["items"]) for row in ledger["reviews"])
        unclassified = sum(
            1 for row in ledger["reviews"] for entry in row["items"] if not entry["carrier"]
        )
        print(f"closure open items: wrote {seeded} reviews, {items} items, {unclassified} unclassified")
        return 1 if unclassified else 0

    return check(reviews, load_ledger(args.seed))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
