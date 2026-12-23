#!/usr/bin/env bash
# conveyor#3191 — T20 walk proof: the apps/walk Organisation destinations executed at the head,
# the view-preset assertion (a seat is a view preset, never a privilege), and the T20 pack
# recording the walk proof instead of "unproven"/"to create".
#
# Offline: the executed Playwright run is the receipt under docs/evidence/t20/walk/; this
# harness reads that receipt against the walk specs, router, feature and T20 pack at HEAD.
#
#   @verify=T20W1.1 the three walk Organisation specs passed at the head; receipt carries the
#                    local command, head SHA and per-test results; route parity recorded
#   @verify=T20W1.2 each destination maps to its executed test names and states; unexercised
#                    states are exact NOT-RUN gaps, never claimed
#   @verify=T20W2.1 entering a seat changes the view preset only, never a privilege; the
#                    assertion is in seat.spec.ts and passed in the executed run at the head
#   @verify=T20W2.2 evidence.md and bdd-pack.md record the executed walk proof; no stale
#                    unproven / only-web-specs / to-create claim remains
#
# Usage: bash scripts/ci/tests/t20_walk_proof.sh [T20W1.1|T20W1.2|T20W2.1|T20W2.2]
# With an id, only that scenario is checked and named (the attestation runs one id at a time).
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(T20W1.1 T20W1.2 T20W2.1 T20W2.2)
fi

python3 - "${ids[@]}" <<'PY'
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

valid = ["T20W1.1", "T20W1.2", "T20W2.1", "T20W2.2"]
want = sys.argv[1:]
for item in want:
    if item not in valid:
        print(f"usage: t20_walk_proof.sh [{'|'.join(valid)}]", file=sys.stderr)
        sys.exit(2)

RECEIPT = "docs/evidence/t20/walk/receipt.json"
ROUTER = "apps/walk/src/router/routes/portfolio-organisation.js"
FEATURE = "apps/walk/features/organisation.feature"
SPECS = [
    ("apps/walk/e2e/portfolio-organisation/org-chart.spec.ts", "/organisation/chart", 4),
    ("apps/walk/e2e/portfolio-organisation/raci.spec.ts", "/organisation/raci", 3),
    ("apps/walk/e2e/portfolio-organisation/seat.spec.ts", "/organisation/positions/:id", 2),
]
VIEW_PRESET_TEST = "entering a seat changes the view preset only, never a privilege"
failures = 0


def spec_names(rel: str):
    text = Path(rel).read_text(encoding="utf-8")
    names = re.findall(r'^test\("([^"]+)"', text, re.M)
    skipped = re.findall(r"^test\.(?:skip|only)\(", text, re.M)
    return names, skipped, text


