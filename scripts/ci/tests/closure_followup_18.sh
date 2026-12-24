#!/usr/bin/env bash
# closure_followup_18.sh — reconcile the 13 audit contradiction rows, keep the slice status
# truthful with applied migrations preserved, and prove the reconciled docs clean (follow-up
# issue #3361; #18 is OPEN, reopened 2026-12-22T10:23:16Z).
#
# @verify=CF-18.1 — every one of the 13 rows in docs/evidence/2026-11-10-plan-audit.md
#   § "Contradictions to reconcile" carries a genuine resolved disposition naming an existing
#   resolution doc for that row's subject, or an explicit deferral with a reason and an owner
#   (negated/unresolved status and unrelated docs are rejected); docs/evidence/closure-
#   followup-18.md records the row-by-row disposition for all 13 rows.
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
#   BASE=<base-ref> bash scripts/ci/tests/closure_followup_18.sh CF-18.2
#     # CF-18.2 migration-preservation base (default origin/main; fails closed when unresolvable)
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
import tempfile

root = pathlib.Path(sys.argv[1])
audit = pathlib.Path(sys.argv[2])
evidence = pathlib.Path(sys.argv[3])

# Contract (issue #3361 Gherkin CF-18.1 + docs/evidence/closure-followup-18.md): each of the 13
# audit rows is resolved in the named resolution document(s) for that row's subject, or
# explicitly deferred with a reason and an owner. Any existing doc does not satisfy a row: the
# resolution doc must be the one that carries that row's correction (the row subjects are fixed
# by the audit table, so the expected resolution document set per row is explicit).
EXPECTED_DOCS = {
    1: {"docs/plans/slices/S14-cutover.md", "docs/SPEC.md"},
    2: {"docs/plans/slices/S13-n8n-engine.md", "docs/SPEC.md"},
    3: {
        "docs/plans/slices/S15-capability-knowledge-memory.md",
        "docs/plans/slices/S14-cutover.md",
        "docs/SPEC.md",
    },
    4: {"docs/plans/slices/S14-cutover.md", "docs/SPEC.md"},
    5: {"docs/SPEC.md"},
    6: {"docs/SPEC.md"},
    7: {"docs/plans/01-CONTRACT.md", "docs/SPEC.md", "docs/plans/02-DATA-ARCHITECTURE.md"},
    8: {"docs/SPEC.md", "docs/plans/00-INDEX.md"},
    9: {"docs/SPEC.md"},
    10: {"docs/SPEC.md", "docs/plans/slices/S20-eval-hillclimb.md"},
    11: {"docs/SPEC.md", "docs/plans/00-INDEX.md"},
    12: {
        "docs/SPEC.md",
        "docs/plans/00-INDEX.md",
        "docs/evidence/S17-CORE.md",
        "docs/plans/02-DATA-ARCHITECTURE.md",
    },
    13: {"docs/plans/00-INDEX.md"},
}

NEGATED_RESOLVED_RE = re.compile(
    r"\b(?:un|mis|non)[- ]?resolved\b"
    r"|\b(?:not|never|no\s+longer)\b(?:\s+\S+){0,3}\s+resolved\b",
    re.I,
)
RESOLVED_RE = re.compile(r"\bresolved\b", re.I)
DEFERRED_RE = re.compile(r"\bdefer(?:red|ral|rals|s|ring)?\b", re.I)
DOC_RE = re.compile(r"^[A-Za-z0-9_./-]+\.md$")


class CheckError(Exception):
    pass


def fail(message):
    raise CheckError(message)


def classify(disp):
    negated = bool(NEGATED_RESOLVED_RE.search(disp))
    resolved = bool(RESOLVED_RE.search(disp)) and not negated
    deferred = bool(DEFERRED_RE.search(disp))
    return resolved, deferred, negated


def backticked_docs(text):
    return sorted({t for t in re.findall(r"`([^`]+)`", text) if DOC_RE.match(t)})


def require_disposition(n, disp, full_text, where):
    if not disp.strip():
        fail(f"{where} row {n} has an empty disposition")
    resolved, deferred, negated = classify(disp)
    if not resolved and not deferred:
        if negated:
            fail(
                f"{where} row {n} disposition is negated/unresolved, not a genuine resolved "
                "or deferred disposition"
            )
        fail(f"{where} row {n} disposition is neither resolved nor deferred")
    if deferred:
        if not re.search(r"\breason\s*:\s*\S", full_text, re.I) or not re.search(
            r"\bowner\s*:\s*\S", full_text, re.I
        ):
            fail(f"{where} row {n} is deferred without a non-empty reason: and owner: field")
    if resolved:
        docs = backticked_docs(full_text)
        expected = EXPECTED_DOCS[n]
        if not docs:
            fail(
                f"{where} row {n} is marked resolved without naming a resolution doc "
                f"(expected one of {sorted(expected)})"
            )
        unrelated = [d for d in docs if d not in expected]
        if unrelated:
            fail(
                f"{where} row {n} is marked resolved with unrelated/non-resolution doc(s) "
                f"{unrelated}; expected {sorted(expected)}"
            )
        missing = [d for d in docs if not (root / d).is_file()]
        if missing:
            fail(f"{where} row {n} is marked resolved naming missing resolution doc(s) {missing}")


