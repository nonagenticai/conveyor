-- 0166_tools_publish_gate.sql — carry a tenant's publication policy to `tools.publish` (#1811).
--
-- SPEC_V2 §11.6 and T15 D1 name the publication action and its approval gate `tools.publish`.
-- The implementation registered and read `tool_authoring.publish` instead, so a tenant's
-- documented `tools.publish` approval_policy row was never read and the human default hid it.
-- The rename lands in code; this carries the policy row a tenant already holds to the new key.
--
-- The policy table is FORCE RLS and `conveyor_migrate` is NOBYPASSRLS, so FORCE is lifted for the
-- one statement (the 0149 pattern) and restored. A tenant that already holds the new key keeps
-- it: the UPDATE skips that tenant's old row rather than colliding on the (tenant_id, action)
-- primary key.

ALTER TABLE approval_policy NO FORCE ROW LEVEL SECURITY;

UPDATE approval_policy AS old
   SET action = 'tools.publish'
 WHERE old.action = 'tool_authoring.publish'
   AND NOT EXISTS (
       SELECT 1
         FROM approval_policy AS new
        WHERE new.tenant_id = old.tenant_id
          AND new.action = 'tools.publish'
   );

-- A tenant that held both keys keeps its new row; the old row left by the skip above is inert
-- (no registry action carries the name), so the migration removes it rather than leaving a
-- policy the gate can never read.
DELETE FROM approval_policy WHERE action = 'tool_authoring.publish';

ALTER TABLE approval_policy FORCE ROW LEVEL SECURITY;
