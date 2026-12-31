#!/usr/bin/env python3
"""standards_coverage.py — a declared category cannot silently lose its population.

`seed/output-standard.json` declares the output standard: one template per category, each with
`mandatory` and `due`. `docs/design/data/standards.json` is the committed record the studio
renders; its `artefacts` array carries one row per instantiated artefact, each with a `category`.

A category is IN SCOPE when its template is `mandatory` and its `due` is not `false` (the seed
omits `due` on the in-scope templates). Every in-scope category must have at least one row in the
record. A zero is a gate failure unless the category appears in an exemption table that names the
reason and the owning issue — the zero is then reported, never hidden.

Baseline exemptions (embedded below; a --exemptions file REPLACES this table):

    tranche-review -> "due only for a closed tranche; the 2026-12-26 record reset returned all
    tranches to planned" (#3350), review 2027-02-18

An exemption is live only while its `review_at` date is today or later. An undated or expired
exemption is not an exemption: its zero is an in-scope zero, the gate exits 1, and the refusal
names the exemption. The live record supplies `decision` (conveyor#1925, the recorded approvals)
and `evidence` (conveyor#1928, the terminal runs). `tranche-review` is the one bridge: its seed
template is due only for a closed tranche (`due_states: ["closed"]`), and the 2026-12-26 record
reset (conveyor#3840) returned all 18 tranches to planned, so the zero is the honest post-reset
record until tranche 0 is re-authorised (A4 re-baseline) and tranches close again. `project-dossier`
and `tranche-summary` remain `due: false` in the volume standard, but they are part of the
record's DECLARED_COVERED contract (#1982): a declared category at zero fails whether or not its
template is scheduled in, unless an active, dated exemption names it.

Output:
  * human (default): the seed/record totals, then `category: reason (owner)` for each exempt zero.
    A zero with no exemption exits 1 and names the category, its count and the exempt set;
  * --json: {"schema", "categories_total", "in_scope", "zero", "exemptions", "ok"} where `zero`
    lists the in-scope categories at zero rows without an exemption and `exemptions` is the
    effective exemption table ({category: {reason, owner}}). `ok` is true iff `zero` is empty.

Exit codes: 0 covered (exempt zeros printed), 1 an in-scope zero with no exemption, 2 an
unreadable or malformed seed/record/exemptions file — input trouble is never a pass. No network.

Usage:
    python3 -I scripts/ci/standards_coverage.py
    python3 -I scripts/ci/standards_coverage.py --json
    python3 -I scripts/ci/standards_coverage.py --seed S --record R [--exemptions E] [--json]
    python3 -I scripts/ci/standards_coverage.py --self-test
"""

from __future__ import annotations

import argparse
import contextlib
import io
import json
import sys
import tempfile
from datetime import date, datetime, timezone
from pathlib import Path

SCHEMA = "standards-coverage/v1"

# The module lives at <repo>/scripts/ci/standards_coverage.py; the defaults stay correct however
# the script is invoked (the shell wrapper cds to the repo root, a direct call need not).
ROOT = Path(__file__).resolve().parents[2]
DEFAULT_SEED = ROOT / "seed" / "output-standard.json"
DEFAULT_RECORD = ROOT / "docs" / "design" / "data" / "standards.json"

EXIT_OK = 0
EXIT_ZERO = 1
EXIT_INPUT = 2

# Every declared category is supplied by its own unit's population: decision by #1925's recorded
# approvals, evidence by #1928's terminal runs, epic by #1950's absent-epic trigger, and
# project-dossier / tranche-summary by #1982. The one bridge is tranche-review: its seed template
# is due only for a closed tranche (due_states ["closed"]), and the 2026-12-26 programme record
# reset (conveyor#3840) returned all 18 tranches to planned, so the zero is the honest post-reset
# record until tranche 0 is re-authorised (A4 re-baseline) and tranches close again. #3350 owns
# the record refresh; a dated exemption exists only while a category is legitimately zero.
TRANCHE_REVIEW_REASON = (
    "tranche-review is due only for a closed tranche (seed due_states [closed]); the 2026-12-26 "
    "record reset returned all 18 tranches to planned, so the zero is the honest post-reset record"
)
DEFAULT_EXEMPTIONS: dict[str, dict[str, str]] = {
    "tranche-review": {
        "reason": TRANCHE_REVIEW_REASON,
        "owner": "#3350",
        "review_at": "2027-02-18",
    },
}

