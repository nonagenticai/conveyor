#!/usr/bin/env bash
# Fixture matrix for the BDD population backfill (conveyor#1486) and the Parts repair
# (conveyor#1564). Offline:
#
# @verify=BDBF.1 — a backfilled body carries exactly one Parts section after the repair (bf.6,
#                  bf.8), and the collector's `contract_verify` passes on it.
# @verify=BDBF.2 — every part of the kept section carries a `Verify:` line: the original's line
#                  where the heading maps (bf.6), the block's own bound command otherwise (bf.7,
#                  bf.8); the repaired body passes the four contract parsers.
# @verify=BDBF.3 — a second backfill/repair run is byte-identical (bf.5, bf.8).
#
# Five historical claims, offline:
#   1. a repairable unit with a merged PR and a unique test symbol is authored from that evidence,
#      and the authored block satisfies the four contract parsers;
#   2. a repairable unit with no test evidence is authored with an unbound id and a binding waiver;
#   3. a compliant unit's ambiguous generic tag is repaired to the one test whose name matches;
#   4. an unverifiable unit is waived with a reason and no body write;
#   5. a re-run replaces the block in place (idempotent, never a duplicate).
# No network, no git, no clock: the live half is the six acceptance commands at the PR head.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

P="python3 -I scripts/ci/bdd-backfill.py"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

cat >"$tmp/census.json" <<'EOF'
{"units": [
  {"number": 900, "class": "repairable", "evidence": {"pull_requests": [91], "verify_paths": []}},
  {"number": 901, "class": "repairable", "evidence": {"pull_requests": [92], "verify_paths": []}},
  {"number": 902, "class": "compliant", "evidence": {"pull_requests": [93], "verify_paths": []}},
  {"number": 903, "class": "unverifiable", "evidence": {"pull_requests": [], "verify_paths": []}}
]}
EOF

cat >"$tmp/fixture.json" <<'EOF'
{
  "main_sha": "mainsha",
  "issues": [
    {"number": 900, "title": "S90 — widget round-trip", "pulls": [91],
     "body": "## Goal\nProve the widget round-trips.\n\n## Parts and acceptance criteria\n\n### P1 — the widget\nRequirement: a widget round-trips.\n"},
    {"number": 901, "title": "S91 — the record", "pulls": [92],
     "body": "## Goal\nRecord the change.\n\n## Parts and acceptance criteria\n\n### P1 — the record\nRequirement: the record exists.\n"},
    {"number": 902, "title": "S92 — widget docs", "pulls": [93],
     "body": "## User story\nAs an operator, I want the widget, so that it round-trips.\n\n## Parts and acceptance criteria\n### P1 — x\n@verify=P1.1\nScenario: a widget round trips\n  Given a widget\n  When saved\n  Then it round-trips\n"},
    {"number": 903, "title": "record only", "pulls": [],
     "body": "## Goal\nA record with no evidence.\n"}
  ],
  "units": {
    "900": {"merge_sha": ["abc1234deadbeef"], "ci": ["green"]},
    "901": {"merge_sha": ["def5678cafebabe"], "ci": ["green"]},
    "902": {"merge_sha": ["0123456fedcba98"], "ci": ["green"]}
  },
  "prs": {
    "91": {"title": "#900 widget", "body": "## Why\nThe widget is durable.", "files": ["crates/widget/tests/widget.rs"]},
    "92": {"title": "#901 record", "body": "## Why\nThe record is durable.", "files": ["docs/record.md"]},
    "93": {"title": "#902 widget docs", "body": "", "files": ["tests/w.rs"]}
  },
  "trees": {
    "abc1234deadbeef": {"crates/widget/tests/widget.rs": "#[test]\nfn a_widget_round_trips() {}\n"},
    "def5678cafebabe": {"docs/record.md": "a record\n"},
    "0123456fedcba98": {"tests/w.rs": "#[test]\nfn a_widget_round_trips() {}\n# P1.1 is named here\n",
                        "tests/z.rs": "# P1.1 is named here too\n"}
  }
}
EOF

plan="$tmp/plan.json"
if $P --fixture "$tmp/fixture.json" --census "$tmp/census.json" --plan --json "$plan" >/dev/null 2>&1; then
  ok "bf.0 the plan is written offline"
else
  bad "bf.0 the plan did not run"
fi

