#!/usr/bin/env python3
# @verify=S15.4 — the S15 index row and slice record carry the measured step-5 state.
#
# The build is proven by ci run 49103281497 (cited in the issue); this test guards the record
# itself, exactly as the issue's S15.4 verify one-liner reads it.
import pathlib
import sys

root = pathlib.Path(__file__).resolve().parents[3]
fails = []


def check(name: str, cond: bool, detail: str = "") -> None:
    if cond:
        print(f"PASS {name}")
    else:
        fails.append(name)
        print(f"FAIL {name}{' — ' + detail if detail else ''}")


rows = [line for line in (root / "docs/plans/00-INDEX.md").read_text().splitlines()
        if line.startswith("| `s15-capability-aggregate`")]
base = [line for line in rows if "(step 5)" not in line]
step5 = [line for line in rows if "(step 5)" in line]
check("the index carries one steps-1–4 row and one step-5 row", len(base) == 1 and len(step5) == 1,
      f"{len(base)}/{len(step5)} rows")
if len(base) == 1:
    check("the steps-1–4 row no longer says STEP 5 OPEN", "STEP 5 OPEN" not in base[0], base[0])
    check("the steps-1–4 row cites run 49103281497", "49103281497" in base[0], base[0])
if len(step5) == 1:
    check("the step-5 row no longer calls the landed samples red", "Only red" not in step5[0], step5[0])
plan = (root / "docs/plans/slices/S15-capability-knowledge-memory.md").read_text()
check("the slice no longer says step 5 is not built",
      "Step 5 (the seven actions) is not built." not in plan)
check("the slice keeps its build record heading", "## 12. Build record — step 5" in plan)
sys.exit(1 if fails else 0)