# The five categories this workstream declares as the record's coverage contract (#1982). Each must
# have a non-zero population or an active, dated exemption, whatever its template's mandatory/due
# scheduling says: scheduling a category out of the volume standard must not make its zero
# invisible. #1925 supplies decision, #1928 evidence and epic (with #1950's dated bridge), #1982
# the dossiers and tranche summaries.
DECLARED_COVERED = ("decision", "evidence", "epic", "project-dossier", "tranche-summary")


class InputError(Exception):
    """An input cannot be read, or does not have the shape this check requires."""


def load_json(path: Path, what: str) -> object:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        raise InputError(f"the {what} is absent: {path}") from None
    except OSError as error:
        raise InputError(f"the {what} is unreadable: {path}: {error}") from None
    except ValueError as error:  # JSONDecodeError and UnicodeDecodeError are both ValueErrors.
        raise InputError(f"the {what} is not valid JSON: {path}: {error}") from None


def load_seed(path: Path) -> dict[str, dict]:
    """The declared templates, keyed by category. A malformed declaration is exit 2, not a pass."""
    document = load_json(path, "seed")
    if not isinstance(document, dict):
        raise InputError(f"the seed is not a JSON object: {path}")
    templates = document.get("templates")
    if not isinstance(templates, dict) or not templates:
        raise InputError(f"the seed carries no templates object: {path}")
    for category, template in templates.items():
        if not isinstance(category, str) or not category:
            raise InputError(f"the seed has a non-string category key: {category!r}")
        if not isinstance(template, dict):
            raise InputError(f"the seed template {category!r} is not an object")
        if not isinstance(template.get("mandatory"), bool):
            raise InputError(f"the seed template {category!r} has no boolean mandatory")
        if "due" in template and not isinstance(template["due"], bool):
            raise InputError(f"the seed template {category!r} has a non-boolean due")
    return templates


def in_scope(template: dict) -> bool:
    """In scope = mandatory true and due not false (an omitted due is not false)."""
    return template["mandatory"] and template.get("due") is not False


def load_record(path: Path) -> dict[str, int]:
    """Row counts by category. Every row must name a category; an unnamed row is malformed."""
    document = load_json(path, "record")
    if not isinstance(document, dict):
        raise InputError(f"the record is not a JSON object: {path}")
    artefacts = document.get("artefacts")
    if not isinstance(artefacts, list):
        raise InputError(f"the record carries no artefacts array: {path}")
    counts: dict[str, int] = {}
    for index, artefact in enumerate(artefacts):
        if not isinstance(artefact, dict):
            raise InputError(f"record artefact #{index} is not an object: {path}")
        category = artefact.get("category")
        if not isinstance(category, str) or not category:
            raise InputError(f"record artefact #{index} has no category: {path}")
        counts[category] = counts.get(category, 0) + 1
    return counts


def load_exemptions(path: Path | None) -> dict[str, dict[str, str]]:
    """The effective table: the embedded baseline, or the file that replaces it."""
    if path is None:
        return {category: dict(entry) for category, entry in DEFAULT_EXEMPTIONS.items()}
    document = load_json(path, "exemptions file")
    if not isinstance(document, dict):
        raise InputError(f"the exemptions file is not a JSON object: {path}")
    table: dict[str, dict[str, str]] = {}
    for category, entry in document.items():
        if not isinstance(category, str) or not category:
            raise InputError(f"the exemptions file has a non-string category key: {category!r}")
        if not isinstance(entry, dict):
            raise InputError(f"exemption {category!r} is not an object: {path}")
        reason = entry.get("reason")
        owner = entry.get("owner")
        review_at = entry.get("review_at")
        if not isinstance(reason, str) or not reason.strip():
            raise InputError(f"exemption {category!r} has no reason: {path}")
        if not isinstance(owner, str) or not owner.strip():
            raise InputError(f"exemption {category!r} has no owner: {path}")
        if review_at is not None and not isinstance(review_at, str):
            raise InputError(f"exemption {category!r} has a non-string review_at: {path}")
        record = {"reason": reason, "owner": owner}
        if isinstance(review_at, str) and review_at.strip():
            # A malformed date is not input trouble: it is an undated exemption, and the gate
            # fails it by name (P3.2), never silently accepts or exits 2 on it.
            record["review_at"] = review_at.strip()
        table[category] = record
    return table


