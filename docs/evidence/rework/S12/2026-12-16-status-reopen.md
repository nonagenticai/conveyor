# S12 — status reconciled to the measured acceptance (2026-12-16)

Unit #2877, P3. The issue's rule: the live row is `closed` only when P1 (the executable
acceptance manifest green on fresh evidence) and P2 (every published output's gate, commit,
owner and body) pass; otherwise the row is reopened or held open with the remaining gaps
recorded.

## Measured state before the action

- Fresh live snapshot bundle installed from `refs/heads/design-pack-data`
  (`e399b0e908221b11c44ce4db6040e431d34720c8`; snapshot `git_sha`
  `5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at`
  2026-12-16T14:38:59Z, 19 data files + 2,168 rendered pages verified against the manifest).
- `python3 scripts/verify-project.py --project S12 --snapshot docs/design/data --evidence-dir docs/evidence/rework`
  → red: 20 checks, 3 failures on `S12-review`, `gate` and `closed-on-red`. The new executable
  capability check `S12-ui-gate` passes (3 clauses, 22 screen specs and 66 state assertions
  mapped and bound; the coverage table has no orphan, exit 0). The remaining red check is
  `S12-review`: the live delivery contract `01a23cfe-f8a2-72ae-99da-dafce8b273ec` carries
  Phase-G review `01a2420e-3f44-7cb7-b38e-9c20cca3fe4f`, whose `evidence.delegation_ref` is
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3` — a standing-delegation document no longer published
  after the 2026-12 re-authoring (the same measured gap as S06b / #2869).
- P2 does not pass: of 33 S12 published outputs, all 33 carry a recorded gate and owner
  `georgiedekker`, no page renders `Gate unrecorded` or a placeholder, and the only short
  pages are the two `rendered svg` figure pages (559/555 chars, exempt). But every
  `provenance.commit` is `null` (`data-provenance-commit="unrecorded"` on all 33 pages),
  pending the shared output-provenance mechanism (#2918 / batch branch), and 14 of the 33
  outputs are retrospective bulk authoring (titles carrying `(retrospective, …)`).
  `node docs/design/scripts/check-outputs.cjs` currently reports 2,167 page(s) and the index
  agree.
- The live row was `closed` at version 16 (`meta.viability = "rework"`), with the earlier
  2026-11-30 retrospective-rework reopen record still on `meta`.

## Governed action

`projects.reopen` via `scripts/programme-record.py`, with the reason, decision reference
(`01a2757d-d272-74c5-ba5e-0c063c799f5b`, the published re-authored standing delegation
extension), cost and scope recorded on the row's `meta`.

## Result — reopened (read-back verified)

`projects.reopen` via `scripts/programme-record.py` exited 0 and the script read the row
back with `projects.get`. The row now reads:

- `status`: `active` (version 17, previously `closed` at version 16)
- `meta.reopen_reason`: the measured P1/P2 gaps (`S12-review` cites the unpublished
  delegation `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; all 33 S12 outputs carry
  `provenance.commit=null` and 14 are retrospective bulk authoring pending the shared
  output-provenance mechanism #2918 / batch branch; the `S12-ui-gate` check passes)
- `meta.reopen_decision_ref`: `01a2757d-d272-74c5-ba5e-0c063c799f5b`
- `meta.reopen_cost`: `one acceptance repair unit (#2877); no scope or delivery change`
- `meta.reopen_scope`: the standing `S12-ui-gate` capability check and manifest binding; the
  Phase-G review delegation reference and output commit provenance remain open
- `meta.reopened_at`: `2026-12-16T17:28:21.569325+00:00`

The read-back is stored at `docs/evidence/rework/S12/2026-12-16-projects-get.json`.

## Remaining gaps recorded on the reopened row

The refreshed receipt `docs/evidence/rework/S12.json` (fresh snapshot `git_sha`
`5a1b6912f2bfc93a5f91ec694481e0dadc8b1a64`, `generated_at` 2026-12-16T14:38:59Z, 19 data files
+ 2,168 rendered pages verified against the manifest) is red at 20 checks, 3 failures:

- `S12-review` (P0) — the live delivery contract `01a23cfe-f8a2-72ae-99da-dafce8b273ec`'s
  Phase-G review `01a2420e-3f44-7cb7-b38e-9c20cca3fe4f` cites the unpublished
  `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`; no review-amendment action exists (`architecture.reviews_record`
  refuses a second review per contract — the same gap S06b measured).
- `gate` (P0) — aggregates that red gate check.
- `closed-on-red` (P0) — the snapshot row was still `closed` while its manifest was red; the
  live row is now `active` (above).

Passing: `S12-project`, `S12-baseline`, `S12-charter`, `S12-closure-outputs`,
`S12-contract`, `S12-closure-gate`, `S12-waivers`, `S12-pi-cadence`, `S12-pi-plan`,
`S12-pi-objectives`, `S12-wsjf`, `S12-demo-credits`, `S12-lessons`, `S12-product`,
`S12-artefact-standard`, `S12-rework` and the new executable capability check
`S12-ui-gate` (`python3 -I scripts/check-s12-ui-gate.py --self-test` → 3 clauses, 22 screen
specs and 66 state assertions mapped and bound; coverage native map present, exit 0).
Output provenance (P2): all 33 S12 outputs carry a recorded gate and owner `georgiedekker`,
no page renders `Gate unrecorded` or placeholders, and the two short pages are the
`rendered svg` figure pages (exempt); but every `provenance.commit` is `null`
(`data-provenance-commit="unrecorded"`) until the shared output-provenance mechanism
(#2918 / batch branch) fills it from the snapshot manifest, and 14 outputs are retrospective
bulk authoring; `node docs/design/scripts/check-outputs.cjs` currently reports 2,167
page(s) and the index agree.

## Phase-G review delegation repair (2026-12-16)

The live delivery contract `01a23cfe-f8a2-72ae-99da-dafce8b273ec` was re-issued as `01a28010-3d59-7972-ad2f-96fb0e581873` (superseding the
predecessor), approved by board decision `01a28010-4d07-70ba-8b54-3ea392749aa0` under the published replacement
`01a2757d-b30b-7256-990c-b6bed029befa` (the re-authoring of the review's cited `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`), and the unchanged
`consistent` Phase-G review was recorded on the new live contract as `01a28010-7671-73f2-a476-747d0ba5f01f`
citing `01a2757d-b30b-7256-990c-b6bed029befa`. `S12-review` and `S12-contract` pass on a fresh read-only live snapshot;
see `review-repair.md`.
