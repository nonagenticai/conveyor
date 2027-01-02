# Session 33 closure evidence — architecture units and source-deck practice (2026-12-26, re-scoped 2026-12-27)

Measured at the re-scoped branch head `99c5413d92` (merged `origin/main` `e33e2d909c`; all
record, claims, acceptance and snapshot-pin files restored to `origin/main`). The machine-readable
half is `evidence.json` (23 commands, 23 passed, 0 failed). Commands are static/offline; no live
write was made in this session.

The record and acceptance-truth work prepared earlier in session 33 is **not** carried by this
branch: the owner closed `#3817` as superseded by `#3840` / PR `#3845` (ported into the records
batch `#4228`) and the open batch PRs `#4222` (wave-2 acceptance truth), `#4228` (records batch)
and `#4235` (capability/plan harness align) own those files. The live `refs/heads/design-pack-data`
bundle is `d3242e46` (2,260 outputs, snapshot `4b68fda4a15`).

## Harness matrix at `99c5413d92`

| Issue | Scenarios | Verify command | Result |
|---|---|---|---|
| #3182 | `PF5PAGE.1–3` | `bash scripts/ci/tests/principles_page_successor.sh PF5PAGE.{1,2,3}` | 3/3 pass; the live successor document read-back stays live-pending (`principles-v5-page-successor.prepared.json`) |
| #3183 | `D100REG.1–2` | `bash scripts/ci/tests/d100_live_register.sh D100REG.{1,2}` | 2/2 pass against the executed 122-ADR-row pack; `refs/heads/design-pack-live` updates when the post-merge publish runs |
| #3185 | `PT2GOV.1–3` | `bash scripts/ci/tests/phase_g_compliance_coverage.sh PT2GOV.{1,2,3}` | 3/3 pass (prepared plans: 100 uncovered contracts, 73 projects without a live contract); live distinct-actor reviews/contracts remain owner/Board acts |
| #3298 | issue scenarios `R04.1–4` (harnesses `CU1.8`, `CU0.1`, `CU0.3`) | `bash scripts/ci/tests/arch_capability_catalogue.sh CU1.8`; `arch_capability_reconcile.sh CU0.1`; `arch_capability_reconcile.sh CU0.3` | 3/3 pass; catalogue 22 defined / 21 active / C-11 deferred per R-11 (CU0.2 is red on main after the 2026-12-27 owner decisions added C-23/C-24; owned by #4235) |
| #3338 | `PGST.1–2` | `bash scripts/ci/tests/arch_phase_model_stale.sh PGST.{1,2}` | 2/2 pass |
| #3339 | `WFK.1–2` | `bash scripts/ci/tests/arch_waiver_calendar_fk.sh WFK.{1,2}` | 2/2 pass; migration present in the deployed 326-migration build |
| #3340 | `CADR.1–4` | `bash scripts/ci/tests/arch_campaign_anchor_validation.sh CADR.{1,2,3,4}` | 4/4 pass; Rust `campaign_join` target awaits preflight/CI |
| P-series | `REF.1–3` | `bash scripts/ci/tests/p_series_refactor_reports.sh REF.{1,2,3}` | 3/3 pass; 12 refactors live-updated session 30, SPEC-V2 (#3311) completed session 32 |
| source-decks | `ARCHPRAC.1–3` | `bash scripts/ci/tests/architecture_capability_practice.sh` | 3/3 pass: provenance pack, A1–A10 draft and gap register |

## Design-pack data gate at `99c5413d92`

`PACK_DATA_PIN=1 DESIGN_PACK_REPORT_ALL=1 bash scripts/ci/design-pack.sh --data` (pinned
bundle `d0281e071a0f`, snapshot `3d38a377…`, 563 commands, ~11.5 min): the first run at the
re-scoped tree reported 6 failures — three from the docs index lagging the STATE / NEXT-SESSION /
README edits (`build-docs.py --check`, `check-docs.cjs`, `programme_progress_docs.sh all`
PROGDOC.7), cleared by regenerating the docs index (`build-docs.py`, 2628 documents; all three
exit 0 after the regeneration), and three pre-existing on `origin/main` `e33e2d909c` (the files
are identical to `origin/main`): `r04_catalogue_adoption.sh R04.1`, `R04.2` and
`arch_capability_reconcile.sh CU0.2`, all caused by the 2026-12-27 owner decisions commit
changing `docs/plans/architecture/capability-model.md` to 24 capabilities (C-23 research, C-24 HR
staffing) while those harnesses still assert 22 defined / 21 active / C-11 DEFERRED — owned by
`#4235` (capability/plan harness align). Re-run at the committed head `12f4f421d3` (563
commands, ~11.5 min): 560 pass and the same three pre-existing `origin/main` failures remain
(`r04_catalogue_adoption.sh R04.1`, `R04.2`, `arch_capability_reconcile.sh CU0.2`, all owned by
`#4235`); the three docs-index checks pass (`build-docs.py --check`, `check-docs.cjs`,
`programme_progress_docs.sh all`).

## Closure recommendation for the ship-time PR

- **Closable with this branch's merged PR:** `#3338`, `#3339`, `#3340` (code already on main;
  evidence above). `#3817`, `#3298` and `#3185` were closed on GitHub by the owner / PR #3449
  before this branch was re-scoped; `#3817`'s `Closes` line in the PR body is the historical
  claim its merged history carries.
- **Keep open with exact reasons:** `#3182` (published page successor live read-back
  live-pending), `#3183` (live pack refresh waits on the post-merge publish run), `#3185`
  (live coverage gap acts are owner/Board), `#3301`/`#3308`/`#3312`/`#3313`/`#3315`
  (live-pending refactors: no live write target / no authoritative `change_initiative`),
  `#3186` (needs-human benefit baseline, B10 409 `benefit_change_required`).
- **No fabricated live act:** the design-pack publish and `check-study-freshness.py --live`
  remain post-merge ship-time steps; this session made no GitHub/live write.
