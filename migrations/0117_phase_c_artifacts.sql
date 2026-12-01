-- 0117_phase_c_artifacts.sql — the SPEC_V2 §8.1 Phase C data/application set (#1090).
--
-- Forward only: never edited after this slice closes (CONTRACT §2).
--
-- Why the rows exist: the standard stopped at one Phase C type (`data_entity_catalog`), so a
-- project could satisfy Phase C while the data-entity/business-function and application/data
-- matrices and the conceptual, logical and data-dissemination diagrams had no type to resolve to.
-- The audit and the phase gate can only require a type the standard contains.
--
-- Staged, not forced: the rows are seeded `mandatory = false` for every tenant. The prepared
-- profile v4 names them; the profile is adopted by the Board after the rework evidence exists, and
-- a later migration flips the rows to mandatory. Inserting them mandatory now would gate every
-- future C→D advance on artefacts that no live project has yet authored.
--
-- Positions 18-33 continue 0102's ordering (10-17) without moving a row.
--
-- `artifact_type` is FORCE RLS, so the INSERT ... SELECT runs with `app.current_tenant` unset and
-- the policy refuses it. Backfill under NO FORCE and restore FORCE (the 0102 pattern).

ALTER TABLE artifact_type NO FORCE ROW LEVEL SECURITY;

INSERT INTO artifact_type
    (tenant_id, key, name, artifact_kind, phase_code, plateau, mandatory, position)
SELECT t.id, v.key, v.name, v.artifact_kind, v.phase_code, v.plateau, false, v.position
  FROM tenant t
 CROSS JOIN (VALUES
    ('data_entity_business_function', 'Data Entity/Business Function Matrix', 'matrix',  'c', 'hld', 18),
    ('application_data',              'Application/Data Matrix',              'matrix',  'c', 'hld', 19),
    ('conceptual_data',               'Conceptual Data Diagram',             'diagram', 'c', 'hld', 20),
    ('logical_data',                  'Logical Data Diagram',                'diagram', 'c', 'hld', 21),
    ('data_dissemination',            'Data Dissemination Diagram',          'diagram', 'c', 'hld', 22),
    ('application_portfolio',         'Application Portfolio Catalog',      'catalog', 'c', 'hld', 23),
    ('interface_catalog',             'Interface Catalog',                  'catalog', 'c', 'hld', 24),
    ('application_organization',      'Application/Organization Matrix',     'matrix',  'c', 'hld', 25),
    ('role_application',              'Role/Application Matrix',             'matrix',  'c', 'hld', 26),
    ('application_function',          'Application/Function Matrix',         'matrix',  'c', 'hld', 27),
    ('application_interaction',       'Application Interaction Matrix',      'matrix',  'c', 'hld', 28),
    ('application_communication',     'Application Communication Diagram',   'diagram', 'c', 'hld', 29),
    ('application_use_case',          'Application Use Case Diagram',        'diagram', 'c', 'hld', 30),
    ('process_application_realization', 'Process/Application Realization Diagram', 'diagram', 'c', 'hld', 31),
    ('application_migration',         'Application Migration Diagram',       'diagram', 'c', 'hld', 32),
    ('software_distribution',         'Software Distribution Diagram',       'diagram', 'c', 'hld', 33)
 ) AS v(key, name, artifact_kind, phase_code, plateau, position)
ON CONFLICT (tenant_id, key, phase_code, plateau) DO NOTHING;

ALTER TABLE artifact_type FORCE ROW LEVEL SECURITY;