def receipt_errors():
    errs = []
    path = Path(RECEIPT)
    if not path.is_file():
        return None, [f"missing receipt {RECEIPT}"]
    try:
        r = json.loads(path.read_text(encoding="utf-8"))
    except Exception as exc:  # noqa: BLE001 - report, never crash
        return None, [f"{RECEIPT} does not parse: {exc}"]
    if r.get("schema") != "t20-walk-proof/v1":
        errs.append(f"receipt schema is {r.get('schema')!r}, want 't20-walk-proof/v1'")
    if r.get("result") != "pass":
        errs.append(f"receipt result is {r.get('result')!r}, want 'pass'")
    head = str(r.get("head_sha") or "")
    if not re.fullmatch(r"[0-9a-f]{40}", head):
        errs.append(f"receipt head_sha {head!r} is not a 40-character commit SHA")
    else:
        check = subprocess.run(
            ["git", "merge-base", "--is-ancestor", head, "HEAD"],
            capture_output=True,
            check=False,
        )
        # Exit 1 = the commit exists as an object but is not an ancestor of HEAD. That is the
        # ordinary full-clone case after the #3243 readiness fold: the receipt records the
        # pre-fold branch commit (#3191/#3348), which was folded as a squash so it is no
        # longer an ancestor of main. A non-1 failure (128) means this checkout does not carry
        # that commit (shallow CI checkout). In both cases the per-file walk_tree_sha256 map
        # below still binds the executed walk tree to the files at HEAD, so the head is
        # accepted only through that unchanged tree check.
        if check.returncode == 1:
            present = subprocess.run(
                ["git", "cat-file", "-e", f"{head}^{{commit}}"],
                capture_output=True,
                check=False,
            )
            if present.returncode != 0:
                errs.append(
                    f"receipt head_sha {head} is not an ancestor of HEAD and is not present "
                    "as a commit object"
                )
        elif check.returncode not in (0, 128):
            errs.append(
                f"git merge-base could not evaluate receipt head_sha {head} "
                f"(exit {check.returncode})"
            )
    summary = r.get("summary") or {}
    if summary.get("total", 0) < 9 or summary.get("passed") != summary.get("total"):
        errs.append(f"receipt summary is not a full pass: {summary}")
    if summary.get("failed") != 0 or summary.get("skipped") != 0:
        errs.append(f"receipt reports failed/skipped tests: {summary}")
    run = r.get("run") or {}
    command = str(run.get("command") or "")
    if run.get("kind") != "local" and not run.get("run_id"):
        errs.append("receipt carries neither a local command kind nor a run id")
    if "npx playwright test" not in command:
        errs.append("receipt run.command does not carry the walk `npx playwright test` command")
    for spec, _, _ in SPECS:
        if Path(spec).name not in command:
            errs.append(f"receipt run.command does not name {Path(spec).name}")
    # The tested walk tree must be the tree at HEAD (per-file sha256 recorded at run time).
    tree = r.get("walk_tree_sha256") or {}
    for spec, _, _ in SPECS:
        tree.setdefault(spec, "")
    for rel, recorded in sorted(tree.items()):
        if not rel:
            continue
        if not recorded:
            errs.append(f"receipt walk_tree_sha256 lacks {rel}")
            continue
        file_path = Path(rel)
        if not file_path.is_file():
            errs.append(f"receipt walk_tree_sha256 names a missing file {rel}")
            continue
        measured = hashlib.sha256(file_path.read_bytes()).hexdigest()
        if measured != recorded:
            errs.append(f"{rel} sha256 differs from the tree the receipt executed")
    # Per-test results and the receipt's spec map agree with the specs at HEAD.
    specs = r.get("specs") or []
    if len(specs) != 3:
        errs.append(f"receipt names {len(specs)} specs, want 3")
    by_path = {s.get("path"): s for s in specs if isinstance(s, dict)}
    for spec, dest, count in SPECS:
        names, skipped, _ = spec_names(spec)
        if skipped:
            errs.append(f"{spec} has a skipped or focused test")
        if len(names) != count:
            errs.append(f"{spec} carries {len(names)} tests, want {count}")
        entry = by_path.get(spec)
        if entry is None:
            errs.append(f"receipt has no spec entry for {spec}")
            continue
        if entry.get("destination") != dest:
            errs.append(f"receipt destination for {spec} is {entry.get('destination')!r}, want {dest!r}")
        tests = entry.get("tests") or []
        if [t.get("name") for t in tests] != names:
            errs.append(f"receipt tests for {spec} do not match the spec's executed test names")
        for test in tests:
            if test.get("status") != "passed":
                errs.append(f"receipt test {test.get('name')!r} in {spec} is {test.get('status')!r}")
            if not isinstance(test.get("duration_ms"), (int, float)):
                errs.append(f"receipt test {test.get('name')!r} in {spec} has no duration_ms")
    return r, errs


def route_parity_errors(r):
    errs = []
    router = Path(ROUTER).read_text(encoding="utf-8")
    feature = Path(FEATURE).read_text(encoding="utf-8")
    rows = {row.get("route"): row for row in (r.get("route_parity") or []) if isinstance(row, dict)}
    for spec, route, count in SPECS:
        rel_from_e2e = spec.split("apps/walk/", 1)[1]
        match = re.search(
            r'\{[^{}]*walk:\s*"' + re.escape(route) + r'"[^{}]*\}',
            router,
            re.S,
        )
        if not match:
            errs.append(f"{ROUTER} has no route row for {route}")
        else:
            block = match.group(0)
            if f'spec: "{rel_from_e2e}"' not in block:
                errs.append(f"{ROUTER} row for {route} does not map spec {rel_from_e2e}")
            if f'app: "{route}"' not in block:
                errs.append(f"{ROUTER} row for {route} does not carry app {route}")
        if not re.search(re.escape("@route=" + route) + r"\s*\n\s*Scenario:", feature):
            errs.append(f"{FEATURE} has no @route={route} Scenario")
        row = rows.get(route)
        if row is None:
            errs.append(f"receipt route_parity has no row for {route}")
            continue
        if row.get("spec") != spec:
            errs.append(f"receipt route_parity {route} names spec {row.get('spec')!r}, want {spec}")
        if row.get("tests") != count:
            errs.append(f"receipt route_parity {route} test count is {row.get('tests')!r}, want {count}")
        if row.get("router") != ROUTER:
            errs.append(f"receipt route_parity {route} router is {row.get('router')!r}, want {ROUTER}")
        if row.get("feature") != FEATURE:
            errs.append(f"receipt route_parity {route} feature is {row.get('feature')!r}, want {FEATURE}")
        if row.get("feature_tag") != f"@route={route}":
            errs.append(f"receipt route_parity {route} feature_tag is {row.get('feature_tag')!r}")
    return errs


