#!/usr/bin/env bash
# Static harness for #3441 — migration numbers are reserved per parallel lane.
#
# @verify=MRES-1.1 the reservation table is consistent (active blocks disjoint, merged-through grounded) and the ledger check passes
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

all_mig_files = sorted(p.name for p in mig_dir.glob("[0-9][0-9][0-9][0-9]_*.sql"))
max_file_num = max((int(f[:4]) for f in all_mig_files), default=0)

rows = parse_reserved(text) if text else []
if rows:
    ok("reservation table lists %d active lane block(s)" % len(rows))
else:
    ok("reservation table holds no active lane block")

merged = re.search(r"merged through\s*\x60?(\d{4})_([A-Za-z0-9_]+)\.sql\x60?", text, re.I)
merged_num = None
if not merged:
    fail("migrations/README.md does not state the merged-through migration")
else:
    merged_num = int(merged.group(1))
    merged_file = "%s_%s.sql" % (merged.group(1), merged.group(2))
    if merged_file not in all_mig_files:
        fail("merged-through migration %s does not exist in migrations/" % merged_file)
    else:
        ok("merged-through migration %s exists" % merged_file)

latest = re.search(r"latest migration is\s*\x60?(\d{4}_[A-Za-z0-9_]+\.sql)\x60?", text, re.I)
if not latest:
    fail("migrations/README.md does not state the latest migration")
else:
    latest_file = latest.group(1)
    if latest_file not in all_mig_files:
        fail("latest migration %s does not exist in migrations/" % latest_file)
    elif max_file_num and int(latest_file[:4]) != max_file_num:
        fail(
            "README latest migration %s is not the highest migration file (%04d)"
            % (latest_file, max_file_num)
        )
    else:
        ok("latest migration %s is the highest migration file" % latest_file)

for r in rows:
    if r["start"] > r["end"]:
        fail(
            "lane '%s' reserved block %04d-%04d is inverted"
            % (r["lane"], r["start"], r["end"])
        )
    if merged_num is not None and r["start"] <= merged_num:
        fail(
            "lane '%s' reserved block %04d-%04d is not above the merged-through migration %04d"
            % (r["lane"], r["start"], r["end"], merged_num)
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

declared = {}
outside_ok = True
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

if merged_num is not None:
    stray = [
        fname
        for fname in all_mig_files
        if int(fname[:4]) > merged_num and fname not in declared
    ]
    if stray:
        fail(
            "migration file(s) above the merged-through %04d are not inside any lane's "
            "reserved block: %s" % (merged_num, ", ".join(stray))
        )
        outside_ok = False
    elif outside_ok:
        ok("no migration above the merged-through %04d is outside a reserved block" % merged_num)

m = re.search(r"next free number is\s*\x60?(\d{4})\x60?", text, re.I)
if not m:
    fail("migrations/README.md does not state the next free number")
else:
    nf = int(m.group(1))
    highest = max([max_file_num] + [r["end"] for r in rows])
    if nf != highest + 1:
        fail(
            "README next free number %04d does not follow the highest migration or reserved "
            "block %04d" % (nf, highest)
        )
    elif any(r["start"] <= nf <= r["end"] for r in rows):
        fail("next free number %04d lies inside a reserved block" % nf)
    else:
        ok(
            "next free number %04d follows the highest migration or reserved block %04d"
            % (nf, highest)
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
    *"333 migrations match the ledger"*)
      echo "ok: $id check-migration-ledger.py --check exits 0 with 333 migrations"
      ;;
    *)
      echo "FAIL: $id check-migration-ledger.py --check did not report 333 migrations"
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

Merged through `0268_dev_gate_set.sql`. The latest migration is `0268_dev_gate_set.sql`;
the next free number is `0269`.

### Reserved blocks

| Lane branch | Reserved block | Migration files |
|---|---|---|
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

Merged through `0268_dev_gate_set.sql`. The latest migration is `0268_dev_gate_set.sql`;
the next free number is `0271`.

### Reserved blocks

| Lane branch | Reserved block | Migration files |
|---|---|---|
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

Merged through `0268_dev_gate_set.sql`. The latest migration is `0271_out_of_block.sql`;
the next free number is `0272`.

### Reserved blocks

| Lane branch | Reserved block | Migration files |
|---|---|---|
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
