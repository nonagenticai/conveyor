#!/usr/bin/env bash
# m1_content_inventory.sh — the M1 content/production audit's acceptance (#2079).
#
# @verify=M1C.1
# @verify=M1C.2
# @verify=M1C.3
# @verify=M1C.4
# @verify=M1C.5
#
# The audit is documents plus this test: it asserts the published artefacts have the shape the
# issue's five scenarios require. The registry dump is the authority for the action set; the
# committed blueprints are the authority for what is applied. No plan count is trusted.
#
# Every check prints exactly one `ok` or `FAIL` line; any FAIL exits 1.
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"

python3 -I - <<'PY'
import glob
import json
import re
import sys

INV = "docs/plans/merqi/M1/capability-inventory.md"
DIS = "docs/plans/merqi/M1/disposition-register.md"
DROP = "docs/plans/merqi/M1/drop-register.md"
DUP = "docs/plans/merqi/M1/duplication-map.md"
BASE = "docs/plans/merqi/M1/benefit-baselines.md"
PROC = "docs/plans/merqi/M1/procedure-inventory.md"

FAMILIES = ("produce.", "media.", "analyse.", "decks.", "youtube.", "webscraper.")
DISPOSITIONS = {"keep", "refactor", "drop", "reuse", "unknown"}
CHECKS = ("M1C.1", "M1C.2", "M1C.3", "M1C.4", "M1C.5")

failures = {check: [] for check in CHECKS}
ok_lines = {}


def fail(check, detail):
    failures[check].append(detail)


def cells(line):
    """Cells of a markdown table row, without the leading/trailing empties."""
    return [c.strip() for c in line.strip().strip("|").split("|")]


def rows(path, prefix):
    out = []
    with open(path, encoding="utf-8") as handle:
        for line in handle:
            if line.startswith("| " + prefix):
                out.append(cells(line))
    return out


def blueprints():
    return sorted(
        p.split("/")[-1][:-5]
        for p in glob.glob("crates/produce/blueprints/*.json")
        if not p.endswith("unresolved.json")
    )


# A source is a backticked path with a symbol (`path:symbol`), a backticked file path, or the
# literal `unverified`.
SOURCE = re.compile(r"`[^`]*/[^`]*(?::[^`]+|\.[A-Za-z0-9]+)`")


# ── M1C.1 — every dump-listed family action has a sourced row ────────────────────────────────
try:
    with open("docs/design/data/actions.json", encoding="utf-8") as handle:
        dump = json.load(handle)["actions"]
    family = [a for a in dump if a.startswith(FAMILIES)]
    inventory = rows(INV, "CI-")
    if not inventory:
        fail("M1C.1", "the capability inventory has no CI- rows")
    capabilities = set()
    for row in inventory:
        if len(row) != 5:
            fail("M1C.1", f"inventory row is not 5 columns: {row[0]}")
            continue
        ident, capability, _kind, source, _state = row
        capabilities.add(capability)
        if source.lower() != "unverified" and not SOURCE.search(source):
            fail("M1C.1", f"{ident} has no path source and is not unverified: {source!r}")
    missing = [a for a in family if f"`{a}`" not in capabilities]
    if missing:
        fail("M1C.1", "dump actions missing from the inventory: " + ", ".join(missing))
    expected = blueprints()
    have = {r[1] for r in inventory if len(r) == 5 and r[2] == "blueprint"}
    missing_bp = [b for b in expected if not any(v.endswith(f"`{b}`") for v in have)]
    if missing_bp:
        fail("M1C.1", "blueprints without an inventory row: " + ", ".join(missing_bp))
    if not any(len(r) == 5 and r[2] == "unresolved-ledger" and "`[]`" in r[4] for r in inventory):
        fail("M1C.1", "no unresolved-ledger row recording the measured empty set")
    ok_lines["M1C.1"] = (
        f"ok M1C.1 — {len(family)} family actions and {len(expected)} blueprints are "
        "inventoried with sources"
    )
except (OSError, ValueError, KeyError) as error:
    fail("M1C.1", f"the check could not run: {error}")

# ── M1C.2 — one disposition per inventory row; drops pending ─────────────────────────────────
try:
    inventory = rows(INV, "CI-")
    inv_ids = [r[0] for r in inventory if len(r) == 5]
    disp = {}
    for row in rows(DIS, "CI-"):
        if len(row) != 3:
            fail("M1C.2", f"disposition row is not 3 columns: {row[0]}")
            continue
        ident, value, _basis = row
        if ident in disp:
            fail("M1C.2", f"{ident} carries more than one disposition")
        disp[ident] = value
    if set(inv_ids) != set(disp):
        missing = sorted(set(inv_ids) - set(disp))
        extra = sorted(set(disp) - set(inv_ids))
        fail("M1C.2", f"inventory/disposition sets differ; missing={missing} extra={extra}")
    bad = [(i, v) for i, v in disp.items() if v not in DISPOSITIONS]
    if bad:
        fail("M1C.2", f"invalid dispositions: {bad}")
    drop_text = open(DROP, encoding="utf-8").read()
    drop_rows = rows(DROP, "DR-")
    for ident, value in disp.items():
        if value != "drop":
            continue
        if not any(len(r) == 5 and r[1] == ident and r[4] == "signature: pending" for r in drop_rows):
            fail("M1C.2", f"drop {ident} has no drop-register row with signature: pending")
    for label in re.findall(r"signature:\s*([A-Za-z]+)", drop_text):
        if label != "pending":
            fail("M1C.2", f"a session-written signature exists: signature: {label}")
    if re.search(r"signed\s+by", drop_text, re.IGNORECASE):
        fail("M1C.2", "the drop register names a signer; only the owner signs, outside this unit")
    ok_lines["M1C.2"] = (
        f"ok M1C.2 — {len(inv_ids)} inventory rows have one disposition each; "
        f"{sum(1 for v in disp.values() if v == 'drop')} drops carry signature: pending"
    )
