# Tranche 0 — closure readiness (2026-12-29)

Measured on branch `issue/4044-t0-remaining-delivery` at commit `82509dd9c3` (the commit before
this record), against the installed design-pack snapshot `docs/design/data` git_sha
`0233ef455da561b144e34d4ec137709d4d5d0cf8` (pin `docs/evidence/design-pack-snapshot-pin.json`,
bundle `ecc8e6052034`, generated 2026-12-27T08:55:44Z) and the A3 plan
`docs/plans/architecture/a3-remediation-plan.json` (sha256 `6245c177…`, 86 projects / 14 tranches /
321 work packages, 36 accepted).

This is a readiness record, not a review: no owner, approver, baseline or tranche-state field is
written by a session. Every owner act is listed in §4 with its exact route.

## 1. Nine-gate inventory — 20 tranche-0 projects

Command (per project, read-only):

```
python3 scripts/ci/nine_gate_evaluator.py --project <KEY> --quiet --json-out /tmp/t0-ninegate/<KEY>.json
```

| project | G1 | G2 | G3 | G4 | G5 | G6 | G7 | G8 | G9 |
|---|---|---|---|---|---|---|---|---|---|
| ARCH-BIZ | FAIL | FAIL | UNKNOWN | FAIL | FAIL | FAIL | UNKNOWN | UNKNOWN | UNKNOWN |
| ARCH-DATA | FAIL | FAIL | UNKNOWN | FAIL | FAIL | FAIL | UNKNOWN | UNKNOWN | UNKNOWN |
| ARCH-MODEL | FAIL | FAIL | UNKNOWN | FAIL | FAIL | FAIL | UNKNOWN | UNKNOWN | UNKNOWN |
| ARCH-PRELIM | FAIL | FAIL | UNKNOWN | FAIL | FAIL | FAIL | UNKNOWN | UNKNOWN | UNKNOWN |
| ARCH-PRINCIPLES | FAIL | FAIL | UNKNOWN | FAIL | FAIL | FAIL | UNKNOWN | UNKNOWN | UNKNOWN |
| BLOG-PROGRAMME | FAIL | FAIL | UNKNOWN | FAIL | FAIL | FAIL | UNKNOWN | UNKNOWN | UNKNOWN |
| CODING-DRILL | UNKNOWN | UNKNOWN | UNKNOWN | FAIL | FAIL | FAIL | UNKNOWN | UNKNOWN | UNKNOWN |
| CONTENT | FAIL | FAIL | UNKNOWN | FAIL | FAIL | FAIL | FAIL | UNKNOWN | UNKNOWN |
| DESIGN-PUBLISH | PASS | PASS | UNKNOWN | FAIL | FAIL | FAIL | UNKNOWN | UNKNOWN | UNKNOWN |
| GEMBA-WALK | FAIL | FAIL | UNKNOWN | FAIL | FAIL | FAIL | UNKNOWN | UNKNOWN | UNKNOWN |
| M0 | UNKNOWN | FAIL | UNKNOWN | FAIL | FAIL | FAIL | UNKNOWN | UNKNOWN | UNKNOWN |
| P0 | PASS | PASS | UNKNOWN | FAIL | FAIL | FAIL | UNKNOWN | UNKNOWN | PASS |
| PLATFORM | PASS | UNKNOWN | UNKNOWN | FAIL | FAIL | FAIL | UNKNOWN | UNKNOWN | UNKNOWN |
| S00 | PASS | UNKNOWN | UNKNOWN | FAIL | FAIL | FAIL | UNKNOWN | UNKNOWN | UNKNOWN |
| S01 | PASS | FAIL | UNKNOWN | FAIL | FAIL | FAIL | UNKNOWN | UNKNOWN | UNKNOWN |
| SPEC-V2 | PASS | PASS | UNKNOWN | FAIL | FAIL | FAIL | UNKNOWN | UNKNOWN | UNKNOWN |
| T0 | PASS | PASS | UNKNOWN | FAIL | FAIL | FAIL | UNKNOWN | UNKNOWN | PASS |
| WEBSITE-PROSPECTS | UNKNOWN | UNKNOWN | UNKNOWN | FAIL | FAIL | FAIL | UNKNOWN | UNKNOWN | UNKNOWN |
| BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING | FAIL | FAIL | UNKNOWN | FAIL | FAIL | FAIL | UNKNOWN | UNKNOWN | UNKNOWN |
| REMED | — | — | — | — | — | — | — | — | — |
| **PASS** | 7 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 2 |
| **FAIL** | 9 | 11 | 0 | 19 | 19 | 19 | 1 | 0 | 0 |
| **UNKNOWN** | 3 | 4 | 19 | 0 | 0 | 0 | 18 | 19 | 17 |

