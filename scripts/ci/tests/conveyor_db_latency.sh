#!/usr/bin/env bash
# conveyor#4504 — bound the record_page write path, fan out the readiness tenant sweep, and
# stop the record endpoint from reloading an unchanged 21 MB snapshot.
#
# Offline contract harness for the four @verify scenarios of issue #4504:
#   DB.LAT.1 — insert_pages_tx is ONE set-based INSERT/UNNEST statement, no per-page loop
#   DB.LAT.2 — prune_snapshots_tx deletes record_page rows for pruned snapshot versions
#   DB.LAT.3 — action_surface checks the active tenants concurrently under one SWEEP_TIMEOUT
#   DB.LAT.4 — snapshot_from_db checks the snapshot version before selecting the json column
#
# The on-database behaviour is covered by the Rust tests named in each check; this harness proves
# the code contract those tests exercise at HEAD. Usage:
#   bash scripts/ci/tests/conveyor_db_latency.sh [DB.LAT.1 DB.LAT.2 DB.LAT.3 DB.LAT.4]
set -uo pipefail
cd "$(git rev-parse --show-toplevel)" || exit 1

ids=("$@")
if [ "${#ids[@]}" -eq 0 ]; then
  ids=(DB.LAT.1 DB.LAT.2 DB.LAT.3 DB.LAT.4)
fi
for id in "${ids[@]}"; do
  case "$id" in
    DB.LAT.1|DB.LAT.2|DB.LAT.3|DB.LAT.4) ;;
    *) echo "usage: $0 [DB.LAT.1 DB.LAT.2 DB.LAT.3 DB.LAT.4]" >&2; exit 2 ;;
  esac
done

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
want() {
  case " ${ids[*]} " in *" $1 "*) return 0 ;; *) return 1 ;; esac
}

if want DB.LAT.1; then
  if out="$(python3 -I - <<'PY' 2>&1
import pathlib

src = pathlib.Path("crates/store/src/record.rs").read_text(errors="replace")
tests = pathlib.Path("crates/store/tests/record_snapshot.rs").read_text(errors="replace")
all_rs = pathlib.Path("crates/store/tests/all.rs").read_text(errors="replace")
start = src.find("pub async fn insert_pages_tx")
end = src.find("pub async fn page_at_latest_snapshot", start)
body = src[start:end] if start != -1 and end != -1 else ""
problems = []
if not body:
    problems.append("insert_pages_tx not found in crates/store/src/record.rs")
else:
    if "UNNEST(" not in body:
        problems.append("insert_pages_tx does not use a set-based UNNEST statement")
    if "INSERT INTO record_page" not in body:
        problems.append("insert_pages_tx does not insert into record_page")
    if "ON CONFLICT (tenant_id, version, path) DO NOTHING" not in body:
        problems.append("insert_pages_tx lost the on-conflict duplicate-key semantics")
    if "for page in pages" in body or "for page in &pages" in body:
        problems.append("insert_pages_tx still loops over pages")
    if body.count("sqlx::query(") != 1:
        problems.append(f"insert_pages_tx issues {body.count('sqlx::query(')} queries, expected one set-based statement")
if "async fn pages_of_one_version_are_written_set_based_with_on_conflict_semantics" not in tests:
    problems.append("record_snapshot test for set-based page insert is missing")
if "mod record_snapshot;" not in all_rs:
    problems.append("crates/store/tests/all.rs does not register record_snapshot")
print("; ".join(problems))
raise SystemExit(1 if problems else 0)
PY
)"; then
    ok DB.LAT.1
  else
    bad "DB.LAT.1: $out"
  fi
fi

if want DB.LAT.2; then
  if out="$(python3 -I - <<'PY' 2>&1
import pathlib

src = pathlib.Path("crates/store/src/record.rs").read_text(errors="replace")
tests = pathlib.Path("crates/store/tests/record_snapshot.rs").read_text(errors="replace")
start = src.find("pub async fn prune_snapshots_tx")
end = src.find("pub mod record_page", start)
body = src[start:end] if start != -1 and end != -1 else ""
problems = []
if not body:
    problems.append("prune_snapshots_tx not found in crates/store/src/record.rs")
else:
    if "DELETE FROM record_page" not in body:
        problems.append("prune_snapshots_tx does not delete record_page rows")
    if body.count("ORDER BY version DESC, id DESC LIMIT 2") < 2:
        problems.append("prune_snapshots_tx does not retain the newest two versions for both tables")
    if "DELETE FROM record_snapshot" not in body:
        problems.append("prune_snapshots_tx does not delete record_snapshot rows")
if "async fn prune_removes_pages_of_pruned_versions_and_keeps_retained" not in tests:
    problems.append("record_snapshot test for pruned record_page rows is missing")
