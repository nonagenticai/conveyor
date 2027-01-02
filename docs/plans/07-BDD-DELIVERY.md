# BDD delivery at the work package — the standard, the app, the public record and the skills

**Status:** delivered. D0–D4 (#933–#937), F6 (#1047), F7 (#1073), phase 2's units A–E
(#1096→#1100, #1097→#1124, #1098→#1131, #1099→#1134, nonagentic_homepage#156→#157) and phase 3's
units U1–U6 (#1127→#1128, #1098→#1131, #1099→#1134, #1129→#1146, #1160→#1161, #1191→#1202) are
merged, and the deployed record was measured on 2026-12-03 (see Phase 3's acceptance). The
studio's last review-surface gap, the terminal close (#1391→#1397), is delivered beside them. The
owner's 2026-11-30 review found F8–F13 unbuilt; phase 2 closed them. The owner's 2026-12-01 review
then found one residual defect — the work-package page borrowing a same-rule register package of
another subject — carried by #1160 and fixed by #1161.
**Programme project:** `SPEC-V2` (the V2 operating model). This is a cross-cutting plan, not a §12
slice.

## Why

The owner directed on 2026-11-28 that BDD user stories, Gherkin acceptance criteria, an INVEST
Definition of Ready and an acceptance-criteria-based Definition of Done are the standard at the
work package and lower levels, in the conveyor's own development process, in the conveyor
application, in the skills every Claude session loads, and on the public progress record.

PR #923 (issue #920) and PR #929 (issue #928) delivered the first half: the v4 standards
catalogue, the INVEST/DoD issue contract and the evidence ratchet. This plan covers what that lane
did not do or did incorrectly. It does not redo the catalogue, the ratchet or the 222-document
backfill.

## What landed

- `seed/output-standard.json` v4 / 79 categories; the four Delivery categories
  (`user-stories`, `acceptance-criteria`, `definition-of-ready`, `definition-of-done`) are
  `mandatory: true`, with real templates. The `definition-of-done` skeleton already says **one row
  per scenario in the issue**.
- `scripts/generate-standards.py` resolves the class set; scope through tranche 8; honest
  absent/partial; the register carries scope. `docs/design/data/standards.*` and the pages were
  regenerated.
- `docs/plans/03-DELIVERY.md`, `.github/ISSUE_TEMPLATE/unit.md|yml` and `scripts/ci/board.py`
  require the six INVEST names and a DoD table. `board.py` is the claim gate.
- #929 added the required/optional scorecard (`check-evidence-ratchet.py`), the required
  `checks` job and the registry trigger change.

## Findings — what is missing or incorrect

**F1 — the spec is untouched.** `docs/SPEC_V2.md` at `1ff19ecb` has zero occurrences of INVEST,
Gherkin, user story or Definition of Ready. The four templates cite `spec: §8.5` (the requirements
trace chain), not a delivery-item standard. There is no D69.

**F2 — the unit contract is not BDD/Gherkin, and its DoD is per part.**
- No user-story shape. `03-DELIVERY.md` says "Every part is a user story", but the template's
  `### P` block carries a `Requirement:` sentence, not `As a …, I want …, so that …`; `board.py`
  does not check it.
- No Gherkin. The contract says "Given…, when…, then…" in prose; there is no `Feature:` /
  `Scenario:` block, no tag, and the checker only looks for one `Verify:` per part.
- The DoD is one row per **part**, not per **scenario** (`board.py::dod_gaps` compares rows with
  the part count; `03-DELIVERY.md`; PR #923 body). The project-level `definition-of-done` template
  says one row per scenario, so the two levels contradict each other.
- INVEST is names-only (`invest_gaps`), so the template's generic explanations pass as evidence.

**F3 — the application does not use the standard.** The four categories are project documents. A
work-package card has no story, Gherkin scenarios, INVEST readiness or derived DoD; there is no
`work_package_spec`, no `cards.spec_get|spec_put`, no DoR gate at run start, and `card_done`
evidence is not matched to scenario keys.

**F4 — the public progress record has no per-unit readiness.** #929's scorecard is per project /
standard category. The linked-issues view and `issues.json` carry no story/scenario/INVEST/DoD
summary, so the owner's progress page cannot show whether a unit uses the standard.

**F5 — the skills do not mention the standard.** `issue-create/SKILL.md` still says only
`Given/When/Then` + `Verify:`; no repo skill mentions INVEST, a user story or Gherkin; there is no
global skill. A session can pass every current gate without using the standard by name.

**F6 — the unit certificate is unchanged.** `docs/spec/lean/DeliveryModel.lean` `UnitObs` carries
only `verifyParts`. This is a follow-on, not a prerequisite. **Delivered by #1047**; its
deployment-gated live certificate ran on the F6 model at #1064.

**F7 — the four templates cite §8.5.** They should cite §5.8 once it exists. Correcting them edits
`seed/output-standard.json` and regenerates `standards.*`. **Delivered by #1073**: the four
Delivery categories now cite §5.8 in the seed, the committed record and the 204 published pages;
`templates/evidence` keeps §8.5 (it is a trace-chain document, not one of the four).

**F8 — the live public record carries no readiness.** The server's live registry builds rows from
GitHub and never derives the summary; only the committed file has it. Measured 2026-11-30:
`curl https://conveyor.nonagentic.ai/design/data/issues.json` → 488 rows, 0 with `.readiness`
(`crates/api/src/issues.rs:379-423`). The console therefore shows "—" for every unit.

**F9 — the console shows one summary line, not the artefacts.** `docs/design/v2.js:755-779`
renders a Summary row; the owner's 2026-11-30 direction publishes the story, scenarios, INVEST
rows and DoD rows.

**F10 — the rework register carries no artefacts.** Its 389 packages have `dod` but no
story/scenarios/INVEST, and `docs/design/delivery.js:reworkPackagePanel` renders no spec.

**F11 — runs and steps carry no scenario keys.** `run_step` has `attempt` and no scenario column
(`migrations/0015_s11_procedure.sql:52-74`); `verified_dod_tx` matches a free-text scenario name
plus a run/step id of the card. §5.8's "runs and steps reference the scenario keys" is unmet.

**F12 — both demo UIs render nothing.** The design console has no BDD renderer or data; the game's
card (`demo/Conveyor-Gemba-Walk.html`, `makeCard` ~992, detail ~1207) carries `acceptance`/`checks`
only.

**F13 — this plan's status was wrong.** It said delivered while F8–F12 were unbuilt. The global
rule and the `bdd-delivery` skill exist; the three workflow skills quote the contract but do not
name the skill.

## Phase 2 — units (owner direction 2026-11-30)

| Unit | Issue | Scope |
|---|---|---|
| A | conveyor#1096 | §5.8 run/attempt binding and public artefacts; re-pin; this plan corrected; the three skills name `bdd-delivery` |
| B | conveyor#1097 | the Python detail parser, the Rust live registry, the console unit panel; live probe |
| C | conveyor#1098 | the rework projection, the register regeneration, the package panel, the materialiser's `spec_put` |
| D | conveyor#1099 | the migration, the action validation, step-scoped DoD evidence, the run screens |
| E | nonagentic_homepage#156 | the game's work-package spec panel and the two refusals |

Order: A → B → C → D in the conveyor; E in a parallel homepage session. One branch and one PR per
unit — a work package is one such unit (`03-DELIVERY.md` § The unit, "One rule covers both"); the
issues carry the story, Gherkin, INVEST and DoD. From 2026-12-27 (owner direction 2026-12-27,
ADR 0043) a work package is delivered as one PR on `wp/<project-key>-<wp8>-<slug>` from an anchor
issue (`work-package` + `wp:<uuid>`), with tasks as commits or nested issues; in-flight
pre-2026-12-27 lanes keep the legacy unit branch.

## The standard

`docs/SPEC_V2.md` §5.8 (D69) is the normative text. In short:

**Contract baseline: 2026-11-28.** The user story, the Gherkin acceptance and the per-scenario DoD
apply to units created on or after this date; an earlier unit gains the shape at its next claim,
and #930 is the recorded exception. The 2026-12-02 directions are amendments to this contract, not
a second baseline.

1. **Scope** — a work package is a card of the `delivery` card type, or a card linked from a
   `wbs_node(kind='work_package')`; meeting/coach/system cards are outside it.
2. **One spec** — `work_package_spec` on the card; the WBS node resolves through `card_id`; a run
   records its scenario plan and spec version, each step/attempt the keys it verifies; an unknown
   key is refused `work_package_scenario_unknown`.
3. **Story** — one per work package, `As a <role>, I want <capability>, so that <value>`.
4. **Gherkin** — `Feature`/`Scenario`/`Given`/`When`/`Then`, a `@verify=<id>` tag per scenario (a
   tag has no spaces; the id names the test or the issue's `Verify:` line), `Scenario Outline`
   expanded at parse time; the authored text is stored, the parsed form is derived.
5. **INVEST DoR** — six criteria, each with the work package's own evidence; a run start refuses
   an absent or not-ready spec.
6. **Acceptance DoD** — derived, one row per scenario; the `card_done` gate's evidence must name
   every scenario key and a run/step of the card, and a step must carry the key it is cited for;
   a waiver is recorded, never an edit. Automatic derivation records `executed` evidence only
   when a registered scenario executor's own runner attempt proves every scenario
   (`media.run_gherkin`; `verify.command` runs what its caller wrote and proves nothing by itself); an agent step that only states that a scenario
   passed is never evidence (owner ruling 2026-12-30, conveyor#4591, replacing the amendment of
   2026-12-15, conveyor#2691), and the `card_done` gate approval is still the independent check.
7. **Gate order** — DoR at run start → work → DoD at done; domain validator, typed 422, DB CHECK.
8. **Issue contract** — the buildout's instance: one `## User story`, Gherkin per part with a
   `Verify:`, six INVEST rows with evidence, one DoD row per scenario.
9. **Public record** — each unit's typed artefacts (story, scenarios with Given/When/Then and
   `@verify`, INVEST rows, DoD rows), served live; never a raw body, author or private reference.
10. **Non-goals** — no second workflow engine, no prose DoD, no in-conveyor scenario runner, no
    second store. The tests are the repo's own; `scripts/ci/scenario_attest.py` (#2472) *attests*
    them at the PR head through the routes one classifier assigns (#2512) — `test:rust` and
    `test:web` from the JUnit corpora, a declared `scripts/ci/tests/*.sh` harness or a named
    repository script executed bounded, and a produced `unit-verification/v1` row for the Lean and
    live kinds — and never becomes a scenario engine. The route is a DoR criterion too: a scenario
    whose `Verify:` names no executable repository artifact is not ready, and the PR may not rewrite
    the accepted command. A produced acceptance is a pipeline output, not a typed row: only the
    allow-listed producers (`scenario-attest`, `lean-model`, `web`, `acceptance`, `release`) may
    write a `unit-verification/v1` record at the head, `scenario-attest` uploads its record named
    with the head sha, a `test:web` row is proven by the Playwright JUnit of a `web.yml`, `walk.yml`
    or `bevy.yml` run that was dispatched at the same head, because no pull request starts those
    suites (#4848) (absent or unfinished → deferred only with a declared `acceptance-blocked-by` gate,
    never passed), and the scheduled post-merge acceptance producer examines every unit merged in
    a bounded lookback window, writes the `acceptance` producer row at main's sha only when the
    named gate actually ran (a merged closing PR with a recorded successful acceptance result,
    never issue closure alone), and names any row still deferred after its gate closed in the
    machine-readable report, artifact and job summary (#2539). A produced/live scenario is ready only with an open
    `acceptance-blocked-by #N` gate in its Dependencies table.

## Units

### D1 — Correct the unit contract and put it in the skills (#934)
Owns `docs/plans/03-DELIVERY.md`, `.github/ISSUE_TEMPLATE/unit.md|yml`, `scripts/ci/board.py`,
the new `scripts/ci/issue_contract.py`, the repo skills (`issue-create`, `issue-pickup`,
`issue-deliver`, `delivery-unit`, new `bdd-delivery`) and the global
`~/.claude/skills/bdd-delivery/SKILL.md` plus the rule in `~/.claude/CLAUDE.md` (machine-level,
recorded as evidence, not in the PR diff).

Corrects F2:
- Add `## User story` to the template and `CONTRACT_SECTIONS`; one per unit, three clauses.
- Each `### P` part carries at least one Gherkin block with `Scenario:` and `@verify=<id>`; the
  parser counts scenarios and tags, not just parts.
- The DoD table has one row per scenario, keyed by scenario name; `dod_gaps` compares the
  scenario keys, not the part count.
- Each INVEST row names the issue's own evidence; `board.py` refuses the template's generic
  skeleton phrase.
- Forward-only: a `STORY_SINCE` date; existing units gain the shape at their next claim, and
  #930 (created before the rule) is exempt.
- The skills state the same standard; the repo `bdd-delivery` skill is the canonical overlay, and
  the global skill is the default for any development work.

Blocked-by #933. Verify: `python3 scripts/ci/board.py --self-test`; fixture bodies missing the
story, a Gherkin scenario with `@verify`, a second DoD row or an INVEST evidence line each exit 1;
a complete body exits 0; `bash scripts/ci/tests/issue_dor.sh` and `board.sh`.

### D2 — The app work-package spec (#935)
Migration `0112_work_package_spec.sql`; `crates/store/src/work_package_spec.rs`;
`crates/domain/src/work_package_spec.rs` parsing the feature with the cucumber-rs `gherkin`
crate; `cards.spec_get|spec_put`; the run-start DoR refusal in `control/runs.rs`; the scenario
evidence check in `assert_card_done_tx`; views; the served-spec lock and action data. Blocked-by
#933.

Verify: preflight; domain/action tests; a run start with an absent or not-ready spec is refused;
a card cannot enter `done` with a scenario missing from the `card_done` evidence.

### D3 — The app work-package screens (#936)
The `/card/:card_id` cockpit, the board card detail and the plan's work_package node show and edit
the story, Gherkin feature, six INVEST rows and derived DoD through `cards.spec_put`; a Playwright
spec asserts empty, error, happy and one refusal. Blocked-by D2.

### D4 — The public per-unit readiness (#937)
`scripts/fetch-issues.sh` derives a public-safe `readiness` object per unit (story, parts,
scenarios, verified, the six DoR booleans, DoD rows/evidenced) from the body through the D1
parser, never the body; `docs/design/v2.js` renders it in the project linked-issues table and the
unit detail; `check-data.cjs` asserts the exact key set and still no body. It does **not** edit
`docs/design/delivery.js`. Blocked-by D1.

## Not this lane

- The 222-document backfill (#930 and the campaign batches); no record writes here.
- The evidence ratchet and scorecard (#929); their U3 shares `docs/design/delivery.js` and
  `scripts/ci/board.py` and is not started. D1 must sequence behind their U3 if it lands first.
- ~~The four templates' `spec: §8.5` → `§5.8` correction (F7)~~ — delivered by #1073.
- ~~The Lean certificate facts (F6)~~ — delivered by #1047; the live certificate on the deployed
  model is #1064.

## Verification

- D1: `board.py --self-test`; the four negative fixtures; `issue_dor.sh`; `board.sh`; the skill
  grep; a dry-run `issue-create`.
- D2: preflight; the domain/action tests; the two refusal tests.
- D3: preflight; the web Playwright suite.
- D4: `scripts/fetch-issues.sh`; `check-data.cjs`; `check-v2.cjs`; `build-docs.py --check`;
  `generate-standards.py --check`; `publish-standards.sh --check`.
- Phase 2: A — the §5.8 greps, the `SPEC_V2_SHA256` comparison, the plan grep and the three-skill
  grep; B — the parser fixture, the Rust↔Python parity test, the API tests, `check-v2`/`check-data`
  and the live probe; C — the audit self-test, the register-wide field check,
  `design-pack.sh --data`, `check-delivery` and the materialiser self-test; D — the action tests,
  the web e2e and `gate-affected`; E — the source greps, `cmp`, the live `curl` and the browser
  probe.

## Execution record

| Unit | Issue | Branch / PR | State |
|---|---|---|---|
| D0 | #933 | `issue/933-bdd-delivery` / #940 | merged |
| D1 | #934 | #948 | merged |
| D2 | #935 | #960 | merged (`5530c74d7`) |
| D3 | #936 | #999 | merged (`69767e5a8`) |
| D4 | #937 | #979 | merged (`9d2ce21fb`) |
| F6 | #1047 | #1054 | merged (`08d4ab18e`) |
| F6 live | #1064 | #1067 | merged (`8efc189ba`) |
| F7 | #1073 | #1075 | merged (`70de53553`) |
| A | #1096 | `issue/1096-spec-run-attempt-record` | merged (#1100, `c061019d8`) |
| B | #1097 | `issue/1097-record-unit-artefacts` | merged (#1124, `35af45c76`) |
| C | #1098 | `issue/1098-rework-artefacts` | merged (#1131, `66b9479f5`) |
| D | #1099 | `issue/1099-scenario-keys` | merged (#1134, `6043705ba`) |
| E | homepage#156 | — | merged (#157); superseded by #1116, the game now lives in the design pack |

## Phase 3 — the finish line (owner direction 2026-11-30, fourth round)

The remaining work after C, with the same standard: one issue, one branch, one PR. *(Historical
record; for new work from 2026-12-27 see the work-package PR lineage in
`docs/decisions/0043-work-package-pr-lineage.md` and, for its base branch, ADR 0044.)*

| Unit | Issue | Scope | State |
|---|---|---|---|
| U1 | #1127 | a deliverable accepted with structured evidence can be demo-credited; the live GEMBA-WALK S4 credit recorded | merged (#1128, `241b1e676`) |
| U2 | #1098 | the live publish: every package carries the four artefacts, and the pack carries `work.progress` | merged (#1131, `66b9479f5`) |
| U3 | #1099 | runs and steps carry the scenario keys they execute and verify | merged (#1134, `6043705ba`) |
| U4 | #1129 | both mock UIs show every level's derived progress; each project room holds its Gantt and its Kanban | merged (#1146, `934628f27`) |
| U5 | #1160 | a work-package page resolves only its own register package (the materialiser's key, never rule equality) | merged (#1161, `811b15874`) |
| U6 | #1191 | the snapshot publishes each card's §5.8 spec, the studio's L4 renders it, and the four PLATFORM work packages carry live specs | merged (#1202, `1dac61756`) |

**Live acceptance, measured 2026-12-01** against the deployed snapshot (`git_sha 9c3298876`,
`deployed_at 2026-12-01T12:34Z`):

- `#portfolio`: `52 projects · 12 in flight · 40 completed · 0/4 work packages`, equal to the served
  `work.progress.portfolio` (done 0 / total 4).
- A project page: the Work package Gantt (`0/4 done`) beside the project Kanban; the work-package
  page renders its register package's story, `@verify` scenarios, six INVEST rows and per-scenario
  DoD; `#delivery/1099` renders the unit's story, ten scenarios, INVEST rows and evidenced DoD.
- The game (`design/game.html`, and `nonagentic.ai/game` redirecting to it): the Project room shows
  the derived roll-up, the Work package Gantt, the BDD evidence and the Kanban; the card detail
  carries the full `Work package spec · SPEC_V2 §5.8`.
- Live `work.runs` carry `scenario_keys` and `work_package_spec_version` (empty until a spec-bound
  run).

**Live acceptance, measured 2026-12-03** against the served pack (`generated_at
2026-12-03T13:17:47Z`) and live `main@d6d7c9ce2`:

- The served `work.cards` carry four work-package specs — CI and runners available (`@verify`
  CI.1–2), Registry and ingress available (REG.1–3), Postgres primary, backups and restore
  (PG.1–3) and Shared workflows and archetypes (ARCH.1–2) — ten scenarios, each work package's
  six INVEST rows met with its own evidence, and a per-scenario DoD (unverified until a card is
  done, as the gate requires).
- The served `standards.json` carries four `work-package-spec` rows at `work_package`, all
  `evidenced`, beside the four Delivery categories (`user-stories`, `acceptance-criteria`,
  `definition-of-ready`, `definition-of-done`).
- The newest seven unit issues pass `board.py --dor`, and `checks` is a required main-ruleset
  context, so the issue and PR contracts are enforced.
- The game's Work-packages room and the studio's work-package, delivery and standards routes
  render the same record; the studio's `v2.js` offers the terminal close on the last tranche.

**Residual — the fourth round.** `#1160` fixed the work-package resolver matching a register
package by rule rather than by the materialiser's key (observed live: the `[programme]` card
rendering the GEMBA-WALK package); it is merged (#1161) and its exact-key test is in
`check-console`. `#1191` closes the remaining gap at the card level: the snapshot publishes each
card's `work_package_spec` read (`work.cards[].spec` — story, parsed scenarios, INVEST rows and
derived DoD), the studio's L4 page renders it, and the four PLATFORM work packages carry live
specs. One observation stays open and belongs to another lane: `delivery.json`'s zero unit rows
(no `development_project` rows are published; the unit page states it honestly). The issues
registry's file fallback (#1145) was fixed by the Link-aware sweep and serves `source: github`
measured 2026-12-01. The deployed design pack was the acceptance for U1–U4: a merge is not that
proof; the image roll is.
