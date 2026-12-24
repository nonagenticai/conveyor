---
document_id: "01a2759c-c7f6-7568-9524-83fceb1cb32a"
version: 1
title: "User stories — T20 Org charts, the chain of command and RACI"
project: "T20"
unit: "T20"
category: "user-stories"
published_at: "2026-12-14T17:48:17.234777+00:00"
---

# User stories — T20 Org charts, the chain of command and RACI

## Personas

- **Programme manager** — opens, parents, holds and closes seats; reads the chart, the RACI matrix and the queues; owns the acceptance and the issue queue.
- **Seat holder / delivery seat** — reads their position, working-set and team queues; escalates up the chain; addresses a note to an addressable seat.
- **SRO** — needs a solo tenant to operate and every benefit to resolve to an accountable seat.
- **Programme office / BCM** — registers T20 in the seed, runs the T12 acceptance re-run, and measures the benefit.
- **Console and walk user** — needs honest empty, error, happy and refusal states, with a seat as a view preset, never a privilege.

## Stories

One BDD story per unit, from `docs/plans/T20/bdd-pack.md`:

- **U1 — seats and the chain of command.** As the programme manager, I want to open, parent, hold and close seats on two chains with a computed `chain_of_command` view, so that the reporting line is a governed graph the resolver, the charts and the queues read.
- **U2 — resolver, escalation and the implementer reframe.** As the programme manager, I want the action gate to read the caller's active seat before the meta-role and compiled scope, and `positions.escalate_for` to walk the chain to the lowest seat holding a class, so that a position refines the role defaults and escalation is computed.
- **U3 — RACI.** As the programme manager, I want typed RACI assignments over a subject with exactly one accountable seat and a matrix read, so that responsibility and accountability are a queryable record and dual control is refused at assignment.
- **U4 — collaboration and queues.** As a seat holder, I want to address a note to an addressable seat, open a thread that resolves into a card or an approval, and read my position, working-set and team queues, so that collaboration is recorded without becoming chat and a note never moves a card.
- **U5 — destinations and walk routes.** As a programme manager, I want the chart, RACI matrix and seat detail to render from live action reads with honest states, and the same three routes in the walk, so that the organisation is usable without a fixture.
- **U6 — registration and acceptance.** As the programme office, I want T20 registered so the seed row is unchanged by T20's own actions and the T12 re-run names the accountable seat, so that the seed, the spec and the tranche review agree.
- **U7 — sole holder and accountable seat.** As the SRO, I want a one-human tenant to wear two seats as `R` and `A` while one seat as both stays refused, and a benefit to resolve through RACI `A` or the change chain's `approve`, so that solo tenants operate without weakening dual control.

## Scenarios

44 Gherkin scenarios in one file, each with a unique `@verify` id: U1 `T20-U1.1`–`U1.5` (5); U2 `T20-U2.1`–`U2.6` (6); U3 `T20-U3.1`–`U3.4` (4); U4 `T20-U4.1`–`U4.5` (5); U5 `T20-U5.1`–`U5.14` (14); U6 `T20-U6.1`–`U6.4` (4); U7 `T20-U7.1`–`U7.6` (6). Each refusal is its own scenario; U5 asserts empty, error, happy and one refusal per destination.

## Verify

Each scenario's `Verify:` line names the test function or spec and its command shape in the bdd-pack. Rust shapes go through `cargo-guard.py test -p conveyor-actions|store|api|server --test positions|raci|collaboration|messages|benefits_accountability|position_graph|raci_graph|collaboration_graph|organisation_loop`; UI through `npx playwright test apps/web/e2e/{org-chart,organisation,positions,raci}.spec.ts`; registration through `bash scripts/ci/tests/t20_model_source.sh` and `python3 scripts/model-artefacts.py --check --project t20`. The live GitHub issue bodies are the authoritative carriers; this pack is the seed `issue-create` cuts them from, and a divergence is resolved in the issue. Every cell marked *to record at delivery* is filled from the issue, the PR and the run; the draft asserts no live result.

Every story's `so that` ties to the measured gap in plan §2, and every refusal named in a scenario is a server code (`422 position_scope_violation`, `422 position_cycle`, `409 position_vacant`, `409 authority_escalation_denied`, `409 no_authority_in_chain`, `409 accountable_exists`, `422 responsible_required`, `422 dual_control_same_holder`). The seven unit story blocks are the source of the GitHub issues; the issue body governs once cut.
