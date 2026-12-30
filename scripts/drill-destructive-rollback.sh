#!/usr/bin/env bash
# drill-destructive-rollback.sh — the database half of a rollback across a destructive migration.
#
#   bash scripts/drill-destructive-rollback.sh [--receipt <path>]
#
# STATUS 2026-12-30: written, NEVER EXECUTED. No result exists, and nothing may cite this file as
# evidence. It is the exact procedure for the exercise T6's closure review still owes.
#
# It runs in a throwaway PostgreSQL 19 container that publishes no port and is removed on exit.
# It takes no connection string, so it cannot reach another database. The schema is this
# repository's own migrations, and the destructive step is the real
# migrations/0284_drop_business_capability.sql (DROP TABLE, no CASCADE).
#
# A pass would show that a restore to the generation before a destructive migration brings back the
# dropped table, its row, the ledger and the runtime grants (`RollbackBoundary::SchemaRestore`, on
# data). It would NOT show conveyor's own applier (`development_projects.deploy` / `.rollback`)
# doing it with two release images: that is step 2 of docs/evidence/t6/README.md
# § "Destructive-migration exercise — still owed".
#
# Exit 0 = every step held. Exit 1 = a step failed. Exit 3 = no Docker daemon or image.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

IMAGE="${DRILL_PG_IMAGE:-postgres:19}"
DESTRUCTIVE=284
RECEIPT=""
while [ $# -gt 0 ]; do
  case "$1" in
    --receipt) RECEIPT="${2:?--receipt needs a path}"; shift 2 ;;
    *) echo "drill: unknown argument: $1" >&2; exit 2 ;;
  esac
done

docker info >/dev/null 2>&1 || { echo "drill: no Docker daemon" >&2; exit 3; }
docker image inspect "$IMAGE" >/dev/null 2>&1 || { echo "drill: image $IMAGE is not present locally" >&2; exit 3; }

NAME="t6-destructive-drill-$$-$RANDOM"
WORK="$(mktemp -d "${TMPDIR:-/tmp}/t6-drill.XXXXXX")"
cleanup() {
  docker rm -f -v "$NAME" >/dev/null 2>&1 || true
  rm -r "$WORK" 2>/dev/null || true
}
trap cleanup EXIT

ok() { echo "ok: $1"; }
die() { echo "FAIL: $1" >&2; exit 1; }

docker run -d --name "$NAME" --network none --shm-size=256m \
  -e POSTGRES_HOST_AUTH_METHOD=trust "$IMAGE" -c fsync=off >/dev/null
for _ in $(seq 1 120); do
  docker exec "$NAME" pg_isready -q -h 127.0.0.1 -U postgres 2>/dev/null && break
  sleep 1
done
docker exec "$NAME" pg_isready -q -h 127.0.0.1 -U postgres || die "PostgreSQL did not start"

DB=conveyor_drill
sql() { docker exec -i "$NAME" psql -X -q -v ON_ERROR_STOP=1 -h 127.0.0.1 -U "$1" -d "$2" -At; }
one() { printf '%s\n' "$2" | sql "$1" "$DB"; }
generation() { one postgres "SELECT max(version) FROM _sqlx_migrations WHERE success"; }

prepare_database() {
  printf 'CREATE DATABASE %s;\n' "$DB" | sql postgres postgres
}

# Apply migrations (<from>, <to>] as the owner role, one transaction each, with sqlx's ledger row.
migrate() {
  local from="$1" to="$2"
  python3 -I - "$from" "$to" > "$WORK/migrate.sql" <<'PY'
import hashlib, pathlib, re, sys
low, high = int(sys.argv[1]), int(sys.argv[2])
for path in sorted(pathlib.Path("migrations").glob("*.sql")):
    version = int(re.match(r"(\d+)_", path.name).group(1))
    if not low < version <= high:
        continue
    body = path.read_bytes()
    digest = hashlib.sha384(body).hexdigest()
    title = path.stem.split("_", 1)[1].replace("_", " ").replace("'", "''")
    print("BEGIN;")
    print(body.decode("utf-8"))
    print(
        "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time) "
        f"VALUES ({version}, '{title}', true, decode('{digest}', 'hex'), 0);"
    )
    print("COMMIT;")
PY
  sql conveyor_migrate "$DB" < "$WORK/migrate.sql" > "$WORK/migrate.log" 2>&1 \
    || { tail -5 "$WORK/migrate.log" >&2; die "migrations $from..$to did not apply"; }
  sql conveyor_migrate "$DB" < scripts/grants-runtime.sql >/dev/null 2>&1 \
    || die "the runtime grants did not re-apply"
}

# The row and the ledger, as one comparable digest.
fingerprint() {
  one postgres "SELECT md5(string_agg(line, E'\n' ORDER BY line)) FROM (
      SELECT 'row ' || b::text AS line FROM business_capability b
      UNION ALL SELECT 'ledger ' || version || ' ' || encode(checksum, 'hex') FROM _sqlx_migrations) s"
}

# ── 1. the release before the destructive migration, with data ───────────────────────────────
prepare_database
sql postgres "$DB" < scripts/db-roles.sql >/dev/null 2>&1 || die "the roles did not install"
one conveyor_migrate "CREATE TABLE _sqlx_migrations (
  version bigint PRIMARY KEY, description text NOT NULL,
  installed_on timestamptz NOT NULL DEFAULT now(), success boolean NOT NULL,
  checksum bytea NOT NULL, execution_time bigint NOT NULL)"
