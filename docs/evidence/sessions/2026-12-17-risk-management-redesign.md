# Risk management redesign — Claude session record (2026-12-17)

Issue #2965 · lane `issue/2965-risk-management` · studio slice `slice/risk-studio`

## Owner request

On 2026-12-17 the owner asked to redesign, enhance and extend risk management: the risk registry,
risk mitigation plan execution, mitigation work packages and a risk dashboard for the claude-fleet
agents/skills and the conveyor application, and to record the Claude sessions and publish them on
`docs/design/studio.html`.

## Fresh agents / slices used

Four independent slices worked the lane:

| Slice | Surface | Files changed |
|---|---|---|
| claude-fleet risk-management suite | `claude-fleet` worktree `risk-management`, branch `lane/risk-management` | five skills (`risk-management` + `references/method.md`, `risk-registry` + `references/register-fields.md`, `risk-mitigation`, `risk-work-packages`, `risk-dashboard` + `references/dashboard-metrics.md`), two agents (`agents/risk-manager.md`, `agents/risk-mitigation-lead.md`), `tests/test-risk-skills.sh` |
| conveyor backend `risks.dashboard` | `conveyor` worktree `issue-2965-backend` | `crates/actions/src/spine/mod.rs`, `crates/store/src/spine.rs`, `crates/actions/tests/risk_dashboard.rs`, `crates/actions/tests/parity_http_mcp.rs`, `crates/actions/tests/registry.rs`, `crates/api/src/lib.rs`, `docs/design/data/actions.json` |
| conveyor web `/risks` | `conveyor` worktree `issue-2965-web` | `apps/web/src/screens/risks.rs`, `apps/web/src/screens/mod.rs`, `apps/web/src/app.rs`, `apps/web/src/status.rs`, `apps/web/e2e/risks.spec.ts`, `docs/evidence/walk-exemptions.json` |
| conveyor design-pack studio (this slice) | `conveyor` worktree `issue-2965-studio` (`slice/risk-studio`) | `docs/design/v2.js`, `docs/design/studio.js`, `docs/design/STUDIO-SPEC.md`, `docs/design/README.md`, `scripts/build-coverage.py`, `docs/design/scripts/check-v2.cjs`, `docs/design/scripts/check-v2-portfolio.cjs`, `docs/design/scripts/check-v2-delivery.cjs`, `docs/design/scripts/check-v2-revisions.cjs`, `docs/design/scripts/check-console.cjs`, `docs/design/scripts/check-studio.cjs`, `docs/evidence/sessions/2026-12-17-risk-management-redesign.md` |

The slices landed on their branches and merged into lane `issue/2965-risk-management`: backend
`b6a823974d`, web `4be50984b9`, studio `228cab20f6`, plus the lane integration commit (walk
census `/risks` disposition, `risks.dashboard` exemption, game rows) and the clippy fix
`80f56bf76a`. The claude-fleet suite is committed and pushed on `lane/risk-management` (skills,
agents, test, and the band alignment to the served `risks.dashboard` bands).

## Design

- **5×5 scoring, computed from the register's own fields.** Probability maps `1..5` or the text
  vocabulary (`rare`, `unlikely`, `possible`, `likely`, `almost certain`, plus
  `very low`/`low`/`medium`/`high`/`very high` and common synonyms, case-insensitive); impact is
  `1..5`. `score = probability × impact`. Bands: `critical >= 20`, `high 12..19`,
  `medium 6..11`, `low <= 5`. Residual exposure is `probability_after × impact_after`; an unknown
  probability or missing impact is **unscored**, never an error and never a fabricated zero.
- **Source of truth.** `project_register_item` rows with `kind = 'risk'` and the existing MSP
  fields (`probability`, `impact`, `review_at`, `response`, `response_category`,
  `probability_after`, `impact_after`, `residual_note`, `action_owner_job_id`, `links`) remain the
  record. No schema change is added.
- **Mitigation work packages.** A risk's `links.cards` (string card ids or `{kind, id}` entries)
  is matched against `wbs_node` rows of `kind = 'work_package'` by `card_id` within the risk's
  project; the rollup carries `total`, `done` (`accepted`/done/complete/closed) and `active`
  (`in_progress`/`active`/started) counts.
- **`risks.dashboard` read model (backend slice).** A read-only action taking exactly one of
  `project_id` or `programme_id`, returning every risk in scope with inherent/residual scores and
  bands, overdue-review flag (live statuses `open|assessed|mitigating|accepted` with
  `review_at < today`), owner, mitigation fields, linked work-package rollup, totals, by-band
  counts, inherent and residual 5×5 heatmaps, top 10 risks and owner load.
