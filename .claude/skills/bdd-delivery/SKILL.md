---
name: bdd-delivery
description: Use when this repository's delivery-item standard must be applied — one BDD user story, Gherkin acceptance with a `@verify` per scenario, the six INVEST rows with issue-specific evidence, and a Definition of Done with one row per scenario. Load it before authoring, claiming or delivering a unit issue, and whenever a card's work-package spec is written or read.
allowed-actions:
  - cards.spec_get
  - cards.spec_put
  - cards.get
  - trace_links.create
  - trace_links.list
  - media.run_gherkin
---

# bdd-delivery — the delivery-item standard

The authority is `docs/SPEC_V2.md` §5.8 (D69). The conveyor's own instance of it is
`docs/plans/03-DELIVERY.md` § "Issue content contract" and `.github/ISSUE_TEMPLATE/unit.md`. From
2026-12-31 (ADR 0044, amended) one project = one PR into its tranche: the anchor issue (`work-package` +
`wp:<uuid>`) of each package and that PR carry the four artefacts, and the PR lists each package with its
scenarios; tasks (`task` + `wp:<uuid>`) are commits or nested issues,
and the legacy unit issue is the anchor/unit form for in-flight pre-2026-12-27 lanes. The same standard governs a `delivery` card
through its `work_package_spec`. The global `bdd-delivery` skill defaults the standard for any development
work; this file is the canonical overlay that binds it to the conveyor's gates.

## 1. The standard, and the four ways conveyor binds it

The standard itself is the global `bdd-delivery` skill: one `As a <role>, I want <capability>, so
that <value>` story per unit; Gherkin `Feature`/`Scenario`/`Given`/`When`/`Then`; the six INVEST
rows; a Definition of Done with one row per scenario. The authority is `docs/SPEC_V2.md` §5.8
(D69), instantiated here by `docs/plans/03-DELIVERY.md` § "Issue content contract" and
`.github/ISSUE_TEMPLATE/unit.md`. Read the global skill for the full form; this file is the overlay
that binds it to the conveyor's gates, and it differs in exactly four ways:

1. **One `Feature:` block per `### P` part**, not one for the whole body. Each part carries its own
   `Scenario:`s, then its `Verify:` lines — one per scenario, an exact command or `path::test`.
2. **The `@verify` id is a stable, space-free key** on the line above its `Scenario:`, and it must
   be unique across the repository's harnesses, not just inside the issue: a generic `P1.1` recurs
   and the PR contract's one-test-per-id binding cannot resolve it. Use a namespaced token that
   names the unit (`prwait.1`, `agentroute.2`).
3. **The INVEST rows carry the unit's own evidence**, not the template's restatement; the gate
   refuses a row that restates it.
4. **The DoD is derived, never authored**: one row per scenario key with command → result → sha at
   the PR head. A per-part table, a prose checklist or a green CI check is not the DoD.

```gherkin
@verify=bddshape.1
Scenario: a body without the story is not ready
  Given a unit body with no `## User story`
  When the claim gate reads it
  Then the claim is refused and the gap is named
```

Verify: `bash scripts/ci/tests/issue_dor.sh`

## 2. The gates in this repository

```bash
python3 scripts/ci/board.py --repo <owner/name> --contract N   # the full issue body, on edit
python3 scripts/ci/board.py --repo <owner/name> --dor N        # the claim gate
python3 scripts/ci/board.py --contract-body /tmp/body.md       # offline preview of the full contract
python3 scripts/ci/pr_contract.py --pr-body <file> --issue-body <file> \
  --issue-number N --issue-created YYYY-MM-DD                 # the PR gate (required `checks`)
python3 scripts/ci/scenario_attest.py --issue-body <issue> --pr-body <pr> \
  --head-sha <sha> --junit <xml> --run-exec                   # the scenario proof gate (`scenario-attest`)
