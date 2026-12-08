# U6 — Mobile app-review flow

## Goal

An app-review client can capture a mobile app screen, inspect and assess it with the existing analysis actions, and receive a report, so that mobile apps are reviewed through conveyor instead of being excluded from the review product.

## Plan / audit source

- Gap register `docs/plans/08-W2V-GAP-REGISTER.md` § U6 — **to create** (this artifact set), row sourced from `/tmp/w2v-gap-input.md` § "GAPS" item 8 and § "Unowned units" U6.
- Absorption context `docs/plans/05-W2V-ABSORPTION.md` — w2v `app_review` blueprint, `analyse.*` and the review report.
- Unit contract `docs/plans/03-DELIVERY.md` § "Issue content contract".

## Programme

| Field | Value |
|---|---|
| Tranche | 15 |
| Brief | pending #1725 |
| ADM phase/plateau | — (no architecture change) |
| Benefits | enabling — no direct benefit; it completes the partial app-review gap (gap register U6) on top of the site-review actions |

## References

| Kind | Reference | Resolves at |
|---|---|---|
| Register | `docs/plans/08-W2V-GAP-REGISTER.md` § U6 | **to create** |
| Absorption | `docs/plans/05-W2V-ABSORPTION.md` § app_review | lane/studio-tools@62dd11e2 |
| Code | `crates/actions/src/analysis/app.rs:AnalyseAppIn` — `analyse.app` input and scoring | lane/studio-tools@62dd11e2 |
| Code | `crates/actions/src/analysis/report.rs` — `analyse.report` | lane/studio-tools@62dd11e2 |
| Code | `crates/actions/src/media.rs` — upload and media surface the capture is posted to | lane/studio-tools@62dd11e2 |
| Code | `crates/produce/src/capture.rs` — public capture/recording; **not** the authenticated mobile path | lane/studio-tools@62dd11e2 |
| Code | `crates/actions/src/app_review.rs` — capture ingest, review run and report wiring | **to create** |
| Migration | `migrations/` — new `app_capture` and `app_review` rows | **to create** (next free number) |
| Data | `docs/design/data/actions.json` — regenerated for the capture/review actions | regenerated at delivery |
| Spec | `served-spec.lock.json` — refreshed by `--print-openapi --check-lock` | regenerated at delivery |
| Test | `crates/actions/tests/app_review.rs::capture_ingest` | **to create** |
| Test | `crates/actions/tests/app_review.rs::assess_from_capture` | **to create** |
| Test | `crates/actions/tests/app_review.rs::review_report` | **to create** |
| Issue | #1802 | open |
| Issue | #1725 | open |

## Baseline

- Code baseline: `origin/main@e76813ff05`, measured 2026-12-07; the lane-measured files are cited as `lane/studio-tools@62dd11e2915572eda48955234b52cdb76341f503`.
- Code: `lane/studio-tools@62dd11e2915572eda48955234b52cdb76341f503` (worktree `lane/studio-tools`) · measured 2026-12-07; #1725 measured at `issue/1725@b4243559`.
- Docs: `docs/plans/05-W2V-ABSORPTION.md` and `docs/plans/03-DELIVERY.md` read at the same worktree ref.
- Live measurements at the baseline: `analyse.app` exists with its input struct; `analyse.report` exists. No capture ingest, no app-review run and no mobile-specific action exists on either ref.

## Current state (measured)

| Part | State | Evidence |
|---|---|---|
| P1 — capture ingest for an app screen | ABSENT | `crates/actions/src/analysis/app.rs:AnalyseAppIn`@lane/studio-tools@62dd11e2 consumes a target description, not a captured screen; no `app_capture` table |
| P2 — inspect/assess reuse | PARTIAL | `analyse.app` and `analyse.report` exist at 62dd11e2; `analyse.inspect`/`analyse.assess` are on #1725@b4243559 — reused unchanged, not rebuilt |
| P3 — review report bound to a capture | ABSENT | no app-review run or report action at 62dd11e2 |
| Authenticated browser recording | ABSENT | owned by #1802; not the capture path this unit uses |