- **Studio Risk page (this slice).** A public `risk` destination in `docs/design/v2.js`
  (`PUBLIC_PAGES`, public sidebar entry next to Delivery/Programme, `pages.risk`, `titles.risk`;
  also registered in `studio.js` `CONSOLE_PAGES`). It computes the same dashboard on the client
  from the published snapshot (`window.CONVEYOR_SNAPSHOT.msp.register_items` filtered to
  `kind === 'risk'` and `.msp.wbs_nodes`): totals (total/open/overdue reviews/accepted/mitigated/
  unscored), a 25-cell inherent 5×5 heatmap, a top-risks table (code, title, score, band, status,
  owner, review, overdue, mitigation work-package progress and residual score/band) with a
  mitigation-plan column (response category, response, action owner, residual note), and an
  optional project scope filter. With no published risk rows it renders the honest empty state
  "No risk rows are published in this snapshot." and no heatmap or fixture.

## Verification commands and results

### Studio slice — run locally (2026-12-17)

| Command | Result |
|---|---|
| `node --check docs/design/v2.js` | exit 0 |
| `node --check docs/design/studio.js` | exit 0 |
| `python3 -m py_compile scripts/build-coverage.py` | exit 0 |
| `node docs/design/scripts/check-v2.cjs` | exit 0 — 177 checks, including RISK.4 (Risk title, totals, 5×5 heatmap counts, top-risk row ordering, mitigation plan, work-package progress, unscored legacy text, project filter, empty state) |
| `node docs/design/scripts/check-coverage.cjs` | exit 0 — 71 projects, 32 screens (includes `risk`), 66 invoked actions resolve |
| `node docs/design/scripts/check-coverage.cjs --self-test` | exit 0 — 8/8 refusals |
| `node docs/design/scripts/check-vocabulary.cjs` | exit 0 |
| `node docs/design/scripts/check-vocabulary.cjs --self-test` | exit 0 |
| `node docs/design/scripts/check-studio.cjs` | exit 0 — 277 checks, including `risk` at 1440/1024/390 |
| `node docs/design/scripts/check-v2-portfolio.cjs` | exit 0 — 204 checks, including `risk` in the public destination set |
| `node docs/design/scripts/check-v2-delivery.cjs` | exit 0 — 292 checks, including the public Risk empty state |
| `python3 scripts/verify-claims.py --check` | exit 0 — 3408 observations; 1 source claim awaits intake (`screen:risk`, unproven until the signed-in probe records it) |
| `python3 docs/design/scripts/build-docs.py` | exit 0 — 2003 documents -> `docs/design/docs` (generated pack, not committed) |
| `python3 docs/design/scripts/build-docs.py --check` | exit 0 — 2003 sources, 0 failure(s); this session record is indexed under Evidence in `documents.json`/`documents.js` |

### Lane integration and claude-fleet

| Command / gate | Result |
|---|---|
| preflight.run `50013476578` at `80f56bf76a` | success — clippy/fmt compiled the Rust slices after the collapsible `str::replace` fix |
| `python3 scripts/check-registry-invariants.py --root . --check` | exit 0 — 1033 actions consistent |
| `python3 scripts/build-web-coverage.py --check` | exit 0 — 76 routes, 0 missing spec/NAV |
| `python3 scripts/build-walk-coverage.py --check --game` | exit 0 — 76 routes, 1033 actions, 0 gaps |
| `bash tests/test-risk-skills.sh` (claude-fleet) | exit 0 — 48 assertions passed; `test-doc-contract.sh`, `test-no-specra.sh`, `test-skill-selftests.sh` pass |
| full claude-fleet `tests/run-all.sh -v` | exit 0 — 95/95 test files ok, 1811 assertions passed, 0 failed (a first full run showed one transient file failure; the clean rerun is the recorded result) |
| `cargo test -p conveyor-actions --test risk_dashboard` (`RISK.1`, `RISK.2`) | pending — PR CI test shard (tests written; local compile is banned) |
| `npx playwright test apps/web/e2e/risks.spec.ts` (`RISK.3`) | pending — PR CI web shard (node_modules absent locally) |
| `node docs/design/scripts/check-v2-revisions.cjs`, `check-console.cjs` | pending — lists updated with `risk`; PR design-pack shard runs them |
| design-pack publish workflow | pending — after PR merge |

## Follow-ups

- Merge the backend (`risks.dashboard`, `b6a823974d`), web (`/risks`, `4be50984b9`), studio
  (this slice) and claude-fleet skill slices on the lane branch, then regenerate the committed
  `docs/design/data/actions.json` and coverage pins once the backend action dump lands.
- After deployment, record the `screen:risk` claim observation from the signed-in screen probe so
  the Risk screen's status moves from `unproven` (awaiting intake) to a proven live claim; the
  RISK.4 browser fixture already asserts the snapshot rendering.
- Run the remaining design-pack checks (`check-v2-revisions.cjs`, `check-console.cjs`) and the
  design-pack publish workflow on the PR head.
- The claude-fleet method reference was aligned to the served bands (`critical >= 20 /
  high 12–19 / medium 6–11 / low <= 5`, unscored for unknown probability/impact) and mitigation
  progress to linked WBS work-package `done/total`; both vocabularies now match.
