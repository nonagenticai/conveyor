-- 0002: backfill the conveyor dependency licence for tenants already holding the `agent` bundle.
--
-- The agent platform mints `App::Conveyor` (`agent/crates/agent-api/src/connectors/runtime.rs`)
-- against the tenant's ONE tenant-level conveyor licence. The onboarding ensure route creates that
-- licence (`plan_dependency` in `src/db/bundle_ensure.rs`): a dependency licence held by the service
-- subject `svc:<tenant-uuid>:conveyor` in realm `service`, on the app's `standard` plan, unbundled
-- (`is_dependency = true`, `bundle_id = NULL`). Tenants that predate the ensure flow never got it,
-- so their mint answers `422 licence_unavailable` (#1851, #1467 P1).
--
-- This is DATA ONLY: no DDL, no schema or action change. It is safe to re-run:
--
--   * the subject INSERT is guarded by `NOT EXISTS` and `ON CONFLICT (keycloak_sub) DO NOTHING`;
--   * the licence INSERT is guarded by the same predicate `plan_dependency` uses to answer
--     `exists` — any effectively-active TENANT-LEVEL licence for (tenant, conveyor) suppresses
--     the insert — and by a bare `ON CONFLICT DO NOTHING` so a concurrent ensure can never break
--     the migration;
--   * a tenant without the `agent` bundle appears in no CTE and is never touched;
--   * a database with no `conveyor` app or no non-revoked global `standard` plan inserts no
--     licence (the joins produce no rows); step 1's subject may still be created, a harmless
--     idempotent placeholder the ensure path reuses, so a fresh/DR database is a clean no-op for
--     licences until `seed-apps` runs.
--
-- `provisioned_by` names this migration (rather than the ensure route template) so an operator can
-- tell a backfilled row from a route-minted one.

-- 1. The deterministic service subject each backfilled licence is held by.
INSERT INTO subject (keycloak_sub, keycloak_realm, tenant_id)
SELECT format('svc:%s:conveyor', holders.tenant_id), 'service', holders.tenant_id
  FROM (
        SELECT DISTINCT tb.tenant_id
          FROM tenant_bundle tb
          JOIN bundle b ON b.id = tb.bundle_id
         WHERE b.key = 'agent'
       ) AS holders
  -- The writer attributes the subject after the insert (`attribute_subject_to_tenant`, guarded on
  -- a real, non-service tenant); the migration can state it in the same row with the same guard.
  JOIN tenants t ON t.id = holders.tenant_id AND t.kind <> 'service'
 WHERE NOT EXISTS (
        SELECT 1
          FROM subject s
         WHERE s.keycloak_sub = format('svc:%s:conveyor', holders.tenant_id)
       )
ON CONFLICT (keycloak_sub) DO NOTHING;

-- 2. The active, unbundled dependency licence on the app's global `standard` plan.
WITH conveyor AS (
    SELECT id
      FROM app
     WHERE key = 'conveyor'
       AND NOT revoked
),
standard_plan AS (
    SELECT p.id
      FROM plan p
      JOIN conveyor c ON c.id = p.app_id
     WHERE p.code = 'standard'
       AND p.region_id IS NULL
       AND NOT p.revoked
     ORDER BY p.created_at, p.id
     LIMIT 1
),
holders AS (
    SELECT DISTINCT tb.tenant_id
      FROM tenant_bundle tb
      JOIN bundle b ON b.id = tb.bundle_id
     WHERE b.key = 'agent'
)
INSERT INTO license (
    subject_id, app_id, plan_id, tenant_id, bundle_id, is_dependency,
    token_budget_override, quota_override, metadata, status, starts_at)
SELECT s.id,
       c.id,
       p.id,
       h.tenant_id,
       NULL,
       true,
       NULL,
       NULL,
       jsonb_build_object(
           'provisioned_by', 'migration 0002: backfill_agent_bundle_conveyor_licence',
           'dependency_of', 'agent'),
       'active',
       now()
  FROM holders h
  JOIN subject s ON s.keycloak_sub = format('svc:%s:conveyor', h.tenant_id)
 CROSS JOIN conveyor c
 CROSS JOIN standard_plan p
 WHERE NOT EXISTS (
        SELECT 1
          FROM license l
          JOIN subject ls ON ls.id = l.subject_id
         WHERE l.tenant_id = h.tenant_id
           AND l.app_id = c.id
           AND l.status = 'active'
           AND l.deleted_at IS NULL
           AND l.starts_at <= now()
           AND (l.expires_at IS NULL OR l.expires_at >= now())
           AND ls.keycloak_realm <> 'cp-tenant'
           AND (ls.keycloak_sub LIKE 'svc:%' OR ls.keycloak_realm = 'service')
       )
ON CONFLICT DO NOTHING;
