-- 0250_tenant_removal.sql — narrow SECURITY DEFINER helpers for the signup removal lifecycle
-- (renumbered from 0242 at the 2026-12-23 merge over main's 0239-0246 set).
--
-- `scripts/grants-runtime.sql` deliberately REVOKEs DELETE on `tenant` and `app_user` from
-- `conveyor_runtime` (the isolation anchor and the identity memberships point at); the store
-- privileges test proves that contract. The signup removal lifecycle (PRV.P3.1-PRV.P3.2)
-- still has to delete a tenant's first user row and the tenant row when a removal is executed.
--
-- These two functions are the ONLY path: they are owned by `conveyor_migrate` (the schema
-- owner, which holds DELETE), run `SECURITY DEFINER` with a pinned search path, take exactly
-- one id, and are executable by `conveyor_runtime` only. The EXECUTE grant is narrowed by the
-- WHERE clauses: a row is deleted only when a signup approval currently records an in-flight
-- removal for it (`removal.kind = 'removal'` and state pending/failed/blocked) — the runtime
-- cannot use these helpers to delete an arbitrary tenant or user outside that lifecycle.
-- A foreign-key blocker (e.g. another row still naming the user) raises as usual, which the
-- removal step records as failed.
--
-- Expand-only: two new functions and their EXECUTE grants; no existing read or write changes,
-- and no direct DELETE grant is added to `conveyor_runtime`.

CREATE FUNCTION platform_delete_user(p_user uuid) RETURNS boolean
    LANGUAGE plpgsql
    SECURITY DEFINER
    SET search_path = pg_catalog, public
AS $$
DECLARE
    removed integer;
BEGIN
    DELETE FROM public.app_user u
     WHERE u.id = p_user
       AND EXISTS (
           SELECT 1
             FROM public.signup_approvals s
            WHERE lower(s.email) = lower(u.email)
              AND s.removal IS NOT NULL
              AND s.removal->>'kind' = 'removal'
              AND s.removal->>'state' IN ('pending', 'failed', 'blocked')
       );
    GET DIAGNOSTICS removed = ROW_COUNT;
    RETURN removed > 0;
END;
$$;

CREATE FUNCTION platform_delete_tenant(p_tenant uuid) RETURNS boolean
    LANGUAGE plpgsql
    SECURITY DEFINER
    SET search_path = pg_catalog, public
AS $$
DECLARE
    removed integer;
BEGIN
    DELETE FROM public.tenant t
     WHERE t.id = p_tenant
       AND EXISTS (
           SELECT 1
             FROM public.signup_approvals s
            WHERE s.tenant_id = p_tenant
              AND s.removal IS NOT NULL
              AND s.removal->>'kind' = 'removal'
              AND s.removal->>'state' IN ('pending', 'failed', 'blocked')
       );
    GET DIAGNOSTICS removed = ROW_COUNT;
    RETURN removed > 0;
END;
$$;

ALTER FUNCTION platform_delete_user(uuid) OWNER TO conveyor_migrate;
ALTER FUNCTION platform_delete_tenant(uuid) OWNER TO conveyor_migrate;
REVOKE ALL ON FUNCTION platform_delete_user(uuid) FROM PUBLIC;
REVOKE ALL ON FUNCTION platform_delete_tenant(uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION platform_delete_user(uuid) TO conveyor_runtime;
GRANT EXECUTE ON FUNCTION platform_delete_tenant(uuid) TO conveyor_runtime;
