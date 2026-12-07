## Goal

After this lands, a reviewer can read a tenant-scoped needs-review queue, dismiss an item with a
recorded reason, and be reminded once after 24 hours, so review work stops depending on
out-of-band memory.

## Plan / audit source

- `docs/plans/08-W2V-GAP-REGISTER.md` (to create), row **U3 — review inbox**.
- Session input `/tmp/w2v-gap-input.md` (measured 2026-12-07), § "Unowned units this artifact set
  must specify", U3, and § "Conveyor coverage" gap 5.
- `docs/plans/05-W2V-ABSORPTION.md` — the absorption frame this unit sits in.

## Programme

| Field | Value |
|---|---|
| Tranche | 15 |
| Brief | pending #1725 |
| ADM phase/plateau | — (no ADM phase change; UI + action additions only) |
| Benefits | enabling — no direct benefit: review throughput feeds the quality and publish work measured at the T15 review |

## References

| Kind | Reference | Resolves at |
|---|---|---|
| Spec | `docs/plans/03-DELIVERY.md` § "Issue content contract" | lane/studio-tools@62dd11e2 |
| Plan | `docs/plans/08-W2V-GAP-REGISTER.md` row U3 | to create |
| Plan | `/tmp/w2v-gap-input.md` § U3 (session input, measured 2026-12-07) | measured |
| Code | `apps/web/src/status.rs` action-name list (no review-inbox action) | lane/studio-tools@62dd11e2 |
| Code | `apps/web/src/screens/studio/shell.rs` action panes (no review pane) | lane/studio-tools@62dd11e2 |
| Code | `apps/media/src/contract.rs` media action contract | lane/studio-tools@62dd11e2 |
| Registry | `actions.json`, `served-spec.lock.json`, `parity_http_mcp` and the design-pack index (the action-addition mirrors named by the DoD) | to edit |
| Issue | #1804 | open |
| Issue | #1725 | open |
| Test | `apps/media/src/review/inbox.rs::tests` | to create |
| Test | `apps/media/tests/review_inbox.rs` | to create |

## Baseline

- Code baseline: `origin/main@e76813ff05`, measured 2026-12-07; the lane-measured files are cited as `lane/studio-tools@62dd11e2915572eda48955234b52cdb76341f503`.
- Docs: `docs/plans/08-W2V-GAP-REGISTER.md` is to create; the session input `/tmp/w2v-gap-input.md`
  is not a tracked blob and is dated 2026-12-07.

## Current state (measured)

| Part | State | Evidence |
|---|---|---|
| P1 needs-review queue read | ABSENT | no review-inbox action in `apps/web/src/status.rs` and no review pane in `apps/web/src/screens/studio/shell.rs`; a grep of `apps/` finds no `review_inbox`/`review-inbox` action |
| P2 dismiss an item with a reason | ABSENT | same action surface; no review item state table or action |
| P3 24-hour reminder | ABSENT | no scheduler or job references review items; no reminder action or event |

## User story

As a tenant reviewer, I want a needs-review queue that I can read and dismiss and that reminds me after 24 hours, so that videos awaiting review are not lost between runs.

## Parts and acceptance criteria

### P1 — Read the needs-review queue

`08-W2V-GAP-REGISTER.md` U3 · input § U3.
Requirement: list the tenant's items awaiting review with the run/stage identity and age, scoped to
the caller's tenant.

```gherkin
Feature: Needs-review queue

  @verify=P1.1
  Scenario: The queue returns this tenant's items awaiting review
    Given a tenant with two runs marked needs-review and one run that is not
    When the reviewer reads the review queue
    Then the result lists exactly the two needs-review runs with their identity and age

  @verify=P1.2
  Scenario: Another tenant's items never appear
    Given two tenants each with a needs-review run
    When tenant A's reviewer reads the queue
    Then no item belonging to tenant B is returned
```

Verify: `apps/media/tests/review_inbox.rs::queue_lists_tenant_items` (to create) — P1.1
Verify: `apps/media/tests/review_inbox.rs::queue_is_tenant_scoped` (to create) — P1.2

### P2 — Dismiss an item with a recorded reason

`08-W2V-GAP-REGISTER.md` U3 · input § U3.
Requirement: dismissing removes the item from the queue and records actor, time and reason.

```gherkin
Feature: Dismiss a review item

  @verify=P2.1
  Scenario: Dismissal removes the item and records the actor
    Given a queued needs-review run
    When a reviewer dismisses it with a reason
    Then the item leaves the queue and the record names the actor, time and reason

  @verify=P2.2
  Scenario: An unknown or already-dismissed item is refused
    Given a review item that is unknown or already dismissed
    When a reviewer dismisses it
    Then the action returns a typed not-found or already-dismissed refusal
    And the queue is unchanged
```

Verify: `apps/media/tests/review_inbox.rs::dismiss_records_actor_and_reason` (to create) — P2.1
Verify: `apps/media/tests/review_inbox.rs::dismiss_unknown_item_refused` (to create) — P2.2

### P3 — 24-hour reminder

`08-W2V-GAP-REGISTER.md` U3 · input § U3.
Requirement: emit one reminder for an item that has been queued more than 24 hours, never for a
dismissed or younger item, and never twice.

```gherkin
Feature: Review reminder after 24 hours

  @verify=P3.1
  Scenario: An item older than 24 hours is reminded once
    Given a needs-review item queued more than 24 hours ago
    When the reminder pass runs
    Then one reminder is emitted naming the item
    And a second pass emits no duplicate reminder for the same item

  @verify=P3.2
  Scenario: Young and dismissed items are not reminded
    Given one item queued 23 hours ago and one item dismissed an hour after queueing
    When the reminder pass runs
    Then no reminder is emitted for either item
```

