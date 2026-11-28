# Corrections made while writing the readiness rows

Three corrections were made and are recorded rather than hidden:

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
