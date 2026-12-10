# Package C design review — 2026-12-10

Status: accepted · Review date: 2026-12-10 · Unit: conveyor#2115 (P0 of work package C) ·
Absorbs: #2093, #2094, #2095, #2097, #2098.

This is the design review P0 requires: each absorbed subject's design is cited, the live state is
measured with the command that produced it, and every gap is dispositioned either `refined`
(carried into the build this lane commits) or `accepted` (kept with its stated reason, or owned by
a named external lane). The baseline is the claim commit `e1682cdd` = `main@a2c2b72af4`; a
measurement carried from the package or unit body (baselines `main@f823ff9baa` / `main@2d21f4d61a`)
is marked **unit-body baseline**. The P0 gate is `scripts/ci/tests/package_c_review.sh`
(PKGC.REVIEW.1/2): it asserts one section per absorbed unit, at least ten gap lines, and a
disposition on every gap line, with its own failure-path fixtures.

## #2093 — strata: pinned-version, dedupe, degraded and the documents.ingest surface

### Design

S15 (`docs/plans/slices/S15-capability-knowledge-memory.md`) closes on eleven properties; four had
no target and one had a grep instead of a test. The unit adds the missing targets — pinned-version
(b), dedupe (f), runtime `knowledge_degraded` (c) and the no-second-vector-store gate (i) — proves
the live `strata_ingest` call behind `documents.ingest`, and registers the action so the listing is
27 of 27 with zero unregistered (S09 user story R9, `docs/evidence/tranche-review/inputs/v4/delivery/S09-user-stories.md:28`).

### Live state

| # | Command | Observed |
|---|---|---|
| 1 | `grep -n 'fn \|ignore' crates/actions/tests/strata_live.rs` | one `#[ignore]` live test, `a_document_is_ingested_queried_and_pruned_for_one_source`; no pinned-version or dedupe target |
| 2 | `grep -rln knowledge_degraded crates/api/tests crates/actions/tests` | only `crates/api/tests/externals_declared.rs` — no runtime `knowledge_degraded` target |
| 3 | `ls scripts/ci/tests/no_second_vector_store.sh` | absent; the only gate is the plan-text grep at `docs/plans/slices/S15-capability-knowledge-memory.md:180` (`pgvector\|hnsw\|embedding` over `crates/` and `migrations/`, which matches prose) |
| 4 | `grep -rn documents.ingest crates/actions/tests/registry.rs` and `grep -c documents.ingest docs/design/data/actions.json` | registered at `registry.rs:435`; the served dump carries it (1 match) — the front matter's "26 of 27" is stale, the live listing is the proof |
| 5 | `ls docs/evidence \| grep -i strata` | empty — no recorded strata run receipt |

### Gaps

- Gap: no pinned-version property (b) target — a version move is untested against pinned hits. Disposition: refined — add `pinned_version_does_not_change_pinned_hits` to `crates/actions/tests/strata_live.rs` (STRATA.1), runnable against `CONVEYOR_STRATA_RAG_URL` and recorded as a receipt.
- Gap: no dedupe property (f) target — two cards citing one source are not proven to stay two documents. Disposition: refined — add `two_cards_yield_two_documents` to `crates/actions/tests/strata_live.rs` (STRATA.2).
- Gap: `knowledge_degraded` has no runtime target; only the externals-declaration test names it. Disposition: refined — add `crates/api/tests/knowledge_degraded.rs::unreachable_pack_after_start_reports_degraded` (STRATA.3).
- Gap: property (i) is a plan-text grep that matches prose. Disposition: refined — create `scripts/ci/tests/no_second_vector_store.sh`, scanning SQL and migrations only, with a fixture that fails on a real vector column and passes a comment-only one (STRATA.4).
- Gap: no recorded live strata run receipt; the only live target is `#[ignore]`d and no receipt exists. Disposition: refined — run the ignored targets at the head and record the receipt (STRATA.5); if no reachable `strata_rag` exists at buildout, record the residual with its reason rather than a red test.
- Gap: `documents.ingest` is registered in the tree and the served dump but the deployed listing has not been re-read since. Disposition: refined — assert the live listing carries 27 of 27 with zero unregistered after the deploy that carries this lane (STRATA.6).

## #2094 — receipts: the V4 release, live acceptance and the outstanding proofs

### Design

S14/S21/S07/S09 close on recorded receipts: one V4 release receipt at the deployed revision with
eight probe receipts (REL.1/2), the licence-gated model and router-plus-laya legs (REL.3), the S21
verdict reproduced by one command and the v1-p66-1 delivery-card marker (REL.4), the S07 and S09
acceptance runs (REL.5/6), and the runtime, deploy, rollback and budget proofs (REL.7/8). Owner
decisions of 2026-12-10 recorded in the unit body fix the measured benefit delta and the budget
binding (tenant default, programme and job overrides).

