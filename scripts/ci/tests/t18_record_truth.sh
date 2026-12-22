#!/usr/bin/env bash
# t18_record_truth.sh — T18 project record reconciliation (conveyor#3190).
#
# @verify=RECTP1.1 — the seed row carries a measured status and the current T18 issue list
# @verify=RECTP1.2 — the seed status agrees with the closure review and receipt state
# @verify=RECTP2.1 — the two receipt-absent rows, Open items and Decision agree
# @verify=RECTP2.2 — the open-items ledger matches the review and the harness proves both directions
#
# Offline: reads the committed record; fetches the design-pack build output when it is absent so
# build-coverage.py --check and seed_status_drift.sh can run. Each scenario runs alone:
#   bash scripts/ci/tests/t18_record_truth.sh [RECTP1.1|RECTP1.2|RECTP2.1|RECTP2.2]
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

want="${1:-all}"
case "$want" in
  all|RECTP1.1|RECTP1.2|RECTP2.1|RECTP2.2) ;;
  *)
    echo "usage: bash scripts/ci/tests/t18_record_truth.sh [RECTP1.1|RECTP1.2|RECTP2.1|RECTP2.2]" >&2
    exit 2
    ;;
esac

if [ ! -f docs/design/data/manifest.json ]; then
  bash scripts/ci/fetch-design-pack.sh --offline >/dev/null 2>&1 \
    || bash scripts/ci/fetch-design-pack.sh >/dev/null 2>&1 \
    || true
fi

python3 -I - "$ROOT" "$want" <<'PY'
import json
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

root = pathlib.Path(sys.argv[1])
want = sys.argv[2]

SEED = "seed/programme.json"
REVIEW = "docs/evidence/standards-authoring/closure-review/T18.md"
LEDGER = "docs/evidence/closure-open-items.json"
RECEIPT = "docs/evidence/t18-acceptance/record-reconcile/receipt.json"
FRESH = "docs/evidence/t18-acceptance/receipt-fresh.json"

DELIVERED = {559, 562, 563, 564, 565, 566, 848}
OPEN_UNITS = {3141, 3179, 3180}
T18_LEDGER_ROWS = (
    "output-01a2662c-95f2-740d-8635-f67b00f4a216",
    "output-01a275b2-050d-7440-90fa-798c3126adaa",
)
ROW_SCRIPTS = {
    "four-state": (
        "every spec asserts empty, error, happy and one refusal",
        ("web_four_state.sh", "t18_capability.py"),
    ),
    "no-fixture": (
        "no production screen renders a fixture",
        ("web_no_fixture.sh", "t18_capability.py"),
    ),
}


def text(rel, base=None):
    path = (base or root) / rel
    assert path.is_file(), f"{rel} is missing"
    return path.read_text(encoding="utf-8")


def run_cmd(cmd, timeout=240):
    proc = subprocess.run(
        cmd,
        cwd=str(root),
        capture_output=True,
        text=True,
        timeout=timeout,
        check=False,
    )
    return proc.returncode, proc.stdout or "", proc.stderr or ""


def seed_row(base=None):
    data = json.loads(text(SEED, base))
    row = next((p for p in data.get("projects", []) if p.get("key") == "T18"), None)
    assert row is not None, "seed/programme.json carries no T18 row"
    return row


def md_section(source, heading):
    match = re.search(
        r"(?ms)^## " + re.escape(heading) + r"[ \t]*$(.*?)(?=^## |\Z)", source
    )
    return match.group(1) if match else ""


def open_items_body(source):
    lines = [line.strip() for line in md_section(source, "Open items").splitlines()]
    lines = [line for line in lines if line and not line.startswith("<!--")]
    return "\n".join(lines)


def is_none_body(body):
    if not body:
        return True
    return any(
        re.fullmatch(r"(?i)(none|no open items)\.?", line.strip())
        for line in body.splitlines()
    )


def parse_rows(source):
    rows = []
    for line in md_section(source, "Outcome vs acceptance").splitlines():
        line = line.strip()
        if not line.startswith("|"):
            continue
        cells = [cell.strip() for cell in line.strip("|").split("|")]
        if len(cells) < 3 or set(cells[0]) <= set("-: "):
            continue
        if cells[0].lower() == "acceptance gate":
            continue
        rows.append(cells)
    return rows


