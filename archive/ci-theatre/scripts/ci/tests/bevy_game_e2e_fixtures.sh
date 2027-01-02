#!/usr/bin/env bash
# conveyor#3818 — the Bevy game end-to-end fixture tables at HEAD.
#
# Offline acceptance harness for the two @verify scenarios of issue #3818:
#
# @verify=BGEF.1 the building spec's per-level kind counts equal the authored building seed
# @verify=BGEF.2 the UI spec's per-level room totals equal the authored building seed
#
# The browser result is recorded on the issue/PR; this harness proves the fixture-table contract
# they must keep passing.
#
# Usage: bash scripts/ci/tests/bevy_game_e2e_fixtures.sh [BGEF.1|BGEF.2]
# With an id, only that scenario is checked and named (the attestation runs one id at a time).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(BGEF.1 BGEF.2)
fi
for id in "${ids[@]}"; do
  case "$id" in
    BGEF.1|BGEF.2) ;;
    *) echo "usage: $0 [BGEF.1|BGEF.2]" >&2; exit 2 ;;
  esac
done

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
want() { # id
  case " ${ids[*]} " in *" $1 "*) return 0 ;; *) return 1 ;; esac
}

if want BGEF.1; then
  if out="$(python3 - <<'PY' 2>&1
import json
import pathlib
import re
import sys
from collections import Counter

seed = json.loads(pathlib.Path("crates/walk-game/data/building.json").read_text())
rooms = seed["rooms"]
expected = {}
for level in range(9):
    counts = Counter(room["kind"] for room in rooms if room["level"] == level)
    expected[level] = {kind: counts.get(kind, 0) for kind in ("desk", "board", "council", "server")}

spec = pathlib.Path("crates/walk-game/e2e/building.spec.ts").read_text()
match = re.search(r"const COUNTS[^=]*=\s*\[(.*?)\];", spec, re.S)
if not match:
    print("the COUNTS table is missing from the building spec")
    sys.exit(1)
rows = re.findall(
    r"\{\s*desk:\s*(\d+),\s*board:\s*(\d+),\s*council:\s*(\d+),\s*server:\s*(\d+)\s*\}",
    match.group(1),
)
got = {
    index: {"desk": int(desk), "board": int(board), "council": int(council), "server": int(server)}
    for index, (desk, board, council, server) in enumerate(rows)
}

problems = []
if len(got) != 9:
    problems.append(f"COUNTS has {len(got)} rows, expected 9")
for level in range(9):
    if got.get(level) != expected[level]:
        problems.append(f"level {level}: COUNTS {got.get(level)} != building.json {expected[level]}")
if expected[3]["board"] != 4:
    problems.append(f"building.json level 3 board count is {expected[3]['board']}, expected 4")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("the COUNTS table matches building.json for all nine levels; level 3 has 4 boards")
PY
)"; then
    ok "BGEF.1 the building spec kind counts match the building seed: $out"
  else
    bad "BGEF.1 the building spec kind counts do not match the building seed: $out"
  fi
fi

if want BGEF.2; then
  if out="$(python3 - <<'PY' 2>&1
import json
import pathlib
import re
import sys
from collections import Counter

seed = json.loads(pathlib.Path("crates/walk-game/data/building.json").read_text())
rooms = seed["rooms"]
expected = [
    sum(1 for room in rooms if room["level"] == level) for level in range(9)
]

spec = pathlib.Path("crates/walk-game/e2e/ui.spec.ts").read_text()
match = re.search(r"const ROOMS[^=]*=\s*\[([^\]]*)\];", spec, re.S)
if not match:
    print("the ROOMS table is missing from the UI spec")
    sys.exit(1)
got = [int(value) for value in re.findall(r"\d+", match.group(1))]

problems = []
if len(got) != 9:
    problems.append(f"ROOMS has {len(got)} entries, expected 9")
for level, (actual, wanted) in enumerate(zip(got, expected)):
    if actual != wanted:
        problems.append(f"level {level}: ROOMS {actual} != building.json {wanted}")
if expected[3] != 11:
    problems.append(f"building.json level 3 has {expected[3]} rooms, expected 11")
if len(rooms) != 73:
    problems.append(f"building.json has {len(rooms)} rooms, expected 73")
if problems:
    print("; ".join(problems))
    sys.exit(1)
print("the ROOMS table matches building.json for all nine levels; level 3 is 11 and the total is 73")
PY
)"; then
    ok "BGEF.2 the UI spec room totals match the building seed: $out"
  else
    bad "BGEF.2 the UI spec room totals do not match the building seed: $out"
  fi
fi

exit "$fail"