## User story

As an app-review client, I want to capture a mobile app screen, inspect and assess it with the same analysis the site review uses, and receive a report, so that mobile apps can be reviewed through conveyor without a separate product.

## Parts and acceptance criteria

### P1 — Capture ingest (client-supplied screen artifacts)

Register § U6 · w2v `app_review` capture.

Requirement: accept a client-supplied screenshot or screen recording through the existing upload/media surface, record it as an app capture, and refuse unsupported media types.

```gherkin
Feature: mobile app capture

  @verify=P1.1
  Scenario: a screenshot is ingested as an app capture
    Given an authenticated client with a PNG screenshot of an app screen
    When it uploads the screenshot as an app capture with the app identifier
    Then the capture is stored and returned with its id, media type and app identifier

  @verify=P1.2
  Scenario: an unsupported media type is refused
    Given a client uploading a file whose type is not image or video
    When it submits it as an app capture
    Then the request is refused with a validation error and no capture row is written

  @verify=P1.3
  Scenario: another tenant cannot read the capture
    Given an app capture owned by tenant A
    When a session authenticated for tenant B reads it by id
    Then the read is refused
```

Verify: `crates/actions/tests/app_review.rs::capture_ingest` (to create at that path) — P1.1, P1.2, P1.3

### P2 — Inspect and assess a capture

