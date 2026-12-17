# Governance & compliance — Claude session record (2026-12-17)

Issue #2983 · lane `issue/2983-governance-compliance` (stacked on `issue/2965-risk-management`) · slice B4 (studio page, adm live wiring, session record)

## Owner request

On 2026-12-17 the owner asked for governance and compliance management implementation across
claude-fleet and conveyor: governance operating model skills and compliance skills/agents in
claude-fleet; in conveyor the compliance domain (obligations, controls, assessments, findings and
CAPA, exceptions), completed governance lifecycles (waivers, bodies, policy review dates), served
governance/compliance dashboards, a `/governance` web screen, a published studio Governance page,
walk parity and the Claude session record.

## Fresh agents / slices used

Two lanes were worked by independent fresh slices:

| Lane | Slice / surface | Files changed |
|---|---|---|
| claude-fleet `lane/governance-compliance` | A1 skills | seven skills: `skills/governance-management` (+ `references/method.md`), `skills/governance-policies`, `skills/compliance-obligations-controls`, `skills/compliance-assessment`, `skills/compliance-findings-capa`, `skills/compliance-exceptions-waivers`, `skills/compliance-dashboard` (+ `references/dashboard-metrics.md`) |
| claude-fleet `lane/governance-compliance` | A2 agents + test | `agents/governance-manager.md`, `agents/compliance-officer.md`, `tests/test-governance-skills.sh` |
| conveyor `issue/2983-governance-compliance` | B1 compliance domain + validator fixes | `migrations/0215_governance_compliance.sql`, `crates/store/src/compliance.rs`, `crates/store/src/raci.rs`, `crates/store/src/lib.rs`, `crates/store/src/migrate.rs`, `crates/store/src/architecture.rs`, `crates/actions/src/compliance.rs`, `crates/actions/src/architecture.rs`, `crates/actions/src/control/policies.rs`, `crates/actions/src/lib.rs`, `crates/actions/tests/compliance_*.rs`, `crates/actions/tests/governance_*.rs`, `crates/actions/tests/parity_http_mcp.rs`, `crates/actions/tests/registry.rs`, `crates/api/src/lib.rs`, `docs/design/data/actions.json` |
| conveyor `issue/2983-governance-compliance` | B2 dashboards + snapshot | `crates/store/src/snapshot.rs`, `crates/pack/src/snapshot.rs`, `crates/store/tests/snapshot_compliance.rs`, `apps/server/src/publish.rs`, `docs/design/scripts/check-data.cjs` |
| conveyor `issue/2983-governance-compliance` | B3 web `/governance` | `apps/web/src/screens/governance.rs` (and `screens/mod.rs`), `apps/web/src/app.rs`, `apps/web/src/status.rs`, `apps/web/e2e/governance.spec.ts` |
| conveyor `issue/2983-governance-compliance` | B4 studio page, adm wiring, session record (this slice) | `docs/design/v2.js`, `docs/design/studio.js`, `scripts/build-coverage.py`, `docs/design/scripts/check-v2.cjs`, `docs/design/scripts/check-v2-portfolio.cjs`, `docs/design/scripts/check-v2-delivery.cjs`, `docs/design/scripts/check-v2-revisions.cjs`, `docs/design/scripts/check-studio.cjs`, `docs/design/scripts/check-console.cjs`, `docs/design/STUDIO-SPEC.md`, `docs/design/README.md`, `docs/evidence/sessions/2026-12-17-governance-compliance.md` |
| conveyor `issue/2983-governance-compliance` | B5 walk parity + integration | `apps/walk` route/destination/feature (`@route=/governance`), `apps/walk/e2e`, `scripts/build-walk-coverage.py`, `docs/evidence/walk-census.json`, `docs/evidence/walk-exemptions.json`, `crates/walk-game/data/{destinations,screens}.json` |

Fresh validators (`validator-deep` / `validator-fast`) were dispatched against the completed slices
before push; their findings and the final lane gate are recorded in the lane handoff and the
consolidated wave-2 PR (this lane opens no separate PR; the coordinator `batch-prs-merge-train`
consolidates it).

## Design

- **One public `governance` page, published snapshot only.** `docs/design/v2.js` registers
  `governance` in `PUBLIC_PAGES`, both sidebars, `pages`, and `titles` (`Governance & compliance`).
  The page reads only `window.CONVEYOR_SNAPSHOT` and computes the governance/compliance posture on
  the client, mirroring `governance.dashboard` and `compliance.dashboard`:
  - governance: boards (`architecture.board`) with incomplete rows, board decisions
    (`architecture.board_decisions`, derived from board-gated `work.approvals` when an older
    snapshot omits it), approvals by gate and pending approvals from `work.approvals`,
    policy review dates when policy rows are published (`compliance.policies` or
    `architecture.policies`), architecture compliance reviews and waivers with status computed from
    the reassessment date, compliance exceptions with status computed from the approval and expiry
    date, and the commitments calendar;
  - compliance: obligations and coverage against mapped active controls, controls and coverage
    (owner, test frequency, evidence, mapped obligation), assessments in progress/overdue/without
    tests, control tests by the exact six-value vocabulary (`pass`, `fail`, `partial`,
    `not_tested`, `not_applicable`, `unmeasured`), findings by severity/status/age and overdue, CAPA
    actions live/overdue/unlinked;
  - calendar: obligation reviews, risk reviews (`msp.register_items` kind `risk`), waiver
    reassessments, exception expiry, finding due dates, CAPA due dates and tranche reviews, each
    labelled overdue / due soon (today..+30 days inclusive) / upcoming.
