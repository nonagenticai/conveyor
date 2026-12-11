# Package C design review — 2026-12-10

Status: accepted · Review date: 2026-12-10 · Unit: conveyor#2159 (P0 of work package C) ·
Absorbs: #2093, #2094, #2095, #2098.

This is the design review the package P0 requires: each absorbed subject's design is cited, the live
state is measured with the command that produced it, and every gap is dispositioned either
`refined` (carried into the build this lane commits) or `accepted` (kept with its stated reason).
The worktree baseline is `origin/main@a2c2b72af4` (the claim commit on
`issue/2159-package-c-surface`); each absorbed unit body measured `main@f823ff9baa1206eebb9a04cbdad31b553ac1199b`
on 2026-12-10. A fact carried from a unit body or the parent #2159 P1–P4 rather than re-derived here
is marked **unit-body baseline**; a live probe that needs an operator session this review does not
hold is marked **NOT-MEASURED** with its exact command. #2097 is related only — it is delivered on
its own lane `issue/2097-perf-budgets` (PR #2151) and is not absorbed by this package. The P0 gate is
`scripts/ci/tests/package_c_review.sh` (to create): it asserts one section per absorbed unit, at least
ten `- Gap:` lines, and a `Disposition:` on every gap line.

---

## #2093 — strata: pinned-version, dedupe, degraded and the `documents.ingest` surface

### Design

Issue #2093 carries an empty body; its design is the parent #2159 P1 (absorbed from #2093) over
`docs/plans/slices/S15-capability-knowledge-memory.md`. S15 closes on eleven properties; four had no
target and one had a grep in place of a test (plan lines 209–217, 256). The unit adds the missing
targets — pinned-version (b), dedupe (f), runtime `knowledge_degraded` (c) and the no-second-vector-
store gate (i) — proves the live `strata_ingest` call behind `documents.ingest`, and asserts the
registry listing is 27 registered with zero unregistered.

### Live state

| # | Command | Observed |
|---|---|---|
| 1 | `grep -n 'fn \|#[ignore' crates/actions/tests/strata_live.rs` | The file opens `//! Live proof … #[ignore] by default`; one target exists — `#[ignore = "needs a reachable strata_rag (CONVEYOR_STRATA_RAG_URL)"]` on `a_document_is_ingested_queried_and_pruned_for_one_source` (lines 23–24). No pinned-version or dedupe target. |
| 2 | `grep -rln knowledge_degraded crates/api/tests crates/actions/tests` | Only `crates/api/tests/externals_declared.rs` names it. `crates/api/tests/capability_readiness.rs` exists but `grep -n 'knowledge_degraded\|degraded'` over it returns nothing — the readiness file does not assert the runtime degradation case. |
| 3 | `ls scripts/ci/tests/no_second_vector_store.sh` | Absent; the only gate today is the plan-text grep at S15 line 216. |
| 4 | `grep -rn 'documents\.ingest' crates/actions/tests/registry.rs`; `grep -c 'documents\.ingest' docs/design/data/actions.json` | Registered at `registry.rs:435`; the served dump carries one match. The registry comment records the S09 add as `153 → 180`. |
| 5 | `ls docs/evidence \| grep -i strata` | Empty — no recorded strata run receipt. |
| 6 | `curl -fsS https://conveyor.nonagentic.ai/api/actions -H "Authorization: Bearer $CONVEYOR_TOKEN" \| grep -c '"documents.ingest"'` | **NOT-MEASURED** — the design-review worktree holds no session bearer; the tree and served dump carry the registration (row 4), the deployed listing is owed to the build. |

### Gaps

- Gap: no pinned-version property (b) target — moving a pack version is untested against pinned hits. Disposition: refined — add `pinned_version_does_not_change_pinned_hits` to `crates/actions/tests/strata_live.rs` (STRATA.1).
- Gap: no dedupe property (f) target — two cards citing one source are not proven to stay two documents. Disposition: refined — add `two_cards_yield_two_documents` to `crates/actions/tests/strata_live.rs` (STRATA.2).
- Gap: `knowledge_degraded` has no runtime target; only the externals-declaration test names it, and the existing readiness file asserts no degraded case. Disposition: refined — add `crates/api/tests/knowledge_degraded.rs::unreachable_pack_after_start_reports_degraded` (STRATA.3).
- Gap: property (i) is a plan-text grep that matches prose. Disposition: refined — create `scripts/ci/tests/no_second_vector_store.sh` scanning SQL and migrations only, with a fixture that fails on a real vector column and passes a comment-only one (STRATA.4).
- Gap: no recorded live strata run receipt; the only live target is `#[ignore]`d. Disposition: refined — run the observed targets at the head and record the receipt (STRATA.5); if no reachable `strata_rag` exists at buildout, record the residual with its reason rather than a red test.
- Gap: `documents.ingest` is registered in the tree and the served dump, but the deployed listing has not been re-read and the front matter's "26 of 27" is stale. Disposition: refined — assert the live listing carries 27 registered with zero unregistered, after the deploy that carries this lane (STRATA.6).

---

## #2094 — receipts: the V4 release, live acceptance and the outstanding proofs

### Design

#2094 records every closure-listed release receipt and live proof at the exact revision (REL.1
V4 receipt, REL.2 a mismatched/short receipt is refused, REL.3 licence-gated model and router-plus-
laya legs, REL.4 S21's single reproducing command plus the v1-p66-1 delivery-card marker, REL.5/6
S07 and S09 acceptance runs, REL.7/8 runtime, deploy, rollback and budget proofs). The owner
decisions of 2026-12-10 in the unit body fix the measured benefit delta and the budget binding
(tenant default, programme and job overrides).

