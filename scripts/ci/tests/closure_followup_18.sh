#!/usr/bin/env bash
# closure_followup_18.sh — reconcile the 13 audit contradiction rows, keep the slice status
# truthful with applied migrations preserved, and prove the reconciled docs clean (follow-up
# issue #3361; #18 is OPEN, reopened 2026-12-22T10:23:16Z).
#
# @verify=CF-18.1 — every one of the 13 rows in docs/evidence/2026-11-10-plan-audit.md
#   § "Contradictions to reconcile" carries a disposition naming an existing resolution doc, or
#   an explicit deferral with a reason and an owner; docs/evidence/closure-followup-18.md
#   records the row-by-row disposition for all 13 rows.
# @verify=CF-18.2 — every slice row in docs/plans/00-INDEX.md names an issue or a closed-with-
#   evidence state, no stale count is presented as current, the diff deletes/renames no applied
#   migration file, and the check results are recorded in docs/evidence/closure-followup-18.md.
# @verify=CF-18.3 — every relative link in the reconciled docs resolves, git diff --check exits
#   0, and the results are recorded in docs/evidence/closure-followup-18.md.
#
# Offline, read-only: reads repository files and git diffs only; no network, no git writes.
#
# Usage:
#   bash scripts/ci/tests/closure_followup_18.sh                  # run all three scenarios
#   bash scripts/ci/tests/closure_followup_18.sh CF-18.1          # run one scenario
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
want="${1:-all}"
case "$want" in
  all | CF-18.1 | CF-18.2 | CF-18.3) ;;
  *)
    echo "usage: bash scripts/ci/tests/closure_followup_18.sh [CF-18.1|CF-18.2|CF-18.3|all]" >&2
    exit 2
    ;;
esac

AUDIT="$ROOT/docs/evidence/2026-11-10-plan-audit.md"
INDEX="$ROOT/docs/plans/00-INDEX.md"
EVIDENCE="$ROOT/docs/evidence/closure-followup-18.md"
fail=0

should_run() { [ "$want" = "all" ] || [ "$want" = "$1" ]; }

run_18_1() {
  if ! python3 -I - "$ROOT" "$AUDIT" "$EVIDENCE" <<'PY'
import pathlib
import re
import sys

root = pathlib.Path(sys.argv[1])
audit = pathlib.Path(sys.argv[2])
evidence = pathlib.Path(sys.argv[3])


def fail(message):
    print(f"FAIL: CF-18.1 {message}", file=sys.stderr)
    raise SystemExit(1)


if not audit.is_file():
    fail(f"missing {audit}")
lines = audit.read_text(encoding="utf-8").splitlines()

try:
    heading = next(i for i, l in enumerate(lines) if l.strip() == "## Contradictions to reconcile")
except StopIteration:
    fail("missing '## Contradictions to reconcile' section")
try:
    header = next(i for i in range(heading, len(lines)) if lines[i].startswith("| Stale claim / contradiction |"))
except StopIteration:
    fail("missing contradiction table header")

if not lines[header + 1].strip().startswith("| ---"):
    fail("contradiction table has no separator row")

rows = []
i = header + 2
while i < len(lines) and lines[i].startswith("|"):
    row = lines[i]
    i += 1
    cells = [c.strip() for c in row.strip().strip("|").split("|")]
    if len(cells) != 3:
        fail(f"row {len(rows) + 1} does not have 3 columns (got {len(cells)})")
    rows.append(cells)

if len(rows) != 13:
    fail(f"expected 13 contradiction rows, found {len(rows)}")

for n, (_claim, _correction, disp) in enumerate(rows, start=1):
    if not disp:
        fail(f"row {n} has an empty disposition")
    low = disp.lower()
    resolved = "resolved" in low
    deferred = "defer" in low
    if not resolved and not deferred:
        fail(f"row {n} disposition is neither resolved nor deferred")
    if resolved:
        paths = re.findall(r"`([^`]+)`", disp)
        existing = [p for p in paths if ("/" in p or p.endswith(".md")) and (root / p).exists()]
        if not existing:
            fail(f"row {n} is marked resolved without naming an existing resolution doc")
    if deferred:
        if not re.search(r"reason\s*:", disp, re.I) or not re.search(r"owner\s*:", disp, re.I):
            fail(f"row {n} is deferred without a reason: and owner: field")

if not evidence.is_file():
    fail(f"missing {evidence}")
ev_lines = evidence.read_text(encoding="utf-8").splitlines()
seen = set()
for line in ev_lines:
    m = re.match(r"^\|\s*(\d+)\s*\|", line)
    if m:
        num = int(m.group(1))
        if 1 <= num <= 13:
            seen.add(num)
missing = sorted(set(range(1, 14)) - seen)
if missing:
    fail(f"evidence file lacks row-by-row disposition for row(s) {missing}")

print("ok: CF-18.1 all 13 contradiction rows carry a resolved named doc or a reasoned owner deferral; evidence records the 13-row disposition")
PY
  then
    fail=1
  else
    echo "ok: CF-18.1 all 13 contradiction rows carry a resolved named doc or a reasoned owner deferral; evidence records the 13-row disposition"
  fi
}

