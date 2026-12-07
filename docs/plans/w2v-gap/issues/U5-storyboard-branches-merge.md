# U5 — Storyboard branches and three-way merge

## Goal

A producer can fork a storyboard to a hidden child project, diff it against the root and a sibling, and merge it back into either, so that alternative narratives are explored and adopted without copy-pasting panels or rewriting the main cut.

## Plan / audit source

- Gap register `docs/plans/08-W2V-GAP-REGISTER.md` § U5 — **to create** (this artifact set), row sourced from `/tmp/w2v-gap-input.md` § "GAPS" item 7 and § "Unowned units" U5.
- Absorption context `docs/plans/05-W2V-ABSORPTION.md` — w2v storyboard snapshots/versions and branches + three-way merge (root/sibling).
- Issue #1804 — the storyboard panels/versions surface this unit extends.
- Unit contract `docs/plans/03-DELIVERY.md` § "Issue content contract".

## Programme

| Field | Value |
|---|---|
| Tranche | 15 |
| Brief | pending #1725 |
| ADM phase/plateau | — (no architecture change) |
| Benefits | enabling — no direct benefit; it closes the storyboard-branch gap (gap register U5) left by #1804's panels/versions |

## References

| Kind | Reference | Resolves at |
|---|---|---|
| Register | `docs/plans/08-W2V-GAP-REGISTER.md` § U5 | **to create** |
| Absorption | `docs/plans/05-W2V-ABSORPTION.md` § storyboard branches | lane/studio-tools@62dd11e2 |
| Plan | `crates/produce/blueprints/generic.json` — storyboard data shape | lane/studio-tools@62dd11e2 |
| Code | storyboard panels/versions actions — the surface #1804 introduces | #1804@494338f2 (to merge) |
| Code | `crates/actions/src/storyboard_branches.rs` — fork/diff/merge actions | **to create** |
| Migration | `migrations/` — new branch and merge-base tables | **to create** (next free number) |
| Data | `docs/design/data/actions.json` — regenerated for fork/diff/merge | regenerated at delivery |
| Spec | `served-spec.lock.json` — refreshed by `--print-openapi --check-lock` | regenerated at delivery |
| Test | `crates/actions/tests/storyboard_branches.rs::fork_is_hidden_and_independent` | **to create** |
| Test | `crates/actions/tests/storyboard_branches.rs::three_way_diff` | **to create** |
| Test | `crates/actions/tests/storyboard_branches.rs::merge_root_and_sibling` | **to create** |
| Issue | #1804 | open |
| Issue | #1725 | open |

## Baseline

- Code baseline: `origin/main@e76813ff05`, measured 2026-12-07; the lane-measured files are cited as `lane/studio-tools@62dd11e2915572eda48955234b52cdb76341f503`.
- Code: `lane/studio-tools@62dd11e2915572eda48955234b52cdb76341f503` (worktree `lane/studio-tools`) · measured 2026-12-07; #1804 measured at `issue/1804@494338f2`.
- Docs: `docs/plans/05-W2V-ABSORPTION.md` and `docs/plans/03-DELIVERY.md` read at the same worktree ref.
- Live measurements at the baseline: storyboard data exists in the produce blueprints; #1804 supplies panels and versions. No branch, fork, diff or merge action exists on either ref (`grep -rn "merge\|branch" crates/actions/src/*storyboard*` finds nothing; no branch table in `migrations/`).

## Current state (measured)

| Part | State | Evidence |
|---|---|---|
| P1 — fork to a hidden child project | ABSENT | #1804 panels/versions only; no parent-project or hidden-branch column in `migrations/`@494338f2 |
| P2 — three-way diff (base/root/sibling) | ABSENT | no diff action or merge-base table at either measured ref |
| P3 — merge to root and to a sibling | ABSENT | no merge action; #1804 stops at panels/versions |
| Panels, VO and content climb | PARTIAL | supplied by #1804 at `issue/1804@494338f2`; consumed unchanged, not rebuilt here |

## User story

As a producer exploring two edit directions, I want to fork a storyboard to a hidden branch, diff it against the root and a sibling, and merge it back, so that alternative narratives can be compared and adopted without copy-pasting panels or risking the main cut.

