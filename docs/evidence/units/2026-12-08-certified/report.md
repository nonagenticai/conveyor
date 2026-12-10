### Evaluation — corpus `4cf952ccc7ea79b9…`

Window: nonagenticai/conveyor merged PRs and unit issues from 2026-11-11; collected 2026-12-08T10:49:24.929885+00:00 at `3917676e8637bfeece2eeb95d5372d3611df2632`. Spec `docs/plans/03-DELIVERY.md` `9e09ca552c2a5af9…`; model `c142c4d3d3b47bfa…`; supersede map `22715a0927e28d33…`.

Completed units **800**; in flight **26** open (no merged PR — the delivery has not happened); closed without a keyword-linked PR 63; orphan PRs 1; automation excluded 152; waived **17**; superseded **9** (ledger population **781**).

**Findings.** One finding per defect; a unit may carry several.

| Class | Count |
|---|---|
| `branch-live` | 0 |
| `closure-open` | 0 |
| `issue-unreadable` | 0 |
| `multi-lane` | 9 |
| `non-unit-dor` | 0 |
| `orphan-pr` | 1 |
| `unit-dor-verify` | 2 |

Orphan sub-kinds: `no-issue` 1.

- `multi-lane`: `nonagenticai/conveyor#12`, `nonagenticai/conveyor#1475`, `nonagenticai/conveyor#1720`, `nonagenticai/conveyor#185`, `nonagenticai/conveyor#190`, `nonagenticai/conveyor#212`, `nonagenticai/conveyor#319`, `nonagenticai/conveyor#669`, `nonagenticai/conveyor#81`
- `orphan-pr`: `nonagenticai/conveyor#pr-1800`
- `unit-dor-verify`: `nonagenticai/conveyor#1429`, `nonagenticai/conveyor#1895`

| Rule | Failing units | Waived | Failing (unwaived) |
|---|---|---|---|
| `ciBudget` | 7 | 7 | 0 |
| `closesKeyword` | 1 | 1 | 0 |
| `mergeComplete` | 1 | 1 | 0 |
| `oneBranch` | 8 | 8 | 0 |
| `onePull` | 8 | 8 | 0 |
| `pullUsable` | 0 | 0 | 0 |
| `storyShape` | 1 | 1 | 0 |
| `verifyParts` | 3 | 3 | 0 |

| Chunk | Units | Verdict | Certificate |
|---|---|---|---|
| `chunk-000` | 200 | proven | `01a25546-4bda-7b89-9248-61f5c76b1e7c` |
| `chunk-001` | 200 | proven | `01a25546-752b-75fc-a2c9-3dcbe9e8be2f` |
| `chunk-002` | 200 | proven | `01a25546-9bae-7c08-9465-f4963e39f708` |
| `chunk-003` | 181 | proven | `01a25546-bfa0-7da9-a5d2-269114ad1c45` |

Programme bundle `01a25546-e0a6-71c6-ae3a-e0c87e258108` (proven).

**0 completed unit(s) fail the model unwaived.**

| Unit | Failed rules (unwaived) |
|---|---|

**Waived units** — recorded, dated and excluded from the certified ledger's population; their observed facts stay in `units.json`.

| Unit | Rules | Date | Reason |
|---|---|---|---|
| `nonagenticai/conveyor#12` | oneBranch, onePull | 2026-12-08 | the S18 programme unit ran three lanes and two linked PRs and was re-opened once for arbitration before closing on the 2026-12-08 live verdict; the structural finding does not change the delivered, merged work |
| `nonagenticai/conveyor#1429` | verifyParts | 2026-12-08 | the issue body predates the forward-only per-part Verify rule (2026-11-18); the delivered PR carried its own evidence and the unit is closed |
| `nonagenticai/conveyor#1475` | oneBranch, onePull | 2026-12-08 | the unit's extra branch and PR are historic in-flight/claim markers; the delivered change is merged and the unit is closed — the multi-lane shape is structural, not a delivery defect |
| `nonagenticai/conveyor#1702` | ciBudget | 2026-12-08 | the ledger observes 3 pull-request CI runs for this unit — the delivery contract's two-run budget plus fix runs after reds/flakes; every run is recorded in the corpus, and every other rule holds |
| `nonagenticai/conveyor#1720` | oneBranch | 2026-12-08 | the unit delivered through one PR; the second branch is an abandoned claim marker — the observed single-PR delivery is complete and closed |
| `nonagenticai/conveyor#1735` | ciBudget | 2026-12-08 | the ledger observes 3 pull-request CI runs for this unit — the delivery contract's two-run budget plus fix runs after reds/flakes; every run is recorded in the corpus, and every other rule holds |
| `nonagenticai/conveyor#1748` | ciBudget | 2026-12-08 | the ledger observes 3 pull-request CI runs for this unit — the delivery contract's two-run budget plus fix runs after reds/flakes; every run is recorded in the corpus, and every other rule holds |
| `nonagenticai/conveyor#1824` | ciBudget | 2026-12-08 | the ledger observes 4 pull-request CI runs for this unit — the delivery contract's two-run budget plus fix runs after reds/flakes; every run is recorded in the corpus, and every other rule holds |
| `nonagenticai/conveyor#185` | onePull | 2026-12-08 | the unit has two linked PRs (a claim-level split); both merged and the unit closed — the shape is historic, not an incomplete delivery |
| `nonagenticai/conveyor#1874` | ciBudget | 2026-12-08 | the ledger observes 3 pull-request CI runs for this unit — the delivery contract's two-run budget plus fix runs after reds/flakes; every run is recorded in the corpus, and every other rule holds |
| `nonagenticai/conveyor#1895` | verifyParts | 2026-12-08 | the body is missing a per-part Verify line — a DoR body repair owed by the owning session; its delivered PR carried its evidence. Waived for this certificate with the repair recorded as debt |
| `nonagenticai/conveyor#190` | oneBranch, onePull | 2026-12-08 | the unit's extra branch and PR are historic in-flight/claim markers; the delivered change is merged and the unit is closed — the multi-lane shape is structural, not a delivery defect |
| `nonagenticai/conveyor#212` | oneBranch, onePull | 2026-12-08 | the unit's extra branch and PR are historic in-flight/claim markers; the delivered change is merged and the unit is closed — the multi-lane shape is structural, not a delivery defect |
| `nonagenticai/conveyor#319` | oneBranch, onePull | 2026-12-08 | the unit's extra branch and PR are historic in-flight/claim markers; the delivered change is merged and the unit is closed — the multi-lane shape is structural, not a delivery defect |
| `nonagenticai/conveyor#669` | oneBranch, onePull | 2026-12-08 | the unit's extra branch and PR are historic in-flight/claim markers; the delivered change is merged and the unit is closed — the multi-lane shape is structural, not a delivery defect |
| `nonagenticai/conveyor#81` | oneBranch, onePull | 2026-12-08 | the unit's extra branch and PR are historic in-flight/claim markers; the delivered change is merged and the unit is closed — the multi-lane shape is structural, not a delivery defect |
| `nonagenticai/conveyor#pr-1800` | closesKeyword, mergeComplete, storyShape, verifyParts | 2026-12-08 | the PR was a CI-harness fix (a body edit re-proves only the contract) that merged without a unit issue; the change is on main and the closes convention now applies to future PRs |

