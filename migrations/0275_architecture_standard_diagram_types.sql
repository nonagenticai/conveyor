-- 0275_architecture_standard_diagram_types.sql — WP-2 / WP-3 seeds (2026-12-23): the seventeen
-- missing standard `artifact_type` rows required to complete the five UML diagram families, the
-- thirteen ArchiMate 3.2 standard viewpoints recorded as explicit GAP by the 2025–2026 viewpoint
-- catalogue, and the two Preliminary ADM types decided by the owner on 2026-12-23.
--
-- A. The two remaining UML diagram families: `component_diagram` and `package_diagram`. The
--    standard already carries `business_use_case`, `application_use_case`, `class_diagram` and
--    `sequence_diagram`; these complete the five-family UML 2.5.1 profile at C/HLD, non-mandatory
--    and without a chart extent (the committed TOGAF chart does not classify them). They let
--    STUDIO, W2V-GAP and W2V-UI bind their existing component views.
--
-- B. Thirteen ArchiMate 3.2 standard viewpoints (registry ids, display names from
--    crates/domain/src/profile/viewpoints.rs and the committed registry snapshot
--    docs/evidence/architecture-buildout/archimate-viewpoints-2026-12-22/registry-viewpoints.json):
--    `organization`, `business_process_cooperation`, `product`, `application_cooperation`,
--    `application_structure`, `application_usage`, `service_realization`, `physical`,
--    `requirements_realization`, `strategy`, `outcome_realization`, `resource`, `layered`.
--    Every one is artifact_kind `diagram`, non-mandatory, chart_extent NULL (the committed chart
--    does not classify them; none is invented). The phase/plateau follows the standard's
--    layer-to-TOGAF-phase convention already used by the seeded standard:
--      * a / psa — the Strategy/Motivation layer views: `strategy`, `resource`,
--        `outcome_realization`, `requirements_realization` (Phase A Architecture Vision & the
--        strategy/motivation views authored under Phase A; plateau psa like `stakeholder_map`,
--        `driver_goal_objective`, `requirements_catalog` and `solution_concept`);
--      * b / hld — the Business layer views: `organization`, `business_process_cooperation`,
--        `product` (Phase B, plateau hld like `business_capability_map` and the Business-layer
--        view bindings);
--      * c / hld — the Application layer views: `application_cooperation`,
--        `application_structure`, `application_usage`, `service_realization` (Phase C, plateau
--        hld like `application_communication` and the Phase C application set);
--      * d / hld — the Technology layer view: `physical` (Phase D, plateau hld like
--        `technology_portfolio` and the Phase D set in 0274);
--      * preliminary / psa — the cross-layer `layered` view (Preliminary, the phase that fixes
--        the modelling profile; plateau psa like `principles_catalog`).
--
-- C. ADM-P-GAP-04 and ADM-P-GAP-05 — OWNER DECISION 2026-12-23:
--      `terminology_register` | Terminology Register | catalog | preliminary | psa
--      `project_plan`        | Architecture Capability Project Plan | catalog | preliminary | psa
--    Both are non-mandatory and carry no chart extent (catalog). They give the prepared
--    Preliminary terminology register and architecture capability project plan standard keys
--    instead of the earlier "no seeded type" gap.
--
-- Rows are created by the database (no seed file; the same rule as 0102/0117/0243/0271/0274).
-- Every row is non-mandatory so no live phase gate grows until a Board-adopted profile names
-- them. Positions 47-63 continue the seeded standard (0118's 34-35, 0168's 36-37, 0243's 38-40
-- and 0274's 41-46) without moving a row. Expand-only;
-- `ON CONFLICT ... DO NOTHING` makes the backfill idempotent. `artifact_type` is FORCE RLS, so
-- the INSERT ... SELECT runs with `app.current_tenant` unset and the policy refuses it:
-- backfill under NO FORCE and restore FORCE (the 0102/0117/0243/0274 pattern).

ALTER TABLE artifact_type NO FORCE ROW LEVEL SECURITY;

INSERT INTO artifact_type
    (tenant_id, key, name, artifact_kind, phase_code, plateau, mandatory, position)
SELECT t.id, v.key, v.name, v.artifact_kind, v.phase_code, v.plateau, false, v.position
  FROM tenant t
 CROSS JOIN (VALUES
    ('component_diagram',            'Component Diagram',                   'diagram', 'c',           'hld', 47),
    ('package_diagram',              'Package Diagram',                     'diagram', 'c',           'hld', 48),
    ('organization',                 'Organization',                        'diagram', 'b',           'hld', 49),
    ('business_process_cooperation', 'Business Process Cooperation',        'diagram', 'b',           'hld', 50),
    ('product',                      'Product',                             'diagram', 'b',           'hld', 51),
    ('application_cooperation',      'Application Cooperation',             'diagram', 'c',           'hld', 52),
    ('application_structure',        'Application Structure',               'diagram', 'c',           'hld', 53),
    ('application_usage',            'Application Usage',                   'diagram', 'c',           'hld', 54),
    ('service_realization',          'Service Realization',                 'diagram', 'c',           'hld', 55),
    ('physical',                     'Physical',                            'diagram', 'd',           'hld', 56),
    ('requirements_realization',     'Requirements Realization',            'diagram', 'a',           'psa', 57),
    ('strategy',                     'Strategy',                            'diagram', 'a',           'psa', 58),
    ('outcome_realization',          'Outcome Realization',                 'diagram', 'a',           'psa', 59),
    ('resource',                     'Resource Map',                        'diagram', 'a',           'psa', 60),
    ('layered',                      'Layered',                             'diagram', 'preliminary', 'psa', 61),
    ('terminology_register',         'Terminology Register',                'catalog', 'preliminary', 'psa', 62),
    ('project_plan',                 'Architecture Capability Project Plan', 'catalog', 'preliminary', 'psa', 63)
 ) AS v(key, name, artifact_kind, phase_code, plateau, position)
ON CONFLICT (tenant_id, key, phase_code, plateau) DO NOTHING;

ALTER TABLE artifact_type FORCE ROW LEVEL SECURITY;
