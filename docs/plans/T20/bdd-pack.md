---
document: T20/bdd-pack
version: 1
status: draft
project: T20
category: work-package-spec
phase: G
plateau: capability
owner: programme-manager
reviewer: SRO
review_date: 2026-12-07
---

# T20 — Delivery-item pack (BDD)

The delivery-item set of `docs/SPEC_V2.md` §5.8 for T20's seven units: one user story per unit, Gherkin acceptance criteria with one unique `@verify` id per scenario, the six INVEST rows with this unit's own evidence, and a per-scenario Definition of Done skeleton. The scenarios are cut from the slice plan's acceptance sentences and refusals (`docs/plans/T20-org-charts-and-chain-of-command.md` §4–§8); no scenario invents a behaviour the plan does not state.

**Authority.** The live GitHub issue bodies are the authoritative carriers. This pack is the seed they are cut from: `issue-create` cuts each unit's `## User story`, its Gherkin scenarios with their `Verify:` lines, the INVEST rows and the per-scenario DoD from the sections below; the issue body then governs, and a divergence is resolved in the issue, never by quietly editing this pack. Every cell marked *to record at delivery* is filled from the issue, the PR and the run — this draft asserts no live result, artefact id, approval or verdict. Every Definition-of-done row names its Verify command shape: an *existing test* is one the merged units left in the tree (`evidence.md` indexes the unit evidence); a *test to create* is the target the delivery session creates before it can record a result; the Result column stays *to record at delivery* until the run is captured.

**Category.** The standard's four Delivery categories (`user-stories`, `acceptance-criteria`, `definition-of-ready`, `definition-of-done`) are recorded against this one file (artifact register T20-A13–A16); `work-package-spec` is the standard's single name for the four-section set (§5.8). The delivery session records the four project-level category rows rather than splitting the content into four homes.

**Recorded state.** The plan's §8 snapshot (2026-11-30) says U1–U3 delivered, U4 claimed and U7 landing before U5; it is superseded by the measured record in `docs/plans/T20/evidence.md`: all seven units are merged on `origin/main` — U1 #1130 (PR #1133, 2026-12-01), U2 #1136 (PR #1164, 2026-12-01), U3 #1141 (PR #1150, 2026-12-01), U4 #1169 (PR #1294, 2026-12-02), U5 #1182 (PR #1323, 2026-12-03), U6 #1183 (PR #1353, 2026-12-03), U7 #1194 (PR #1309, 2026-12-02). This pack re-asserts no outcome and no evidence; every DoD row stays a skeleton until a run is captured.

## Refusal set and standing rules

| Code / rule | What it refuses | Unit |
|---|---|---|
| `422 position_scope_violation` | a child seat whose scope is broader than its parent's — a project seat parented to a work-package seat | U1 |
| `422 position_cycle` | a parent chain loop across rows (self-parent is the `0119` CHECK) | U1 |
| `409 position_vacant` | a seat with neither a holder nor a binding deciding, being escalated to, being addressed, or being resolved as accountable | U1, U4, U7 |
| `409 authority_escalation_denied` | a position grant that adds an action beyond the caller's meta-role | U2 |
| `409 no_authority_in_chain` | an escalation or accountable-seat resolution where no seat holds the class and no live delegation does | U2, U7 |
| `409 accountable_exists` | a second `A` on one subject (action refusal; the partial unique index is the second door) | U3 |
| `422 responsible_required` | a subject whose assignment set carries no `R` | U3 |
| `422 dual_control_same_holder` | one holder wearing `R` and `A`; one seat as both letters stays refused even in the sole-holder mode | U3, U7 |
| Note rule | a note is not an event, carries no assignment, and never moves a card | U4 |
| Playwright rule | each production destination's spec asserts empty, error, happy and one refusal, against the live read — no fixture | U5 |

## U1 — Seats and the chain of command

**Plan part (§8).** `0119`: `position`, `position_authority`, `position_delegation`; the two chains; `chain_of_command`.

### User story

As the programme manager, I want to open, parent, hold and close seats on two chains with a computed `chain_of_command` view, so that the organisation's reporting line is a governed graph the resolver, the charts and the queues read, instead of a department tree with no seats in it.

### Acceptance criteria

```gherkin
Feature: Seats and the chain of command

  @verify=T20-U1.1
  Scenario: A work-package seat under its project seat is one graph
    Given a project seat P on the line chain, scoped to project X
    And a work-package seat C scoped to a work package of X with no parent
    When the PM creates C with parent_position_id P
    Then C is stored on the line chain with status open and parent P
    And chain_of_command returns C under P
    And positions.chart returns the same nodes in one read

  @verify=T20-U1.2
  Scenario: A project seat cannot be parented to a work-package seat
    Given a work-package seat W on the line chain
    When the PM creates a project seat with parent_position_id W
    Then the action is refused 422 position_scope_violation
    And no position row is written

  @verify=T20-U1.3
  Scenario: A parent loop is refused
    Given line-chain seats A and B, with B parented to A
    When the PM updates A to name B as its parent
    Then the action is refused 422 position_cycle
    And A's parent is unchanged
    And the self-parent case is already refused by the 0119 CHECK

  @verify=T20-U1.4
  Scenario: A vacant seat cannot decide
    Given a seat S carrying position_authority for approve, with no holder and no binding
    When an approval is recorded in S's name
    Then the action is refused 409 position_vacant
    And no approval row is written

  @verify=T20-U1.5
  Scenario: The position schema applies forward-only on real Postgres
    Given a database at the migration head before 0119
    When 0119_organisation_position.sql is applied forward-only
    Then position, position_authority and position_delegation exist with RLS ENABLE and FORCE and tenant_isolation
    And the scope CHECKs and the UNIQUE NULLS NOT DISTINCT constraint hold
```

