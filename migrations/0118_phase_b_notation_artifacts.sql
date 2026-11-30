-- 0118_phase_b_notation_artifacts.sql — the SPEC_V2 §8.1 Phase B notation types (#1103).
--
-- Forward only: never edited after this slice closes (CONTRACT §2).
--
-- Why the rows exist: the starter standard carries no Business Use Case or Process Flow diagram,
-- so the UML and BPMN modelling skills stop at a missing type even when a project's Phase B
-- design needs one. The rows make the type resolvable; they do not force a project to author it.
--
-- Staged, not forced: both rows are `mandatory = false` for every tenant. Making them mandatory
-- now would gate every future B→C advance on artefacts no live project has yet authored. A later
-- Board decision may name them in a profile and a later migration may flip them.
--
-- Positions 34-35 continue after the Phase C set's 18-33 (0117). The two migrations are
-- disjoint; whichever applies first claims its own positions.
--
-- `artifact_type` is FORCE RLS, so the INSERT ... SELECT runs with `app.current_tenant` unset and
-- the policy refuses it. Backfill under NO FORCE and restore FORCE (the 0102 pattern).

ALTER TABLE artifact_type NO FORCE ROW LEVEL SECURITY;

INSERT INTO artifact_type
    (tenant_id, key, name, artifact_kind, phase_code, plateau, mandatory, position)
SELECT t.id, v.key, v.name, v.artifact_kind, v.phase_code, v.plateau, false, v.position
  FROM tenant t
 CROSS JOIN (VALUES
    ('business_use_case', 'Business Use Case Diagram', 'diagram', 'b', 'hld', 34),
    ('process_flow',      'Process Flow Diagram',      'diagram', 'b', 'hld', 35)
 ) AS v(key, name, artifact_kind, phase_code, plateau, position)
ON CONFLICT (tenant_id, key, phase_code, plateau) DO NOTHING;

ALTER TABLE artifact_type FORCE ROW LEVEL SECURITY;
