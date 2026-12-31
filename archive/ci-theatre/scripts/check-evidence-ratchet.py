#!/usr/bin/env python3
"""Refuse a merge that increases the programme's required evidence gap.

`docs/design/data/standards.js` is the committed scorecard. This check reads it at a base git ref
and at the head and fails when the number of **required due-absent** artefacts grows, and — by the
owner's 2026-11-29 "everything declared" decision (#1010 P3) — when the number of **optional
due-absent** artefacts grows. Rows outside the declared scope (`scheduled` / `excluded`) are
reported but never gated: they are not yet due.

A standard change that adds a required row is therefore refused unless the same change also
evidences it, or declares the row scheduled. That is the ratchet the v4 expansion (#920) lacked:
it added 160 required rows while the due-absent count rose from the instrument's own change.

On a PR the base is the merge-base of the head and the base branch, never the base's moving tip:
a branch cut before main resolved rows must not be charged with main's later progress.

The pack became a build output in #1273: a base ref after it carries no committed
`docs/design/data/standards.js`. When the base ref has no such path, the check reads the published
`refs/heads/design-pack-live` (fetched by `scripts/ci/fetch-design-pack.sh` before this check). It
can be newer than the base, which only tightens the ratchet: the check refuses growth, it never
blesses it. A base path that exists but does not parse is not replaced — a malformed record is a
real failure, not a missing one.

Usage:
    python3 scripts/check-evidence-ratchet.py --base "$(git merge-base HEAD origin/main)"
    python3 scripts/check-evidence-ratchet.py --base "$(git merge-base HEAD origin/main)" \
        --head docs/design/data/standards.js
    python3 scripts/check-evidence-ratchet.py --self-test

Exit: 0 no growth; 1 required due-absent grew; 2 unreadable or unparsable input.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_HEAD = ROOT / "docs" / "design" / "data" / "standards.js"
DEFAULT_REBASE = ROOT / "docs" / "evidence" / "conformance-ratchet-baseline.json"
DEFAULT_REGISTERS_BASELINE = ROOT / "docs" / "evidence" / "register-ratchet-baseline.json"
BASE_PATH = "docs/design/data/standards.js"
PACK_REF = "refs/heads/design-pack-live"
REBASE_SCHEMA = "conformance-ratchet-rebase/v1"
REGISTER_SCHEMA = "register-ratchet/v1"


def load_text(text: str) -> dict[str, Any]:
    """Parse the `window.CONVEYOR_STANDARDS = {...};` wrapper without importing the pack."""
    start = text.find("{")
    end = text.rfind("}")
    if start < 0 or end <= start:
        raise ValueError("no JSON object in the standards record")
    document = json.loads(text[start : end + 1])
    if not isinstance(document, dict) or not isinstance(document.get("artefacts"), list):
        raise ValueError("the standards record carries no artefacts array")
    return document


def has_ref_path(ref: str, path: str = BASE_PATH) -> bool:
    """Whether `ref` carries the path; a ref after #1273 carries no committed pack."""
    proc = subprocess.run(
        ["git", "cat-file", "-e", f"{ref}:{path}"],
        cwd=ROOT,
        capture_output=True,
    )
    return proc.returncode == 0


