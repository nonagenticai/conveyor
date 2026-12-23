#!/usr/bin/env python3
"""#2997 — the owned residual set for the action claims that are not yet proven.

Every action row in `docs/evidence/claims.json` is either `PROVEN` by an executed probe or named
here as an exact residual: its class, the obstacle the probe measured, an owner and a review date.
The write-class (write, publish, destructive, spend, send) rows are owned by `scripts/claims/write-bindings.json` (the binding
map, the live-probe receipts and its own residual set); this file owns every other non-PROVEN
action row. Together the two files leave no non-PROVEN action row unowned.

A residual is a named gap, never a proof. `--check` refuses:

  * a residual entry missing its class, reason, owner or review date;
  * a residual entry whose class or reason disagrees with the ledger — the class is earned from the
    measured reason, not hand-typed, so a re-measured row must be regenerated, not papered over;
  * a non-PROVEN action row that is neither `PROVEN`, nor write-class (owned by the binding map),
    nor named here — the "no unowned non-PROVEN row" rule;
  * a residual that names a PROVEN row, a write-class row, or a row the ledger does not carry;
  * a non-PROVEN action row that does not name this unit (#2997) as its remediation;
  * the two typed-503 rows that are honestly empty, if any of them is treated as a residual.

The two typed `503 action-service-unconfigured` rows stay `HONEST-EMPTY`: a credential the estate
has not supplied is an honest absence, not a residual gap. They are not in the residual set; under
#3043 their ledger remediation link names the open owning unit (#2997) like every non-PROVEN row.

    python3 -I scripts/claims/action-residuals.py --generate         # write the residual set
    python3 -I scripts/claims/action-residuals.py --check            # exact and complete (ACT.P4.1)
    python3 -I scripts/claims/action-residuals.py --class intake --check   # ACT.P1.2
    python3 -I scripts/claims/action-residuals.py --class broker --check   # ACT.P3.2
    python3 -I scripts/claims/action-residuals.py --class fixture --live \
        --token-file /tmp/t.token --base-url https://conveyor.nonagentic.ai   # ACT.P3.1
    python3 -I scripts/claims/action-residuals.py --summary          # counts by class / owner
    python3 -I scripts/claims/action-residuals.py --self-test        # the pure rules on fixtures

Python 3 stdlib only.
"""

from __future__ import annotations

import argparse
import datetime as dt
import importlib.util
import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
LEDGER = ROOT / "docs" / "evidence" / "claims.json"
RESIDUALS = ROOT / "scripts" / "claims" / "action-residuals.json"
BINDINGS = ROOT / "scripts" / "claims" / "write-bindings.json"
SCHEMA = "action-residuals/v1"
POLICY_VERSION = 1
# The unit that owns every non-PROVEN action row's remediation link (the studio claims feed).
REMEDIATION = "#2997"
WRITE_CLASSES = ("write", "publish", "destructive", "spend", "send")
REVIEW_AT = "2027-01-12"

# The classes and the role that resolves each. A class is earned from the probe's measured reason
# (classify); the owner and the review date are the record the studio feed reads. The role names,
# never a person, because the residual is a standing assignment, not a signed decision.
POLICY: dict[str, tuple[str, str]] = {
    # The action is served by a build newer than the one that answered the sweep.
    "intake": ("release-manager", REVIEW_AT),
    # The action is declared but the deployed manifest does not serve it (deploy lag / next intake).
    "missing": ("release-manager", REVIEW_AT),
    # The probe could not synthesise or discover an input the action requires.
    "fixture": ("solution-architect", REVIEW_AT),
    # The action answered 422: the synthesised input is not one the handler accepts.
    "rejected": ("solution-architect", REVIEW_AT),
    # The action is broker-only: an HTTP 403 internal_action, provable only in process.
    "broker": ("solution-architect", REVIEW_AT),
    # An upstream provider refused the credential; no local grant fixes it.
    "upstream": ("operations", REVIEW_AT),
    # A 2xx whose body did not satisfy the output schema.
    "schema": ("solution-architect", REVIEW_AT),
    # A status no rule covers yet.
    "unclassified": ("operations", REVIEW_AT),
}
CLASSES = tuple(POLICY)


