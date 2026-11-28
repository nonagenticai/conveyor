# Corrections made while writing the readiness rows

Four measurements corrected the work and are recorded rather than hidden:

1. **`cadences.update` needs If-Match.** The first update calls were refused `412` without it; both
   were re-run with `--if-match` and the read-back action `cadences.list`. The writes had applied on
   the refused attempt, so the verified re-run used the row's current version.
2. **The document links belong at the top level of the cadence meta.** The first `documents` block
   was placed inside `pi_plan`; the readiness assertion reads `meta.documents`, so it was moved to
   the top level and the update re-run (version 6). The tr9 shape is the reference.
3. **The PI bodies must carry the standard's sections.** `documents.compose` refused the first
   PI-plan body (`Plan`, `WSJF order`, `Dependencies`, `Backlog refinement` missing) and the first
   PI-objectives body was rewritten to `Objectives`, `Business value`, `Measurement`, `Evidence`,
   `Risks`, `Links` before it was composed.

Each correction is the action's own refusal, not a guess; the final rows are the read-backed ones.

4. **The record changed mid-run.** The first readiness snapshot (2026-11-28T16:10Z) read T12 as
   `active` with `updated_at` 2026-11-26T10:40Z, so the first pack draft used `--closes false` and
   published the closure review as a document. Between that snapshot and the later one the row became
   `closed` v12 with `updated_at` 2026-11-27T03:02:59Z and a reshaped `meta.depends_on`. **No
   action audit row binds the change to an act or actor**: the only **refused** `projects.close` on
   2026-11-28 carries no resource id and no subject, and the 17:12:09Z success belongs to T14. The act is
   undetermined. The pack was rebuilt on the measured closed state with
   `--closes true`, `closure` and `closure_review`, the manifest pin moved from `active` to
   `closed`, and a second correction removed an earlier draft's false attribution of the write to
   the refused close. Fresh validators caught both; each re-measurement confirmed the correction.