def utc_today() -> date:
    """The review clock: the UTC day the gate runs on."""
    return datetime.now(timezone.utc).date()


def exemption_active(entry: dict[str, str], today: date) -> bool:
    """An exemption is live only while its review date is today or later.

    An undated or unparseable `review_at` is not live: the discipline is an owned, dated gap, and
    an exemption with no horizon would be a permanent exemption wearing a reason.
    """
    raw = str(entry.get("review_at") or "").strip()
    try:
        reviewed = date.fromisoformat(raw[:10])
    except ValueError:
        return False
    return reviewed >= today


def evaluate(
    templates: dict[str, dict],
    counts: dict[str, int],
    exemptions: dict[str, dict[str, str]],
    today: date | None = None,
) -> tuple[list[str], list[str], list[str]]:
    """(in-scope categories, unexempt zeros, live exempt zeros), each sorted.

    A zero covered by an exemption that is undated or past its review date is NOT exempt: it
    stays in the unexempt set, so the gate fails and names it (P3.2).
    """
    today = today or utc_today()
    scope = sorted(category for category, template in templates.items() if in_scope(template))
    zero = [category for category in scope if counts.get(category, 0) == 0]
    exempt = [
        category for category in zero
        if category in exemptions and exemption_active(exemptions[category], today)
    ]
    unexempt = [category for category in zero if category not in exempt]
    return scope, unexempt, exempt


def run(
    seed_path: Path,
    record_path: Path,
    exemptions_path: Path | None,
    as_json: bool,
    today: date | None = None,
) -> int:
    try:
        templates = load_seed(seed_path)
        counts = load_record(record_path)
        exemptions = load_exemptions(exemptions_path)
    except InputError as error:
        print(f"standards-coverage: {error}", file=sys.stderr)
        if as_json:
            print(json.dumps(
                {
                    "schema": SCHEMA,
                    "categories_total": None,
                    "in_scope": None,
                    "zero": [],
                    "exemptions": {},
                    "ok": False,
                },
                indent=2,
                ensure_ascii=False,
            ))
        return EXIT_INPUT

    today = today or utc_today()
    scope, zero, exempt = evaluate(templates, counts, exemptions, today)
    # #1982: a declared category's zero fails even when its template is scheduled out of the
    # volume standard (mandatory:false / due:false); only an active, dated exemption covers it.
    declared_zero = sorted(
        category for category in DECLARED_COVERED
        if category in templates and counts.get(category, 0) == 0 and category not in exempt
    )
    if declared_zero:
        zero = sorted(set(zero) | set(declared_zero))
    inactive = [
        category for category in scope
        if counts.get(category, 0) == 0
        and category in exemptions
        and category not in exempt
    ]
    ok = not zero

    if as_json:
        print(json.dumps(
            {
                "schema": SCHEMA,
                "categories_total": len(templates),
                "in_scope": len(scope),
                "zero": zero,
                "exemptions": exemptions,
                "ok": ok,
            },
            indent=2,
            ensure_ascii=False,
        ))
        return EXIT_OK if ok else EXIT_ZERO

    rows = sum(counts.values())
    print(
        f"standards-coverage: {len(templates)} categories declared, {len(scope)} in scope; "
        f"the record has {rows} artefacts across {len(counts)} categories; "
        f"{len(exempt)} exempt zeros"
    )
    for category in exempt:
        entry = exemptions[category]
        print(
            f"{category}: {entry['reason']} ({entry['owner']}; "
            f"review {entry.get('review_at') or 'undated'})"
        )
    for category in inactive:
        entry = exemptions[category]
        print(
            f"standards-coverage: {category}: the exemption is not live "
            f"(review_at {entry.get('review_at') or 'missing'}; owner {entry.get('owner')})",
            file=sys.stderr,
        )

    if ok:
        print("standards-coverage: OK")
        return EXIT_OK

    noun = "category" if len(zero) == 1 else "categories"
    verb = "has" if len(zero) == 1 else "have"
    print(
        f"standards-coverage: FAIL: {len(zero)} in-scope {noun} {verb} zero artefacts and "
        "no exemption",
        file=sys.stderr,
    )
    for category in zero:
        print(f"  {category}: {counts.get(category, 0)} artefacts", file=sys.stderr)
    if exemptions:
        named = ", ".join(
            f"{category} ({entry['owner']})" for category, entry in sorted(exemptions.items())
        )
    else:
        named = "none"
    print(f"exemptions in force: {named}", file=sys.stderr)
    return EXIT_ZERO