run_18_2() {
  local rc=0
  python3 -I - "$ROOT" "$INDEX" "$EVIDENCE" <<'PY' || rc=1
import pathlib
import re
import subprocess
import sys

root = pathlib.Path(sys.argv[1])
index = pathlib.Path(sys.argv[2])
evidence = pathlib.Path(sys.argv[3])


def fail(message):
    print(f"FAIL: CF-18.2 {message}", file=sys.stderr)
    raise SystemExit(1)


if not index.is_file():
    fail(f"missing {index}")
lines = index.read_text(encoding="utf-8").splitlines()
text = "\n".join(lines)

start = next((i for i, l in enumerate(lines) if l.startswith("## Slices")), None)
if start is None:
    fail("missing '## Slices' section")
end = next((i for i, l in enumerate(lines) if i > start and l.startswith("**08 added 2026-12-07.**")), len(lines))
def split_unescaped(line):
    """Split a GFM table row on unescaped pipes (backslash-escaped \\| stays in the cell)."""
    cells = []
    cur = []
    i = 0
    while i < len(line):
        c = line[i]
        if c == "\\" and i + 1 < len(line):
            cur.append(line[i : i + 2])
            i += 2
            continue
        if c == "|":
            cells.append("".join(cur))
            cur = []
        else:
            cur.append(c)
        i += 1
    cells.append("".join(cur))
    return cells


row_re = re.compile(r"^\| (?:~~)?(S\d+[a-z]?)(?:~~)? \|")
rows = []
for line in lines[start:end]:
    m = row_re.match(line)
    if not m:
        continue
    if not line.rstrip().endswith("|"):
        fail(f"slice row {m.group(1)} is not a closed table row")
    parts = split_unescaped(line.rstrip())
    if parts[0].strip() != "" or parts[-1].strip() != "":
        fail(f"slice row {m.group(1)} does not start and end with an unescaped pipe")
    cells = parts[1:-1]
    if len(cells) != 7:
        fail(
            f"slice row {m.group(1)} has {len(cells)} unescaped-pipe columns, expected 7 "
            "(the Current disposition cell must sit in a 7-column row)"
        )
    last = cells[-1].strip()
    rows.append((m.group(1), last))
if len(rows) != 26:
    fail(f"expected 26 slice rows S00-S21, found {len(rows)}")
for key, disp in rows:
    if not disp:
        fail(f"slice row {key} has no Current disposition cell")
    closed_with_evidence = re.search(r"closed", disp, re.I) and "evidence" in disp.lower()
    archived = re.search(r"archived|superseded", disp, re.I)
    named_issue = re.search(r"#\d+", disp)
    if not (closed_with_evidence or archived or named_issue):
        fail(f"slice row {key} disposition names no issue and is not closed-with-evidence: {disp!r}")

for stale in [
    "Do not read all nineteen plans",
    "Totals: **88 tables**",
    "**Remaining: the workspace-wide suite**",
    "**IN PROGRESS 2026-11-09",
    "**Awaiting owner review — no implementation started.**",
]:
    if stale in text:
        fail(f"stale current claim remains in 00-INDEX.md: {stale!r}")

# The delivery-head migration count is asserted from git, never a literal that can drift.
head_listed = subprocess.run(
    ["git", "-C", str(root), "ls-files", "--", "migrations/*.sql"],
    capture_output=True,
    text=True,
    check=True,
)
head_sql = sorted(p for p in head_listed.stdout.splitlines() if p.endswith(".sql"))
if not head_sql:
    fail("git ls-files found no tracked migrations/*.sql files")
head_count = len(head_sql)
latest_migration = pathlib.Path(head_sql[-1]).name

for required in [
    "Current disposition (2026-12-22)",
    "counts are inventory",
    "Applied migrations are preserved",
    f"{head_count} tracked `.sql` files",
    f"through `{latest_migration}`",
]:
    if required not in text:
        fail(f"00-INDEX.md lacks required reconciled statement: {required!r}")

# Applied migrations: the diff deletes/renames no migration file, and every base-tracked
# migration file is still present.
base = "HEAD"
r = subprocess.run(["git", "-C", str(root), "rev-parse", "--verify", "-q", "origin/main"], capture_output=True, text=True)
if r.returncode == 0:
    base = "origin/main"
diff = subprocess.run(["git", "-C", str(root), "diff", "--name-status", base, "--", "migrations/"], capture_output=True, text=True, check=True)
bad = []
for line in diff.stdout.splitlines():
    if not line.strip():
        continue
    parts = line.split("\t")
    status = parts[0]
    if status.startswith(("D", "R", "C")) and any(p.endswith(".sql") for p in parts[1:]):
        bad.append(line)
if bad:
    fail("diff deletes or renames an applied migration: " + "; ".join(bad))
listed = subprocess.run(["git", "-C", str(root), "ls-tree", "-r", "--name-only", base, "--", "migrations/"], capture_output=True, text=True, check=True)
base_sql = [p for p in listed.stdout.splitlines() if p.endswith(".sql")]
absent = [p for p in base_sql if not (root / p).is_file()]
if absent:
    fail("base-tracked migration file(s) missing from the tree: " + ", ".join(absent[:5]))
print(f"ok: CF-18.2 migration preservation: {len(base_sql)}/{len(base_sql)} base .sql files present, 0 deleted or renamed at {base}; {head_count} tracked .sql files at the delivery head")

if not evidence.is_file():
    fail(f"missing {evidence}")
ev = evidence.read_text(encoding="utf-8")
for token in [
    "CF-18.2 migration preservation: PASS",
    "CF-18.2 slice rows and stale counts: PASS",
    f"{head_count} tracked `.sql` files",
    f"{head_count}/{head_count} at the delivery head",
]:
    if token not in ev:
        fail(f"evidence file lacks recorded check result: {token!r}")
print(f"ok: CF-18.2 {len(rows)}/26 slice rows name an issue or a closed-with-evidence state; stale-count guards clean; migrations preserved")
PY
  if [ "$rc" -ne 0 ]; then
    fail=1
  else
    echo "ok: CF-18.2 slice rows and stale counts clean; migrations preserved"
  fi
}

