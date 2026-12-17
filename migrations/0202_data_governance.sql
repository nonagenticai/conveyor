-- 0202_data_governance.sql — data ownership, classification and retention policy rows.
--
-- conveyor#2782 (C2 data governance and management; H1-D1 ownership, classification and
-- retention rows; DA-R03, DA-R08). Forward-only.
--
-- Two global reference vocabularies (shared by every tenant, no tenant_id and no RLS, like
-- gate_kind and commercial_price):
--   * data_classification_class — the closed classification vocabulary seeded from the
--     catalogue's `classifications` (public, internal, confidential, restricted), with the
--     default personal-data flag and sensitivity rank.
--   * data_retention_class — the closed retention-class vocabulary seeded from the catalogue's
--     `retention_classes` (permanent, tenant-lifetime, operational, snapshot-window,
--     external-policy).
--
-- Three tenant-scoped governance tables (ENABLE + FORCE RLS on app_current_tenant(), FK to
-- tenant, every statement in the action layer also binds tenant_id explicitly):
--   * data_asset_ownership — owner and steward per domain/context/table/column.
--   * data_classification — classification and personal-data flag per table/column.
--   * data_retention_policy — retention class per table/object/knowledge class with the
--     enforcing path and its evidence. enforcing_path is required: a retention class/policy
--     with no implementing deletion or prune path is refused by the action and the gate.
--
-- Approval choice: each governance row carries the approval-state shape
-- (approval_state, approved_by, approved_at with a CHECK) introduced by 0205
-- identity_crosswalk rather than opening a second approval-workflow table. A row is pending,
-- approved or rejected; approved requires an approver and timestamp; the gate trusts approved
-- rows and refuses an unapproved authored row. This is the existing gate shape for
-- governance metadata rows in the record (the same shape master data uses), decided by the
-- tenant's governance role and readable through the data.ownership_list / classification_list
-- / retention_list actions.
--
-- The authored source of the vocabularies and retention policies is
-- docs/design/architecture/data-governance.json; scripts/check-data-governance.py computes the
-- governance coverage read model over docs/design/architecture/data-entities.json and refuses
-- an ungoverned catalogued table or a retention policy with no enforcing path.

CREATE TABLE data_classification_class (
    code                  text PRIMARY KEY
                          CHECK (code IN ('public', 'internal', 'confidential', 'restricted')),
    label                 text NOT NULL CHECK (btrim(label) <> ''),
    description           text NOT NULL CHECK (btrim(description) <> ''),
    personal_data_default boolean NOT NULL DEFAULT false,
    sensitivity_rank      integer NOT NULL CHECK (sensitivity_rank >= 1),
    created_at            timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT data_classification_class_rank_key UNIQUE (sensitivity_rank)
);

COMMENT ON TABLE data_classification_class IS
    'The closed data classification vocabulary (H1-D1; conveyor#2782): public, internal, '
    'confidential and restricted, with the default personal-data flag and rank. Global '
    'reference metadata shared by every tenant.';
COMMENT ON COLUMN data_classification_class.personal_data_default IS
    'Default personal-data flag for a class; a table/column assignment may set the row-level '
    'personal_data flag explicitly.';
COMMENT ON COLUMN data_classification_class.sensitivity_rank IS
    'Ordering of the classes from least (1, public) to most (4, restricted) sensitive.';

CREATE TABLE data_retention_class (
    code        text PRIMARY KEY
                CHECK (code IN ('permanent', 'tenant-lifetime', 'operational',
                                'snapshot-window', 'external-policy')),
    label       text NOT NULL CHECK (btrim(label) <> ''),
    description text NOT NULL CHECK (btrim(description) <> ''),
    created_at  timestamptz NOT NULL DEFAULT now()
);

COMMENT ON TABLE data_retention_class IS
    'The closed data retention-class vocabulary (H1-D1; conveyor#2782): permanent, '
    'tenant-lifetime, operational, snapshot-window and external-policy. Global reference '
    'metadata shared by every tenant; a retention policy row names one of these classes.';

