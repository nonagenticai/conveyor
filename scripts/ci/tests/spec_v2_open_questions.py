#!/usr/bin/env python3
"""The SPEC-V2 open-question and proposed-ADR gate (conveyor#2099, work package A #2113).

`docs/SPEC_V2.md` §15.2 carries the closure review's open questions and §15.1 the proposed
decisions D61–D63. A question that is silently still open, or a decision that still reads only
"proposed", is a stale status the programme keeps complying against. This check refuses both:

  * every question in §15.2 decided on 2026-12-10 by the owner marks its disposition beside the
    question text, and every such decided question has a row in `docs/evidence/spec-v2-decisions.json`
    (`docs/evidence/spec-v2-decisions.json` is the ledger; a question in one and not the other is a
    mismatch and is refused, naming the question);
  * D61, D62 and D63 carry an accepted/deferred/rejected status in their §15.1 rows — not
    "proposed" as their only status — and that status agrees with the ledger.

Usage:
    python3 scripts/ci/tests/spec_v2_open_questions.py            # check the tree; run the fixtures
    python3 scripts/ci/tests/spec_v2_open_questions.py --no-self-test
    python3 scripts/ci/tests/spec_v2_open_questions.py --spec F --ledger F2   # a fixture; exit 1 on a red

Exit 0 when the tree complies and every fixture behaves; exit non-zero, naming the question or
decision, otherwise.
"""

from __future__ import annotations

import argparse
import copy
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SPEC = ROOT / "docs" / "SPEC_V2.md"
LEDGER = ROOT / "docs" / "evidence" / "spec-v2-decisions.json"

VALID_STATUSES = ("accepted", "deferred", "rejected")

# The questions this slice decides, with the part each belongs to (issue #2099).
REQUIRED_QUESTIONS = {
    "#6": ("P1", "the first job set"),
    "#14": ("P1", "the tenant-asset authoring first wave"),
    "#15": ("P1", "the w2v migration order"),
    "#16": ("P2", "programme shared-config keys"),
    "#18": ("P2", "the mlx-api consolidation"),
    "#20": ("P2", "the discovery :8807 build slice"),
    "#21": ("P3", "the runtime split with the agent platform"),
}
REQUIRED_DECISIONS = ("D61", "D62", "D63")

# @verify=SPEC.1 — the job/authoring questions #6, #14 and #15 each carry a recorded decision
# (the live run of `verify` over the real SPEC_V2 and ledger proves this, and is refused if one
# is absent).
# @verify=SPEC.3 — the platform questions #16, #18 and #20 each carry a recorded decision
# (same live proof).

# The disposition this slice writes beside a question, e.g.
#   **Decision (2026-12-10, owner): accepted** — resolved: ...
DECISION_SUBJECT = "2026-12-10"
DECISION_RE = re.compile(
    r"Decision \(" + re.escape(DECISION_SUBJECT) + r", owner\):\s*\*{0,2}(accepted|deferred|rejected)"
)

# A §15.1 ADR row's status parenthetical, e.g. "(accepted 2026-12-10; proposed 2026-11-11, ...)".
ROW_RE = re.compile(r"^\| \*\*(D6[123])\*\* \|")
ROW_STATUS_RE = re.compile(r"\((" + "|".join(VALID_STATUSES) + r")\s+\d{4}-\d{2}-\d{2}")

QUESTION_NUMBER_RE = re.compile(r"^(\d+)\.\s")


def _section(text: str, start: str, end: str) -> str:
    """The substring between `start` and the following `end`, or "" when absent."""
    if start not in text:
        return ""
    tail = text.split(start, 1)[1]
    return tail.split(end, 1)[0] if end in tail else tail


def parse_question_items(spec_text: str) -> dict[int, str]:
    """Map each §15.2 numbered question to its full text (its wrapped continuation lines)."""
    section = _section(spec_text, "### 15.2 Open questions at review", "\n## Appendix A")
    items: dict[int, list[str]] = {}
    current: int | None = None
    for line in section.splitlines():
        m = QUESTION_NUMBER_RE.match(line)
        if m:
            current = int(m.group(1))
            items[current] = [line]
        elif current is not None:
            items[current].append(line)
    return {n: "\n".join(lines) for n, lines in items.items()}


