# Evidence — tranche-9 readiness re-staged: pi cadence

Re-creates the `pi` cadence row at `period='tranche-9'` on the replay record after the 2026-11-28
rebuild from production wiped the earlier staging (id `01a222b4-5097-…` no longer exists). The row
carries `meta.tranche_id` 01a1e9e1-20dd-7cda-bd8b-e4fabe1d5db9, `meta.tranche_number` 9 and the
standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. Tranche 9 is `planned`; this row is
readiness construction, never authorisation. Read back through `cadences.list`.
