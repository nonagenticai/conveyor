# Wave-2 residual closure — snapshot refresh residual (issue #3570, 2026-12-24)

This unit published four superseding closure-review documents on the live record and fixed the
T7 acceptance manifest and the gate-remote pin-tag push. It did **not** move the design-pack
snapshot bundle or the snapshot-derived records; this note records why, what is left, and the
carrier.

## Published live (2026-12-24, through the sanctioned `programme-record.py` transport)

| Unit | Superseding closure review document | Approval (rule, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`) | Published at |
|---|---|---|---|
| T14 | `01a2a75e-eb9d-761e-8c4f-fb848202a177` | `01a2a75f-08b9-78e3-b463-f9d0a46cc3c1` | 2026-12-24T09:26:09Z |
| T16 | `01a2a75f-f0a0-7419-9e11-5d1f7edb3817` | `01a2a760-0d17-7daa-9c18-76a7ceeb611e` | 2026-12-24T09:27:06Z |
| T6 | `01a2a760-4db5-72dd-98b4-7f382a1b2b94` | `01a2a760-69ae-71b0-b48b-c3dffc6323f8` | 2026-12-24T09:27:30Z |
| T13 | `01a2a760-aae5-701a-9547-f572e7c90438` | `01a2a760-c817-7182-96ed-a9eae14f4201` | 2026-12-24T09:27:52Z |

Each reads `## Open items` `None.` and was read back publishable; the act packs are under
`docs/evidence/rework/<KEY>/2026-12-24-reconcile/`.

## What the live record now carries that the pinned snapshot does not

A fresh snapshot bundle was built read-only from the live primary through
`docs/design/scripts/publish-data.sh --data-only` on `origin/main` `a7116cb9d8` (migration 271):
bundle **`a559ecdd97eec20c612e51e6a2b64addc4d6f0a9`**, manifest generated_at
2026-12-24T09:27:52.722495+00:00, **2,219 outputs / 2,220 docs pages**, 82 projects, 315 governed
assets. It contains the four 2026-12-24 closure-review output pages above.

That bundle was **not** pushed to `refs/heads/design-pack-data` after measurement. The staging ref
was restored to the previous consistent bundle `d63966eb6c017526a2bf6452653c29a8628a9f9b`
(2026-12-23, 2,215 outputs), because the current pin-tag sequence cannot accept a snapshot-only
change in one PR:

- **PR gates** install the immutable base-pinned tag `refs/tags/design-pack-data-at/<base-sha>`
  (`scripts/ci/install-design-pack-pin.sh`). The tag `design-pack-data-at/a7116cb9d8…` points at
  the full-pack commit `ec3995b681…` whose data half is the same 2026-12-23 snapshot as the
  staging bundle `d63966eb6c` (2,215 outputs, 81 projects), so `programme_progress_docs.sh` and the
  study-figure checks compare the branch's committed records against the base-pinned snapshot. A
  branch whose dossier/study/claims were regenerated from `a559ecdd97` (2,219 outputs, 82 projects)
  fails those checks.
- **`design-pack-publish` on main** installs `refs/heads/design-pack-data` and runs the same data
  checks plus the strict conformance fence. Staging `a559ecdd97` while main's ledger has no rows
  for the four new outputs (and main's dossier still reads 2,215) makes the next main publish
  fail; the tag is then never created, and the bundle cannot reach a tag after merge either.
- The two directions are complementary: records built for the new bundle fail the PR gate; records
  built for the old bundle fail main's publish once the new bundle is installed.

## Residual and carrier

- **Snapshot refresh + derived records** — push a fresh bundle (the measured `a559ecdd97` or a
  newer one) together with regenerated `docs/evidence/claims.json`, project receipts
  (`T6/T7/T13/T14/T16`), `docs/evidence/choice-analysis/shortcut-register.{json,md}`,
  `docs/plans/PROGRAMME-PROGRESS.md`, `docs/evidence/study-snapshot-<date>/`, the design page §5
  figures and the `claims27.sh` / audit test pins (2,215→2,219 outputs; 45 T13 outputs). Carrier:
  **#3350** (record: publish fresh design-pack-data snapshot and rebuild claims, study and
  progress), which must also resolve the base-pin/ledger ordering (a coordinated landing or a
  publisher-side change).
- **`project:T16` claim** becomes `PROVEN` only when that refreshed snapshot is installed and the
  claims ledger regenerated: the 2026-12-24 T16 review `01a2a75f-f0a0-7419-9e11-5d1f7edb3817` reads
  `## Open items` `None.` and the receipt `docs/evidence/rework/T16.json` is green (17 checks),
  but on the base-pinned 2026-12-23 snapshot the latest T16 review is still the old
  `01a275aa-ea6e-7400-8b57-d2c609ee08f2`, so the committed ledger row stays honestly `UNPROVEN`
  ("lists an open item"). The refreshed snapshot carries the superseding page, which turns it
  `PROVEN`.
- **`project:T7` is `PROVEN` now** on the base-pinned snapshot: `acceptance/programme/T7.toml`
  no longer gates an active manifest on closure, the regenerated `docs/evidence/rework/T7.json` is
  green (17 checks), and the 2026-12-23 T7 closure review `01a2a344-84ab-767c-b26d-999a5583661d`
  (already in `d63966eb6c`, `## Open items` `None.`) with the distinct-approver closure gate
  `01a22856-94c3-7ca6-9b3a-d341c12ecc26` satisfy claim truth.
- **Pin-tag installer**: the full-pack pin tag once made `install-design-pack-pin.sh` fail
  (`ec3995b681…` carries generated docs pages not listed in the data manifest). That fix landed
  separately as **#3569** (PR #3573, merged as `f126073c62`, 2026-12-24T10:32Z): at this PR's head
  `install-design-pack-data.sh` accepts the published full-pack pin tag and the base-pinned
  design-pack data list passes. The snapshot-refresh residual above is not caused by that bug
  and remains carried by #3350.

## Resolution (2026-12-24, issue #3590)

Resolved by issue #3590. The base-pin/ledger ordering is settled by a tracked snapshot-refresh
pin: `docs/evidence/design-pack-snapshot-pin.json` names the immutable fresh bundle commit
`4a205e3633cd04ed4fc63a79fd34c974c79fcebe` (manifest sha256
`c850bd2b86dc515cbe8b9f6d1d0075cfb8e4b64c7b43c1ac1daee1dde4c0ef98`, `generated_at`
2026-12-24T09:27:52.722495+00:00, git_sha `266bb7ac392a68036c5d448cc03b604bf4a7c1c3` — migration
271) and `scripts/ci/resolve-design-pack-data.sh` resolves that commit ahead of the base tag, so
the refresh PR's gates validate the regenerated records against the exact bundle they were built
from while #3463's immutability guarantee holds. The bundle was installed from the pin, the
derived records were regenerated from it (`docs/evidence/claims.json`, the wave-2 receipts,
shortcut register, `docs/plans/PROGRAMME-PROGRESS.md`, `docs/evidence/study-snapshot-2026-12-24/`,
the §5 page figures and the count/date pins), `project:T16` is PROVEN on the refreshed snapshot,
and the evidence pack is `docs/evidence/rework/3590/snapshot-refresh/`. After merge,
`design-pack-publish` on main installs the staging `refs/heads/design-pack-data` bundle (the same
commit) and tags the merge commit `design-pack-data-at/<merge-sha>`.

## Second refresh (2026-12-24, issue #3610)

Resolved again after the superseding T14 closure review `01a2a8a6-afd1-73dc-a449-4c14c70c5d07`
(16 published / 1 draft toolkits, 438 rows / 324 zero-use) was published live on 2026-12-24: a
fresh design-pack-data bundle `17b17c4c6d95654f2860947aed115ffb9c149cbf` (manifest sha256
`777e361e25e2e02db10e26822ac1cd3207140f059c1858ba2d6bcc550e4b1820`, generated_at
2026-12-24T15:24:35.500425+00:00, git_sha `e4cf308a0d36703257601af4cb2479f18fb95129`, migration
277 `tenant removal`, 2,220 outputs, 82 projects, 315 governed assets) was built read-only from
the live primary, staged on `refs/heads/design-pack-data`, pinned in
`docs/evidence/design-pack-snapshot-pin.json` (issue `#3610`) and installed from the pin. The
derived records were regenerated from it — claims (3,674 rows / 2,220 outputs; the superseding T14
review output is UNPROVEN `#2997`), the wave-2 receipts, T13 output provenance, the study snapshot
2026-12-24, page §5 figures, shortcut register, `PROGRAMME-PROGRESS.md` and the count/date pins.
The evidence pack is `docs/evidence/rework/3610/snapshot-refresh/`. The #3590 resolution above
stays recorded (bundle `4a205e3633cd04ed4fc63a79fd34c974c79fcebe`).

## Third refresh (2026-12-25, issue #3654)

Resolved again after the T10 tranche 15–17 SAFe record and the superseding T10 closure review
`01a2acae-17ca-741d-b85c-4dfb44eeee5e` were published live on 2026-12-25: a fresh
design-pack-data bundle `ff33a12d023b4c7ced236d9e1bf36380e3f12179` (manifest sha256
`9d35ba14dfa966de4ce1f64be301833f24c1f6d974dd517a42fbd60938e49346`, generated_at
2026-12-25T10:10:40.957342+00:00, git_sha `e1da7b1dc88cd7b2c6e84eeb8de45d9ab1655bee`, migration
289 `produce qc result`, 2,226 outputs, 83 projects, 315 governed assets) was built read-only
from the live primary, staged on `refs/heads/design-pack-data`, pinned in
`docs/evidence/design-pack-snapshot-pin.json` (issue `#3654`) and installed from the pin. The
derived records were regenerated from it — claims (2,226 outputs; `project:T10` PROVEN), the
receipts T6/T7/T13/T14/T15/T16/T20 green and T12 red on acceptance-open, the study snapshot
2026-12-25, page §5 figures, shortcut register, `PROGRAMME-PROGRESS.md`, the T10 live read-backs
and the count/date pins. The evidence pack is `docs/evidence/rework/3654/snapshot-refresh/`.
The #3590 and #3610 resolutions above stay recorded (bundles
`4a205e3633cd04ed4fc63a79fd34c974c79fcebe` and `17b17c4c6d95654f2860947aed115ffb9c149cbf`).
Superseded later the same day by the #3723 refresh below.

