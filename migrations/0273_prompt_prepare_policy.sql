-- Expand-only: a recipe-level preparation policy (SPEC_V2 §7.7). An empty object is the
-- default `auto` policy: deterministic validation/pruning first, a laya decision when the
-- tenant authored a `prompt_prepare` policy, and agent compaction for a part still over
-- budget. Existing versions keep the column default and therefore the default policy.
ALTER TABLE prompt ADD COLUMN IF NOT EXISTS prepare jsonb NOT NULL DEFAULT '{}'::jsonb;