def parse_decided_questions(spec_text: str) -> dict[str, str]:
    """The questions the document decides this slice: {"#6": "accepted", ...}."""
    decided: dict[str, str] = {}
    for number, text in parse_question_items(spec_text).items():
        m = DECISION_RE.search(text)
        if m:
            decided[f"#{number}"] = m.group(1)
    return decided


def parse_decision_rows(spec_text: str) -> dict[str, str | None]:
    """The status each of D61–D63 reads in its §15.1 row; None when it carries no status."""
    rows: dict[str, str | None] = {}
    for line in spec_text.splitlines():
        m = ROW_RE.match(line)
        if not m:
            continue
        status = ROW_STATUS_RE.search(line)
        rows[m.group(1)] = status.group(1) if status else None
    return rows


def verify(spec_text: str, ledger: dict) -> list[str]:
    """Every refusal this check makes, as messages naming the question or decision."""
    problems: list[str] = []

    doc_questions = parse_decided_questions(spec_text)
    rows = parse_decision_rows(spec_text)

    led_questions: dict[str, dict] = {}
    led_decisions: dict[str, dict] = {}
    for row in ledger.get("decisions", []):
        if row.get("kind") == "question":
            led_questions[row["id"]] = row
        elif row.get("kind") == "decision":
            led_decisions[row["id"]] = row
        else:
            problems.append(f"{row.get('id', '?')}: ledger row has no known kind")

    # 1. Every question this slice decides is in the ledger and disposed in the document.
    for question, (part, title) in REQUIRED_QUESTIONS.items():
        if question not in led_questions:
            problems.append(f"{question} ({part}, {title}): no decision in the ledger")
        if question not in doc_questions:
            problems.append(
                f"{question} ({part}, {title}): no decision recorded in SPEC_V2 §15.2"
            )

    # 2. The ledger's question set equals the document's decided-question set.
    for question in sorted(set(led_questions) - set(doc_questions)):
        problems.append(
            f"{question}: in the ledger but no decision in SPEC_V2 §15.2 (extra)"
        )
    for question in sorted(set(doc_questions) - set(led_questions)):
        problems.append(
            f"{question}: decided in SPEC_V2 §15.2 but missing from the ledger"
        )

    # 3. Where both carry a question, the statuses agree.
    for question in sorted(set(doc_questions) & set(led_questions)):
        doc_status = doc_questions[question]
        led_status = led_questions[question].get("status")
        if led_status not in VALID_STATUSES:
            problems.append(
                f"{question}: ledger status {led_status!r} is not one of {VALID_STATUSES}"
            )
        elif doc_status != led_status:
            problems.append(
                f"{question}: SPEC_V2 says {doc_status}, ledger says {led_status}"
            )

    # 4. D61–D63 are in the ledger and their §15.1 row is no longer "proposed" only.
    for decision in REQUIRED_DECISIONS:
        if decision not in led_decisions:
            problems.append(f"{decision}: no decision in the ledger")
        led_status = led_decisions.get(decision, {}).get("status")
        if decision in led_decisions and led_status not in VALID_STATUSES:
            problems.append(
                f"{decision}: ledger status {led_status!r} is not one of {VALID_STATUSES}"
            )
        row_status = rows.get(decision)
        if row_status is None:
            problems.append(
                f"{decision}: SPEC_V2 §15.1 row carries no accepted/deferred/rejected status "
                f"(still 'proposed' as its only status)"
            )
        elif decision in led_decisions and row_status != led_status:
            problems.append(
                f"{decision}: SPEC_V2 §15.1 says {row_status}, ledger says {led_status}"
            )

    return problems


def _with_status_on_row(spec_text: str, decision: str, status: str) -> str:
    """Return `spec_text` with `decision`'s row status token replaced (a fixture mutation)."""
    out = []
    for line in spec_text.splitlines(keepends=True):
        if ROW_RE.match(line):
            line = ROW_STATUS_RE.sub(f"({status} 2026-12-10", line, count=1)
        out.append(line)
    return "".join(out)