### Verify lines

| @verify | Verify (command or test shape) |
|---|---|
| T20-U1.1 | to create — `crates/actions/tests/positions.rs`: `positions.create` + `positions.chain` + `positions.chart` happy path on the real-Postgres fixture |
| T20-U1.2 | to create — action test `project_seat_parented_to_work_package_is_refused`, asserting `422 position_scope_violation` and zero rows |
| T20-U1.3 | to create — update-path test asserting `422 position_cycle` and an unchanged parent, beside the self-parent CHECK test |
| T20-U1.4 | to create — decision-in-a-vacant-seat test asserting `409 position_vacant` and no approval row |
| T20-U1.5 | to create — migration test applying `migrations/0119_organisation_position.sql` forward-only on real Postgres, asserting catalog shape and RLS (plan §9: real Postgres) |

### Definition of ready (INVEST)

| Criterion | This unit's evidence |
|---|---|
| Independent | blocked-by: none. The unit lands `migrations/0119` and the position store/domain/actions files; U2–U5, U7 consume it, it consumes no unit. |
| Negotiable | the outcome is fixed (the two chains, the view, three refusals); the view's SQL shape and the store module split are settled at delivery. |
| Valuable | the story's `so that` names the measured gap: `grep -rn "report_to\|chain_of_command\|org_chart" crates/` → no product hit (plan §2). |
| Estimable | baseline `main@831e63929`; files: `migrations/0119_organisation_position.sql`, the position store and domain modules, the `positions.*` action family and the `chain_of_command` view (exact paths named at delivery). |
| Small | one migration set and one action family — one run scale. |
| Testable | five scenarios, each with a unique `@verify`; every refusal is its own scenario. |

### Definition of done

| Scenario (@verify) | Evidence | Result |
|---|---|---|
| Seats are one graph (`T20-U1.1`) | `cargo-guard.py test -p conveyor-actions --test positions the_chain_and_the_chart_read_the_same_graph` (existing test) | to record at delivery |
| Project seat parented to a work-package seat refused (`T20-U1.2`) | `cargo-guard.py test -p conveyor-actions --test positions the_scope_and_cycle_refusals_reach_the_wire`; `cargo-guard.py test -p conveyor-store --test position_graph a_child_cannot_widen_its_parents_scope` (existing tests) | to record at delivery |
| Parent loop refused (`T20-U1.3`) | `cargo-guard.py test -p conveyor-actions --test positions the_scope_and_cycle_refusals_reach_the_wire`; `cargo-guard.py test -p conveyor-store --test position_graph the_parentage_cannot_form_a_cycle` (existing tests) | to record at delivery |
| Vacant seat cannot decide (`T20-U1.4`) | `cargo-guard.py test -p conveyor-actions --test positions a_vacant_seat_cannot_decide` (existing test) | to record at delivery |
| Migration forward-only on real Postgres (`T20-U1.5`) | `cargo-guard.py test -p conveyor-store --test organisation_schema t20_0119_applies_forward_only` (test to create); live-Postgres forward-only apply to record | to record at delivery |

## U2 — The resolver, escalation and the implementer reframe

**Plan part (§8).** The resolver at `precheck`; `positions.escalate_for`; `implementer_id` reframed.

### User story

As the programme manager, I want the action gate to read the caller's active seat before the meta-role and the compiled scope, and `positions.escalate_for` to walk the chain to the lowest seat holding a decision class, so that a position refines the role defaults and escalation is computed from the chain instead of quoted in a charter.

### Acceptance criteria

```gherkin
Feature: The resolver, escalation and the implementer reframe

  @verify=T20-U2.1
  Scenario: A seat withholds an action the meta-role allows
    Given a caller whose job meta-role allows action X
    And the caller's active seat carries position_authority for X with allowed false
    When the caller invokes X over HTTP
    Then the invocation is refused by the gate
    And X's handler is not reached and no row is written

  @verify=T20-U2.2
  Scenario: A seat cannot add authority beyond the meta-role
    Given a caller whose job meta-role does not allow action X
    When authority.grant is called for the caller's seat with action X
    Then the action is refused 409 authority_escalation_denied
    And no position_authority row is written

  @verify=T20-U2.3
  Scenario: Escalation lands on the lowest ancestor holding the class
    Given decision class approve is held by the parent of a work-package seat and by the programme seat
    When positions.escalate_for is called for the work-package seat and class approve
    Then the parent seat is returned
    And the programme seat is not returned

  @verify=T20-U2.4
  Scenario: No holder in the chain refuses
    Given no seat on the chain holds decision class deploy and no live delegation does
    When positions.escalate_for is called for the seat and class deploy
    Then the action is refused 409 no_authority_in_chain

  @verify=T20-U2.5
  Scenario: A live delegation resolves and a lapsed one does not
    Given a delegation for class approve with ends_at in the future
    And a second delegation for class approve whose ends_at has passed
    When escalate_for runs with a pinned clock on each side of both dates
    Then the live delegation resolves and the lapsed one is ignored
    And no row is rewritten by the lapse

  @verify=T20-U2.6
  Scenario: The implementer is the project-scoped instance of R is not A
    Given a project whose RACI records an R seat and an A seat
    When the action sets development_project.implementer_id to the seat that accepts the work package
    Then the existing §5.4 separation rule refuses it
    And a pre-T20 row with the column already set still reads
```

### Verify lines