def find_row(rows, needle):
    needle_l = needle.lower()
    for row in rows:
        if needle_l in row[0].lower():
            return row
    return None


def load_receipt():
    path = root / RECEIPT
    if not path.is_file():
        return None, [f"recorded run receipt {RECEIPT} is missing"]
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        return None, [f"recorded run receipt {RECEIPT} is unreadable: {error}"]
    problems = []
    if not isinstance(data, dict):
        return None, [f"recorded run receipt {RECEIPT} is not a JSON object"]
    head_sha = data.get("head_sha")
    if not isinstance(head_sha, str) or not re.fullmatch(r"[0-9a-f]{40}", head_sha):
        problems.append("the recorded run receipt names no 40-hex head_sha")
    checks = data.get("checks")
    if not isinstance(checks, list) or not checks:
        problems.append("the recorded run receipt carries no checks list")
        checks = []
    for entry in checks:
        if not isinstance(entry, dict):
            problems.append("a recorded run receipt check is not an object")
            continue
        command = entry.get("command")
        if not isinstance(command, str) or not command.strip():
            problems.append("a recorded run receipt check names no command")
        if entry.get("exit") != 0:
            problems.append(
                f"the recorded run check for {command!r} has exit {entry.get('exit')!r}, not 0"
            )
        result = entry.get("result")
        if not isinstance(result, str) or not result.strip():
            problems.append(
                f"the recorded run check for {command!r} names no result"
            )
    return data, problems


def row_receipt_problems(evidence, receipt, scripts):
    problems = []
    if RECEIPT not in evidence:
        problems.append(f"the row does not cite the recorded receipt {RECEIPT}")
    for script in scripts:
        if script not in evidence:
            problems.append(f"the row does not name the command {script}")
    if receipt is None:
        problems.append("no recorded run receipt is readable")
        return problems
    checks = [c for c in receipt.get("checks", []) if isinstance(c, dict)]
    for script in scripts:
        matching = [
            c for c in checks if script in str(c.get("command") or "")
        ]
        if not matching:
            problems.append(
                f"the recorded receipt carries no check naming the command {script}"
            )
        elif not any(c.get("exit") == 0 for c in matching):
            problems.append(
                f"the recorded receipt's {script} check did not exit 0"
            )
    if not re.fullmatch(r"[0-9a-f]{40}", str(receipt.get("head_sha") or "")):
        problems.append("the recorded receipt names no head SHA")
    return problems


def rows_state(source, receipt, receipt_problems):
    """Return ({key: (receipted, problems)}, receipted flags) for the two gates."""
    rows = parse_rows(source)
    results = {}
    for key, (gate, scripts) in ROW_SCRIPTS.items():
        row = find_row(rows, gate)
        if row is None:
            results[key] = (False, [f"the acceptance table has no row for {gate!r}"])
            continue
        evidence = row[2] if len(row) > 2 else ""
        rp = list(receipt_problems) + row_receipt_problems(evidence, receipt, scripts)
        results[key] = (not rp, rp)
    return results


def decision_claims_open(decision):
    scrub = re.sub(r"(?i)\b(?:no|zero|without)\s+open[\s-]*items?\b", " ", decision)
    scrub = re.sub(r"(?i)\bno\s+open\s+item\s+remains?\b", " ", scrub)
    return bool(
        re.search(
            r"(?i)\b(?:open[\s-]*items?|remains?\s+open|left\s+open|recorded\s+as\s+open)\b",
            scrub,
        )
    )


def open_item_carries(body, key):
    keyword = "four-state" if key == "four-state" else "fixture"
    return bool(
        re.search(rf"(?i){keyword}", body)
        and re.search(r"(?i)\bowner\b", body)
        and re.search(r"(?:issue:[1-9][0-9]*|#[1-9][0-9]*)", body)
    )


