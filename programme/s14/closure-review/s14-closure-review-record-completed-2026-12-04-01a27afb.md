---
document_id: "01a27afb-1cc7-7785-8fcc-4e9993c7f9c0"
version: 1
title: "S14 — Closure review (record completed, 2026-12-04)"
project: "S14"
unit: ""
category: "closure-review"
published_at: "2026-12-15T18:35:34.735050+00:00"
---

# Closure Review — S14 Independent deployment

## Outcome vs acceptance

| Acceptance gate | Outcome | Evidence |
|---|---|---|
| V4 release receipt for the exact revision | Script checked in; recorded run receipt absent | §7 requires `docs/evidence/RELEASE-<sha>.md`; no such receipt is in the tree |
| Native harness self-test | Met by a recorded run receipt | `scripts/acceptance.py --self-test` 22/22 at `a2c2b72af4` in `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md` (28/28 at `a1c2463f22`, #2237 P4) |
| Native acceptance map | Met in the delivered head's CI | `scripts/check-parity.py --require-native` runs in `parity.yml` |
| Live native acceptance | Script checked in; recorded run receipt absent | `scripts/acceptance.py --sha ... --base-url` needs the deployed host |
| Workspace suite | Met in the delivered head's CI | the workspace test suite |
| Browser suite | Met in the delivered head's CI | `apps/web/playwright.config.ts` runs in `web.yml` |
| Search relevance | Script checked in; recorded run receipt absent | `cargo test -p conveyor-api --test search_eval -- --ignored` |
| Health and auth surfaces | Script checked in; recorded run receipt absent | the §7 `curl` probes need the deployed host |
| Andon on the new app | Script checked in; recorded run receipt absent | the §7 action probes need the deployed host |
| Coexistence | Script checked in; recorded run receipt absent | `kubectl -n conveyor get deploy,svc` and the old-host probe |
| Rollback drill (15 minutes or less) | Script checked in; recorded run receipt absent | `docs/evidence/S14-rollback-<date>.md` is required; none is in the tree |

## Evidence

- `acceptance/native.toml`, `scripts/acceptance.py` and `.github/workflows/acceptance.yml`; the
  workflow runs on a schedule and on dispatch, not on the merge gate.
- `parity/native.tsv` and `scripts/check-parity.py`; `parity.yml` runs the native map in CI.
- The plan's fixed deployment values: namespace and service `conveyor`, database `conveyor`,
  `conveyor_migrate` owns the schema, `conveyor_runtime` is `NOSUPERUSER NOBYPASSRLS`, host
  `conveyor.nonagentic.ai`, port 8930, realm `conveyor`.
- Statement of Architecture Work and Delivery Contract — live, board-approved; Phase-G compliance
  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework
  packages.

## Open items

None. The open items recorded at the 2026-12-04 decision were closed by the later receipts: former item 1 (V4 release receipt) is delivered by `docs/evidence/RELEASE-fa3f6da2fb350f00c7049eccaa9f2069f14ff692.md` (8 probes PASS, rollback 165 s, `verify-claims.py --claim REL.1` OK); former item 2 (live probes: native acceptance 9/9 contexts and 7/7 probes, health/auth, full andon lifecycle) by `docs/evidence/receipts/2237/RESL.md`; former item 3 (rollback drill) by `docs/evidence/S14-rollback-2026-11-27.md` (3 minutes, inside the 15-minute ceiling); former item 4 (search relevance) by `docs/evidence/receipts/2237/S14-search-eval.md` (recall@5 1.000 vs 0.725, MRR 0.946 vs 0.725); and former item 5 (acceptance self-test) by `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md` (22/22 at `a2c2b72af4`, re-measured 28/28 at `a1c2463f22`). No open item remains for S14.

## Decision

Close the S14 rework project. The independent-deployment code, harness, native map and deployment
shapes are present; the live cutover evidence is not claimed and the absent receipts are recorded
as open items for the release acceptance. The project's rework closure is separate from the go-live
decision, which remains the plan's V4 receipt and timed rollback drill.

Decision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.

## Evidence added 2026-12-14

- Former open item 5 (acceptance self-test receipt) is delivered: `docs/evidence/receipts/2094/RELEASE-a2c2b72af4.md`
  records the `acceptance-self-test` probe **MEASURED** at `a2c2b72af4` (22/22, exit 0), and #2237 P4
  re-measures 28/28 at `a1c2463f22`. The workflow's non-gating schedule is recorded, not open.
- Items 1-4 remain open and are owned by #2237 (S14 live legs: V4 receipt, native/andon/coexistence
  probes, rollback drill, search-eval run).

## Evidence added 2026-12-15

- Former item 1 (V4 release receipt) delivered: `docs/evidence/v4-release-receipt.json` and
  `docs/evidence/RELEASE-fa3f6da2fb350f00c7049eccaa9f2069f14ff692.md`; `release-receipt.py check
  --deployed fa3f6da2fb…` → 8 probes PASS, rollback 165 s; `verify-claims.py --claim REL.1` OK.
- Former item 2 (live probes) delivered: native acceptance
  `python3 -I scripts/acceptance.py --sha fa3f6da2fb… --base-url https://conveyor.nonagentic.ai
  --skip-commands` → `PASS — contexts, probes all proved` (9/9 required contexts, 7/7 probes; the
  manifest was corrected for the live branch protection), health/auth matrix, the full andon
  lifecycle (incident `01a277f9-1b6a-7260-8cce-def0592d8cc5`; approvals
  `01a277fb-3991-7398-88cc-ce4209500797` and `01a27801-b09f-7545-b430-5c746f14b63b`; mitigated
  `2026-12-15T04:44:36Z`, resolved `04:44:41Z`, postmortem `01a27804-5490-738e-8cc9-889f63f47609`;
  assert OK) and the measured coexistence state; receipts
  `docs/evidence/receipts/2237/RESL.md`.
- Former item 3 (rollback drill) delivered: `docs/evidence/S14-rollback-2026-11-27.md`
  (`minutes: 3`; 165 s / 2 m 45 s measured in the executed 2026-11-27 drill, inside the
  15-minute ceiling).
- Former item 4 (search relevance) delivered: `search_eval --ignored` PASS (B recall@5 1.000 vs
  A 0.725; MRR 0.946 vs 0.725); receipt `docs/evidence/receipts/2237/S14-search-eval.md`.