def self_test(base_spec: str, base_ledger: dict) -> list[str]:
    """The negative fixtures; each proves one refusal and must name the question or decision."""
    problems: list[str] = []

    def expect(tag: str, spec_text: str, ledger: dict, token: str) -> None:
        hits = [p for p in verify(spec_text, ledger) if token in p]
        if not hits:
            problems.append(f"{tag}: the fixture was not refused naming {token!r}")
        else:
            print(f"ok: {tag} refused {token}")

    # @verify=SPEC.2 — a job/authoring question removed from the ledger is refused by number and part.
    ledger = copy.deepcopy(base_ledger)
    ledger["decisions"] = [r for r in ledger["decisions"] if r["id"] != "#14"]
    hits = [p for p in verify(base_spec, ledger) if "#14" in p and "P1" in p]
    if not hits:
        problems.append("SPEC.2: dropping #14 was not refused naming #14 and P1")
    else:
        print("ok: SPEC.2 refused #14 (P1) when it had no ledger decision")

    # @verify=SPEC.4 — an extra question in the ledger (not decided in the document) is refused.
    ledger = copy.deepcopy(base_ledger)
    ledger["decisions"].append(
        {"id": "#99", "kind": "question", "status": "accepted", "owner": "owner", "decided": DECISION_SUBJECT}
    )
    expect("SPEC.4", base_spec, ledger, "#99")
    # @verify=SPEC.4 — the mirror: a question decided in the document but absent from the ledger.
    spec_text = base_spec.replace(
        "7. ~~Metering.~~", "7. ~~Metering.~~ **Decision (2026-12-10, owner): accepted** ", 1
    )
    expect("SPEC.4", spec_text, base_ledger, "#7")

    # @verify=SPEC.5 — D61 still "proposed" only is refused; #21 has no ledger row is refused.
    expect("SPEC.5/D61", _with_status_on_row(base_spec, "D61", "proposed"), base_ledger, "D61")
    ledger = copy.deepcopy(base_ledger)
    ledger["decisions"] = [r for r in ledger["decisions"] if r["id"] != "#21"]
    expect("SPEC.5/#21", base_spec, ledger, "#21")

    # @verify=SPEC.6 — D62 or D63 left "proposed" only is refused.
    expect("SPEC.6/D62", _with_status_on_row(base_spec, "D62", "proposed"), base_ledger, "D62")
    expect("SPEC.6/D63", _with_status_on_row(base_spec, "D63", "proposed"), base_ledger, "D63")

    # @verify=SPEC.7 — an ADR row with no status parenthetical (proposed as its only status) is refused.
    spec_text = base_spec.replace("(accepted 2026-12-10; proposed 2026-11-11", "(proposed 2026-11-11", 1)
    expect("SPEC.7", spec_text, base_ledger, "D61")

    return problems


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--spec", type=Path, default=SPEC)
    parser.add_argument("--ledger", type=Path, default=LEDGER)
    parser.add_argument("--no-self-test", action="store_true")
    args = parser.parse_args(argv)

    try:
        spec_text = args.spec.read_text(encoding="utf-8")
    except OSError as exc:
        print(f"FAIL: cannot read {args.spec}: {exc}")
        return 1
    try:
        ledger = json.loads(args.ledger.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        print(f"FAIL: cannot read {args.ledger}: {exc}")
        return 1

    problems = verify(spec_text, ledger)

    if args.spec == SPEC and args.ledger == LEDGER and not args.no_self_test:
        problems.extend(self_test(spec_text, ledger))

    for problem in problems:
        print(f"FAIL: {problem}")

    if problems:
        return 1

    accepted = [q for q, (_, _) in REQUIRED_QUESTIONS.items()]
    print(
        "ok: every §15.2 question this slice decides (#6, #14, #15, #16, #18, #20, #21) and "
        "D61–D63 carry a recorded decision; the ledger set equals the document's"
    )
    print(f"ok: {len(accepted)} questions and {len(REQUIRED_DECISIONS)} decisions agree between SPEC_V2 and the ledger")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
