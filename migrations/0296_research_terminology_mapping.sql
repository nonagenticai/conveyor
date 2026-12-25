-- 0253_research_terminology_mapping.sql — R7 of the research capability: the legal research profile's
-- terminology mapping (docs/plans/research-capability/README.md §4.3 item 10; PLAN.md § R7;
-- tracking issue #3423).
--
-- A terminology mapping is one structured cross-vocabulary link — `from` term to `to` term with
-- a relation (`exact | broader | narrower | related | not_equivalent`), the method that produced
-- it and a confidence in [0, 1]. It is anchored to one `research_claim(kind='mapping')`; the
-- claim carries the statement, the evidence links and the lifecycle (`proposed -> accepted |
-- rejected`, `accepted -> superseded`), and the reviewer is the accepting human
-- (`claim.accepted_by`, `claim.approval_id`). This table therefore has no state column of its
-- own: a mapping's state is its claim's state.
--
-- The table is immutable (append-only: the runtime grants and the trigger below refuse UPDATE
-- and DELETE) — a changed mapping is a new mapping claim. It is tenant-scoped with ENABLE + FORCE
-- RLS and tenant-composite foreign keys.
--
-- The canonical regulatory model (`research_normative_work`, `research_normative_edition`,
-- `research_recommendation`, `research_regulatory_provision`, `research_regulatory_effect`,
-- `research_mapping`) stays behind the regulatory ADR + legal-governance seat gate: none of those
-- tables is created here; the denylist (`crates/store/src/research_denylist.rs`) refuses those
-- identifiers in every research action input and profile definition, and the contract test in
-- `crates/store/tests/research_legal.rs` scans the migrations, the registry and the catalogue.
--
-- Expand-only: one new tenant-scoped table and one append-only trigger function. Forward only:
-- never edit after this slice closes (CONTRACT §2).

-- ── research_terminology_mapping — one structured mapping of a mapping claim ─────────────
CREATE TABLE research_terminology_mapping (
    id                    uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id             uuid NOT NULL DEFAULT app_current_tenant(),
    project_id            uuid NOT NULL,
    claim_id              uuid NOT NULL,
    from_vocabulary       text NOT NULL CHECK (btrim(from_vocabulary) <> ''),
    from_code             text NOT NULL CHECK (btrim(from_code) <> ''),
    from_label            text NOT NULL DEFAULT '',
    to_vocabulary         text NOT NULL CHECK (btrim(to_vocabulary) <> ''),
    to_code               text NOT NULL CHECK (btrim(to_code) <> ''),
    to_label              text NOT NULL DEFAULT '',
    relation              text NOT NULL CHECK (relation IN (
                              'exact', 'broader', 'narrower', 'related', 'not_equivalent'
                          )),
    method                text NOT NULL CHECK (btrim(method) <> ''),
    confidence            double precision NOT NULL CHECK (confidence >= 0 AND confidence <= 1),
    notes                 text NOT NULL DEFAULT '',
    created_by            uuid,
    created_at            timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_terminology_mapping_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_terminology_mapping_project_fk FOREIGN KEY (tenant_id, project_id)
        REFERENCES project (tenant_id, id),
    CONSTRAINT research_terminology_mapping_claim_fk FOREIGN KEY (tenant_id, claim_id)
        REFERENCES research_claim (tenant_id, id),
    CONSTRAINT research_terminology_mapping_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_terminology_mapping_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_terminology_mapping_claim_key UNIQUE (tenant_id, claim_id)
);
CREATE INDEX research_terminology_mapping_project_idx
    ON research_terminology_mapping (tenant_id, project_id, created_at DESC, id DESC);
CREATE INDEX research_terminology_mapping_relation_idx
    ON research_terminology_mapping (tenant_id, project_id, relation, created_at DESC, id DESC);

ALTER TABLE research_terminology_mapping ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_terminology_mapping FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_terminology_mapping FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── append-only rows: refuse UPDATE and DELETE at the database too ───────────────────────
CREATE FUNCTION refuse_research_terminology_mapping_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% on % is refused: the row is append-only, a change is a new mapping claim',
        TG_OP, TG_TABLE_NAME
        USING ERRCODE = '23514',
              HINT = 'a changed mapping is a new research.mapping_propose';
END;
$$;

CREATE TRIGGER research_terminology_mapping_immutable
    BEFORE UPDATE OR DELETE ON research_terminology_mapping
    FOR EACH ROW EXECUTE FUNCTION refuse_research_terminology_mapping_rewrite();
