-- 0256_crm_typed_links.sql — WP-M6 (C2): the typed lead/card <-> contact/company relation.
--
-- Scope: one new tenant-scoped table, `lead_link`, recording that a `crm_lead` card is linked
-- to a `contact` or a `company` record. The relation is typed (the target is either a contact
-- row or a company row, never a polymorphic untyped edge) and rides the 0247 sales pipeline
-- conventions:
--
--   * tenant-composite FKs `(tenant_id, contact_id) -> contact (tenant_id, id)` and
--     `(tenant_id, company_id) -> company (tenant_id, id)` so a link cannot cross tenants;
--   * the lead card FK follows the 0247 card convention (single-column FK to `card (id)` plus
--     an explicit tenant-scoped card-type check in the action layer);
--   * ENABLE + FORCE row-level security and one `tenant_isolation` policy on
--     `app_current_tenant()`; every store query also binds `tenant_id` explicitly;
--   * unique active slots: one link per (tenant, lead card, contact) and per
--     (tenant, lead card, company), plus at most one primary contact and one primary company per
--     lead card (partial unique indexes `lead_link_primary_contact_key` and
--     `lead_link_primary_company_key`);
--   * a shape CHECK requires exactly one of `contact_id` / `company_id`.
--
-- The action layer (`contact.link_lead` / `contact.lead_links`) verifies the lead card's
-- `crm_lead` type and the target record's `crm_contact` / `crm_company` card type inside the
-- caller's tenant before writing, and `opportunity.create` validates that every supplied
-- `company_id` / `contact_id` is linked to the lead card through this table.
--
-- Expand-only: one new table, its indexes and constraints only. No existing table is altered,
-- dropped or renamed and no RLS policy is changed. The schema-wide runtime grant in
-- `scripts/grants-runtime.sql` (re-applied after every migration) covers the new table; no
-- GRANT/REVOKE statement is written here.

CREATE TABLE lead_link (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    lead_card_id  uuid NOT NULL,
    contact_id    uuid,
    company_id    uuid,
    relation      text NOT NULL DEFAULT 'associated'
                  CHECK (relation IN ('associated')),
    is_primary    boolean NOT NULL DEFAULT false,
    created_by    uuid,
    created_at    timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT lead_link_exactly_one_target
        CHECK ((contact_id IS NOT NULL) <> (company_id IS NOT NULL)),
    CONSTRAINT lead_link_unique_contact_slot
        UNIQUE (tenant_id, lead_card_id, contact_id),
    CONSTRAINT lead_link_unique_company_slot
        UNIQUE (tenant_id, lead_card_id, company_id),
    CONSTRAINT lead_link_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT lead_link_lead_card_fk
        FOREIGN KEY (lead_card_id) REFERENCES card (id),
    CONSTRAINT lead_link_contact_fk
        FOREIGN KEY (tenant_id, contact_id)
        REFERENCES contact (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT lead_link_company_fk
        FOREIGN KEY (tenant_id, company_id)
        REFERENCES company (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT lead_link_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id)
);

-- At most one primary contact slot and one primary company slot per lead card.
CREATE UNIQUE INDEX lead_link_primary_contact_key
    ON lead_link (tenant_id, lead_card_id)
    WHERE is_primary AND contact_id IS NOT NULL;
CREATE UNIQUE INDEX lead_link_primary_company_key
    ON lead_link (tenant_id, lead_card_id)
    WHERE is_primary AND company_id IS NOT NULL;
CREATE INDEX lead_link_lead_idx
    ON lead_link (tenant_id, lead_card_id, created_at DESC, id);
CREATE INDEX lead_link_contact_idx
    ON lead_link (tenant_id, contact_id, created_at DESC, id)
    WHERE contact_id IS NOT NULL;
CREATE INDEX lead_link_company_idx
    ON lead_link (tenant_id, company_id, created_at DESC, id)
    WHERE company_id IS NOT NULL;

ALTER TABLE lead_link ENABLE ROW LEVEL SECURITY;
ALTER TABLE lead_link FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON lead_link FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
