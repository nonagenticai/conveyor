-- 0168_uml_class_sequence_artifacts.sql — the UML class and sequence diagram types (conveyor#2014).
--
-- Forward only: never edited after this slice closes (CONTRACT §2).
--
-- Why the rows exist: the UML profile (`crates/domain/src/profile/uml.rs`) permits the class and
-- sequence families, but the starter standard carries no class or sequence diagram type, so a
-- project cannot bind such a model: the register checker refuses the binding and the modelling
-- skill has no type to resolve. The two rows make the types resolvable; they do not force a
-- project to author one.
--
-- Staged, not forced: both rows are `mandatory = false` for every tenant, exactly as 0117's
-- Phase C set and 0118's Phase B notation types. Making them mandatory would gate every future
-- C→D advance on artefacts no live project has yet authored; a later Board decision may name them
-- in a profile and a later migration may flip them.
--
-- Positions 36-37 continue after the Phase B set's 34-35 (0118), matching the seed array's
-- enumeration in `seed_standard_tx`. The migrations are disjoint; whichever applies first claims
-- its own positions.
--
-- `artifact_type` is FORCE RLS, so the INSERT ... SELECT runs with `app.current_tenant` unset and
-- the policy refuses it. Backfill under NO FORCE and restore FORCE (the 0102 pattern).

ALTER TABLE artifact_type NO FORCE ROW LEVEL SECURITY;

INSERT INTO artifact_type
    (tenant_id, key, name, artifact_kind, phase_code, plateau, mandatory, position)
SELECT t.id, v.key, v.name, v.artifact_kind, v.phase_code, v.plateau, false, v.position
  FROM tenant t
 CROSS JOIN (VALUES
    ('class_diagram',    'Class Diagram',    'diagram', 'c', 'hld', 36),
    ('sequence_diagram', 'Sequence Diagram', 'diagram', 'c', 'hld', 37)
 ) AS v(key, name, artifact_kind, phase_code, plateau, position)
ON CONFLICT (tenant_id, key, phase_code, plateau) DO NOTHING;

ALTER TABLE artifact_type FORCE ROW LEVEL SECURITY;
