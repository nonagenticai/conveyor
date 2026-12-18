-- 0218_prune_fk_safety.sql — make `run.prune` able to delete a terminal run with its evidence.
--
-- `run.prune` (crates/store/src/prune.rs) deletes terminal runs older than 180 days in one
-- transaction. Every terminal root run writes `work_package_memory`, and the surviving FKs
-- from that evidence and from the run tree were NO ACTION, so the delete failed on the first
-- referencing row and the daily retention job never reclaimed a run in practice.
--
-- Expand-only: no column is dropped or renamed, nullable columns stay nullable, and the
-- prior release's writes keep working. Surviving evidence rows are detached (SET NULL); the
-- run's own execution rows (`run_step`) cascade.
--
-- `coach_interruption_cause` (0091) required `trigger_kind = 'failed_run'` iff
-- `failed_run_id IS NOT NULL`. A pruned failed run detaches `failed_run_id` while the row keeps
-- `trigger_kind = 'failed_run'` (what caused the interruption is history), so the check is
-- relaxed to forbid only the reverse — a non-run trigger borrowing a run id.

-- ── work_package_memory.run_id: detach, never delete the card's memory ───────────────────
-- The column is nullable (0020); a run's memory is the card's record and outlives the run.
ALTER TABLE work_package_memory DROP CONSTRAINT IF EXISTS work_package_memory_run_fk;
ALTER TABLE work_package_memory ADD CONSTRAINT work_package_memory_run_fk
    FOREIGN KEY (run_id) REFERENCES run (id) ON DELETE SET NULL;
CREATE INDEX work_package_memory_run_idx
    ON work_package_memory (tenant_id, run_id)
    WHERE run_id IS NOT NULL;

-- ── decision: detach the run / step links; a decision is an audit record ─────────────────
-- Both columns are nullable (0099).
ALTER TABLE decision ALTER COLUMN run_id DROP NOT NULL;
ALTER TABLE decision ALTER COLUMN run_step_id DROP NOT NULL;
ALTER TABLE decision DROP CONSTRAINT IF EXISTS decision_run_fk;
ALTER TABLE decision ADD CONSTRAINT decision_run_fk
    FOREIGN KEY (run_id) REFERENCES run (id) ON DELETE SET NULL;
ALTER TABLE decision DROP CONSTRAINT IF EXISTS decision_run_step_fk;
ALTER TABLE decision ADD CONSTRAINT decision_run_step_fk
    FOREIGN KEY (run_step_id) REFERENCES run_step (id) ON DELETE SET NULL;
CREATE INDEX decision_run_idx
    ON decision (tenant_id, run_id)
    WHERE run_id IS NOT NULL;
-- `decision_run_step_idx` already exists (0099) on (tenant_id, run_step_id, created_at DESC).

-- ── run_annotation: detach from the pruned run / step; the annotation survives ───────────
-- Both columns were NOT NULL (0159); a surviving annotation has no run to point at once the
-- run is pruned, so the columns become nullable and the FKs detach.
ALTER TABLE run_annotation ALTER COLUMN run_id DROP NOT NULL;
ALTER TABLE run_annotation ALTER COLUMN run_step_id DROP NOT NULL;
ALTER TABLE run_annotation DROP CONSTRAINT IF EXISTS run_annotation_run_fk;
ALTER TABLE run_annotation ADD CONSTRAINT run_annotation_run_fk
    FOREIGN KEY (run_id) REFERENCES run (id) ON DELETE SET NULL;
ALTER TABLE run_annotation DROP CONSTRAINT IF EXISTS run_annotation_run_step_fk;
ALTER TABLE run_annotation ADD CONSTRAINT run_annotation_run_step_fk
    FOREIGN KEY (run_step_id) REFERENCES run_step (id) ON DELETE SET NULL;
-- `run_annotation_run_idx` and `run_annotation_step_idx` already exist (0159).

-- ── coach_interruption: detach the failed run; the interruption history survives ─────────
-- 0091 already dropped NOT NULL; the check is relaxed for a detached failed run.
ALTER TABLE coach_interruption ALTER COLUMN failed_run_id DROP NOT NULL;
ALTER TABLE coach_interruption DROP CONSTRAINT IF EXISTS coach_interruption_run_fk;
ALTER TABLE coach_interruption ADD CONSTRAINT coach_interruption_run_fk
    FOREIGN KEY (failed_run_id) REFERENCES run (id) ON DELETE SET NULL;
ALTER TABLE coach_interruption DROP CONSTRAINT IF EXISTS coach_interruption_cause;
ALTER TABLE coach_interruption ADD CONSTRAINT coach_interruption_cause
    CHECK (trigger_kind = 'failed_run' OR failed_run_id IS NULL);
CREATE INDEX coach_interruption_failed_run_idx
    ON coach_interruption (tenant_id, failed_run_id)
    WHERE failed_run_id IS NOT NULL;

-- ── run tree: parent and workflow step detach instead of blocking the parent's prune ─────
ALTER TABLE run DROP CONSTRAINT IF EXISTS run_parent_fk;
ALTER TABLE run ADD CONSTRAINT run_parent_fk
    FOREIGN KEY (parent_run_id) REFERENCES run (id) ON DELETE SET NULL;
ALTER TABLE run DROP CONSTRAINT IF EXISTS run_workflow_step_fk;
ALTER TABLE run ADD CONSTRAINT run_workflow_step_fk
    FOREIGN KEY (workflow_step_id) REFERENCES run_step (id) ON DELETE SET NULL;
CREATE INDEX run_parent_run_idx
    ON run (tenant_id, parent_run_id)
    WHERE parent_run_id IS NOT NULL;
CREATE INDEX run_workflow_step_idx
    ON run (tenant_id, workflow_step_id)
    WHERE workflow_step_id IS NOT NULL;

-- ── run_step: an execution row belongs to its run and goes with it ───────────────────────
ALTER TABLE run_step DROP CONSTRAINT IF EXISTS run_step_run_fk;
ALTER TABLE run_step ADD CONSTRAINT run_step_run_fk
    FOREIGN KEY (run_id) REFERENCES run (id) ON DELETE CASCADE;
-- `run_step_run_idx` (0015) already covers (tenant_id, run_id, position).
