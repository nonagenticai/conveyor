# The walk grounding corpus

One Gherkin scenario per route in the walk coverage record. The scenarios are written for
`media.run_gherkin`, the restricted browser executor (`apps/media/src/browser/gherkin.rs`), and
checked statically by `scripts/ci/walk-grounding-check.py` in the walk workflow's census job.

## The contract

Each `Scenario:` carries:

- exactly one `@route=<pattern>` tag, naming the route pattern from the coverage record
  (`docs/evidence/walk-census.json` or `walk-live:docs/evidence/walk-coverage.json`);
- exactly one navigation step, `I open "{{WALK_ORIGIN}}<path>"`, whose path has the pattern's
  shape — static segments equal, a `:param` segment matched by one non-empty segment;
- at least one positive assertion and one negative assertion from the executor's vocabulary:
  `I expect to see`, `I expect the title to be`, `I expect the page to have a ... element`, and
  `I expect no ...` / `I expect not to see`.

`{{WALK_ORIGIN}}` is not a URL. The execution unit substitutes the run's target origin before
posting the feature to `media.run_gherkin`; the committed corpus therefore never pins the
deployed, Keycloak-gated host.

`Background:`, `Scenario Outline:` and `Examples:` are refused by the executor, so every scenario
is flat. The checker refuses them too.

`.coding-bdd.json` in the repository root lists the executor's steps for the coding service's test
analysis, so it can tell a step that checks something from one that only acts. A step added to
`gherkin.rs` is added there too.

## The observable outcome

A static route asserts that its screen root rendered (`h1` present), that no problem panel is
shown (`I expect no ".problem" element`), and that the router did not fall through
(`I expect not to see "No walk destination for"`). This mirrors the deployed full-matrix spec
(`apps/walk/e2e/deployed/full-matrix.spec.ts`).

A detail (`:param`) route asserts `h1` + no router fall-through, and does not assert the absence
of `.problem`: a real row may legitimately render an empty or refused detail state, and the
sentence's job at this layer is to prove the route resolved to its detail view.

A page that mounts its `h1` before its data (#4582: `portfolio.js`, `meetings.js`, `execution.js`,
`plan.js`) proves nothing with that `h1` about the reads behind it. Its section carries
`data-reads="loading"` until the first reads have finished, successfully or not, and
`data-reads="settled"` afterwards (`apps/walk/src/destinations/reads.js`). Its scenario therefore
also has `I wait for "[data-reads=settled]" within 20000 ms` before the assertions: a refused read
fails on `.problem`, a read that does not finish in time fails on the wait.
`mount-first.test.js` checks that these scenarios keep that step.

## The detail fixtures

| Route | Path used here | Fixture |
|---|---|---|
| `/board/:board_id` | `/board/board-demo` | reserved — the execution unit seeds or resolves a real board |
| `/build/process-map/:map_id` | `/build/process-map/map-demo` | reserved |
| `/build/processes/:process_id` | `/build/processes/process-demo` | reserved |
| `/card/:card_id` | `/card/card-demo` | reserved |
| `/design/models/:model_id` | `/design/models/model-demo` | reserved |
| `/design/requirements/:id` | `/design/requirements/requirement-demo` | reserved |
| `/evals/:eval_id` | `/evals/0195f4d0-0000-7000-8000-000000000001` | real — `crates/store/src/seed.rs` `EVAL_ID` |
| `/evals/:eval_id/:tab` | `/evals/0195f4d0-0000-7000-8000-000000000001/cases` | real — the `cases` tab |
| `/evals/benchmarks/run/:run_id` | `/evals/benchmarks/run/0195f4c0-0000-7000-8000-000000000001` | real — `crates/store/src/seed.rs` benchmark run 1 |
| `/meetings/:id` | `/meetings/meeting-demo` | reserved |
| `/organisation/positions/:id` | `/organisation/positions/position-demo` | reserved |
| `/portfolio/:programme_id` | `/portfolio/programme-demo` | reserved |
| `/runs/:run_id` | `/runs/run-demo` | reserved |
| `/storyboards/:id` | `/storyboards/storyboard-demo` | reserved |
| `/studio/:tool` | `/studio/voice` | real pane — `apps/walk/src/destinations/studio.js` `PANES` |

A "reserved" id is a shape fixture: it grounds the route statically, and the execution unit must
seed or resolve a real row before the scenario can pass live.

## Checking

```
git fetch origin refs/heads/walk-live:refs/heads/walk-live
python3 -I scripts/ci/walk-grounding-check.py --routes --record walk-live:docs/evidence/walk-coverage.json
python3 -I scripts/ci/walk-grounding-check.py --routes --record docs/evidence/walk-census.json
bash scripts/ci/tests/walk_grounding.sh
```

The first run is the issue's acceptance command; the second is the branch census check that
catches a route added by the same PR.
