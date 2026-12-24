---
document_id: "01a2759c-a1f0-75ec-ab0e-dc6a98c36b85"
version: 1
title: "Definition of done — T20 Org charts, the chain of command and RACI"
project: "T20"
unit: "T20"
category: "definition-of-done"
published_at: "2026-12-14T17:48:05.898122+00:00"
---

# Definition of done — T20 Org charts, the chain of command and RACI

## Acceptance criteria

Done is one row per scenario: the 44 Gherkin scenarios of `docs/plans/T20/bdd-pack.md`, each carrying a unique `@verify` id (`T20-U1.1`–`T20-U7.6`) in one file. A unit is done only when every DoD row is green on a real run and cited in `docs/plans/T20/evidence.md`; a scenario without a command and a result is not done.

The seven units: U1 seats/chain (5 scenarios), U2 resolver/escalation (6), U3 RACI (4), U4 collaboration/queues (5), U5 destinations (14), U6 registration/acceptance (4), U7 sole holder/accountable seat (6).

The per-unit DoD tables name, for each `@verify`, the test function or spec and the command shape. The reference is the delivery contract §5: story, Gherkin, INVEST DoR and per-scenario DoD, exactly as `docs/SPEC_V2.md` §5.8 requires.

## Evidence at completion

Each row names its evidence location and the command that proves it:

- `cargo-guard.py test -p conveyor-actions --test positions|raci|collaboration|messages|benefits_accountability`; `cargo-guard.py test -p conveyor-store --test position_graph|raci_graph|collaboration_graph|seed_programme`; `cargo-guard.py test -p conveyor-api --test position|pm_self_approval`; `cargo-guard.py test -p conveyor-server --test organisation_loop`.
- `npx playwright test apps/web/e2e/{org-chart,organisation,positions,raci}.spec.ts`.
- `bash scripts/ci/tests/t20_model_source.sh`; `python3 scripts/model-artefacts.py --check --project t20`.
- The compile verdict is GitHub-hosted `preflight.yml`, never a bare local compiling command.

At completion the evidence register must have replaced every "to record" with the captured result. Today the scenario locations are recorded; every pass is to record.

## Repo gate

Before the PR opens: the unit's acceptance command runs green locally; `bash scripts/ci/gate-affected.sh` runs at the exact head; `bash scripts/ci/gate.sh` runs once at the final ready-lane head. A docs-only diff is `git diff --check` plus every relative Markdown link resolving. CI budget is two full runs per issue (the PR and its merge) plus at most one fix run; preflight dispatches are the compile loop and are not counted.

## Merge and closure

One unit = one issue = one branch `issue/<n>-<slug>` = exactly one PR with `Closes #<n>`, opened non-draft only when the acceptance command is green locally. Closure is the separate closure review (register T20-A17, `docs/plans/T20/closure-review.md`) read against the delivery contract, with the #302 close-gate evidence and the T10 tranche-review receipt. Every contract clause is measured in the evidence, and the closure review records one verdict. The live closure verdict and the baseline approvals are **to record**.

The merged units and their PRs are recorded in `docs/plans/T20/evidence.md`; the live record's WBS work package `01a26f28-ed8e-7c0e-a1d3-5f958eeecd58` remains `open` with all acceptance criteria `met: false`, so unit delivery is not closure. A unit PR merge does not satisfy the DoD until its scenario rows show a captured command and result.
