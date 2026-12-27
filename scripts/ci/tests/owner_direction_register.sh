#!/usr/bin/env bash
# owner_direction_register.sh — issue #3774 owner-direction register harness (remediation A1).
#
#   bash scripts/ci/tests/owner_direction_register.sh ODR.1
#   bash scripts/ci/tests/owner_direction_register.sh ODR.2
#   bash scripts/ci/tests/owner_direction_register.sh ODR.3
#   bash scripts/ci/tests/owner_direction_register.sh ODR.4
#   bash scripts/ci/tests/owner_direction_register.sh ODR.5
#   bash scripts/ci/tests/owner_direction_register.sh ODR.6
#   bash scripts/ci/tests/owner_direction_register.sh all
#
# ODR.1  entry contract — every `| OD-nn |` row carries id, source, requirement, disposition
#        (closed set), capability, project/WP, benefit, slot, confirm; negative fixtures drop a
#        disposition and duplicate an id and must fail.
# ODR.2  sweep coverage — the 27 project keys added to seed/programme.json after the 2026-11-18
#        baseline, the post-start ADRs 0021..0042, the later-ask lanes (#3714 #3720 #3682 #3689
#        #3681 #3687 #3680 #3654 #3697) and the session-record owner rulings are covered; a
#        dropped project key, ADR or lane must fail.
# ODR.3  closed disposition set and supersedes wording; an unknown disposition and a supersedes
#        row whose requirement does not name what it supersedes must fail.
# ODR.4  new-requirement rows name a CR- reference or the owner-confirm marker; negative fixture.
# ODR.5  the owner-decisions section is exactly the confirm=decided rows (decided 2026-12-27); both directions fail.
# ODR.6  every cited repository path exists in the tree and every issue reference is numeric; a
#        missing path must fail.
#
# @verify=ODR.1
# @verify=ODR.2
# @verify=ODR.3
# @verify=ODR.4
# @verify=ODR.5
# @verify=ODR.6
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-all}"
case "$only" in
  all|ODR.1|ODR.2|ODR.3|ODR.4|ODR.5|ODR.6) ;;
  *) echo "usage: bash scripts/ci/tests/owner_direction_register.sh [ODR.1..ODR.6|all]" >&2; exit 2 ;;
esac

REGISTER="${ODR_REGISTER:-docs/plans/owner-direction-register-2026-12-26.md}"
TMP="$(mktemp -d "${TMPDIR:-/tmp}/owner-direction.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

cat > "$TMP/odr.py" <<'PY'
import pathlib
import re
import sys

ROOT = pathlib.Path(sys.argv[1]).resolve()
ONLY = sys.argv[2]
REG = sys.argv[3]

CLOSED = {
    "in-scope-architected",
    "in-scope-unarchitected",
    "new-requirement",
    "supersedes",
    "retire",
}
PROJECTS = [
    "A1", "ASSET", "BLOG-PROGRAMME", "C1", "C2", "CODING-DRILL", "CONTENT", "GEMBA-WALK",
    "M0", "M1", "M2", "M3", "M4", "M5A", "M5B", "M5C", "M5T", "M5V", "M6", "M7", "M8",
    "T18", "T19", "T19F", "T20", "W1", "WEBSITE-PROSPECTS",
]
PROJECTS = [k for i, k in enumerate(PROJECTS) if k not in PROJECTS[:i]]
LANES = ["3714", "3720", "3682", "3689", "3681", "3687", "3680", "3654", "3697"]
ADR_FILES = sorted(
    p.name
    for p in (ROOT / "docs" / "decisions").glob("*.md")
    if re.match(r"^00(2[1-9]|3[0-9]|4[0-2])-", p.name)
)
PATH_PREFIX = re.compile(
    r"^(docs|scripts|seed|crates|apps|governance|acceptance|proof|migrations|tests)/"
)


def rows(text):
    out = []
    for line in text.splitlines():
        if line.startswith("| OD-"):
            cells = [c.strip() for c in line.strip().strip("|").split("|")]
            out.append(cells)
    return out


def row_line(cells):
    return "| " + " | ".join(cells) + " |"


