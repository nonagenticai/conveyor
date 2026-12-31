-- 0341_register_agent_account.sql — the approver account that agents use is registered as an agent.
--
-- The owner decides every project closure personally (decision 2026-12-30, conveyor#4616). For that
-- the record must tell a person's account from an agent's, and this account was created with the
-- default kind `human`. Only its registration changes; this migration rewrites no stored decision.
-- A tenant without this account is not touched. One account a line.
UPDATE app_user
   SET kind = 'agent', version = version + 1, updated_at = now()
 WHERE id IN (
           '01a1e8a7-8b23-76a9-9114-aafb95f7a545'
       )
   AND kind = 'human';