def read(path: pathlib.Path) -> str:
    return path.read_text(encoding="utf-8")


def load_json(path: pathlib.Path) -> dict:
    try:
        document = json.loads(read(path))
    except json.JSONDecodeError as error:
        raise SystemExit(f"action-residuals: {path} is not JSON: {error}")
    if not isinstance(document, dict):
        raise SystemExit(f"action-residuals: {path} is not a JSON object")
    return document


def action_rows(ledger: dict) -> list[dict]:
    return [row for row in ledger.get("rows", []) if row.get("kind") == "action"]


def measured_effect(row: dict) -> str | None:
    detail = (row.get("evidence") or {}).get("detail")
    return detail.get("effect") if isinstance(detail, dict) else None


def write_owned(bindings: dict) -> set[str]:
    """The action names the binding map already owns: bound, live-probed or residual."""
    owned: set[str] = set()
    for section in ("bindings", "residuals", "live_probes"):
        named = bindings.get(section)
        if isinstance(named, dict):
            owned.update(named)
    return owned


def is_write_claim(row: dict, bindings: dict) -> bool:
    """A row is write-class when its measured effect is one, or the map already owns its name."""
    return measured_effect(row) in WRITE_CLASSES or row.get("subject") in write_owned(bindings)


def classify(row: dict) -> str:
    """The residual class earned by the probe's measured verdict and reason.

    Pure and total: every non-PROVEN, non-write action row lands in exactly one class, so the set
    cannot silently drop a row. A new reason the policy does not recognise is `unclassified`, which
    still carries an owner and a review date rather than falling through.
    """
    verdict = row.get("verdict")
    if verdict == "MISSING":
        return "missing"
    reason = (row.get("reason") or "").lower()
    if "broker-only internal action" in reason or "internal (broker-only)" in reason:
        return "broker"
    if "the branch declares it; the deployed" in reason:
        return "intake"
    if "landed" in reason and "after the deployed" in reason:
        return "intake"
    # The policy defines `missing` as an action declared but not served by the deployed manifest
    # (deploy lag / next intake). A reason that says exactly that earns `missing`, not `intake`
    # ("served by a build newer than the one that answered the sweep").
    if "declared at main after the 06:37 intake sweep" in reason:
        return "missing"
    if "not served by the deployed manifest" in reason:
        return "missing"
    if "no live invocation yet" in reason:
        return "missing"
    if "upstream entitlement refusal" in reason:
        return "upstream"
    if "input fixture absent" in reason:
        return "fixture"
    if "input rejected" in reason:
        return "rejected"
    if "body does not satisfy" in reason:
        return "schema"
    if "unclassified status" in reason:
        return "unclassified"
    return "unclassified"


def is_honest_empty(row: dict) -> bool:
    """The two typed 503 rows: a credential the estate has not supplied, not a residual gap."""
    reason = row.get("reason") or ""
    return row.get("verdict") == "HONEST-EMPTY" and "not configured (503" in reason


def expected_residuals(ledger: dict, bindings: dict) -> dict[str, dict]:
    """Every non-PROVEN action row that this file owns, with the class and reason it earns."""
    out: dict[str, dict] = {}
    for row in action_rows(ledger):
        if row.get("verdict") == "PROVEN" or is_honest_empty(row):
            continue
        if is_write_claim(row, bindings):
            continue
        cls = classify(row)
        out[row["subject"]] = {"class": cls, "reason": row.get("reason") or ""}
    return out


def build(ledger: dict, bindings: dict) -> dict:
    expected = expected_residuals(ledger, bindings)
    residuals: dict[str, dict] = {}
    for subject in sorted(expected):
        cls = expected[subject]["class"]
        owner, review_at = POLICY[cls]
        residuals[subject] = {
            "class": cls,
            "reason": expected[subject]["reason"],
            "owner": owner,
            "review_at": review_at,
        }
    return {
        "schema": SCHEMA,
        "policy_version": POLICY_VERSION,
        "remediation": REMEDIATION,
        "residuals": residuals,
    }


