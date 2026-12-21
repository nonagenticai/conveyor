-- 0237_context_manifest_anchors.sql — compiled context manifests beyond `agent.run`
-- (prompt-management follow-up; SPEC_V2 §7.7).
--
-- The manifest was introduced in 0205 anchored only to a `run`. The other three prompt callers
-- that compile through the one compiler — a copilot conversation turn, a prompt audit and an
-- eval prompt subject — now record the same manifest. Expand-only (migrations/README.md): no
-- table is created, every existing row and the immediately prior release's writes remain
-- schema-valid, and `run_context_manifest_run_unique` is kept so the prior release's
-- `ON CONFLICT (tenant_id, run_id)` keeps working unchanged.
--
-- What changes:
--
-- 1. `run_context_manifest` gains three nullable anchor columns beside `run_id`; `run_id`
--    becomes nullable so a non-run caller can omit it. The one-anchor CHECK requires exactly one
--    of the four anchor columns to be set (`num_nonnulls(...) = 1`), so an unanchored or
--    doubly-anchored manifest is refused by the database, not a Rust convention. Each anchor is
--    a tenant-composite foreign key to its own row (`(tenant_id, <anchor>) -> (tenant_id, id)`,
--    ON DELETE CASCADE), so a cross-tenant anchor is refused structurally (AP-13); the non-run
--    target tables gain the `(tenant_id, id)` unique target they did not carry, and `run` gains
--    the same target for the composite run FK beside the existing single-column run FK.
--    Partial unique indexes give one manifest per anchor (the prior release's run uniqueness is
--    the existing non-partial unique constraint, untouched).
--
-- 2. `run_context_call` gains nullable per-case eval attribution (`eval_case_id`, `eval_rep`,
--    `eval_attempt`) for an eval prompt subject's compiled call. They are all-or-none, the
--    counter ranges mirror the eval slot tables (`rep >= 0`, `attempt >= 1`), and a partial unique
--    index keeps one compiled call per `(manifest, case, rep, attempt)`. Every non-eval call
--    leaves all three NULL, which the all-or-none CHECK admits. `eval_case_id` is a
--    tenant-composite foreign key to `eval_case (tenant_id, id)` (ON DELETE CASCADE), so a
--    cross-tenant case cannot be attributed structurally (AP-13); `eval_case` gains the
--    `(tenant_id, id)` unique target. A BEFORE INSERT/UPDATE trigger refuses any eval-slot
--    column on a manifest that is not `eval_run`-anchored: a CHECK cannot look at the parent row,
--    so the guard is a trigger with SQLSTATE 23514 (the store still validates first to return the
--    typed `EvalSlotRequiresEvalRun` error).
--
-- Every new column has a named reader: `context.manifest_get` returns the anchor and each call
-- (including the eval slot fields), and `prompt_budgets.report` joins the non-run anchors.
--
-- RLS is unchanged: `run_context_manifest` and `run_context_call` already carry ENABLE + FORCE
-- and their `tenant_isolation` policies from 0205 (0205 § RLS). The new columns inherit that
-- policy; the schema-wide runtime GRANT in scripts/grants-runtime.sql already covers both
-- tables, so no grant is repeated or added here.

-- ── 1. Tenant-composite FK targets (anchor rows and eval_case) ──────────────────────────
-- The PK on `id` alone cannot back a composite `(tenant_id, id)` foreign key; these unique
-- constraints are additive and every existing row satisfies them.
ALTER TABLE conversation_turn ADD CONSTRAINT conversation_turn_tenant_id_key UNIQUE (tenant_id, id);
ALTER TABLE eval_case         ADD CONSTRAINT eval_case_tenant_id_key         UNIQUE (tenant_id, id);
ALTER TABLE eval_run          ADD CONSTRAINT eval_run_tenant_id_key          UNIQUE (tenant_id, id);
ALTER TABLE prompt_audit      ADD CONSTRAINT prompt_audit_tenant_id_key      UNIQUE (tenant_id, id);
ALTER TABLE run               ADD CONSTRAINT run_tenant_id_key               UNIQUE (tenant_id, id);

-- ── 2. run_context_manifest: four anchor kinds, exactly one set ──────────────────────────
ALTER TABLE run_context_manifest
    ADD COLUMN conversation_turn_id uuid,
    ADD COLUMN eval_run_id          uuid,
    ADD COLUMN prompt_audit_id      uuid;

ALTER TABLE run_context_manifest ALTER COLUMN run_id DROP NOT NULL;