| @verify | Verify (command or test shape) |
|---|---|
| T20-U2.1 | to create — HTTP-level action test with a seat-bound bearer, asserting the gate's refusal and an unexecuted handler (plan §9: proved through HTTP, not a unit call) |
| T20-U2.2 | to create — `authority.grant` test asserting `409 authority_escalation_denied` and zero rows |
| T20-U2.3 | to create — `positions.escalate_for` test asserting the lowest holder is returned |
| T20-U2.4 | to create — `positions.escalate_for` test asserting `409 no_authority_in_chain` |
| T20-U2.5 | to create — test with pinned `starts_at`/`ends_at` values, one live and one lapsed delegation |
| T20-U2.6 | to create — extension of the existing §5.4 implementer test, RACI-aware |

### Definition of ready (INVEST)

| Criterion | This unit's evidence |
|---|---|
| Independent | blocked-by: U1 (the position tables it reads). After U1 merges it lands `crates/actions/src/invoke.rs` (precheck), the `positions.escalate_for` action and the implementer reframe; no other unit edits those files. |
| Negotiable | the outcome is fixed (withhold, `409 authority_escalation_denied`, lowest holder, `409 no_authority_in_chain`); the precheck insertion point and the delegation-clock test shape are settled at delivery (§5 fixes the resolution order). |
| Valuable | the story removes the measured gap: escalation is prose only (`SPEC_V2` §6.6 rule 6; `charter.escalation_path` free text) and separation of duties is one column (plan §2). |
| Estimable | baseline `main@831e63929`; files: `crates/actions/src/invoke.rs`, `crates/actions/src/spec.rs`, the positions action module, the organisation-position store module, and the HTTP test harness. |
| Small | one resolution step, one action, one column reframe — one run scale. |
| Testable | six scenarios; the primary withholding refusal has an HTTP shape, not a unit-call shape. |

### Definition of done

| Scenario (@verify) | Evidence | Result |
|---|---|---|
| Seat withholds a meta-role allowance (`T20-U2.1`) | `cargo-guard.py test -p conveyor-actions --test positions a_seat_withholds_an_action_the_meta_role_allows` (existing action-surface test); the HTTP-transport proof to record | to record at delivery |
| Grant beyond meta-role refused (`T20-U2.2`) | `cargo-guard.py test -p conveyor-actions --test positions a_grant_cannot_add_beyond_the_meta_role` (existing test) | to record at delivery |
| Escalation lands on the lowest holder (`T20-U2.3`) | `cargo-guard.py test -p conveyor-actions --test positions escalation_lands_on_the_lowest_holder` (existing test) | to record at delivery |
| No holder in chain refused (`T20-U2.4`) | `cargo-guard.py test -p conveyor-actions --test positions no_holder_in_the_chain_refuses` (existing test) | to record at delivery |
| Live delegation honoured, lapsed ignored (`T20-U2.5`) | `cargo-guard.py test -p conveyor-actions --test positions a_lapsed_delegation_is_ignored_by_the_escalation` (existing test) | to record at delivery |
| Implementer reframed as R is not A (`T20-U2.6`) | `cargo-guard.py test -p conveyor-actions --test raci the_implementer_cannot_be_the_accountable`; `cargo-guard.py test -p conveyor-actions --test development_project the_implementer_cannot_decide_its_own_merge_gate` (existing tests) | to record at delivery |

## U3 — RACI assignments and the matrix

**Plan part (§8).** `0121`: `raci_assignment`, `raci.matrix`.

### User story

As the programme manager, I want typed RACI assignments over a subject with exactly one accountable seat and a matrix read, so that responsibility and accountability are a queryable record and dual control is refused at the point of assignment.

### Acceptance criteria

```gherkin
Feature: RACI assignments and the matrix

  @verify=T20-U3.1
  Scenario: Assignments are written and read back as a matrix
    Given a project subject with seats S1 and S2
    When raci.assign writes R for S1 and A for S2
    Then two raci_assignment rows are written
    And raci.matrix returns the subject with its R, A, C and I letters and seats

  @verify=T20-U3.2
  Scenario: A second accountable seat is refused
    Given a subject whose A is already held by seat S2
    When raci.assign writes A for seat S3
    Then the action is refused 409 accountable_exists
    And no second A row is written
    And the partial unique index uq_raci_accountable is the second door

  @verify=T20-U3.3
  Scenario: A subject left without an R is refused
    Given a subject with an A, a C and one R
    When the last R is revoked
    Then the action is refused 422 responsible_required
    And the revoke does not commit

  @verify=T20-U3.4
  Scenario: One holder as R and A is refused
    Given one user holding seats S1 and S2
    When S1 is assigned R and S2 is assigned A on one subject
    Then the action is refused 422 dual_control_same_holder
    And no row is written
    And the refusal is a join over rows, not a row-level CHECK
```

### Verify lines

| @verify | Verify (command or test shape) |
|---|---|
| T20-U3.1 | to create — `crates/actions/tests/raci.rs`: `raci.assign` + `raci.matrix` happy path |
| T20-U3.2 | to create — action test for `409 accountable_exists`, plus a migration test proving `uq_raci_accountable` rejects a direct second insert |
| T20-U3.3 | to create — separate scenario test for `422 responsible_required` on the last-R revoke (plan §9: three refusals, three scenarios) |
| T20-U3.4 | to create — separate scenario test for `422 dual_control_same_holder` across two seats held by one user |

### Definition of ready (INVEST)

