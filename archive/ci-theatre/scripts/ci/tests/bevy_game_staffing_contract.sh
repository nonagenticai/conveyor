#!/usr/bin/env bash
# conveyor#3681 — the HR staffing contract decision record at HEAD.
#
# Offline acceptance harness for the @verify scenario of issue #3681:
#
# @verify=BGG.31 the decision record docs/design/GEMBA-WALK-STAFFING-CONTRACT.md states the
#              measured partial state and existing actions, the three options with their reads
#              and writes, the authority boundary (player viewpoint vs hiring authority), and
#              the owner decision or the honest-gate default, and the gap note row links the
#              record
#
# The compile and browser results are recorded on the issue/PR; this harness proves the
# offline contract they must keep passing.
#
# Usage: bash scripts/ci/tests/bevy_game_staffing_contract.sh [BGG.31]
# With an id, only that scenario is checked and named (the attestation runs one id at a time).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(BGG.31)
fi
for id in "${ids[@]}"; do
  case "$id" in
    BGG.31) ;;
    *) echo "usage: $0 [BGG.31]" >&2; exit 2 ;;
  esac
done

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
want() { # id
  case " ${ids[*]} " in *" $1 "*) return 0 ;; *) return 1 ;; esac
}

if want BGG.31; then
  if out="$(python3 - <<'PY' 2>&1
import pathlib
import re
import sys

record_path = pathlib.Path("docs/design/GEMBA-WALK-STAFFING-CONTRACT.md")
gap_path = pathlib.Path("docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md")
if not record_path.exists():
    print("docs/design/GEMBA-WALK-STAFFING-CONTRACT.md is missing")
    sys.exit(1)
record = record_path.read_text(errors="replace")
rflat = " ".join(record.split())
gaps = gap_path.read_text(errors="replace")
problems = []

# 1. Measured partial state and the existing actions (grounded in the source files).
for needle in (
    "measured partial state",
    "positions.list",
    "positions.create",
    "positions.update",
    "job_catalogue.list",
    "job_releases.publish",
    "job_bindings.create",
    "members.list",
    "invites.create",
    "research.repo_snapshot",
    "no `candidates.*`, `staffing.*` or `staffing_case` action",
    "409 job_binding_approval_required",
    "no `binding_id`",
    "jobs.list` (`handlers.rs:678`)",
    "jobs.get` (`handlers.rs:731`)",
    "jobs.retry` (`handlers.rs:797`)",
    "jobs:read",
    "members.remove` (`rbac.rs:437`)",
    "game.js:1317",
    "game.js:1318",
    "game.js:1319",
    "HR staffing case",
    "one match only",
    "`dept` (labelled Department)",
    "`floor` (labelled Home floor)",
):
    if needle not in rflat:
        problems.append(f"record lacks {needle!r}")
grounding = {
    "crates/actions/src/positions.rs": ("positions.create", "positions.update", "positions.delegate"),
    "crates/actions/src/organisation.rs": (
        "job_catalogue.create",
        "job_releases.publish",
        "job_bindings.create",
        "jobs.create",
        "jobs.update",
        "jobs.release",
        "jobs.retire",
    ),
    "crates/actions/src/handlers.rs": (
        "members.list",
        "members.set_role",
        "jobs.list",
        "jobs.get",
        "jobs.retry",
    ),
    "crates/actions/src/rbac.rs": (
        "invites.create",
        "invites.list",
        "invites.revoke",
        "members.remove",
    ),
    "crates/actions/src/integrations/research_evidence.rs": ("research.repo_snapshot",),
}
for rel, names in grounding.items():
    src = pathlib.Path(rel)
    if not src.exists():
        problems.append(f"{rel} is missing")
        continue
    text = src.read_text(errors="replace")
    for name in names:
        if f'name = "{name}"' not in text:
            problems.append(f"{rel} lacks action {name!r}")