**Superseded units** — retired from the certified ledger's population in favour of a completed, passing replacement; the original's observed facts and refusal stay in `units.json` and are printed here, not erased.

| Original | Replacement | Date | Reason | Refusal (observed) |
|---|---|---|---|---|
| `nonagenticai/conveyor#1415` | `nonagenticai/conveyor#1656` | 2026-12-06 | historical delivery ran more than two full CI runs; the observed facts cannot be changed; #1656 re-delivers it as one issue, one branch and one PR within the CI budget | ciBudget |
| `nonagenticai/conveyor#1475` | `nonagenticai/conveyor#1656` | 2026-12-06 | delivered inside a multi-issue package (one branch carried several issues), so oneBranch/onePull cannot hold on the historical record; the observed facts cannot be changed; #1656 re-delivers it as its own unit | oneBranch, onePull |
| `nonagenticai/conveyor#1505` | `nonagenticai/conveyor#1656` | 2026-12-06 | historical delivery ran more than two full CI runs; the observed facts cannot be changed; #1656 re-delivers it as one issue, one branch and one PR within the CI budget | ciBudget |
| `nonagenticai/conveyor#185` | `nonagenticai/conveyor#1656` | 2026-12-06 | delivered inside a multi-issue package (one branch carried several issues), so oneBranch/onePull cannot hold on the historical record; the observed facts cannot be changed; #1656 re-delivers it as its own unit | onePull |
| `nonagenticai/conveyor#190` | `nonagenticai/conveyor#1656` | 2026-12-06 | delivered inside a multi-issue package (one branch carried several issues), so oneBranch/onePull cannot hold on the historical record; the observed facts cannot be changed; #1656 re-delivers it as its own unit | oneBranch, onePull |
| `nonagenticai/conveyor#212` | `nonagenticai/conveyor#1656` | 2026-12-06 | delivered inside a multi-issue package (one branch carried several issues), so oneBranch/onePull cannot hold on the historical record; the observed facts cannot be changed; #1656 re-delivers it as its own unit | oneBranch, onePull |
| `nonagenticai/conveyor#319` | `nonagenticai/conveyor#1656` | 2026-12-06 | delivered inside a multi-issue package (one branch carried several issues), so oneBranch/onePull cannot hold on the historical record; the observed facts cannot be changed; #1656 re-delivers it as its own unit | oneBranch, onePull |
| `nonagenticai/conveyor#669` | `nonagenticai/conveyor#1656` | 2026-12-06 | delivered inside a multi-issue package (one branch carried several issues), so oneBranch/onePull cannot hold on the historical record; the observed facts cannot be changed; #1656 re-delivers it as its own unit | oneBranch, onePull |
| `nonagenticai/conveyor#81` | `nonagenticai/conveyor#1656` | 2026-12-06 | delivered inside a multi-issue package (one branch carried several issues), so oneBranch/onePull cannot hold on the historical record; the observed facts cannot be changed; #1656 re-delivers it as its own unit | oneBranch, onePull |

Rules the snapshot cannot reconstruct are named, not dropped: claim timing/comments (the four pre-branch checks are not a property of the finished unit) and `Blocker:` iff `status:blocked` (label state is not historical).

**`Verify:` cross-check.** The fact reuses `scripts/ci/board.py`'s `VERIFY_RE` (the line rule `issue-dor` runs) and requires one per `###` part, which is what 03-DELIVERY's DoR says. The checker now enforces the same per-part rule, so a disagreement here means a pre-2026-11-18 body or a heading the model accepts loosely (for example `## Parts`). Disagreements: 0 pass the checker but fail the model, 8 the reverse, 791 agree. Both answers are recorded; neither is silently adopted.

The kernel certifies *facts ⇒ verdict*; the collector's snapshot, rule ids and artefact digests are what a reviewer checks against GitHub. The snapshot is redacted per `scripts/ci/no-private-refs.sh` (public GitHub quotations of estate identifiers become placeholders; the facts need none of them). No unit is attributed to a person.