# ── bf.1 — a repairable unit with a merged PR and a unique symbol is authored ─────────────
if python3 -I - "$plan" "$tmp/fixture.json" <<'PY'
import importlib.util, json, sys
sys.path.insert(0, "scripts/ci")
import issue_contract as contract
spec = importlib.util.spec_from_file_location("bf", "scripts/ci/bdd-backfill.py")
bf = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bf)
plans = {row["unit"]: row for row in json.load(open(sys.argv[1]))["plans"]}
fixture = json.load(open(sys.argv[2]))
unit = plans[900]
assert unit["authored"], unit
block = unit["block"]
body = fixture["issues"][0]["body"]
new = bf.insert_block(body, block)
gaps = (
    contract.story_gaps(new)
    + contract.scenario_gaps(new)
    + contract.invest_gaps(new)
    + contract.dod_gaps(new)
)
assert not gaps, gaps
assert "a_widget_round_trips" in block
assert "abc1234deadbeef" in block
assert "@verify=a_widget_round_trips" in block
rows = contract.readiness_detail(new)["dod"]
assert rows and all(row["evidenced"] for row in rows), rows
assert "exit 0" in rows[0]["evidence"] and "abc1234deadbeef" in rows[0]["evidence"], rows
PY
then
  ok "bddpop-p1.1 bf.1 a repairable unit is authored; the block passes the four parsers and names its test and SHA"
else
  bad "bf.1 the authored block failed the contract parsers"
fi

# ── bf.2 — no test evidence: an unbound id and a binding waiver ───────────────────────────
if python3 -I - "$plan" <<'PY'
import json, sys
plans = {row["unit"]: row for row in json.load(open(sys.argv[1]))["plans"]}
unit = plans[901]
assert unit["authored"], unit
assert "@verify=u901.p1" in unit["block"], unit["block"]
kinds = {gap["kind"] for gap in unit["waivers"]}
assert "binding" in kinds, unit["waivers"]
PY
then
  ok "bf.2 a unit with no test evidence carries an unbound id and a binding waiver"
else
  bad "bf.2 the no-evidence unit was not waived"
fi

# ── bf.3 — an ambiguous generic tag is repaired to the one test whose name matches ────────
if python3 -I - "$plan" <<'PY'
import json, sys
plans = {row["unit"]: row for row in json.load(open(sys.argv[1]))["plans"]}
tags = plans[902]["tags"]
assert tags["repairs"] == [
    {"old": "P1.1", "new": "a_widget_round_trips", "path": "tests/w.rs"}
], tags
assert not tags["waived"], tags
PY
then
  ok "bddpop-p2.2 bf.3 an ambiguous generic tag is repaired to the test whose name matches the scenario"
else
  bad "bf.3 the tag repair did not match the scenario"
fi

# ── bf.4 — an unverifiable unit is waived with a reason and no body write ─────────────────
if python3 -I - "$plan" <<'PY'
import json, sys
plans = {row["unit"]: row for row in json.load(open(sys.argv[1]))["plans"]}
unit = plans[903]
assert unit["action"] == "waive", unit
assert not unit["authored"], unit
assert unit["waivers"] and unit["waivers"][0]["reason"], unit["waivers"]
PY
then
  ok "bddpop-p1.2 bf.4 an unverifiable unit is waived with a named reason and no authored block"
else
  bad "bf.4 the unverifiable unit was not waived"
fi

# ── bf.5 — a re-run replaces the block in place ───────────────────────────────────────────
if python3 -I - "$plan" "$tmp/fixture.json" <<'PY'
import importlib.util, json, sys
sys.path.insert(0, "scripts/ci")
spec = importlib.util.spec_from_file_location("bf", "scripts/ci/bdd-backfill.py")
bf = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bf)
plans = {row["unit"]: row for row in json.load(open(sys.argv[1]))["plans"]}
body = json.load(open(sys.argv[2]))["issues"][0]["body"]
once = bf.insert_block(body, plans[900]["block"])
twice = bf.insert_block(once, plans[900]["block"])
assert once == twice, "the block was duplicated on the second run"
assert once.count(bf.BLOCK_START) == 1, once.count(bf.BLOCK_START)
PY
then
  ok "bf.5 a re-run replaces the marked block in place"
else
  bad "bf.5 the block was duplicated on a re-run"
fi