def judge_review(source, receipt, receipt_problems):
    """The table, ## Open items and Decision must state the same position."""
    problems = []
    body = open_items_body(source)
    none = is_none_body(body)
    decision = md_section(source, "Decision")
    state = rows_state(source, receipt, receipt_problems)
    for key, (receipted, rp) in state.items():
        gate = ROW_SCRIPTS[key][0]
        if find_row(parse_rows(source), gate) is None:
            problems.append(f"contradiction: the acceptance table has no {key} row: {rp}")
            continue
        if not receipted:
            if not open_item_carries(body, key):
                problems.append(
                    "contradiction: the "
                    f"{key} row is not receipted ({'; '.join(rp)}) and is not listed under "
                    "## Open items with an owner and an open carrier"
                )
    both_receipted = all(receipted for receipted, _ in state.values())
    if both_receipted:
        if not none:
            problems.append(
                "contradiction: the acceptance rows bind recorded run receipts while "
                "## Open items is not None"
            )
        if decision_claims_open(decision):
            problems.append(
                "contradiction: the acceptance rows bind recorded run receipts while "
                "the Decision still records open items"
            )
    else:
        if none:
            problems.append(
                "contradiction: ## Open items is None while the acceptance table "
                "carries a row without a recorded run receipt"
            )
        if not decision_claims_open(decision):
            problems.append(
                "contradiction: the Decision does not record the open items the "
                "acceptance table carries"
            )
    return problems, both_receipted, none


def seed_problems(base=None, run_coverage=True):
    problems = []
    row = seed_row(base)
    meta = row.get("meta") or {}
    status = str(row.get("status") or "")
    if status != "closed":
        problems.append(
            f"T18 seed status is {status!r}, expected 'closed' for the reconciled record"
        )
    measured = str(meta.get("measured_status") or "")
    if measured != "built":
        problems.append(
            f"T18 seed meta.measured_status is {measured!r}, expected 'built' (not 'proposed')"
        )
    try:
        issues = {int(number) for number in meta.get("issues") or []}
    except (TypeError, ValueError):
        problems.append("T18 seed meta.issues is not a list of issue numbers")
        issues = set()
    missing = sorted((DELIVERED | OPEN_UNITS) - issues)
    if missing:
        problems.append(f"T18 seed meta.issues misses {missing}")
    if run_coverage:
        rc, out, err = run_cmd(["python3", "scripts/build-coverage.py", "--check"])
        if rc != 0:
            tail = (err or out).strip().splitlines()
            problems.append(
                "python3 scripts/build-coverage.py --check exited "
                f"{rc}" + (f": {tail[-1]}" if tail else "")
            )
    return problems


def derive_status(open_none, both_receipted):
    return "closed" if (open_none and both_receipted) else "active"


def status_problem(row, open_none, both_receipted):
    expected = derive_status(open_none, both_receipted)
    actual = str(row.get("status") or "")
    if actual != expected:
        return (
            f"seed status {actual!r} disagrees with the reconciled expectation "
            f"{expected!r} (Open items None={open_none}, both rows receipted={both_receipted})"
        )
    return None


def check_rectp1_1():
    problems = seed_problems(run_coverage=True)
    # Negative fixture: the measured_status proposed row is refused.
    with tempfile.TemporaryDirectory(prefix="t18-rt-p11-") as tmp:
        tmp_root = pathlib.Path(tmp)
        (tmp_root / "seed").mkdir(parents=True)
        data = json.loads(text(SEED))
        row = next(p for p in data["projects"] if p.get("key") == "T18")
        row.setdefault("meta", {})["measured_status"] = "proposed"
        (tmp_root / SEED).write_text(json.dumps(data), encoding="utf-8")
        negative = seed_problems(tmp_root, run_coverage=False)
    if not any("proposed" in problem for problem in negative):
        problems.append(
            "negative fixture: a T18 seed row with measured_status proposed was accepted"
        )
    return problems, (
        "seed T18 measured_status built; meta.issues names the delivered units and "
        "#3141, #3179, #3180; build-coverage.py --check exits 0"
    )


