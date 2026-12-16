-- 0191_master_data.sql — the master entity register, source-of-truth matrix and identity crosswalk.
--
-- conveyor#2784 (C2 data governance and management; H2-D1 master entity register and
-- source-of-truth matrix, H2-D2 cross-system identity crosswalk; DA-R04).
--
-- Three tables:
--   * master_entity — one row per master entity with canonical key, natural key, ONE system of
--     record, owner and the record table that holds it. Global reference metadata: no tenant_id
--     and no RLS, like gate_kind and commercial_price.
--   * source_of_truth_matrix — the SPEC_V2 §10.1 ownership matrix as rows (concern, system of
--     record, consumer). Global metadata. A matrix row naming a registered entity must name the
--     entity's system of record; the trigger below refuses a second system of record.
--   * identity_crosswalk — (tenant, entity, record_id) -> (system, external_id) pinned reference
--     with source, deterministic match rule and approval state. Tenant-scoped, FORCE RLS. There
--     is deliberately NO payload column: a crosswalk entry is a pinned reference, never a copy
--     of another system's row, and a merge requires a recorded approval.
--
-- The authored source of the register and matrix is docs/design/architecture/master-data.json;
-- scripts/check-master-data.py computes the read model and refuses a conflict, a copied row or
-- an unresolved duplicate identity.

CREATE TABLE master_entity (
    entity           text PRIMARY KEY CHECK (entity ~ '^[a-z][a-z0-9_]*$'),
    family           text NOT NULL CHECK (family ~ '^[a-z][a-z0-9_]*$'),
    record_table     text NOT NULL CHECK (record_table ~ '^[a-z][a-z0-9_]*$'),
    canonical_key    text NOT NULL CHECK (btrim(canonical_key) <> ''),
    natural_key      text NOT NULL CHECK (btrim(natural_key) <> ''),
    system_of_record text NOT NULL CHECK (btrim(system_of_record) <> ''),
    owner            text NOT NULL CHECK (btrim(owner) <> ''),
    description      text NOT NULL DEFAULT '',
    created_at       timestamptz NOT NULL DEFAULT now(),
    updated_at       timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT master_entity_record_table_key UNIQUE (record_table)
);

COMMENT ON TABLE master_entity IS
    'The master entity register (H2-D1; conveyor#2784): canonical key, natural key, one system of '
    'record and owner per master entity. Global metadata shared by every tenant.';
COMMENT ON COLUMN master_entity.system_of_record IS
    'Exactly one system of record per entity; an entity naming two is refused by the gate.';

CREATE TABLE source_of_truth_matrix (
    concern          text PRIMARY KEY CHECK (btrim(concern) <> ''),
    entity           text REFERENCES master_entity (entity) ON DELETE SET NULL,
    system_of_record text NOT NULL CHECK (btrim(system_of_record) <> ''),
    consumer         text NOT NULL CHECK (btrim(consumer) <> ''),
    note             text NOT NULL DEFAULT '',
    created_at       timestamptz NOT NULL DEFAULT now(),
    updated_at       timestamptz NOT NULL DEFAULT now()
);

COMMENT ON TABLE source_of_truth_matrix IS
    'The SPEC_V2 §10.1 ownership matrix as rows (H2-D1; conveyor#2784): concern, system of '
    'record and consumer. Global metadata shared by every tenant.';

-- One system of record per entity, enforced against the register on both sides.
CREATE FUNCTION source_of_truth_matrix_one_system() RETURNS trigger
LANGUAGE plpgsql
AS $$
DECLARE
    declared text;
BEGIN
    IF NEW.entity IS NULL THEN
        RETURN NEW;
    END IF;
    SELECT system_of_record INTO declared FROM master_entity WHERE entity = NEW.entity;
    IF declared IS NOT NULL AND declared <> NEW.system_of_record THEN
        RAISE EXCEPTION 'master entity % declares system of record %, not %',
            NEW.entity, declared, NEW.system_of_record
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER source_of_truth_matrix_entity_system
    BEFORE INSERT OR UPDATE OF entity, system_of_record ON source_of_truth_matrix
    FOR EACH ROW EXECUTE FUNCTION source_of_truth_matrix_one_system();

CREATE FUNCTION master_entity_one_system() RETURNS trigger
LANGUAGE plpgsql
AS $$
DECLARE
    conflicting text;
