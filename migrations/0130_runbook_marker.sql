-- 0130_runbook_marker.sql — the runbook marker on a procedure (issue #1388, U9 P2).
--
-- SPEC_V2 §9.2: a runbook is a published procedure whose steps are k8s/git actions with gates,
-- and the incident triage takes a `runbook_procedure_id`. Nothing could answer which published
-- procedures are runbooks: the procedure columns carried no marker. This adds the marker the
-- `runbooks.mark` write sets and `runbooks.list` reads (published rows only).
--
-- Forward only: never edited after this slice closes (CONTRACT §2).
ALTER TABLE procedure
    ADD COLUMN runbook boolean NOT NULL DEFAULT false;