def _invoke(argv: list[str]) -> tuple[int, str, str]:
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        code = main(argv)
    return code, out.getvalue(), err.getvalue()


def self_test() -> int:
    """The four required verdicts, plus the JSON contract and the baseline exemption set."""
    failures = 0

    def check(label: str, passed: bool, detail: str = "") -> None:
        nonlocal failures
        if passed:
            print(f"PASS {label}")
        else:
            failures += 1
            print(f"FAIL {label}{': ' + detail if detail else ''}")

    with tempfile.TemporaryDirectory(prefix="standards-coverage-") as raw_tmp:
        tmp = Path(raw_tmp)
        seed_path = tmp / "seed.json"
        record_path = tmp / "record.json"
        exempt_path = tmp / "exemptions.json"
        empty_path = tmp / "exemptions-empty.json"

        seed_path.write_text(json.dumps({"templates": {
            "covered": {"mandatory": True, "subject_kind": "project"},
            "hollow": {"mandatory": True, "subject_kind": "project"},
            "optional": {"mandatory": False, "subject_kind": "project"},
            "future": {"mandatory": True, "due": False, "subject_kind": "project"},
            "decision": {"mandatory": True, "subject_kind": "card"},
        }}), encoding="utf-8")
        record_path.write_text(json.dumps({"artefacts": [
            {"id": "covered-1", "category": "covered"},
            {"id": "decision-1", "category": "decision"},
            {"id": "elsewhere-1", "category": "elsewhere"},
        ]}), encoding="utf-8")
        exempt_path.write_text(json.dumps({
            "hollow": {"reason": "fixture exemption", "owner": "#9001", "review_at": "2099-01-01"},
        }), encoding="utf-8")
        empty_path.write_text("{}", encoding="utf-8")

        # (a) an in-scope zero with no exemption exits 1 and names the category.
        code, out, err = _invoke([
            "--seed", str(seed_path), "--record", str(record_path),
            "--exemptions", str(empty_path),
        ])
        check("a zero with no exemption exits 1", code == EXIT_ZERO, f"exit {code}")
        check("it names the zero category", "hollow" in out + err, (out + err).strip())

        # (b) the same zero, exempted, exits 0 and prints the reason and owner.
        code, out, err = _invoke([
            "--seed", str(seed_path), "--record", str(record_path),
            "--exemptions", str(exempt_path),
        ])
        check("an exempt zero exits 0", code == EXIT_OK, f"exit {code}")
        check("it prints category: reason (owner; review date)",
              "hollow: fixture exemption (#9001; review 2099-01-01)" in out, out.strip())
        check("an out-of-scope mandatory zero is not named", "future" not in out, out.strip())

        # P3.1/P3.2: an exemption is an owned, dated gap. A future date passes and is printed; an
        # expired or undated one is not an exemption — the zero fails and the refusal names it.
        dated_path = tmp / "exemptions-dated.json"
        undated_path = tmp / "exemptions-undated.json"
        expired_path = tmp / "exemptions-expired.json"
        dated_path.write_text(json.dumps({
            "hollow": {"reason": "dated fixture", "owner": "#9001", "review_at": "2026-12-10"},
        }), encoding="utf-8")
        undated_path.write_text(json.dumps({
            "hollow": {"reason": "undated fixture", "owner": "#9001"},
        }), encoding="utf-8")
        expired_path.write_text(json.dumps({
            "hollow": {"reason": "expired fixture", "owner": "#9001", "review_at": "2026-12-08"},
        }), encoding="utf-8")
        code, out, err = _invoke([
            "--seed", str(seed_path), "--record", str(record_path),
            "--exemptions", str(dated_path), "--today", "2026-12-09",
        ])
        check("P3.1 a dated exemption passes and prints its review date",
              code == EXIT_OK and "hollow: dated fixture (#9001; review 2026-12-10)" in out,
              (out + err).strip())
        code, out, err = _invoke([
            "--seed", str(seed_path), "--record", str(record_path),
            "--exemptions", str(expired_path), "--today", "2026-12-09",
        ])
        check("P3.2 an expired exemption fails and is named",
              code == EXIT_ZERO and "hollow" in out + err and "not live" in err,
              f"exit {code}: {(out + err).strip()}")
        code, out, err = _invoke([
            "--seed", str(seed_path), "--record", str(record_path),
            "--exemptions", str(undated_path), "--today", "2026-12-09",
        ])
        check("P3.2 an undated exemption fails and is named",
              code == EXIT_ZERO and "not live" in err,
              f"exit {code}: {(out + err).strip()}")

        # (c) a mandatory category declared due:false is out of scope: zero rows, exit 0.
        due_false_path = tmp / "seed-due-false.json"
        empty_record_path = tmp / "record-empty.json"
        due_false_path.write_text(json.dumps({"templates": {
            "future": {"mandatory": True, "due": False, "subject_kind": "project"},
        }}), encoding="utf-8")
        empty_record_path.write_text(json.dumps({"artefacts": []}), encoding="utf-8")
        code, out, err = _invoke([
            "--seed", str(due_false_path), "--record", str(empty_record_path),
        ])
        check("a mandatory due:false zero exits 0", code == EXIT_OK, f"exit {code}: {(out + err).strip()}")

        # The embedded table is empty; decision is covered by the record's card decisions and an
        # unsupplied in-scope category fails without an exemption (#1925/#1928).
        decision_seed = tmp / "seed-decision.json"
        decision_seed.write_text(json.dumps({"templates": {
            "decision": {"mandatory": True, "subject_kind": "card"},
        }}), encoding="utf-8")
        code, out, err = _invoke(["--seed", str(decision_seed), "--record", str(record_path)])
        check("decision is covered by the card decisions",
              code == EXIT_OK and "decision:" not in out,
              f"exit {code}: {(out + err).strip()}")
        evidence_seed = tmp / "seed-evidence.json"
        evidence_seed.write_text(json.dumps({"templates": {
            "evidence": {"mandatory": True, "subject_kind": "card"},
        }}), encoding="utf-8")
        code, out, err = _invoke(["--seed", str(evidence_seed), "--record", str(record_path)])
        check("evidence is in scope and its zero fails without supply or exemption",
              code == EXIT_ZERO and "evidence" in out + err,
              f"exit {code}: {(out + err).strip()}")

        # #1982 CHOICE.4: a declared category at zero fails even when its template is scheduled
        # out of the volume standard; a supplied declared category passes.
        declared_seed = tmp / "seed-declared.json"
        declared_seed.write_text(json.dumps({"templates": {
            "project-dossier": {"mandatory": False, "due": False, "subject_kind": "project"},
        }}), encoding="utf-8")
        zero_record = tmp / "record-declared-zero.json"
        zero_record.write_text(json.dumps({"artefacts": []}), encoding="utf-8")
        code, out, err = _invoke(["--seed", str(declared_seed), "--record", str(zero_record)])
        check("a declared category at zero fails when scheduled out",
              code == EXIT_ZERO and "project-dossier" in out + err,
              f"exit {code}: {(out + err).strip()}")
        one_record = tmp / "record-declared-one.json"
        one_record.write_text(json.dumps({"artefacts": [{"category": "project-dossier"}]}),
                              encoding="utf-8")
        code, out, err = _invoke(["--seed", str(declared_seed), "--record", str(one_record)])
        check("a supplied declared category passes", code == EXIT_OK,
              f"exit {code}: {(out + err).strip()}")
        code, out, err = _invoke([
            "--seed", str(evidence_seed), "--record", str(record_path),
            "--exemptions", str(empty_path),
        ])
        check("an --exemptions file replaces the baseline",
              code == EXIT_ZERO and "evidence" in out + err, f"exit {code}: {(out + err).strip()}")

        # (d) malformed input exits 2, never 0: a bad seed, a bad record, a template with no
        # boolean mandatory.
        bad_seed = tmp / "seed-bad.json"
        bad_seed.write_text("{not json", encoding="utf-8")
        code, _, _ = _invoke(["--seed", str(bad_seed), "--record", str(record_path)])
        check("a malformed seed exits 2", code == EXIT_INPUT, f"exit {code}")

        bad_record = tmp / "record-bad.json"
        bad_record.write_text(json.dumps({"artefacts": "rows"}), encoding="utf-8")
        code, _, _ = _invoke(["--seed", str(seed_path), "--record", str(bad_record)])
        check("a malformed record exits 2", code == EXIT_INPUT, f"exit {code}")

        no_mandatory = tmp / "seed-no-mandatory.json"
        no_mandatory.write_text(json.dumps({"templates": {
            "hollow": {"subject_kind": "project"},
        }}), encoding="utf-8")
        code, _, _ = _invoke(["--seed", str(no_mandatory), "--record", str(record_path)])
        check("a template with no boolean mandatory exits 2", code == EXIT_INPUT, f"exit {code}")

        # The --json contract the control page consumes.
        code, out, _ = _invoke([
            "--seed", str(seed_path), "--record", str(record_path),
            "--exemptions", str(empty_path), "--json",
        ])
        try:
            payload = json.loads(out)
        except ValueError:
            payload = None
        check("--json prints parseable JSON on a failure", code == EXIT_ZERO and payload is not None,
              out.strip())
        if isinstance(payload, dict):
            check("--json carries the six documented keys",
                  set(payload) == {"schema", "categories_total", "in_scope", "zero", "exemptions", "ok"},
                  str(sorted(payload)))
            check("--json names the schema, the zero and the verdict",
                  payload.get("schema") == SCHEMA and payload.get("zero") == ["hollow"]
                  and payload.get("ok") is False, json.dumps(payload))

        # The embedded baseline carries one dated exemption: tranche-review is due only for a
        # closed tranche (seed due_states ["closed"]) and the 2026-12-26 record reset returned
        # every tranche to planned, so the zero is the honest post-reset record until tranche 0
        # is re-authorised and tranches close again (owner #3350, review 2027-02-18).
        baseline = load_exemptions(None)
        check("the embedded baseline names only the dated tranche-review exemption",
              sorted(baseline) == ["tranche-review"]
              and baseline["tranche-review"].get("owner") == "#3350"
              and exemption_active(baseline["tranche-review"], date(2026, 12, 27)),
              json.dumps(baseline))

        # conveyor#1925 + #1982: the live seed is the truth this self-test must not misstate.
        # Decision is covered by the record's card decisions (#1925) and evidence by the terminal
        # runs (#1928); the declared dossiers and tranche summaries are mandatory and not
        # scheduled out (#1982), so their zero can never be silently out of scope.
        live = load_seed(DEFAULT_SEED)
        check("the live seed keeps decision in scope",
              in_scope(live["decision"]), json.dumps(live.get("decision")))
        check("the live seed keeps evidence in scope",
              "due" not in live["evidence"] and in_scope(live["evidence"]),
              json.dumps(live.get("evidence")))
        check("the live seed declares the five covered categories",
              all(category in live for category in DECLARED_COVERED),
              json.dumps(sorted(DECLARED_COVERED)))

    print(f"standards-coverage: self-test {'OK' if failures == 0 else f'FAILED ({failures})'}")
    return EXIT_OK if failures == 0 else EXIT_ZERO


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--seed", default=str(DEFAULT_SEED), help="the declared output standard")
    parser.add_argument("--record", default=str(DEFAULT_RECORD), help="the committed standards record")
    parser.add_argument("--exemptions", help="JSON {category: {reason, owner, review_at}} replacing the baseline")
    parser.add_argument(
        "--today", type=date.fromisoformat,
        help="the review clock as YYYY-MM-DD (default: the UTC day the gate runs on)",
    )
    parser.add_argument("--json", action="store_true", help=f"print the {SCHEMA} payload")
    parser.add_argument("--self-test", action="store_true", help="prove the four verdicts on fixtures")
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()

    return run(
        Path(args.seed),
        Path(args.record),
        Path(args.exemptions) if args.exemptions else None,
        args.json,
        args.today,
    )


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