Register § U6 · reuses `analyse.app` / `analyse.inspect` / `analyse.assess` (#1725).

Requirement: run the existing inspection and assessment against an ingested capture and persist the scores and findings against that capture.

```gherkin
Feature: assess a captured app screen

  @verify=P2.1
  Scenario: an ingested capture is inspected and assessed
    Given an ingested app capture
    When the client starts an app review
    Then inspection and assessment run against the capture
    And the review records scores and a findings list tied to the capture id

  @verify=P2.2
  Scenario: a review without a capture is refused
    Given no capture for the app identifier
    When the client starts an app review
    Then the request is refused and names the missing capture
```

Verify: `crates/actions/tests/app_review.rs::assess_from_capture` (to create at that path) — P2.1, P2.2

### P3 — Review report

Register § U6 · w2v app-review report.

Requirement: render the app review as a report carrying the capture, scores and findings, readable only by its tenant.

```gherkin
Feature: app review report

  @verify=P3.1
  Scenario: a completed review renders a report
    Given a completed app review with scores and findings
    When the client requests the report
    Then the report contains the capture reference, the scores and each finding

  @verify=P3.2
  Scenario: an incomplete review renders no report
    Given an app review still running
    When the client requests the report
    Then the request is refused and names the incomplete review
```

Verify: `crates/actions/tests/app_review.rs::review_report` (to create at that path) — P3.1, P3.2

## Dependencies

| Relation | Issue | Why (source) | State |
|---|---|---|---|
| related | #1725 | `analyse.inspect` and `analyse.assess` originate there; U6 reuses them and does not re-implement analysis | open |
| related | #1802 | authenticated browser recording may reuse the same artifact transport; U6 does not depend on it and uses client-uploaded captures | open |

Every `#N` above resolves; no `blocked-by`, so no `Blocker:` line.

## Definition of ready

- [x] **Independent** — new `crates/actions/src/app_review.rs`, one migration and one test file; it calls the existing analysis actions without editing their modules and adds no `blocked-by`.
- [x] **Negotiable** — the outcome (capture → inspect/assess → report) is fixed; the upload envelope, capture metadata and report payload shape are settled in the delivery PR.
- [x] **Valuable** — closes measured gap 8 and unowned unit U6; mobile apps become a supported review target rather than an excluded one.
- [x] **Estimable** — baseline `lane/studio-tools@62dd11e2` and `issue/1725@b4243559` measured 2026-12-07, one action module, one migration, one test file, two reused action families.
- [x] **Small** — one capture-ingest path, one review action and one report action in one PR; the analysis actions themselves are #1725's.
- [x] **Testable** — seven scenarios `P1.1`–`P3.2`, each naming a test in `crates/actions/tests/app_review.rs`.

- [x] Baseline named and the register/absorption refs recorded.
- [x] Every path resolves at its ref or is marked `to create`; every `#N` resolves.
- [x] Dependencies complete, typed and cited; no `status:blocked`, so no `Blocker:` line.
- [x] One-PR scope, file-disjoint from #1725 and #1802; `actions.json` and `served-spec.lock.json` are regenerated.
- [x] Scope corrections applied — no old-system parity work, no ledger import.

## Definition of done

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| `@verify=P1.1` | to fill | `crates/actions/tests/app_review.rs::capture_ingest` |
| `@verify=P1.2` | to fill | `crates/actions/tests/app_review.rs::capture_ingest` |
| `@verify=P1.3` | to fill | `crates/actions/tests/app_review.rs::capture_ingest` |
| `@verify=P2.1` | to fill | `crates/actions/tests/app_review.rs::assess_from_capture` |
| `@verify=P2.2` | to fill | `crates/actions/tests/app_review.rs::assess_from_capture` |
| `@verify=P3.1` | to fill | `crates/actions/tests/app_review.rs::review_report` |
| `@verify=P3.2` | to fill | `crates/actions/tests/app_review.rs::review_report` |

- [ ] Every scenario passes at the PR head; the table has one row per scenario.
- [ ] Repo gate green at the exact head (`preflight.yml` compile/lint verdict; the PR's `ci-public` as the final gate).
- [ ] Tests added for all three parts; none skipped.
- [ ] Docs updated: register row U6, `docs/design/data/actions.json`.
- [ ] Migration and ledger handled; `--print-openapi --check-lock` refreshes `served-spec.lock.json`.
- [ ] Because this adds actions: `registry`, `parity_http_mcp`, `actions.json` and the design-pack index run locally before the PR.
- [ ] Live verification recorded where deployment is a prerequisite.
- [ ] One PR `Closes #N` MERGED; issue closed; branch deleted.

## Out of scope

- A mobile SDK, a device-side framework or any in-app capture agent. **Capture source decision:** the client supplies a screenshot or screen recording to the existing upload/media surface; conveyor adds no mobile framework and no device instrumentation.
- Authenticated browser recording (**#1802**): U6 does not drive a browser or a device.
- Re-implementing `analyse.inspect` or `analyse.assess` (#1725), or the site-review report.
- The video editor (#1749) and storyboard branches (U5).

## Deployment prerequisite

Yes for the live scenario only: capturing and reporting on a deployed tenant waits on the repository's deployment gate. Construction and all seven local scenarios do not.

## Open questions

| # | Question | Owner | Default |
|---|---|---|---|
| 1 | Which platforms are in scope — iOS only, Android only, or both? | delivery session | both; the capture is media, not platform SDK |
| 2 | Is a capture one screenshot or a multi-screen sequence? | delivery session | one artifact per capture; a sequence is several captures under one app-review run |
| 3 | Does the report need a PDF rendering as well as the JSON/text report? | delivery session | the `analyse.report` rendering first; PDF only if the existing report action already emits it |

## Evidence at completion

| Scenario | Command / test | Result | SHA |
|---|---|---|---|
| `@verify=P1.1` | `crates/actions/tests/app_review.rs::capture_ingest` | to fill | to fill |
| `@verify=P1.2` | `crates/actions/tests/app_review.rs::capture_ingest` | to fill | to fill |
| `@verify=P1.3` | `crates/actions/tests/app_review.rs::capture_ingest` | to fill | to fill |
| `@verify=P2.1` | `crates/actions/tests/app_review.rs::assess_from_capture` | to fill | to fill |
| `@verify=P2.2` | `crates/actions/tests/app_review.rs::assess_from_capture` | to fill | to fill |
| `@verify=P3.1` | `crates/actions/tests/app_review.rs::review_report` | to fill | to fill |
| `@verify=P3.2` | `crates/actions/tests/app_review.rs::review_report` | to fill | to fill |
