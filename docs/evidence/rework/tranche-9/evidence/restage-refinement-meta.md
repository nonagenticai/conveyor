# Evidence — tranche-9 refinement re-written

Writes the v4 refinement re-estimate (S20 7/5/6/5, S21 9/6/7/8, S18 9/6/9/13; the S20→S21→S18
order; each member's measured open-package count) onto the re-created `refinement` cadence row,
with `--if-match`. The counts are re-measured against the rebuilt record's snapshot where the
record differs (S21 is `closed` in production; the factory reopens it before its rework).
