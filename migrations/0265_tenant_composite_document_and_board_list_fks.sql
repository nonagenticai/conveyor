-- 0265_tenant_composite_document_and_board_list_fks.sql — session-23 validator-deep follow-up.
--
-- Forward only (0260/0261 are not edited):
--
--   1. 0260's four document references (`sales_quote.basis_document_id`,
--      `sales_document_template.document_id`, `sales_proposal_acceptance.document_id`,
--      `sales_contract_acceptance.document_id`) were single-column FKs to `document(id)`, the
--      same cross-tenant defect 0264 fixed for 0259. They become tenant-composite FKs
--      `(tenant_id, x) -> document(tenant_id, id)`. The backing unique key
--      `document_tenant_id_key UNIQUE (tenant_id, id)` is added by 0261 and 0264; this migration
--      creates it idempotently if absent so it is safe in isolation.
--   2. 0261's `discovery_record.board_id` and `list_id` carried no foreign key at all. They gain
--      tenant-composite FKs to `board(tenant_id, id)` and `list(tenant_id, id)` after creating
--      the additive `(tenant_id, id)` unique keys those parents need.

DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'document_tenant_id_key') THEN
        ALTER TABLE document ADD CONSTRAINT document_tenant_id_key UNIQUE (tenant_id, id);
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'board_tenant_id_key') THEN
        ALTER TABLE board ADD CONSTRAINT board_tenant_id_key UNIQUE (tenant_id, id);
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'list_tenant_id_key') THEN
        ALTER TABLE list ADD CONSTRAINT list_tenant_id_key UNIQUE (tenant_id, id);
    END IF;
END $$;

ALTER TABLE sales_quote DROP CONSTRAINT sales_quote_basis_document_fk;
ALTER TABLE sales_quote
    ADD CONSTRAINT sales_quote_basis_document_fk
    FOREIGN KEY (tenant_id, basis_document_id) REFERENCES document (tenant_id, id);

ALTER TABLE sales_document_template DROP CONSTRAINT sales_document_template_document_fk;
ALTER TABLE sales_document_template
    ADD CONSTRAINT sales_document_template_document_fk
    FOREIGN KEY (tenant_id, document_id) REFERENCES document (tenant_id, id);

ALTER TABLE sales_proposal_acceptance DROP CONSTRAINT sales_proposal_acceptance_document_fk;
ALTER TABLE sales_proposal_acceptance
    ADD CONSTRAINT sales_proposal_acceptance_document_fk
    FOREIGN KEY (tenant_id, document_id) REFERENCES document (tenant_id, id);

ALTER TABLE sales_contract_acceptance DROP CONSTRAINT sales_contract_acceptance_document_fk;
ALTER TABLE sales_contract_acceptance
    ADD CONSTRAINT sales_contract_acceptance_document_fk
    FOREIGN KEY (tenant_id, document_id) REFERENCES document (tenant_id, id);

ALTER TABLE discovery_record
    ADD CONSTRAINT discovery_record_board_fk
    FOREIGN KEY (tenant_id, board_id) REFERENCES board (tenant_id, id);

ALTER TABLE discovery_record
    ADD CONSTRAINT discovery_record_list_fk
    FOREIGN KEY (tenant_id, list_id) REFERENCES list (tenant_id, id);