### Live state

| # | Command | Observed |
|---|---|---|
| 1 | `ls docs/evidence \| grep -iE 'release\|v4'` | `release-a58a34898f8f.md`, `T0-RELEASE-LAYERS.md`, `walk-p8-release.md`. A deployed-revision receipt exists for `a58a34898f8f`, not for the revision this lane deploys; the eight-probe V4 shape is unproven for the current revision. |
| 2 | `grep -n 'CTL=' scripts/ops-live-proof.sh` | Line 9: `CTL=${CTL:-$HOME/.claude/skills/conveyor-api/scripts/conveyor-ctl}` — the operator CLI lives in a host skill directory, not the repository. |
| 3 | `grep -rn ca155fada docs/evidence/register-1483-apply.jsonl` | T7-R1 (line 85) and T7-R2 (line 86) are open, `review_at 2026-12-15`: the live ops proof is deploy-bound at `ca155fada` and the deployed image must be verified no older. |
| 4 | `ls acceptance/programme/S09.toml`; `ls docs/plans/slices \| grep -E 'S07\|S21'` | `S09.toml` exists; `S07-requirements-search.md` and `S21-message-construction.md` exist. No S07/S09 acceptance receipt is recorded. |
| 5 | `ls scripts/ci/tests/release_receipts.sh scripts/ci/tests/rollback_drill.sh` | Both absent — REL.2's refusing receipt check and REL.8's rollback drill have no script yet. |
| 6 | deployed `CONVEYOR_GIT_SHA` — `grep ca155fada docs/evidence/register-1483-apply.jsonl` names the check `verify the deployed CONVEYOR_GIT_SHA is at least ca155fada` | **NOT-MEASURED** — reading the live deployed revision needs cluster/operator access this review does not hold; the register row records the gate, the build records the proof. |
| 7 | `python3 scripts/verify-claims.py --claim REL.3` (licence-gated model and router-plus-laya legs) | **NOT-MEASURED** — the sealed-token scratch-tenant chain (#2084) is operator-gated; no run receipt exists in the tree. |

### Gaps

- Gap: the V4 release receipt is not written at the deployed revision and its eight-probe shape has no refusing check. Disposition: refined — build `scripts/ci/tests/release_receipts.sh` (REL.1/2), refusing a receipt whose revision is not the deployed one or whose probe set is short.
- Gap: the licence-gated model and router-plus-laya legs have no run receipt. Disposition: refined — run both on the owner-approved scratch-tenant chain (REL.3) and record the receipt; the chain is documented on #2084, so this lane coordinates rather than re-implements it.
- Gap: the S21 verdict is not reproduced by one command and v1-p66-1 lacks the delivery-card marker. Disposition: refined — add S21's `## Gate` section and the marker, asserted by `scripts/ci/tests/licence_gated_proofs.sh` (REL.4).
- Gap: S07 and S09 acceptance runs are owed. Disposition: refined — record both against `acceptance/programme/` at the head (REL.5/6); each run owns its receipt.
- Gap: the runtime proofs (rehearsal, `ops-live-proof.sh`, T12 P7, rollback, benefit delta) are unrecorded and the live clause waits on `ca155fada`. Disposition: refined — build `ops-live-proof.sh`'s receipt mode and `scripts/ci/tests/rollback_drill.sh` (REL.7/8), proving the deployed revision carries `ca155fada` first.
- Gap: the budget binding is undecided. Disposition: refined — record the owner's 2026-12-10 decision: tenant-default binding with programme and job overrides, defaults recorded in the receipt (REL.8).
- Gap: `conveyor-ctl` lives in a host skill directory (`scripts/ops-live-proof.sh:9`), not the repository, so the operator path is host-dependent. Disposition: accepted — the operator path is documented and the deployment pods carry the CLI; the receipt names the exact `CTL` path used.

---

## #2095 — ui: the four-state specs, the no-fixture check and the meeting consoles

### Design

T18 closes on the four-state assertion (empty, error, happy, one refusal) for every destination with
the missing empty state added to Organisation, Procedures, Authoring and Improve (UI.1–UI.5); a
destination-generic no-fixture check (UI.6); the portfolio and programme tabs read live rather than
fixtures, with the manifest result asserted (UI.7–UI.10); the eight meetings suites and
`meetings.spec.ts` run at a rework head, with the console and the T9/T10 bindings as named
follow-ups (UI.11–UI.15); and the 1k-card load run carries a receipt at p95 ≤ 120 ms (UI.16).

### Live state

| # | Command | Observed |
|---|---|---|
| 1 | `grep -rln 'four-state\|four state' docs/design scripts` | Only `docs/design/data/issues.json` (data). No destination-generic four-state assertion exists in the design scripts. |
| 2 | `grep -rln 'no-fixture\|no_fixture' scripts docs/design` | Empty — no generic no-fixture check. |
| 3 | `ls apps/web/e2e/meetings.spec.ts apps/walk/e2e/portfolio-organisation/meetings.spec.ts` | Both suites exist; no run receipt is recorded. |
| 4 | `grep -n 'p95\|120' tests/load/board.js` | Line 45 declares `'http_req_duration{name:board_cards}': ['p(95)<=120']` (line 7 comments `p95 ≤ 120 ms at 20 rps`); no recorded run. |
| 5 | `ls scripts/ci/tests/ \| grep -iE 'four_state\|no_fixture\|meetings\|load_receipt\|web_bindings'` | None present — the five check scripts UI.5, UI.6, UI.11 and UI.16 name are uncreated. |
| 6 | unit-body baseline (`main@f823ff9baa`) | Only `portfolio.in_flight` is live; the WSJF-backlog, cadence and capacity tabs remain fixtures, and the manifest result is unasserted. |

### Gaps

- Gap: the four-state assertion is not uniform — the empty-state case is absent from Organisation, Procedures, Authoring and Improve, and there is no uniformity check. Disposition: refined — add the empty-state case to the four destination specs and create `scripts/ci/tests/web_four_state.sh` refusing a spec that omits a state (UI.1–UI.5).
- Gap: no destination-generic no-fixture check; the rule is asserted only for portfolio, programme and ADM. Disposition: refined — create `scripts/ci/tests/web_no_fixture.sh`, refusing any destination route that renders a static fixture (UI.6).
- Gap: the portfolio and programme tabs remain fixtures except `portfolio.in_flight`, and the manifest result is not asserted. Disposition: refined — read the WSJF-backlog, cadence and capacity tabs live and assert the manifest result (UI.7–UI.10); any tab whose action has not landed yet is named as an accepted residual, not silently kept.
- Gap: the meetings suites exist but no run receipt at a rework head exists, and the `/meetings` console plus the T9 `governance_body` and T10 `programme_cadence` bindings are follow-ups. Disposition: refined — run the eight suites and `meetings.spec.ts` at the head and record the receipt (UI.11), and carry the console and bindings as their named follow-up units (UI.12–UI.15).
- Gap: the load threshold is declared but never run. Disposition: refined — run `tests/load/board.js` at 1k cards at the head and record the receipt (UI.16); a host without k6 records the residual with its reason.

---

## #2098 — seed: the workflow catalogue, laya shape and retention rows

### Design

S13/S11/S16/S17 close on the shipped workflow catalogue with an asserting test and a ledger row that
carries commit, test and evidence (SEED.1/2); the laya, bus and map open questions decided rather
than left at plan defaults (SEED.3–SEED.5); the live-router rehearsal with a real provider response
(SEED.6); and the seed/retention/procedure defaults carrying receipts — the pinned parquet and byte-
comparison (SEED.7), the RLS run (SEED.8), the carried sandbox gap (SEED.9), the two prune rows
(SEED.10), the procedure defaults and §7 gate (SEED.11), the plan refusal-code/migration drift
(SEED.12) and the S15 arm plus Tranche 6 authorisation (SEED.13).

### Live state

| # | Command | Observed |
|---|---|---|
| 1 | `ls seed/processes/workflows`; `ls scripts/ci/tests \| grep -i seed` | `catalogue.yaml` exists. The seed tests are `seed_adr_register.sh`, `seed_proof.sh`, `seed_status_drift.sh`; no `seed_workflows.sh` asserts the catalogue. The unit body's "not shipped" is stale. |
| 2 | `ls scripts/ci/check_seed_workflows.py scripts/ci/tests/seed_workflows.sh` | Both absent — SEED.2 and the `--map-decisions`, `--sandbox`, `--procedure-defaults`, `--plan-drift`, `--decisions` checks have no implementation. |
| 3 | `ls seed/benchmark` | JSON locks only (`verified50-v1.json`, `images-verified50-v1.lock.json`); no pinned parquet. |
| 4 | `grep -rn prune seed/processes` | Empty — no prune rows in the seed. |
| 5 | `grep -n 'default' docs/plans/slices/S11-procedures.md` | The S11 defaults are plan text (the 2026-11-09 amendment), not a recorded decision. |
| 6 | `curl -sS -X POST https://conveyor.nonagentic.ai/api/actions … -d '{"action":"laya.invoke","output":{}}'` (SEED.3); `bash scripts/ci/tests/seed_workflows.sh --router-rehearsal` (SEED.6) | **NOT-MEASURED** — the live laya call and the router rehearsal need a session bearer, a router token and a live provider this review does not hold; no receipt exists in the tree. |

### Gaps

- Gap: the workflow catalogue is shipped but nothing asserts it, and `v1-s13-1`'s ledger row has no backed claim. Disposition: refined — create `scripts/ci/tests/seed_workflows.sh` and `scripts/ci/check_seed_workflows.py`, asserting the catalogue's shape and the ledger row's commit/test/evidence (SEED.1/2).
- Gap: the laya, bus and map open questions carry plan defaults, not decisions. Disposition: refined — decide them in the plan, record the live laya request/response shape under `docs/evidence/seed-workflows/`, and put the bus proof beside the build (SEED.3–SEED.5).
- Gap: the live-router rehearsal has no recorded receipt. Disposition: refined — run the rehearsal with a router token and a real provider response and record the receipt with the provider response id (SEED.6).
- Gap: the pinned parquet is absent, so the reproduction cannot re-run from the tree. Disposition: refined — pin the parquet and record the byte-comparison receipt, or record the accepted absence with its reason; the review invents no hash (SEED.7).
- Gap: the RLS probe is a development-database observation with no receipt, and the live sandbox proof is absent. Disposition: refined — record the `benchmark_rls.rs` CI receipt (SEED.8) and carry the absent `sandbox_live`/grading node as a tracked gap, never claimed met (SEED.9).
- Gap: the two prune rows are missing and S11's defaults, §7 gate, refusal-code/migration drift, S15 arm and Tranche 6 authorisation are undecided. Disposition: refined — add both prune rows with their catalogue bindings (SEED.10) and record the S11/S15/T6 decisions in the record, asserted by the seed checks (SEED.11–SEED.13).

---

## Disposition summary

| Unit | Lane | Disposition |
|---|---|---|
| #2093 | this lane | refined — six build targets: STRATA.1–STRATA.6; one live-listing row NOT-MEASURED (session bearer) |
| #2094 | this lane | refined — REL.1–REL.8, live receipts at the deployed revision; two live rows NOT-MEASURED (deployed revision, licence-gated legs) |
| #2095 | this lane | refined — UI.1–UI.16: four-state/no-fixture, live tabs and manifest, meetings and load receipts |
| #2098 | this lane | refined — SEED.1–SEED.13: catalogue assertion, decisions, parquet, RLS receipt, prune rows; one live row NOT-MEASURED (laya/router rehearsal) |

Twenty-four gaps are recorded; every one carries a disposition. The `refined` gaps name the build
target the absorbed unit's acceptance defines, and this review commit is the design/decision commit
P0 requires — the build follows it on this lane. The single `accepted` gap (the host-dependency of
`conveyor-ctl`) keeps the live state with its reason. The five NOT-MEASURED rows name the exact live
probe and are owed by the build, not by this review.