## Parts and acceptance criteria

### P1 — Fork to a hidden child project

Register § U5 · #1804 storyboard surface.

Requirement: forking copies the storyboard into a child project linked to its parent, absent from normal project listings, and independent of the root after the fork.

```gherkin
Feature: storyboard branches

  @verify=P1.1
  Scenario: a fork creates a hidden child project linked to its parent
    Given a root project with a storyboard
    When the producer forks the storyboard
    Then a child project is returned with parent and branch metadata
    And it is absent from the default project listing

  @verify=P1.2
  Scenario: editing the fork does not change the root
    Given a forked storyboard
    When a panel is rewritten on the fork
    Then the fork shows the new panel and the root still shows the original
```

Verify: `crates/actions/tests/storyboard_branches.rs::fork_is_hidden_and_independent` (to create at that path) — P1.1, P1.2

### P2 — Three-way diff against root and sibling

Register § U5 · w2v branch diff.

Requirement: diff a branch against its fork base, its root and a named sibling, reporting per-panel added, changed and removed entries.

```gherkin
Feature: three-way storyboard diff

  @verify=P2.1
  Scenario: the diff names added, changed and removed panels
    Given a root, a branch forked from it, and a sibling
    When the producer diffs the branch against the root
    Then the result lists each added, changed and removed panel with its scene

  @verify=P2.2
  Scenario: an unchanged branch reports a clean diff
    Given a branch that has no edits since the fork
    When the producer diffs it against its base
    Then the result is empty and marked clean
```

Verify: `crates/actions/tests/storyboard_branches.rs::three_way_diff` (to create at that path) — P2.1, P2.2

### P3 — Merge to root and to a sibling

Register § U5 · w2v merge root/sibling.

Requirement: merge a branch's changes into the root or a named sibling; a conflicting panel blocks the merge until resolved, and a merged branch records the merge commit.

```gherkin
Feature: merge a storyboard branch

  @verify=P3.1
  Scenario: a clean branch merges into the root
    Given a branch whose panels changed since the fork
    When the producer merges it into the root
    Then the root shows the branch's panels and the merge is recorded

  @verify=P3.2
  Scenario: a sibling merge applies only the branch delta
    Given a sibling with its own edits
    When the producer merges the branch into the sibling
    Then the sibling keeps its own edits and gains the branch's non-conflicting panels

  @verify=P3.3
  Scenario: a conflicting panel refuses the merge
    Given a root and a branch that edited the same panel differently
    When the producer merges the branch into the root
    Then the merge is refused and the conflicting panel is named
```

Verify: `crates/actions/tests/storyboard_branches.rs::merge_root_and_sibling` (to create at that path) — P3.1, P3.2
Verify: `crates/actions/tests/storyboard_branches.rs::merge_conflict` (to create at that path) — P3.3

## Dependencies

| Relation | Issue | Why (source) | State |
|---|---|---|---|
| related | #1804 | U5 extends the storyboard surface #1804 introduces; U5 is branches/merge only and never re-implements panels, VO or the content climb | open |
| related | #1725 | storyboard rendering shares the produce surface; no ordering | open |

Every `#N` above resolves; no `blocked-by`, so no `Blocker:` line. The branch model consumes #1804's panel and version identities unchanged; if #1804 has not merged at claim time, the claim waits rather than duplicating that surface.

## Definition of ready

- [x] **Independent** — new `crates/actions/src/storyboard_branches.rs`, one migration for branch/merge-base rows, one test file; it adds no `blocked-by` and touches no panel, VO or content-climb code.
- [x] **Negotiable** — the outcome (fork, diff, merge to root and sibling) is fixed; branch visibility mechanics, diff payload shape and conflict granularity are settled in the delivery PR.
- [x] **Valuable** — closes measured gap 7 and unowned unit U5; it turns snapshot comparison into adoptable branches.
- [x] **Estimable** — baseline `lane/studio-tools@62dd11e2` and `issue/1804@494338f2` measured 2026-12-07, four actions, one migration, one test file.
- [x] **Small** — one action module, one migration, one test file, one PR; panels/versions/VO are #1804's and out of scope.
- [x] **Testable** — seven scenarios `P1.1`–`P3.3`, each naming a test in `crates/actions/tests/storyboard_branches.rs`.

