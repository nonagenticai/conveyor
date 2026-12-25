---
document: merqi/coverage-family
version: 1
status: draft
project: M6, M5T, architecture-and-pm-procedures
category: architecture-design
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
live_status: live-pending
---

# The `coverage.*` read family — census, read and diff (WP-M6M2)

Status: **locally built source, merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, live-pending**. No live call, deployment,
census or diff is claimed; every live clause stays live-pending. No new table and no migration
are added; no owner or approval row is written here.

## BDD delivery item

**User story.** As an architecture or programme reviewer, I want the served action/table
catalogue, a project's declared and recorded coverage state, and a tranche's declared-vs-recorded
difference served as read-only actions, so that a baseline or tranche review cites measured data
rather than a hand-copied figure.

**Definition of Ready (INVEST).**

| Criterion | Evidence |
|---|---|
| Independent | New modules only: `crates/actions/src/coverage.rs`, `crates/store/src/coverage.rs`, `crates/actions/tests/coverage_family.rs`, `scripts/ci/tests/merqi_coverage_family.sh` and this note; no peer-owned path and no migration are edited. |
| Negotiable | The outcome is fixed (read-only census, project read and tranche diff over existing rows plus committed snapshots, never inventing a figure); transport and internal shapes are settled at delivery. |
| Valuable | Grounds the `to create` procedure steps in `docs/plans/procedures/architecture-and-pm-procedures.md` (PR-ARCH-03 step 2, PR-ARCH-05 steps 3–4) in a served read family instead of a design target. |
| Estimable | Baseline reads named: tenant `project` / `programme` / `programme_tranche` / `programme_tranche_review` / `architecture_artifact` rows, the compiled action registry (`crate::registry()`), and committed snapshots `docs/plans/merqi/M5T/programme-coverage-snapshot-2026-12-22.json`, `docs/plans/merqi/M5T/coverage-register.json` and `docs/design/architecture/data-entities.json` embedded at compile time like `data.catalog_get`. |
| Small | One read-only action module, one store read module, one test file, one offline harness and this note. |
| Testable | Every scenario carries a unique `@verify=COVR.<n>` tag; `scripts/ci/tests/merqi_coverage_family.sh` verifies COVR.1–3 offline with fail-closed negative fixtures; `crates/actions/tests/coverage_family.rs` carries the runtime tests (merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25). |

```gherkin
Feature: coverage reads are served, read-only and honest about what is unmeasured

  @verify=COVR.1
  Scenario: the coverage census reports the served catalogue and tenant rows
    Given a tenant with projects and a tranche
    When coverage.census is called
    Then the served actions are counted from the compiled registry at read time
    And the table catalogue and M5T coverage register are reported from compile-time embedded snapshots with SHA-256 hashes
    And the tenant project and tranche counts are read from the tenant rows
    And a tenant with no rows reports empty explicitly and a foreign programme is refused 404

  @verify=COVR.2
  Scenario: a project's declared state is read beside the embedded coverage record
    Given a tenant project whose key matches an embedded coverage-record entry
    When coverage.read is called with its project id
    Then the declared project row, the recorded entry, architecture counts and latest tranche review are returned
    And a project absent from the record, or lacking a measured status or evidence, lists those sources as unmeasured
    And an unknown or foreign project is refused 404 and undeclared input fields are refused 422

  @verify=COVR.3
  Scenario: a tranche diff compares declared and recorded state without inventing a figure
    Given a programme tranche with declared projects and an embedded coverage record
    When coverage.diff is called for the programme or one tranche
    Then projects are classified match, differs, unrecorded or recorded-only from observed rows
    And counts equal the observed classifications and criteria evaluation is explicitly unmeasured
    And a programme with no tranches returns an explicit empty result with its unmeasured dimension
```

## Local design

- **Scope and honesty.** The family is read-only (`effect = "read"`, idempotent,
  `tenancy = "tenant"`, scope `portfolio:read`). It reads tenant rows through
  `crates/store/src/coverage.rs` and the compiled action registry plus three **compile-time**
  embedded snapshots (`include_str!`, never a runtime filesystem read). `coverage.diff` compares
  declared tenant state with the embedded record and reports only observed classifications; a
  project missing from the record is `unrecorded`, a record project missing from the tenant is
  `missing_in_tenant`, and entry/exit criteria are declared data plus an explicit `unmeasured`
  evaluation because no criterion evaluator exists on the served record. No figure is invented,
  and empty scopes carry explicit `empty`/`unmeasured` fields.
- **`coverage.census`.** Input `{programme_id?}` (closed). Output: served-action census (total,
  families), canonical table-catalogue census, M5T coverage-register summary (schema, row count,
  by kind/owner kind), tenant census (project status counts, tranche state counts,
  measured-status declaration counts) and the three embedded snapshot hashes. An unknown or
  foreign programme is 404.
- **`coverage.read`.** Input `{project_id}` (closed). Reads one non-hidden project row with its
  tranche/programme placement, the embedded coverage-record entry for its key (found flag,
  recorded statuses, plan, gap, proof, evidence, measured counts), architecture-artefact status
  counts for the project and the latest recorded review of its tranche. Every absent source is
  listed in `unmeasured`.