Verify: `apps/media/src/review/inbox.rs::tests::reminder_after_24h_once` (to create) — P3.1
Verify: `apps/media/src/review/inbox.rs::tests::no_reminder_young_or_dismissed` (to create) — P3.2

## Dependencies

| Relation | Issue | Why (source) | State |
|---|---|---|---|
| related | #1804 | supplies the storyboard/review surface the queue links to; no ordering — the queue reads run state only | open |
| related | #1725 | supplies the governing brief (`pending #1725`) and the produce.* surface; no file overlap | open |
| related | #1749 | the editor owns timeline editing; review of a run does not require it and no editor file is touched | open |

## Definition of ready

- [ ] **Independent** — lands in a new review module, a migration, the action contract and tests; the only cross-unit edges are `related` (#1804, #1725, #1749), so no file or ordering is shared.
- [ ] **Negotiable** — the outcome (tenant queue, dismiss with reason, one 24-hour reminder) is fixed; the reminder channel and the queue subject are settled at delivery.
- [ ] **Valuable** — removes gap U3 in the W2V gap register: conveyor has no review queue, so a needs-review video exists only in a session's memory.
- [ ] **Estimable** — baseline `lane/studio-tools@62dd11e2` (2026-12-07); files named: `apps/media/src/contract.rs`, `apps/web/src/status.rs`, `apps/web/src/screens/studio/shell.rs`, plus a review module, migration, scheduler and tests to create.
- [ ] **Small** — one review-inbox capability in three sequenced parts and six scenarios; one new action (`review.inbox`) plus a reminder pass.
- [ ] **Testable** — six scenarios `@verify=P1.1`–`P3.2`; each names a test at a `to create` path, and every part carries a `Verify:` line.
- [ ] Baseline named and the plan/audit source recorded (gap register to create; input dated).
- [ ] Every spec/plan/code/test reference resolves at its ref; every `#N` resolves open.
- [ ] Dependencies complete, typed and cited; no `Blocker:` line because nothing blocks start.
- [ ] One-PR scope; file-disjoint from the editor (#1749) and storyboard (#1804) units.
- [ ] Scope corrections applied (no old-system shutdown/parity, no 348-flow retirement, no old-ledger import, no 218-item parity).

## Definition of done

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| `@verify=P1.1` | to fill | `apps/media/tests/review_inbox.rs::queue_lists_tenant_items` |
| `@verify=P1.2` | to fill | `apps/media/tests/review_inbox.rs::queue_is_tenant_scoped` |
| `@verify=P2.1` | to fill | `apps/media/tests/review_inbox.rs::dismiss_records_actor_and_reason` |
| `@verify=P2.2` | to fill | `apps/media/tests/review_inbox.rs::dismiss_unknown_item_refused` |
| `@verify=P3.1` | to fill | `apps/media/src/review/inbox.rs::tests::reminder_after_24h_once` |
| `@verify=P3.2` | to fill | `apps/media/src/review/inbox.rs::tests::no_reminder_young_or_dismissed` |

- [ ] Every scenario passes at the PR head; this table carries one row per scenario.
- [ ] Repo gate green at the exact head (`preflight.yml` compile/lint; the PR's `ci-public` final).
- [ ] Tests added per part; none skipped; migration/ledger and `--check-lock` handled.
- [ ] Action addition mirrors updated and run locally: `actions.json`, `served-spec.lock.json`,
      `parity_http_mcp`, the design-pack index — named in the acceptance before the PR.
- [ ] Live queue read recorded after deployment; every CARRIED-BY part re-checked on merged main.
- [ ] One PR `Closes #N` merged; issue closed; branch deleted.

## Out of scope

- Timecoded annotations on run stages (a separate unit) and their open→applied/dismissed lifecycle.
- The storyboard branches/merge extension of #1804.
- The multi-track editor (#1749), authenticated browser recording (#1802) and produce.* estate
  internals (#1725).
- Old-system shutdown/parity, 348-flow retirement, old-ledger import, 218-item parity.

## Deployment prerequisite

Yes for the live queue read and dismissal (P1.1, P2.1 against the deployed service); the reminder
pass runs producer-side and is unit-testable. Construction is not blocked. Deployment evidence is
recorded at close.

## Open questions

| # | Question | Owner | Default |
|---|---|---|---|
| 1 | Reminder channel: in-app event, email, or both? | product | in-app event plus an audit row |
| 2 | Queue subject: whole runs or individual run stages? | delivery | whole runs awaiting review |
| 3 | Who may dismiss: any reviewer role, or the run owner only? | product | the tenant reviewer role, actor recorded |

## Evidence at completion

| Scenario | Command / test | Result | SHA |
|---|---|---|---|
| `@verify=P1.1` | `apps/media/tests/review_inbox.rs::queue_lists_tenant_items` | to fill | to fill |
| `@verify=P1.2` | `apps/media/tests/review_inbox.rs::queue_is_tenant_scoped` | to fill | to fill |
| `@verify=P2.1` | `apps/media/tests/review_inbox.rs::dismiss_records_actor_and_reason` | to fill | to fill |
| `@verify=P2.2` | `apps/media/tests/review_inbox.rs::dismiss_unknown_item_refused` | to fill | to fill |
| `@verify=P3.1` | `apps/media/src/review/inbox.rs::tests::reminder_after_24h_once` | to fill | to fill |
| `@verify=P3.2` | `apps/media/src/review/inbox.rs::tests::no_reminder_young_or_dismissed` | to fill | to fill |