print("; ".join(problems))
raise SystemExit(1 if problems else 0)
PY
)"; then
    ok DB.LAT.2
  else
    bad "DB.LAT.2: $out"
  fi
fi

if want DB.LAT.3; then
  if out="$(python3 -I - <<'PY' 2>&1
import pathlib

src = pathlib.Path("crates/api/src/routes/health.rs").read_text(errors="replace")
tests = pathlib.Path("crates/api/tests/health_ready.rs").read_text(errors="replace")
start = src.find("const SWEEP_FANOUT")
end = src.find("/// One active tenant's action surface", start)
body = src[start:end] if start != -1 and end != -1 else ""
problems = []
if not body:
    problems.append("concurrent action_surface implementation not found in health.rs")
else:
    if "tokio::task::JoinSet" not in body:
        problems.append("action_surface does not fan out with a JoinSet")
    if "SWEEP_FANOUT" not in body:
        problems.append("action_surface fan-out is not bounded")
    if "sweep_one_tenant" not in body:
        problems.append("action_surface has no per-tenant concurrent check")
    if "for tenant in tenants" in body:
        problems.append("action_surface still walks tenants serially")
if "SWEEP_TIMEOUT, action_surface(&pool)" not in src:
    problems.append("the off-path sweep is not bounded by SWEEP_TIMEOUT")
if "SWEEP_TIMEOUT, action_surface(&state.pool)" not in src:
    problems.append("the inline sweep is not bounded by SWEEP_TIMEOUT")
for needle in (
    "async fn the_tenant_sweep_finishes_inside_the_deadline_under_serial_exceeding_latency",
    "async fn a_failing_tenant_still_fails_the_concurrent_sweep",
):
    if needle not in tests:
        problems.append(f"health_ready test missing: {needle}")
print("; ".join(problems))
raise SystemExit(1 if problems else 0)
PY
)"; then
    ok DB.LAT.3
  else
    bad "DB.LAT.3: $out"
  fi
fi

if want DB.LAT.4; then
  if out="$(python3 -I - <<'PY' 2>&1
import pathlib

store = pathlib.Path("crates/store/src/record.rs").read_text(errors="replace")
api = pathlib.Path("crates/api/src/record.rs").read_text(errors="replace")
tests = pathlib.Path("crates/api/tests/record_cache.rs").read_text(errors="replace")
all_rs = pathlib.Path("crates/api/tests/all.rs").read_text(errors="replace")
problems = []
mstart = store.find("pub async fn latest_snapshot_meta")
mend = store.find("/// Write a snapshot at `version`", mstart)
meta_body = store[mstart:mend] if mstart != -1 and mend != -1 else ""
if not meta_body:
    problems.append("latest_snapshot_meta not found in crates/store/src/record.rs")
else:
    if "ORDER BY version DESC, id DESC LIMIT 1" not in meta_body:
        problems.append("latest_snapshot_meta does not select the newest snapshot")
    if "json" in meta_body.split("SELECT", 1)[-1].split("FROM", 1)[0]:
        problems.append("latest_snapshot_meta selects the json column")
sstart = api.find("async fn snapshot_from_db")
send = api.find("async fn fetch_live", sstart)
snap = api[sstart:send] if sstart != -1 and send != -1 else ""
if not snap:
    problems.append("snapshot_from_db not found in crates/api/src/record.rs")
else:
    cheap = snap.find("latest_snapshot_meta")
    full = snap.find("store::record::latest_snapshot(")
    if cheap == -1:
        problems.append("snapshot_from_db does not run the cheap version check")
    if full == -1:
        problems.append("snapshot_from_db does not read the full snapshot")
    if cheap != -1 and full != -1 and cheap > full:
        problems.append("snapshot_from_db reads the json before the cheap version check")
    if "previous.snapshot_id == Some(meta.id)" not in snap:
        problems.append("snapshot_from_db does not compare the cached snapshot id")
    if "note_snapshot_json_read" not in snap:
        problems.append("snapshot_from_db does not count the full json select")
for needle in (
    "async fn an_unchanged_record_version_reuses_the_cached_snapshot_without_loading_json",
    "async fn a_changed_record_version_reads_the_new_snapshot",
):
    if needle not in tests:
        problems.append(f"record_cache test missing: {needle}")
if "304" not in tests:
    problems.append("record_cache test does not assert the cached 304")
if "mod record_cache;" not in all_rs:
    problems.append("crates/api/tests/all.rs does not register record_cache")
print("; ".join(problems))
raise SystemExit(1 if problems else 0)
PY
)"; then
    ok DB.LAT.4
  else
    bad "DB.LAT.4: $out"
  fi
fi

if [ "$fail" -ne 0 ]; then
  echo "conveyor_db_latency: failures above"
  exit 1
fi
echo "conveyor_db_latency: all cases passed"