The BLOG-B-023 row is the re-run after its acceptance receipt was written (commit `41b4eb21b4`,
re-run at `ff89ac5b52`); the first run (before the receipt) reported UNKNOWN for G1/G2/G6/G9.

REMED produced no row: `nine_gate_evaluator.py` exits 2 with
`unknown project(s) in snapshot: REMED` (the installed snapshot has 84 projects and no REMED row;
the seed and the A3 plan have it — see S1).

Gates by name: G1 scope baseline approved · G2 acceptance manifest green behavioural · G3 work
package accepted with verified DoD · G4 claims PROVEN · G5 conformance clean · G6 closure truth ·
G7 merge-SHA CI · G8 order · G9 benefit measurement.

## 2. What decides each non-PASS gate

### 2.1 Owner / Board / live-record blocked (no repo file changes these)

| id | finding | gates | projects |
|---|---|---|---|
| O1 | no authorised active tranche: snapshot tranche 0 state is `planned` (`sequencing fail-open: no tranche is in state authorised\|in_review`) | G3 UNKNOWN, G8 UNKNOWN | 19 evaluated |
| O2 | no approved, frozen project baseline in the snapshot (`project_baselines` empty) | G1 FAIL, G2 FAIL | ARCH-BIZ, ARCH-DATA, ARCH-MODEL, ARCH-PRELIM, ARCH-PRINCIPLES, BLOG-PROGRAMME, CONTENT, BLOG-B-023 |
| O3 | `project_in_unauthorised_tranche` (tranche 0 `planned`) | G5 FAIL (P1) | 17 |
| O4 | mandatory artefacts not approved (`mandatory_artefacts`, P1) | G5 FAIL | ARCH-BIZ, ARCH-DATA, ARCH-MODEL, BLOG-PROGRAMME, BLOG-B-023, CODING-DRILL, CONTENT, WEBSITE-PROSPECTS |
| O5 | no Phase-G compliance review for the live contract | G6 FAIL | ARCH-* (5), BLOG-PROGRAMME, CONTENT, BLOG-B-023 |
| O6 | GEMBA-WALK review cites a `delegation_ref` that is not a published output | G6 FAIL | GEMBA-WALK |
| O7 | composed close check: published closure review open items, closure gate without a human approval decision, unpublished `delegation_ref` `01a1ff1f-…`, tranche 0 `planned`, missing charter/baseline approvals, no accepted deliverable, incomplete registers, no live contract | G6 FAIL | 19 evaluated projects (T0's "Original governance record: not recoverable" is carried by closure-open-items.json on issue #3069) |
| O8 | benefit measurement: the per-project benefit transition is an owner/Board record; only P0 and T0 declare the programme-wide `benefit_baseline` check (13 benefit baselines measured) | G9 UNKNOWN | 17 (G9 PASS only for P0, T0) |

G4 (claims PROVEN) FAILS for all 19 evaluated projects **downstream** of the red acceptance
receipts: `docs/evidence/claims.json` carries `project:<KEY>` UNPROVEN for all 19 (BLOG-B-023
HONEST-EMPTY until commits `41b4eb21b4` / `a9201cd175` refreshed the ledger),
and `python3 scripts/verify-claims.py --check` exits 0 (every verdict has its evidence). The ledger
is derived from the receipt verdict; it turns PROVEN only when the receipt is green — today the
receipts are red on O1–O7 plus the snapshot/data checks (`*-wsjf` P0 "WBS nodes without WSJF
inputs … every value input is zero", `*-demo-credits` "no accepted deliverable to demo",
`*-charter` needing `CONVEYOR_SSH_KEY` on this host). The ledger also carries stale rows
(ARCH-* at snapshot 01b1dd79; the BLOG-B-023 reason says the manifest is absent though it was
added at 58c3504e49).

### 2.2 In-tree fixable — Batch A (#4392) territory, deferred until it merges

| id | finding | projects | file |
|---|---|---|---|
| I4 | scenario-run receipt stale: `scripts/ci/tests/walk_gate_decision.sh` changed since the receipt was recorded | GEMBA-WALK | `docs/evidence/rework/GEMBA-WALK/scenario-runs.json` (re-record with `python3 scripts/ci/scenario_runs.py --project GEMBA-WALK`) |
| I1 | manifest declares no `project_baseline` check | CODING-DRILL, M0, WEBSITE-PROSPECTS | `acceptance/programme/<KEY>.toml` |
| I2 | manifest declares no behavioural check | CODING-DRILL, PLATFORM, S00, WEBSITE-PROSPECTS | `acceptance/programme/<KEY>.toml` |
| I3 | gate discharged by no behavioural check (`not-behavioural`) + stale `M0-definition-set-gate` pin | M0, S01 | `acceptance/programme/{M0,S01}.toml`, `docs/evidence/rework/M0/test-pins.json` |
| I6 | declared outputs not published | CONTENT | live record / published outputs index (needs a fresh snapshot to show) |
| I11 | capability-gate scripts assert `tranche == 14`; the A3 plan puts both projects in tranche 0 | CODING-DRILL, WEBSITE-PROSPECTS | `scripts/check-coding-drill-gate.py:218`, `scripts/check-website-prospects-gate.py:317` |

All of these are in PR #4392's manifest/test/receipt set; this lane does not edit them while that
PR is in flight (it would collide). After #4392 merges they are re-verified at the merged HEAD.

### 2.3 Post-merge CI evidence (G7)

| id | finding | projects |
|---|---|---|
| I8 | manifest declares no `--ci-evidence-pin` check (G7 UNKNOWN) | 18 evaluated |
| I7 | manifest declares `--ci-evidence-pin` (CONTENT.1–3) but no pin exists: exit 3 (G7 FAIL) | CONTENT |

A CI-evidence pin (`docs/evidence/rework/<KEY>/ci-evidence.json`, `gate-evidence/v1`) can only be
produced from a successful CI run at the merge SHA (`scripts/ci/ci_evidence_pin.py --project <KEY>
--repo nonagenticai/conveyor --run-id <N> --merge-sha <sha>`). Adding a `--ci-evidence-pin` check to
a manifest before such a run exists turns G7 UNKNOWN into a red exit 3; it was not done.

### 2.4 Stale installed snapshot and live-record gaps (S1, S2)

| id | finding | effect |
|---|---|---|
| S1 | REMED is absent from the installed snapshot (`programme.json` has 84 projects; seed and A3 plan have 86) | evaluator exits 2 for REMED, no gate rows |
| S2 | BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING's live row carries no `meta.tranche` (and no baseline, delivery contract, Phase-G review, WBS nodes, accepted deliverable, published outputs or RQ-13 requirement) | `verify-project.py` records the gap as a failed `pi_cadence` check (`the project names no tranche; the SAFe cadence cannot be resolved`) instead of aborting; the receipt is written (14 checks, 10 failures) → G1/G2/G6 FAIL, G9 UNKNOWN |

The installed pin is bundle `ecc8e605` (manifest git_sha `0233ef455d`, 2026-12-27). A newer staging
bundle `3796db0d44` (manifest git_sha `5271e6eaa0`, generated 2026-12-28T11:13Z) exists on
`refs/heads/design-pack-data`; it does **not** fix S2 — the BLOG-B-023 row there is still
`meta = {blog: …}` with no tranche, baseline, contract, review, WBS or outputs. S2 is a live-record
gap (the DEC-PROBES owner decision recorded tranche 0 only in the A3 plan and owner-decision doc,
not in the programme record), not a snapshot gap.

The snapshot refresh is owned elsewhere: issue #4400 (open, claimed) on branch
`issue/4400-snapshot-refresh-20261229`; a refresh touches the pin plus 18 pinned test files and is
not done in this lane.

The ARCH-* receipts in the tree were recorded against snapshot `01b1dd79` (2026-12-28, the live
record including the #4338 live acts), so `check-tranche-exit.py` marks all five ARCH receipts
stale against the installed snapshot; re-recording them at `0233ef455d` would regress them (no
baseline/contract/review in the older snapshot). The fix is the refreshed snapshot, not a re-record.

The T0 G6 open item "Original governance record: not recoverable" is carried by
`docs/evidence/closure-open-items.json` (carrier issue #3069, open) — the same string is in the
newer bundle, so it is not snapshot staleness.

## 3. Tranche-0 exit gate

```
python3 scripts/check-tranche-exit.py --tranche 0 --snapshot docs/design/data --json-out /tmp/t0-exit.json
```

`ready: false`. Membership resolved from the snapshot (18 projects; REMED and BLOG-B-023 have no
snapshot tranche): 1 green (BLOG-PROGRAMME, draft, 1 check), 5 stale (ARCH-*), 12 red
(CODING-DRILL, CONTENT, DESIGN-PUBLISH, GEMBA-WALK, M0, P0, PLATFORM, S00, S01, SPEC-V2, T0,
WEBSITE-PROSPECTS). The gate requires every member green and fresh at the snapshot head sha.

## 4. Owner acts (never written by a session)

| # | Act | Route | Blocks |
|---|---|---|---|
| 1 | A4 acceptance signature on the re-baseline under CR-A4-01 | `docs/plans/architecture/a4-acceptance-dossier.md` §4 (unsigned form); `a4-owner-decision-request-2026-12-26.md` | tranche 0 authorisation and everything downstream (O1, O3, G3, G8, exit gate) |
| 2 | Authorise tranche 0: `tranches.reopen` `to_state=authorised` under an approved `tranche.reopen` gate naming tranche 0 (distinct approver) | `scripts/programme-record.py --action tranches.reopen` — blocked today by `registry-tranches-reopen` (PR #3780 / issue #3728) and `surface-authorise-planned-genesis` | O1, O3, G3, G8, exit gate |
| 3 | Tranche 0 closure review `continue` (authorises tranche 1) | `tranches.review` after the exit gate is green at the review head (`--gate-snapshot`) | tranche 1 |
| 4 | Project baselines taken and approved (distinct approver); charter gates approved; delivery contracts and Phase-G compliance reviews recorded | governed `projects.baseline` / `architecture.*` acts (see the dossier §3) | O2, O5, O6, O7 |
| 5 | Mandatory artefacts approved; closure-review open items resolved; closure gate human approval decision; standing delegation `01a1ff1f-…` published | programme record / Board | O4, O7, G6 |
| 6 | Benefit measurements / transitions where declared | `benefits.measure` / recorded benefit transitions | O8, G9 |
| 7 | Design-pack snapshot refresh: run `docs/design/scripts/publish-data.sh --data-only` against the live record, push the bundle to `refs/heads/design-pack-data`, dispatch `design-pack-publish.yml`, then refresh `docs/evidence/design-pack-snapshot-pin.json` to the new bundle commit and its manifest sha (staging bundle `3796db0d44`, git_sha `5271e6eaa0`, already exists; owned by issue #4400) | owner-run publisher | S1, ARCH staleness, O2/O5 live-record facts |
| 7b | Record the BLOG-B-023 live record: `meta.tranche = 0` (DEC-PROBES), scope baseline, delivery contract and Phase-G review, WBS nodes with WSJF inputs, published outputs, RQ-13 requirement | programme record | S2, and the project's G1/G2/G4/G5/G6/G9 |
| 8 | C6 task-model decision | owner decision register | — |

## 5. What this lane changed

- `docs/plans/architecture/remed-remediation-project-2026-12-27.json`,
  `docs/evidence/lineage/open-prs-board-map-2026-12-27.{inputs.json,json,md}`: REMED proposal
  baseline refreshed to the plan at HEAD (`6245c177…`), OPBM.1–OPBM.3 green.
- `scripts/ci/tests/test_audit_t0.py`: each T0 work package node's scenario list pinned to the
  manifest's 12 declared scenarios plus the 13 recorded dropped meta ids.
- `acceptance/programme/DESIGN-PUBLISH.toml`, `SPEC-V2.toml` and their proof harnesses/receipts:
  behavioural standard (DESIGN-PUBLISH G1/G2 PASS, SPEC-V2 G1/G2 PASS).
- A3 plan: 13 tranche-0 work packages accepted with evidence (BLOG-PROGRAMME 4, CONTENT 3, T0 4,
  BLOG-B-023 2); 36 accepted in total. Corrected 2026-12-30 (#4451): the live record had these
  13 work packages open, so the plan carries them as open again.
- `acceptance/programme/BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING.toml`: the
  `pi_cadence` check stays; `scripts/verify-project.py` now records the no-tranche cadence gap as
  a failed check (`the project names no tranche; the SAFe cadence cannot be resolved`) instead of
  exiting 2, so the receipt is written (honest red, 14 checks / 10 failures) and the gap is in the
  evidence, not hidden; its scenario-run receipt is re-recorded; `docs/evidence/claims.json` is
  rebuilt, BLOG-B-023 HONEST-EMPTY → UNPROVEN.

## 6. Verification at the record commit

- `python3 scripts/check-remediation-plan.py --check` → 0
- `python3 scripts/build-programme-plan.py --check` → 0
- `bash scripts/ci/tests/open_pr_board_map.sh` → OPBM.1–3 ok
- `python3 scripts/ci/tests/test_audit_{t0,blog_programme,blog_b023,p0,spec_v2,design_publish}.py` → all OK
- `bash scripts/ci/tests/{blog_content_projects_acceptance_proof,blog_b023_acceptance_proof,design_publish_proof,spec_v2_proof}.sh` → all ok
- `bash scripts/ci/early-gate.sh` → early-gate: OK
- `python3 scripts/verify-claims.py --check` → 0 (3997 observations)
- `python3 scripts/check-tranche-exit.py --tranche 0 --snapshot docs/design/data` → not ready (18 members, 1 green / 5 stale / 12 red)