def git_show(ref: str, path: str = BASE_PATH) -> str:
    proc = subprocess.run(
        ["git", "show", f"{ref}:{path}"],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if proc.returncode != 0:
        raise ValueError(
            f"git show {ref}:{path} failed: {proc.stderr.strip() or proc.returncode}"
        )
    return proc.stdout


def load_ref(ref: str, *, show=git_show, exists=has_ref_path) -> dict[str, Any]:
    """Parse the scorecard at `ref`, falling back to the published pack.

    A base ref after #1273 carries no `docs/design/data/standards.js` (the pack is a build
    output). The published ref carries the last published record; it can be newer than the base,
    which only tightens the ratchet. A base path that exists but does not parse is not replaced:
    a malformed record is a real failure, not a missing one.
    """
    if exists(ref):
        return load_text(show(ref))
    if not exists(PACK_REF):
        raise ValueError(f"neither {ref} nor {PACK_REF} carries {BASE_PATH}")
    print(
        f"check-evidence-ratchet: base {ref} has no committed pack; read {PACK_REF}",
        file=sys.stderr,
    )
    return load_text(show(PACK_REF))


def is_due(artefact: dict[str, Any]) -> bool:
    """A row without a due_state is a pre-v4 row; the whole record was due then."""
    return artefact.get("due_state", "due") == "due"


def is_required(artefact: dict[str, Any]) -> bool:
    return bool(artefact.get("mandatory", True))


def is_absent(artefact: dict[str, Any]) -> bool:
    return artefact.get("status") == "absent"


def counts(document: dict[str, Any]) -> dict[str, int]:
    due = [a for a in document.get("artefacts") or [] if is_due(a)]
    required = [a for a in due if is_required(a)]
    optional = [a for a in due if not is_required(a)]
    return {
        "required_due": len(required),
        "required_absent": sum(1 for a in required if is_absent(a)),
        "optional_due": len(optional),
        "optional_absent": sum(1 for a in optional if is_absent(a)),
    }


def absent_by_category(document: dict[str, Any], required: bool) -> dict[tuple[str, str], int]:
    rows: dict[tuple[str, str], int] = {}
    for artefact in document.get("artefacts") or []:
        if not is_due(artefact) or not is_absent(artefact):
            continue
        if is_required(artefact) != required:
            continue
        key = (str(artefact.get("standard") or "?"), str(artefact.get("category") or "?"))
        rows[key] = rows.get(key, 0) + 1
    return rows


def compare(base: dict[str, Any], head: dict[str, Any], report: bool = True) -> int:
    before = counts(base)
    after = counts(head)
    if report:
        print(
            "check-evidence-ratchet: required_absent "
            f"{before['required_absent']} -> {after['required_absent']}; "
            f"optional_absent {before['optional_absent']} -> {after['optional_absent']}"
        )
    if after["required_absent"] > before["required_absent"]:
        if not report:
            return 1
        grown_categories(base, head, required=True)
        print(
            "check-evidence-ratchet: required due-absent grew by "
            f"{after['required_absent'] - before['required_absent']}. Evidence the new rows in "
            "this change, or declare them `scheduled`; do not raise the denominator.",
            file=sys.stderr,
        )
        return 1
    # #1010 P3 (owner decision 2026-11-29): the declared set is the target — required AND
    # optional — so the optional tier may shrink or hold, never grow. There is no rebase escape
    # for it until the declared gap is zero.
    if after["optional_absent"] > before["optional_absent"]:
        if not report:
            return 1
        grown_categories(base, head, required=False)
        print(
            "check-evidence-ratchet: optional due-absent grew by "
            f"{after['optional_absent'] - before['optional_absent']}. Evidence the new optional "
            "rows in this change or declare them `scheduled`; the declared set only shrinks.",
            file=sys.stderr,
        )
        return 1
    return 0


def gate(base: dict[str, Any], head: dict[str, Any], rebase_path: Path) -> int:
    """The production decision, called by `main()` and by the self-test.

    Neither tier may grow. A recorded re-baseline may accept **required** growth when it binds this
    exact gap; it can never accept optional growth — the declared set only shrinks (#1010 P3).
    `compare()` remains the reporter for the growth path.
    """
    before = counts(base)
    after = counts(head)
    required_grew = after["required_absent"] > before["required_absent"]
    optional_grew = after["optional_absent"] > before["optional_absent"]
    if not required_grew and not optional_grew:
        print(
            "check-evidence-ratchet: required_absent "
            f"{before['required_absent']} -> {after['required_absent']}; "
            f"optional_absent {before['optional_absent']} -> {after['optional_absent']}"
        )
        return 0
    if required_grew and not optional_grew and rebase_path.exists():
        try:
            record = json.loads(rebase_path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as error:
            print(f"check-evidence-ratchet: unreadable re-baseline: {error}", file=sys.stderr)
            record = None
        if record is not None:
            problem = check_rebase(record, head, base)
            if problem is None:
                print(
                    "check-evidence-ratchet: re-based to "
                    f"{after['required_absent']} required-absent by {record['acceptance_ref']} "
                    f"(base {before['required_absent']}); the recorded decision binds this exact "
                    "record"
                )
                return 0
            print(f"check-evidence-ratchet: {problem}", file=sys.stderr)
    return compare(base, head)


def grown_categories(base: dict[str, Any], head: dict[str, Any], required: bool) -> None:
    """Print the optional/required categories whose absent count grew, largest first."""
    old = absent_by_category(base, required=required)
    new = absent_by_category(head, required=required)
    grew = [
        (key, amount)
        for key, amount in new.items()
        if amount > old.get(key, 0)
    ]
    for (standard, category), amount in sorted(grew, key=lambda row: (-row[1], row[0])):
        print(f"  +{amount} {standard}/{category}", file=sys.stderr)


def gap_digest(document: dict[str, Any]) -> str:
    """The identity of the required gap: the absent required rows, sorted.

    A re-baseline pins THIS, not the record's bytes: the record embeds a `generated_at`, so a
    byte hash changes on every publish even when the gap is identical. Any change to the gap —
    a row resolved, a row newly absent, a subject renamed — changes the digest.
    """
    rows = [
        f"{a.get('id')}|{a.get('standard')}|{a.get('category')}"
        for a in document.get("artefacts") or []
        if is_due(a) and is_required(a) and is_absent(a)
    ]
    return hashlib.sha256("\n".join(sorted(rows)).encode("utf-8")).hexdigest()


def check_rebase(
    record: Any, head: dict[str, Any], base: dict[str, Any]
) -> str | None:
    """Validate a recorded re-baseline; return an error when it does not bind this record.

    A re-baseline is an owner decision recorded once, pinned to the exact required gap it
    accepted (its `gap_sha256`) and its counts. Any later change to the gap no longer matches, so
    future growth must evidence its rows or record a fresh decision — a re-baseline cannot bless
    growth that happens after it.
    """
    if not isinstance(record, dict):
        return "the re-baseline record is not an object"
    for field in (
        "schema", "accepted_at", "accepted_by", "approver", "acceptance_ref", "delegation_ref",
        "gap_sha256", "base_required_absent", "required_absent",
    ):
        if record.get(field) is None or not str(record.get(field)).strip():
            return f"the re-baseline record is missing {field}"
    if record.get("schema") != REBASE_SCHEMA:
        return f"the re-baseline record schema is {record.get('schema')!r}, not {REBASE_SCHEMA!r}"
    if record.get("gap_sha256") != gap_digest(head):
        return "the re-baseline record does not bind this record (gap_sha256 differs)"
    after = counts(head)
    before = counts(base)
    if record.get("required_absent") != after["required_absent"]:
        return (
            f"the re-baseline record accepted {record.get('required_absent')} required-absent; "
            f"this record reads {after['required_absent']}"
        )
    if record.get("base_required_absent") != before["required_absent"]:
        return (
            f"the re-baseline record names base {record.get('base_required_absent')} "
            f"required-absent; the base reads {before['required_absent']}"
        )
    return None


def register_counts(document: dict[str, Any]) -> dict[str, int]:
    """The register checker's finding count per check."""
    counts: dict[str, int] = {}
    for finding in document.get("findings") or []:
        if not isinstance(finding, dict):
            continue
        check = str(finding.get("check") or "")
        if not check:
            continue
        counts[check] = counts.get(check, 0) + 1
    return counts


def load_register_report(path: Path) -> dict[str, Any]:
    document = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(document, dict) or not isinstance(document.get("findings"), list):
        raise ValueError(f"{path} carries no findings array")
    return document


ACCEPTED_BASELINE = ROOT / "docs" / "evidence" / "conformance-baseline.json"
# check-registers names the benefit map gap `benefit_map_incomplete`; the conformance audit
# records the same gap as `benefit_profile_incomplete` (missing benefits-map edge).
REGISTER_RULE_ALIASES = {"benefit_map_incomplete": "benefit_profile_incomplete"}


def accepted_register_subjects(path: Path = ACCEPTED_BASELINE) -> set[tuple[str, str]]:
    """The (rule, subject) pairs the owner-accepted conformance baseline carries while live.

    A finding the accepted baseline names (with its owner and an unexpired `expires` date) is
    accepted, not growth: the baseline is the governance record that owns the gap. An expired
    or absent entry is not accepted.
    """
    import datetime

    try:
        document = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return set()
    today = datetime.date.today().isoformat()
    accepted: set[tuple[str, str]] = set()
    for entry in document.get("entries") or []:
        if not isinstance(entry, dict):
            continue
        expires = str(entry.get("expires") or "")
        if not expires or expires < today:
            continue
        accepted.add((str(entry.get("rule") or ""), str(entry.get("subject") or "")))
    return accepted


def register_gate(registers: Path, baseline_path: Path) -> int:
    """Refuse a register finding count that grows above the recorded high-water mark.

    The baseline is a measurement, not a governance re-baseline: it records the counts the
    live record read when the retroactive repair started (`register-ratchet/v1`). The gap may
    only shrink; a check that disappears passes, and a new check with rows is growth. A
    finding the owner-accepted conformance baseline (`docs/evidence/conformance-baseline.json`)
    names with a live entry is accepted, not growth.
    """
    try:
        report = load_register_report(registers)
        accepted = accepted_register_subjects()
        accepted_report = {
            **report,
            "findings": [
                finding
                for finding in report.get("findings") or []
                if not (
                    isinstance(finding, dict)
                    and (
                        (str(finding.get("check") or ""), str(finding.get("subject") or ""))
                        in accepted
                        or (
                            REGISTER_RULE_ALIASES.get(str(finding.get("check") or ""), ""),
                            str(finding.get("subject") or ""),
                        )
                        in accepted
                    )
                )
            ],
        }
        current = register_counts(accepted_report)
        baseline = json.loads(baseline_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError, ValueError) as error:
        print(f"check-evidence-ratchet: {error}", file=sys.stderr)
        return 2
    if not isinstance(baseline, dict) or baseline.get("schema") != REGISTER_SCHEMA:
        print(
            f"check-evidence-ratchet: {baseline_path} is not a {REGISTER_SCHEMA} record",
            file=sys.stderr,
        )
        return 2
    recorded = baseline.get("counts")
    if not isinstance(recorded, dict) or not all(
        isinstance(value, int) and not isinstance(value, bool) for value in recorded.values()
    ):
        print(f"check-evidence-ratchet: {baseline_path} carries no integer counts", file=sys.stderr)
        return 2
    growth = {
        check: (current.get(check, 0), recorded.get(check, 0))
        for check in recorded
        if current.get(check, 0) > recorded.get(check, 0)
    }
    unknown = {
        check: count
        for check, count in current.items()
        if check not in recorded and count > 0
    }
    if growth or unknown:
        for check, (now, limit) in sorted(growth.items()):
            print(f"check-evidence-ratchet: {check} grew {limit} -> {now}", file=sys.stderr)
        for check, now in sorted(unknown.items()):
            print(
                f"check-evidence-ratchet: {check} is a new finding class with {now} row(s)",
                file=sys.stderr,
            )
        print(
            "check-evidence-ratchet: the register gap may only shrink; close the findings "
            "instead of raising the baseline",
            file=sys.stderr,
        )
        return 1
    print(
        "check-evidence-ratchet: register findings "
        f"{sum(current.values())} (baseline {sum(recorded.values())}); no growth"
    )
    return 0


def make(rows: list[tuple[str, str, str, str, bool]]) -> dict[str, Any]:
    """A tiny record: (standard, category, due_state, status, mandatory)."""
    return {
        "artefacts": [
            {
                "standard": standard,
                "category": category,
                "due_state": due_state,
                "status": status,
                "mandatory": mandatory,
            }
            for standard, category, due_state, status, mandatory in rows
        ]
    }


def self_test() -> None:
    base = make(
        [
            ("MSP", "vision", "due", "absent", True),
            ("PMP", "brief", "due", "absent", False),
            ("PMP", "wbs", "due", "evidenced", True),
            ("TOGAF", "phase-a", "scheduled", "absent", True),
        ]
    )
    equal = make(
        [
            ("MSP", "vision", "due", "absent", True),
            ("PMP", "brief", "due", "absent", False),
            ("PMP", "wbs", "due", "evidenced", True),
            ("TOGAF", "phase-a", "scheduled", "absent", True),
        ]
    )
    growth = make(
        [
            ("MSP", "vision", "due", "absent", True),
            ("MSP", "blueprint", "due", "absent", True),
            ("PMP", "brief", "due", "absent", False),
            ("PMP", "wbs", "due", "evidenced", True),
            ("TOGAF", "phase-a", "scheduled", "absent", True),
        ]
    )
    optional_growth = make(
        [
            ("MSP", "vision", "due", "absent", True),
            ("PMP", "brief", "due", "absent", False),
            ("PMP", "inception", "due", "absent", False),
            ("PMP", "wbs", "due", "evidenced", True),
            ("TOGAF", "phase-a", "scheduled", "absent", True),
        ]
    )
    reduced = make(
        [
            ("MSP", "vision", "due", "evidenced", True),
            ("PMP", "brief", "due", "absent", False),
            ("PMP", "wbs", "due", "evidenced", True),
            ("TOGAF", "phase-a", "scheduled", "absent", True),
        ]
    )
    optional_reduced = make(
        [
            ("MSP", "vision", "due", "absent", True),
            ("PMP", "brief", "due", "evidenced", False),
            ("PMP", "wbs", "due", "evidenced", True),
            ("TOGAF", "phase-a", "scheduled", "absent", True),
        ]
    )
    before = counts(base)
    assert before == {
        "required_due": 2,
        "required_absent": 1,
        "optional_due": 1,
        "optional_absent": 1,
    }, before
    assert compare(base, equal, report=False) == 0, "an equal count passes"
    assert compare(base, optional_growth, report=False) == 1, (
        "optional growth fails (#1010 P3: the declared set only shrinks)"
    )
    assert compare(base, optional_reduced, report=False) == 0, "a lower optional count passes"
    assert compare(base, growth, report=False) == 1, "required growth fails"
    assert compare(base, reduced, report=False) == 0, "a reduction passes"
    assert compare(growth, base, report=False) == 0, "a reduction from the other direction passes"

    # The re-baseline binds one exact gap: the same identities and counts pass; any drift fails.
    record = {
        "schema": REBASE_SCHEMA,
        "accepted_at": "2026-11-28T00:00:00Z",
        "accepted_by": "e2e",
        "approver": "approver",
        "acceptance_ref": "01a22276-4e34-7292-9ae9-2912e3056c60",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "gap_sha256": gap_digest(growth),
        "base_required_absent": counts(base)["required_absent"],
        "required_absent": counts(growth)["required_absent"],
    }
    assert check_rebase(record, growth, base) is None, "a bound re-baseline passes"
    assert check_rebase(
        dict(record, gap_sha256="0" * 64), growth, base
    ), "a re-baseline for another gap fails"
    assert check_rebase(
        dict(record, acceptance_ref=""), growth, base
    ), "a re-baseline with no decision fails"
    assert check_rebase(
        dict(record, required_absent=99), growth, base
    ), "a re-baseline with the wrong count fails"
    assert check_rebase(
        dict(record, base_required_absent=0), growth, base
    ), "a re-baseline naming a different base fails"
    assert gap_digest(equal) != gap_digest(growth), "a different gap has a different digest"

    # The production path, not only `compare()`: every case below calls the function `main()` calls.
    with tempfile.TemporaryDirectory() as tmp:
        missing = Path(tmp) / "no-rebase.json"
        decision = Path(tmp) / "rebase.json"
        decision.write_text(json.dumps(record), encoding="utf-8")
        assert gate(base, equal, missing) == 0, "a flat record passes the production gate"
        assert gate(base, optional_growth, missing) == 1, (
            "optional growth fails the production gate"
        )
        assert gate(base, growth, missing) == 1, "required growth fails without a decision"
        assert gate(base, growth, decision) == 0, "a bound re-baseline accepts required growth"
        assert gate(base, optional_growth, decision) == 1, (
            "the same decision cannot accept optional growth"
        )

    wrapped = 'window.CONVEYOR_STANDARDS = ' + json.dumps(base) + ";\n"
    assert load_text(wrapped) == base, "the wrapper round-trips"
    try:
        load_text("not a record")
    except ValueError:
        pass
    else:
        raise AssertionError("a missing object must not parse")

    # The base read (#1319): a base carrying the pack is read alone; one that does not falls
    # back to the published ref; both missing is a named refusal.
    def base_has(ref: str) -> bool:
        return ref == "base"

    def base_show(ref: str) -> str:
        assert ref == "base", "the published ref must not be consulted when the base has the pack"
        return wrapped

    assert load_ref("base", show=base_show, exists=base_has) == base

    def pack_only(ref: str) -> bool:
        return ref == PACK_REF

    def pack_show(ref: str) -> str:
        assert ref == PACK_REF, "the base must not be read when it has no pack"
        return wrapped

    assert load_ref("gone", show=pack_show, exists=pack_only) == base

    def none_exists(ref: str) -> bool:
        return False

    try:
        load_ref("gone", show=pack_show, exists=none_exists)
    except ValueError as error:
        assert PACK_REF in str(error), "the refusal must name the published ref"
    else:
        raise AssertionError("neither ref carrying the pack must refuse")
    # The register ratchet: one measured high-water record; growth fails, a reduction passes,
    # a new finding class with rows fails, and a missing baseline is unprovable.
    def register_doc(*checks: str) -> dict[str, Any]:
        return {"findings": [{"check": check} for check in checks]}

    with tempfile.TemporaryDirectory() as tmp:
        registers = Path(tmp) / "registers.json"
        baseline = Path(tmp) / "baseline.json"
        baseline.write_text(
            json.dumps(
                {
                    "schema": REGISTER_SCHEMA,
                    "measured_at": "2026-12-04T00:00:00Z",
                    "counts": {"adr_missing_row": 2, "risk_incomplete": 1},
                }
            ),
            encoding="utf-8",
        )
        registers.write_text(
            json.dumps(register_doc("adr_missing_row", "adr_missing_row", "risk_incomplete")),
            encoding="utf-8",
        )
        assert register_gate(registers, baseline) == 0, "a flat register passes"
        registers.write_text(
            json.dumps(
                register_doc(
                    "adr_missing_row", "adr_missing_row", "adr_missing_row", "risk_incomplete"
                )
            ),
            encoding="utf-8",
        )
        assert register_gate(registers, baseline) == 1, "a growing register fails"
        registers.write_text(
            json.dumps(register_doc("adr_missing_row", "risk_new")),
            encoding="utf-8",
        )
        assert register_gate(registers, baseline) == 1, "a new finding class fails"
        registers.write_text(json.dumps(register_doc()), encoding="utf-8")
        assert register_gate(registers, baseline) == 0, "a cleared register passes"
        assert register_gate(registers, Path(tmp) / "missing.json") == 2, (
            "a missing baseline is unprovable"
        )
    print("check-evidence-ratchet: self-test ok")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--base",
        help="the git ref whose standards record is the floor (on a PR, the merge-base)",
    )
    parser.add_argument("--head", type=Path, default=DEFAULT_HEAD, help="the record to check")
    parser.add_argument(
        "--rebase",
        type=Path,
        default=DEFAULT_REBASE,
        help="the recorded re-baseline the head may match instead of the base",
    )
    parser.add_argument(
        "--registers",
        type=Path,
        default=None,
        help="a check-registers.py report to ratchet against --registers-baseline instead of "
        "the standards record",
    )
    parser.add_argument(
        "--registers-baseline",
        type=Path,
        default=DEFAULT_REGISTERS_BASELINE,
        help="the recorded register high-water counts (register-ratchet/v1)",
    )
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    if args.registers is not None:
        return register_gate(args.registers, args.registers_baseline)
    if not args.base:
        parser.error("--base is required unless --registers is given")
    try:
        base = load_ref(args.base)
        head_text = args.head.read_text(encoding="utf-8")
        head = load_text(head_text)
    except (OSError, ValueError, json.JSONDecodeError) as error:
        print(f"check-evidence-ratchet: {error}", file=sys.stderr)
        return 2
    return gate(base, head, args.rebase)


if __name__ == "__main__":
    sys.exit(main())