def row_gaps(text):
    gaps = []
    seen = set()
    for cells in rows(text):
        rid = cells[0] if cells else "?"
        if len(cells) != 9:
            gaps.append(f"{rid}: expected 9 cells, got {len(cells)}")
            continue
        if not re.fullmatch(r"OD-\d{2}", rid):
            gaps.append(f"{rid}: id is not OD-nn")
        if rid in seen:
            gaps.append(f"{rid}: duplicate id")
        seen.add(rid)
        labels = ["source", "requirement", "disposition", "capability", "project", "benefit", "slot"]
        for idx, label in zip(range(1, 8), labels):
            if not cells[idx]:
                gaps.append(f"{rid}: empty {label} cell")
        if cells[8] not in {"-", "owner", "decided"}:
            gaps.append(f"{rid}: confirm cell '{cells[8]}' is not '-', 'owner' or 'decided'")
        if cells[3] and cells[3] not in CLOSED:
            gaps.append(f"{rid}: disposition '{cells[3]}' is not in the closed set")
    if not rows(text):
        gaps.append("no register rows found")
    return gaps


def odr1(text):
    gaps = row_gaps(text)
    good = rows(text)
    if good and not gaps:
        cells = list(good[0])
        cells[3] = ""
        mut = text.replace(row_line(good[0]), row_line(cells), 1)
        if not row_gaps(mut):
            gaps.append("negative fixture: a row with an empty disposition passed")
        mut2 = text.replace(row_line(good[0]), row_line(good[0]) + "\n" + row_line(good[0]), 1)
        if not any("duplicate id" in g for g in row_gaps(mut2)):
            gaps.append("negative fixture: a duplicated row id passed")
    return gaps


def odr2_base(text):
    gaps = []
    proj_cells = [cells[5] for cells in rows(text) if len(cells) == 9]
    for key in PROJECTS:
        pat = re.compile(r"(?<![A-Za-z0-9-])" + re.escape(key) + r"(?![A-Za-z0-9-])")
        if not any(pat.search(c) for c in proj_cells):
            gaps.append(f"project key {key} is not targeted by any register row")
    source_text = "\n".join(cells[1] for cells in rows(text) if len(cells) == 9)
    for name in ADR_FILES:
        if name not in source_text:
            gaps.append(f"post-start ADR {name} is not cited as a source")
    if len(ADR_FILES) != 22:
        gaps.append(f"expected 22 post-start ADRs (0021..0042), found {len(ADR_FILES)}")
    all_text = "\n".join(" ".join(c) for c in rows(text) if len(c) == 9)
    for lane in LANES:
        if f"#{lane}" not in all_text:
            gaps.append(f"later-ask lane #{lane} is not named in the register")
    records = sum("session record" in c for c in source_text.split("\n"))
    if records < 4:
        gaps.append("fewer than four session-record owner rulings are listed")
    return gaps


def odr2(text):
    gaps = odr2_base(text)
    if gaps:
        return gaps
    first_key = PROJECTS[0]
    mut = text
    for line in text.splitlines():
        parts = [c.strip() for c in line.strip().strip("|").split("|")] if line.startswith("| OD-") else []
        if len(parts) == 9 and re.search(r"(?<![A-Za-z0-9-])" + re.escape(first_key) + r"(?![A-Za-z0-9-])", parts[5]):
            mut = text.replace(line + "\n", "", 1)
            break
    if not any("project key" in g for g in odr2_base(mut)):
        gaps.append(f"negative fixture: dropping the {first_key} row still passed")
    mut = text.replace(ADR_FILES[0], "seen-elsewhere")
    if not any("ADR" in g for g in odr2_base(mut)):
        gaps.append(f"negative fixture: dropping {ADR_FILES[0]} still passed")
    mut = text.replace("#3720", "#0")
    if not any("lane #3720" in g for g in odr2_base(mut)):
        gaps.append("negative fixture: dropping #3720 still passed")
    return gaps


def odr3_base(text):
    gaps = row_gaps(text)
    for cells in rows(text):
        if len(cells) == 9 and cells[3] == "supersedes" and "supersede" not in cells[2].lower():
            gaps.append(f"{cells[0]}: supersedes row does not state what it supersedes")
    return gaps


def odr3(text):
    gaps = odr3_base(text)
    if gaps:
        return gaps
    good = rows(text)
    cells = list(good[0])
    cells[3] = "done"
    mut = text.replace(row_line(good[0]), row_line(cells), 1)
    if not any("closed set" in g for g in row_gaps(mut)):
        gaps.append("negative fixture: an unknown disposition passed")
    sup = next((c for c in good if c[3] == "supersedes"), None)
    if sup:
        cells = list(sup)
        cells[2] = cells[2].replace("supersede", "replace")
        mut = text.replace(row_line(sup), row_line(cells), 1)
        if not any("supersede" in g for g in odr3_base(mut)):
            gaps.append("negative fixture: a supersedes row without wording passed")
    return gaps