### Live state

| # | Command | Observed |
|---|---|---|
| 1 | `head -20 docs/evidence/release-a58a34898f8f.md` | a deployed-revision receipt exists for `a58a34898f8f` (2026-12-07), not for the revision this lane deploys; the eight-probe V4 shape is unproven for the current revision |
| 2 | `sed -n '28p' scripts/ops-live-proof.sh` | `CTL` defaults to `$HOME/.claude/skills/conveyor-api/scripts/conveyor-ctl` — not in the repository |
| 3 | `grep -rn ca155fada docs/evidence/register-1483-apply.jsonl` | T7-R1 and T7-R2 are open: the live ops proof is deploy-bound at `ca155fada` and the deployed image must be verified no older |
| 4 | `ls acceptance/programme/S09.toml`; `ls docs/evidence \| grep -iE 'release\|v4'` | `S09.toml` exists; no S07/S09 acceptance receipt is recorded |
| 5 | `ls docs/plans/slices \| grep S07` | `S07-requirements-search.md` exists; S21's plan and the v1-p66-1 card marker are the unit's build targets |

### Gaps

- Gap: the V4 release receipt is not written at the deployed revision and its eight-probe shape has no refusing check. Disposition: refined — build `scripts/ci/tests/release_receipts.sh` (REL.1/2), refusing a receipt whose revision is not the deployed one or whose probe set is short.
- Gap: the licence-gated model and router-plus-laya legs have no run receipt. Disposition: refined — run both on the owner-approved scratch-tenant chain (REL.3) and record the receipt; the chain is documented on the #2084 lane, so this lane coordinates rather than re-implements it.
- Gap: the S21 verdict is not reproduced by one command and v1-p66-1 lacks the delivery-card marker. Disposition: refined — add S21's `## Gate` section and the marker, asserted by `scripts/ci/tests/licence_gated_proofs.sh` (REL.4).
- Gap: S07 and S09 acceptance runs are owed. Disposition: refined — record both against `acceptance/programme/` at the head (REL.5/6); the runs own their receipts.
- Gap: the runtime proofs (rehearsal, `ops-live-proof.sh`, T12 P7, rollback, benefit delta) are unrecorded and the live clause waits on `ca155fada`. Disposition: refined — build `scripts/ops-live-proof.sh`'s receipt mode and `scripts/ci/tests/rollback_drill.sh` (REL.7/8), proving the deployed revision carries `ca155fada` first.
- Gap: the budget binding is undecided. Disposition: refined — record the owner's 2026-12-10 decision: tenant-default binding with programme and job overrides, defaults recorded in the receipt (REL.8).
- Gap: `conveyor-ctl` lives in a host skill directory, not the repository, so the operator path is host-dependent. Disposition: accepted — the operator path is documented and the deployment pods carry the CLI; the receipt names the exact `CTL` path used.

## #2095 — ui: the four-state specs, the no-fixture check and the meeting consoles

### Design

T18 closes on the four-state assertion (empty, loading, error, data) with the empty-state case on
Organisation, Procedures, Authoring and Improve; a destination-generic no-fixture check; the
portfolio and programme tabs driven by live results rather than fixtures; the eight meetings
suites and `meetings.spec.ts` run at a rework head, with the console and bindings as named
follow-ups; and a recorded load receipt (p95 ≤ 120 ms).

### Live state

| # | Command | Observed |
|---|---|---|
| 1 | `grep -rln 'four-state\|four state' docs/design scripts` | no destination-generic four-state assertion in the design scripts |
| 2 | `grep -rln 'no-fixture\|no_fixture' scripts docs/design` | empty — no generic no-fixture check |
| 3 | `ls apps/web/e2e/meetings.spec.ts apps/walk/e2e/portfolio-organisation/meetings.spec.ts` | both suites exist; no run receipt is recorded |
| 4 | `sed -n '7p;45p' tests/load/board.js` | p95 ≤ 120 ms declared as a k6 threshold; no recorded run |
| 5 | unit-body baseline (`main@2d21f4d61a`) | only `portfolio.in_flight` is live; WSJF-backlog, cadence and capacity tabs remain fixtures; the manifest result is unasserted |

### Gaps

