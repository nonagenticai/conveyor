#!/usr/bin/env bash
# epic_register_keys.sh — #1950 acceptance: the published register carries a package for every
# absent, due epic the record derives.
#
#   bash scripts/ci/tests/epic_register_keys.sh             # the materialised pack
#   bash scripts/ci/tests/epic_register_keys.sh --self-test # the refusal and acceptance fixtures
#
# @verify=E4 the published register carries every absent-epic package
#
# The population is read from the materialised pack's record (`docs/design/data/standards.json`),
# never from a pinned list: a project closing or a tranche coming due moves the check with the
# record. Only `due_state == "due"` rows owe a package — a scheduled epic is the record's
# planning signal and the register does not carry it yet.
#
# The pack is a build output. Run `bash scripts/ci/fetch-design-pack.sh` first (the design-pack
# job has already done so when this test runs there). EPIC_RECORD and EPIC_REGISTER name other
# files; --self-test uses that to witness the check failing on a register that lacks the key.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

check() {
  python3 -I - "$1" "$2" <<'PY'
import json
import sys

record_path, register_path = sys.argv[1], sys.argv[2]
with open(record_path, encoding="utf-8") as handle:
    record = json.load(handle)
with open(register_path, encoding="utf-8") as handle:
    register = json.load(handle)

absent_due = [
    row
    for row in record.get("artefacts") or []
    if row.get("category") == "epic"
    and row.get("status") == "absent"
    and row.get("due_state") == "due"
]
published = {str(package.get("key")) for package in register.get("packages") or []}
missing = sorted(
    str(row.get("package_key") or "")
    for row in absent_due
    if str(row.get("package_key") or "") not in published
)
if missing:
    print(
        "epic_register_keys: the published register lacks: " + ", ".join(missing),
        file=sys.stderr,
    )
    sys.exit(1)
print(
    f"epic_register_keys: {len(absent_due)} absent-due epic package(s) published: "
    + ", ".join(sorted(str(row.get("package_key")) for row in absent_due))
)
PY
}

if [ "${1:-}" = "--self-test" ]; then
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  python3 -I - "$tmp" <<'PY'
import json
import sys

tmp = sys.argv[1]
record = {
    "artefacts": [
        {"id": "std-safe-epic-x", "category": "epic", "status": "absent",
         "due_state": "due", "package_key": "std-safe-epic-x:X"},
        {"id": "std-safe-epic-y", "category": "epic", "status": "absent",
         "due_state": "scheduled", "package_key": "std-safe-epic-y:Y"},
    ]
}
with open(f"{tmp}/record.json", "w", encoding="utf-8") as handle:
    json.dump(record, handle)
with open(f"{tmp}/register-with.json", "w", encoding="utf-8") as handle:
    json.dump({"packages": [{"key": "std-safe-epic-x:X"}]}, handle)
with open(f"{tmp}/register-without.json", "w", encoding="utf-8") as handle:
    json.dump({"packages": []}, handle)
PY
  check "$tmp/record.json" "$tmp/register-with.json" >/dev/null || {
    echo "epic_register_keys: self-test: the carried package was refused" >&2
    exit 1
  }
  if check "$tmp/record.json" "$tmp/register-without.json" 2>/dev/null; then
    echo "epic_register_keys: self-test: the missing package was accepted" >&2
    exit 1
  fi
  # register-with.json carries X and omits Y: the check above accepting it is also the proof
  # that a scheduled epic's package is not owed.
  echo "epic_register_keys: self-test OK (carried accepted, missing refused, scheduled exempt)"
  exit 0
fi

for path in docs/design/data/standards.json docs/design/data/rework.json; do
  test -f "$path" || {
    echo "epic_register_keys: $path is missing; materialise the pack first" >&2
    exit 1
  }
done

check "${EPIC_RECORD:-docs/design/data/standards.json}" "${EPIC_REGISTER:-docs/design/data/rework.json}"
