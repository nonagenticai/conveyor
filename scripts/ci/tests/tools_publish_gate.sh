#!/usr/bin/env bash
# conveyor#1811 — the publication gate's policy row follows the action to tools.publish.
#
# @verify=PUB.2 — the carrier on a disposable PostgreSQL 19, run as a NOBYPASSRLS table owner:
#   the FORCE window is required (without it the owner sees no cross-tenant row), a tenant's old
#   `tool_authoring.publish` row moves to `tools.publish`, a tenant holding both keys keeps the
#   new row and loses the inert old one, and ENABLE/FORCE RLS are restored.
#
# Usage: bash scripts/ci/tests/tools_publish_gate.sh
#   SKIP (named) when Docker is unavailable; CI's runner and m4 both have it.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

if ! docker info >/dev/null 2>&1; then
  echo "SKIP tools_publish_gate: Docker is unavailable, so the carrier cannot be proven here"
  exit 0
fi

name="pg1811-gate-proof-$$"
port="$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1]); s.close()')"
pass="proof1811"
docker rm -f "$name" >/dev/null 2>&1 || true
trap 'docker rm -f "$name" >/dev/null 2>&1 || true' EXIT

bash scripts/ci/docker-pull-retry.sh mirror.gcr.io/library/postgres:19 >/dev/null
docker run -d --rm --name "$name" -e POSTGRES_PASSWORD="$pass" -p "$port:5432" mirror.gcr.io/library/postgres:19 >/dev/null
# Wait for the FINAL server (TCP); the init-phase temporary server listens on the socket only.
ready=no
for _ in $(seq 1 100); do
  if docker exec -e PGPASSWORD="$pass" "$name" \
      psql -h 127.0.0.1 -U postgres -d postgres -c 'select 1' >/dev/null 2>&1; then
    ready=yes
    break
  fi
  sleep 0.3
done
[ "$ready" = yes ] || { echo "FAIL: the disposable server never became ready" >&2; exit 1; }

q() { docker exec -i -e PGPASSWORD="$pass" "$name" psql -h 127.0.0.1 -U postgres -d postgres -Atq "$@"; }

q <<'SQL'
CREATE FUNCTION app_current_tenant() RETURNS uuid LANGUAGE sql STABLE
  AS $$ SELECT NULLIF(current_setting('app.current_tenant', true), '')::uuid $$;
CREATE ROLE conveyor_migrate LOGIN PASSWORD 'proof1811' NOSUPERUSER NOBYPASSRLS;
CREATE TABLE tenant (id uuid PRIMARY KEY);
CREATE TABLE approval_policy (
    tenant_id uuid NOT NULL DEFAULT app_current_tenant() REFERENCES tenant(id),
    action text NOT NULL,
    approval text NOT NULL DEFAULT 'required',
    self_approval text NOT NULL DEFAULT 'forbidden',
    PRIMARY KEY (tenant_id, action)
);
ALTER TABLE approval_policy OWNER TO conveyor_migrate;
GRANT SELECT ON tenant TO conveyor_migrate;
ALTER TABLE approval_policy ENABLE ROW LEVEL SECURITY;
ALTER TABLE approval_policy FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON approval_policy FOR ALL
  USING (tenant_id = app_current_tenant()) WITH CHECK (tenant_id = app_current_tenant());
INSERT INTO tenant VALUES ('11111111-1111-4111-8111-111111111111'),
                         ('22222222-2222-4222-8222-222222222222');
INSERT INTO approval_policy (tenant_id, action) VALUES
  ('11111111-1111-4111-8111-111111111111', 'tool_authoring.publish'),
  ('22222222-2222-4222-8222-222222222222', 'tool_authoring.publish'),
  ('22222222-2222-4222-8222-222222222222', 'tools.publish');
SQL

m() { docker exec -i -e PGPASSWORD="$pass" "$name" psql -h 127.0.0.1 -U conveyor_migrate -d postgres -Atq "$@"; }
seen=$(m -c 'SELECT count(*) FROM approval_policy')
[ "$seen" = 0 ] || { echo "FAIL: the NOBYPASSRLS owner saw $seen rows with FORCE on" >&2; exit 1; }
echo "pass: FORCE on and no GUC leaves the owner 0 rows (the window is required)"

docker exec -i -e PGPASSWORD="$pass" "$name" psql -h 127.0.0.1 -U conveyor_migrate -d postgres -q \
  < migrations/0166_tools_publish_gate.sql

rows=$(q -c "SELECT tenant_id::text || ' ' || action FROM approval_policy ORDER BY tenant_id, action")
expected='11111111-1111-4111-8111-111111111111 tools.publish
22222222-2222-4222-8222-222222222222 tools.publish'
[ "$rows" = "$expected" ] || {
  echo "FAIL: the carrier produced:" >&2; printf '%s\n' "$rows" >&2; exit 1
}
old=$(q -c "SELECT count(*) FROM approval_policy WHERE action = 'tool_authoring.publish'")
[ "$old" = 0 ] || { echo "FAIL: $old old-key rows remain" >&2; exit 1; }
force=$(q -c "SELECT relrowsecurity::text || ' ' || relforcerowsecurity::text FROM pg_class WHERE relname = 'approval_policy'")
[ "$force" = "true true" ] || { echo "FAIL: RLS is not restored ($force)" >&2; exit 1; }
echo "pass: tenant A moved, tenant B keeps the new key, no old row remains, FORCE restored (PUB.2)"
