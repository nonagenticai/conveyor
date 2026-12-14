-- 0182_project_dependency_backfill.sql — conveyor#2604: the typed `project_dependency` table is
-- the one dependency authority every project-start path reads; legacy `meta.depends_on` is
-- converted to `blocks` edges.
--
-- A project whose `meta.depends_on` names another project depends on it, so the named project
-- blocks the declaring one: `from_project = dependency`, `to_project = declarer`,
-- `kind = 'blocks'`. Both the historical bare-key string and the typed `{"to": ...}` object are
-- read. The backfill runs per tenant under FORCE RLS (the 0181 pattern, because the migrate role
-- is NOSUPERUSER NOBYPASSRLS); the unique edge key makes it idempotent.

DO $$
DECLARE
    t uuid;
BEGIN
    FOR t IN SELECT id FROM tenant ORDER BY id LOOP
        PERFORM set_config('app.current_tenant', t::text, true);
        INSERT INTO project_dependency
            (tenant_id, programme_id, from_project, to_project, kind, meta)
        SELECT p.tenant_id, p.programme_id, blocker.id, p.id, 'blocks',
               jsonb_build_object('source', 'meta.depends_on')
          FROM project p
          JOIN LATERAL jsonb_array_elements(
                 CASE
                   WHEN jsonb_typeof(p.meta->'depends_on') = 'array'
                     THEN p.meta->'depends_on'
                   ELSE '[]'::jsonb
                 END
               ) AS item(value) ON true
          JOIN project blocker
            ON blocker.tenant_id = p.tenant_id
           AND blocker.key = CASE
                 WHEN jsonb_typeof(item.value) = 'string'
                   THEN btrim(item.value #>> '{}')
                 WHEN jsonb_typeof(item.value) = 'object'
                   THEN btrim(coalesce(item.value->>'to', item.value->>'project', ''))
                 ELSE ''
               END
         WHERE p.tenant_id = t
           AND blocker.id <> p.id
        ON CONFLICT (tenant_id, from_project, to_project, kind) DO NOTHING;
    END LOOP;
END
$$;