# Attribution checks: the record names where each action lives; keep it true.
handlers_text = pathlib.Path("crates/actions/src/handlers.rs").read_text(errors="replace")
org_text = pathlib.Path("crates/actions/src/organisation.rs").read_text(errors="replace")
if 'name = "members.remove"' in handlers_text:
    problems.append("members.remove is no longer in rbac.rs (handlers.rs now defines it)")
for name in ("jobs.list", "jobs.get", "jobs.retry"):
    if f'name = "{name}"' in org_text:
        problems.append(f"{name} is no longer in handlers.rs (organisation.rs now defines it)")
mock = pathlib.Path("docs/design/game.js")
if mock.exists():
    mtext = mock.read_text(errors="replace")
    if "staffing-case" in mtext:
        problems.append("game.js now contains literal staffing-case (record says it does not)")
    for needle in ("case 'hire'", "case 'research'", "case 'acquire'", "HR staffing case"):
        if needle not in mtext:
            problems.append(f"game.js lacks {needle!r}")

# 2. The three options, each with its reads and writes.
for option in ("### Option A", "### Option B", "### Option C"):
    if option not in record:
        problems.append(f"record lacks option heading {option!r}")
for marker in ("- **Reads:**", "- **Writes:**"):
    if record.count(marker) != 3:
        problems.append(f"record has {record.count(marker)} {marker!r} rows, expected 3")
if "honest gate" not in rflat:
    problems.append("record does not name the honest gate")

# 3. The authority boundary.
for needle in (
    "authority boundary",
    "never gains hiring authority by assuming",
    "view preset, not a privilege",
    "never changes a permission",
    "organisation:write",
    "members:write",
):
    if needle not in rflat:
        problems.append(f"record lacks authority-boundary phrase {needle!r}")

# 4. The owner decision or the honest-gate default (and no session signing as owner).
for needle in (
    "**pending**",
    "a Claude session does not sign as owner",
    "Default until decided",
    "Option C — the HR desk is an honest gate",
    "Recommendation",
):
    if needle not in rflat:
        problems.append(f"record lacks decision phrase {needle!r}")

# 5. No implementation is claimed: the record states no code/action/schema/migration change.
for needle in ("No code, action, schema, migration", "no code, action, schema"):
    if needle not in rflat:
        problems.append(f"record lacks no-change statement {needle!r}")

# 6. The record links the gap note row, and every relative link resolves.
no_target = 0
for label, target in re.findall(r"\[([^\]]+)\]\(([^)]+)\)", record):
    if target.startswith(("http://", "https://", "#")):
        continue
    path = (record_path.parent / target.split("#", 1)[0]).resolve()
    if not path.exists():
        problems.append(f"record link {target!r} does not resolve")
    if target.endswith("bevy-game-reference-gaps.md"):
        no_target += 1
if no_target == 0:
    problems.append("record does not link the gap note")
if "HR staffing" not in rflat:
    problems.append("record does not name the HR staffing row")

# 7. The gap note carries the dated section and the row links the record.
if "## Staffing contract · 2026-12-25" not in gaps:
    problems.append("gap note lacks the Staffing contract section")
row = next((line for line in gaps.splitlines() if line.startswith("| HR staffing |")), "")
if not row:
    problems.append("gap note lacks the HR staffing row")
elif "../../../design/GEMBA-WALK-STAFFING-CONTRACT.md" not in row:
    problems.append("HR staffing row does not link the decision record")
if "pending" not in row or "honest gate" not in row:
    problems.append("HR staffing row does not name the pending decision and honest-gate default")
record_link = (gap_path.parent / "../../../design/GEMBA-WALK-STAFFING-CONTRACT.md").resolve()
if not record_link.exists():
    problems.append("gap note link to the decision record does not resolve")

if problems:
    print("; ".join(problems))
    sys.exit(1)
print(
    "the decision record states the measured partial state, three options with reads and writes, "
    "the authority boundary and the pending owner decision with the honest-gate default; the gap note row links it"
)
PY
)"; then
    ok "BGG.31 the staffing contract decision record settles the HR desk: $out"
  else
    bad "BGG.31 the staffing contract decision record is incomplete: $out"
  fi
fi

exit "$fail"