def state_map_errors(r):
    errs = []
    states = r.get("states") or []
    by_dest = {entry.get("destination"): entry for entry in states if isinstance(entry, dict)}
    if len(states) != 3:
        errs.append(f"receipt states map has {len(states)} destinations, want 3")
    gaps = r.get("gaps") or []
    gap_pairs = {(g.get("destination"), g.get("state")) for g in gaps if isinstance(g, dict)}
    for spec, dest, _ in SPECS:
        names, _, _ = spec_names(spec)
        entry = by_dest.get(dest)
        if entry is None:
            errs.append(f"receipt states map has no entry for {dest}")
            continue
        if entry.get("spec") != spec:
            errs.append(f"receipt states entry for {dest} spec is {entry.get('spec')!r}, want {spec}")
        mapped = entry.get("tests") or []
        mapped_names = [t.get("name") for t in mapped]
        if mapped_names != names:
            errs.append(f"receipt states map for {dest} does not map the executed test names")
        for test in mapped:
            if not isinstance(test.get("states"), list) or not test.get("states"):
                errs.append(f"receipt state entry {test.get('name')!r} carries no states")
        plan = entry.get("plan_states") or {}
        for required_state in ("empty", "error", "happy", "refusal"):
            value = str(plan.get(required_state) or "")
            if not value:
                errs.append(f"receipt plan_states for {dest} does not name {required_state}")
                continue
            if value.startswith("NOT-RUN"):
                if (dest, required_state) not in gap_pairs:
                    errs.append(
                        f"{dest} marks {required_state} NOT-RUN but has no gaps[] entry"
                    )
            elif value not in names:
                errs.append(
                    f"{dest} plan state {required_state} names {value!r}, not an executed test"
                )
    for gap in gaps:
        if not isinstance(gap, dict):
            errs.append("receipt gaps contains a non-object entry")
            continue
        if gap.get("destination") not in {d for _, d, _ in SPECS}:
            errs.append(f"receipt gap names unknown destination {gap.get('destination')!r}")
        if gap.get("state") not in {"empty", "error", "happy", "refusal"}:
            errs.append(f"receipt gap names unknown state {gap.get('state')!r}")
        if gap.get("status") not in {"NOT-RUN", "GAP"}:
            errs.append(f"receipt gap status is {gap.get('status')!r}")
        if not str(gap.get("reason") or "").strip():
            errs.append(f"receipt gap {gap.get('destination')}/{gap.get('state')} has no reason")
    return errs


def test_block(text: str, name: str):
    lines = text.splitlines()
    starts = [
        index
        for index, line in enumerate(lines)
        if line.startswith(("test(", "test.skip(", "test.only("))
    ]
    for number, start in enumerate(starts):
        end = starts[number + 1] if number + 1 < len(starts) else len(lines)
        if f'test("{name}"' in lines[start]:
            return lines[start], "\n".join(lines[start:end])
    return None, None