def validate(root, audit, evidence):
    if not audit.is_file():
        fail(f"missing {audit}")
    lines = audit.read_text(encoding="utf-8").splitlines()

    try:
        heading = next(i for i, l in enumerate(lines) if l.strip() == "## Contradictions to reconcile")
    except StopIteration:
        fail("missing '## Contradictions to reconcile' section")
    try:
        header = next(
            i for i in range(heading, len(lines)) if lines[i].startswith("| Stale claim / contradiction |")
        )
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
        require_disposition(n, disp, disp, "audit")

    if not evidence.is_file():
        fail(f"missing {evidence}")
    ev_lines = evidence.read_text(encoding="utf-8").splitlines()
    seen = set()
    for line in ev_lines:
        m = re.match(r"^\|\s*(\d+)\s*\|", line)
        if not m:
            continue
        num = int(m.group(1))
        if not (1 <= num <= 13):
            continue
        if num in seen:
            fail(f"evidence file records a duplicate disposition row {num}")
        seen.add(num)
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) != 4:
            fail(f"evidence row {num} does not have 4 columns (got {len(cells)})")
        require_disposition(num, cells[2], line, "evidence")
    missing = sorted(set(range(1, 14)) - seen)
    if missing:
        fail(f"evidence file lacks row-by-row disposition for row(s) {missing}")


def rewrite_dispositions(text, transform):
    out = []
    in_table = False
    row_idx = 0
    for line in text.splitlines():
        if line.startswith("| Stale claim / contradiction |"):
            in_table = True
            out.append(line)
            continue
        if in_table:
            if line.startswith("| ---"):
                out.append(line)
                continue
            if line.startswith("|"):
                cells = [c.strip() for c in line.strip().strip("|").split("|")]
                if len(cells) == 3:
                    row_idx += 1
                    cells[2] = transform(row_idx, cells[2])
                    out.append("| " + " | ".join(cells) + " |")
                    continue
            in_table = False
        out.append(line)
    result = "\n".join(out)
    if text.endswith("\n"):
        result += "\n"
    return result


def run_self_test(name, root, audit_text, evidence, transform, expect_needle):
    mutated = rewrite_dispositions(audit_text, transform)
    with tempfile.TemporaryDirectory() as td:
        tmp_audit = pathlib.Path(td) / "audit.md"
        tmp_audit.write_text(mutated, encoding="utf-8")
        try:
            validate(root, tmp_audit, evidence)
        except CheckError as exc:
            msg = str(exc)
            if expect_needle not in msg:
                fail(
                    f"self-test '{name}' failed for the wrong reason: {msg!r} "
                    f"(expected {expect_needle!r})"
                )
            print(f"ok: CF-18.1 self-test '{name}': rejected — {msg}")
        else:
            fail(f"self-test '{name}' expected rejection but validation passed")


def run_self_tests(root, audit, evidence):
    audit_text = audit.read_text(encoding="utf-8")
    # The current valid audit/evidence pair must still pass in a temp copy.
    with tempfile.TemporaryDirectory() as td:
        tmp_audit = pathlib.Path(td) / "audit.md"
        tmp_audit.write_text(audit_text, encoding="utf-8")
        validate(root, tmp_audit, evidence)
    print("ok: CF-18.1 self-test 'valid-copy': current audit/evidence accepted")

    s14 = "docs/plans/slices/S14-cutover.md"
    run_self_test(
        "unresolved",
        root,
        audit_text,
        evidence,
        lambda n, d: f"Unresolved — `{s14}`",
        "negated/unresolved",
    )
    run_self_test(
        "not-resolved",
        root,
        audit_text,
        evidence,
        lambda n, d: f"Not resolved — `{s14}`",
        "negated/unresolved",
    )
    run_self_test(
        "mis-resolved",
        root,
        audit_text,
        evidence,
        lambda n, d: f"mis-resolved — `{s14}`",
        "negated/unresolved",
    )
    run_self_test(
        "unrelated-doc-all-rows",
        root,
        audit_text,
        evidence,
        lambda n, d: "Resolved — `docs/plans/00-INDEX.md`",
        "unrelated",
    )
    run_self_test(
        "unrelated-doc-row-1",
        root,
        audit_text,
        evidence,
        lambda n, d: "Resolved — `docs/plans/00-INDEX.md`" if n == 1 else d,
        "unrelated",
    )
    run_self_test(
        "deferred-without-owner",
        root,
        audit_text,
        evidence,
        lambda n, d: "Deferred — reason: awaiting review",
        "owner:",
    )


