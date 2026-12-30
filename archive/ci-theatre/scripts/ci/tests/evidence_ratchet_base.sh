#!/usr/bin/env bash
# The evidence ratchet's base is the merge-base, not the base branch's moving tip.
#
# A branch cut before main resolved a required row must pass: its head is compared with where it
# diverged, not with main's later progress. A genuine growth still fails.
set -euo pipefail

root=$(cd "$(dirname "$0")/../../.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

git -C "$tmp" init -q
git -C "$tmp" config user.email "test@example.com"
git -C "$tmp" config user.name "evidence ratchet test"
mkdir -p "$tmp/docs/design/data" "$tmp/scripts"
cp "$root/scripts/check-evidence-ratchet.py" "$tmp/scripts/check-evidence-ratchet.py"

# Write a record with N required, due, absent artefacts.
write_record() {
  python3 - "$tmp" "$1" <<'PY'
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
count = int(sys.argv[2])
artefacts = [
    {
        "standard": "MSP",
        "category": f"category-{index}",
        "due_state": "due",
        "status": "absent",
        "mandatory": True,
    }
    for index in range(count)
]
document = "window.CONVEYOR_STANDARDS = " + json.dumps({"artefacts": artefacts}) + ";\n"
(root / "docs/design/data/standards.js").write_text(document)
PY
}

commit() {
  git -C "$tmp" add -A
  git -C "$tmp" commit -q -m "$1"
  git -C "$tmp" rev-parse HEAD
}

write_record 2
base=$(commit "base: two required rows absent")

# main resolves one of the two rows after the branch was cut.
write_record 1
main=$(commit "main: one row resolved")

# The branch is cut from the base and carries no change of its own.
git -C "$tmp" checkout -q -b stale "$base"

run() {
  local status=0
  python3 "$tmp/scripts/check-evidence-ratchet.py" --base "$1" >/dev/null 2>&1 || status=$?
  echo "$status"
}

merge_base=$(git -C "$tmp" merge-base HEAD "$main")
[ "$merge_base" = "$base" ] || {
  echo "FAIL: the merge-base is $merge_base, expected $base" >&2
  exit 1
}

[ "$(run "$merge_base")" = "0" ] || {
  echo "FAIL: a stale branch with no standards change must pass against its merge-base" >&2
  exit 1
}

[ "$(run "$main")" = "1" ] || {
  echo "FAIL: the old live-tip base must reproduce the false red (growth)" >&2
  exit 1
}

# A genuine growth on the branch still fails against the merge-base.
write_record 3
commit "branch: a new required row absent"
[ "$(run "$merge_base")" = "1" ] || {
  echo "FAIL: a genuine required-absent growth must fail" >&2
  exit 1
}

echo "evidence-ratchet base: merge-base passes, live-tip false red and genuine growth fail"