except (OSError, ValueError, KeyError) as error:
    fail("M1C.2", f"the check could not run: {error}")

# ── M1C.3 — each duplication names its copies, difference and disposition ────────────────────
try:
    map_rows = rows(DUP, "DM-")
    if not map_rows:
        fail("M1C.3", "the duplication map has no DM- rows")
    for row in map_rows:
        if len(row) != 7:
            fail("M1C.3", f"duplication row is not 7 columns: {row[0]}")
            continue
        ident, capability, w2v_copy, conveyor_copy, difference, resolving, _refs = row
        empty = [name for name, value in (
            ("capability", capability), ("w2v copy", w2v_copy),
            ("conveyor copy", conveyor_copy), ("difference", difference),
        ) if not value]
        if empty:
            fail("M1C.3", f"{ident} is missing {', '.join(empty)}")
        if not resolving:
            fail("M1C.3", f"{ident} names no resolving disposition")
    ok_lines["M1C.3"] = (
        f"ok M1C.3 — {len(map_rows)} duplicated capabilities name both copies, the difference "
        "and the resolving disposition"
    )
except (OSError, ValueError, KeyError) as error:
    fail("M1C.3", f"the check could not run: {error}")

# ── M1C.4 — value, method, window and source, or unmeasured ──────────────────────────────────
try:
    with open("docs/plans/merqi/M0/programme-brief.md", encoding="utf-8") as handle:
        brief = handle.read()
    candidates = [
        "Lead response time",
        "Campaign-to-lead conversion",
        "Manual touches per closed deal",
        "Cost per produced asset",
        "Incident rate on marketing/sales flows",
    ]
    baseline = rows(BASE, "BL-")
    if not baseline:
        fail("M1C.4", "the benefit baselines have no BL- rows")
    for row in baseline:
        if len(row) != 6:
            fail("M1C.4", f"baseline row is not 6 columns: {row[0]}")
            continue
        ident, candidate, value, method, window, source = row
        for name, field in (("method", method), ("window", window), ("source", source)):
            if not field:
                fail("M1C.4", f"{ident} has no {name}")
        if value in ("0", "0.0", "0.00"):
            fail("M1C.4", f"{ident} writes zero for a value; unmeasured is never zero")
        if value != "unmeasured" and not re.search(r"\d", value):
            fail("M1C.4", f"{ident} value is neither measured nor 'unmeasured': {value!r}")
        if candidate not in brief:
            fail("M1C.4", f"{ident} candidate {candidate!r} is not in the programme brief")
    listed = {r[1] for r in baseline if len(r) == 6}
    missing = [c for c in candidates if c not in listed]
    if missing:
        fail("M1C.4", "programme-brief candidates without a baseline row: " + ", ".join(missing))
    ok_lines["M1C.4"] = (
        f"ok M1C.4 — {len(baseline)} candidates carry value, method, window and source, or unmeasured"
    )
except (OSError, ValueError, KeyError) as error:
    fail("M1C.4", f"the check could not run: {error}")

# ── M1C.5 — every procedure row has a source and a target or dropped ─────────────────────────
try:
    procedure = rows(PROC, "PR-")
    if not procedure:
        fail("M1C.5", "the procedure inventory has no PR- rows")
    for row in procedure:
        if len(row) != 4:
            fail("M1C.5", f"procedure row is not 4 columns: {row[0]}")
            continue
        ident, _definition, source, target = row
        if not source or "/" not in source:
            fail("M1C.5", f"{ident} has no source path")
        if not target:
            fail("M1C.5", f"{ident} has no conversion target")
        if "dropped" in target and not re.search(r"dropped:\s*\S", target):
            fail("M1C.5", f"{ident} is dropped without a reason")
    expected = blueprints()
    definitions = {r[1] for r in procedure if len(r) == 4}
    missing = [b for b in expected if not any(f"`{b}`" in d for d in definitions)]
    if missing:
        fail("M1C.5", "conveyor blueprints with no project-type row: " + ", ".join(missing))
    kinds = (
        ("stage", any(r[1].startswith("stage ") for r in procedure if len(r) == 4)),
        ("project type", any(r[1].startswith("project type ") for r in procedure if len(r) == 4)),
        ("authoring preset", any("authoring preset" in r[1] for r in procedure if len(r) == 4)),
        ("prompt template", any("prompt template" in r[1] for r in procedure if len(r) == 4)),
    )
    for name, present in kinds:
        if not present:
            fail("M1C.5", f"the procedure inventory has no {name} rows")
    ok_lines["M1C.5"] = (
        f"ok M1C.5 — {len(procedure)} production definitions name a source and a conveyor target"
    )
except (OSError, ValueError, KeyError) as error:
    fail("M1C.5", f"the check could not run: {error}")

failed = 0
for check in CHECKS:
    if failures[check]:
        detail = "; ".join(failures[check][:3])
        more = len(failures[check]) - 3
        print(f"FAIL {check} — {detail}" + (f" (+{more} more)" if more > 0 else ""))
        failed = 1
    elif check in ok_lines:
        print(ok_lines[check])
    else:
        print(f"FAIL {check} — the check produced no verdict")
        failed = 1
sys.exit(failed)
PY
exit $?
