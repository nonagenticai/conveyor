-- 0252_data_maturity_improvement.sql — C2 H3-D2: link a systemic data incident to the C1
-- improvement baseline and record the assurance-calendar review reference for retention/access
-- evidence.
--
-- Forward only: never edited after this slice closes (migrations/README.md).
--
-- H3-D2 (docs/plans/architecture/data-maturity-roadmap.md §3) requires a systemic data breach to
-- join the existing C1 improvement loop (`improvement_baseline`, migration 0250) and requires
-- retention and access evidence to be reviewed on the existing assurance calendar. No second
-- incident store, no second calendar store and no stored maturity level (D37) are added.
--
-- Link choice. The link travels in the existing `data_incident.evidence` jsonb (an incident's
-- recorded breach context, already documented as evidence and not a metric) under the key
-- `improvement_baseline_id`, validated at write time by the actions and enforced at the database
-- by the trigger below as a tenant-composite reference to `improvement_baseline (tenant_id, id)`.
-- Keeping the link inside the documented evidence object adds no table, no column, no constraint
-- and no relationship to the tracked schema: the canonical catalogue
-- (`docs/design/architecture/data-entities.json`) stays in drift-gate agreement without an edit,
-- and the trigger enforces the same tenant rule a composite FK would.
--
-- Assurance calendar. A retention or access review reference is recorded as an existing
-- `compliance_obligation` row with framework `data-governance` and clause
-- `retention:<policy>` or `classification:<table>[.<column>]`; its `review_at` date appears in
-- the existing compliance commitments calendar (migrations/0215, compliance.dashboard). No new
-- calendar table is added.

CREATE FUNCTION data_incident_improvement_baseline_guard() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
    baseline_text text;
    baseline_id   uuid;
BEGIN
    baseline_text := btrim(coalesce(NEW.evidence->>'improvement_baseline_id', ''));
    IF baseline_text = '' THEN
        RETURN NEW;
    END IF;
    IF NOT NEW.systemic THEN
        RAISE EXCEPTION 'improvement_baseline_id requires a systemic data_incident'
            USING ERRCODE = '23514',
                  CONSTRAINT = 'data_incident_systemic_baseline';
    END IF;
    BEGIN
        baseline_id := baseline_text::uuid;
    EXCEPTION WHEN invalid_text_representation THEN
        RAISE EXCEPTION 'data_incident.evidence.improvement_baseline_id % is not a uuid',
            baseline_text
            USING ERRCODE = '23514',
                  CONSTRAINT = 'data_incident_improvement_baseline_uuid';
    END;
    IF NOT EXISTS (
        SELECT 1
          FROM improvement_baseline b
         WHERE b.tenant_id = NEW.tenant_id
           AND b.id = baseline_id
    ) THEN
        RAISE EXCEPTION 'improvement_baseline % does not exist in tenant %',
            baseline_id, NEW.tenant_id
            USING ERRCODE = '23503',
                  CONSTRAINT = 'data_incident_improvement_baseline_fk';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER data_incident_improvement_baseline_guard
    BEFORE INSERT OR UPDATE OF evidence, systemic ON data_incident
    FOR EACH ROW EXECUTE FUNCTION data_incident_improvement_baseline_guard();

CREATE INDEX data_incident_improvement_baseline_idx
    ON data_incident (tenant_id, ((evidence->>'improvement_baseline_id')))
    WHERE evidence ? 'improvement_baseline_id'
      AND btrim(coalesce(evidence->>'improvement_baseline_id', '')) <> '';

COMMENT ON FUNCTION data_incident_improvement_baseline_guard() IS
    'C2 H3-D2 (0252): a systemic data_incident that carries evidence.improvement_baseline_id '
    'must name a uuid that exists as an improvement_baseline row in the same tenant (the '
    'tenant-composite link to the C1 improvement loop).';

COMMENT ON COLUMN data_incident.evidence IS
    'Incident context recorded at open: observed value, threshold version, comparison and '
    'target. A systemic incident joining the C1 improvement loop also carries '
    'improvement_baseline_id (uuid of a same-tenant improvement_baseline row), enforced by the '
    'data_incident_improvement_baseline_guard trigger (0252). Incident evidence, not a stored '
    'metric.';
