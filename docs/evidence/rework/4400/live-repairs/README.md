# Live-record repairs — 2026-12-29 (issue #4400)

Two incomplete rows on the live record were completed through the deployed pod CLI
(`conveyor admin action invoke --tenant nonagentic`) so the register checks pass on the
refreshed snapshot:

- **`T0-R1` risk** (`01a2c14e-b2b7-7699-ac2c-b3b1dffe7512`, open): `registers.update` set
  `owner_job_id` to the programme manager job `01a1db6b-4f17-7e76-838d-590d71578ad1` (the same
  job the five `ARCH-*-R1` risks carry and the risk's own `meta.owner` names), If-Match 1 → the
  row is now version 2, owner `01a1db6b-4f17-7e76-838d-590d71578ad1`. Response:
  `registers-update-T0-R1.json`.
- **26 draft benefit profiles** created on the live record at 2026-12-29T11:50–11:54Z stated a
  baseline reading (`value`, `unit`, `method`, `measured_at`, `evidence`) with no baseline
  `benefit_measurement` row, which `check-registers` reports as `benefit_baseline_unmeasured`.
  For each profile the stated reading was recorded with `benefits.measure` (`kind: baseline`,
  the profile's own `actual_value`, `target_value`, `unit`, `method`, `measured_at`, `evidence`):
  **26 of 26 calls returned 201**. Response per profile:
  `benefit-baseline-measurements.json`.

After the repairs `check-registers` reports 28 findings, all `benefit_map_incomplete` and all
accepted by the conformance baseline; `check-evidence-ratchet --registers` reports 0 register
findings (baseline 213), no growth.