- **`coverage.diff`.** Input `{programme_id, tranche_id?}` (closed). Reads the programme and its
  tranche rows, compares each tranche's tenant projects against the embedded coverage-record
  entries with the same `tranche` number, classifies each declared project (`match`, `differs`,
  `unrecorded`), lists record entries absent from the tenant (`recorded_only`), and reports
  observed counts whose sum equals the declared/recorded counts. Projects with no tranche
  placement are listed separately. Criteria evaluation is explicitly `unmeasured`.
- **Store `crates/store/src/coverage.rs`.** Tenant-bound reads over `project`,
  `programme`, `programme_tranche`, `architecture_artifact` and
  `programme_tranche_review`, excluding hidden test-residue projects; no write and no table.
- **Tests and harness.** `crates/actions/tests/coverage_family.rs` binds COVR.1–COVR.3
  (CI-verified in PR #3449 (`b9b96f9849`), deployed 2026-12-25). `scripts/ci/tests/merqi_coverage_family.sh`
  checks the source, store, tests, closed schemas, registration/wiring expectations and honest
  docs offline, with negative fixtures that must be refused for the intended reason.

## Integration (main-thread wiring landed; measured at HEAD 1413 actions / 221 families, merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25)

- `pub mod coverage;` in `crates/actions/src/lib.rs` and `crates/store/src/lib.rs`.
- `#[path = "coverage_family.rs"] mod coverage_family;` (and
  `m6_m2_reads.rs`) in `crates/actions/tests/all.rs`.
- Action registry dump `docs/design/data/actions.json` carries the six new actions
  (`coverage.census`, `coverage.read`, `coverage.diff`, `governance.agent_raci`,
  `governance.capability_matrix`, `governance.policy_history`) and the three M2 actions
  (`runs.pause`, `runs.resume`, `runs.regenerate`).
- No migration: migration 0262 is not created; derived reads over existing rows and
  compile-time embedded snapshots need no schema change.

## Procedure lines now name the served `coverage.*` actions (measured at HEAD)

`docs/plans/procedures/architecture-and-pm-procedures.md` is peer-owned and already names the
served `coverage.*` family; no `to create` placeholder remains on these lines:

- PR-ARCH-03 step 2 (line 257): `coverage.census` and `coverage.read` collect the coverage census,
  action census and project rows beside `projects.get`, `architecture.repository_search`.
- PR-ARCH-05 step 3 (line 398): `coverage.read` reads each project's measured status beside
  `projects.get`, `proofs.list`.
- PR-ARCH-05 step 4 (line 400): `coverage.diff` computes the entry/exit state and the
  declared/computed tranche difference.
- §5 "The run path and the action families are targets" (lines 1358–1361): states that the
  coverage census/read/diff in PR-ARCH-03 and PR-ARCH-05 are served by `coverage.census`,
  `coverage.read` and `coverage.diff`, and that every action name in the document resolves in
  `docs/design/data/actions.json` (1413 actions).

The three actions are built locally (`crates/actions/src/coverage.rs`,
`crates/store/src/coverage.rs`), registered in `docs/design/data/actions.json` and checked by
`scripts/ci/tests/merqi_coverage_family.sh`; merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25; live-pending remains:
registration in the deployed action manifest and a live call are still live-pending.

## Definition of Done

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| COVR.1 | Offline harness accepted the action/store/test/closed-schema/registration expectations and tampered fixtures refused. Rust verified in PR #3449 CI (`b9b96f9849`), deployed 2026-12-25. | `bash scripts/ci/tests/merqi_coverage_family.sh COVR.1` |
| COVR.2 | Offline harness accepted the declared/recorded read, explicit unmeasured list and tenant refusal expectations; tampered fixtures refused. Rust verified in PR #3449 CI (`b9b96f9849`), deployed 2026-12-25. | `bash scripts/ci/tests/merqi_coverage_family.sh COVR.2` |
| COVR.3 | Offline harness accepted the diff honesty rules (observed counts, criteria unmeasured, no invented figure), docs and live-pending clauses; tampered fixtures refused. Rust verified in PR #3449 CI (`b9b96f9849`), deployed 2026-12-25. | `bash scripts/ci/tests/merqi_coverage_family.sh COVR.3` |

## Live clauses (live-pending)

| Clause | State |
|---|---|
| A deployed tenant calls `coverage.census` and reads the served catalogue and its own project/tranche census | live-pending |
| A deployed tenant calls `coverage.read` for a project and reads declared state beside the recorded state and evidence | live-pending |
| A deployed tenant calls `coverage.diff` for a tranche and sees the observed declared-vs-recorded difference | live-pending |
| The `coverage.*` actions are registered in the deployed action manifest and the served procedure lines resolve in the deployed tenant | live-pending |

## Sources

- `docs/plans/procedures/architecture-and-pm-procedures.md` (PR-ARCH-03, PR-ARCH-05)
- `scripts/ci/tests/coverage_register.sh`
- `docs/plans/merqi/M5T/coverage-register.json`
- `docs/plans/merqi/M5T/programme-coverage-snapshot-2026-12-22.json` (committed snapshot of the gitignored build product `docs/design/data/coverage.json`)
- `docs/design/data/actions.json`
- `docs/design/architecture/data-entities.json`
- `crates/actions/src/data_metadata.rs` (`data.catalog_get` embedded-catalogue pattern)
- `crates/store/src/coverage.rs`, `crates/actions/src/coverage.rs`
- `crates/actions/tests/coverage_family.rs`
- `scripts/ci/tests/merqi_coverage_family.sh`