run_18_3() {
  local rc=0
  python3 -I - "$ROOT" "$EVIDENCE" <<'PY' || rc=1
import pathlib
import re
import sys
import urllib.parse

root = pathlib.Path(sys.argv[1])
evidence = pathlib.Path(sys.argv[2])
docs = [
    root / "docs/evidence/2026-11-10-plan-audit.md",
    root / "docs/plans/00-INDEX.md",
    root / "docs/evidence/closure-followup-18.md",
    root / "docs/evidence/S17-CORE.md",
]


def fail(message):
    print(f"FAIL: CF-18.3 {message}", file=sys.stderr)
    raise SystemExit(1)


link_re = re.compile(r"!?\[[^\]]*\]\(([^)]+)\)")
total = 0
broken = []
for doc in docs:
    if not doc.is_file():
        fail(f"missing reconciled doc {doc}")
    text = doc.read_text(encoding="utf-8")
    for m in link_re.finditer(text):
        url = m.group(1).strip()
        if not url or url.startswith(("#", "http://", "https://", "mailto:", "data:")):
            continue
        target = urllib.parse.unquote(url.split("#", 1)[0])
        if not target:
            continue
        total += 1
        resolved = (doc.parent / target).resolve()
        if not resolved.exists():
            broken.append(f"{doc.relative_to(root)}:{url}")
if broken:
    fail("broken relative link(s): " + ", ".join(broken[:10]))
if total == 0:
    fail("no relative links were checked")
print(f"ok: CF-18.3 relative links: {total} checked, 0 broken")

if not evidence.is_file():
    fail(f"missing {evidence}")
ev = evidence.read_text(encoding="utf-8")
for token in [
    "CF-18.3 relative links: PASS",
    "CF-18.3 git diff --check: PASS",
]:
    if token not in ev:
        fail(f"evidence file lacks recorded check result: {token!r}")
PY
  if [ "$rc" -ne 0 ]; then
    fail=1
    return
  fi

  # git diff --check at the head: working tree, worktree-vs-HEAD, and the branch range when a
  # base ref exists. Any whitespace error fails the scenario.
  local check_out check_rc=0
  check_out="$(git -C "$ROOT" diff --check 2>&1)" || check_rc=1
  if [ "$check_rc" -eq 0 ]; then
    check_out="$(git -C "$ROOT" diff --check HEAD 2>&1)" || check_rc=1
  fi
  if [ "$check_rc" -eq 0 ] && git -C "$ROOT" rev-parse --verify -q origin/main >/dev/null; then
    check_out="$(git -C "$ROOT" diff --check origin/main...HEAD 2>&1)" || check_rc=1
  fi
  if [ "$check_rc" -ne 0 ]; then
    echo "FAIL: CF-18.3 git diff --check is not clean:" >&2
    printf '%s\n' "$check_out" >&2
    fail=1
    return
  fi
  echo "ok: CF-18.3 git diff --check: exit 0 (worktree, worktree-vs-HEAD, origin/main...HEAD)"
}

if should_run CF-18.1; then run_18_1; fi
if should_run CF-18.2; then run_18_2; fi
if should_run CF-18.3; then run_18_3; fi

if [ "$fail" -eq 0 ]; then
  echo "ok: closure followup 18: pass"
else
  echo "FAIL: closure followup 18" >&2
fi
exit "$fail"
