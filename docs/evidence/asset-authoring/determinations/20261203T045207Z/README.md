# The determinations residual — 11 recorded, 2 required

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P1
Measured 2026-12-03 at the claim commit `02f9b23a5`; the record pack was built from
`refs/heads/design-pack-live` at `d58c6fa8c`.

## The rule applied

Each determination answers two questions about the project's **design**:

- **UML** — does the design name an actor-goal use-case set as a subject? None of the 13 does;
  T19F remains the only project with `business_use_case` required.
- **BPMN** — does the design name an ordered, role-executed lifecycle with a decision that changes
  the subject's state, and is that lifecycle not already recorded by an approved `process_flow`?

Where the lifecycle is the delivery-unit lifecycle, the tranche review or the close gate, the
determination cites SPEC-V2's live `process_flow` `01a237aa-c726-7601-b4dd-f9aeb1faad0e` and does
not duplicate it. Automated pipelines and application state machines are not business processes;
the design's own framing decides.

## The 11 recorded (not required)

| Project | UML | BPMN | Basis for the BPMN judgement |
|---|---|---|---|
| GEMBA-WALK | not required | not required | the andon (coach inspects, kata addresses the cause, a person releases) is the control plane's process, cited to SPEC-V2's delivery-unit lifecycle |
| PLATFORM | not required | not required | the merge train is the programme's delivery machinery, cited to SPEC-V2; the video blueprint in the tool-estate inventory is example data |
| S05 | not required | not required | the card lifecycle (intake → active → waiting_approval → done) is SPEC-V2's delivery-unit lifecycle |
| S06 | not required | not required | `card → claim → run → gate → decide → done` and the approval state machine are SPEC-V2's delivery-unit lifecycle and its gates |
| S14 | not required | not required | the required product workflows are SPEC-V2's; the cutover is the §7 acceptance checklist, not a designed process |
| S15 | not required | not required | no multi-step role-executed process in the design |
| S17 | not required | not required | patch → sandbox test → verdict → compare is an automated application pipeline; the verdict is computed |
| S18 | not required | not required | the improvement iteration is a durable job with "no private store, no second state machine and no privileged path" (§9) |
| S21 | not required | not required | select → fetch → render → budget → hash → audit is an automated pipeline; the handover decision is SPEC-V2's approval gate |
| T18 | not required | not required | screens, rooms and the portfolio→programme→project→work-package navigation are acceptance paths, not a use-case set; the UI renders existing processes |
| DESIGN-PUBLISH | not required | not required | the release loop is SPEC-V2's delivery-unit lifecycle; the improvement loop is S18's job; the broker call path is application behaviour |

Every block names the exact sections examined in its `sources`. `--check --project <key>` is green
for all 11.

## The two deferred (required)

The harness refuses `notation.{uml,bpmn}.keys` that names a key with no binding
(`manifest.json: notation.bpmn declares 'process_flow' but no binding exists`), so a required
determination can only be recorded together with its artefact. These two are therefore carried by
issue part **P39**, not by a block written here:

| Project | Required | The design sentences examined |
|---|---|---|
| S19 | `bpmn: process_flow` | `docs/plans/slices/S19-eval-builder.md` § 1 — "a person defines one flow, builds an input set, signs off the inputs, chooses metrics and a grader, signs off the grading, runs a pilot and then a baseline, and reads a report"; an ordered lifecycle with two human sign-offs, and no approved `process_flow` exists |
| T17 | `bpmn: process_flow` | `docs/plans/T17/evidence.md` — "a short brief plus documents drafts a reviewed catalogue of departments, jobs, procedures and policies, which publishes with its decisions; no asset can publish itself"; the draft → review → publish lifecycle with a human decision, and no approved `process_flow` exists |

## Measured

| Gate | Before (claim commit) | After |
|---|---|---|
| `--coverage --report` determinations | 2 recorded, 49 missing | 13 recorded, 38 missing |
| `--coverage --complete` determination failures | 49 | 38 (S19, T17, P0 on #1325's branch, and the 35 sweep projects) |
| `--check --project <key>` for the 11 | block absent | green |

`completion-after.txt` is the gate output; `coverage-before.txt` is the register's summary at the
claim commit.

## Discrepancies named (not repaired)

1. **P0's determination is on PR #1325's branch, not main.** It returns to the count when that PR
   merges; the completion gate names P0 until then.
2. **S19 and T17 cannot be recorded before their artefacts.** P39 carries both; the determination
   and the `process_flow` binding land together.
3. **The 36 sweep projects carry no determination yet.** Their own slices add it.
4. **The completion gate checks determination presence only.** It does not check that a required
   key's artefact is backed; the required-key/binding coupling is enforced by `--check` on the
   manifest. Named so a later reader does not mistake `--coverage --complete` for the stronger rule.

## Reproduce

```bash
bash scripts/ci/build-design-pack.sh
for k in gemba-walk platform s05 s06 s14 s15 s17 s18 s21 t18 design-publish; do
  python3 -I scripts/model-artefacts.py --check --project "$k"
done
python3 -I scripts/model-artefacts.py --coverage --complete
python3 -I scripts/model-artefacts.py --coverage --report --format md --out docs/plans/asset-authoring.md
```