BEGIN
    SELECT system_of_record INTO conflicting
      FROM source_of_truth_matrix
     WHERE entity = NEW.entity AND system_of_record <> NEW.system_of_record
     LIMIT 1;
    IF conflicting IS NOT NULL THEN
        RAISE EXCEPTION 'master entity % declares system of record %, while the matrix says %',
            NEW.entity, NEW.system_of_record, conflicting
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER master_entity_consistent_register
    BEFORE UPDATE OF system_of_record ON master_entity
    FOR EACH ROW EXECUTE FUNCTION master_entity_one_system();

CREATE TABLE identity_crosswalk (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id      uuid NOT NULL DEFAULT app_current_tenant(),
    entity         text NOT NULL REFERENCES master_entity (entity),
    record_id      text NOT NULL CHECK (btrim(record_id) <> ''),
    system         text NOT NULL
                   CHECK (system IN ('strata', 'inference_router', 'licensing', 'github',
                                     'kubernetes')),
    external_id    text NOT NULL CHECK (btrim(external_id) <> ''),
    source         text NOT NULL CHECK (btrim(source) <> ''),
    match_rule     text NOT NULL
                   CHECK (match_rule IN ('exact_id', 'pinned_reference', 'slug', 'content_hash',
                                         'provider_model_ref', 'licence_tenant_id',
                                         'repo_issue_ref', 'namespace_job_name')),
    approval_state text NOT NULL DEFAULT 'pending'
                   CHECK (approval_state IN ('pending', 'approved', 'rejected')),
    approved_by    text,
    approved_at    timestamptz,
    merged_into    text,
    created_at     timestamptz NOT NULL DEFAULT now(),
    updated_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT identity_crosswalk_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT identity_crosswalk_one_entry UNIQUE (tenant_id, entity, record_id, system),
    CONSTRAINT identity_crosswalk_approval CHECK (
        (approval_state = 'approved') = (approved_by IS NOT NULL AND approved_at IS NOT NULL)
    ),
    CONSTRAINT identity_crosswalk_merge_approval CHECK (
        merged_into IS NULL
        OR (approval_state = 'approved' AND approved_by IS NOT NULL AND approved_at IS NOT NULL)
    )
);

COMMENT ON TABLE identity_crosswalk IS
    'The cross-system identity crosswalk (H2-D2; conveyor#2784): (entity, record_id) -> '
    '(system, external_id) as a pinned reference with source, deterministic match rule and '
    'approval. No external-row payload column: a copied row is refused, and a merge needs a '
    'recorded approval. Tenant-scoped, FORCE RLS.';

CREATE INDEX identity_crosswalk_external_idx
    ON identity_crosswalk (tenant_id, system, external_id);

ALTER TABLE identity_crosswalk ENABLE ROW LEVEL SECURITY;
ALTER TABLE identity_crosswalk FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON identity_crosswalk FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- The register and ownership matrix are authored metadata, seeded like gate_kind: shared by
-- every tenant, never estate endpoints or credentials.
INSERT INTO master_entity
    (entity, family, record_table, canonical_key, natural_key, system_of_record, owner, description)
