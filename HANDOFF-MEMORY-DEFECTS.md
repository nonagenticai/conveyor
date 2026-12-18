# Handoff — memory-system defect fixes (MEM-1 … MEM-11), session 12 (final offline closure)

**Worktree:** `/Users/georgedekker/Movies/nonagenticai/conveyor/.worktrees/lane-memory-defects`
**Branch (local only, NOT pushed, no upstream):** `lane/memory-defects`
**Base / merge-base:** `origin/main` `0f8a645d09ea91e6af8cdeb2a459c6ff755e6a75` (merged at `7d103ec3b2`; remote main unchanged at session end — checked with `git ls-remote origin main`)
**HEAD:** `8a76c5f74f4950703fc46310c069c5fc0359e92b`
**vs `origin/main`:** 99 files, +29,394 / −1,163; 36 commits
**Working tree:** clean except two UNTRACKED files (this handoff and the issue body draft):
- `HANDOFF-MEMORY-DEFECTS.md` (this file)
- `ISSUE-3044-DRAFT.md` — corrected body for existing open issue **#3044** (validated offline: `python3 scripts/ci/board.py --contract-body ISSUE-3044-DRAFT.md` → `the issue content contract is complete`, exit 0)

**Nothing was pushed and no remote state was changed this session** (no `git push`, no `gh issue edit`, no PR).

## Session-12 commits (all local, signed off)

- `66a75df127` — walk: re-freeze census for the two memory actions and record their exemptions
  (`walk-census.json` 1178 actions; `walk-exemptions.json` real signer `conveyor#3044 delivery
  author`, 30-day entries for `memory.digest_rebuild` and `memory.record_expire`; `world.json`).
- `54c4509160` — spec: regenerate `served-spec.lock.json` (1221 operations; +2 new actions; 10
  changed: `GET /api/actions`, five annotations ops, `memory.recall`, `memory.records_list`,
  `memory.remember`, `review.artifacts`). Generated from the built lane binary via
  `scripts/ci/served-spec-lock.sh`; `--check` passes against the binary.
