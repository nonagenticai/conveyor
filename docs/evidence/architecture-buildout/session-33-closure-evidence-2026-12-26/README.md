# Session 33 closure evidence — architecture units and acceptance truth (2026-12-26)

Measured at source head `1cfd54e48e` (after the wave-2 acceptance-truth merge, the live record
refresh merge, the design-pack red fixes and the proof-rule correction that keeps T1/T2 UNPROVEN). The machine-readable half is `evidence.json`
(36 commands, 36 passed, 0 failed). Commands are static/offline except `test_verify_claims.py`
(unit tests) and the claims CLI; no live write was made in this session.

## Harness matrix at `1cfd54e48e`

| Issue | Scenarios | Verify command | Result |
|---|---|---|---|
| #3182 | `PF5PAGE.1–3` | `bash scripts/ci/tests/principles_page_successor.sh PF5PAGE.{1,2,3}` | 3/3 pass; the live successor document read-back stays live-pending (`principles-v5-page-successor.prepared.json`) |
| #3183 | `D100REG.1–2` | `bash scripts/ci/tests/d100_live_register.sh D100REG.{1,2}` | 2/2 pass against the executed 122-ADR-row pack; refs/heads/design-pack-live updates when the post-merge publish runs |
| #3185 | `PT2GOV.1–3` | `bash scripts/ci/tests/phase_g_compliance_coverage.sh PT2GOV.{1,2,3}` | 3/3 pass (prepared plans: 100 uncovered contracts, 73 projects without a live contract); live distinct-actor reviews/contracts remain owner/Board acts |
| #3298 | `R04.1–4` | `bash scripts/ci/tests/arch_capability_catalogue.sh CU1.8`; `arch_capability_reconcile.sh CU0.1/CU0.3` | pass; catalogue 22 defined / 21 active / C-11 deferred per R-11 |
| #3338 | `PGST.1–2` | `bash scripts/ci/tests/arch_phase_model_stale.sh PGST.{1,2}` | 2/2 pass |
| #3339 | `WFK.1–2` | `bash scripts/ci/tests/arch_waiver_calendar_fk.sh WFK.{1,2}` | 2/2 pass; migration present in the deployed 326-migration build |
| #3340 | `CADR.1–4` | `bash scripts/ci/tests/arch_campaign_anchor_validation.sh CADR.{1,2,3,4}` | 4/4 pass; Rust `campaign_join` target awaits preflight/CI (no push this session) |
| P-series | `REF.1–3` | `bash scripts/ci/tests/p_series_refactor_reports.sh REF.{1,2,3}` | 3/3 pass; 12 refactors live-updated session 30, SPEC-V2 (#3311) completed session 32 |

## Acceptance-truth and record checks (all pass)

`verify_claims_proof.sh` (CLAIMPROOF.1–4; T10 alone PROVEN on its T10-live-governance harness,
2258 outputs; T1/T2 and the reconciled projects honestly UNPROVEN because the declared-rules
harness is a static source grep, not a behavioural run),
`verify_project_behavioural_checks.sh` (VPB.1–5), `wave2_acceptance_truth.sh` (W2CLOSE),
`safet_tranches_15_17.sh` (T10SAFE.1–5), `tranche_exit_gate.sh` (TEXIT.1–6),
`study_snapshot_2026_12_26.sh` (R1750.P1–P3; the P4 live freshness check is not in this
offline matrix),
`closure_record_reconciliation.sh` (RECON.1–20), `choice_analysis.sh` (15 findings, 3
non-conformant superseded), `studio_roadmap.sh REM.2` (8 passed), `conformance_baseline_acceptance.sh`
(BASELINE.ACCEPT.1–3), `verify-claims.py --check` (3975 observations; 992 PROVEN rows carry evidence),
`test_verify_claims.py` (84 tests OK), `architecture_capability_practice.sh` (ARCHPRAC.1–3).

`python3 scripts/ci/check-study-freshness.py --live` (R1750.P4) is the live check: it passed at
`f493eae9` on 2026-12-26 (study freshness: parity, 103 figures match study-snapshot-2026-12-26)
before the live post-reset. On 2026-12-27 it exits 1 with 7 figure drift because the live record
advanced to `generated_at` 2026-12-26T22:16:10Z (2,259 documents; remote bundle `7c3cb9ee`); the
post-reset ledger refresh is owned by `#3840` / PR `#3845`, not this branch.

## Closure recommendation for the ship-time PR

- **Closable with this branch's merged PR:** `#3338`, `#3339`, `#3340` (code already on main;
  evidence above), `#3298` (R-04 adoption; evidence above), and `#3817` (#3822 live refresh
  absorbed: bundle 0637672469, 2258 outputs, pin + receipts + study snapshot; P4 live freshness
  passed at `f493eae9` before the live post-reset, whose refresh is `#3840` / PR `#3845`). The 12 P-series
  issues completed in session 30 and `#3311` SPEC-V2 (completed session 32) may be closed with
  this PR's evidence once the GitHub evidence comments are posted (no GitHub writes this
  session).
- **Keep open with exact reasons:** `#3182` (published page successor live read-back
  live-pending), `#3183` (live pack refresh waits on the post-merge publish run),
  `#3185` (live coverage gap acts are owner/Board), `#3301`/`#3308`/`#3312`/`#3313`/`#3315`
  (live-pending refactors: no live write target / no authoritative `change_initiative`),
  `#3186` (needs-human benefit baseline, B10 409 `benefit_change_required`).
- **No fabricated live act:** the design-pack publish and `check-study-freshness.py --live`
  remain post-merge ship-time steps; this session made no GitHub/live write.