def _valid_date(value: object) -> bool:
    if not isinstance(value, str) or not value.strip():
        return False
    try:
        dt.date.fromisoformat(value)
        return True
    except ValueError:
        return False


def check(
    ledger: dict,
    document: dict,
    bindings: dict,
    *,
    only_class: str | None = None,
    remediation: str = REMEDIATION,
) -> list[str]:
    """The rules `--check` (and `--class X --check`) enforces. Pure, so `--self-test` drives it."""
    failures: list[str] = []
    if document.get("schema") != SCHEMA:
        failures.append(f"residual schema is {document.get('schema')!r}, expected {SCHEMA!r}")
    entries = document.get("residuals")
    if not isinstance(entries, dict):
        return failures + ["the residual file has no residuals object"]

    expected = expected_residuals(ledger, bindings)
    rows = {row["subject"]: row for row in action_rows(ledger)}

    def in_scope(cls: str) -> bool:
        return only_class is None or cls == only_class

    for subject, entry in sorted(entries.items()):
        if not isinstance(entry, dict):
            failures.append(f"action:{subject}: a residual is not an object")
            continue
        cls = entry.get("class")
        reason = entry.get("reason")
        owner = entry.get("owner")
        review_at = entry.get("review_at")
        if cls not in CLASSES:
            failures.append(
                f"action:{subject}: residual class {cls!r} is not one of {', '.join(CLASSES)}"
            )
        if not isinstance(reason, str) or not reason.strip():
            failures.append(f"action:{subject}: residual has no reason")
        if not isinstance(owner, str) or not owner.strip():
            failures.append(f"action:{subject}: residual has no owner")
        if not _valid_date(review_at):
            failures.append(
                f"action:{subject}: residual review date {review_at!r} is not an ISO date"
            )
        if only_class is not None and cls != only_class:
            continue
        row = rows.get(subject)
        if row is None:
            failures.append(
                f"action:{subject}: the residual names a row the ledger does not carry"
            )
            continue
        if row.get("verdict") == "PROVEN":
            failures.append(f"action:{subject}: a residual is reported PROVEN")
            continue
        if is_honest_empty(row):
            failures.append(
                f"action:{subject}: an honestly-empty (503) row is not a residual"
            )
            continue
        if is_write_claim(row, bindings):
            failures.append(
                f"action:{subject}: a write-class row is owned by the binding map, not this set"
            )
            continue
        want = expected.get(subject)
        if want is None:
            failures.append(f"action:{subject}: the ledger does not measure it as a residual claim")
            continue
        if cls != want["class"]:
            failures.append(
                f"action:{subject}: residual class {cls!r} disagrees with the measured "
                f"{want['class']!r}; regenerate the residual set"
            )
        if isinstance(reason, str) and reason.strip() and reason != want["reason"]:
            failures.append(
                f"action:{subject}: residual reason is stale against the ledger; regenerate"
            )

    # Completeness: every owned non-PROVEN row is named exactly once.
    for subject, want in sorted(expected.items()):
        if not in_scope(want["class"]):
            continue
        if subject not in entries:
            failures.append(
                f"action:{subject}: non-PROVEN ({want['class']}) and not named in the residual set"
            )

    # Remediation: every non-PROVEN action row (write-class included) names this unit.
    if only_class is None:
        for row in action_rows(ledger):
            if row.get("verdict") == "PROVEN" or is_honest_empty(row):
                continue
            if row.get("remediation_issue") != remediation:
                failures.append(
                    f"action:{row['subject']}: non-PROVEN but remediation is "
                    f"{row.get('remediation_issue')!r}, not {remediation!r}"
                )
    else:
        for row in action_rows(ledger):
            if row.get("verdict") == "PROVEN" or is_honest_empty(row):
                continue
            if is_write_claim(row, bindings):
                continue
            if classify(row) == only_class and row.get("remediation_issue") != remediation:
                failures.append(
                    f"action:{row['subject']}: {only_class} row remediation is "
                    f"{row.get('remediation_issue')!r}, not {remediation!r}"
                )
    return failures


