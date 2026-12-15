# Wave 7 — the plan and portfolio floors act on their records — unit #2395 evidence

Head of record: `issue/2395-wave7-actions@c475fc32b2`. Baseline `origin/main@a3f14b9403`
(merge-base). Scenario ids `W7.1`–`W7.5` in the unit issue. Parity:
`apps/walk/src/destinations/{portfolio,plan,decisions,v1/cockpit}.js`.

## The gap, measured

The portfolio, plan, board list and card routes carried no action surface: a portfolio or
programme could not be created or edited, a project could not take a baseline, register or WBS
item, and a card's runs and approvals could only be operated from the console. The board lane
surface (`/board/:board_id`, 15 row actions with pickers and nested lists) stays deferred as
filed.

## The change

- **`data/screens.json`** — `/` and `/portfolio`: `programmes.create`, `portfolios.create` and
  the `programmes.update` row action on `programmes.list` (If-Match from the row's `version`;
  prefills `name`/`status`). `/boards`: `projects.create`. `/plan`: the projects read opens
  `/projects/:project_id` by `row_route`; that route carries `changes.request`, `wbs.create`,
  `registers.create` and `baselines.take`, prefilled with `$project_id`. `/card/:card_id`:
  `cards.update` (If-Match `card.version`, `id`/`name` from the card read), `cards.release`,
  `cards.claim` (If-Match `card.version`), `runs.create`; row actions `runs.start` on
  `runs.list` and `approvals.decide` on `approvals.list` (field `id` → key `approval_id`).
  The card read's columns address `card.*` (the literal GET answers `CardView{card,…}`), with
  `status` corrected to the real `Lane` field `list_id`.
- **`destinations/screens.rs` `row_value`** — an `if_match_key` resolves dotted keys
  (`card.version`) the way a column key does; used by `resolve_if_match` and `row_action_open`.
- **`destinations/state.rs` `action_submit`** — only a destructive action's `approval_id` is the
  gate field: stripped from the input and sent top-level. A non-destructive action's
  `approval_id` is an input field of its own (`approvals.decide` names the approval it decides).
- **`tests/wave7_catalog.rs`** — two tests pinning the surfaces (W7.1).
- **`e2e/wave7.spec.ts`** — W7.2–W7.5; the interaction regex includes `wave7`.

## Verification

Head measured: `c475fc32b2`. Run
[49389451186](https://github.com/nonagenticai/conveyor/actions/runs/49389451186)
(`bevy.yml`, `e2e_profile=full`, `e2e_project=interaction`, `e2e_grep=@verify=W7`):
**native success (71 s) · wasm success (6.6 m) · e2e success — 4 passed (14.6 m).**

| Scenario | Result |
|---|---|
| W7.1 | PASS — `wave7_catalog::the_wave7_portfolio_and_plan_surfaces_parse_in_order` and `the_wave7_card_surface_parses`; coverage `routes 71 · actions 932 · gaps 0` |
| W7.2 | PASS 6.5 m — Decide on the approval row sends `input.approval_id "apr-1"` plus the typed `decision "approve"`, no top-level `approval_id`, no If-Match |
| W7.3 | PASS 2.4 m — exactly the three granted project actions draw; `wbs.create` draws nothing and nothing is issued against it |
| W7.4 | PASS 49.0 s — signed out, `/portfolio` draws the demo label, no action control, zero `/api` |
| W7.5 | PASS 4.9 m — Edit on the card sends `If-Match: 7` with `input.id "c-1"` and `input.name "Fix"` prefilled from `CardView.card` |

## The deep audits refused twice (recorded, not hidden)

1. `ab897e3105` — `GET /api/cards/{id}` answers `CardView { card, … }`, so the card prefills and
   If-Match never resolved; `action_submit` stripped an input field named `approval_id` for every
   action, breaking `approvals.decide`; `programmes.update` prefilled nullable `owner_user_id`
   (null stringified to `"null"`). Fixed at `9ced242f38`, which added W7.5 and dotted
   `if_match_key` resolution.
2. `9ced242f38` — `CardOut` has `list_id`, not `status`; the catalog column and the e2e mock both
   named a field the view lacks. Fixed at `c475fc32b2` (column `Lane ← card.list_id`).

The issue's W7.1–W7.3 scenarios were corrected to the grounded contract (the draft's `/plan`
actions live on `/projects/:project_id`; `approvals.decide` is a plain write, not an approval
gate; `/boards` declares `projects.create`); W7.5 was added from finding 1.

## Not this unit

- `/board/:board_id` (nested lanes, picker inputs, session-state unarchive) — deferred as filed.
- `prefill_from_row` still stringifies a null row value as `"null"` for any action that asks for
  a nullable field — recorded for a follow-up; this unit prefills only non-null fields.
- `/projects/:project_id`'s pre-existing column keys (`name`, `status`, `meta.phase`) address the
  `ProjectView` root and render em-dashes on real data; the actions do not depend on them.