def check_rectp1_2():
    problems = []
    source = text(REVIEW)
    receipt, receipt_problems = load_receipt()
    state = rows_state(source, receipt, receipt_problems)
    both_receipted = all(receipted for receipted, _ in state.values())
    open_none = is_none_body(open_items_body(source))
    row = seed_row()
    problem = status_problem(row, open_none, both_receipted)
    if problem:
        problems.append(problem)
    expected = derive_status(open_none, both_receipted)
    if expected == "closed":
        measured = str((row.get("meta") or {}).get("measured_status") or "")
        if measured != "built":
            problems.append(
                f"closed T18 seed row carries measured_status {measured!r}, expected 'built'"
            )
    fresh = json.loads(text(FRESH))
    if fresh.get("verdict") != "green":
        problems.append(
            f"receipt-fresh.json verdict is {fresh.get('verdict')!r}, expected 'green'"
        )
    checks = fresh.get("checks") or []
    if len(checks) != 17:
        problems.append(f"receipt-fresh.json carries {len(checks)} checks, expected 17")
    by_id = {c.get("id"): c for c in checks if isinstance(c, dict)}
    for check_id in ("T18-project", "T18-capability"):
        if (by_id.get(check_id) or {}).get("result") != "pass":
            problems.append(
                f"receipt-fresh.json check {check_id} is not pass"
            )
    rc, out, err = run_cmd(["bash", "scripts/ci/tests/seed_status_drift.sh"], timeout=240)
    if rc != 0:
        tail = (err or out).strip().splitlines()
        problems.append(
            f"bash scripts/ci/tests/seed_status_drift.sh exited {rc}"
            + (f": {tail[-1]}" if tail else "")
        )
    # Negative fixture: an open item with an active expectation refuses a closed row.
    with tempfile.TemporaryDirectory(prefix="t18-rt-p12-") as tmp:
        tmp_root = pathlib.Path(tmp)
        (tmp_root / "seed").mkdir(parents=True)
        data = json.loads(text(SEED))
        fixture_row = next(p for p in data["projects"] if p.get("key") == "T18")
        fixture_row["status"] = "closed"
        (tmp_root / SEED).write_text(json.dumps(data), encoding="utf-8")
        negative = status_problem(
            seed_row(tmp_root), open_none=False, both_receipted=False
        )
    if not negative or "active" not in negative:
        problems.append(
            "negative fixture: a closed seed row over an unreceipted open item was accepted"
        )
    return problems, (
        f"seed status {row.get('status')} agrees with the closure review and receipt state "
        f"(Open items None={open_none}, both rows receipted={both_receipted}); "
        "seed_status_drift.sh exits 0"
    )


def check_rectp2_1():
    problems = []
    source = text(REVIEW)
    receipt, receipt_problems = load_receipt()
    judge, both, none = judge_review(source, receipt, receipt_problems)
    problems.extend(judge)
    for cmd in (
        ["bash", "scripts/ci/tests/web_four_state.sh"],
        ["bash", "scripts/ci/tests/web_no_fixture.sh"],
    ):
        rc, out, err = run_cmd(cmd)
        if rc != 0:
            tail = (err or out).strip().splitlines()
            problems.append(
                f"`{' '.join(cmd)}` exited {rc} at HEAD"
                + (f": {tail[-1]}" if tail else "")
            )
    # #3188: the capability gate now declares Execution and the #3179 development surfaces and
    # requires the #3141/#3179/#3180 unit harnesses, so it is truthfully red at this head until
    # those units land. The receipt recorded its exit 0 at b154b5e before those gaps were named;
    # at HEAD it may pass or exit 1 naming only the declared harnesses that are still missing
    # (the #3179 and #3180 harnesses exist once those units land; #3141 remains a named gap),
    # never fail for another reason.
    rc, out, err = run_cmd(["python3", "scripts/ci/tests/t18_capability.py"])
    if rc != 0:
        combined = (out or "") + (err or "")
        declared = (
            "scripts/ci/tests/t18_delivery_view.sh",
            "scripts/ci/tests/t18_development_surfaces.sh",
            "scripts/ci/tests/repository_scope.sh",
        )
        still_missing = [path for path in declared if not (root / path).is_file()]
        fail_lines = [
            line.strip()
            for line in combined.splitlines()
            if line.strip().startswith("FAIL")
        ]
        harness_only = (
            bool(fail_lines)
            and len(fail_lines) == len(still_missing)
            and all(
                "harness:" in line and any(path in line for path in declared)
                for line in fail_lines
            )
        )
        named = all(
            any(path in line for line in fail_lines) for path in still_missing
        )
        if rc != 1 or not still_missing or not harness_only or not named:
            tail = combined.strip().splitlines()
            problems.append(
                f"`python3 scripts/ci/tests/t18_capability.py` exited {rc} at HEAD"
                + (f": {tail[-1]}" if tail else "")
            )
    rc, out, err = run_cmd(["bash", "scripts/ci/tests/closure_reviews.sh"])
    if rc != 0:
        tail = (err or out).strip().splitlines()
        problems.append(
            f"bash scripts/ci/tests/closure_reviews.sh exited {rc}"
            + (f": {tail[-1]}" if tail else "")
        )
    head = (receipt or {}).get("head_sha", "unknown")
    return problems, (
        f"the two rows bind the recorded run receipt at {head}; "
        "Open items and the Decision agree; closure_reviews.sh exits 0"
    )