| Criterion | This unit's evidence |
|---|---|
| Independent | blocked-by: U1 (`raci_assignment.position_id` references `position`). After U1 it lands `migrations/0121` and the raci store/domain/actions modules only. |
| Negotiable | the outcome is fixed (the three refusals and the matrix); the split between the partial index and the action check is settled at delivery — the plan fixes the index as exactly-one-A and the R≠A join as an action refusal. |
| Valuable | the story removes the measured gap: `grep -rn "raci" migrations/ crates/` → zero (plan §2). |
| Estimable | baseline `main@831e63929`; files: `migrations/0121_organisation_raci.sql`, the raci store and domain modules, the `raci.*` action family and the matrix read. |
| Small | one migration and one action family — one run scale. |
| Testable | four scenarios; the three refusals are three separate scenarios, per plan §9. |

### Definition of done

| Scenario (@verify) | Evidence | Result |
|---|---|---|
| Matrix written and read (`T20-U3.1`) | `cargo-guard.py test -p conveyor-actions --test raci raci_letters_round_trip_and_matrix_reports_completeness` (existing test) | to record at delivery |
| Second A refused (`T20-U3.2`) | `cargo-guard.py test -p conveyor-actions --test raci a_second_accountable_is_refused`; `cargo-guard.py test -p conveyor-store --test raci_graph a_vacant_accountable_never_collides` (existing tests; the partial unique index is the second door) | to record at delivery |
| No-R subject refused (`T20-U3.3`) | `cargo-guard.py test -p conveyor-actions --test raci a_responsible_without_an_accountable_is_refused` (existing test) | to record at delivery |
| One holder as R and A refused (`T20-U3.4`) | `cargo-guard.py test -p conveyor-actions --test raci one_holder_as_accountable_and_responsible_is_refused`; `cargo-guard.py test -p conveyor-store --test raci_graph one_holder_cannot_be_both` (existing tests) | to record at delivery |

## U4 — Collaboration, threads and the three queues

**Plan part (§8).** `0122`: `collaboration_request`, `message_thread` and the `message` seat-addressing columns; the three queues.

### User story

As a seat holder, I want to address a note to an addressable seat, open a thread that resolves into a card or an approval, and read my position, working-set and team queues, so that collaboration is recorded without becoming chat and a note can never move a card.

### Acceptance criteria

```gherkin
Feature: Collaboration, threads and the three queues

  @verify=T20-U4.1
  Scenario: A note to a vacant seat is refused
    Given a seat with no holder and no binding
    When messages.post addresses that seat
    Then the action is refused 409 position_vacant
    And no message row is written

  @verify=T20-U4.2
  Scenario: A note to an addressable seat records and moves nothing
    Given a card in list L assigned to seat P's holder, with no lease
    When a note is posted to P referencing the card
    Then the message row exists with its from and to positions and intent
    And the card's list, assignee, lease and runs are unchanged
    And no event row is written for the note

  @verify=T20-U4.3
  Scenario: A thread resolves into a card or an approval, never a decision
    Given an open thread
    When messages.resolve names resolution_kind card and a card id
    Then the thread stores resolution_kind, resolution_id, resolved_by_position_id and resolved_at
    And no approval or decision row is created by the resolve
    And resolution_kind is the closed set card or approval

  @verify=T20-U4.4
  Scenario: A consultation writes a C row or is refused
    Given a collaboration.request from seat S1 to seat S2 on a subject
    When the consultation is recorded
    Then a raci C row exists for S2 on the subject
    Or the request is refused when S2 cannot be consulted

  @verify=T20-U4.5
  Scenario: The three queues share one membership predicate
    Given seat P whose holder holds a leased card and a card with a live run
    And a done card and an archived card assigned to the same holder
    When queues.position, queues.working_set and queues.team are read
    Then the leased and live-run cards appear and the done and archived cards do not by default
    And queues.team applies the predicate over chain_of_command descendants and unions R- or A-held project cards
```

### Verify lines

| @verify | Verify (command or test shape) |
|---|---|
| T20-U4.1 | to create — `messages.post` test asserting `409 position_vacant` and zero message rows |
| T20-U4.2 | to create — action test comparing the card's list, assignee, lease and run rows before and after the note (plan §9: a note cannot move a card) |
| T20-U4.3 | to create — `messages.resolve` test asserting the stored resolution columns and zero approval rows |
| T20-U4.4 | to create — `collaboration.request`/`answer` test asserting the C row or the refusal |
| T20-U4.5 | to create — queue-read test over a fixture with leased, live-run, done and archived cards, `team_queue` over descendants |

### Definition of ready (INVEST)

| Criterion | This unit's evidence |
|---|---|
| Independent | blocked-by: U1 (seat addressing) and U3 (the C row). Its shared registry/mirror sequencing follows U2 (plan §8); after those no other unit edits `migrations/0122` or the collaboration/messages/queues modules. |
| Negotiable | the outcome is fixed (the vacant refusal, the note rule, the thread resolution, the queues); the `thread_id`-only membership and the `meta` free-form refs are settled at delivery (§4 fixes them as design). |
| Valuable | the story prevents messaging from becoming chat and a note from deciding — the plan's named risk (§10), with the card state as the observable. |
| Estimable | baseline `main@831e63929`; files: `migrations/0122_collaboration.sql`, the message seat-addressing columns, the collaboration, messages and queues action modules and the queue views. |
| Small | one migration and three read actions — one run scale. |
| Testable | five scenarios, each with `@verify`; U4.2's compare-before-and-after is the §9 acceptance. |

### Definition of done

