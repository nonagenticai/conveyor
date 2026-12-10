#!/usr/bin/env bash
# conveyor#2178 — the five package ADR sources on main are the record's own content, and the
# register agrees with the tree in both directions once the pack is fetched.
#
# ADRSRC.1: every live ADR row has its source on the tree (the register check).
# ADRSRC.2: the pack check reports no missing or orphan ADR row.
set -euo pipefail
cd "$(dirname "$0")/../../.."

# @verify=ADRSRC.1
python3 -I scripts/seed-adr-register.py --check >/dev/null
echo "ADRSRC.1: the register carries every ADR source with no error"

# @verify=ADRSRC.2
bash scripts/ci/fetch-design-pack.sh >/dev/null 2>&1
python3 scripts/check-registers.py --check >/dev/null
echo "ADRSRC.2: the pack check reports no adr_missing_row or adr_orphan_row finding"