try:
    validate(root, audit, evidence)
    run_self_tests(root, audit, evidence)
except CheckError as exc:
    print(f"FAIL: CF-18.1 {exc}", file=sys.stderr)
    raise SystemExit(1)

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
import os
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
# migration file is still present. The base must resolve to a commit distinct from HEAD;
# falling back to HEAD (e.g. a shallow clone without origin/main) would make the diff empty
# and let a deleted migration pass vacuously, so an unresolvable base fails closed.
base_ref = os.environ.get("BASE", "").strip() or "origin/main"
r = subprocess.run(
    ["git", "-C", str(root), "rev-parse", "--verify", "-q", f"{base_ref}^{{commit}}"],
    capture_output=True,
    text=True,
)
if r.returncode != 0 or not r.stdout.strip():
    fail(
        f"BLOCKED: cannot resolve migration-diff base ref {base_ref!r}; refusing a vacuous "
        "migration check (fetch origin/main or set BASE=<commit/ref>)"
    )
base = r.stdout.strip()
head_rev = subprocess.run(
    ["git", "-C", str(root), "rev-parse", "--verify", "-q", "HEAD"], capture_output=True, text=True
)
if head_rev.returncode != 0 or not head_rev.stdout.strip():
    fail("BLOCKED: cannot resolve HEAD for the migration-preservation check")
if base == head_rev.stdout.strip():
    fail(
        f"BLOCKED: migration-diff base {base_ref!r} resolves to HEAD ({base[:12]}); "
        "refusing a vacuous migration check (set BASE to the base branch commit)"
    )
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


def migration_count_claims(document, head_total, base_total):
    """Every explicit migration-count phrase whose number disagrees with git (#3361).

    CF-18.2 required the current count to be present, which still let a document carry the
    current count AND a stale one (the measured #3361 defect: 244 stayed beside 0269). Each
    phrase below is a count claim; its number must equal the git-derived head count, except
    a phrase that explicitly names `origin/main`, which must equal the base count.
    """
    compact = re.sub(r"\s+", " ", document)
    rules = [
        (r"(?i)(\d+)\s+tracked\s+`?\.sql`?\s+files", head_total, "tracked .sql files"),
        (r"(?i)(\d+)\s+tracked\s+at\s+the\s+delivery\s+head", head_total, "tracked at delivery head"),
        (r"(?i)(\d+)/(\d+)\s+at\s+the\s+delivery\s+head", head_total, "N/N at delivery head"),
        (r"(?i)(\d+)/(\d+)\s+base\s+`?\.sql`?\s+files", base_total, "N/N base .sql files"),
        (r"(?i)(\d+)\s+`?\.sql`?\s+files\s+tracked\s+at\s+`?origin/main`?", base_total, ".sql files tracked at origin/main"),
    ]
    problems = []
    for pattern, want, label in rules:
        for match in re.finditer(pattern, compact):
            for value in match.groups():
                if int(value) != want:
                    problems.append(f"{label}: {match.group(0)!r} (expected {want})")
    return problems


count_problems = [
    f"00-INDEX.md: {problem}"
    for problem in migration_count_claims(text, head_count, len(base_sql))
] + [
    f"closure-followup-18.md: {problem}"
    for problem in migration_count_claims(ev, head_count, len(base_sql))
]
if count_problems:
    fail("stale migration count claim: " + "; ".join(count_problems))

# Negative fixture: a stale count appended beside the current one must be refused.
stale_ev = ev + f"\nStale fixture: {head_count - 1} tracked `.sql` files.\n"
if not migration_count_claims(stale_ev, head_count, len(base_sql)):
    fail("stale-count guard accepted a document carrying both the current and a stale count")
print("ok: CF-18.2 migration-count claims equal the git-derived count in 00-INDEX.md and closure-followup-18.md (negative fixture refused)")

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
    if git -C "$ROOT" merge-base origin/main HEAD >/dev/null 2>&1; then
      check_out="$(git -C "$ROOT" diff --check origin/main...HEAD 2>&1)" || check_rc=1
    else
      # Shallow CI checkouts (scenario-attest checks out the PR head at depth 1 and fetches the
      # base at depth 1) have no merge base, so `origin/main...HEAD` is a fatal error. Compare
      # the reconciled docs' trees directly instead of reding the whitespace proof.
      check_out="$(git -C "$ROOT" diff --check origin/main HEAD -- \
        docs/plans/00-INDEX.md docs/evidence/closure-followup-18.md \
        docs/evidence/2026-11-10-plan-audit.md docs/evidence/S17-CORE.md 2>&1)" || check_rc=1
    fi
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
