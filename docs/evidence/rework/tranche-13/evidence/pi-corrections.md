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

4. **The record was replaced mid-run.** The `/tmp/snap-13-pre` snapshot (manifest `generated_at`
   2026-11-28T16:10:15Z, written 17:03:33Z) read T12 as `active` with `updated_at`
   2026-11-26T10:40:28Z, so the first pack draft used `--closes false` and published the closure
   review as a document. At **2026-11-28T17:04:57.486Z** the record was replaced by a copy of the
   promoted production state — the database's `base` directory carries that creation time — and the
   copy now present carries T12 as `closed` v12 with `updated_at` 2026-11-27T03:02:59Z and a
   reshaped `meta.depends_on`. **No action wrote that row on this record**: its timestamp predates
   today, this copy's audit holds no `projects.close` for T12 at any date, and the state itself
   proves a replacement — the pre-reset copy had tranches 0–6 closed and 7 authorised, this copy has
   0–3 closed, 4 authorised, 5–13 planned, which no forward-only action can produce. The only
   refused `projects.close` on 2026-11-28 carries no resource id and belongs to T14's sequence. The
   pack was rebuilt on the measured closed state with `--closes true`, `closure` and
   `closure_review`, the manifest pin moved from `active` to `closed`, and this correction replaces
   two earlier drafts — one attributing the row to a concurrent close, one to an unlogged writer.
