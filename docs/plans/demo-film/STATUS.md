# Demo-film work package — slice ledger (#2711)

Update your slice's row when you start (`claimed`) and when you finish (`done`). Commit and push
the row change with your code. `head` is the commit SHA of the slice's last commit; `evidence`
names the tests that passed and the preflight run. Do not edit another slice's row except to note
a blocking need under `notes`.

Branch: `issue/2711-demo-film` · Worktree: `.worktrees/issue-2711` · Plan: [PLAN.md](PLAN.md)

| Slice | Wave | Deps | State | Owner | Head | Evidence |
|---|---|---|---|---|---|---|
| U1 recording steps/marks/#2438 | 1 | — | done | m4 wave1 | 641a5f5337 | DF-U1.1..4 tests added; record.rs compile fix included |
| U3 screenshot deck | 1 | — | done | m4 wave1 | a95e436335 | DF-U3.1..2 tests added |
| U4 language-aware speech | 1 | — | done | m4 wave1 | 5c5f42ab2c | DF-U4.1..2 tests added; invoke.rs pre-dispatch speech planning wired |
| U8 /version + operator docs | 1 | — | done | m4 wave1 | 4badf0f1d2 | DF-U8.1..2 tests added |
| U2 produce.demo_film | 2 | U1, U3, U4 | done | m4 wave2 | 63439f9142 | DF-U2.1..3 tests added; capabilities advertisement wired in U6 |
| U5 gherkin locators/session | 2 | U1 | done | m4 wave2 | 680fcea83c | DF-U5.1..3 tests added |
| U6 TOTP login + trim | 3 | U1, U2 | done | m4 wave3 | 61046adc0c | DF-U6.1..2 tests added; produce.demo_film advertised in media.capabilities |
| U7 poll_http + wait_until | 3 | U1, U5 | done | m4 wave3 | 3e8122499e | DF-U7.1..2 tests added |
| INT mirrors/gate/PR | 4 | U1–U8 | done | m4 wave4 | 86c1d8ca9c | mirrors + lock + census/exemption green; workspace check + clippy green; full gate was blocked on busy shared build slots (exit 75) — carried into INT2 |
| U9 Dutch TTS companion | — | U4 contract | todo (separate repo) | — | — | — |
| F1 #2738 film storyboards/timelines/plan | A | — | done | agent F1 | a3e6280454 | FST-1.1..3.2 tests added; preflight 49534405594 success |
| F2 #2739 VO pack timing | A | U4 | done | agent F2 | 3c37bd5180 | VOP-1.1..3.2 tests added; preflight 49531231059 success |
| F3 #2740 static-insert capture/render | A | — | done | agent F3 | cb89b5d6c7 | INS-1.1..2.2 tests added; preflight 49531026032 queued (verdict pending) |
| F6 #2744 prepare_image crop/split/downscale | A | — | done | agent F6 | eddd1ee9db | IMG-PREP.1.1..3.2 tests added; preflight 49531641091 success; STORED_KINDS updated |
| F8 #2746 scene plan/readiness | A | — | done | agent F8 | c4bd3ff7db | SPL.1..6 tests added; preflight 49532128815 queued (verdict pending) |
| F10 #2748 package manifest/ZIP | A | — | done | agent F10 | ca358cf9ec | PKG.1..8 tests added; preflight 49534593762 success |
| F4 #2742 deck theme/.thmx/.potx/persisted | B | U3 | done | agent F4 | d516ae5179 | DECK-TH.1.1..4.2 tests added (+DECK-TH.5.1 INT2); preflight 49545261410 success |
| F7 #2745 selector verification | B | U5 | done | agent F7 | 4b42c5366e | SEL.1..6 tests added; preflight 49543365298 success; F3/F8 clippy fixes carried |
| F9 #2747 environment probe | B | F3 | done | agent F9 | 977bd4de57 | ENV.1..6 tests added; preflight blocked only by F3 clippy (fixed on lane by F7); externals_declared exemption added |
| F5 #2743 design tokens theme profile | C | F4 | done | agent F5 | 7fbf1fa982 | DT.P1.1..P3.2 tests added; preflight 49548924158 blocked only by F9 useless_format (fixed on lane) |
| INT2 mirrors/gate/DoD/PR (follow-ups) | D | F1–F10 | done | orchestrator | 3ec84052d2 | follow-up slices merged via #2946/#2968; full-chain live proof recorded 2026-12-23 (#3483) |

## Notes / coordination

- (empty — add date-stamped notes for cross-slice needs, claim changes, or measured deviations
  from the report)

## INT3 gap closure (2026-12-16)

Fixes landed in this pass for the report's P0/P1 gaps:

- `film_plan` target.
- `vo_pack` real storyboard/timeline shapes.
- `media.mux_video` subtitle language, with a real test.
- H.264 High.
- Live-step `record_clips`/`capture` documents.
- Configured TTS provider language.
- Gherkin video/marks + TOTP.
- README `produce.demo_film` example and the voice catalogue runbook corrected to the implemented
  contracts.

Documented deviations / out of scope:

- Closed by #2935 (2026-12-17): the `demo_video` blueprint is rebound to the delivered demo-film
  chain; `merqi.demo_package.assemble` is seeded as a procedure and process binding; the selector
  corpus, browser pass and screenshots are stored tenant documents.
- #3286 (2026-12-21): `seed/toolkits/media_production.json` is `published` with the dated
  serve-route receipt `docs/evidence/t14/live/2026-12-21/14-call-media_production.json`.
- #3436 (2026-12-23): the `media_producer` grant is armed with its live binding enabled to the
  published `media_production` toolkit v3 (all 91 tools), recorded in
  `docs/evidence/agent-wiring/role-text.json` and `docs/evidence/t14/live/2026-12-23/`; the
  deployed verifier re-ran `media.verify_recording` without supplied probe evidence and stored
  `probe_source: ffprobe` in `docs/evidence/demo-film/2026-12-23/live-proof.json`. The demo-film
  deviation is closed.
- Six external-handler production actions stay in external toolkits.

## Full-chain package live proof (2026-12-23, #3483)

The deployed conveyor (`origin/main` `2389a9f0e0`, pod image
`sha256:b5f956d093adef5f2e1ec31bc8e1425d41532fa869c8ca668dd24d9142f4a8a8`) ran the complete
operator-path proof:

`produce.film_storyboard` -> `produce.vo_pack` -> `produce.film_timeline` -> `produce.demo_film`
-> `media.verify_recording` -> `decks.render` -> `produce.package`.

The committed bundle is `docs/evidence/demo-film/2026-12-23-package/live-proof.json` (and `raw/`):
a stored `film.storyboard/1` document threaded into vo_pack/timeline; a passing film verification
with zero findings; a stored PDF deck; and the package manifest, index, delivery manifest and ZIP
(11 entries, zero scan findings). The seeded `merqi.demo_package.assemble` procedure and
`merqi.demo_package.assemble.process` process are published on tenant `nonagentic` (the tenant's
process catalogue was converged with 150 SOPs and 144 processes). `DFFULL-1.1..3.2` assert the
bundle offline in `crates/actions/tests/demo_film_package_live_evidence.rs` and
`scripts/ci/tests/test_demo_film_live_proof.py`.

U9 Dutch TTS companion remains a separate, owner-gated repo task; it is not part of #3483.