## Fourth refresh (2026-12-25, issues #3723/#3724/#3725)

Resolved again after the superseding T1 and T2 closure reviews and the T20 closure gate were
recorded live on 2026-12-25: a fresh design-pack-data bundle
`d0281e071a0f952bd9614591fa7037cedd72e26e` (manifest sha256
`81ca85c557c95ad5e6aca5474c306fbee12c4af9c593c212f3e10e680dbb026b`, generated_at
2026-12-25T18:25:06.822182+00:00, git_sha `3d38a377cf71c0afb8c06846e83e67f083e7143f`, migration
328 `research output guard publication fix`, 2,227 outputs, 83 projects, 316 governed assets)
was built read-only from the live primary, pinned in `docs/evidence/design-pack-snapshot-pin.json`
(issue `#3723`) and installed from the pin. The derived records were regenerated from it — claims
(2,227 outputs), the wave-2 receipts, the 2026-12-25 study snapshot, page §5, shortcut register,
`PROGRAMME-PROGRESS.md` and the count/date pins. The evidence pack is
`docs/evidence/rework/3723/snapshot-refresh/`. The #3590 and #3610 resolutions above stay
recorded (bundles `4a205e3633cd04ed4fc63a79fd34c974c79fcebe` and
`17b17c4c6d95654f2860947aed115ffb9c149cbf`).

