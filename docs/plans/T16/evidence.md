---
document: T16/evidence
version: 1
status: prepared
project: T16
category: evidence
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
artifact_kind: evidence
phase: G
plateau: capability
---

# T16 — Implementation evidence

What ran for the four T16 work packages, where, and what it does not show. A run listed here is a
test result. It is not an acceptance: no work package of T16 is accepted.

## Hosted runs

Both are `gate-evidence` runs on a GitHub-hosted runner with PostgreSQL 19.

| Run | Head | Result |
|---|---|---|
| 52710419750 | `c7806553da` (#4084, #4085 and #4086) | the T16 gate exited 0; 23 of 23 named tests passed |
| 52689784286 | `b7dd4e9426` (all four packages, before the last #4086 change) | the T16 gate exited 0; 21 of 21 named tests passed |

| Scenario | Test in `crates/actions/tests/sop_ingestion.rs` | Work package | Latest run |
|---|---|---|---|
| `T16ARCH.1` | `the_ingestion_design_names_the_served_actions_and_every_refusal_it_documents_fires` | #4083 | 52689784286 |
| `T16CON07.1` | `an_ontology_reaches_strata_by_its_api_and_never_a_conveyor_table` | #4084 | 52710419750 |
| `T16RQ07.1` | `an_unregistered_converter_refuses_the_sop_before_anything_is_recorded` | #4086 | 52710419750 |
| `T16RQ07.2` | `an_unusable_converter_credential_is_never_dropped` | #4086 | 52710419750 |
| `T16RQ07.3` | `an_ontology_import_refuses_on_each_missing_dependency` | #4086 | 52710419750 |
| `T16RQ07.4` | `an_sop_intake_that_refuses_sends_nothing_to_strata` | #4086 | 52710419750 |
| `T16RQ07.5` | `one_source_key_reaches_strata_once_and_a_retry_names_the_same_source` | #4086 | 52710419750 |
| `T16RQ07.6` | `a_refused_diagram_or_ontology_sends_nothing_to_strata` | #4086 | 52710419750 |

`T16RQ07.4`–`.6` failed on the code before the change (run 52706971589 at `82bef4174c`).

**The receipt on this branch does not match it.** `docs/evidence/rework/T16-sop-gate.json` is the record
of run 52710419750. This branch adds `T16ARCH.1` and its test, so
`python3 -I scripts/check-t16-sop-gate.py --check` exits 1 here until the gate runs on the final head.
`T16ARCH.1` has not run since `ingest.rs` last changed.

The other 16 tests are the project gate itself: SOP, OWL, BPMN, draw.io and Visio ingestion, the
human gates, re-ingestion and the PDDL run. The model and strata are stubs; PostgreSQL, the
actions, the transactions and the gates are real.

## Offline runs

`python3 -I scripts/ci/tests/test_t16_requirements.py`, exit 0, on a workstation, 2026-12-30. It
compiles nothing.

| Scenario | What ran | Work package |
|---|---|---|
| `T16CON08.1` | the gate, started as a workstation, a self-hosted and an unidentified runner: exit 3, cargo never started | #4085 |
| `T16CON08.2` | the gate, started as a hosted runner with a stand-in `cargo`: it compiles and records the run id | #4085 |
| `T16ARCH.2` | the contract and baseline rule, on fixtures | #4083 |

Applied to the live record (`--record <dir>`, read 2026-12-30 after the new scope baseline was
approved), `T16ARCH.2` exits 0. Before that baseline it exited 1.

## Text matches, not evidence

Three checks in the same file only search source text. They catch drift and prove no scenario:

- the design's tables against `ingest.rs` (the behaviour is `T16ARCH.1`);
- no second database in the action code, migrations or configuration (the behaviour is `T16CON07.1`);
- `wp/**` in `preflight.yml` and a hosted runner in `gate-evidence.yml`. What the hosted route does is
  shown by the run above and by the preflight runs of these branches.

`scripts/ci/tests/t16_t17_ingest_authoring.sh`, which `acceptance/programme/T16.toml` names for
`T16P1.1`–`T16P1.8`, is also a text match. Its Rust tests are the 16 gate tests above.

## Limits

- **Database tables only.** `T16CON07.1` shows that no conveyor table carries an ingested ontology.
  The uploaded file itself is kept in the conveyor's object store.
- **Not the production server.** Its `CONNECT` grants are not tested here. `REVOKE CONNECT FROM PUBLIC`
  in `scripts/db-roles.sql` is T7's change (branch `wp/T7-87cca2a4-…`).
- **The shared gate is pending.** `scripts/ci/gate-affected.sh` still compiles Rust locally on `main`.
  #4588 changes that (`gate-hosted-verdict.1`–`.4`; `.4` shows that nothing compiles). It is not
  merged, so CON-08 is shown here for the T16 gate only.