def view_preset_errors(r):
    errs = []
    seat_spec = "apps/walk/e2e/portfolio-organisation/seat.spec.ts"
    _, _, text = spec_names(seat_spec)
    start, block = test_block(text, VIEW_PRESET_TEST)
    if block is None:
        errs.append(f"{seat_spec} has no test named {VIEW_PRESET_TEST!r}")
    else:
        if start.startswith(("test.skip(", "test.only(")):
            errs.append("the view-preset test is skipped or focused")
        for token in [
            "snapshot(page",
            "/organisation/chart",
            "/organisation/positions/",
            "authority.grant",
            "principal",
            "active_tenant",
            "memberships",
            "actions",
            "authority",
            "toEqual",
            "org-chart",
            "seat:",
        ]:
            if token not in block:
                errs.append(f"the view-preset test lacks {token!r}")
    helper = re.search(r"async function snapshot\(page: Page, positionId: string\)\s*\{.*?\n\}", text, re.S)
    if helper is None:
        errs.append("seat.spec.ts has no snapshot(page, positionId) session reader")
    else:
        helper_text = helper.group(0)
        for token in [
            "data-view-preset",
            "/api/me",
            "/api/actions",
            "authority.list",
            "tenant",
            "actions",
        ]:
            if token not in helper_text:
                errs.append(f"the session snapshot helper lacks {token!r}")
    org_chart = Path("apps/walk/src/destinations/org-chart.js").read_text(encoding="utf-8")
    if '"data-view-preset": "org-chart"' not in org_chart:
        errs.append("org-chart.js does not carry data-view-preset=\"org-chart\"")
    seat_js = Path("apps/walk/src/destinations/seat.js").read_text(encoding="utf-8")
    if '"data-view-preset"' not in seat_js or "seat:${" not in seat_js:
        errs.append("seat.js does not carry the seat view-preset state")
    spec_doc = Path("docs/design/GEMBA-WALK-SPEC.md").read_text(encoding="utf-8")
    if "a role is a view preset, not a privilege" not in spec_doc:
        errs.append("GEMBA-WALK-SPEC §3 does not state the view-preset rule")
    if r is not None:
        seat_entry = next(
            (s for s in (r.get("specs") or []) if s.get("path") == seat_spec), None
        )
        if seat_entry is None:
            errs.append("receipt has no seat.spec.ts entry")
        else:
            hit = next(
                (t for t in (seat_entry.get("tests") or []) if t.get("name") == VIEW_PRESET_TEST),
                None,
            )
            if hit is None:
                errs.append("receipt does not record the view-preset test as executed")
            elif hit.get("status") != "passed":
                errs.append(f"receipt view-preset test status is {hit.get('status')!r}")
    return errs


