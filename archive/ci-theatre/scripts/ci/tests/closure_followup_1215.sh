#!/usr/bin/env bash
# closure_followup_1215.sh — the #1215 design-pack adoption window is measured and the owner's
# decision is recorded (#3368).
#
#   bash scripts/ci/tests/closure_followup_1215.sh CF-1215.1
#
# @verify=CF-1215.1 — docs/evidence/design-pack-adoption-record.md records the unchanged
#   instrument and prediction, the window start and fixed point, the five pack-touching PRs with
#   number, head, conflicted pack-path count and pack-file count against the baseline, and the
#   owner's adopt/stop decision with owner and date. The scenario is BLOCKED while the owner
#   decision is OPEN: the harness refuses to pass an incomplete record.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"

want="${1:-all}"
case "$want" in
  all|CF-1215.1) ;;
  *)
    echo "usage: bash scripts/ci/tests/closure_followup_1215.sh [CF-1215.1]" >&2
    exit 2
    ;;
esac

doc="docs/evidence/design-pack-adoption-record.md"
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1" >&2; fail=1; }

check_doc() { # path — exit 0 iff the document records every required CF-1215.1 fact
  python3 -I - "$1" <<'PY'
import re
import sys
from pathlib import Path

doc = Path(sys.argv[1])
if not doc.is_file() or doc.stat().st_size == 0:
    raise SystemExit(f"FAIL: {doc} is missing or empty")
text = doc.read_text(encoding="utf-8")

required = [
    ("git diff --name-only origin/main...origin/<pr-head> | grep -cE '^docs/design/(data|docs)/|^docs/evidence/'", "the pre-registered pack-file instrument"),
    ("git merge-tree --write-tree --name-only origin/main origin/<pr-head>", "the pre-registered merge-tree instrument"),
    ("After the change merges, over the next 5 pack-touching PRs: each PR head carries **0** pack", "the pre-registered prediction"),
    ("**0** conflicted pack paths", "the prediction's zero-conflict clause"),
    ("design-pack.sh` still fails on a seeded coverage/standards regression", "the seeded-regression clause"),
    ("17-PR figures above are the comparison baseline", "the baseline comparison sentence"),
    ("22004695b", "the baseline origin/main sha"),
    ("2026-12-02T08:43:17Z", "the baseline measurement time"),
    ("483", "the baseline pack-file count"),
    ("**6** conflicted pack paths", "the baseline conflicted pack-path count"),
    ("e987bc9da22620401f4c52286fe4a18f4569f667", "the window-start commit"),
    ("2026-12-02T22:08:26Z", "the window-start time"),
    ("29229dce542629900cef1157804e28a4d2f29182", "the fixed point"),
    ("OWNER DECISION: ADOPT", "the owner's adopt decision"),
    ("georgiedekker", "the owner"),
    ("2026-12-24", "the decision date"),
    ("PASS", "the passing scenario status"),
]
problems = [f"{label} is missing ({token!r})" for token, label in required if token not in text]
if problems:
    raise SystemExit("FAIL: " + "; ".join(problems))

rows = {}
for line in text.splitlines():
    m = re.match(r"^\|\s*#(\d+)\s*\|\s*`([0-9a-f]{40})`\s*\|\s*([^|]+?)\s*\|\s*(\d+)\s*\|\s*(\d+)\s*\|", line)
    if m:
        rows[int(m.group(1))] = (m.group(2), int(m.group(4)), int(m.group(5)))
expected = {
    1323: ("539ced669eeda319afe8e4b363c0696a582eacbe", 0, 2),
    1325: ("4152ecec0f10e93d0034b40e0d192f681bc53371", 0, 249),
    1328: ("fc3232789919c94f3231259fb4ddf1a5170489a9", 0, 0),
    1330: ("4e4ad51da473b21853ba6784c4a40acd975ab6c5", 0, 2),
    1346: ("ca93ef6dd059ed785322283eeb80db4b801620a0", 0, 0),
}
missing = sorted(set(expected) - set(rows))
if missing:
    raise SystemExit(f"FAIL: measurement table lacks PR row(s) {missing}")
for number, (head, conflicted, pack) in expected.items():
    got_head, got_conflicted, got_pack = rows[number]
    if got_head != head or got_conflicted != conflicted or got_pack != pack:
        raise SystemExit(
            f"FAIL: PR #{number} row is {rows[number]!r}, expected {(head, conflicted, pack)!r}"
        )
PY
}

if [ ! -s "$doc" ]; then
  bad "CF-1215.1 $doc is missing or empty"
else
  if check_doc "$doc"; then
    ok "CF-1215.1 the evidence records the unchanged instrument/prediction, five measured PRs and the owner's ADOPT decision"
  else
    bad "CF-1215.1 the evidence is missing a required measurement or owner-decision fact"
  fi
fi

# The committed sources the record cites must still carry the facts.
for pair in \
  ".github/workflows/design-pack-publish.yml:docs/design/**" \
  ".github/workflows/design-pack-publish.yml:seed/**" \
  "scripts/ci/build-design-pack.sh:build-design-pack.sh" \
  "scripts/ci/tests/design_pack_ref.sh:#1215 P2.2 and P2.1's transport"
do
  file="${pair%%:*}"
  needle="${pair#*:}"
  if [ ! -s "$file" ]; then
    bad "CF-1215.1 cited source file $file is missing"
  elif ! grep -qF -- "$needle" "$file"; then
    bad "CF-1215.1 cited source $file no longer carries '$needle'"
  fi
done

# Negative control: removing a measured PR head must fail the document check.
if [ -s "$doc" ]; then
  tmp="$(mktemp)"
  trap 'rm -f "$tmp"' EXIT
  sed -e 's/4152ecec0f10e93d0034b40e0d192f681bc53371/(missing)/g' "$doc" >"$tmp"
  if check_doc "$tmp" >/dev/null 2>&1; then
    bad "CF-1215.1 the check accepted a record with the PR #1325 head removed"
  else
    ok "CF-1215.1 a record missing a measured PR head is refused"
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi

if [ -s "$doc" ] && grep -qE 'OWNER DECISION: OPEN' "$doc"; then
  echo "BLOCKED: CF-1215.1 the window is measured but the owner's adopt/stop decision is OPEN (no owner or date recorded)" >&2
  exit 1
fi
if [ -s "$doc" ] && ! grep -qE 'OWNER DECISION: ADOPT' "$doc"; then
  echo "BLOCKED: CF-1215.1 the record carries no ADOPT/STOP decision" >&2
  exit 1
fi
echo "CF-1215.1 PASS"
