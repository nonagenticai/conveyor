#!/usr/bin/env bash
# T7 WP1 (conveyor#4126, wp:87cca2a4) — one service = one database = one database user (CON-07).
#
# @verify=t7-wp1.1 — after scripts/db-roles.sql another service's user cannot connect to the conveyor database, and conveyor's own two roles still can
#
# Scenario t7-wp1.2 is proved by running the family, in crates/actions/tests/ops.rs:
#   the_operations_family_opens_no_connection_of_its_own
# Two supporting text guards live here, are offline and prove no behaviour:
#   t7-wp1.1-text — ci-public.yml's checks-doc job, which owns a Postgres 19 image, runs t7-wp1.1
#   t7-wp1.2-text — the Operations source opens no connection and depends on no database driver
#
# t7-wp1.1 is NOT offline: it runs against a real, throwaway Postgres 19 container (no published
# port, removed on exit) and pulls the image when it is missing. Without Docker it FAILS: a check
# that did not run is not a pass. TEST_PG_IMAGE overrides the image. Nothing here compiles.
#
# Usage: bash scripts/ci/tests/t7_db_ownership.sh [t7-wp1.1|t7-wp1.1-text|t7-wp1.2-text]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

die() { echo "FAIL: $*"; exit 1; }

wp11() {
  local image="${TEST_PG_IMAGE:-}" i out db=conveyor_t7 other=other_service
  docker info >/dev/null 2>&1 || die "t7-wp1.1 needs a running Docker for a throwaway Postgres 19"
  if [ -z "$image" ]; then
    image=postgres:19
    docker image inspect "$image" >/dev/null 2>&1 || image=mirror.gcr.io/library/postgres:19
  fi
  # A transient registry error must not read as a failed scenario; a lasting one still fails.
  docker image inspect "$image" >/dev/null 2>&1 || bash scripts/ci/docker-pull-retry.sh "$image" \
    || die "t7-wp1.1 cannot pull $image"
  container="t7-db-ownership-$$-$RANDOM"
  trap 'docker rm -f -v "$container" >/dev/null 2>&1 || true' EXIT
  docker run -d --rm --name "$container" --tmpfs /var/lib/postgresql \
    -e POSTGRES_PASSWORD=postgres "$image" >/dev/null || die "t7-wp1.1 cannot start $image"
  # -h 127.0.0.1: the image's init server listens on the socket only, so TCP means "really up".
  as() { docker exec -i "$container" psql -X -q -At -v ON_ERROR_STOP=1 -h 127.0.0.1 -U "$1" -d "$2" "${@:3}" 2>&1; }
  for i in $(seq 1 60); do
    if as postgres postgres -c 'SELECT 1' >/dev/null </dev/null; then break; fi
    [ "$i" -lt 60 ] || die "t7-wp1.1 Postgres never became ready"
    sleep 1
  done

  as postgres postgres -c "CREATE DATABASE $db" >/dev/null
  as postgres postgres -c "CREATE ROLE $other LOGIN PASSWORD 'other_service_dev'" >/dev/null
  # Control: PostgreSQL lets PUBLIC connect to a new database, so the refusal below is the script's.
  out="$(as "$other" "$db" -c 'SELECT current_user')" || die "t7-wp1.1 control: $other was refused before the script ran: $out"

  # Twice: setting up a development or test database again must stay idempotent. Never run the
  # script on production: it resets both role passwords to the public development values. A
  # production database that needs this refusal gets the one REVOKE CONNECT statement, nothing else.
  out="$(as postgres "$db" < scripts/db-roles.sql)" || die "t7-wp1.1 db-roles.sql failed: $out"
  out="$(as postgres "$db" < scripts/db-roles.sql)" || die "t7-wp1.1 db-roles.sql failed on a second run: $out"

  if out="$(as "$other" "$db" -c 'SELECT current_user')"; then
    die "t7-wp1.1 another service's user connected to conveyor's database as $out"
  fi
  case "$out" in
    *"permission denied for database"*) ;;
    *) die "t7-wp1.1 $other was refused for another reason: $out" ;;
  esac
  for i in conveyor_migrate conveyor_runtime; do
    out="$(as "$i" "$db" -c 'SELECT current_user')" || die "t7-wp1.1 $i cannot connect to its own database: $out"
    [ "$out" = "$i" ] || die "t7-wp1.1 expected $i, got $out"
  done
  # Exactly the superuser and conveyor's two roles may connect.
  out="$(as postgres "$db" -c "SELECT string_agg(rolname, ',' ORDER BY rolname) FROM pg_roles
          WHERE rolcanlogin AND has_database_privilege(rolname, current_database(), 'CONNECT')")"
  [ "$out" = "conveyor_migrate,conveyor_runtime,postgres" ] || die "t7-wp1.1 roles that can connect: $out"
  echo "ok: t7-wp1.1 another service's user is refused; conveyor_migrate and conveyor_runtime connect"
}