def pack_errors():
    errs = []
    evidence = Path("docs/plans/T20/evidence.md").read_text(encoding="utf-8")
    bdd = Path("docs/plans/T20/bdd-pack.md").read_text(encoding="utf-8")
    spec_names_plain = ["org-chart.spec.ts", "raci.spec.ts", "seat.spec.ts"]
    counts = ["(4 tests)", "(3 tests)", "(2 tests)"]

    u5_rows = [line for line in evidence.splitlines() if line.startswith("| **U5** |")]
    if len(u5_rows) != 1:
        errs.append(f"evidence.md U5 row count is {len(u5_rows)}, want 1")
    else:
        row = u5_rows[0]
        if RECEIPT not in row:
            errs.append("evidence.md U5 row does not cite the walk receipt")
        for name, count in zip(spec_names_plain, counts):
            if name not in row or count not in row:
                errs.append(f"evidence.md U5 row lacks {name} {count}")

    gate_rows = [
        line
        for line in evidence.splitlines()
        if line.startswith("| U5 proves the destinations with Playwright |")
    ]
    if len(gate_rows) != 1:
        errs.append(f"evidence.md §9 U5 row count is {len(gate_rows)}, want 1")
    else:
        row = gate_rows[0]
        if RECEIPT not in row:
            errs.append("evidence.md §9 U5 row does not cite the walk receipt")
        for name, count in zip(spec_names_plain, counts):
            if name not in row or count not in row:
                errs.append(f"evidence.md §9 U5 row lacks {name} {count}")

    item5 = re.search(r"(?ms)^5\. .*?(?=^6\. |\Z)", evidence)
    if not item5:
        errs.append("evidence.md has no item 5 under What evidence is still missing")
    else:
        block = item5.group(0)
        if RECEIPT not in block:
            errs.append("evidence.md missing-evidence item 5 does not cite the walk receipt")
        for name, count in zip(spec_names_plain, counts):
            if name not in block or count not in block:
                errs.append(f"evidence.md item 5 lacks {name} {count}")

    flat = re.sub(r"[`*]", "", evidence).lower()
    flat = re.sub(r"\s+", " ", flat)
    for stale in [
        "organisation routes are unproven",
        "walk routes are unproven",
        "only the four apps/web specs exist",
    ]:
        if stale in flat:
            errs.append(f"evidence.md still carries the stale claim {stale!r}")

    verify_rows = [line for line in bdd.splitlines() if line.startswith("| T20-U5.14 |")]
    if len(verify_rows) != 1:
        errs.append(f"bdd-pack.md T20-U5.14 Verify row count is {len(verify_rows)}, want 1")
    else:
        row = verify_rows[0]
        low = row.lower()
        if "npx playwright test" not in row or not all(n in row for n in spec_names_plain):
            errs.append("bdd-pack.md T20-U5.14 Verify row does not cite the executed walk command")
        if "passed" not in low:
            errs.append("bdd-pack.md T20-U5.14 Verify row does not cite a passing result")
        if "to create" in low or "to record" in low:
            errs.append("bdd-pack.md T20-U5.14 Verify row still says to create or to record")
        if RECEIPT not in row:
            errs.append("bdd-pack.md T20-U5.14 Verify row does not cite the walk receipt")

    dod_rows = [
        line
        for line in bdd.splitlines()
        if line.startswith("| Walk routes and no privilege (`T20-U5.14`) |")
    ]
    if len(dod_rows) != 1:
        errs.append(f"bdd-pack.md T20-U5.14 DoD row count is {len(dod_rows)}, want 1")
    else:
        row = dod_rows[0]
        low = row.lower()
        if "npx playwright test" not in row or not all(n in row for n in spec_names_plain):
            errs.append("bdd-pack.md T20-U5.14 DoD row does not cite the executed walk command")
        if "passed" not in low:
            errs.append("bdd-pack.md T20-U5.14 DoD row does not cite a passing result")
        if "to create" in low or "to record" in low:
            errs.append("bdd-pack.md T20-U5.14 DoD row still says to create or to record")
        if RECEIPT not in row:
            errs.append("bdd-pack.md T20-U5.14 DoD row does not cite the walk receipt")
    return errs


def run_case(verify_id: str, checks):
    global failures
    errs = checks()
    if errs:
        failures += 1
        for err in errs:
            print(f"FAIL: {verify_id} {err}")
        return
    if verify_id == "T20W1.1":
        print(
            "ok: T20W1.1 the three walk Organisation specs passed at the head "
            f"(4+3+2=9); {RECEIPT} records the local command, head SHA, per-test results and "
            "route parity for /organisation/chart, /organisation/raci and "
            "/organisation/positions/:id"
        )
    elif verify_id == "T20W1.2":
        print(
            "ok: T20W1.2 the receipt maps each destination to its executed test names and "
            "states; unexercised seat empty/error states are exact NOT-RUN gaps"
        )
    elif verify_id == "T20W2.1":
        print(
            "ok: T20W2.1 entering a seat changes the view preset only, never a privilege; "
            f"the assertion in seat.spec.ts passed in the executed walk run at {RECEIPT}"
        )
    elif verify_id == "T20W2.2":
        print(
            "ok: T20W2.2 evidence.md (U5 row, §9 table, item 5) and bdd-pack.md "
            "(T20-U5.14 Verify and DoD rows) cite the executed walk proof and receipt; no "
            "stale unproven or only-web-specs claim remains"
        )


for verify_id in want:
    if verify_id == "T20W1.1":
        def checks():
            r, errs = receipt_errors()
            if r is not None:
                errs += route_parity_errors(r)
            return errs
        run_case(verify_id, checks)
    elif verify_id == "T20W1.2":
        def checks():
            r, errs = receipt_errors()
            if r is not None:
                errs += state_map_errors(r)
            return errs
        run_case(verify_id, checks)
    elif verify_id == "T20W2.1":
        def checks():
            r, errs = receipt_errors()
            errs += view_preset_errors(r)
            return errs
        run_case(verify_id, checks)
    elif verify_id == "T20W2.2":
        def checks():
            _, errs = receipt_errors()
            errs += pack_errors()
            return errs
        run_case(verify_id, checks)

sys.exit(1 if failures else 0)
PY
