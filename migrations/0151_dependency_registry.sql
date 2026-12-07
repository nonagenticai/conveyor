-- 0151_dependency_registry.sql — the estate dependencies the operations reads probe (#1444 P2).
--
-- SPEC_V2 §10 (the operations destination) and D78 (the two-tier operations-monitoring
-- decision). One row is one deployed dependency — Postgres, MinIO, Keycloak, the registry,
-- inference, the configured external endpoints. `ops.dependency_health` probes each enabled row
-- and reports its health; `ops.stack` includes the same rows beside the app and the pods. A down
-- dependency is a row with a reason, never a failed read.
--
-- It is a PLATFORM fact, not tenant data: the estate's dependencies are the estate's, the probe
-- destination comes from the row and never from a caller. No `tenant_id` and no RLS — the
-- `platform_admin` (0028) and `commercial_price` (0045) precedent.
--
-- ⛔ NO SEEDED ROWS. This repository is public: an estate address or an estate-internal DNS name
-- in a migration trips `scripts/ci/no-private-refs.sh`, and a dependency row is deployment data,
-- not schema — the `host_registry` (0048) rule. A deployment inserts its rows; a dependency with
-- no row simply does not appear in the read.
--
-- The probe uses the endpoints' existing unauthenticated health surfaces (`http` GET, or a `tcp`
-- connect); no credential is stored here or sent by the read (#1444 open question 3). The
-- two-tier redaction is the handler's, not the table's: a `platform_admin` sees the rows, every
-- other caller sees an up/down/total summary.
CREATE TABLE dependency_registry (
    -- The read's `key` — a stable name an operator recognises ("postgres", "registry").
    name        text PRIMARY KEY CHECK (name ~ '^[a-z0-9][a-z0-9.-]{0,62}$'),
    -- How the probe reaches it: an HTTP health surface, or a TCP connect.
    kind        text NOT NULL CHECK (kind IN ('http', 'tcp')),
    -- An address, never a secret: `host:port` for `tcp`; a base URL for `http`.
    endpoint    text NOT NULL CHECK (endpoint <> '' AND endpoint !~ '[[:space:]]'),
    -- The health path for an `http` row (e.g. `/health`); absent means probe `endpoint` itself.
    health_path text CHECK (health_path IS NULL OR health_path ~ '^/'),
    -- Operator documentation, never a dispatch.
    role        text NOT NULL DEFAULT '',
    -- A disabled row is invisible to the read; it is how a dependency is retired without a delete.
    enabled     boolean NOT NULL DEFAULT true,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    CHECK (kind = 'http' OR health_path IS NULL)
);

COMMENT ON TABLE dependency_registry IS
    'The estate dependencies the operations reads probe (§10, D78). Platform fact: no tenant_id, no RLS, no seeded rows.';
COMMENT ON COLUMN dependency_registry.endpoint IS
    'Probe destination from the row, never from a caller. Deployment data; carries no credential.';
