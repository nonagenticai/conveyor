-- 0266_campaign_budget_fk_and_role_check.sql — session-23 validator-deep follow-up.
--
-- 1. `campaign.budget_id` was a forward-compatible reference added by 0259 before
--    `campaign_budget` (0258) was wired; this migration binds it to the budget row with a
--    tenant-composite FK so a random or foreign-tenant budget id is refused at the database.
--    The column stays nullable (a campaign may have no budget) and the action layer validates
--    existence in the tenant before writing; `campaign.budget_set` links the campaign to its
--    budget row (`campaign.budget_id = budget.id`).
-- 2. The acceptance role-snapshot CHECKs in 0260 listed four roles and excluded the membership
--    role `kata_executor` (migration 0022). Both acceptance tables widen the CHECK to the five
--    membership roles.

ALTER TABLE campaign
    ADD CONSTRAINT campaign_budget_fk
    FOREIGN KEY (tenant_id, budget_id) REFERENCES campaign_budget (tenant_id, id);

ALTER TABLE sales_proposal_acceptance
    DROP CONSTRAINT sales_proposal_acceptance_accepted_by_role_check;
ALTER TABLE sales_proposal_acceptance
    ADD CONSTRAINT sales_proposal_acceptance_accepted_by_role_check
    CHECK (accepted_by_role IN ('owner', 'admin', 'member', 'viewer', 'kata_executor'));

ALTER TABLE sales_contract_acceptance
    DROP CONSTRAINT sales_contract_acceptance_accepted_by_role_check;
ALTER TABLE sales_contract_acceptance
    ADD CONSTRAINT sales_contract_acceptance_accepted_by_role_check
    CHECK (accepted_by_role IN ('owner', 'admin', 'member', 'viewer', 'kata_executor'));
