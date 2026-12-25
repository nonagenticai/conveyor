# Snapshot refresh evidence — 2026-12-25 (issues #3723/#3724/#3725 / #3350)

The fresh design-pack-data bundle `d0281e071a0f952bd9614591fa7037cedd72e26e` (manifest sha256
`81ca85c557c95ad5e6aca5474c306fbee12c4af9c593c212f3e10e680dbb026b`, generated_at
`2026-12-25T18:25:06.822182+00:00`, git_sha `3d38a377cf71c0afb8c06846e83e67f083e7143f`, migration 328
`research output guard publication fix`, 2,227 outputs, 83 projects) was built read-only from the live
primary, pinned in `docs/evidence/design-pack-snapshot-pin.json` (issue `#3723`) and installed.
It carries the superseding T1 closure review `01a2ae72-ccfa-72aa-8633-388167925614`, the
superseding T2 closure review `01a2ae71-eb66-7113-8549-93fa1ab85827` and the T20 closure gate
`01a2ae6c-9196-7151-8a3d-bf0b228c5c8a` decided by the distinct human approver.

The derived records were regenerated from it: the wave-2 receipts, `docs/evidence/claims.json`,
`docs/evidence/choice-analysis/shortcut-register.{json,md}`,
`docs/plans/PROGRAMME-PROGRESS.md`, `docs/evidence/study-snapshot-2026-12-25/`, page §5,
`scripts/ci/tests/claims27.sh`, `scripts/ci/tests/programme_progress_docs.sh` and
`docs/evidence/conformance-baseline-blocker.json` (37 P0/P1 gaps: 2 P0, 35 P1).


## Notes

- `build.log` is the read-only `publish-data.sh --data-only` output from the snapshot build. Its
  pin-template line records `"issue": "#3654"` because the helper script was reused with
  `CONVEYOR_PIN_ISSUE=#3654`; the committed pin `docs/evidence/design-pack-snapshot-pin.json`
  records the actual refresh issue `#3723`.
- The bundle commit `d0281e071a0f952bd9614591fa7037cedd72e26e` is kept reachable from origin on
  `refs/heads/design-pack-data-pin-3723` while PR #3697 pins the previous bundle on
  `refs/heads/design-pack-data`. After #3697 merges and its publish succeeds, move
  `refs/heads/design-pack-data` to `d0281e071a0f952bd9614591fa7037cedd72e26e` before merging this
  PR (the pin's `bundle_ref` is already the canonical `refs/heads/design-pack-data`).
