-- 0202_data_quality.sql — data quality rules, read-time measures and data incidents.
--
-- conveyor#2782 (C2 data governance and management; H1-D2 data quality rules, measures and
-- incidents; DA-R10).
--
-- Three tenant-scoped tables (ENABLE + FORCE RLS on app_current_tenant()):
--   * data_quality_rule — a rule attached to a catalogued table/column: rule kind, target,
--     accountable owner and the systemic flag. NO computed measure is stored here: every value
--     is computed at read time from the target table's rows by `data.quality_rule_measure`
--     (SPEC_V2 D37 — metrics are read-time, never stored opinions).
--   * data_quality_threshold — the threshold versions of a rule, mirroring `metric_threshold`
--     (0059_metrics.sql): one row per (tenant, rule, version). A threshold change is a new
--     version, never an edit, so a measurement always names the version it evaluated against.
--   * data_incident — the breach/defect record with owner, severity and resolution; a breach
--     names a recorded incident. May link a `kata` (the improvement path for a systemic
--     breach) and/or a `project_register_item`, never a second incident store. A systemic
--     incident may be closed only with a kata linked.
--
-- No metric or measure table is added by this migration (D37; `data.quality_rule_measure`
-- aggregates the target rows on every call).

-- ── 1. data_quality_rule — what is measured and where ────────────────────────────────────
CREATE TABLE data_quality_rule (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    key           text NOT NULL CHECK (key ~ '^[a-z][a-z0-9_.-]{1,79}$'),
    kind          text NOT NULL CHECK (kind IN ('not_null', 'unique', 'row_count')),
    target_table  text NOT NULL CHECK (target_table ~ '^[a-z][a-z0-9_]*$'),
    target_column text CHECK (target_column IS NULL OR target_column ~ '^[a-z][a-z0-9_]*$'),
    owner         text NOT NULL CHECK (btrim(owner) <> ''),
    description   text NOT NULL DEFAULT '',
    systemic      boolean NOT NULL DEFAULT false,
    active        boolean NOT NULL DEFAULT true,
    created_by    uuid,
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT data_quality_rule_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT data_quality_rule_tenant_key_key UNIQUE (tenant_id, key),
    CONSTRAINT data_quality_rule_column_shape CHECK (
        (kind = 'row_count' AND target_column IS NULL)
        OR (kind IN ('not_null', 'unique') AND target_column IS NOT NULL)
    )
);
CREATE INDEX data_quality_rule_tenant_idx
    ON data_quality_rule (tenant_id, created_at DESC, id);

COMMENT ON TABLE data_quality_rule IS
    'Data quality rules (H1-D2; conveyor#2782): rule kind, catalogued target table/column, '
    'owner and the systemic flag. Measures are computed read time from the target rows (D37); '
    'no computed value is stored on this row.';
COMMENT ON COLUMN data_quality_rule.key IS
    'Tenant-stable rule key; a rule is addressed by id or key.';
COMMENT ON COLUMN data_quality_rule.kind IS
    'Measure kind: not_null (count of NULLs in target_column), unique (duplicate non-NULL '
    'values in target_column) or row_count (rows in target_table). Determines the read-time SQL.';
COMMENT ON COLUMN data_quality_rule.target_table IS
    'Catalogued table name from docs/design/architecture/data-entities.json; validated at set time.';
COMMENT ON COLUMN data_quality_rule.target_column IS
    'Catalogued column name for not_null/unique; NULL for the table-level row_count rule.';
COMMENT ON COLUMN data_quality_rule.systemic IS
    'When true a breach records a systemic incident; closing it must link the improvement kata.';

ALTER TABLE data_quality_rule ENABLE ROW LEVEL SECURITY;
ALTER TABLE data_quality_rule FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON data_quality_rule FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── 2. data_quality_threshold — versioned thresholds, the metric_threshold pattern ────────
-- One row per (tenant, rule, version). The latest version (ORDER BY version DESC) is the
-- threshold a read-time measure evaluates against; an edit is a new version, never an update.
CREATE TABLE data_quality_threshold (
    id              uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id       uuid NOT NULL DEFAULT app_current_tenant(),
    rule_id         uuid NOT NULL,
    version         bigint NOT NULL CHECK (version >= 1),
    comparison      text NOT NULL
                    CHECK (comparison IN ('lt', 'lte', 'gt', 'gte', 'eq', 'ne')),
    threshold_value double precision NOT NULL CHECK (threshold_value = threshold_value),
    note            text NOT NULL DEFAULT '',
    created_by      uuid,
    created_at      timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT data_quality_threshold_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT data_quality_threshold_rule_fk FOREIGN KEY (rule_id)
        REFERENCES data_quality_rule (id) ON DELETE CASCADE,
    CONSTRAINT data_quality_threshold_version UNIQUE (tenant_id, rule_id, version)
);
CREATE INDEX data_quality_threshold_latest_idx
    ON data_quality_threshold (tenant_id, rule_id, version DESC);

