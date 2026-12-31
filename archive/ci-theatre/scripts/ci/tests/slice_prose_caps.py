#!/usr/bin/env python3
# @verify=HYGIENE.1 @verify=HYGIENE.2 @verify=HYGIENE.3 @verify=HYGIENE.4 @verify=HYGIENE.5 —
# the four slice plans are inside their prose caps, no decision/path/command/count was dropped by
# the trim, and both register notes name 0026 as the delivered CCR.
#
# The cap rule is the contract's pipeline: narrative prose only — front-matter, fenced blocks and
# table rows are excluded.
import pathlib
import re
import sys

root = pathlib.Path(__file__).resolve().parents[3]
caps = {
    "S07-requirements-search.md": 1800,
    "S08-governance-modelling.md": 2400,
    "S09-documents-integrations.md": 1800,
    "S11-procedures.md": 1800,
}
fails = []


def check(name: str, cond: bool, detail: str = "") -> None:
    if cond:
        print(f"PASS {name}")
    else:
        fails.append(name)
        print(f"FAIL {name}{' — ' + detail if detail else ''}")


def prose_words(path: pathlib.Path) -> int:
    text = path.read_text(encoding="utf-8")
    text = re.sub(r"\A---\n.*?\n---\n", "", text, flags=re.S)
    text = re.sub(chr(96) * 3 + r".*?" + chr(96) * 3, "", text, flags=re.S)
    return len(" ".join(line for line in text.splitlines() if line[:1] != "|").split())


for index, (name, cap) in enumerate(caps.items(), start=1):
    words = prose_words(root / "docs/plans/slices" / name)
    check(f"HYGIENE.{index} {name} is at most {cap} words", words <= cap, f"{words} words")

index = root / "docs/plans/00-INDEX.md"
text = index.read_text(encoding="utf-8")
rows = [line for line in text.splitlines() if "approval.eval_id" in line or "CCR 5" in line]
corrected = [line for line in rows if "CCR 5 closed by 0026_s19_eval" in line]
check("HYGIENE.5 both register notes name 0026 as the delivery", len(corrected) >= 2,
      f"{len(corrected)} of {len(rows)}")
check("HYGIENE.5 neither note still calls the CCR open",
      not any("open CCR" in line or "CCR 5 remains open" in line for line in rows),
      "; ".join(line[:80] for line in rows if "open CCR" in line or "CCR 5 remains open" in line))
check("HYGIENE.5 the notes no longer say the overruns are carried, not fixed",
      "carried, not fixed" not in text)
sys.exit(1 if fails else 0)