def report(ledger: dict, document: dict, bindings: dict) -> dict:
    """Counts by class and owner, and any class of non-PROVEN rows with no owner at all."""
    entries = document.get("residuals") if isinstance(document.get("residuals"), dict) else {}
    by_class: dict[str, int] = {}
    by_owner: dict[str, int] = {}
    for entry in entries.values():
        if not isinstance(entry, dict):
            continue
        cls = entry.get("class") or "unclassified"
        owner = entry.get("owner") or "<no owner>"
        by_class[cls] = by_class.get(cls, 0) + 1
        by_owner[owner] = by_owner.get(owner, 0) + 1
    expected = expected_residuals(ledger, bindings)
    return {
        "residuals": sum(1 for entry in entries.values() if isinstance(entry, dict)),
        "expected": len(expected),
        "by_class": by_class,
        "by_owner": by_owner,
        "honest_empty": sum(1 for row in action_rows(ledger) if is_honest_empty(row)),
        "write_owned": sum(
            1
            for row in action_rows(ledger)
            if row.get("verdict") != "PROVEN" and not is_honest_empty(row) and is_write_claim(row, bindings)
        ),
    }


def verify_claims():
    spec = importlib.util.spec_from_file_location("verify_claims", ROOT / "scripts" / "verify-claims.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def _reprobe_fixtures(args: argparse.Namespace) -> int:
    """ACT.P3.1: re-probe the fixture-absent rows against the deployed build, with discovery.

    The read sweep already synthesises each input from the action's own schema and resolves a
    required uuid from the tenant's own discovery (`make_resolver`). This runs that same tested
    path over only the rows this set classes as `fixture`, so a discovered id can turn a
    fixture-absent 404 into a 2xx conformance (or a fresh typed reason). The programme tenant is
    never the subject of a destructive probe; these are read actions.
    """
    vc = verify_claims()
    if not args.token_file or not args.token_file.exists():
        raise SystemExit("--class fixture --live needs --token-file with the machine bearer")
    ledger = load_json(LEDGER)
    document = load_json(args.residuals)
    entries = document.get("residuals") if isinstance(document.get("residuals"), dict) else {}
    subjects = {name for name, entry in entries.items() if entry.get("class") == "fixture"}
    rows = [
        row
        for row in action_rows(ledger)
        if row.get("subject") in subjects and row.get("verdict") != "PROVEN"
    ]
    if not rows:
        print("action-residuals: no fixture-class rows to re-probe")
        return 0
    # The same dict objects live in the ledger, so probe_actions' in-place mutations persist.
    failures = vc.probe_actions(
        {"rows": rows}, vc.bearer(args.token_file), args.base_url, None, args.tenant,
        workers=args.workers,
    )
    vc.write_ledger(ledger)
    # Re-derive: a fixture row now carries either a 2xx conformance (PROVEN) or a typed reason.
    unresolved = [
        row
        for row in rows
        if row.get("verdict") not in ("PROVEN",) and classify(row) == "fixture"
    ]
    print(
        f"action-residuals: re-probed {len(rows)} fixture rows; "
        f"{len(rows) - len(unresolved)} resolved, {len(unresolved)} still fixture-absent, "
        f"{failures} FALSE"
    )
    for row in unresolved:
        print(f"action-residuals: residual {row['subject']} — {row.get('reason')}")
    return 0 if not unresolved else 1


def _summary(ledger: dict, document: dict, bindings: dict) -> None:
    info = report(ledger, document, bindings)
    print(
        f"residuals: {info['residuals']} named; expected {info['expected']}; "
        f"write-owned {info['write_owned']}; honest-empty {info['honest_empty']}"
    )
    classes = ", ".join(f"{name} {count}" for name, count in sorted(info["by_class"].items()))
    print(f"residual by class: {classes or 'none'}")
    owners = ", ".join(f"{name} {count}" for name, count in sorted(info["by_owner"].items()))
    print(f"residual by owner: {owners or 'none'}")


def self_test() -> None:
    """The pure rules on fixtures: the class is earned, the set is exact, the guard bites."""

    def row(subject: str, verdict: str, reason: str, effect: str | None = None,
            remediation: str | None = "#2997") -> dict:
        detail = {"effect": effect} if effect else {}
        return {
            "id": f"action:{subject}", "kind": "action", "subject": subject,
            "verdict": verdict, "reason": reason, "evidence": {"detail": detail},
            "remediation_issue": remediation,
        }

    ledger = {"rows": [
        row("a.proven", "PROVEN", "2xx"),
        row("a.write", "UNPROVEN", "effect write: this probe invokes reads", "write"),
        row("a.fixture", "UNPROVEN", "input fixture absent (id): x returned no rows"),
        row("a.rejected", "UNPROVEN", "input rejected (422): bad"),
        row("a.broker", "UNPROVEN", "broker-only internal action (403 internal_action)"),
        row("a.intake", "UNPROVEN", "the branch declares it; the deployed manifest predates it"),
        row("a.missing", "UNPROVEN", "not served by the deployed manifest the last sweep measured"),
        row("a.deploylag", "UNPROVEN", "declared at main after the 06:37 intake sweep"),
        row("a.upstream", "UNPROVEN", "upstream entitlement refusal (403 action-upstream-unauthenticated)"),
        row("a.empty", "HONEST-EMPTY", "typed not configured (503 action-service-unconfigured)",
            remediation=None),
    ]}
    bindings = {
        "bindings": {}, "live_probes": {},
        "residuals": {"a.write": {"class": "write", "reason": "no execution", "owner": "solution-architect",
                                  "review_at": REVIEW_AT}},
    }
    # The class is earned from the reason, not hand-typed.
    assert classify(ledger["rows"][2]) == "fixture"
    assert classify(ledger["rows"][3]) == "rejected"
    assert classify(ledger["rows"][4]) == "broker"
    assert classify(ledger["rows"][5]) == "intake"
    assert classify(ledger["rows"][6]) == "missing"
    assert classify(ledger["rows"][7]) == "missing"
    assert classify(ledger["rows"][8]) == "upstream"
    assert classify(ledger["rows"][0]) == "unclassified"  # proven rows are never residual

    expected = expected_residuals(ledger, bindings)
    assert set(expected) == {
        "a.fixture", "a.rejected", "a.broker", "a.intake", "a.missing", "a.deploylag", "a.upstream"
    }, expected

    document = build(ledger, bindings)
    assert check(ledger, document, bindings) == [], check(ledger, document, bindings)
    assert document["residuals"]["a.fixture"]["owner"] == "solution-architect"

    # A residual with no owner is refused by name.
    broken = json.loads(json.dumps(document))
    del broken["residuals"]["a.fixture"]["owner"]
    assert any("a.fixture" in f and "owner" in f for f in check(ledger, broken, bindings))

    # A stale class (hand-typed) is refused.
    stale = json.loads(json.dumps(document))
    stale["residuals"]["a.rejected"]["class"] = "fixture"
    assert any("a.rejected" in f and "disagrees" in f for f in check(ledger, stale, bindings))

    # A residual that names a PROVEN row is refused.
    proven = json.loads(json.dumps(document))
    proven["residuals"]["a.proven"] = {
        "class": "fixture", "reason": "x", "owner": "solution-architect", "review_at": REVIEW_AT,
    }
    assert any("a.proven" in f and "PROVEN" in f for f in check(ledger, proven, bindings))

    # The honestly-empty 503 row can never be a residual.
    empty = json.loads(json.dumps(document))
    empty["residuals"]["a.empty"] = {
        "class": "fixture", "reason": "x", "owner": "solution-architect", "review_at": REVIEW_AT,
    }
    assert any("a.empty" in f and "honestly-empty" in f for f in check(ledger, empty, bindings))

    # A non-PROVEN row with no remediation fails the feed rule; a missing owner fails validation.
    unremediated = json.loads(json.dumps(ledger))
    unremediated["rows"][2]["remediation_issue"] = None
    assert any("a.fixture" in f and "remediation" in f for f in check(unremediated, document, bindings))

    # A stale remediation pointer to a closed unit (#2596) is refused by name.
    stale_remediation = json.loads(json.dumps(ledger))
    stale_remediation["rows"][2]["remediation_issue"] = "#2596"
    assert any(
        "a.fixture" in f and "#2997" in f and "remediation" in f
        for f in check(stale_remediation, document, bindings)
    )

    # Completeness: dropping an entry names the orphan.
    short = {"schema": SCHEMA, "policy_version": 1, "residuals": {
        k: v for k, v in document["residuals"].items() if k != "a.intake"}}
    assert any("a.intake" in f and "not named" in f for f in check(ledger, short, bindings))

    # --class scopes the completeness arm to that class but keeps the schema arm.
    only = build(ledger, bindings)
    assert check(ledger, only, bindings, only_class="intake") == []

    # A write-class row is owned by the binding map, never this set.
    assert "a.write" not in expected
    over = json.loads(json.dumps(document))
    over["residuals"]["a.write"] = {
        "class": "write", "reason": "x", "owner": "solution-architect", "review_at": REVIEW_AT,
    }
    assert any("a.write" in f and "binding map" in f for f in check(ledger, over, bindings))

    print("action-residuals: self-test passed")


def main() -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--generate", action="store_true", help="write the residual set")
    parser.add_argument("--check", action="store_true", help="the set is exact and complete")
    parser.add_argument("--summary", action="store_true", help="counts by class and owner")
    parser.add_argument("--self-test", action="store_true", help="run the pure rules on fixtures")
    parser.add_argument("--class", dest="only_class", choices=CLASSES,
                        help="scope --check / --live to one residual class")
    parser.add_argument("--live", action="store_true",
                        help="with --class fixture: re-probe the fixture-absent rows with discovery")
    parser.add_argument("--token-file", type=pathlib.Path,
                        help="with --live: the 0600 file holding the machine bearer")
    parser.add_argument("--base-url", default="https://conveyor.nonagentic.ai")
    parser.add_argument("--tenant", default="nonagentic")
    parser.add_argument("--workers", type=int, default=6)
    parser.add_argument("--issue", default=REMEDIATION,
                        help="the remediation unit every non-PROVEN row must name")
    parser.add_argument("--residuals", type=pathlib.Path, default=RESIDUALS)
    args = parser.parse_args()

    if args.self_test:
        self_test()
        return 0

    if args.generate:
        ledger = load_json(LEDGER)
        bindings = load_json(BINDINGS) if BINDINGS.exists() else {}
        document = build(ledger, bindings)
        args.residuals.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8")
        print(
            f"action-residuals: {len(document['residuals'])} residuals -> "
            f"{args.residuals.relative_to(ROOT) if args.residuals.is_relative_to(ROOT) else args.residuals}"
        )
        return 0

    ledger = load_json(LEDGER)
    bindings = load_json(BINDINGS) if BINDINGS.exists() else {}
    document = load_json(args.residuals) if args.residuals.exists() else {}

    if args.summary:
        _summary(ledger, document, bindings)
        return 0

    if args.live:
        if args.only_class != "fixture":
            raise SystemExit("--live is defined only for --class fixture")
        return _reprobe_fixtures(args)

    if args.check:
        remediation = args.issue if str(args.issue).startswith("#") else f"#{args.issue}"
        failures = check(
            ledger, document, bindings, only_class=args.only_class, remediation=remediation
        )
        if failures:
            for failure in failures:
                print(f"action-residuals: FAIL {failure}", file=sys.stderr)
            return 1
        scope = f" (class {args.only_class})" if args.only_class else ""
        print(
            f"action-residuals: the residual set is exact and complete{scope}; "
            f"{len(document.get('residuals', {}))} named"
        )
        return 0

    parser.print_help()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