VALUES
    ('tenant', 'tenancy', 'tenant', 'id', 'slug', 'conveyor', 'platform',
     'The tenant root; natural identity is the unique slug.'),
    ('app_user', 'identity', 'app_user', 'id', 'oidc_subject', 'conveyor', 'platform',
     'The global human/agent principal; identity is the OIDC subject.'),
    ('industry', 'organisation', 'industry', 'id', 'tenant_id, key', 'conveyor', 'organisation',
     'An industry inside a tenant.'),
    ('department', 'organisation', 'department', 'id', 'tenant_id, name', 'conveyor',
     'organisation', 'A department placed inside an industry.'),
    ('position', 'organisation', 'position', 'id', 'tenant_id, title', 'conveyor',
     'organisation', 'A seeded position in the line or change chain.'),
    ('job_catalogue', 'organisation', 'job_catalogue', 'id', 'tenant_id, job_key', 'conveyor',
     'organisation', 'The editable job anatomy; releases compile it.'),
    ('job_release', 'organisation', 'job_release', 'id',
     'tenant_id, job_id, release_hash', 'conveyor', 'organisation',
     'An immutable job release pinned by its release hash.'),
    ('portfolio', 'programme', 'portfolio', 'id', 'tenant_id, key', 'conveyor', 'programme',
     'A portfolio grouping programmes and solo projects.'),
    ('programme', 'programme', 'programme', 'id', 'tenant_id, name', 'conveyor', 'programme',
     'A programme inside a portfolio.'),
    ('project', 'programme', 'project', 'id', 'tenant_id, key', 'conveyor', 'programme',
     'The one project entity; natural key is the tenant-unique key.'),
    ('capability', 'capability', 'capability', 'id', 'tenant_id, code', 'conveyor', 'inference',
     'A capability exposed by the tenant vocabulary.'),
    ('job_binding', 'capability', 'job_binding', 'id', 'tenant_id, release_hash', 'conveyor',
     'inference', 'A position x release x executor binding pinned by release_hash.'),
    ('tool', 'tool', 'tool', 'id', 'tenant_id, toolkit_id, key', 'conveyor', 'inference',
     'One operation of a toolkit version.'),
    ('toolkit', 'tool', 'toolkit', 'id', 'tenant_id, key, toolkit_version', 'conveyor',
     'inference', 'A versioned toolkit of tool operations.'),
    ('document', 'document', 'document', 'id', 'content_hash', 'conveyor', 'knowledge',
     'A governed document row; bytes live in MinIO by content hash.'),
    ('gate_kind', 'reference_vocabulary', 'gate_kind', 'key', 'key', 'conveyor', 'platform',
     'The global approval-gate vocabulary.'),
    ('catalogue_entry', 'reference_vocabulary', 'catalogue_entry', 'id',
     'tenant_id, kind, code', 'conveyor', 'platform', 'The per-tenant vocabulary entry.'),
    ('commercial_price', 'reference_vocabulary', 'commercial_price', 'model', 'model',
     'conveyor', 'licensing', 'The global commercial price list keyed by model.'),
    ('dependency_registry', 'reference_vocabulary', 'dependency_registry', 'name', 'name',
     'conveyor', 'platform', 'The estate dependency registry.')
ON CONFLICT (entity) DO NOTHING;

INSERT INTO source_of_truth_matrix
    (concern, entity, system_of_record, consumer)
VALUES
    ('Industry, department, job, job release, knowledge layers/kinds, packs, decision policies and their tenant refinements, laya inference config, model providers, tool grants, channels, conversations/turns',
     NULL, 'conveyor', 'jobs execute on it; humans and the agent front end'),
    ('Tool estate: tool/toolkit versions, tool bindings, credential profiles, the tool_call ledger',
     'tool', 'conveyor', 'conveyor jobs through the broker; humans'),
    ('Tool backends: the coding fleet, the kag-era services, the w2v fleet and video-compiler, AHTAPol services, k8s/git APIs',
     NULL, 'each service / the cluster', 'the conveyor broker only (SPEC_V2 §11.3)'),
    ('Programme, project, WBS, board/list/card, run, approval, meeting forums and typed positions, procedure, capability, requirements/principles/ADRs, architecture artefacts and contracts, compliance reviews and waivers, maturity and skills assessments, evidence, evals/benchmark, inference ledger, decision options/policies, job bindings',
     'project', 'conveyor', 'humans; the agent front end over /mcp'),
    ('Documents/bytes',
     NULL, 'conveyor document + MinIO, written by the conveyor''s own storage adapter under tenant-separated prefixes', 'all'),
    ('Domain knowledge bytes/embeddings',
     NULL, 'strata_rag / strata_ingest', 'conveyor'),
    ('Models/inference',
     NULL, 'inference-router for text; mlx-api/modality-gateway for media; laya on the DGX host', 'conveyor'),
    ('Charging and entitlement: cost rollups, plans, licences',
     NULL, 'licenses, billing_service; the conveyor''s metering read models are computed from its own ledgers', 'conveyor'),
    ('Git/CI execution',
     NULL, 'the coding-* fleet, through the conveyor broker''s coding toolkit', 'development jobs'),
    ('Kubernetes',
     NULL, 'the cluster, through the ops toolkit', 'operations jobs'),
    ('The agent platform''s own conversations, cases, journeys and its autonomy configuration',
     NULL, 'agent', 'its own users and channels')
ON CONFLICT (concern) DO NOTHING;
