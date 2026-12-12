-- R09 (conveyor#1979): the typed evidence ledger — the five tables that move a dossier from the
-- content-addressed document to authoritative rows (B04 § Five typed tables,
-- docs/plans/blog/R09-typed-evidence.md).
--
-- Expand-only: new tables, indexes and constraints; no drop or rename (migrations/README.md).
-- Every row carries `tenant_id uuid NOT NULL DEFAULT app_current_tenant()` and a cascade FK to
-- `tenant`, and every table is ENABLE/FORCE ROW LEVEL SECURITY with the `tenant_isolation` policy
-- on `app_current_tenant()` (the 0156 pattern, copied deliberately). An INSERT with no tenant
-- scope therefore fails: `app_current_tenant()` is NULL, so the NOT NULL default and the WITH
-- CHECK both refuse it. RLS is the backstop for row access, but it is NOT sufficient for
-- references: PostgreSQL's foreign-key checks bypass RLS, so an FK could otherwise name a row
-- the inserting tenant can never see (and a referenced-row delete would then cascade into it).
-- Every reference to `blog_claim` below is therefore tenant-scoped by a COMPOSITE foreign key on
-- `(tenant_id, claim_id)` against `blog_claim (tenant_id, id)`, and every unique key that
-- includes `claim_id` carries `tenant_id`. The store's reads and writes also carry an explicit
-- `tenant_id`.
--
-- Idempotency is the unique key, not the row id (R09 target design): a repeat merge re-inserts
-- the same (tenant, dossier, stable id) and the store writes `ON CONFLICT DO NOTHING`
-- (`crates/store/src/blog_evidence.rs`). `dossier_id` is the content-addressed dossier identity —
-- the UUIDv5 over the tenant and the canonical dossier's sha256 that the merge computes, stored as
-- text and NEVER the article slug. `dossier_slug` carries the human article slug for lookup, and
-- `document_id` names the stored export document the rows were merged with when one was written in
-- the same transaction (nullable: a row can outlive the document row). `dossier_sha256` records the
-- exact dossier bytes that first wrote the row; evidence rows are never rewritten by a later merge.
--
-- No GRANT is issued here: the `migrate` init container re-applies `scripts/grants-runtime.sql`
-- after the last migration (migrations/README.md), and that file names the five tables.

CREATE TABLE blog_claim (
    id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id      uuid NOT NULL DEFAULT app_current_tenant(),
    dossier_id     text NOT NULL,     -- content-addressed UUIDv5 (tenant + sha256), never the slug
    dossier_slug   text NOT NULL,     -- the human article slug, for lookup
    dossier_sha256 text NOT NULL,
    document_id    uuid,              -- the stored export document, when one was written
    stable_id      text NOT NULL,     -- c07, the deterministic content id merge assigns
    ordinal        integer NOT NULL,
    claim_text     text NOT NULL,
    source_id      text,              -- NULL = a conveyor claim
    chapters       text[],            -- required when source_id is not null (validator rule)
    pages          text,              -- required when source_id is not null (validator rule)
    quote          text,
    quote_page     integer,           -- required when quote is not null (validator rule)
    created_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT blog_claim_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT blog_claim_dossier_stable UNIQUE (tenant_id, dossier_id, stable_id),
    -- The target a tenant-scoped composite FK needs; the row id alone is not tenant-safe.
    CONSTRAINT blog_claim_tenant_id UNIQUE (tenant_id, id)
);

CREATE TABLE blog_artefact (
    id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    claim_id      uuid NOT NULL,
    kind          text NOT NULL,      -- repo_path | pull_request | migration | metric | deployment
    ref           text NOT NULL,
    observed_date date NOT NULL,
    note          text,
    created_at    timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT blog_artefact_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    -- Tenant-scoped: an artefact may only evidence a claim of its own tenant, and a delete of
    -- that claim cascades only into its own tenant's rows.
    CONSTRAINT blog_artefact_claim_tenant_fk FOREIGN KEY (tenant_id, claim_id)
        REFERENCES blog_claim (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT blog_artefact_claim_kind_ref UNIQUE (tenant_id, claim_id, kind, ref)
);

CREATE TABLE blog_open_question (
    id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id      uuid NOT NULL DEFAULT app_current_tenant(),
    dossier_id     text NOT NULL,     -- content-addressed UUIDv5 (tenant + sha256), never the slug
    dossier_slug   text NOT NULL,     -- the human article slug, for lookup
    dossier_sha256 text NOT NULL,
    document_id    uuid,              -- the stored export document, when one was written
    stable_id      text NOT NULL,
    question_text  text NOT NULL,
    status         text NOT NULL DEFAULT 'open',   -- open | resolved | waived
    created_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT blog_open_question_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT blog_open_question_dossier_stable UNIQUE (tenant_id, dossier_id, stable_id)
);

CREATE TABLE blog_article_evidence (
    id           uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id    uuid NOT NULL DEFAULT app_current_tenant(),
    article_slug text NOT NULL,
    claim_id     uuid NOT NULL,
    beat         text NOT NULL,       -- claim | classical | transfer | mechanism | evidence | ...
    created_at   timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT blog_article_evidence_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    -- Tenant-scoped; no cascade, the delete semantics are unchanged.
    CONSTRAINT blog_article_evidence_claim_tenant_fk FOREIGN KEY (tenant_id, claim_id)
        REFERENCES blog_claim (tenant_id, id),
    CONSTRAINT blog_article_evidence_beat UNIQUE (tenant_id, article_slug, claim_id, beat)
);

CREATE TABLE blog_review (
    id                uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id         uuid NOT NULL DEFAULT app_current_tenant(),
    dossier_id        text NOT NULL,  -- content-addressed UUIDv5 (tenant + sha256), never the slug
    dossier_slug      text NOT NULL,  -- the human article slug, for lookup
    article_slug      text NOT NULL,
    checklist_version text NOT NULL,
    dossier_sha256    text NOT NULL,  -- the exact dossier bytes reviewed
    document_id       uuid,           -- the stored export document, when one was written
    reviewer          text NOT NULL,
    verdict           text NOT NULL,  -- pass | fail | waived
    findings          jsonb NOT NULL DEFAULT '[]'::jsonb,  -- per §13 row: check, verdict, evidence
    created_at        timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT blog_review_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT blog_review_certify UNIQUE
        (tenant_id, article_slug, checklist_version, dossier_sha256)
);

-- The cross-article reads R09 adds: a claim by its source, by its stable id, and an article's
-- claims through its evidence rows. article_slug is also the second column of both article
-- tables' unique keys, so those unique indexes already serve the article prefix; the explicit
-- article indexes below keep the read named.
CREATE INDEX blog_claim_source ON blog_claim (tenant_id, source_id)
    WHERE source_id IS NOT NULL;
CREATE INDEX blog_claim_stable ON blog_claim (tenant_id, stable_id);
CREATE INDEX blog_open_question_stable ON blog_open_question (tenant_id, stable_id);
CREATE INDEX blog_article_evidence_article ON blog_article_evidence (tenant_id, article_slug);
CREATE INDEX blog_review_article ON blog_review (tenant_id, article_slug);

ALTER TABLE blog_claim ENABLE ROW LEVEL SECURITY;
ALTER TABLE blog_claim FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON blog_claim FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE blog_artefact ENABLE ROW LEVEL SECURITY;
ALTER TABLE blog_artefact FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON blog_artefact FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE blog_open_question ENABLE ROW LEVEL SECURITY;
ALTER TABLE blog_open_question FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON blog_open_question FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE blog_article_evidence ENABLE ROW LEVEL SECURITY;
ALTER TABLE blog_article_evidence FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON blog_article_evidence FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE blog_review ENABLE ROW LEVEL SECURITY;
ALTER TABLE blog_review FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON blog_review FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