migrate 0 $((DESTRUCTIVE - 1))
before="$(generation)"
[ "$before" = "$((DESTRUCTIVE - 1))" ] || die "expected generation $((DESTRUCTIVE - 1)), got $before"
one postgres "
  INSERT INTO tenant (id, slug, name) VALUES ('00000000-0000-7000-8000-000000000001', 'drill', 'Drill');
  SELECT set_config('app.current_tenant', '00000000-0000-7000-8000-000000000001', false);
  INSERT INTO portfolio (id, tenant_id, key, name) VALUES
    ('00000000-0000-7000-8000-000000000002', '00000000-0000-7000-8000-000000000001', 'drill', 'Drill');
  INSERT INTO business_capability (tenant_id, portfolio_id, key, name) VALUES
    ('00000000-0000-7000-8000-000000000001', '00000000-0000-7000-8000-000000000002', 'kept', 'Only in the dropped table');" \
  >/dev/null || die "the drill data did not insert"
want="$(fingerprint)"
ok "generation $before holds one business_capability row"

# ── 2. the backup the rollback plan's restore_path names ─────────────────────────────────────
docker exec "$NAME" pg_dump -h 127.0.0.1 -U postgres -Fc -f /tmp/before.dump "$DB" || die "pg_dump failed"
ok "a backup was taken at generation $before"

# ── 3. the destructive deploy ────────────────────────────────────────────────────────────────
migrate $((DESTRUCTIVE - 1)) "$DESTRUCTIVE"
deployed="$(generation)"
[ "$deployed" = "$DESTRUCTIVE" ] || die "expected generation $DESTRUCTIVE, got $deployed"
[ "$(one postgres "SELECT to_regclass('business_capability') IS NULL")" = t ] || die "the table was not dropped"
ok "generation $deployed: the real 0284 dropped the table and its row"

# ── 4. an application-only rollback cannot serve: nothing brings the table back ──────────────
if one conveyor_runtime "SELECT count(*) FROM business_capability" >"$WORK/app.log" 2>&1; then
  die "a reader of the dropped table still succeeded; this drill would prove nothing"
fi
grep -q 'relation "business_capability" does not exist' "$WORK/app.log" \
  || { cat "$WORK/app.log" >&2; die "the reader failed for another reason"; }
[ "$(generation)" = "$DESTRUCTIVE" ] || die "the failed reader moved the schema"
ok "without a restore, a release that reads the table fails: relation does not exist"

# ── 5. the restore to the matching generation ────────────────────────────────────────────────
started="$(date +%s)"
printf 'DROP DATABASE %s WITH (FORCE);\n' "$DB" | sql postgres postgres
prepare_database
docker exec "$NAME" pg_restore -h 127.0.0.1 -U postgres --exit-on-error -d "$DB" /tmp/before.dump \
  || die "pg_restore failed"
seconds=$(( $(date +%s) - started ))
restored="$(generation)"
[ "$restored" = "$before" ] || die "restored to generation $restored, not $before"
got="$(fingerprint)"
[ "$got" = "$want" ] || die "the restored row or ledger differs from the backup"
seen="$(one conveyor_runtime "SELECT set_config('app.current_tenant', '00000000-0000-7000-8000-000000000001', false);
  SELECT name FROM business_capability" | tail -1)"
[ "$seen" = "Only in the dropped table" ] || die "the runtime role cannot read the restored row (got: $seen)"
ok "restored to generation $restored in ${seconds}s: row, ledger and the runtime role's grants are back"

# ── 6. the fixed release can go forward again ────────────────────────────────────────────────
migrate $((DESTRUCTIVE - 1)) "$DESTRUCTIVE"
again="$(generation)"
[ "$again" = "$DESTRUCTIVE" ] || die "the migration did not re-apply after the restore"
ok "the same migration applies again on the restored database"

if [ -n "$RECEIPT" ]; then
  python3 -I - "$RECEIPT" "$before" "$deployed" "$restored" "$again" "$seconds" "$want" "$got" \
    "$(git rev-parse HEAD)" "$(docker image inspect --format '{{.Id}}' "$IMAGE")" \
    "$(one postgres 'SHOW server_version')" <<'PY'
import datetime, hashlib, json, pathlib, sys
path, before, deployed, restored, again, seconds, want, got, sha, image, server = sys.argv[1:]
migration = pathlib.Path("migrations/0284_drop_business_capability.sql")
pathlib.Path(path).write_text(json.dumps({
    "schema": "conveyor-t6-destructive-restore-drill/v1",
    "executed_at": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
    "command": "bash scripts/drill-destructive-rollback.sh",
    "tree": sha,
    "script_sha256": hashlib.sha256(pathlib.Path("scripts/drill-destructive-rollback.sh").read_bytes()).hexdigest(),
    "environment": {"kind": "throwaway container, no network", "image_id": image, "server_version": server},
    "destructive_migration": {"path": str(migration), "sha384": hashlib.sha384(migration.read_bytes()).hexdigest()},
    "generation": {"before": int(before), "deployed": int(deployed), "restored": int(restored), "reapplied": int(again)},
    "fingerprint": {"backup": want, "restored": got},
    "restore_seconds": int(seconds),
    "not_exercised": [
        "conveyor's own applier (development_projects.deploy, .live_verify, .rollback)",
        "two release images on either side of the migration",
        "the live cluster and the live database",
    ],
}, indent=2) + "\n", encoding="utf-8")
print(f"receipt: {path}")
PY
fi
echo "destructive-rollback drill: OK"