# ── bf.6 — the original part's Verify line merges into the block; the section is removed ──
if python3 -I - "$plan" <<'PY'
import importlib.util, json, sys
sys.path.insert(0, "scripts/ci")
import issue_contract as contract
spec = importlib.util.spec_from_file_location("bf", "scripts/ci/bdd-backfill.py")
bf = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bf)
plans = {row["unit"]: row for row in json.load(open(sys.argv[1]))["plans"]}
block = plans[900]["block"]
body = (
    "## Goal\nKeep this goal.\n\n"
    "## Parts and acceptance criteria\n\n"
    "### P1 — the widget\n"
    "Requirement: a widget round-trips.\n"
    "  Verify: `cargo test -p conveyor-widget --test widget_exact`\n"
)
new = bf.insert_block(body, block, 900)
sections = bf.parts_sections(new)
assert len(sections) == 1, sections
assert "Keep this goal." in new
parts = bf.split_parts(sections[0][2])
assert parts and bf.verify_lines(parts[0][1]) == [
    "`cargo test -p conveyor-widget --test widget_exact`"
], bf.verify_lines(parts[0][1])
gaps = (
    contract.story_gaps(new) + contract.scenario_gaps(new)
    + contract.invest_gaps(new) + contract.dod_gaps(new)
)
assert not gaps, gaps
PY
then
  ok "BDBF.1/BDBF.2 bf.6 the original Verify line merges into the block; the section is removed"
else
  bad "bf.6 the merge or removal failed"
fi

# ── bf.7 — a part with no original counterpart keeps the block's own bound command ────────
if python3 -I - "$plan" <<'PY'
import importlib.util, json, sys
sys.path.insert(0, "scripts/ci")
spec = importlib.util.spec_from_file_location("bf", "scripts/ci/bdd-backfill.py")
bf = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bf)
plans = {row["unit"]: row for row in json.load(open(sys.argv[1]))["plans"]}
block = plans[900]["block"]
body = (
    "## Parts and acceptance criteria\n\n"
    "### A — one\n  Verify: `cargo test -p conveyor-widget --test a`\n\n"
    "### B — two\n  Verify: `cargo test -p conveyor-widget --test b`\n"
)
new = bf.insert_block(body, block, 900)
sections = bf.parts_sections(new)
assert len(sections) == 1, sections
part = bf.split_parts(sections[0][2])[0][1]
block_part = bf.split_parts(bf.parts_sections(block)[0][2])[0][1]
assert bf.verify_lines(part) == bf.verify_lines(block_part), (
    bf.verify_lines(part), bf.verify_lines(block_part)
)
assert bf.verify_lines(part), "the kept part has no Verify line"
PY
then
  ok "BDBF.2 bf.7 an unmappable part keeps the block's own bound command"
else
  bad "bf.7 the fallback was not used"
fi

# ── bf.8 — an old block gets its Verify line; the collector passes; a second repair is a no-op
if python3 -I - "$plan" <<'PY'
import importlib.util, json, sys
sys.path.insert(0, "scripts/ci")
spec = importlib.util.spec_from_file_location("bf", "scripts/ci/bdd-backfill.py")
bf = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bf)
spec2 = importlib.util.spec_from_file_location("cu", "scripts/proof/collect_units.py")
cu = importlib.util.module_from_spec(spec2)
spec2.loader.exec_module(cu)
plans = {row["unit"]: row for row in json.load(open(sys.argv[1]))["plans"]}
block = plans[900]["block"]
old = "\n".join(line for line in block.splitlines() if not bf.contract.VERIFY_RE.match(line))
body = "## Goal\nKeep it.\n\n" + old + "\n## Dependencies\n| x | y |\n"
new, note = bf.repair_body(body, 900)
assert note["status"] == "repaired", note
assert len(bf.parts_sections(new)) == 1, bf.parts_sections(new)
part = bf.split_parts(bf.parts_sections(new)[0][2])[0][1]
assert bf.verify_lines(part), "the old block still has no Verify line"
assert cu.contract_verify(new), "the collector still refuses the repaired body"
again, note2 = bf.repair_body(new, 900)
assert again == new and note2["status"] == "skip", note2
PY
then
  ok "BDBF.1/BDBF.2/BDBF.3 bf.8 an old block gets its Verify line; the collector passes; a re-run is a no-op"
else
  bad "bf.8 the old-block repair failed"
fi

if [ "$fail" -ne 0 ]; then
  echo "bdd_backfill: FAILED"
  exit 1
fi
echo "bdd_backfill: passed"
