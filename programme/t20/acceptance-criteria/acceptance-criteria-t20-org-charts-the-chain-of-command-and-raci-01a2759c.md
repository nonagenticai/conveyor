---
document_id: "01a2759c-8361-711c-ad58-02fad80eef57"
version: 1
title: "Acceptance criteria — T20 Org charts, the chain of command and RACI"
project: "T20"
unit: "T20"
category: "acceptance-criteria"
published_at: "2026-12-14T17:48:01.091342+00:00"
---

# Acceptance criteria — T20 Org charts, the chain of command and RACI

## Scenarios

The BDD pack (`docs/plans/T20/bdd-pack.md`) carries 44 Gherkin scenarios across the seven units, each with one unique `@verify` id in one file.

- U1 — seats and the chain (`T20-U1.1`–`U1.5`): a work-package seat under its project seat; a project seat parented to a work-package seat refused `422 position_scope_violation`; a parent loop refused `422 position_cycle`; a vacant seat cannot decide (`409 position_vacant`); `0119` applies forward-only with RLS.
- U2 — resolver and escalation (`T20-U2.1`–`U2.6`): a seat withholds a meta-role allowance; a grant beyond the meta-role refused `409 authority_escalation_denied`; escalation lands on the lowest ancestor; `409 no_authority_in_chain`; a live delegation resolves and a lapsed one does not; the implementer reframe.
- U3 — RACI (`T20-U3.1`–`U3.4`): matrix round trip; a second `A` refused `409 accountable_exists`; `R` alone refused `422 responsible_required`; one holder as `R` and `A` refused `422 dual_control_same_holder`.
- U4 — collaboration and queues (`T20-U4.1`–`U4.5`): a note to a vacant seat `409 position_vacant`; a note moves no card; a thread resolves into a card or an approval, never a decision; a consultation writes a `C` row; the three queues share one membership predicate.
- U5 — destinations (`T20-U5.1`–`U5.14`): empty, error, happy and refusal states for `/organisation/chart`, `/organisation/raci` and `/organisation/positions/:id`; the chart node is a URL.
- U6 — registration (`T20-U6.1`–`U6.4`): the seed row is registered; T20's actions leave the seed byte-identical; T12 re-runs with the chart; the model-source check waits for the live row.
- U7 — sole holder and accountable seat (`T20-U7.1`–`U7.6`): a one-human tenant wears two seats as `R` and `A`; one seat as both letters stays `422 dual_control_same_holder`; benefit resolution through the RACI `A` or the change chain's `approve`; vacant `409 position_vacant`; none `409 no_authority_in_chain`.

## Verify commands

- Rust scenario shapes (per unit DoD): `cargo-guard.py test -p conveyor-actions --test positions|raci|collaboration|messages|benefits_accountability`; `cargo-guard.py test -p conveyor-store --test position_graph|raci_graph|collaboration_graph|seed_programme`; `cargo-guard.py test -p conveyor-api --test position|pm_self_approval`; `cargo-guard.py test -p conveyor-server --test organisation_loop`.
- UI: `npx playwright test apps/web/e2e/org-chart.spec.ts apps/web/e2e/organisation.spec.ts apps/web/e2e/positions.spec.ts apps/web/e2e/raci.spec.ts`.
- Registration/model source: `bash scripts/ci/tests/t20_model_source.sh`; `python3 scripts/model-artefacts.py --check --project t20`.
- Compile verdict: the repository's GitHub-hosted `preflight.yml`, never a bare local compiling command.

## Results

Per `docs/plans/T20/evidence.md`, the scenario locations are recorded in the tree; every pass result is **to record**. The seven units are merged on `origin/main`: U1 #1130 (PR #1133), U2 #1136 (PR #1164), U3 #1141 (PR #1150), U4 #1169 (PR #1294), U5 #1182 (PR #1323), U6 #1183 (PR #1353), U7 #1194 (PR #1309). No cargo suite, Playwright run, CI conclusion or live-Postgres apply was captured by the preparation session.

## Status

Scenarios and verify commands are authored and recorded as test/spec locations; execution results remain **to record at delivery**. The live-Postgres apply of `0119`, `0121` and `0122`, U2's HTTP-transport proof, U5's Playwright execution and U6's tranche-review copy are all still open (evidence register, "What evidence is still missing for closure"). A scenario without a captured command and result is not done.

The plan §9 gates restate the per-unit acceptance: U1's migration forward-only on real Postgres, U2's refusal through HTTP, U3's three refusals as three scenarios, U4's note-cannot-move-a-card compare, U5's Playwright states, and U6's T12 re-run recorded in the tranche review. The live record's WBS work package `01a26f28-ed8e-7c0e-a1d3-5f958eeecd58` keeps all three acceptance criteria `met: false`; the acceptance set is therefore authored and merged, not yet demonstrated on a captured run.
