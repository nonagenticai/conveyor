-- 0339_register_agent_account.sql — the approver account that agents use is registered as an agent.
--
-- Owner decision 2026-12-30 (conveyor#4616): an account used by an agent never counts as a person.
-- The account was created with the default kind `human`. Only its registration changes: the
-- decisions already stored under it keep the label they were stored with. Tenants without this
-- account are not touched. One account a line.
UPDATE app_user
   SET kind = 'agent', version = version + 1, updated_at = now()
 WHERE id IN (
           '01a1e8a7-8b23-76a9-9114-aafb95f7a545'
       )
   AND kind = 'human';
