#!/usr/bin/env bash
# conveyor#1442 — the conformance instrument, bound to executed checks.
#
# The unit's scenarios and where this test witnesses them:
#   @verify=CI.1  the audit's rule fixtures pass (self-test)
#   @verify=CI.2  every rule the audit can emit is registered in the standard (check-standard)
#   @verify=CI.3  the audit measures the fetched pack and its register is internally consistent
#   @verify=CI.4  the four new rules are registered and every gap names its rule and severity
#   @verify=CI.5  the rework register owns the open classes; a reg-* package carries --registers
#   @verify=CI.6  the register ratchet reads the checker's report and may not grow
#   @verify=BASE.1  the accepted-gap baseline lists only gaps the fetched pack still carries
#
# Usage: bash scripts/ci/tests/conformance_instrument.sh [pack-dir]
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

# CI runs Python 3.14 as `python3`; a dev box may also have a 3.14 binary beside a newer one.
py=python3
command -v python3.14 >/dev/null 2>&1 && py=python3.14

pack="${1:-docs/design/data}"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# CI.1 — the four rules' positive and negative fixtures.
"$py" -I scripts/audit-programme-conformance.py --self-test >/dev/null

# CI.2 — every rule the audit can emit is registered in governance/conformance.json.
"$py" -I scripts/audit-programme-conformance.py --check-standard >/dev/null

# CI.3, CI.4 — the audit over the fetched pack: the register parses, every gap belongs to a
# registered rule and carries a severity and a subject, and the counts are the gaps' sum.
"$py" -I scripts/check-registers.py --snapshot "$pack" --out "$tmp/registers.json" >/dev/null
"$py" -I scripts/audit-programme-conformance.py --snapshot "$pack" --out "$tmp/conformance" \
  --report --registers "$tmp/registers.json" --rework-out "$tmp/rework.json" >/dev/null
"$py" - "$tmp/conformance/conformance-gap-register.json" "$root/governance/conformance.json" <<'PY'
import json
import sys

register = json.load(open(sys.argv[1]))
standard = json.load(open(sys.argv[2]))
rules = standard.get("rules", {})
gaps = register.get("gaps")
assert isinstance(gaps, list), "the register carries no gaps list"
for gap in gaps:
    rule = gap.get("rule")
    assert rule in rules, f"gap rule {rule!r} is not registered in the standard"
    assert gap.get("severity") in ("P0", "P1", "P2", "P3"), gap
    assert gap.get("subject"), gap
counts = register.get("counts") or {}
assert sum(counts.values()) == len(gaps), f"counts {counts} do not sum to {len(gaps)} gaps"
for rule in (
    "msp_assets_typed",
    "adr_rows_complete",
    "project_class_outputs",
    "project_decision_record",
):
    assert rule in rules, f"{rule} is not registered in the standard"
PY

# CI.5 — the rework register owns each open class; a register finding's package names the
# register report it is measured with.
"$py" - "$tmp/rework.json" <<'PY'
import json
import sys

rework = json.load(open(sys.argv[1]))
packages = rework.get("packages")
# A clean live register carries zero packages (measured 2026-12-15 after #2722 and #2487 closed
# the last nine): the shape is still checked, and every package present is held to the rule.
assert isinstance(packages, list), "the rework register carries no packages list"
for package in packages:
    key = str(package.get("key") or "")
    if key.startswith("reg-"):
        assert "--registers" in str(package.get("acceptance_command") or ""), key
PY

# CI.6 — the ratchet reads the checker's report and may not grow.
"$py" -I scripts/check-evidence-ratchet.py --registers "$tmp/registers.json" >/dev/null

# BASE.1 — the accepted-gap baseline is never stale against the fetched pack: an entry whose
# gap the pack no longer carries is refused (conveyor#1010), so a prune is witnessed here too.
"$py" -I scripts/audit-programme-conformance.py --snapshot "$pack" --stale-baseline-check \
  --baseline docs/evidence/conformance-baseline.json >/dev/null

echo "conformance_instrument: OK — self-test, standard, register, rework, ratchet and baseline"
