-- 0282_phase_b_business_artifact_types.sql — conveyor#3111 (WP-14, BA1.3): the three missing
-- Phase B Business-layer `artifact_type` rows (P-BA-08, owner-decided 2026-12-19).
--
-- The artefact standard carries only `business_capability_map` for the Phase B Business layer.
-- The four remaining Business-layer views bind to the three types this migration adds:
-- `business_footprint` (two views: business footprint and actor/role/process),
-- `functional_decomposition` and `value_stream_stages`. Rows are created by the database (no
-- seed file; owner decision P-BA-08, R-12/R-14), non-mandatory like the Phase C set in 0117 so
-- no live phase gate grows until a Board-adopted profile names them.
--
-- Positions 38-40 continue the seeded standard (0118's 34-35, 0168's 36-37) without moving a
-- row. Expand-only; `ON CONFLICT ... DO NOTHING` makes the backfill idempotent. `artifact_type`
-- is FORCE RLS, so the INSERT ... SELECT runs with `app.current_tenant` unset and the policy
-- refuses it: backfill under NO FORCE and restore FORCE (the 0102/0117 pattern).

ALTER TABLE artifact_type NO FORCE ROW LEVEL SECURITY;

INSERT INTO artifact_type
    (tenant_id, key, name, artifact_kind, phase_code, plateau, mandatory, position)
SELECT t.id, v.key, v.name, v.artifact_kind, v.phase_code, v.plateau, false, v.position
  FROM tenant t
 CROSS JOIN (VALUES
    ('business_footprint',       'Business Footprint Diagram',      'diagram', 'b', 'hld', 38),
    ('functional_decomposition', 'Functional Decomposition Diagram','diagram', 'b', 'hld', 39),
    ('value_stream_stages',      'Value Stream Stages Diagram',     'diagram', 'b', 'hld', 40)
 ) AS v(key, name, artifact_kind, phase_code, plateau, position)
ON CONFLICT (tenant_id, key, phase_code, plateau) DO NOTHING;

ALTER TABLE artifact_type FORCE ROW LEVEL SECURITY;
