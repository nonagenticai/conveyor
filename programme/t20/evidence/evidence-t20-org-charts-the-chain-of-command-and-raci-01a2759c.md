---
document_id: "01a2759c-a9c3-77b5-bc55-f3294ae493ce"
version: 1
title: "Evidence — T20 Org charts, the chain of command and RACI"
project: "T20"
unit: "T20"
category: "evidence"
published_at: "2026-12-14T17:48:08.587724+00:00"
---

# Evidence — T20 Org charts, the chain of command and RACI

## Claim

The evidence register `docs/plans/T20/evidence.md` (T20-A1) records what the repository carries, measured in git and in the migration ledger. Two words are used exactly: **recorded** means the named commit is an ancestor of `origin/main`, or the file, ledger row, test function or spec exists in the tree; **to record** means the proof has no artefact yet. Recorded is not "passed here": a recorded test function is a scenario's evidence location; the pass is recorded only when a delivery session captures the run.

The register does not assert a passing result that was not read: no suite, CI conclusion, live deployment, live database or live record was exercised by the preparation session.

## Evidence

| Unit | Issue / PR / merged commit | Migration | Scenario evidence in the tree |
|---|---|---|---|
| U1 | #1130, PR #1133, `83651b379` | `0119_organisation_position.sql`; ledger `(119)` at `crates/store/src/migrate.rs:497–500` | `crates/actions/tests/positions.rs` (`a_vacant_seat_cannot_decide` :413); `crates/store/tests/position_graph.rs` (:247); `crates/api/tests/position.rs` |
| U2 | #1136, PR #1164, `793e7c9e4` | — | `crates/actions/tests/positions.rs` (`409 authority_escalation_denied` :824–825; `a_vacant_seat_cannot_decide_on_the_escalation_path` :842); `crates/actions/src/authority.rs` |
| U3 | #1141, integration PR #1150, `20262412a` | `0121_organisation_raci.sql`; ledger `(121)` at `migrate.rs:505–509` | `crates/actions/tests/raci.rs` (`a_second_accountable_is_refused` :274; `a_responsible_without_an_accountable_is_refused` :288; `one_holder_as_accountable_and_responsible_is_refused` :299) |
| U4 | #1169, PR #1294, `04bb6f531` | `0122_collaboration.sql`; ledger `(122)` at `migrate.rs:510–511` | `crates/actions/tests/collaboration.rs` (:279); `crates/actions/tests/messages.rs` (:321, :309 "No note moved the card") |
| U5 | #1182, PR #1323, `577580027` | — | `apps/web/e2e/{org-chart,organisation,positions,raci}.spec.ts` |
| U6 | #1183, PR #1353, `c9f052929` | — | `apps/server/tests/organisation_loop.rs`; `docs/plans/T12/evidence.md` §"T20 re-run" :41; `scripts/ci/tests/t20_model_source.sh` |
| U7 | #1194, PR #1309, `86adde91b` | — | `crates/actions/tests/benefits_accountability.rs` (:229, :267, :440, :455); `approval_policies.rs` :971; `development_project.rs` :822; `api/tests/pm_self_approval.rs` :331 |

Migration ledger rows 119, 121, 122 are recorded; application on the live Postgres is to record. The plan §8 snapshot (2026-11-30) is superseded by the measured merge state.

## Verification

Commands the delivery session must run and capture; none was run by this preparation:

```bash
cargo test -p conveyor-store --test position_graph
cargo test -p conveyor-actions --test positions
cargo test -p conveyor-actions --test raci
cargo test -p conveyor-store --test raci_graph
cargo test -p conveyor-actions --test collaboration
cargo test -p conveyor-actions --test messages
cargo test -p conveyor-store --test collaboration_graph
cargo test -p conveyor-actions --test benefits_accountability
cargo test -p conveyor-actions --test approval_policies
cargo test -p conveyor-actions --test development_project
cargo test -p conveyor-api --test pm_self_approval
cargo test -p conveyor-api --test position
cargo test -p conveyor-store migrate
npx playwright test apps/web/e2e/org-chart.spec.ts apps/web/e2e/organisation.spec.ts apps/web/e2e/positions.spec.ts apps/web/e2e/raci.spec.ts
bash scripts/ci/tests/t20_model_source.sh
```

Rust suites go through the sanctioned route (`preflight.yml` or `cargo-guard.py`), never a bare local compiling command. The model-source check `python3 scripts/model-artefacts.py --check --project t20` is gated on the live row and `--inventory` naming T20.

## Links

Plan `docs/plans/T20-org-charts-and-chain-of-command.md`; artefact register `docs/plans/T20/artifact-register.md`; issues #1130, #1136, #1141, #1169, #1182, #1183, #1194, #1576; PRs #1133, #1164, #1150, #1294, #1323, #1353, #1309, #1582; migrations `migrations/0119_organisation_position.sql`, `0121_organisation_raci.sql`, `0122_collaboration.sql`, ledger `crates/store/src/migrate.rs`; T12 re-run `docs/plans/T12/evidence.md`; model source plan §12, `scripts/ci/tests/t20_model_source.sh`, `scripts/model-artefacts.py`. No T20 evidence tree exists: `find docs/evidence -maxdepth 2 -iname '*t20*'` returned nothing on 2026-12-07.

## Gap

1. No T20 evidence tree and no live gate (`docs/evidence/t20/` absent); no deployed-build probe or live record read-back. 2. No executed result anywhere — every pass is to record. 3. No live-Postgres evidence that `0119`, `0121`, `0122` were applied forward-only. 4. U2's HTTP clause is unconfirmed (action-surface assertion only). 5. U5's Playwright execution and the `apps/walk` Organisation routes are unproven; only the four `apps/web` specs exist. 6. U6's tranche-review copy of the T12 re-run is missing. 7. The rest of the artefact set and the live contracts/board decisions/typed ids are to author or record. 8. Plan §8 text is stale (U4 "claimed", U7 "sequenced") and should be reconciled against the measured record.
