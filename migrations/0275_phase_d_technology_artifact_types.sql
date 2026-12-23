-- 0275_phase_d_technology_artifact_types.sql — conveyor#3157 follow-up (session 18, 2026-12-22):
-- the six missing Phase D Technology Architecture `artifact_type` rows named by SPEC_V2 §8.1
-- and recorded as ADM-D-GAP-01 / ADM-D-GAP-02: Technology Portfolio catalog,
-- Application/Technology and System/Technology matrices, Platform Decomposition, Processing and
-- Environments and Locations diagrams (the TOGAF standard's "Environments and Locations" is one
-- diagram; ADM-D-GAP-02's "four diagrams" wording is corrected to three in ADM-PHASES.md).
--
-- Rows are created by the database (no seed file; the same rule as 0243 and 0102/0117).
-- Seeded non-mandatory like the Phase C set in 0117 and the Phase B set in 0243 so no live phase
-- gate grows until a Board-adopted profile names them. Plateau `hld`: the seeded standard carries
-- only `psa` (7 rows) and `hld` (34 rows) — no `sd` row exists — and `technology_standards` (the
-- first Phase D type) is `d`/`hld`; the Board's tailored profile chooses any further plateau.
--
-- Positions 41-46 continue the seeded standard (0118's 34-35, 0168's 36-37, 0243's 38-40) without
-- moving a row. Expand-only; `ON CONFLICT ... DO NOTHING` makes the backfill idempotent.
-- `artifact_type` is FORCE RLS, so the INSERT ... SELECT runs with `app.current_tenant` unset and
-- the policy refuses it: backfill under NO FORCE and restore FORCE (the 0102/0117/0243 pattern).

ALTER TABLE artifact_type NO FORCE ROW LEVEL SECURITY;

INSERT INTO artifact_type
    (tenant_id, key, name, artifact_kind, phase_code, plateau, mandatory, position)
SELECT t.id, v.key, v.name, v.artifact_kind, v.phase_code, v.plateau, false, v.position
  FROM tenant t
 CROSS JOIN (VALUES
    ('technology_portfolio',         'Technology Portfolio Catalog',       'catalog', 'd', 'hld', 41),
    ('application_technology_matrix', 'Application/Technology Matrix',     'matrix',  'd', 'hld', 42),
    ('system_technology_matrix',     'System/Technology Matrix',          'matrix',  'd', 'hld', 43),
    ('platform_decomposition',       'Platform Decomposition Diagram',    'diagram', 'd', 'hld', 44),
    ('processing',                   'Processing Diagram',                'diagram', 'd', 'hld', 45),
    ('environments_locations',       'Environments and Locations Diagram','diagram', 'd', 'hld', 46)
 ) AS v(key, name, artifact_kind, phase_code, plateau, position)
ON CONFLICT (tenant_id, key, phase_code, plateau) DO NOTHING;

ALTER TABLE artifact_type FORCE ROW LEVEL SECURITY;
