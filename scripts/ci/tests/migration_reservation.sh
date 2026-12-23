#!/usr/bin/env bash
# Static harness for #3441 — migration numbers are reserved per parallel lane.
#
# @verify=MRES-1.1 the reservation table records each active lane's block and the ledger check passes
# @verify=MRES-1.2 a planted duplicate reservation or out-of-block migration fails the harness
#
# Offline and bounded (no network, no database). Usage:
#   bash scripts/ci/tests/migration_reservation.sh [MRES-1.1|MRES-1.2|all]
#
# MIGRATION_RESERVATION_ROOT=<dir> checks a fixture tree instead of this worktree (used by the
# MRES-1.2 mutation control; the embedded supply ledger check runs only against the real tree).
set -uo pipefail

SCRIPT="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
TMPDIR_FIXTURE=""
cleanup() { if [ -n "$TMPDIR_FIXTURE" ] && [ -d "$TMPDIR_FIXTURE" ]; then rm -rf "$TMPDIR_FIXTURE"; fi; }
trap cleanup EXIT HUP INT TERM

# Parse the reserved table from <root>/migrations/README.md and check the tree.
# Prints ok/FAIL lines carrying the scenario id; exits non-zero on any failure.
check_tree() {
  local root="$1" id="$2"
  local out status
  out="$(python3 - "$root" "$id" <<'PY'
import re
import sys
from pathlib import Path

root = Path(sys.argv[1])
sid = sys.argv[2]
oks = []
fails = []


def ok(msg):
    oks.append("ok: %s %s" % (sid, msg))


def fail(msg):
    fails.append("FAIL: %s %s" % (sid, msg))


def strip_bt(s):
    return s.strip().replace("\x60", "").strip()


def parse_reserved(text):
    rows = []
    in_section = False
    for line in text.splitlines():
        s = line.strip()
        if re.match(r"^###\s+Reserved blocks\s*$", s, re.I):
            in_section = True
            continue
        if in_section and s.startswith("#"):
            break
        if not in_section or not s.startswith("|"):
            continue
        cells = [c.strip() for c in s.strip("|").split("|")]
        if not cells:
            continue
        if cells[0].lower() in ("lane branch", "lane", "branch"):
            continue
        if all(re.match(r"^:?-+:?$", c.replace(" ", "")) for c in cells if c):
            continue
        if len(cells) < 2:
            fail("malformed reservation row: %r" % s)
            continue
        lane = strip_bt(cells[0])
        block = strip_bt(cells[1])
        m = re.match(r"^(\d{4})\s*[-–—]\s*(\d{4})$", block)
        if not m:
            fail("malformed reserved block for lane '%s': %r" % (lane, cells[1]))
            continue
        start, end = int(m.group(1)), int(m.group(2))
        files_cell = cells[2] if len(cells) > 2 else ""
        files = re.findall(r"\d{4}_[A-Za-z0-9_]+\.sql", files_cell)
        rows.append(
            {"lane": lane, "start": start, "end": end, "files": files}
        )
    return rows


mig_dir = root / "migrations"
readme_path = mig_dir / "README.md"
text = ""
if not readme_path.is_file():
    fail("missing migrations/README.md under %s" % root)
else:
    text = readme_path.read_text(encoding="utf-8")

rows = parse_reserved(text) if text else []
if not rows:
    fail("no reserved blocks parsed from migrations/README.md")
else:
    ok("reservation table lists %d lane block(s)" % len(rows))

for r in rows:
    if r["start"] > r["end"]:
        fail(
            "lane '%s' reserved block %04d-%04d is inverted"
            % (r["lane"], r["start"], r["end"])
        )

collided = False
for i in range(len(rows)):
    for j in range(i + 1, len(rows)):
        a, b = rows[i], rows[j]
        lo = max(a["start"], b["start"])
        hi = min(a["end"], b["end"])
        if lo <= hi:
            collided = True
            fail(
                "reservation collision: lanes '%s' and '%s' both reserve migration %04d "
                "(blocks %04d-%04d and %04d-%04d)"
                % (
                    a["lane"],
                    b["lane"],
                    lo,
                    a["start"],
                    a["end"],
                    b["start"],
                    b["end"],
                )
            )
if rows and not collided:
    ok("reserved blocks are pairwise disjoint")

expected_sd_files = [
    "0267_tenant_service_endpoint_contract_drop.sql",
    "0268_dev_gate_set.sql",
]
sd_rows = [
    r
    for r in rows
    if "self-development" in r["lane"]
]
if len(sd_rows) != 1:
    fail("expected exactly one self-development reservation row, found %d" % len(sd_rows))
else:
    sd = sd_rows[0]
    missing = [f for f in expected_sd_files if not (mig_dir / f).is_file()]
    if missing:
        fail("self-development migration file(s) missing: " + ", ".join(missing))
    if sd["start"] != 267 or sd["end"] != 268:
        fail(
            "self-development reserved block is %04d-%04d, expected 0267-0268 to match its migrations"
            % (sd["start"], sd["end"])
        )
    for f in expected_sd_files:
        if f not in sd["files"]:
            fail("self-development reservation row does not declare %s" % f)
    if (
        not missing
        and sd["start"] == 267
        and sd["end"] == 268
        and all(f in sd["files"] for f in expected_sd_files)
    ):
        ok("self-development migrations 0267/0268 exist and match reserved block 0267-0268")

outside_ok = True
if rows:
    min_start = min(r["start"] for r in rows)
    declared = {}
    for r in rows:
        for f in r["files"]:
            if f in declared and declared[f] != r["lane"]:
                fail(
                    "migration %s is claimed by both '%s' and '%s'"
                    % (f, declared[f], r["lane"])
                )
                outside_ok = False
            declared[f] = r["lane"]
            num = int(f[:4])
            if not (r["start"] <= num <= r["end"]):
                fail(
                    "lane '%s': migration file %s (%04d) falls outside its reserved block %04d-%04d"
                    % (r["lane"], f, num, r["start"], r["end"])
                )
                outside_ok = False
            if not (mig_dir / f).is_file():
                fail(
                    "lane '%s': declared migration file %s does not exist in migrations/"
                    % (r["lane"], f)
                )
                outside_ok = False
    all_mig_files = sorted(
        p.name for p in mig_dir.glob("[0-9][0-9][0-9][0-9]_*.sql")
    )
    stray = [
        fname
        for fname in all_mig_files
        if int(fname[:4]) >= min_start and fname not in declared
    ]
    if stray:
        fail(
            "migration file(s) at or above reserved block start %04d are not inside any lane's "
            "reserved block: %s" % (min_start, ", ".join(stray))
        )
        outside_ok = False
    if outside_ok:
        ok("no migration number outside its lane's reserved block is claimed as reserved")

if rows:
    max_end = max(r["end"] for r in rows)
    m = re.search(r"next free number is\s*\x60?(\d{4})\x60?", text, re.I)
    if not m:
        fail("migrations/README.md does not state the next free number")
    else:
        nf = int(m.group(1))
        in_block = any(r["start"] <= nf <= r["end"] for r in rows)
        if nf != max_end + 1:
            fail(
                "README next free number %04d does not follow highest reserved block %04d"
                % (nf, max_end)
            )
        elif in_block:
            fail("next free number %04d lies inside a reserved block" % nf)
        else:
            ok(
                "next free number %04d follows the highest reserved number %04d"
                % (nf, max_end)
            )

for line in oks:
    print(line)
for line in fails:
    print(line)
sys.exit(1 if fails else 0)
PY
  )"
  status=$?
  if [ -n "$out" ]; then printf '%s\n' "$out"; fi
  return "$status"
}