```

The PR gate reads the same four artefacts in the PR's own forms — the heading may carry a
descriptive suffix and the Definition of Ready may be the template's table — and refuses a missing
issue `@verify` scenario, INVEST criterion or unfilled DoD evidence cell; a DoD row whose `Verify:`
differs from the command the issue declared is refused as `unit_scenario_rewritten`. Run it on the
body file before `gh pr create`; the required context runs it again. `scenario_attest.py` proves
every `@verify` id has an executed result at the PR head (the JUnit node, a declared harness/script,
or a produced record); an unfilled, skipped or absent node is refused as `unit_scenario_unverified`.

- Exit 0 is the gate; exit 1 names the missing section, INVEST criterion, story, part scenario,
  DoD row, `unit_scenario_rewritten` or `unit_scenario_unverified` gap.
- What it checks: the contract sections and Programme rows; the six INVEST criteria, refusing a
  row that restates the template; one `Verify:` per part; one `## User story` in `As a …, I want
  …, so that …` form; a `Scenario:` per part with a `@verify` tag on each scenario; and a DoD row
  for every `@verify` id.
- `--apply` writes `status:not-ready` and one comment naming the gaps; it is the workflow's act,
  not a session's.
- Forward-only: an issue created before the rule (2026-11-18 for Programme, 2026-11-28 for
  INVEST/DoD and the story) is exempt and gains the shape at its next claim; #930 is exempt
  until it closes.
- The gate is necessary, not sufficient: it checks presence and shape, so whether an INVEST row
  or a `Verify:` carries real evidence — and whether every command passes at the PR head — stays
  the author's and the reviewer's check.

## 3. Where the standard runs

| Where | What |
|---|---|
| The project PR (this repo's buildout, owner direction 2026-12-28) and its anchor/legacy unit issue | one `## User story`, a `Feature:`/`Scenario:` block per `### P` part with `@verify` and a `Verify:`, the six INVEST rows, a DoD row per scenario; the PR carries the same four artefacts and `Closes #<anchor>` + `Closes #<task>` |
| The application (D2, #935) | `work_package_spec` on the card; the feature parsed with the cucumber-rs `gherkin` crate into `{key, name, given[], when[], then[], verify}`; `cards.spec_get\|spec_put`; the run-start DoR refusal and the `card_done` scenario-evidence check |
| The browser | `media.run_gherkin` in `apps/media` — a restricted CDP executor for its documented step table, not a general parser and not a second standard (§10.5) |
| Any other stack | the project's runner (cucumber-js, pytest-bdd, …); never invent a second runner |

The refusal codes are `work_package_story_incomplete`, `work_package_scenarios_missing`,
`work_package_dor_unmet` and `work_package_evidence_unmet`.

## 4. Relations and the diagram/BDD procedure

Link a BDD card to the architecture record with `trace_links.create`: `card` → `model_element` /
`architecture_artifact` where a diagram or artefact implements or is accepted by the card; read
the chain with `trace_links.list`. The trace-end vocabulary is the store's `END_TYPES` (19 types:
`governed_asset`, `card`, `project`, `document`, `feature`, `architecture_artifact`,
`architecture_contract`, `run`, `step`, `artefact`, `evidence`, `model_element`, `benefit_profile`,
`programme`, `capability`, `value_stream`, `nonfunctional_requirement`, `strategy_set`, `campaign`):
there is **no** `work_package_spec`, scenario or `goal` END_TYPE — a goal is a `model_element` of
kind `goal`, and a card's work-package spec is read and written with `cards.spec_get` /
`cards.spec_put` (`cards.get` reads the card), not as a trace end.

The authoring procedure is `docs/plans/procedures/diagram-development-procedures.md` PR-DIAG-04:
lead seats are `enterprise_architect` for the service BDD and the unit/card's authoring role (for
example `solution_architect`) for a delivery-item BDD; the ordering rule is that an artefact or
diagram is reviewable only with its BDD acceptance scenarios authored, and BDD never replaces the
artefact's own gates.

## Handoffs

| When | Hand to |
|---|---|
| The diagram/BDD authoring procedure and lead seats | `docs/plans/procedures/diagram-development-procedures.md` PR-DIAG-01..04 — lead roles `enterprise_architect`, `strategic_architect`, `solution_architect`, `system_architect`, `programme_architect` |

## Completion checklist

- [ ] one user story, all three clauses non-blank;
- [ ] every `### P` part has ≥1 `Scenario:` with Given/When/Then, a `@verify=<id>` and a `Verify:` line;
- [ ] every `@verify` id is unique and maps to a DoD row and a PR evidence row;
- [ ] the six INVEST rows are present with this unit's evidence;
- [ ] the DoD table has one row per scenario key, with command → result → sha at the PR head;
- [ ] `board.py --dor` (and `--contract` after a body edit) exits 0;
- [ ] a green CI alone is not the DoD — say so rather than closing.