- **Honesty.** A missing snapshot section is reported as not published and named under
  "Unmeasured in this snapshot"; a zero denominator renders `unmeasured`, never 100% or 0; an
  empty/absent snapshot renders the single honest empty state "No governance or compliance rows are
  published in this snapshot." Session-record links come from the document index entries under
  `docs/evidence/sessions/`. No fixture renders on the public path.
- **`adm` live/snapshot wiring, no second fixture.** The Architecture capability
  `Board & compliance` tab now renders `architecture.compliance_reviews` and `architecture.waivers`
  on the snapshot path and `architecture.reviews_list` / `architecture.waivers_list` on the live
  path (both read in the existing `consoleLoadAdm` batch, errors reported per panel). The study
  fixture stays behind `?design=1`; no second fixture was added.
- **Coverage.** `scripts/build-coverage.py` `SCREEN_OVERRIDES["governance"]` declares the screen
  live from `docs/design/v2.js`; the measure is honest (`screen:governance` has no live probe yet,
  so the generated coverage record marks it `unproven` with the gap "not proven live: no probe
  recorded"). `studio.js` `CONSOLE_PAGES` includes `governance`.
- **Framework-neutral.** No certification verdict is asserted: obligations cite framework, clause
  and source reference, and the dashboard reports measured posture only.

## Validator-driven fixes (B1/B2)

After the first validator read, the B1/B2 backend was corrected as follows:

- **Board commissioning gate (`governance.bodies_update`):** `update_body_tx` refuses
  `draft → active` (`body_activation_requires_board_decision`) and refuses charter/members/
  decision-limits edits on an active body (`active_body_edit_refused`); only the body's own
  approved board decision (`architecture.board_decide`) convenes it.
- **Waiver lifecycle:** `architecture.waivers_close` and `reviews_waive` no longer treat the
  contract requester as incompatible with the accepted waiver owner; the closer/renewer must be
  the accepted owner (`waiver_owner_required`), and the close distinctness rule is against the
  review's reviewer (`waiver_closer_not_distinct`), enforced in the store transaction too.
- **Exception status and renewal:** a rejected or voided approval computes to the terminal
  `rejected` status (never `open`, not on the commitments calendar); low/medium renewal opens a
  fresh policy-driven `compliance_exception` approval and stays `open` until decided (requester
  self-approval refused; renewal limited to accepting owner/requester,
  `exception_renewal_not_authorized`); high/critical request and renewal require an approved
  board/gate decision (`architecture_board | design_board | board`, and a fresh one on renewal).
- **`compliance_exception` policy gate:** `approval_policies.set/get` now accept the
  `compliance_exception` gate name so its quorum and approver kind are tenant policy; policy
  quorum drives the opened approval.
- **CAPA verification:** transitioning to `verified` requires evidence and a verifier distinct
  from both the CAPA owner and the finding owner (`capa_verification_evidence_required`,
  `capa_verifier_not_distinct`).
- **Project-scoped dashboards and approvals:** governance bodies and policies (no scope column)
  are omitted from scoped views and reported under `unmeasured`; RACI assignments, board
  decisions, approval counts/pending gates and RACI scope to the requested project/programme;
  exception approvals carry the exception's `project_id` so project views never include another
  project's or tenant-wide rows.
- **Migration collision:** the migration is `0215_governance_compliance.sql` (renumbered from 0203 over
  the 2026-12-17 wave-2 merge), with the ledger in `crates/store/src/migrate.rs`
  updated.

## Verification commands and results

### Run locally in this slice (2026-12-17)

| Command | Result |
|---|---|
| `node --check docs/design/v2.js` (and `studio.js`, modified check scripts) | exit 0 |
| `python3 -m py_compile scripts/build-coverage.py` | exit 0 |
| `python3 scripts/build-coverage.py` / `--check` | exit 0 — 73 projects, 33 screens (includes `governance`: `unproven`, gap "not proven live: no probe recorded"), 66 invoked actions resolve; generated files current |
| `node docs/design/scripts/check-coverage.cjs` / `--self-test` | exit 0 — 73 projects, 33 screens, 66 invoked actions resolve; 8/8 refusals |
| `node docs/design/scripts/check-vocabulary.cjs` | exit 0 — no unit or project render maps a closed state to Closed |
| `python3 scripts/check-registry-invariants.py --root . --check` | exit 0 — 1068 actions consistent |
| `bash scripts/ci/fetch-design-pack.sh` | exit 0 — materialised pack data from local `design-pack-live` `6477f38eb391` for the browser checks (no generated data committed) |
| `node docs/design/scripts/check-v2.cjs` | exit 0 — 196 checks, including GOV.3 (rows rendered, project filter, session-record link, honest empty state) and the public empty state without a snapshot |
| `node docs/design/scripts/check-v2-portfolio.cjs` | exit 0 — 216 checks, including `governance` at 1440/1024/390 and the live-snapshot feedback panel |
| `node docs/design/scripts/check-v2-delivery.cjs` | exit 0 — 297 checks, including the honest empty state and no-fiction checks on `governance` |
| `node docs/design/scripts/check-v2-revisions.cjs` | exit 0 — 318 checks, including `governance` as a live-wired destination with no fixture boundary |
| `node docs/design/scripts/check-studio.cjs` | exit 0 — 283 checks, including `governance` at 1440/1024/390 |
| `node docs/design/scripts/check-console.cjs` | exit 0 — 4 servers, 412 and 401 paths rendered, 0 unhandled page errors; includes the `adm` Board & compliance tab rendering snapshot/live compliance reviews and waivers and `governance` as a live-wired destination |
| `python3 docs/design/scripts/build-docs.py --check` | exit 0 after rebuilding the documents index and rendering the session-record page; verified with this session record added to the git index |
| `python3 scripts/check-migration-ledger.py --check` | exit 0 — 199 migrations match the ledger; the five blog evidence tables are named in the runtime grants |
| `python3 scripts/build-walk-coverage.py --check --game` (GOV.5) | exit 0 — routes 77 (absent 0, registered 77, verified 0); actions 1068 (absent 0, reachable 0, schema-rendered 1068); gaps 0 |
| `python3 scripts/check-registry-invariants.py --root . --check` (after B1/B2 validator fixes) | exit 0 — 1068 actions consistent across EXPECTED, the api count, the parity samples and the actions dump |
| `python3 scripts/build-web-coverage.py --check` | exit 0 — 1068 actions (287 control, 169 gate, 611 palette, 1 machine-only); 77 routes (0 without a spec, 0 missing NAV); 59 kinds |
| `python3 scripts/build-coverage.py --check` | exit 0 — `docs/design/data/coverage.json` and `coverage.js` are current |
| `cargo fmt --all -- --check` and `rustfmt --edition 2024 --check` on the edited Rust files | exit 0 (formatting is non-compiling) |

### Pending CI / not runnable locally

| Command / gate | State |
|---|---|
| `cargo test -p conveyor-actions --test compliance_register` (COMP.1), `compliance_assessment` (COMP.2), `compliance_findings` (COMP.3), `compliance_exceptions` (COMP.4), `compliance_dashboard` (COMP.5), `governance_waiver` (GOV.1), `governance_dashboard` (GOV.2) | pending — consolidated wave-2 PR CI Rust test shard (local compile is banned); B1/B2 tests updated for the validator fixes but not compiled/run locally |
| full `python3 docs/design/scripts/build-docs.py` render of all sources | not completed locally (the 158 MB `docs/evidence/reauthor` Markdown makes the pandoc render long); the materialised pack was fetched for the browser checks, the new session-record page and the full documents index were rebuilt locally, and `build-docs.py --check` passed. The consolidated wave-2 PR design-pack shard runs the full build. |
| `npx playwright test apps/web/e2e/governance.spec.ts` (GOV.4) | pending — consolidated wave-2 PR CI web shard (not run locally in this fix pass) |
| apps/walk Playwright e2e `apps/walk/e2e/procedures-governance/governance.spec.ts` (GOV.5) | pending — consolidated wave-2 PR CI walk shard (not run locally in this fix pass) |
| claude-fleet `bash tests/test-governance-skills.sh` / `bash tests/run-all.sh -v` / `./install.sh --dry-run` | pending — recorded by the claude-fleet lane |
| design-pack publish workflow (`design-pack-publish.yml`) | pending — runs after the consolidated wave-2 PR merge |

## Follow-ups

- **claude-fleet:** after the fleet lane merges, run `./install.sh` on fast-forwarded `main` and
  verify the governance/compliance skills appear and `register.py --check` is clean.
- **Studio publication:** only after the consolidated wave-2 PR merges, `design-pack-publish.yml`
  (path trigger `docs/design/**`, `docs/evidence/**`) publishes the updated pack and this session
  record to `studio.html` / design-pack-live.
- **Claim probe:** record the `screen:governance` observation from the signed-in screen probe so
  the generated coverage row moves from `unproven` (no probe recorded) to a proven live claim.
- **Policy rows in snapshot:** the current snapshot exports no `approval_policy` /
  `decision_policy` / `meeting_type` rows; the Governance page surfaces policy review posture when
  `compliance.policies` (or `architecture.policies`) is published and otherwise reports it as
  unmeasured. A later snapshot extension can populate that section without changing the page.