def odr4_base(text):
    gaps = []
    for cells in rows(text):
        if len(cells) == 9 and cells[3] == "new-requirement":
            has_cr = bool(re.search(r"CR-[A-Za-z0-9-]+", cells[2]))
            if not has_cr and cells[8] not in ("owner", "decided"):
                gaps.append(f"{cells[0]}: new-requirement has no CR- reference and no owner-confirm")
    if not any(len(c) == 9 and c[3] == "new-requirement" for c in rows(text)):
        gaps.append("no new-requirement rows found")
    return gaps


def odr4(text):
    gaps = odr4_base(text)
    if gaps:
        return gaps
    nrs = [c for c in rows(text) if len(c) == 9 and c[3] == "new-requirement"]
    cells = list(nrs[0])
    cells[2] = re.sub(r"CR-[A-Za-z0-9-]+", "change request", cells[2])
    cells[8] = "-"
    mut = text.replace(row_line(nrs[0]), row_line(cells), 1)
    if not odr4_base(mut):
        gaps.append("negative fixture: a new-requirement without CR or owner-confirm passed")
    okrow = list(nrs[0])
    okrow[2] = re.sub(r"CR-[A-Za-z0-9-]+", "change request", okrow[2])
    okrow[8] = "owner"
    if odr4_base(text.replace(row_line(nrs[0]), row_line(okrow), 1)):
        gaps.append("negative fixture: an owner-confirm new-requirement was refused")
    return gaps


def queue_ids(text):
    m = re.search(r"(?ms)^## 3\. Owner decisions[^\n]*\n(.*?)(?=^## )", text)
    if not m:
        return None
    return re.findall(r"^\|\s*`(OD-\d{2})`\s*\|", m.group(1), re.M)


def odr5_base(text):
    gaps = []
    owners = {c[0] for c in rows(text) if len(c) == 9 and c[8] == "decided"}
    q = queue_ids(text)
    if q is None:
        return ["Owner decisions section is missing"]
    qset = set(q)
    for rid in sorted(owners - qset):
        gaps.append(f"{rid}: confirm=decided but missing from the decisions section")
    for rid in sorted(qset - owners):
        gaps.append(f"{rid}: in the decisions section but not confirm=decided")
    if len(q) != len(qset):
        gaps.append("decisions section names a row twice")
    if not owners:
        gaps.append("no register row is confirm=decided")
    return gaps


def odr5(text):
    gaps = odr5_base(text)
    if gaps:
        return gaps
    owners = sorted(c[0] for c in rows(text) if len(c) == 9 and c[8] == "decided")
    if owners:
        mut = text.replace(f"| `{owners[0]}` |", "| `OD-99` |", 1)
        if not odr5_base(mut):
            gaps.append("negative fixture: swapping a decisions id to OD-99 passed")
        mut = text.replace(f"| `{owners[0]}` |", "|", 1)
        if not odr5_base(mut):
            gaps.append("negative fixture: deleting a decisions id passed")
    return gaps


def odr6_base(text):
    gaps = []
    for token in re.findall(r"`([^`]+)`", text):
        t = token.strip()
        if not t or "<" in t or "*" in t:
            continue
        if "#" in t:
            t = t.split("#", 1)[0]
        if not PATH_PREFIX.match(t):
            continue
        if not (ROOT / t).exists():
            gaps.append(f"cited path does not exist: {t}")
    for ref in re.findall(r"#([A-Za-z0-9]+)", text):
        if not ref.isdigit():
            gaps.append(f"issue reference #{ref} is not numeric")
    return gaps


def odr6(text):
    gaps = odr6_base(text)
    if gaps:
        return gaps
    mut = text.replace("`docs/plans/GEMBA-WALK.md`", "`docs/plans/no-such-register-source.md`", 1)
    if not odr6_base(mut):
        gaps.append("negative fixture: a missing cited path passed")
    return gaps


CHECKS = {
    "ODR.1": odr1,
    "ODR.2": odr2,
    "ODR.3": odr3,
    "ODR.4": odr4,
    "ODR.5": odr5,
    "ODR.6": odr6,
}

reg_path = ROOT / REG
if not reg_path.exists():
    print(f"FAIL: register not found: {REG}")
    sys.exit(2)
text = reg_path.read_text()

failures = 0
for name, fn in CHECKS.items():
    if ONLY != "all" and ONLY != name:
        continue
    gaps = fn(text)
    if gaps:
        failures += 1
        print(f"FAIL: {name}")
        for g in gaps:
            print(f"  - {g}")
    else:
        print(f"ok: {name}")
sys.exit(1 if failures else 0)
PY

python3 "$TMP/odr.py" "$ROOT" "$only" "$REGISTER"