INSERT INTO data_classification_class
    (code, label, description, personal_data_default, sensitivity_rank)
VALUES
    ('public', 'Public',
     'Data safe to publish without restriction.', false, 1),
    ('internal', 'Internal',
     'Data for conveyor members only; not for external publication.', false, 2),
    ('confidential', 'Confidential',
     'Business-confidential or personal data; restricted circulation and approval.', true, 3),
    ('restricted', 'Restricted',
     'Highest sensitivity: credentials, sealed secrets and regulated data.', true, 4)
ON CONFLICT (code) DO NOTHING;

INSERT INTO data_retention_class (code, label, description)
VALUES
    ('permanent', 'Permanent',
     'Retained as the governance/evidence record; never pruned by a retention job.'),
    ('tenant-lifetime', 'Tenant lifetime',
     'Retained for as long as the tenant exists and removed with the tenant boundary.'),
    ('operational', 'Operational',
     'Pruned by the retention worker after the operational window.'),
    ('snapshot-window', 'Snapshot window',
     'Only the newest snapshots in the window survive; older versions are pruned.'),
    ('external-policy', 'External policy',
     'Retention is enforced by the owning external store under its own policy.')
ON CONFLICT (code) DO NOTHING;

CREATE TABLE data_asset_ownership (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id      uuid NOT NULL DEFAULT app_current_tenant(),
    scope_kind     text NOT NULL
                   CHECK (scope_kind IN ('domain', 'context', 'table', 'column')),
    scope_name     text NOT NULL CHECK (btrim(scope_name) <> ''),
    owner          text NOT NULL CHECK (btrim(owner) <> ''),
    steward        text NOT NULL CHECK (btrim(steward) <> ''),
    approval_state text NOT NULL DEFAULT 'pending'
                   CHECK (approval_state IN ('pending', 'approved', 'rejected')),
    approved_by    text,
    approved_at    timestamptz,
    created_at     timestamptz NOT NULL DEFAULT now(),
    updated_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT data_asset_ownership_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT data_asset_ownership_scope_key
        UNIQUE (tenant_id, scope_kind, scope_name),
    CONSTRAINT data_asset_ownership_column_shape CHECK (
        scope_kind <> 'column' OR position('.' IN scope_name) > 1
    ),
    CONSTRAINT data_asset_ownership_approval CHECK (
        (approval_state = 'approved') = (approved_by IS NOT NULL AND approved_at IS NOT NULL)
    )
);

COMMENT ON TABLE data_asset_ownership IS
    'Data ownership rows (H1-D1; conveyor#2782): an accountable owner and steward per '
    'domain, bounded context, table or column. Tenant-scoped, FORCE RLS. A table resolves to '
    'the most specific approved row (column > table > context > domain).';
COMMENT ON COLUMN data_asset_ownership.scope_kind IS
    'Scope level: domain, context, table or column (column scope_name is table.column).';
COMMENT ON COLUMN data_asset_ownership.scope_name IS
    'The scoped name: a domain, a catalogue context, a catalogued table or table.column.';
COMMENT ON COLUMN data_asset_ownership.approval_state IS
    'pending | approved | rejected; approved requires approved_by and approved_at.';

CREATE INDEX data_asset_ownership_scope_idx
    ON data_asset_ownership (tenant_id, scope_kind);

ALTER TABLE data_asset_ownership ENABLE ROW LEVEL SECURITY;
ALTER TABLE data_asset_ownership FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON data_asset_ownership FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE data_classification (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id      uuid NOT NULL DEFAULT app_current_tenant(),
    table_name     text NOT NULL CHECK (btrim(table_name) <> ''),
    column_name    text NOT NULL DEFAULT ''
                   CHECK (column_name = '' OR btrim(column_name) <> ''),
    classification text NOT NULL REFERENCES data_classification_class (code),
    personal_data  boolean NOT NULL DEFAULT false,
    approval_state text NOT NULL DEFAULT 'pending'
                   CHECK (approval_state IN ('pending', 'approved', 'rejected')),
    approved_by    text,
    approved_at    timestamptz,
    created_at     timestamptz NOT NULL DEFAULT now(),
    updated_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT data_classification_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT data_classification_subject_key
        UNIQUE (tenant_id, table_name, column_name),
    CONSTRAINT data_classification_approval CHECK (
        (approval_state = 'approved') = (approved_by IS NOT NULL AND approved_at IS NOT NULL)
    )
);

