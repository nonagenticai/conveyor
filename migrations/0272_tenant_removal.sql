-- 0272_tenant_removal.sql — narrow SECURITY DEFINER helpers for the signup removal lifecycle.
--
-- `scripts/grants-runtime.sql` deliberately REVOKEs DELETE on `tenant` and `app_user` from
-- `conveyor_runtime` (the isolation anchor and the identity memberships point at); the store
-- privileges test proves that contract. The signup removal lifecycle (PRV.P3.1-PRV.P3.2)
-- still has to delete a tenant's first user row and the tenant row when a removal is executed.
--
-- These two functions are the ONLY path: they are owned by `conveyor_migrate` (the schema
-- owner, which holds DELETE), run `SECURITY DEFINER`, take exactly one id, and are executable
-- by `conveyor_runtime` only. Neither table has RLS. A foreign-key blocker (e.g. another row
-- still naming the user) raises as usual, which the removal step records as failed.
--
-- Expand-only: two new functions and their EXECUTE grants; no existing read or write changes.

CREATE FUNCTION platform_delete_user(p_user uuid) RETURNS boolean
    LANGUAGE plpgsql
    SECURITY DEFINER
    SET search_path = pg_catalog, public
AS $$
DECLARE
    removed integer;
BEGIN
    DELETE FROM public.app_user WHERE id = p_user;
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
    DELETE FROM public.tenant WHERE id = p_tenant;
    GET DIAGNOSTICS removed = ROW_COUNT;
    RETURN removed > 0;
END;
$$;

REVOKE ALL ON FUNCTION platform_delete_user(uuid) FROM PUBLIC;
REVOKE ALL ON FUNCTION platform_delete_tenant(uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION platform_delete_user(uuid) TO conveyor_runtime;
GRANT EXECUTE ON FUNCTION platform_delete_tenant(uuid) TO conveyor_runtime;
