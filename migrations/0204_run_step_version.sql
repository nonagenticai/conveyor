-- 0204_run_step_version.sql — conveyor#2417: the run trace's checkpoint version.
--
-- `runs.checkpoints.edit` edits a checkpoint's mapped-editable field (`output`) under
-- optimistic concurrency. The checkpoint is the `run_step` attempt row on the run tree
-- (docs/plans/merqi/M5A/lifecycle-mapping.md), so the row carries its own `version`, bumped
-- on every edit and presented by the caller as `If-Match`. Additive (expand): existing rows
-- start at version 1 and every prior release's reads and writes still succeed.

ALTER TABLE run_step ADD COLUMN version bigint NOT NULL DEFAULT 1;