- [x] Baseline named and the register/absorption refs recorded.
- [x] Every path resolves at its ref or is marked `to create`; every `#N` resolves.
- [x] Dependencies complete, typed and cited; no `status:blocked`, so no `Blocker:` line.
- [x] One-PR scope, file-disjoint from #1804's modules; `actions.json` and `served-spec.lock.json` are regenerated.
- [x] Scope corrections applied — no old-system parity work, no ledger import.

## Definition of done

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| `@verify=P1.1` | to fill | `crates/actions/tests/storyboard_branches.rs::fork_is_hidden_and_independent` |
| `@verify=P1.2` | to fill | `crates/actions/tests/storyboard_branches.rs::fork_is_hidden_and_independent` |
| `@verify=P2.1` | to fill | `crates/actions/tests/storyboard_branches.rs::three_way_diff` |
| `@verify=P2.2` | to fill | `crates/actions/tests/storyboard_branches.rs::three_way_diff` |
| `@verify=P3.1` | to fill | `crates/actions/tests/storyboard_branches.rs::merge_root_and_sibling` |
| `@verify=P3.2` | to fill | `crates/actions/tests/storyboard_branches.rs::merge_root_and_sibling` |
| `@verify=P3.3` | to fill | `crates/actions/tests/storyboard_branches.rs::merge_conflict` |

- [ ] Every scenario passes at the PR head; the table has one row per scenario.
- [ ] Repo gate green at the exact head (`preflight.yml` compile/lint verdict; the PR's `ci-public` as the final gate).
- [ ] Tests added for all three parts; none skipped.
- [ ] Docs updated: register row U5, `docs/design/data/actions.json`.
- [ ] Migration and ledger handled; `--print-openapi --check-lock` refreshes `served-spec.lock.json`.
- [ ] Because this adds actions: `registry`, `parity_http_mcp`, `actions.json` and the design-pack index run locally before the PR.
- [ ] Live verification recorded where deployment is a prerequisite.
- [ ] One PR `Closes #N` MERGED; issue closed; branch deleted.

## Out of scope

- #1804's panels, scene assets, VO and content climb — U5 adds a board-level branch/merge layer on top of them (it consumes the panels and extends the update call with a branch scope, per P1); it does not rebuild that surface.
- Video editor internals and the multi-track timeline (**#1749**).
- Authenticated recording (**#1802**).
- Publishing or rendering a merged storyboard; U5 stops at the merge record.

## Deployment prerequisite

Yes for the live scenario only: forking and merging on a deployed tenant waits on the repository's deployment gate. Construction and all seven local scenarios do not.

## Open questions

| # | Question | Owner | Default |
|---|---|---|---|
| 1 | Is a branch a hidden project, a project-scoped branch row, or both? | delivery session | a hidden child project with a branch row linking parent and base |
| 2 | Is merge fast-forward only or a true three-way merge? | delivery session | true three-way with an explicit merge base and conflict listing |
| 3 | How many branches may a root carry at once? | delivery session | no cap in U5; a cap is a later policy if abuse is measured |

## Evidence at completion

| Scenario | Command / test | Result | SHA |
|---|---|---|---|
| `@verify=P1.1` | `crates/actions/tests/storyboard_branches.rs::fork_is_hidden_and_independent` | to fill | to fill |
| `@verify=P1.2` | `crates/actions/tests/storyboard_branches.rs::fork_is_hidden_and_independent` | to fill | to fill |
| `@verify=P2.1` | `crates/actions/tests/storyboard_branches.rs::three_way_diff` | to fill | to fill |
| `@verify=P2.2` | `crates/actions/tests/storyboard_branches.rs::three_way_diff` | to fill | to fill |
| `@verify=P3.1` | `crates/actions/tests/storyboard_branches.rs::merge_root_and_sibling` | to fill | to fill |
| `@verify=P3.2` | `crates/actions/tests/storyboard_branches.rs::merge_root_and_sibling` | to fill | to fill |
| `@verify=P3.3` | `crates/actions/tests/storyboard_branches.rs::merge_conflict` | to fill | to fill |