run_ledger() {
  local id="$1" out status
  out="$(python3 "$ROOT/scripts/check-migration-ledger.py" --check 2>&1)"
  status=$?
  if [ -n "$out" ]; then printf '%s\n' "$out"; fi
  if [ "$status" -ne 0 ]; then
    echo "FAIL: $id check-migration-ledger.py --check exited $status"
    return 1
  fi
  case "$out" in
    *"274 migrations match the ledger"*)
      echo "ok: $id check-migration-ledger.py --check exits 0 with 274 migrations"
      ;;
    *)
      echo "FAIL: $id check-migration-ledger.py --check did not report 274 migrations"
      return 1
      ;;
  esac
  return 0
}

run_mres_1_1() {
  local root="$ROOT" status=0
  if [ -n "${MIGRATION_RESERVATION_ROOT:-}" ]; then
    root="$MIGRATION_RESERVATION_ROOT"
    check_tree "$root" MRES-1.1 || status=1
  else
    check_tree "$root" MRES-1.1 || status=1
    run_ledger MRES-1.1 || status=1
  fi
  return "$status"
}

write_migration_stubs() {
  local dir="$1"
  mkdir -p "$dir"
  : > "$dir/0267_tenant_service_endpoint_contract_drop.sql"
  : > "$dir/0268_dev_gate_set.sql"
}

