-- 0148_safe_runway.sql — SAFe 6.0's architectural runway and non-functional requirements
-- (issue #1595 P9; SPEC_V2 §8.2 D79, proposed).
--
-- A **non-functional requirement** is a measurable quality constraint on exactly one scope: a
-- programme, a project or a feature (an enabler is a `feature` row with `enabler_kind` set).
-- `quality_attribute` is the ISO/IEC 25010 product characteristic; `target` and `measurement`
-- are non-blank because an unmeasurable NFR is a wish. The enabler → architecture-artefact trace
-- rides the existing `trace_link` edge (the action layer admits the `feature` and
-- `architecture_artifact` ends).
--
-- Expand-only. RLS ENABLE + FORCE on the new table. The scope FK is single-column by
-- design (CONTRACT §2): the action resolves the named scope in the caller's tenant and a
-- foreign id is a 404, while RLS WITH CHECK pins `tenant_id` to the session tenant; the
-- tenant FK is the raw-writer backstop for a dangling tenant.

CREATE TABLE nonfunctional_requirement (
    id                uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id         uuid NOT NULL DEFAULT app_current_tenant(),
    programme_id      uuid,
    project_id        uuid,
    feature_id        uuid,
    key               text NOT NULL,
    name              text NOT NULL,
    description       text NOT NULL DEFAULT '',
    quality_attribute text NOT NULL
                      CHECK (quality_attribute IN ('functional_suitability',
                                                   'performance_efficiency', 'compatibility',
                                                   'usability', 'reliability', 'security',
                                                   'maintainability', 'portability')),
    target            text NOT NULL,
    measurement       text NOT NULL,
    status            text NOT NULL DEFAULT 'proposed'
                      CHECK (status IN ('proposed', 'accepted', 'retired')),
    meta              jsonb NOT NULL DEFAULT '{}'::jsonb,
    version           bigint NOT NULL DEFAULT 1,
    created_at        timestamptz NOT NULL DEFAULT now(),
    updated_at        timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT nonfunctional_requirement_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT nonfunctional_requirement_programme_fk
        FOREIGN KEY (programme_id) REFERENCES programme (id),
    CONSTRAINT nonfunctional_requirement_project_fk
        FOREIGN KEY (project_id) REFERENCES project (id),
    CONSTRAINT nonfunctional_requirement_feature_fk
        FOREIGN KEY (feature_id) REFERENCES feature (id),
    CONSTRAINT nonfunctional_requirement_one_scope
        CHECK (num_nonnulls(programme_id, project_id, feature_id) = 1),
    CONSTRAINT nonfunctional_requirement_tenant_key_key UNIQUE (tenant_id, key),
    CONSTRAINT nonfunctional_requirement_key_not_blank CHECK (btrim(key) <> ''),
    CONSTRAINT nonfunctional_requirement_name_not_blank CHECK (btrim(name) <> ''),
    CONSTRAINT nonfunctional_requirement_target_not_blank
        CHECK (btrim(target, E' \t\r\n') <> ''),
    CONSTRAINT nonfunctional_requirement_measurement_not_blank
        CHECK (btrim(measurement, E' \t\r\n') <> '')
);
CREATE INDEX nonfunctional_requirement_attribute_idx
    ON nonfunctional_requirement (tenant_id, quality_attribute, status, updated_at DESC, id);
CREATE INDEX nonfunctional_requirement_programme_idx
    ON nonfunctional_requirement (tenant_id, programme_id) WHERE programme_id IS NOT NULL;
CREATE INDEX nonfunctional_requirement_project_idx
    ON nonfunctional_requirement (tenant_id, project_id) WHERE project_id IS NOT NULL;
CREATE INDEX nonfunctional_requirement_feature_idx
    ON nonfunctional_requirement (tenant_id, feature_id) WHERE feature_id IS NOT NULL;

COMMENT ON TABLE nonfunctional_requirement IS
    'A measurable quality constraint on exactly one scope: programme, project or feature '
    '(enabler). quality_attribute is ISO/IEC 25010; target and measurement are required. '
    'An enabler traces to the architecture artefacts it builds through trace_link '
    '(SPEC_V2 §8.2 D79).';

ALTER TABLE nonfunctional_requirement ENABLE ROW LEVEL SECURITY;
ALTER TABLE nonfunctional_requirement FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON nonfunctional_requirement FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
