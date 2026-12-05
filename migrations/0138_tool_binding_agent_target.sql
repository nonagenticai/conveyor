-- 0138 — the agent is a grant target, and the dead per-agent tool slot is dropped.
--
-- `tool_binding` (0055) named a durable job binding or a single run. The runs that exist name
-- neither: 663 of 665 live runs are `RunKind::project` with no `job_binding_id`, and a run that
-- names a `capability_agent` has its executor but no way to reach that executor's tools. This
-- migration makes the agent the third target, so one durable grant reaches every run the agent
-- executes, resolved by `store::tool::resolve`/`bound_tools` for any run kind.
--
-- `capability_agent.toolset` (0035:202) is dropped in the same migration. It was written by the
-- catalogue seeder, exercised by a store test and read by no executor code; measured 2026-12-05
-- it was `'{}'` on all 249 rows. A second grant mechanism that nothing reads is debt, and keeping
-- it invites the next session to populate a dead column.

ALTER TABLE tool_binding ADD COLUMN capability_agent_id uuid;

ALTER TABLE tool_binding
    ADD CONSTRAINT tool_binding_agent_fk
        FOREIGN KEY (capability_agent_id) REFERENCES capability_agent (id) ON DELETE CASCADE;

-- Exactly one grant target: a job binding (the durable job path), a single run (one-off work), or
-- an agent (every run that agent executes). The three-way CASE keeps the expression immutable.
ALTER TABLE tool_binding DROP CONSTRAINT tool_binding_one_target;
ALTER TABLE tool_binding
    ADD CONSTRAINT tool_binding_one_target
        CHECK (
            (CASE WHEN job_binding_id IS NOT NULL THEN 1 ELSE 0 END)
          + (CASE WHEN run_id IS NOT NULL THEN 1 ELSE 0 END)
          + (CASE WHEN capability_agent_id IS NOT NULL THEN 1 ELSE 0 END) = 1
        );

CREATE UNIQUE INDEX tool_binding_agent_toolkit_key
    ON tool_binding (tenant_id, capability_agent_id, toolkit_id)
    WHERE capability_agent_id IS NOT NULL;

-- The dead slot. `process_seed::ensure_agents` wrote it from `named.yaml`; no executor read it.
ALTER TABLE capability_agent DROP COLUMN toolset;

-- Every agent installed before this migration gets its principal. The create paths (the action and
-- the catalogue seeder) mint new ones; this is the backfill for the rows already in the estate.
INSERT INTO app_user (oidc_subject, display_name, kind)
SELECT 'agent:' || a.tenant_id::text || ':' || a.key, a.key, 'agent'
  FROM capability_agent a
ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL DO NOTHING;
