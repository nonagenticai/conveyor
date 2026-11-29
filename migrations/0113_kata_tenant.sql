-- 0113_kata_tenant.sql — the kata loop runs in its own tenant, and a kata pins the tenant it
-- coaches (SPEC_V2 §6.3, D45, D-T5-6; conveyor#975).
--
-- The improvement loop's rows are written under tenant `kata`: its approvals, autonomy policy,
-- budgets and tool bindings are that tenant's, so a kata never inherits the coached tenant's
-- write scope. The coached tenant is a PINNED REFERENCE on the kata — not a scope switch and
-- not a cross-tenant write.
--
-- The tenant row is platform data (`tenant` has no RLS), so an idempotent INSERT is the whole
-- provisioning step. `target_tenant_id` is nullable: every kata opened before this slice stays
-- valid, and a kata that pins no target (the coach's pre-P4 path) is a shape the schema allows.
--
-- Column only on `kata`: the table's existing tenant policy and table-level grants cover the
-- new column, so no RLS or grant change is made here. The reference has NO ACTION on delete on
-- purpose: a pinned target is evidence, and deleting the coached tenant must not silently
-- unpin it. Forward only: never edited after this slice closes (CONTRACT §2).

INSERT INTO tenant (slug, name)
VALUES ('kata', 'Kata improvement loop')
ON CONFLICT (slug) DO NOTHING;

ALTER TABLE kata
    ADD COLUMN target_tenant_id uuid;

ALTER TABLE kata
    ADD CONSTRAINT kata_target_tenant_fk FOREIGN KEY (target_tenant_id) REFERENCES tenant (id);