## Resolved — 2026-12-26 snapshot refresh (issue #3802, carrier #3350)

Resolved by issue #3802 on 2026-12-26: the staged design-pack-data bundle `d0281e071a0f952bd9614591fa7037cedd72e26e` (manifest
generated_at 2026-12-25T18:25:06.822182+00:00, git_sha 3d38a377cf71c0afb8c06846e83e67f083e7143f, migration 328
`research output guard publication fix`, 2227 published outputs,
83 projects) was installed and the derived records regenerated — claims ledger, closure carrier ledger,
project receipts T6/T7/T12/T13/T14/T15/T16/T20, shortcut register, PROGRAMME-PROGRESS.md,
study-snapshot-2026-12-26, study page §5/§7/§8, T13 output-provenance, claims27/study/reconciliation
pins and the snapshot pin (`issue: #3802`). `project:T1`, `project:T2` and `project:T20` read PROVEN on green receipts under the
pre-U3.3 rule; on this lane's U3.3 behavioural proof rule the project receipts for
T1/T2/T6/T7/T13/T14/T15/T16 (no qualifying behavioural evidence) and T20 (no succeeded
work-package scenario run) are honestly UNPROVEN, and `project:T12` stays honestly
UNPROVEN on `acceptance-open`. The refresh evidence
pack is `docs/evidence/rework/3802/snapshot-refresh/`. The ARCH coverage rows added by the same
bundle remain with the architecture-buildout lane (peer PR #3780).

## Resolved — 2026-12-28 snapshot refresh (issue #4325, live-record bundle ecc8e60520)

Resolved by issue #4325 on 2026-12-28: the design-pack-data bundle
`ecc8e6052034d362e815164f99bd0fcddf58b6c0` (manifest sha256
`cf9b3b7a3e7b997a3ca8fa41a418d3994616dba7cdc869ba110ac7f86cb38262`, generated_at
2026-12-27T08:55:44.640130+00:00, git_sha `0233ef455da561b144e34d4ec137709d4d5d0cf8`, migration
331 `tranche reopen`, 2,261 published outputs, 84 projects, 318 governed assets) was built
read-only from the live primary (`publish-data.sh --data-only` on `main@0233ef455d`), pinned in
`docs/evidence/design-pack-snapshot-pin.json` (issue `#4325`) and installed from the pin. Its
figures equal the served live record's (0 gaps). The derived records were regenerated from it —
claims ledger, project receipts at snapshot `0233ef455d`, the 2026-12-28 study snapshot, page
§5/§7/§8, shortcut register, `PROGRAMME-PROGRESS.md`, the conformance baseline and the count/date
pins. The evidence pack is `docs/evidence/rework/4325/snapshot-refresh/`. The earlier resolutions
above stay recorded (bundles `d0281e071a0f`, `17b17c4c6d`, `4a205e3633`, `d63966eb6c`).

## Resolved — 2026-12-29 snapshot refresh (issue #4400, live-record bundle 1ad0891c9c)

Resolved by issue #4400 on 2026-12-29: the design-pack-data bundle
`1ad0891c9ce28d5003ba9a90c017bb9b888ea327` (manifest sha256
`fcafc973c1b7ce208c2d3cd08899a0678320d26725cf6b04dcb48c9b2a772909`, generated_at
2026-12-29T11:45:22.347708+00:00, git_sha `8098254717528539a201b79e0de1bae95d448602`, migration
332 `wbs dependency`, 2,279 published outputs, 85 projects, 353 governed assets) was built
read-only from the live primary (`publish-data.sh --data-only` on `main@8098254717`) after the T0
delivery (#4423), the programme-remediation lane and the day's later live acts (and the two live
repairs recorded in `docs/evidence/rework/4400/live-repairs/`), pinned in
`docs/evidence/design-pack-snapshot-pin.json` (issue `#4400`) and installed from the pin. The
derived records were regenerated from it — claims ledger, project receipts at snapshot
`8098254717`, the 2026-12-29 study snapshot, page §5/§7/§8, shortcut register,
`PROGRAMME-PROGRESS.md`, the closure-open-items ledger, the conformance baseline (re-accepted:
475 P0/P1 entries on the merged registry) and the count/date pins. The evidence pack is
`docs/evidence/rework/4400/snapshot-refresh/`. The earlier resolutions today (the 07:24Z record
on bundle `e579cd6255` and the 11:45Z bundle `000c96f2a8`) and the resolutions above stay recorded
(bundles `ecc8e60520`, `d0281e071a0f`, `17b17c4c6d`, `4a205e3633`, `d63966eb6c`).

The pin then moved to `0572b41fd080f20c866dcbc25118ed75a4c095f5` (manifest sha256
`efc8b254392925611099e4381f927c9a708b696bb5ab5cf5d7df410169ad4fbe`): the same record as `1ad0891c9c` plus
the rework register derived from it, because #4533 removed the build-time derivation. See
`docs/evidence/rework/4400/snapshot-refresh/README.md`.


## Resolved — 2026-12-31 snapshot refresh (issue #4400, live-record bundle d93d77a9e1)

Resolved again after the 2026-12-29/30 live record moved: the design-pack-data bundle
`d93d77a9e1c328090da903cdc2de3097879631e2` (manifest sha256
`60df5797027877b48307f06df172b7fc11d82cbce2831bb36e0583829e478a14`, generated_at
2026-12-30T07:19:56.067332+00:00, git_sha `8d5494d8dd919e56a472a8fb45180325251dfb4c`, migration
332 `wbs dependency`, 2,716 published outputs, 87 projects, 371 governed assets, 435 contracts,
plus the 298-package rework register in the bundle's child commit) was pinned in
`docs/evidence/design-pack-snapshot-pin.json` (issue `#4400`) and installed from the pin. The
derived records were regenerated from it — claims ledger (4,455 rows / 2,716 outputs), project
receipts and scenario runs at snapshot `8d5494d8dd`, closure-open-items ledger (142 reviews, 445
items), shortcut register, `PROGRAMME-PROGRESS.md`, study-snapshot-2026-12-31, page §5/§7/§8,
T13/P0 and per-project output provenance and the count/date test pins. The session's 812-entry
conformance-baseline acceptance was withdrawn by the owner on 2026-12-31 and the baseline is
restored to origin/main's 152-entry recorded state; conformance stays honestly red where it fails.
The evidence pack is `docs/evidence/rework/4400/snapshot-refresh/`.
