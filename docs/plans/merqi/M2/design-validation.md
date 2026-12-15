---
document: merqi/M2-design-validation
version: 1
status: draft
project: M2
category: architecture-design
owner: quality-manager
reviewer: SRO
review_date: 2027-01-15
---

# M2 — design validation

## 1. Rule

The builder never validates its own design. A fresh agent that did not write the pack runs the
checks below and records its verdict here; the owner's D6 implementation decision follows the
verdict, and no session writes that decision.

## 2. The validation matrix

| # | Claim to verify | Check | Result |
|---|---|---|---|
| V1 | every M1 row has exactly one family owner and one destination | `python3 -I scripts/ci/check-m2-coverage.py` (183 rows) | PASS — exit 0; 183 rows (17+140+5+21); families 108/35/7/7 |
| V2 | the capability map's counts match the M1 source | the script's printed counts against `M1/procedure-inventory.md` §5 | PASS — the script's counts equal `capability-map.md` §2 and M1 §5 |
| V3 | the architecture contract names the flows, aggregates, actions, modules, integrations, tools, licence gates and the budget | read `architecture-design.md` §2–§5 against `M0/briefs/M2-target-architecture.md` M2.1 | PASS (live) — `delivery_contract` `01a26100-44bd-70f7-bd43-3d1701600ed8` v2, status `live`, read back with `architecture.contracts_get`; Board decision `01a26100-5124-79b6-92ca-b57568c73da5` on `conveyor-architecture-board` under the standing delegation `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`, recorded as a `rule` decision; approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (conveyor-approver, distinct from the requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc`); the body names the five flows, the nine aggregates, the action families and 13 gap units, the eight modules, the four integrations, the tools, the licence gates, the D9 budget (`enforce_run_budget`) and the run-lifecycle mapping |
| V4 | the artefacts are typed and the model lifecycle is named | `python3 -I scripts/ci/check-modelling-skills.py --plan docs/plans/merqi/M2/architecture-design.md --require-model` | PASS — `plan docs/plans/merqi/M2/architecture-design.md: ok`; live artefacts: matrix `01a260fa-6e53-704a-96ce-2d3ef382b150` (183 entries), orchestration diagram `01a260fd-7e99-7e6a-972b-7f098c56d620` with document `01a260fd-582d-7168-bad5-525aaef11cfe`, client-surface diagram `01a260ff-f65e-77ad-a04d-a9a341eeb1d9` with document `01a260ff-cf3b-7450-ab0e-2c6e1953c2d0`; both models validated (`conveyor-archimate-3.2-v1`, status `ok`) and published; each render's `graph_hash` equals its published revision's `content_hash` |
| V5 | every capability screen names an existing destination | read `client-surface-map.md` §2 against `apps/web/src/screens/`; no new walk room (D5) | PASS — every named screen file and route exists (`apps/web/src/app.rs`, `screens/*`); no new walk room |
| V6 | the input-only posture holds | read `dependency-decisions.md` against D4; no runtime dependency on sales/marketing/growth/Twenty | PASS — the input-only posture holds; no such runtime dependency |
| V7 | orchestration maps onto existing primitives with no second scheduler | read `orchestration-design.md` §2; every w2v lifecycle operation is a primitive or a named gap unit | PASS — 10/10 lifecycle operations mapped; the named primitives (`runs.cancel|nudge`, `process_runs.start`, `knowledge.query`) exist; the gaps are named |
| V8 | the BYO model is the owner's decision | read `orchestration-design.md` §5 and `procedure-conversion-design.md`; every GPU service always registered, owner URLs, vlm/ocr, video dialect, live video NOT-RUN | PASS — the 2026-12-10 owner decision is cited; every GPU service BYO; vlm/ocr gap owned by #2106; video dialect recorded; live video NOT-RUN |
| V9 | no private reference, credential or invented count enters the pack | `scripts/ci/no-private-refs.sh`-equivalent read of the pack; every count traced to a command | PASS — `no-private-refs.sh` exit 0 (18,902 files, 45 allowlisted); counts trace to the script, M1, the action dump and the blueprints |
| V10 | the programme registration is correct | `cargo-guard.py nextest run -p conveyor-store --test seed_programme --test seed_runnability`; `node docs/design/scripts/check-coverage.cjs`; `build-docs.py --check` | PASS — the seed run is green (57 created / 56 projects); the M2 row is A/definition, tranche 14, issue #2104. The design-pack half was subsequently measured with a fully fetched pack (`build-design-pack.sh` EXIT=0, `design-pack-live` 0ea8539979) and the refreshed registry (`issues.json` 1053 issues): `check-coverage.cjs` exit 0 (56 projects, 49 invoked actions resolve), `build-docs.py --check` exit 0 (1252 sources, 0 failures), `check-output-standard.py` exit 0, `check-m2-coverage.py` exit 0. Re-measured at the merged head `494718c381` (origin/main@`30022075ce`): `no-private-refs.sh` exit 0 (19,036 tracked files, 45 allowlisted); `build-docs.py --check` exit 0 (1,256 sources, 0 failures); `check-coverage.cjs` exit 0 (56 projects, 49 invoked actions resolve); `check-output-standard.py` exit 0 (12 classes, 86 categories). The PR's design-pack CI remains the final gate |

## 3. The verdict

**PASS (YES)** — a fresh `validator-deep` run (2026-12-10, read-only, independent of the pack's
author) found all executable gates green: the coverage partition, the modelling check, the issue
contract and DoR, the live contract and its distinct approver, the three typed artefacts with
their published renders and realization links, the client-surface map, the input-only posture,
the lifecycle mapping, the BYO model and the privacy scan. **CANNOT ASSESS**: V10's design-pack CI
half (no PR yet) and the published revision's raw `content_hash` row (inferred from the
validation hash and the publish ordering). The design-pack half of V10 was subsequently measured
green with the fetched pack and the refreshed registry (see the V10 row); the PR's design-pack CI
remains the final gate.

The owner's D6 implementation decision follows this verdict and remains the owner's; no session
writes it.