wp11_text() {
  python3 -I - <<'PY'
import re
from pathlib import Path

STEP = "        run: bash scripts/ci/tests/t7_db_ownership.sh t7-wp1.1\n"
ROLLUP = Path("scripts/ci/tests/t7_work_packages.sh")
OFFLINE = re.compile(r"^bash scripts/ci/tests/t7_db_ownership\.sh(?! t7-wp1\.[12]-text\b)", re.M)


def errors(workflow, rollup):
    job = re.search(r"^  checks-doc:\n(.*?)(?=^  [a-z][a-z-]*:\n)", workflow, re.M | re.S)
    found = []
    if job is None or job.group(1).count(STEP) != 1:
        found.append("the checks-doc job does not run t7-wp1.1 exactly once")
    if OFFLINE.search(rollup):
        found.append(f"{ROLLUP} runs the container check in the container-free checks-fast job")
    return found


workflow = Path(".github/workflows/ci-public.yml").read_text(encoding="utf-8")
rollup = ROLLUP.read_text(encoding="utf-8")
if len(errors(workflow.replace(STEP, ""), rollup)) != 1:
    raise SystemExit("FAIL: t7-wp1.1-text control: a removed CI step was not caught")
for call in ("", " t7-wp1.1"):
    if len(errors(workflow, f"{rollup}bash scripts/ci/tests/t7_db_ownership.sh{call} || fail=1\n")) != 1:
        raise SystemExit("FAIL: t7-wp1.1-text control: a container check in the roll-up was not caught")
found = errors(workflow, rollup)
for e in found:
    print(f"FAIL: t7-wp1.1-text {e}")
if found:
    raise SystemExit(1)
print("ok: t7-wp1.1-text checks-doc runs t7-wp1.1; the offline roll-up starts no container")
PY
}

wp12() {
  python3 -I - <<'PY'
import re
import tomllib
from pathlib import Path

ROOTS = ("crates/actions/src/ops", "crates/ops/src", "crates/host/src")
CLIENTS = ("crates/ops/Cargo.toml", "crates/host/Cargo.toml")
OPENS = re.compile(
    r"\bPgPool(?:Options)?\b|\bPgConnectOptions\b|\bPgListener\b|PgConnection::connect"
    r"|\bAnyPool\b|\bSqlitePool\b|postgres(?:ql)?://|\bDATABASE_[A-Z_]*URL\b"
)
DRIVERS = {"sqlx", "tokio-postgres", "postgres", "diesel", "sea-orm", "rusqlite", "conveyor-store"}


def scan(sources):
    return [f"{p}:{n}: {l.strip()}" for p, t in sources.items()
            for n, l in enumerate(t.splitlines(), 1)
            if not l.lstrip().startswith("//") and OPENS.search(l)]


def drivers(manifests):
    return [f"{p} depends on {d}" for p, t in manifests.items()
            for d in sorted(DRIVERS & tomllib.loads(t).get("dependencies", {}).keys())]


sources = {str(p): p.read_text(encoding="utf-8") for r in ROOTS for p in sorted(Path(r).rglob("*.rs"))}
manifests = {p: Path(p).read_text(encoding="utf-8") for p in CLIENTS}
if any(not any(p.startswith(r) for p in sources) for r in ROOTS):
    raise SystemExit("FAIL: t7-wp1.2-text an Operations source root is empty")
if not scan({"x.rs": 'let pool = PgPool::connect("postgres://other/db").await?;'}):
    raise SystemExit("FAIL: t7-wp1.2-text control: a second connection was not detected")
if not drivers({"x": '[dependencies]\nsqlx = "0.8"\n'}):
    raise SystemExit("FAIL: t7-wp1.2-text control: a database driver was not detected")
errors = scan(sources) + drivers(manifests)
for e in errors:
    print(f"FAIL: t7-wp1.2-text {e}")
if errors:
    raise SystemExit(1)
print(f"ok: t7-wp1.2-text {len(sources)} Operations source files open no database connection")
PY
}

case "${1:-all}" in
  all) wp11_text; wp12; wp11 ;;
  t7-wp1.1) wp11 ;;
  t7-wp1.1-text) wp11_text ;;
  t7-wp1.2-text) wp12 ;;
  *) echo "t7_db_ownership: unknown scenario: $1" >&2; exit 2 ;;
esac