run_mres_1_2() {
  local status=0 out rc
  local tmp="$TMPDIR_FIXTURE"

  # 1. The unmutated tree passes.
  if check_tree "$ROOT" MRES-1.2; then
    :
  else
    echo "FAIL: MRES-1.2 unmutated tree does not pass the harness"
    status=1
  fi

  # 2. Unmutated fixture control passes.
  mkdir -p "$tmp/control/migrations"
  write_migration_stubs "$tmp/control/migrations"
  cat > "$tmp/control/migrations/README.md" <<'EOF'
# Migrations

The latest migration is `0268_dev_gate_set.sql`; the next free number is `0269`.

### Reserved blocks

| Lane branch | Reserved block | Migration files |
|---|---|---|
| `lane/self-development` | `0267`–`0268` | `0267_tenant_service_endpoint_contract_drop.sql`, `0268_dev_gate_set.sql` |
EOF
  out="$(MIGRATION_RESERVATION_ROOT="$tmp/control" bash "$SCRIPT" MRES-1.1 2>&1)"
  rc=$?
  if [ "$rc" -eq 0 ]; then
    echo "ok: MRES-1.2 unmutated fixture control passes"
  else
    printf '%s\n' "$out"
    echo "FAIL: MRES-1.2 unmutated fixture control did not pass"
    status=1
  fi

  # 3. Mutation: two lanes reserve the same number -> must fail naming both and the number.
  mkdir -p "$tmp/collision/migrations"
  write_migration_stubs "$tmp/collision/migrations"
  cat > "$tmp/collision/migrations/README.md" <<'EOF'
# Migrations

The latest migration is `0268_dev_gate_set.sql`; the next free number is `0271`.

### Reserved blocks

| Lane branch | Reserved block | Migration files |
|---|---|---|
| `lane/self-development` | `0267`–`0268` | `0267_tenant_service_endpoint_contract_drop.sql`, `0268_dev_gate_set.sql` |
| `lane/alpha` | `0269`–`0270` | - |
| `lane/beta` | `0269`–`0270` | - |
EOF
  out="$(MIGRATION_RESERVATION_ROOT="$tmp/collision" bash "$SCRIPT" MRES-1.1 2>&1)"
  rc=$?
  if [ "$rc" -eq 0 ]; then
    echo "FAIL: MRES-1.2 planted duplicate reservation (lane/alpha, lane/beta, 0269) was not refused"
    status=1
  else
    local missing=""
    case "$out" in *"lane/alpha"*) ;; *) missing="$missing lane/alpha" ;; esac
    case "$out" in *"lane/beta"*) ;; *) missing="$missing lane/beta" ;; esac
    case "$out" in *"0269"*) ;; *) missing="$missing 0269" ;; esac
    case "$out" in *"reservation collision"*) ;; *) missing="$missing reservation-collision" ;; esac
    if [ -z "$missing" ]; then
      echo "ok: MRES-1.2 planted duplicate reservation fails naming lane/alpha, lane/beta and 0269"
    else
      printf '%s\n' "$out"
      echo "FAIL: MRES-1.2 duplicate reservation failure did not name:$missing"
      status=1
    fi
  fi

  # 4. Mutation: a migration file's number falls outside its lane's block -> must fail.
  mkdir -p "$tmp/outside/migrations"
  write_migration_stubs "$tmp/outside/migrations"
  : > "$tmp/outside/migrations/0271_out_of_block.sql"
  cat > "$tmp/outside/migrations/README.md" <<'EOF'
# Migrations

The latest migration is `0268_dev_gate_set.sql`; the next free number is `0271`.

### Reserved blocks

| Lane branch | Reserved block | Migration files |
|---|---|---|
| `lane/self-development` | `0267`–`0268` | `0267_tenant_service_endpoint_contract_drop.sql`, `0268_dev_gate_set.sql` |
| `lane/alpha` | `0269`–`0270` | `0271_out_of_block.sql` |
EOF
  out="$(MIGRATION_RESERVATION_ROOT="$tmp/outside" bash "$SCRIPT" MRES-1.1 2>&1)"
  rc=$?
  if [ "$rc" -eq 0 ]; then
    echo "FAIL: MRES-1.2 out-of-block migration file (lane/alpha, 0271) was not refused"
    status=1
  else
    local missing=""
    case "$out" in *"lane/alpha"*) ;; *) missing="$missing lane/alpha" ;; esac
    case "$out" in *"0271"*) ;; *) missing="$missing 0271" ;; esac
    case "$out" in *"falls outside"*) ;; *) missing="$missing falls-outside" ;; esac
    if [ -z "$missing" ]; then
      echo "ok: MRES-1.2 migration file outside its lane's block fails naming lane/alpha and 0271"
    else
      printf '%s\n' "$out"
      echo "FAIL: MRES-1.2 out-of-block failure did not name:$missing"
      status=1
    fi
  fi

  return "$status"
}

scenario="${1:-all}"
case "$scenario" in
  MRES-1.1|MRES-1.2|all) ;;
  *)
    echo "usage: bash scripts/ci/tests/migration_reservation.sh [MRES-1.1|MRES-1.2|all]" >&2
    exit 2
    ;;
esac

overall=0
if [ "$scenario" = "MRES-1.1" ] || [ "$scenario" = "all" ]; then
  run_mres_1_1 || overall=1
fi
if [ "$scenario" = "MRES-1.2" ] || [ "$scenario" = "all" ]; then
  TMPDIR_FIXTURE="$(mktemp -d "${TMPDIR:-/tmp}/mres.XXXXXX")" || {
    echo "FAIL: could not create fixture temp directory" >&2
    exit 1
  }
  run_mres_1_2 || overall=1
fi

if [ "$overall" -ne 0 ]; then
  echo "FAIL: migration_reservation ($scenario) failed"
  exit 1
fi
echo "ok: migration_reservation ($scenario) passed"
exit 0