- Gap: the four-state assertion lacks the empty-state case on four destinations and there is no destination-generic no-fixture check. Disposition: refined — add the empty-state case and a generic no-fixture assertion to the T18 suites (P1.1), refusing a fixture-backed result by name.
- Gap: the portfolio and programme tabs remain fixtures except `portfolio.in_flight`, and the manifest result is not asserted. Disposition: refined — assert the manifest result and keep the remaining tabs' fixtures as accepted until their actions land (P2.1).
- Gap: the meetings suites exist but no run receipt at a rework head exists. Disposition: refined — run both suites at the head and record the receipt (P3.1); the console and bindings are named follow-up units, not silently folded in.
- Gap: the load receipt is declared but not run. Disposition: refined — run `tests/load/board.js` at the head and record the receipt (P4.1); a host without k6 records the residual with its reason.

## #2097 — platform (external lane)

The unit is claimed on its own lane: `issue/2097-perf-budgets` at `ead9d06a` (issue #2097,
`status:claimed`). This package does not duplicate it. The unit's measurements (CI speed budgets,
cache/database/concurrency evidence, the standing-gate text) are delivered there, and this package
cites the receipts its lane records.

### Live state

| # | Command | Observed |
|---|---|---|
| 1 | `git ls-remote --heads origin 'issue/2097-*'` | `issue/2097-perf-budgets` at `ead9d06a` |
| 2 | `grep -rn rbuild docs/plans/slices/S19-eval-builder.md` | the `rbuild` block is opened as historical at line 70; the plan-freshness fix is #2096's, owned by package A (#2113) |
| 3 | unit-body baseline | budgets stated not measured; no sccache, cache-persistence or disposable-PG evidence; no run receipt for the no-timers gate |

### Gaps

- Gap: the CI speed budgets and cache/concurrency evidence are unmeasured. Disposition: accepted — owned by the external lane `issue/2097-perf-budgets`; this package cites the receipt and adds no second measurement path.
- Gap: S19/S20 still name `rbuild` outside the historical framing. Disposition: accepted — the plan-freshness fix belongs to #2096 under package A (#2113); duplicating it here would fork the same files.

## #2098 — seed: the workflow catalogue, laya shape and retention rows

### Design

S13/S11 close on the shipped workflow catalogue with an asserting test, the laya/bus/map open
questions decided rather than left at plan defaults, and the seed/retention/procedure defaults
carrying receipts (the pinned parquet, the reproduction and RLS run, the two prune rows, S11's
defaults).

### Live state

| # | Command | Observed |
|---|---|---|
| 1 | `ls seed/processes/workflows` and `git log -2 origin/main -- seed/processes/workflows` | `catalogue.yaml` exists, added by #1959/#1868; the unit body's "not shipped" is stale |
| 2 | `ls scripts/ci/tests \| grep -i seed` | `seed_adr_register.sh`, `seed_proof.sh`, `seed_status_drift.sh`; no `seed_workflows.sh` asserts the catalogue |
| 3 | `ls seed/benchmark` | JSON locks (`verified50-v1.json`, `images-verified50-v1.lock.json`); no pinned parquet |
| 4 | `grep -rn prune seed/processes` | no prune rows in the seed |
| 5 | `grep -n default docs/plans/slices/S11-procedures.md` | the S11 defaults are plan text, not a recorded decision |

### Gaps

- Gap: the workflow catalogue is shipped but nothing asserts it. Disposition: refined — create `scripts/ci/tests/seed_workflows.sh` asserting the catalogue's shape and its binding to the seeded processes (P1.1).
- Gap: the laya, bus and map open questions carry plan defaults, not decisions. Disposition: refined — decide them in the plan and record the bus proof as a receipt instead of a CI-only observation (P2.1).
- Gap: the pinned parquet is absent. Disposition: refined — pin the parquet, or record the accepted absence with its reason; the review does not invent a hash (P3.1).
- Gap: no reproduction or RLS run receipt exists for the seed. Disposition: refined — record the reproduction and RLS run at the head (P3.1).
- Gap: the two prune rows are missing. Disposition: refined — add both rows with their catalogue bindings (P3.2).
- Gap: S11's defaults are undecided. Disposition: refined — record the decision in S11 and assert it in the seed test (P3.2).

## Disposition summary

| Unit | Lane | Disposition |
|---|---|---|
| #2093 | this lane | refined — six build targets: STRATA.1–6 |
| #2094 | this lane | refined — REL.1–8, live receipts at the deployed revision |
| #2095 | this lane | refined — four-state/no-fixture, manifest assertion, meetings and load receipts |
| #2097 | external lane `issue/2097-perf-budgets` (HEAD `ead9d06a`) | accepted — delivered on its own lane; package C cites its receipts |
| #2098 | this lane | refined — catalogue assertion, decisions, parquet, RLS receipt and prune rows |

Every refined gap above names the build target the absorbed unit's acceptance defines; this
review commit is the design/decision commit P0 requires, and the build follows it on this lane.
The two accepted gaps are explicitly owned elsewhere and are not duplicated here.