| Scenario (@verify) | Evidence | Result |
|---|---|---|
| Note to a vacant seat refused (`T20-U4.1`) | `cargo-guard.py test -p conveyor-actions --test messages messages_refuse_a_vacant_seat_a_bad_subject_and_a_bad_resolution`; `cargo-guard.py test -p conveyor-actions --test collaboration a_request_to_a_vacant_seat_is_refused_and_writes_nothing` (existing tests) | to record at delivery |
| Note moves nothing (`T20-U4.2`) | `cargo-guard.py test -p conveyor-actions --test messages a_thread_log_lists_its_notes_and_resolves_into_its_card` (existing test; carries the compare-before-and-after assertions) | to record at delivery |
| Thread resolves without deciding (`T20-U4.3`) | `cargo-guard.py test -p conveyor-actions --test messages a_thread_log_lists_its_notes_and_resolves_into_its_card`; `cargo-guard.py test -p conveyor-store --test collaboration_graph a_thread_resolves_into_a_card_and_never_a_decision` (existing tests) | to record at delivery |
| Consultation writes a C row or is refused (`T20-U4.4`) | `cargo-guard.py test -p conveyor-actions --test collaboration a_consultation_writes_the_c_row_and_a_non_raci_subject_is_refused` (existing test) | to record at delivery |
| Queues share the membership predicate (`T20-U4.5`) | `cargo-guard.py test -p conveyor-actions --test queues the_three_queues_follow_one_predicate`; `cargo-guard.py test -p conveyor-store --test collaboration_graph the_queues_are_three_reads_of_one_predicate` (existing tests) | to record at delivery |

## U5 — The three destinations and the walk routes

**Plan part (§8).** The three `apps/web` destinations and the walk's Organisation routes.

### User story

As a programme manager, I want the chart, the RACI matrix and the seat detail to render from the live action reads with honest empty, error, happy and refusal states — and the same three routes in the walk — so that the organisation is usable without a fixture and a seat in the walk stays a view preset, never a privilege.

### Acceptance criteria

```gherkin
Feature: The organisation destinations

  @verify=T20-U5.1
  Scenario: The chart's empty state names the scope
    Given a scope with no seats
    When /organisation/chart is opened
    Then the empty state names the selected scope
    And no fixture node is rendered

  @verify=T20-U5.2
  Scenario: The chart's error state is honest
    Given positions.chart fails for the selected scope
    When /organisation/chart is opened
    Then the error state shows the failure
    And no stale graph is rendered

  @verify=T20-U5.3
  Scenario: The chart renders the graph and the seat panel
    Given a scope whose seats form a chain
    When /organisation/chart is opened
    Then the DOM tree renders the nodes and edges from positions.chart
    And the ancestor and authority panel shows the selected seat

  @verify=T20-U5.4
  Scenario: The chart surfaces a refused seat creation
    Given the chart's seat form
    When a seat is submitted with a parent outside the child's ancestor scope
    Then the server's 422 position_scope_violation is shown
    And no node is added

  @verify=T20-U5.5
  Scenario: The chart's node is a URL
    Given a rendered chart node
    When the node is followed
    Then /organisation/positions/:id resolves that seat

  @verify=T20-U5.6
  Scenario: The RACI matrix's empty state
    Given a subject with no assignments
    When /organisation/raci is opened
    Then the empty state shows the subject with no letters
    And no fixture row is rendered

  @verify=T20-U5.7
  Scenario: The RACI matrix's error state
    Given raci.matrix fails
    When /organisation/raci is opened
    Then the error state shows the failure
    And no stale matrix is rendered

  @verify=T20-U5.8
  Scenario: The RACI matrix renders its rows
    Given a subject with R, A, C and I assignments
    When /organisation/raci is opened
    Then the matrix shows each letter with its seat

  @verify=T20-U5.9
  Scenario: A second A is refused in the form with the server's code
    Given a subject whose A is set
    When the form submits a second A
    Then the server's 409 accountable_exists is shown
    And the matrix is unchanged

  @verify=T20-U5.10
  Scenario: The seat page's empty state
    Given a seat with no ancestry beyond itself and no delegations
    When /organisation/positions/:id is opened
    Then the chain, delegation and escalation panels state their emptiness
    And no fixture delegation is rendered

  @verify=T20-U5.11
  Scenario: The seat page's error state
    Given the seat read or its escalation read fails
    When /organisation/positions/:id is opened
    Then the error state shows the failure
    And no stale chain is rendered

  @verify=T20-U5.12
  Scenario: The seat page renders chain, delegations and resolved escalation
    Given a seat with a chain, a dated delegation and a class holder
    When /organisation/positions/:id is opened
    Then the chain, the delegation with its expiry and the resolved escalation per class are shown

  @verify=T20-U5.13
  Scenario: The seat page surfaces no authority in chain
    Given a class held by no ancestor and no live delegation
    When the escalation panel resolves that class
    Then the server's 409 no_authority_in_chain is shown

  @verify=T20-U5.14
  Scenario: The walk carries the same three routes and no privilege
    Given the walk's Organisation destination
    Then it carries /organisation/chart, /organisation/raci and /organisation/positions/:id
    And entering a seat changes the view preset only, never a privilege
```

### Verify lines

| @verify | Verify (command or test shape) |
|---|---|
| T20-U5.1–T20-U5.13 | to create — the three destinations' Playwright specs (paths to confirm at delivery) against the live server read, one spec per destination asserting empty, error, happy and the named refusal; no fixture (§10.5) |
| T20-U5.14 | executed — `cd apps/walk && npx playwright test e2e/portfolio-organisation/org-chart.spec.ts e2e/portfolio-organisation/raci.spec.ts e2e/portfolio-organisation/seat.spec.ts`: 9/9 passed at `f40b53d513` (`docs/evidence/t20/walk/receipt.json`); the three specs assert the three routes and the view-preset rule (`seat.spec.ts`, `entering a seat changes the view preset only, never a privilege`) |

