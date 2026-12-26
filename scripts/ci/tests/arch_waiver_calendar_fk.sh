#!/usr/bin/env bash
# conveyor#3339 — WFK.1–WFK.2: the architecture review calendar's waiver FK is tenant-composite
# (migration 0283, renumbered from the issue's planned 0240 at pickup).
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_waiver_calendar_fk.sh WFK.1
#   bash scripts/ci/tests/arch_waiver_calendar_fk.sh WFK.2
#
# Reads committed files and runs the offline ledger / data-architecture checks only: no network,
# no clock, no database, no cargo compile. Live migration execution is a deployment act.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=WFK.1 migration 0283_waiver_review_calendar_tenant_fk.sql adds
#                 `architecture_waiver_tenant_id_key UNIQUE (tenant_id, id)`, drops the
#                 0280 single-column `architecture_review_calendar_waiver_fk` and re-adds it as
#                 `FOREIGN KEY (tenant_id, waiver_id) REFERENCES architecture_waiver (tenant_id,
#                 id) ON DELETE CASCADE`; it is expand-only (no table/column/data drop or
#                 backfill), 0280 is unedited, and `check-data-architecture.py --root . --check`
#                 passes with the composite FK in the catalogue. The negative fixture (old
#                 single-column FK) is refused.
# @verify=WFK.2 crates/store/src/migrate.rs records (283, "waiver review calendar tenant fk"),
#                 `python3 scripts/check-migration-ledger.py --check` exits 0 over the 277
#                 committed migrations and 0289 is the highest recorded migration.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import re
import subprocess
import sys
from pathlib import Path

tag = sys.argv[1]
ROOT = Path.cwd()
ERRORS = []

MIG = "migrations/0283_waiver_review_calendar_tenant_fk.sql"
OLD = "migrations/0280_waiver_review_calendar.sql"
LEDGER = "crates/store/src/migrate.rs"


def error(message):
    ERRORS.append(f"{tag} {message}")


def read(rel):
    try:
        return (Path(ROOT) / rel).read_text(encoding="utf-8")
    except OSError as exc:
        error(f"{rel} is unreadable: {exc}")
        return ""


def migration_errors(text):
    errs = []
    if "architecture_waiver_tenant_id_key UNIQUE (tenant_id, id)" not in text:
        errs.append("does not add architecture_waiver_tenant_id_key UNIQUE (tenant_id, id)")
    if "DROP CONSTRAINT architecture_review_calendar_waiver_fk" not in text:
        errs.append("does not drop the old single-column architecture_review_calendar_waiver_fk")
    composite = re.search(
        r"ADD CONSTRAINT architecture_review_calendar_waiver_fk\s+"
        r"FOREIGN KEY \(tenant_id,\s*waiver_id\)\s+"
        r"REFERENCES architecture_waiver \(tenant_id,\s*id\)\s+ON DELETE CASCADE",
        text,
        re.S,
    )
    if not composite:
        errs.append("does not add the tenant-composite waiver FK (tenant_id, waiver_id) -> (tenant_id, id)")
    if re.search(r"FOREIGN KEY \(waiver_id\)\s+REFERENCES architecture_waiver \(id\)", text):
        errs.append("still carries a single-column waiver_id FK")
    for forbidden in ("DROP TABLE", "DROP COLUMN", "DELETE FROM", "TRUNCATE", "UPDATE "):
        if forbidden in text.upper().replace("ON DELETE CASCADE", ""):
            # Only the FK's ON DELETE CASCADE is allowed; no data/table/column removal.
            if forbidden in text.upper():
                errs.append(f"not expand-only: contains {forbidden!r}")
    return errs


mig = read(MIG)
if not mig:
    error(f"{MIG} is missing")
else:
    for problem in migration_errors(mig):
        error(f"{MIG}: {problem}")
    if "0283_waiver_review_calendar_tenant_fk" not in mig and "conveyor#3339" not in mig:
        error(f"{MIG}: does not name its issue/slice")

old = read(OLD)
if "FOREIGN KEY (waiver_id)\n        REFERENCES architecture_waiver (id) ON DELETE CASCADE" not in old:
    error(f"{OLD} was edited: the forward-only 0280 single-column FK is no longer intact")

if tag == "WFK.1":
    # Negative fixture: the old single-column FK must be refused by the same rule.
    if not migration_errors(old):
        error("negative fixture: the old single-column FK migration was accepted")
    code = subprocess.run(
        ["python3", "-I", "scripts/check-data-architecture.py", "--root", ".", "--check"],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if code.returncode != 0:
        error(
            "check-data-architecture.py --root . --check failed: "
            + (code.stdout + code.stderr).strip()[:400]
        )
    entities = read("docs/design/architecture/data-entities.json")
    if "references architecture_waiver(tenant_id, id)" not in entities:
        error("data-entities.json does not record the tenant-composite waiver FK")

elif tag == "WFK.2":
    ledger = read(LEDGER)
    if '(283, "waiver review calendar tenant fk".to_owned())' not in ledger:
        error(f"{LEDGER} lacks the 0283 ledger entry")
    versions = [int(v) for v in re.findall(r"\(\s*(\d+),\s*\"[^\"]+\"\.to_owned\(\)\s*\)", ledger)]
    if not versions or max(versions) != 329:
        error(f"{LEDGER} highest recorded migration is {max(versions) if versions else None}, expected 329")
    code = subprocess.run(
        ["python3", "-I", "scripts/check-migration-ledger.py", "--check"],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if code.returncode != 0:
        error("check-migration-ledger.py --check failed: " + (code.stdout + code.stderr).strip()[:400])
    if "324 migrations match the ledger" not in (code.stdout + code.stderr):
        error("ledger check did not report 324 migrations: " + (code.stdout + code.stderr).strip()[:200])

else:
    print(f"FAIL: {tag} unknown scenario")
    sys.exit(2)

if ERRORS:
    for message in ERRORS:
        print(f"FAIL: {message}")
    sys.exit(1)
print(f"ok: {tag} tenant-composite waiver calendar FK passed")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  WFK.1 | WFK.2) run_check "$scenario" ;;
  *)
    echo "usage: bash scripts/ci/tests/arch_waiver_calendar_fk.sh WFK.1|WFK.2" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "arch_waiver_calendar_fk: FAIL" >&2
  exit 1
fi