- `1d529befb1` — claims: add `memory.digest_rebuild` / `memory.record_expire` rows (read-proof
  evidence classified by the official sweep against the built server's served manifest on a
  throwaway PG19; both write-class, UNPROVEN, residual #2997), bind both in
  `scripts/claims/write-bindings.json`, update the test pins (612 writes; 551 bindings).
- `f1dafc3e3f` — parity test: move the five curated memory expectations OUTSIDE the
  `BEGIN/END registry-gen` block; the generator omits actions with curated samples, so
  `scripts/ci/tests/registry_gen.sh` now passes (37/37). Fixes the `policy` CI job red.
- `7d103ec3b2` — merge `origin/main` (`0f8a645d09`, #3053) locally; no conflicts.
- `4c0942f193` — retro close validation before dedupe + neutral Conflict wording
  (`the {what} was refused: {why}`) + kata `map_err` moves `key`; 3 regression tests.
- `7177f8dea3` — promotion re-projection keeps the lesson's recorded reviewer (both branches
  `current.reviewed_by.or(reviewer)`; passage upsert `COALESCE(p.reviewed_by, EXCLUDED...)`);
  regression test; last-use key clone removed.
- `c966863670` — strengthened `memdef.4` prompt test (compiles seeded `agent@2` with hostile
  memory/prior-step text + oversized history, asserts escaped framing/budget and manifest bounds;
  supplies a minimal `ProcessFacts` because the seeded run has no procedure); plan test accepts
  `work_package_memory_card_idx`; digest loop zip; last-use clones removed (domain + server test).
- `8a76c5f74f` — `docs/evidence/v2-coverage.{json,md}` refreshed by `build-v2-coverage.py`
  (memory action domain now found).

## Validation this session (measured)

**First real compile signal — passed.** Built the server binary with the sanctioned interactive
route:
`~/.claude/scripts/cargo-guard.py build --locked -p conveyor-server --bin conveyor` with lane-unique
profile configs for `conveyor-store`, `conveyor-actions`, `conveyor-actions-derive`,
`conveyor-domain`, `conveyor-api`, `conveyor-server` (`--config 'profile.dev.package.<pkg>.opt-level=1'`).
- The first plain `cargo-guard build` hit the known shared-target stale-artifact trap: 15 fake
  "missing symbol/field" errors from a foreign worktree's rlibs (all symbols exist in this tree).
  The lane-unique configs forced a real rebuild: **exit 0, `Finished dev profile in 7m 19s`** at
  `66a75df127`; binary verified (`grep -a` finds `memory.digest_rebuild`=11, `memory.record_expire`=4).
  A second rebuild at final HEAD `8a76c5f74f` (same lane-unique configs) → **exit 0, `Finished dev
  profile in 5m 47s`**; binary copied to `/tmp/lane-mem-s12-conveyor2`, verified (`memory.digest_rebuild`=11,
  `memory.record_expire`=4) and `served-spec-lock.sh --check` against it → `served-spec lock OK`
  (1221 operations, no lock diff).
- No test target or clippy was compiled/run locally (owner rule); `preflight.yml` remains the
  first clippy/all-targets compile verdict and PR CI the first test execution.

**Served-spec lock.** `bash scripts/ci/served-spec-lock.sh --binary /tmp/lane-mem-s12-conveyor --write`
→ 1221 operations; `--check` → `served-spec lock OK: served-spec.lock.json matches the built document`.
Delta exactly as predicted: added `POST /api/actions/memory.digest_rebuild/invocations`,
`POST /api/actions/memory.record_expire/invocations`; changed `GET /api/actions`, the five
annotations operations, `memory.recall`, `memory.records_list`, `memory.remember`,
`review.artifacts`.

**Local server smoke + claims read-proof** (throwaway PG19 on port 55460, Redis 56410, HTTP 8945;
torn down, no residue): `conveyor migrate --dev-seed` applied 219 migrations + seeded dev tenants,
`conveyor migrate --test-tenant fixtures/conveyor-test.json` succeeded, `conveyor serve` answered
`GET /api/actions` 200 with `Bearer dev:alice`; verify-claims' own `probe_actions` classified the
two new actions from that served manifest (0 failures; both UNPROVEN write-class with
`probe_id: read-proof`, `detail.effect: write` — identical shape to `memory.record_exclude`; no
PROVEN verdict was typed or invented).

**Offline gates at final HEAD — all exit 0:**
- `early-gate.sh` (after main merge: shell 35, python 173, workflows 22, fixtures)
- `check-registry-invariants.py --root . --check` (1178 actions) and `scripts/ci/tests/registry_gen.sh` (37/37)
- `check-migration-ledger.py --check` (219 migrations), `check-skills.py --check` (30 skills/4 agents)
- `check-data-architecture.py --check` (297 tables / 3656 columns), `check-data-governance.py --check` (297/297)
- `scripts/ci/tests/data_metadata_management.sh` (5 passed)
- `build-walk-coverage.py --check --game` (routes 79, actions 1178, gaps 0), `--self-test` (0 failing)
- `scripts/ci/tests/walk_coverage.sh` (all 10 ok), `scripts/ci/tests/walk_grounding.sh` (all cases passed)
- `scripts/ci/walk-grounding-check.py --actions --served served-spec.lock.json` (1178 grounded, 0 app-only)
- `scripts/ci/walk-grounding-check.py --routes --record docs/evidence/walk-census.json` (79 routes, 0 unmapped)
- `served-spec-lock.sh --self-test` (7/7), `served-spec-lock.sh --check` (OK at the 66a75df binary and again at the final-HEAD `8a76c5f74f` binary, 1221 operations)
- `verify-claims.py --check` (3561 observations; 0 await intake), `--writes --bindings` (686 writes:
  write 612, destructive 45, spend 28, send 1; bound 557, residual 129, unbound 0)
- `action-residuals.py --check` (166 named), `generate-write-bindings.py --check` (551 bindings / 130 residuals)
- `scripts/ci/tests/test_verify_claims.py` (53 tests OK, 1 skipped; both previous red tests now pass)
- `build-v2-coverage.py --check`, `check-claims-feed.py`, `test_claims_feed.py`
- `scripts/ci/tests/coverage_open_units.sh` (5 passed), `issue_registry_fresh.sh` (6 passed; both from merged main)
- `design-pack.sh --self-test` (9 passed)
- `cargo metadata --locked --format-version 1`, `cargo fmt --all -- --check`, `rustfmt --edition 2024 --check` on all changed `.rs`, `git diff --check`
- `board.py --contract-body ISSUE-3044-DRAFT.md` (complete)
- SPEC pin: `shasum -a 256 docs/SPEC_V2.md` = `db072df33417f055c014fde1e1aaeb7d4aa2d23a10b9f34dcc814697631a05e8` == `SPEC_V2_SHA256` in `crates/actions/src/proof/programme.rs` (unchanged this session).

**PG19 probe (read-only agent).** Fresh apply migrations `0001..0222` + `grants-runtime.sql` clean;
catalog checks (0217–0222 tables/indexes/FKs/RLS/grants), 299 direct SQL statements + 92 dynamic
templates + 388 test SQL prepared (0 SQL errors), prune detach SQL executed against real rows, semantic
probes for active predicate, digest leaf/marker/read model, and EXPLAIN (no executing Sort, no SubPlan,
uses 0222 indexes, forced RLS/grants verified). Cluster stopped and removed; no migration edits.

**Agent rounds this session:**
- Wave 1 (10 read-only agents): compile-by-reading A/B (COMPILE-CLEAN by reading); clippy predictor
  (found 4–6 probable lints → fixed); test audit (found memdef.4 weak test, plan index
  brittleness, scenario companion-coverage note, fixed/recorded); adversarial `validator-deep`
  (NO: 2 MED — retro close validation bypass, promotion re-projection reviewer overwrite → fixed);
  PG19 probe PASS; PR-CI impact audit (found offline-provable reds: `registry_gen.sh` curated
  samples inside generated block, stale lock, walk census/grounding, claims intake → all fixed
  offline except the runtime/test-execution checks); served-spec lock delta audit; enhancement
  scout (Conflict wording); continuation audit (issue #3044, runbook gaps).
- Wave 2 (3 disjoint fix agents): retro/wording; promotion reviewer; tests/clippy. Manager also
  repaired the new prompt test's missing process fact after reading `facts_for_run_with_selection_tx`.
- Wave 3 validators: `validator-fast` on `4c0942f193` PASS, on `7177f8dea3` PASS, on `c966863670`
  PASS (read-compile + exact assertion arithmetic against the implementation).
- One remaining static risk: the tests and clippy have never been executed; `preflight.yml` and PR
  CI are their first execution.

## Units — status (MEM-1 … MEM-11)

All eleven remain implemented (session 1) and repaired/validated rounds 1–11. Session 12:
- **MEM-8/9** — retro close validation ordering; Conflict wording; promotion re-projection reviewer
  provenance + passage upsert reviewer precedence.
- **MEM-3** — memdef.4 test now compiles agent@2 with hostile memory/prior-step text and asserts
  framing/budget/manifest; **MEM-10** — filtered plan accepts `work_package_memory_card_idx`;
  **MEM-4** — digest loop zip (behaviour identical).
- **MEM-5/11 / surface** — served-spec lock, walk census/exemptions, claims ledger/bindings, parity
  generator, v2-coverage refreshed.
- No migrations changed this session; migrations remain `0217_active_memory.sql` …
  `0222_read_model_indexes.sql` (next free `0223`).

## Files changed this session (committed, `7d103ec3b2^..HEAD` plus earlier session-12 commits)

`apps/server/tests/memory_consolidate.rs`, `apps/walk/data/world.json`,
`crates/actions/src/spine/mod.rs`, `crates/actions/tests/parity_http_mcp.rs`,
`crates/domain/src/memory.rs`, `crates/domain/tests/prompt_memory.rs`,
`crates/store/src/lesson.rs`, `crates/store/src/source.rs`, `crates/store/src/spine.rs`,
`crates/store/tests/lesson.rs`, `crates/store/tests/memory_records_plan.rs`,
`crates/store/tests/prompt_catalogue.rs`, `crates/store/tests/retro.rs`,
`docs/evidence/claims.json`, `docs/evidence/v2-coverage.json`, `docs/evidence/v2-coverage.md`,
`docs/evidence/walk-census.json`, `docs/evidence/walk-exemptions.json`,
`scripts/ci/tests/test_verify_claims.py`, `scripts/claims/write-bindings.json`,
`served-spec.lock.json`.

Untracked session artifacts: `HANDOFF-MEMORY-DEFECTS.md`, `ISSUE-3044-DRAFT.md`.

## Full list of files on the branch vs `origin/main` (99 files)

Use `git diff --name-only origin/main...HEAD` for the exact list; the 99 files are:

Migrations (new): `migrations/0217_active_memory.sql`, `0218_prune_fk_safety.sql`,
`0219_tenant_memory_store.sql`, `0220_memory_provenance.sql`, `0221_lesson_integrity.sql`,
`0222_read_model_indexes.sql`.

Store: `crates/store/src/{annotations,lesson,memory,memory_records,migrate,prompt,prune,review,run,seed,source,spine}.rs`,
`crates/store/src/prompts/{mod.rs,agent_v2.md}`;
store tests: `crates/store/tests/{lesson,memory,memory_records_plan,privileges,prompt_catalogue,retro,run_memory,s16_prune,seed_runnability}.rs`.

Actions: `crates/actions/src/{annotations,lesson,lib,review}.rs`, `crates/actions/src/board/assign.rs`,
`crates/actions/src/documents/ingest.rs`, `crates/actions/src/integrations/strata.rs`,
`crates/actions/src/proof/programme.rs`, `crates/actions/src/prompt/mod.rs`,
`crates/actions/src/spine/mod.rs`, `crates/actions/src/memory/{mod,recall,records,remember,store,digest_rebuild}.rs`;
actions tests: `crates/actions/tests/{annotations,artifact_review,knowledge_read_models,lessons,parity_http_mcp,prompt_knowledge,registry}.rs`.

Domain / API / server / web: `crates/domain/src/{memory,prompt}.rs`,
`crates/domain/tests/prompt_memory.rs`, `crates/api/src/lib.rs`,
`apps/server/src/{memory_consolidate,worker}.rs`, `apps/server/tests/{memory_consolidate,prune}.rs`,
`apps/walk/data/world.json`, `apps/web/src/screens/{evals,knowledge,memory,review,run_detail,sources}.rs`,
`apps/web/e2e/{artifact-review,knowledge,permission-absent}.spec.ts`, `apps/web/e2e/domains/memory.spec.ts`.

Docs / evidence / data catalogue: `docs/KNOWLEDGE-MEMORY.md`, `docs/SPEC.md`, `docs/SPEC_V2.md`,
`docs/design/STUDIO-SPEC.md`, `docs/plans/{01-CONTRACT,02-DATA-ARCHITECTURE}.md`,
`docs/plans/merqi/M2/artifact-review-surfaces.md`,
`docs/decisions/{0009,0015,0028}*.md`, `docs/design/data/actions.json`,
`docs/design/architecture.js`, `docs/design/learning.js`, `docs/design/scripts/check-workbench.cjs`,
`docs/design/architecture/{data-architecture.md,data-entities.json}`,
`docs/design/architecture/diagrams/memory-lifecycle.{mmd,light.svg,dark.svg}`,
`docs/evidence/{claims.json,v2-coverage.json,v2-coverage.md,walk-census.json,walk-exemptions.json}`,
`scripts/grants-runtime.sql`, `scripts/claims/write-bindings.json`,
`scripts/ci/tests/test_verify_claims.py`, `served-spec.lock.json`.

## READ FIRST — issue #3044 already exists (adopt, do NOT create a duplicate)

- `gh issue view 3044 --repo nonagenticai/conveyor`: OPEN, labels `unit`, `status:ready`, `T0`; no PR,
  no remote branch matching `3044` or `memory-defects` (recheck before claiming); `board.py
  --claim-check 3044` exits 0. The body is stale — replace it with `ISSUE-3044-DRAFT.md`:
  ```bash
  gh issue edit 3044 --repo nonagenticai/conveyor --body-file ISSUE-3044-DRAFT.md
  python3 scripts/ci/board.py --repo nonagenticai/conveyor --contract 3044
  python3 scripts/ci/board.py --repo nonagenticai/conveyor --dor 3044
  python3 scripts/ci/board.py --repo nonagenticai/conveyor --claim-check 3044
  ```
- Claim mechanics per `docs/plans/03-DELIVERY.md` §Claim: run the four checks; label
  `status:claimed` + remove `status:ready`; post the claim comment
  `Claimed. Branch \`issue/3044-<slug>\` at \`<sha>\`.`; record the `## Claim` table
  (Branch `issue/3044-<slug>`, PR head `issue/3044-<slug>`, HEAD sha, Session, Updated,
  Adopted-from `lane/memory-defects`) and update HEAD on every push.
- Source work lives in this existing worktree `.worktrees/lane-memory-defects`; push its HEAD to the
  issue branch: `git push origin HEAD:refs/heads/issue/3044-<slug>` (never force; remote
  `issue/3044-<slug>` becomes the PR head). Verify `git ls-remote --heads origin
  refs/heads/issue/3044-<slug>` equals `git rev-parse HEAD`.
- `ISSUE-3044-DRAFT.md` has twelve scenarios `@verify=memdef.1..12`, all tagged exactly once in
  branch-changed tests (memdef.1 `crates/store/tests/memory.rs`; 2/7/8/12
  `crates/actions/tests/knowledge_read_models.rs`; 3 `crates/store/tests/s16_prune.rs`; 4
  `crates/store/tests/prompt_catalogue.rs`; 5 `crates/store/tests/memory.rs`; 6
  `apps/server/tests/memory_consolidate.rs`; 9/10 `crates/store/tests/lesson.rs`; 11
  `crates/store/tests/memory_records_plan.rs`). Keep issue-body Verify commands and DoD rows
  byte-identical to the PR body, or `pr_contract.py` reports `unit_scenario_rewritten`.

## Next steps for the continuation session

1. Confirm `git log --oneline -6` shows `8a76c5f74f` on `c966863670` on … and `git status --short`
   shows only the two untracked files. If `origin/main` moved, fetch and merge locally, resolve,
   re-run the offline gates. (At handoff `origin/main` = `0f8a645d09`.)
2. Adopt/repair #3044 with `ISSUE-3044-DRAFT.md`; claim as above. Do not create a new issue.
3. `bash scripts/ci/push-check.sh` then push the issue branch (or `lane/memory-defects` for a
   preflight-only push; note PR head must be `issue/3044-*`). `preflight.yml` runs automatically on
   push to `issue/**`/`lane/**`/`slice/**` (free compile/clippy loop). Read its conclusion once,
   bounded ≤10 min; fix compile/clippy errors on the same branch with signed-off commits, then
   push again. `preflight.yml` = `cargo fmt --check` + `cargo clippy --all-targets --locked -- -D warnings`.
4. After preflight is green:
   - `served-spec.lock.json` is already regenerated (1221 ops) and checked against the built binary;
     no lock work is expected. If a later code change alters the served document, regenerate with a
     built binary (`bash scripts/ci/served-spec-lock.sh --binary <built> --write`; commit before
     `--check`) or download the `served-spec-lock` CI artifact (`gh run download <run-id> -n
     served-spec-lock --dir .`). Never hand-edit.
   - Walk census/exemptions and claims ledger/bindings are committed and locally green (see above);
     no further intake work is expected. `walk_grounding.sh`/`walk_coverage.sh`/`test_verify_claims.py`
     pass locally; `walk.yml` still runs the real Playwright walk suite and `web.yml` the web suite
     on the PR (unexecuted locally).
   - Pre-PR gate: `GATE_AFFECTED_REMOTE=m1 bash scripts/ci/gate-affected.sh` (documented remote route
     for a session that must not compile Rust locally; see `docs/plans/03-DELIVERY.md` — use the
     sanctioned route, never bare local compiling cargo). The gate writes the `conveyor-gate-ok`
     stamp at HEAD, required by `block-ungated-pr.py` within 1800 s. (`bash scripts/ci/push-check.sh`
     before every delivery push.)
5. Open ONE non-draft PR from `issue/3044-<slug>` to `main` with `Closes #3044`, the four required
   headings (User story; Parts and acceptance criteria with every `@verify=memdef.N` scenario;
   Definition of ready; Definition of done one filled row per id with command + passing result +
   SHA and the same Verify command as the issue), the PR template sections (`## What`, `## Why`,
   `## Track`, `## Checks`, `## Acceptance evidence`, `## Resume`, `## Risks / follow-ups`) and
   attribution (`🤖 Generated with [Claude Code](https://claude.com/claude-code)`). Self-check with
   `python3 scripts/ci/pr_contract.py --pr-body <pr.md> --issue-body <issue.md> --issue-number 3044
   --issue-created 2026-12-18 --tree . --head-sha "$(git rev-parse HEAD)" --changed-files <file>`
   and run `python3 scripts/ci/scenario_attest.py` once the shard JUnit artifacts are downloaded
   (`gh run download <run-id> -n junit-<shard>`); do not draft a PR to probe CI.
6. CI budget: PR full CI + merge + at most one fix run after a red. If checks fail, read the failed
   logs, fix on the same branch, push, and re-enqueue. `gh pr merge <n> --repo nonagenticai/conveyor
   --auto` (no `--squash`, no `--delete-branch`); wait once with `python3 scripts/ci/pr_state.py <n>
   --repo nonagenticai/conveyor --wait 600`; delete the branch separately after `MERGED`.
7. If stopping before merge, post the exact `<!-- handoff -->` comment from
   `docs/plans/03-DELIVERY.md` on the issue and update `## Claim` HEAD.
8. **Spec pin reminder:** `SPEC_V2_SHA256` in `crates/actions/src/proof/programme.rs` is
   `db072df33417f055c014fde1e1aaeb7d4aa2d23a10b9f34dcc814697631a05e8`, matching `docs/SPEC_V2.md`
   (unchanged this session). Any edit to `docs/SPEC_V2.md` requires re-pinning it.

## Carried known items / risks

- **Never executed locally (owner rule):** Rust tests, `clippy --all-targets -D warnings`, wasm/web
  build, Playwright walk/web e2e. `preflight.yml` after push is the first clippy/all-targets verdict;
  PR CI is the first test execution. A test/clippy failure in the new/changed test files is the main
  remaining risk (notably the strengthened `memdef.4` prompt test and the e2e specs).
- **Scenario companion coverage (test-audit note):** some Gherkin scenarios also describe companion
  behaviours verified by untagged sibling tests in the same changed test files (expiry/future rows
  for memdef.1; lesson/digest 422s for memdef.2; pending-gate skip for memdef.3; truncation/empty-set
  retirement for memdef.5; stale-prune for memdef.6; un-ingested/reserved-source checks for memdef.7;
  execution-lesson capture for memdef.9; stale passage for memdef.10; get/successors for memdef.11;
  retry/retire for memdef.12). If PR review demands one-test-per-scenario, extend the tagged tests
  or narrow the draft scenario text before publishing #3044 — never rewrite a published issue's
  scenario text.
- Deferred/low: MEM-9 live backfill call for pre-existing promoted lessons (enabler exists);
  `sources.publish`/pins, lineage subject kinds, copilot memory, release-scoped memory policy,
  tenant erasure; optional `0223` FK-supporting indexes; `STUDIO-SPEC` conceptual chain wording;
  duplicate-retro Conflict wording is now neutral (`was refused`).
- Owner-decision defaults unchanged (agent@2 draft 60k budget; digest truncation/fallback policy;
  bounded event-driven rebuild; execution lessons; re-projection for promoted lessons; tenant
  erasure out of scope; derived digests cannot be superseded/expired — rebuild instead).

## Exact branch file list (`git diff --name-only origin/main...HEAD`)

```text
apps/server/src/memory_consolidate.rs
apps/server/src/worker.rs
apps/server/tests/memory_consolidate.rs
apps/server/tests/prune.rs
apps/walk/data/world.json
apps/web/e2e/artifact-review.spec.ts
apps/web/e2e/domains/memory.spec.ts
apps/web/e2e/knowledge.spec.ts
apps/web/e2e/permission-absent.spec.ts
apps/web/src/screens/evals.rs
apps/web/src/screens/knowledge.rs
apps/web/src/screens/memory.rs
apps/web/src/screens/review.rs
apps/web/src/screens/run_detail.rs
apps/web/src/screens/sources.rs
crates/actions/src/annotations.rs
crates/actions/src/board/assign.rs
crates/actions/src/documents/ingest.rs
crates/actions/src/integrations/strata.rs
crates/actions/src/lesson.rs
crates/actions/src/lib.rs
crates/actions/src/memory/digest_rebuild.rs
crates/actions/src/memory/mod.rs
crates/actions/src/memory/recall.rs
crates/actions/src/memory/records.rs
crates/actions/src/memory/remember.rs
crates/actions/src/memory/store.rs
crates/actions/src/prompt/mod.rs
crates/actions/src/proof/programme.rs
crates/actions/src/review.rs
crates/actions/src/spine/mod.rs
crates/actions/tests/annotations.rs
crates/actions/tests/artifact_review.rs
crates/actions/tests/knowledge_read_models.rs
crates/actions/tests/lessons.rs
crates/actions/tests/parity_http_mcp.rs
crates/actions/tests/prompt_knowledge.rs
crates/actions/tests/registry.rs
crates/api/src/lib.rs
crates/domain/src/memory.rs
crates/domain/src/prompt.rs
crates/domain/tests/prompt_memory.rs
crates/store/src/annotations.rs
crates/store/src/lesson.rs
crates/store/src/memory.rs
crates/store/src/memory_records.rs
crates/store/src/migrate.rs
crates/store/src/prompt.rs
crates/store/src/prompts/agent_v2.md
crates/store/src/prompts/mod.rs
crates/store/src/prune.rs
crates/store/src/review.rs
crates/store/src/run.rs
crates/store/src/seed.rs
crates/store/src/source.rs
crates/store/src/spine.rs
crates/store/tests/lesson.rs
crates/store/tests/memory.rs
crates/store/tests/memory_records_plan.rs
crates/store/tests/privileges.rs
crates/store/tests/prompt_catalogue.rs
crates/store/tests/retro.rs
crates/store/tests/run_memory.rs
crates/store/tests/s16_prune.rs
crates/store/tests/seed_runnability.rs
docs/KNOWLEDGE-MEMORY.md
docs/SPEC.md
docs/SPEC_V2.md
docs/decisions/0009-prompt-selection-and-recipe-authoring.md
docs/decisions/0015-run-episodic-memory.md
docs/decisions/0028-role-prompt-decision.md
docs/design/STUDIO-SPEC.md
docs/design/architecture.js
docs/design/architecture/data-architecture.md
docs/design/architecture/data-entities.json
docs/design/architecture/diagrams/memory-lifecycle.dark.svg
docs/design/architecture/diagrams/memory-lifecycle.light.svg
docs/design/architecture/diagrams/memory-lifecycle.mmd
docs/design/data/actions.json
docs/design/learning.js
docs/design/scripts/check-workbench.cjs
docs/evidence/claims.json
docs/evidence/v2-coverage.json
docs/evidence/v2-coverage.md
docs/evidence/walk-census.json
docs/evidence/walk-exemptions.json
docs/plans/01-CONTRACT.md
docs/plans/02-DATA-ARCHITECTURE.md
docs/plans/merqi/M2/artifact-review-surfaces.md
migrations/0217_active_memory.sql
migrations/0218_prune_fk_safety.sql
migrations/0219_tenant_memory_store.sql
migrations/0220_memory_provenance.sql
migrations/0221_lesson_integrity.sql
migrations/0222_read_model_indexes.sql
scripts/ci/tests/test_verify_claims.py
scripts/claims/write-bindings.json
scripts/grants-runtime.sql
served-spec.lock.json
```