ALTER TABLE run_context_manifest
    ADD CONSTRAINT run_context_manifest_one_anchor
        CHECK (num_nonnulls(run_id, conversation_turn_id, eval_run_id, prompt_audit_id) = 1),
    ADD CONSTRAINT run_context_manifest_turn_fk
        FOREIGN KEY (tenant_id, conversation_turn_id)
        REFERENCES conversation_turn (tenant_id, id) ON DELETE CASCADE,
    ADD CONSTRAINT run_context_manifest_eval_run_fk
        FOREIGN KEY (tenant_id, eval_run_id)
        REFERENCES eval_run (tenant_id, id) ON DELETE CASCADE,
    ADD CONSTRAINT run_context_manifest_prompt_audit_fk
        FOREIGN KEY (tenant_id, prompt_audit_id)
        REFERENCES prompt_audit (tenant_id, id) ON DELETE CASCADE,
    ADD CONSTRAINT run_context_manifest_run_tenant_fk
        FOREIGN KEY (tenant_id, run_id)
        REFERENCES run (tenant_id, id) ON DELETE CASCADE;

-- One manifest per non-run anchor. Partial indexes (WHERE the anchor is set) let the NULL
-- columns of the other anchor kinds coexist freely.
CREATE UNIQUE INDEX run_context_manifest_turn_unique
    ON run_context_manifest (tenant_id, conversation_turn_id)
    WHERE conversation_turn_id IS NOT NULL;
CREATE UNIQUE INDEX run_context_manifest_eval_run_unique
    ON run_context_manifest (tenant_id, eval_run_id)
    WHERE eval_run_id IS NOT NULL;
CREATE UNIQUE INDEX run_context_manifest_prompt_audit_unique
    ON run_context_manifest (tenant_id, prompt_audit_id)
    WHERE prompt_audit_id IS NOT NULL;

-- ── 3. run_context_call: per-case eval slot attribution ──────────────────────────────────
ALTER TABLE run_context_call
    ADD COLUMN eval_case_id uuid,
    ADD COLUMN eval_rep     int,
    ADD COLUMN eval_attempt int;

ALTER TABLE run_context_call
    ADD CONSTRAINT run_context_call_eval_slot_all_or_none
        CHECK (
            (eval_case_id IS NULL AND eval_rep IS NULL AND eval_attempt IS NULL)
            OR
            (eval_case_id IS NOT NULL AND eval_rep IS NOT NULL AND eval_attempt IS NOT NULL)
        ),
    ADD CONSTRAINT run_context_call_eval_rep_check
        CHECK (eval_rep IS NULL OR eval_rep >= 0),
    ADD CONSTRAINT run_context_call_eval_attempt_check
        CHECK (eval_attempt IS NULL OR eval_attempt >= 1),
    ADD CONSTRAINT run_context_call_eval_case_fk
        FOREIGN KEY (tenant_id, eval_case_id)
        REFERENCES eval_case (tenant_id, id) ON DELETE CASCADE;

-- An eval slot is only valid on an eval-run-anchored manifest. A CHECK cannot read the parent
-- row, so this BEFORE trigger is the structural backstop for a raw writer; the store checks the
-- same invariant first and returns the typed `EvalSlotRequiresEvalRun` error instead.
CREATE FUNCTION run_context_call_eval_slot_anchor_guard() RETURNS trigger
LANGUAGE plpgsql
AS $$
BEGIN
    IF NEW.eval_case_id IS NOT NULL
       OR NEW.eval_rep IS NOT NULL
       OR NEW.eval_attempt IS NOT NULL THEN
        IF NOT EXISTS (
            SELECT 1
              FROM run_context_manifest m
             WHERE m.tenant_id = NEW.tenant_id
               AND m.id = NEW.manifest_id
               AND m.eval_run_id IS NOT NULL
        ) THEN
            RAISE EXCEPTION
                'eval slot columns require an eval_run-anchored manifest (manifest %, tenant %)',
                NEW.manifest_id, NEW.tenant_id
                USING ERRCODE = '23514',
                      CONSTRAINT = 'run_context_call_eval_slot_anchor';
        END IF;
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER run_context_call_eval_slot_anchor
    BEFORE INSERT OR UPDATE OF eval_case_id, eval_rep, eval_attempt, manifest_id
    ON run_context_call
    FOR EACH ROW EXECUTE FUNCTION run_context_call_eval_slot_anchor_guard();

-- One compiled call per eval slot in one eval run's manifest. `manifest_id` is already scoped
-- by `tenant_id` and unique per eval run (`run_context_manifest_eval_run_unique`).
CREATE UNIQUE INDEX run_context_call_eval_slot_unique
    ON run_context_call (tenant_id, manifest_id, eval_case_id, eval_rep, eval_attempt)
    WHERE eval_case_id IS NOT NULL;