COMMENT ON TABLE data_quality_threshold IS
    'Versioned data quality thresholds (H1-D2; conveyor#2782), mirroring metric_threshold: one '
    'row per (tenant, rule, version); a change is a new version, never an edit. Threshold '
    'configuration only — never a stored measured value.';
COMMENT ON COLUMN data_quality_threshold.comparison IS
    'Acceptance comparison applied as `measured <comparison> threshold_value`; a breach is the negation.';
COMMENT ON COLUMN data_quality_threshold.threshold_value IS
    'The threshold bound this version configures; NaN is refused.';

ALTER TABLE data_quality_threshold ENABLE ROW LEVEL SECURITY;
ALTER TABLE data_quality_threshold FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON data_quality_threshold FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── 3. data_incident — the breach/defect record, never a second incident store ───────────
-- A breach or defect is an incident row here; resolution names who closed it, when and why.
-- It may link the existing improvement and programme registers (`kata`,
-- `project_register_item`) rather than duplicating them. `evidence` is the recorded breach
-- context (the value observed at measure time, the threshold version evaluated); it is
-- incident evidence, not a metric store.
CREATE TABLE data_incident (
    id                       uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id                uuid NOT NULL DEFAULT app_current_tenant(),
    rule_id                  uuid,
    kind                     text NOT NULL DEFAULT 'quality_breach'
                             CHECK (kind IN ('quality_breach', 'defect')),
    title                    text NOT NULL CHECK (btrim(title) <> ''),
    detail                   text NOT NULL DEFAULT '',
    owner                    text NOT NULL CHECK (btrim(owner) <> ''),
    severity                 text NOT NULL DEFAULT 'medium'
                             CHECK (severity IN ('low', 'medium', 'high', 'critical')),
    systemic                 boolean NOT NULL DEFAULT false,
    status                   text NOT NULL DEFAULT 'open'
                             CHECK (status IN ('open', 'closed')),
    evidence                 jsonb NOT NULL DEFAULT '{}'::jsonb
                             CHECK (jsonb_typeof(evidence) = 'object'),
    project_register_item_id uuid,
    kata_id                  uuid,
    resolution               text NOT NULL DEFAULT '',
    closed_by                uuid,
    closed_at                timestamptz,
    created_by               uuid,
    created_at               timestamptz NOT NULL DEFAULT now(),
    updated_at               timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT data_incident_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT data_incident_rule_fk FOREIGN KEY (rule_id)
        REFERENCES data_quality_rule (id) ON DELETE SET NULL,
    CONSTRAINT data_incident_project_register_item_fk FOREIGN KEY (project_register_item_id)
        REFERENCES project_register_item (id) ON DELETE SET NULL,
    CONSTRAINT data_incident_kata_fk FOREIGN KEY (kata_id)
        REFERENCES kata (id) ON DELETE SET NULL,
    CONSTRAINT data_incident_closed_shape CHECK (
        (status = 'open'
            AND closed_at IS NULL
            AND closed_by IS NULL
            AND btrim(resolution) = '')
        OR (status = 'closed'
            AND closed_at IS NOT NULL
            AND closed_by IS NOT NULL
            AND btrim(resolution) <> '')
    ),
    CONSTRAINT data_incident_systemic_kata CHECK (
        NOT systemic OR status <> 'closed' OR kata_id IS NOT NULL
    )
);
CREATE INDEX data_incident_rule_status_idx
    ON data_incident (tenant_id, rule_id, status, created_at DESC);
CREATE INDEX data_incident_tenant_status_idx
    ON data_incident (tenant_id, status, created_at DESC, id);

COMMENT ON TABLE data_incident IS
    'Data incidents (H1-D2; conveyor#2782): a breach/defect record with owner, severity and '
    'resolution. Links the existing `kata` and `project_register_item` rows instead of a second '
    'incident store; a systemic incident may close only with a kata linked.';
COMMENT ON COLUMN data_incident.rule_id IS
    'The quality rule whose breach opened this incident, when it came from a rule.';
COMMENT ON COLUMN data_incident.evidence IS
    'Breach context recorded when the incident opened: observed value, threshold version, '
    'comparison and target. Incident evidence, not a stored metric.';
COMMENT ON COLUMN data_incident.kata_id IS
    'The improvement kata linked when a systemic breach is resolved through the improvement path.';
COMMENT ON COLUMN data_incident.project_register_item_id IS
    'The programme register item (project_register_item) linked to this incident, when any.';
COMMENT ON COLUMN data_incident.resolution IS
    'How the incident was resolved; required and non-blank when the incident is closed.';

ALTER TABLE data_incident ENABLE ROW LEVEL SECURITY;
ALTER TABLE data_incident FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON data_incident FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