COMMENT ON TABLE data_classification IS
    'Data classification assignments (H1-D1; conveyor#2782): a closed-vocabulary class and '
    'personal-data flag per table (empty column_name) or column. Tenant-scoped, FORCE RLS; '
    'classification is a foreign key to the closed data_classification_class vocabulary, so '
    'an unknown class is refused.';
COMMENT ON COLUMN data_classification.classification IS
    'The closed classification code from data_classification_class.';
COMMENT ON COLUMN data_classification.personal_data IS
    'Whether the assigned table or column carries personal data.';
COMMENT ON COLUMN data_classification.approval_state IS
    'pending | approved | rejected; approved requires approved_by and approved_at.';

CREATE INDEX data_classification_table_idx
    ON data_classification (tenant_id, table_name);

ALTER TABLE data_classification ENABLE ROW LEVEL SECURITY;
ALTER TABLE data_classification FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON data_classification FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE data_retention_policy (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id      uuid NOT NULL DEFAULT app_current_tenant(),
    policy         text NOT NULL CHECK (btrim(policy) <> ''),
    subject_kind   text NOT NULL
                   CHECK (subject_kind IN ('table', 'object', 'knowledge_class')),
    subject_name   text NOT NULL CHECK (btrim(subject_name) <> ''),
    retention_class text NOT NULL REFERENCES data_retention_class (code),
    enforcing_path text NOT NULL CHECK (btrim(enforcing_path) <> ''),
    evidence       text NOT NULL CHECK (btrim(evidence) <> ''),
    approval_state text NOT NULL DEFAULT 'pending'
                   CHECK (approval_state IN ('pending', 'approved', 'rejected')),
    approved_by    text,
    approved_at    timestamptz,
    created_at     timestamptz NOT NULL DEFAULT now(),
    updated_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT data_retention_policy_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT data_retention_policy_key UNIQUE (tenant_id, policy),
    CONSTRAINT data_retention_policy_subject_key
        UNIQUE (tenant_id, subject_kind, subject_name),
    CONSTRAINT data_retention_policy_approval CHECK (
        (approval_state = 'approved') = (approved_by IS NOT NULL AND approved_at IS NOT NULL)
    )
);

COMMENT ON TABLE data_retention_policy IS
    'Data retention policies (H1-D1; conveyor#2782): a retention class per table, object '
    'class or knowledge class with the enforcing deletion/prune path and its evidence. '
    'Tenant-scoped, FORCE RLS. enforcing_path is required: a retention class/policy with no '
    'implementing path is refused by the action and the governance gate.';
COMMENT ON COLUMN data_retention_policy.policy IS
    'Stable policy name, unique in the tenant (for example retention.event-90d).';
COMMENT ON COLUMN data_retention_policy.subject_kind IS
    'The governed subject: table, object or knowledge_class.';
COMMENT ON COLUMN data_retention_policy.retention_class IS
    'The closed retention class from data_retention_class.';
COMMENT ON COLUMN data_retention_policy.enforcing_path IS
    'The implementing deletion or prune path (source file or command) that enforces the '
    'retention class; empty is refused.';
COMMENT ON COLUMN data_retention_policy.evidence IS
    'The test or artefact that evidences the enforcing path.';
COMMENT ON COLUMN data_retention_policy.approval_state IS
    'pending | approved | rejected; approved requires approved_by and approved_at.';

CREATE INDEX data_retention_policy_class_idx
    ON data_retention_policy (tenant_id, retention_class);

ALTER TABLE data_retention_policy ENABLE ROW LEVEL SECURITY;
ALTER TABLE data_retention_policy FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON data_retention_policy FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
