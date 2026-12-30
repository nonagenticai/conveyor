-- 0343_data_quality_threshold_evidence.sql — a loosened threshold names its evidence.
--
-- RQ-09 (measured configuration change), scenario C2.LOOSEN: `data.quality_rule_set` refuses a
-- threshold version that accepts a value the current version rejects, unless the caller names the
-- recorded breach incident and the rule still measures as breached. This column keeps that
-- reference on the version it justified. Nullable and expand-only: earlier versions, first
-- versions and tightened versions carry none.
ALTER TABLE data_quality_threshold
    ADD COLUMN evidence_incident_id uuid,
    ADD CONSTRAINT data_quality_threshold_evidence_fk FOREIGN KEY (evidence_incident_id)
        REFERENCES data_incident (id) ON DELETE SET NULL;

COMMENT ON COLUMN data_quality_threshold.evidence_incident_id IS
    'The recorded breach (data_incident) that justified loosening the threshold to this version; NULL when the version loosened nothing.';