def ledger_problems(ledger_doc, expected_items):
    problems = []
    rows = [
        row
        for row in ledger_doc.get("reviews", [])
        if isinstance(row, dict) and "T18" in str(row.get("title") or "")
    ]
    found = {row.get("review") for row in rows}
    for review_id in T18_LEDGER_ROWS:
        if review_id not in found:
            problems.append(f"the ledger has no T18 row for {review_id}")
    for row in rows:
        items = row.get("items")
        if not isinstance(items, list):
            problems.append(
                f"ledger T18 entry {row.get('review')} has no items list"
            )
            continue
        texts = [
            " ".join(str(entry.get("text", "")).split())
            for entry in items
            if isinstance(entry, dict)
        ]
        if texts != expected_items:
            problems.append(
                f"ledger T18 entry {row.get('review')} items do not match the "
                f"reconciled review: {texts!r} vs {expected_items!r}"
            )
    return problems


def check_rectp2_2():
    problems = []
    source = text(REVIEW)
    body = open_items_body(source)
    none = is_none_body(body)
    expected_items = [] if none else [
        re.sub(r"^\s*(?:[-*+]|\d+[.)])\s*", "", line).strip()
        for line in body.splitlines()
        if line.strip()
    ]
    ledger_doc = json.loads(text(LEDGER))
    problems.extend(ledger_problems(ledger_doc, expected_items))
    rc, out, err = run_cmd(["python3", "scripts/closure-open-items.py", "--check"])
    if rc != 0:
        tail = (err or out).strip().splitlines()
        problems.append(
            f"python3 scripts/closure-open-items.py --check exited {rc}"
            + (f": {tail[-1]}" if tail else "")
        )
    # Negative fixture: a contradictory Open items / Decision pair must be named.
    receipt, receipt_problems = load_receipt()
    decision = md_section(source, "Decision")
    contradictory = source.replace(
        decision,
        decision
        + "\nThe non-uniform four-state coverage and the partial no-fixture check are "
        "recorded as open items, not fabricated as passes.\n",
    )
    judge, _both, _none = judge_review(
        contradictory, receipt, receipt_problems
    )
    blob = " ".join(judge).lower()
    if (
        not judge
        or "contradiction" not in blob
        or "open items" not in blob
        or "decision" not in blob
    ):
        problems.append(
            "negative fixture: a contradictory Open items/Decision pair was not "
            f"refused naming the contradiction (got {judge!r})"
        )
    # Negative fixture: a ledger T18 entry that disagrees with the review must be refused.
    mutated = json.loads(json.dumps(ledger_doc))
    row = next(
        (
            entry
            for entry in mutated.get("reviews", [])
            if isinstance(entry, dict)
            and entry.get("review") == T18_LEDGER_ROWS[1]
        ),
        None,
    )
    if row is not None:
        row["items"] = [
            {"text": "a stale open item", "carrier": "issue:3069", "evidence": "fixture"}
        ]
    mismatch = ledger_problems(mutated, expected_items)
    if not any("T18" in problem for problem in mismatch):
        problems.append(
            "negative fixture: a ledger T18 entry disagreeing with the review was accepted"
        )
    return problems, (
        "the T18 ledger entries match the reconciled review; "
        "closure-open-items.py --check exits 0; contradictory fixtures are refused"
    )


SCENARIOS = {
    "RECTP1.1": check_rectp1_1,
    "RECTP1.2": check_rectp1_2,
    "RECTP2.1": check_rectp2_1,
    "RECTP2.2": check_rectp2_2,
}

selected = list(SCENARIOS) if want == "all" else [want]
failed = False
for sid in selected:
    try:
        problems, detail = SCENARIOS[sid]()
    except Exception as error:  # noqa: BLE001 — a raised check is a failed scenario
        problems, detail = [f"harness error: {error}"], ""
    if problems:
        failed = True
        for problem in problems:
            print(f"FAIL: {sid} {problem}")
    else:
        print(f"ok: {sid} {detail}")
sys.exit(1 if failed else 0)
PY
