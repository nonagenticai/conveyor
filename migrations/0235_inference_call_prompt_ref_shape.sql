-- 0235_inference_call_prompt_ref_shape.sql — S16's deferred contract step: the inference ledger's
-- `prompt_ref` is either NULL (a call with no compiled recipe) or a pinned `<key>@<version>`.
--
-- Expand-only (migrations/README.md "Expand/contract is mandatory"): one CHECK is added
-- `NOT VALID`, so every existing row — and the immediately prior release's writes — remain
-- schema-valid while every new or updated row is held to the shape. Nothing is rewritten,
-- dropped or narrowed, no column is added, and no grant is repeated here (apps/server's migrate
-- re-applies scripts/grants-runtime.sql after the last migration).
--
-- Accepted forms:
--   * NULL — no compiled prompt (pre-dispatch process steps, workflow nodes, eval graders,
--     audit/reviewer probes, transport callers).
--   * `^[a-z][a-z0-9_]*@[1-9][0-9]*$` — the `PromptRef` pin, the same shape 0221 puts on
--     `eval.prompt_ref`. Every current writer records this form: the copilot turn, the prompt
--     audit's own instruction, an eval's prompt subject and `agent.run`'s compiled recipe.
--   * Legacy unpinned values, only while `call_role IS NULL` (the pre-0219 release wrote no
--     `call_role`; rows it wrote are history and an application-only rollback must still be able
--     to append them):
--       - a bare prompt key (`prompt_audit`, `copilot_system`, `copilot`, `agent`, `eval_judge`);
--       - a synthetic eval/process/workflow label with a non-blank suffix
--         (`eval:<entry_action>`, `eval_judge:<...>`, `eval_audit:<metric>`,
--          `eval_audit:tier3:<case>`, `process:<key>`, `workflow:<key>`).
--     `crates/actions/src/eval/cost.rs::spend_slot` dual-reads the `eval_judge*` / `eval_audit*`
--     prefixes for these rows; keeping the values means historical cost reports price unchanged.
--     A row with `call_role` set and an unpinned ref is refused, so a current writer cannot
--     regress to a synthetic label or a bare key.
--
-- Staged contract follow-up (separate migration, after the pre-0219 release no longer runs):
-- audit the legacy rows, backfill only where the recorded `prompt_version` makes the pin
-- unambiguous (`prompt_ref = prompt_ref || '@' || prompt_version`), then
-- `ALTER TABLE inference_call VALIDATE CONSTRAINT inference_call_prompt_ref_shape` and drop the
-- legacy branch from the predicate. Synthetic labels that never named a compiled recipe stay in
-- the legacy branch or become NULL until that audit decides each class; this migration never
-- fabricates a pin for a call that did not compile one.

ALTER TABLE inference_call
    ADD CONSTRAINT inference_call_prompt_ref_shape
        CHECK (
            prompt_ref IS NULL
            OR prompt_ref ~ '^[a-z][a-z0-9_]*@[1-9][0-9]*$'
            OR (
                call_role IS NULL
                AND (
                    prompt_ref ~ '^[a-z][a-z0-9_]*$'
                    OR prompt_ref ~ '^(eval|eval_judge|eval_audit|process|workflow):[^[:space:]]+$'
                )
            )
        ) NOT VALID;
