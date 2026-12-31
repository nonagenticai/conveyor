# WP-PRARCH — architecture procedure acceptance tests

Evidence directory: docs/evidence/architecture-buildout/pr-arch-acceptance.

Status: locally authored source; preflight pending; live-pending.

This note is authored source evidence only. No approval row, no owner row, no publish, and no
live verification is claimed. The procedure document docs/plans/procedures/architecture-and-pm-procedures.md is not edited by this work package; the peer owns the procedure bodies and every mismatch found is reported below instead.

The tests are source-complete integration tests in `crates/actions/tests/pr-arch-01.rs` …
`pr-arch-14.rs`, exercising the served action surface against an ephemeral Postgres database
(`support::Pg::fresh` through `arch::fixture`). Runtime execution is pending preflight
(`cargo test -p conveyor-actions --test integration pr_arch_01` etc.; the module entries are in
`crates/actions/tests/all.rs`).

## Procedure to test mapping

| Procedure | Test file | Verify-named functions |
|---|---|---|
| PR-ARCH-01 | `crates/actions/tests/pr-arch-01.rs` | `request_and_baseline`, `capability_and_resources`, `validate_and_publish`, `approval_records_the_approver` |
| PR-ARCH-02 | `crates/actions/tests/pr-arch-02.rs` | `capability_and_register`, `gaps_measured_and_classified`, `gap_maps_or_escalates`, `board_decides_and_approves` |
| PR-ARCH-03 | `crates/actions/tests/pr-arch-03.rs` | `scope_and_evidence`, `domains_and_gaps`, `validate_approve_publish` |
| PR-ARCH-04 | `crates/actions/tests/pr-arch-04.rs` | `load_gaps_and_target`, `write_target_and_links`, `layering_and_contract`, `approval_records_the_approver` |
| PR-ARCH-05 | `crates/actions/tests/pr-arch-05.rs` | `declared_set_and_exit`, `measured_and_tranche_diff`, `state_table_artefact`, `review_and_record` |
| PR-ARCH-06 | `crates/actions/tests/pr-arch-06.rs` | `three_state_records`, `plateaus_and_exit_evidence`, `ratify_and_baseline`, `link_and_publish` |
| PR-ARCH-07 | `crates/actions/tests/pr-arch-07.rs` | `service_rows`, `one_family_per_service`, `spec_and_readiness`, `contract_and_approval` |
| PR-ARCH-08 | `crates/actions/tests/pr-arch-08.rs` | `assemble_and_render`, `publish_behind_gate`, `fresh_verify_and_proof`, `close_on_readback` |
| PR-ARCH-09 | `crates/actions/tests/pr-arch-09.rs` | `concern_prioritised`, `solutions_and_tradeoffs`, `decision_with_evidence`, `board_gate` |
| PR-ARCH-10 | `crates/actions/tests/pr-arch-10.rs` | `enabler_beside_user_features`, `measurable_nfr`, `trace_to_artefact`, `refusals` |
| PR-ARCH-11 | `crates/actions/tests/pr-arch-11.rs` | `contract_and_artefacts`, `one_level_distinct_reviewer`, `waiver_owner_and_dates`, `phase_g_gate_checks` |
| PR-ARCH-12 | `crates/actions/tests/pr-arch-12.rs` | `plan_response_and_date`, `record_waiver_fields_and_owner`, `check_reassessment_and_risk`, `owner_renew_or_close` |
| PR-ARCH-13 | `crates/actions/tests/pr-arch-13.rs` | `phase_profile_and_contract`, `mandatory_artefacts_approved`, `phase_g_and_h_conditions`, `advance_or_refuse` |
| PR-ARCH-14 | `crates/actions/tests/pr-arch-14.rs` | `open_draft_with_charter`, `draft_cannot_govern`, `convene_and_sit`, `delegated_decision_and_edit_refusal` |

## Static harness

`scripts/ci/tests/arch_procedure_acceptance.sh` runs three static scenarios with no network,
clock, database or compile:

- `PRARCH.1` — every PR-ARCH-01..14 procedure has its Verify-named test file and a non-empty
  real `#[tokio::test]` function for every verified name, with at least one asserted invocation;
  missing-function and empty-body negative fixtures are refused.
- `PRARCH.2` — every action name referenced by the new tests is present in
  `docs/design/data/actions.json` (closed action set), and statically checkable direct `json!`
  inputs name real fields from the served request structs; fake-action, fake-field,
  missing-function and empty-body negative fixtures are refused.