### Definition of ready (INVEST)

| Criterion | This unit's evidence |
|---|---|
| Independent | blocked-by: U1–U4 (every read it renders). After those it lands `apps/web/src/screens/org_chart.rs`, the `/organisation/raci` and `/organisation/positions/:id` routes and their specs, and the walk's Organisation route set — files no other unit edits. |
| Negotiable | the outcome is fixed (the four states per destination and the URL node); the scope switcher's shape and the DOM-tree rendering are settled at delivery. |
| Valuable | the story removes the measured gap: `/organisation` lists jobs; no chart, no RACI (`docs/design/GEMBA-WALK-SPEC.md:75`, plan §2), and no production screen may render a fixture (§10.5). |
| Estimable | baseline `main@831e63929`; files: `apps/web/src/screens/org_chart.rs` (named in the plan's `adds_modules`), the two sibling routes, three Playwright specs and the walk route set. |
| Small | three screens, three specs and the walk's route set — one run scale. |
| Testable | fourteen scenarios; every state has its own `@verify` and every assertion runs against the live read. |

### Definition of done

| Scenario (@verify) | Evidence | Result |
|---|---|---|
| Chart empty (`T20-U5.1`) | `npx playwright test apps/web/e2e/org-chart.spec.ts -g "a scope with no seat says what would create one"` (existing spec; Playwright run to record) | to record at delivery |
| Chart error (`T20-U5.2`) | `npx playwright test apps/web/e2e/org-chart.spec.ts -g "a failed chart read is the problem panel with the server's text"` (existing spec; Playwright run to record) | to record at delivery |
| Chart happy + seat panel (`T20-U5.3`) | `npx playwright test apps/web/e2e/org-chart.spec.ts -g "the chart renders the graph and a node is a URL"` (existing spec; Playwright run to record) | to record at delivery |
| Chart refusal `422 position_scope_violation` (`T20-U5.4`) | `npx playwright test apps/web/e2e/org-chart.spec.ts -g "the chart surfaces the seat-scope refusal"` (test to create) | to record at delivery |
| Node is a URL (`T20-U5.5`) | `npx playwright test apps/web/e2e/org-chart.spec.ts -g "the chart renders the graph and a node is a URL"` (existing spec; Playwright run to record) | to record at delivery |
| RACI empty (`T20-U5.6`) | `npx playwright test apps/web/e2e/raci.spec.ts -g "an empty tenant says so, never a fixture"` (existing spec; Playwright run to record) | to record at delivery |
| RACI error (`T20-U5.7`) | `npx playwright test apps/web/e2e/raci.spec.ts -g "a failed matrix read is the error panel, with a retry"` (existing spec; Playwright run to record) | to record at delivery |
| RACI happy (`T20-U5.8`) | `npx playwright test apps/web/e2e/raci.spec.ts -g "the matrix renders assignments and a second A is the server's refusal"` (existing spec; Playwright run to record) | to record at delivery |
| RACI refusal `409 accountable_exists` (`T20-U5.9`) | `npx playwright test apps/web/e2e/raci.spec.ts -g "the matrix renders assignments and a second A is the server's refusal"` (existing spec; Playwright run to record) | to record at delivery |
| Seat page empty (`T20-U5.10`) | `npx playwright test apps/web/e2e/positions.spec.ts -g "the seat page states its empty panels"` (test to create) | to record at delivery |
| Seat page error (`T20-U5.11`) | `npx playwright test apps/web/e2e/positions.spec.ts -g "a failed seat read is the problem panel"` (test to create) | to record at delivery |
| Seat page happy (`T20-U5.12`) | `npx playwright test apps/web/e2e/positions.spec.ts -g "a seat shows its chain, its delegations and the resolution per class"` (existing spec; Playwright run to record) | to record at delivery |
| Seat page refusal `409 no_authority_in_chain` (`T20-U5.13`) | `npx playwright test apps/web/e2e/positions.spec.ts -g "the seat page surfaces no authority in chain"` (test to create) | to record at delivery |
| Walk routes and no privilege (`T20-U5.14`) | `cd apps/walk && npx playwright test e2e/portfolio-organisation/org-chart.spec.ts e2e/portfolio-organisation/raci.spec.ts e2e/portfolio-organisation/seat.spec.ts` — 9 passed (`docs/evidence/t20/walk/receipt.json`; view-preset assertion in `seat.spec.ts`) | passed 9/9 at `f40b53d513` |

## U6 — Registration and the acceptance

**Plan part (§8).** Registration and the acceptance: `seed/programme.json` unchanged by T20's own actions; T12 re-runs with the chart and names the accountable seat per benefit.

### User story

As the programme office, I want T20 registered as a programme project whose seed row is unchanged by T20's own actions and whose acceptance re-runs the T12 tranche check with the chart and the accountable-seat read, so that the seed, the spec and the tranche review agree on one record.

### Acceptance criteria

```gherkin
Feature: Registration and the acceptance

  @verify=T20-U6.1
  Scenario: The seed row is registered with its typed meta
    Given seed/programme.json
    When the seed test runs
    Then T20 is present with status active, tranche 10 and meta.plan naming the T20 plan
    And meta.expected_outputs includes architecture-artifact and architecture-design
    And the seed validates

  @verify=T20-U6.2
  Scenario: T20's own actions leave the seed unchanged
    Given the registered seed row
    When the T20 action set runs in a test tenant
    Then seed/programme.json is byte-identical
    And the seed test still passes
    And no action writes the seed

  @verify=T20-U6.3
  Scenario: T12 re-runs with the chart and the accountable seat
    Given the T12 acceptance instrument
    When it re-runs after T20
    Then each benefit names its accountable seat through the RACI A or the change chain's approve class
    And the re-run is recorded in the tranche review

  @verify=T20-U6.4
  Scenario: The model-source check confirms the existing manifest and live rows
    Given the live T20 project row exists and docs/architecture/t20/manifest.json names project_key T20 and project_id 01a249bc-6380-7de8-bf09-8367397aa880
    When the register supplies the approved keys
    Then python3 scripts/model-artefacts.py --check --project t20 passes
    And the manifest and the seven live approved rows exist in the record
```

### Verify lines

| @verify | Verify (command or test shape) |
|---|---|
| T20-U6.1 | existing seed test (exact name to confirm) extended with T20's row assertions; `seed/programme.json` validation (to create the assertions) |
| T20-U6.2 | to create — seed test plus a byte-hash compare of `seed/programme.json` around a T20 action run |
| T20-U6.3 | recorded — tranche-review copy `docs/evidence/t20/tranche-review/tranche-review-copy.md`, receipt `t12-rerun-receipt.json` (live `tranche-review` document `01a29783-8ccc-722c-acdf-0780c3a02efe`, published 2026-12-21T07:33:40Z; T12 re-run `architecture_and_benefits_acceptance` + `architecture_and_benefits_acceptance_one_human` both passed in CI run `50740124212` at `ae6c9ae6f5`; live half not exercised — owner ruling 2026-11-24; B7 remains unmeasured); `bash scripts/ci/tests/t20_tranche_review_copy.sh T20TRC.1` |
| T20-U6.4 | `python3 scripts/model-artefacts.py --check --project t20`; `bash scripts/ci/tests/t20_model_source.sh` asserts the existing `docs/architecture/t20/manifest.json` (`model-artefacts/v1`, `project_key` T20, `project_id` `01a249bc-6380-7de8-bf09-8367397aa880`) and the seven live approved rows (`docs/plans/T20/architecture-design.md:85-94`) |

### Definition of ready (INVEST)

| Criterion | This unit's evidence |
|---|---|
| Independent | blocked-by: U1–U5 and U7 (it closes the set). It lands one seed row and the acceptance record; no migration and no other unit's files. |
| Negotiable | the outcome is fixed (the seed facts and the T12 re-run); the tranche-review entry's wording and the model-check timing are settled at delivery. |
| Valuable | the story keeps the seed, the spec and the live record from disagreeing (plan §1; plan §10 risk "the seed row and §12 disagree"). |
| Estimable | baseline `main@831e63929`; files: the T20 row in `seed/programme.json`, the seed test in `crates/store/src/seed_programme.rs`, the T12 acceptance instrument and the tranche-review record. |
| Small | one seed row and one acceptance re-run — one run scale. |
| Testable | four scenarios; the seed test and the model check are named per scenario. |

### Definition of done

| Scenario (@verify) | Evidence | Result |
|---|---|---|
| Seed row registered (`T20-U6.1`) | `bash scripts/ci/tests/t20_model_source.sh`; `cargo-guard.py test -p conveyor-store --test seed_programme seed_programme_is_idempotent` (existing checks) | to record at delivery |
| Seed unchanged by T20's actions (`T20-U6.2`) | `cargo-guard.py test -p conveyor-store --test seed_programme the_frozen_seed_matches_the_live_rows_and_a_unit_never_rewrites_it` (existing test) | to record at delivery |
| T12 re-run names the accountable seat (`T20-U6.3`) | T12 re-run tests `architecture_and_benefits_acceptance` and `architecture_and_benefits_acceptance_one_human` both passed in CI run `50740124212` at `ae6c9ae6f5`; tranche-review copy `docs/evidence/t20/tranche-review/tranche-review-copy.md`, receipt `t12-rerun-receipt.json` (live `tranche-review` document `01a29783-8ccc-722c-acdf-0780c3a02efe`, published 2026-12-21T07:33:40Z; T12 re-run `architecture_and_benefits_acceptance` + `architecture_and_benefits_acceptance_one_human` both passed in CI run `50740124212` at `ae6c9ae6f5`; live half not exercised — owner ruling 2026-11-24; B7 remains unmeasured) | recorded |
| Model-source check (`T20-U6.4`) | `python3 scripts/model-artefacts.py --check --project t20` (existing check; `docs/architecture/t20/manifest.json` and the seven live approved rows exist); `bash scripts/ci/tests/t20_model_source.sh` | to record at delivery |

## U7 — The sole-holder rule and the accountable-seat read

**Plan part (§8).** The sole-holder seat rule; `benefits.accountable_seat` — the `A` over the benefit's governing subject, else the change-chain root checked and escalated for `approve`.

### User story

As the SRO, I want a tenant with exactly one active human member to wear two seats as `R` and `A` while one seat as both letters stays refused, and a benefit to resolve to its accountable seat through the RACI `A` or the change chain's `approve` class, so that solo tenants can operate without weakening dual control for everyone else.

### Acceptance criteria

```gherkin
Feature: The sole-holder rule and the accountable-seat read

  @verify=T20-U7.1
  Scenario: A sole holder may wear two seats as R and A
    Given a tenant with exactly one active human member M
    And two seats S1 and S2 both held by M
    When S1 is assigned R and S2 is assigned A on one subject
    Then the assignment succeeds in the sole-holder mode
    And the matrix shows R and A on two seats with one holder

  @verify=T20-U7.2
  Scenario: One seat as both letters stays refused
    Given a tenant with exactly one active human member
    When one seat is assigned both R and A
    Then the action is refused 422 dual_control_same_holder
    And no second row is written

  @verify=T20-U7.3
  Scenario: A benefit resolves through the RACI A
    Given a benefit whose governing subject has an A seat
    When benefits.accountable_seat resolves the benefit
    Then the A seat is returned

  @verify=T20-U7.4
  Scenario: A benefit with no RACI A resolves through the change chain
    Given a benefit with no RACI A on its governing subject
    And a change-chain root holding decision class approve
    When benefits.accountable_seat resolves the benefit
    Then the change-chain root is checked and escalated for approve
    And the seat holding it is returned

  @verify=T20-U7.5
  Scenario: A vacant seat in the resolution is refused
    Given the resolved seat is vacant, with no holder and no binding
    When benefits.accountable_seat is called
    Then the action is refused 409 position_vacant

  @verify=T20-U7.6
  Scenario: No authority in the chain is refused
    Given no seat holds the class and no live delegation exists
    When benefits.accountable_seat is called
    Then the action is refused 409 no_authority_in_chain
```

### Verify lines

| @verify | Verify (command or test shape) |
|---|---|
| T20-U7.1 | to create — raci test with the single-active-member fixture asserting the sole-holder mode succeeds |
| T20-U7.2 | to create — the same fixture, one seat both letters, asserting `422 dual_control_same_holder` |
| T20-U7.3 | to create — `benefits.accountable_seat` test resolving the RACI A |
| T20-U7.4 | to create — test with no A, a change-chain approve holder, asserting the escalated seat is returned |
| T20-U7.5 | to create — test asserting `409 position_vacant` on a vacant resolved seat |
| T20-U7.6 | to create — test asserting `409 no_authority_in_chain` |

### Definition of ready (INVEST)

| Criterion | This unit's evidence |
|---|---|
| Independent | blocked-by: U3 (the R/A rows) and U2 (the chain and escalation). After those it lands the sole-holder mode, the `benefits.accountable_seat` action and their tests only. |
| Negotiable | the outcome is fixed (the exception, the two refusal codes, the two resolution paths); what "active human member" means and where the mode lives are settled at delivery. |
| Valuable | the story lets a solo tenant operate while dual control is not weakened for the many — the plan's gate sentence (§1) and U7's acceptance (§8). |
| Estimable | baseline `main@831e63929`; files: the raci assignment action, the authority resolver and the `benefits.accountable_seat` action the plan's `adds_actions` names, with their tests. |
| Small | one mode and one read — one run scale. |
| Testable | six scenarios; the sole-holder exception and the one-seat refusal are separate scenarios. |

### Definition of done

| Scenario (@verify) | Evidence | Result |
|---|---|---|
| Sole holder wears two seats (`T20-U7.1`) | `cargo-guard.py test -p conveyor-actions --test raci a_one_human_tenant_completes_a_subject_with_two_seats` (existing test) | to record at delivery |
| One seat both letters refused (`T20-U7.2`) | `cargo-guard.py test -p conveyor-actions --test raci one_seat_is_never_both_letters_in_a_one_human_tenant`; `cargo-guard.py test -p conveyor-store --test raci_graph one_holder_cannot_be_both` (existing tests) | to record at delivery |
| Benefit resolves through RACI A (`T20-U7.3`) | `cargo-guard.py test -p conveyor-actions --test benefits_accountability the_raci_accountable_wins` (existing test) | to record at delivery |
| Benefit resolves through the change chain (`T20-U7.4`) | `cargo-guard.py test -p conveyor-actions --test benefits_accountability the_chain_escalates_to_the_lowest_ancestor_holding_approve` (existing test) | to record at delivery |
| Vacant seat refused (`T20-U7.5`) | `cargo-guard.py test -p conveyor-actions --test benefits_accountability a_resolved_vacant_accountable_seat_is_refused`; `cargo-guard.py test -p conveyor-actions --test benefits_accountability a_resolved_vacant_chain_seat_is_refused` (existing tests) | to record at delivery |
| No authority in chain refused (`T20-U7.6`) | `cargo-guard.py test -p conveyor-actions --test benefits_accountability an_empty_chain_names_the_class_and_its_root` (existing test) | to record at delivery |

## Pack-level DoD rule

The DoD is derived, never authored. A scenario is done only when the approved `card_done` gate's `meta.evidence[]` names its key and a run or a step of that card; when the evidence names a step, that step's `scenario_keys` carry the scenario. A card cannot enter a `done` list while any scenario is unverified (`422 work_package_evidence_unmet`). A waiver is an approval with a recorded reason, counted in the override metric, and never edits a scenario. The `@verify` ids above are the stable keys of this one file; renaming a scenario invalidates the evidence that named the old key, which is the intended behaviour. Every DoD row in this pack is a skeleton: the delivery session fills it from the live run, never from this draft.

## Links

- Slice plan: `docs/plans/T20-org-charts-and-chain-of-command.md` — §4–§7 (model, authority, actions, UI), §8 (units and their acceptance), §9 (acceptance gate per unit), §12 (model-source determination).
- Standard: `docs/SPEC_V2.md` §5.8 — story, Gherkin `@verify`, INVEST DoR, derived DoD.
- Artefact register: `docs/plans/T20/artifact-register.md` — T20-A13 (user stories), T20-A14 (acceptance criteria), T20-A15 (Definition of Ready), T20-A16 (Definition of Done), all satisfied by this file.
- Authority: the live issue bodies. This pack is the seed; the issue governs.
