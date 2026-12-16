# PLATFORM status and open gaps (2026-12-16)

Project `PLATFORM` `01a1d039-0d39-79ce-84b6-1173b94bc67f` · issue #2861.

## P1 — executable capability acceptance: DELIVERED locally by this lane

- Manifest: `acceptance/programme/PLATFORM.toml` (declared gate bound to
  `PLATFORM-standing-gate`).
- Check: `python3 -I scripts/check-platform-standing-gate.py --self-test` — executes four
  offline CI platform contract checks (`ci_shard_contract.sh`, `gate_affected.sh`,
  `gate_text.sh`, `checks_merge_profile.sh`), binds the approved charter asset
  `PLATFORM-CHARTER` and three approved frozen baselines, binds seven sha256-pinned
  non-ignored charter/baseline/reopen Rust tests, and checks the registered gate text against
  the published closure review and DoD pages.
- Receipt: `docs/evidence/rework/PLATFORM.json` —
  `python3 scripts/verify-project.py --project PLATFORM --snapshot docs/design/data
  --evidence-dir docs/evidence/rework` reports green (11 checks, 0 failures, exit 0) against
  the fresh snapshot.

## P2 — output and closure provenance: OPEN (not closed by this lane)

- Measured: 67 published outputs; `provenance.gate` recorded on 67/67; `provenance.commit`
  recorded on 0/67; no page renders `Gate unrecorded`, a thin placeholder or a TODO body.
- Evidence: `docs/evidence/rework/PLATFORM/p2-provenance-gap.json`.
- Owner: Lane A **#2918** (`issue/2918-output-provenance`, PR #2923) records commit provenance
  and makes `check-outputs.cjs` require gate and commit. This lane does not touch its files
  and does not claim P2 passed.

## P3 — live status matches measured truth: DELIVERED (reopened, read-back verified)

- Live `projects.reopen` over the real transport exited 0; the `projects.get` read-back is
  stored at `docs/evidence/rework/PLATFORM/2026-12-16-projects-get.json` — status `active`
  (version 22, previously `closed` at version 21), with `meta.reopen_reason`,
  `meta.reopen_decision_ref`, `meta.reopen_cost`, `meta.reopen_scope` and
  `meta.reopened_at` recorded.
- The row is held open while P2 is OPEN. See `2026-12-16-status-reopen.md`.
- Residual note: the fresh installed snapshot was generated before the live reopen and still
  records the row `closed` with `viability = "rework"`; the verifier records that closure as
  the deviation (the standing gate reads "it does not close"). When the next snapshot
  regenerates with the row `active`, active-only mandatory-artefact and rework checks may
  become due and must be measured then.