- `PRARCH.3` — this note is honest (locally authored source, preflight pending, live-pending;
  no approval row or owner row; procedure document not edited), maps every procedure and
  function, and the procedure document still carries its 14 Verify lines; negative fixtures are
  refused.

## Procedure-body mismatches — resolved in the procedure document (session 23)

All four mismatches below were reported to the procedure owner and are now fixed in
`docs/plans/procedures/architecture-and-pm-procedures.md` (session 23, commit `46deefc30d`);
the original note is kept for the record.

- **`coverage.*` now exists at HEAD.** PR-ARCH-03 step 2 and PR-ARCH-05 steps 3–4, and the
  procedure document's §5 "to create" sentence, still mark the coverage census/read/diff as
  `to create`. The tests use the served `coverage.census`, `coverage.read` and `coverage.diff`
  actions (1327 actions at HEAD) instead. **Resolved:** PR-ARCH-03 step 2, PR-ARCH-05 steps 3–4 and
  the §5 sentence now name the served `coverage.*` actions.
- **PR-ARCH-13 step 7 `projects.update` cannot record phase/plateau.** `projects.update`
  refuses programme-owned `meta.adm_phase` and `meta.plateau` with `422 meta_key_protected`
  (`meta.plateau` is retired in favour of `project.programme_stage`; `projects.programme_meta`
  owns `adm_phase`). `advance_or_refuse` asserts that honest `422 meta_key_protected` refusal
  instead of changing the procedure body; the peer should route step 7 through the appropriate
  programme-owned read/write path. **Resolved:** PR-ARCH-13 step 7 now reads the advance back via
  `projects.get`, states the 422 `meta_key_protected` refusal on `projects.update`, and names
  `projects.programme_meta` (and `programme_stage` in place of the retired plateau key).
- **PR-ARCH-08 scenario wording.** `publish.status` reports the publish job state, job id and
  PR URL, not a "served version" string; `publish_behind_gate` asserts the queued pending job
  and its id honestly. **Resolved:** PR-ARCH-08 step 4, outputs, failure branch and scenario 2 now
  describe `publish.status` as job id/state/PR URL with the served bytes evidenced by the read-back.
- **Generated HTML is stale.** `docs/design/docs/plans/procedures/architecture-and-pm-procedures.html`
  names `distinct_approver` for PR-ARCH-01/04 while the source markdown (`approval_records_the_approver`)
  is authoritative. The generated file was not touched. **Resolved:** the docs pack was rebuilt after the session-23 procedure edits
  (`python3 docs/design/scripts/build-docs.py`; `check-docs` 13 checks, 0 failures) so the
  generated HTML matches the markdown.

No approval row, no owner row and no live record are written by this work package. All tests
remain preflight pending and live-pending until the main thread integrates them and a compiling
preflight/test run reports their verdict.

## Live read-back (2026-12-29)

The procedure rows PR-ARCH-09…PR-ARCH-14 were published in the tenant on 2026-12-26 (read back
with `procedures.get`: status `published`, version 1, lock_version 2):

| Procedure | Procedure id | Published | Status |
|---|---|---|---|
| PR-ARCH-09 | `01a2b152-84a1-7759-917e-26ec5586cc5a` | 2026-12-26 | published |
| PR-ARCH-10 | `01a2b152-9999-719e-8a9a-492a60d45341` | 2026-12-26 | published |
| PR-ARCH-11 | `01a2b152-adcf-7900-b821-e2dde0eebdb2` | 2026-12-26 | published |
| PR-ARCH-12 | `01a2b152-c2a0-7566-892d-aa4fb630e690` | 2026-12-26 | published |
| PR-ARCH-13 | `01a2b152-d687-7a9e-b332-edcddda0795c` | 2026-12-26 | published |
| PR-ARCH-14 | `01a2b152-eab0-7ba8-843e-ba4e7f17a2ca` | 2026-12-26 | published |

This note remains the locally authored source evidence for the acceptance tests; the tests'
compile and live verdicts stay preflight pending, and no approval row or owner row is written by
this work package. The live read-back of the publication is recorded in
`docs/evidence/governance-baseline/procedures-publication-prepared.md` (PR-ARCH-11…14) and
`docs/evidence/architecture-preliminary/rcda-procedures-publication-prepared.md`
(PR-ARCH-09…10).
