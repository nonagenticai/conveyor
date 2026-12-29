---
document: ARCH-DATA/closure-review
version: 1
status: prepared
project: ARCH-DATA
category: closure-review
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
artifact_kind: closure-review
phase: G
plateau: capability
---

# ARCH-DATA — Closure review

> **Live state and evidence (read 2026-12-28, after this review was prepared).** The live record carries the approved charter (asset `01a2bbb4-cb86-7d8a-b0c0-78854340dc06`, gate `01a2bbb4-cca0-7cc7-bd83-a88b28cb8b97`), the approved scope, schedule and cost baselines (`01a2bbb4-f7db-79a6-9f2e-493b0dc2f7e2`, `01a2bbb5-24e4-764a-a875-81902e24433f`, `01a2bbb5-388a-7802-b4f5-0a801d5c84bd`), the Architecture Board decision `01a2bdce-948c-74ac-b72a-ee6975a8f48f` on the live delivery contract `01a2bdce-8687-7886-86ef-08d6220d688d` (v2, declaring `architecture.*` enacting actions) and its Phase-G compliance review `01a2bdce-bfbb-7091-8a3b-33a792a6b840` (level consistent). The scenario-run receipt `docs/evidence/rework/ARCH-DATA/scenario-runs.json` records every declared scenario passed (exit 0); its `source_sha`, `recorded_at` and `snapshot.git_sha` are the receipt's own fields. Re-probed against a fresh live snapshot at `01b1dd7993fc49a4d125b12f2fc19f737469fded` (manifest generated 2026-12-28T11:13:06Z): `docs/evidence/rework/ARCH-DATA.json` now records `ARCH-DATA-baseline`, `ARCH-DATA-contract` and `ARCH-DATA-review` as PASS and 6 failures remain (wsjf, demo-credits, artefact-standard, rework, scope-coverage, gate); scope-coverage also reports the scenario-run receipt recorded at snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8` as stale for this snapshot. The receipt is regenerated once at the final head. The WBS work packages stay open until PR #4338 merges: work-package acceptance needs the merged PR number and merge SHA. The closure gate stays closed: tranche 0 is planned and the tranche exit gate requires every tranche-0 member receipt green at the head sha. Recommendation unchanged: do not close. Evidence: `docs/evidence/architecture-buildout/arch-closure-2026-12-28/`.


Prepared from the live record read through `conveyor-ctl` on 2026-12-28 and the committed
acceptance receipt. This review is **honest about what is not met**: ARCH-DATA is not closeable.

## Project state (as read before the live acts; superseded by the live state note above)

| Fact | Value |
|---|---|
| Live project row | `01a29282-637c-76e6-8ce2-c2f8c39a71f4` — `ARCH-DATA`, status `active`, version 4, tranche 0, ADM phase c, `measured_status: proposed` |
| Capability / requirements | C-22 Data architecture and ownership; CON-05, CON-07, RQ-10, RQ-14 |
| Declared outputs | 18 (`a3-remediation-plan.json`) |
| Plan | `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`; A3 `docs/plans/architecture/a3-remediation-plan.json` |
| Acceptance manifest | `acceptance/programme/ARCH-DATA.toml` (5 scenarios, 12 checks) |
| Receipt | `docs/evidence/rework/ARCH-DATA/scenario-runs.json` (5/5 passed, exit 0) |

## Gates — what is met and what is not (as read before the live acts; superseded by the live state note above)

| Gate | Status | Live evidence |
|---|---|---|
| Behavioural scenarios `ARCHDATA.1`–`ARCHDATA.5` | **MET** | receipt 5/5 passed, exit 0, snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8` |
| Mandatory `data_entity_catalog` approved | **MET** | `01a2ab4b-8eed-7063-910e-c3a939ed7148`, approved 2026-12-25 (plus 3 approved diagrams) |
| Approved scope baseline | **NOT MET** | `pm.get` returns `baselines: []`, `gates: []`, `charter_asset_id: null` |
| Approved contract | **NOT MET** | contract `01a2b65a-92f6-77ab-ab49-c9a7f39eaacb` is `draft`, `approval_id: null`; no `delivery_contract` row |
| Phase-G compliance review | **NOT MET** | `architecture.reviews_list` returns `items: []` |
| WBS accepted | **NOT MET** | 16 live WBS nodes all `open`, WSJF inputs unscored |
| Closure gate | **NOT MET** | `pm.get` `gates: []`; project row remains `active` |
| Declared outputs published | **NOT MET** | 18 outputs are draft/prepared in this pack |

The scenario gate is proved; the governance gates (baseline, contract, Phase-G review, WBS
acceptance, closure gate) are not. Closing ARCH-DATA on the five passing scenarios alone would
overstate the record.

## Outcome vs acceptance

| Work package | Anchor | State | Gate |
|---|---|---|---|
| WP0 — architecture contract and scope baseline | #3863 (OPEN) | not accepted | contract draft; baseline absent |
| WP1 — Tenant provisioning outside conveyor (CON-05) | #3864 (OPEN) | not accepted | `ARCHDATA.4` passes; contract/baseline absent |
| WP2 — One service = one database = one database user (CON-07) | #3865 (OPEN) | not accepted | `ARCHDATA.3`, `ARCHDATA.4` pass; contract/baseline absent |
| WP3 — Tenant policy rows over code (RQ-10) | #3866 (OPEN) | not accepted | `ARCHDATA.2` passes; contract/baseline absent |
| WP4 — Tenant isolation structural (RQ-14) | #3867 (OPEN) | not accepted | `ARCHDATA.1`, `ARCHDATA.5` pass; contract/baseline absent |

## Open items

The tracked work-package anchors, all OPEN:

- **#3863** — WP0 architecture contract and scope baseline (`wp:1836d29b-7d81-5ad6-8ba6-e1a16bbdaded`)
- **#3864** — WP1 Tenant provisioning outside conveyor (CON-05) (`wp:02dad2e7-fabe-58f9-91e9-58fa3b59842b`)
- **#3865** — WP2 One service = one database = one database user (CON-07) (`wp:e82596a8-89aa-5e6e-badd-ffc4e30465b7`)
- **#3866** — WP3 Tenant policy rows over code (RQ-10) (`wp:195a158a-bec8-5a58-bb4b-8bb57b78bbd6`)
- **#3867** — WP4 Tenant isolation structural (RQ-14) (`wp:004a6bf0-9401-5193-81e5-c2bd4757830c`)

Open acts: approve the SoAW contract (distinct approver, Board decision); record a delivery
contract; approve the scope baseline (requires the charter gate and a card per work_package);
record the Phase-G compliance review; accept the five work packages; publish the 18 declared
outputs. CR-A4-01 owner acceptance is unsigned (`docs/plans/architecture/a4-acceptance-dossier.md`).

## Recommendation

**Do not close ARCH-DATA; keep the live project row `active`.** The five scenarios are proved and
the mandatory catalogue artefact is approved, but the project has no approved contract, no approved
scope baseline, no Phase-G review, no accepted WBS and no closure gate. Closure is blocked on the
open items above (#3863–#3867).

## Sign-off

Roles only; no signature is manufactured here.

| Role | Decision | Date | Live reference |
|---|---|---|---|
| programme-manager (preparer) | prepared this review from the live record and the receipt; does not approve | 2026-12-28 | this output; receipt `docs/evidence/rework/ARCH-DATA/scenario-runs.json` |
| Owner / SRO | not recorded — no approval claimed | — | live project row `01a29282-637c-76e6-8ce2-c2f8c39a71f4` (`active`) |
| Architecture Board | contract draft only; no approval, no review recorded | — | `architecture.contracts_list`; `architecture.reviews_list` `items: []` |
| Quality-manager | closure evidence read back; open items #3863–#3867 | — | `acceptance/programme/ARCH-DATA.toml`; `docs/plans/ARCH-DATA/evidence.md` |

## Links

Pack: `docs/plans/ARCH-DATA/`. Manifest: `acceptance/programme/ARCH-DATA.toml`. Receipt:
`docs/evidence/rework/ARCH-DATA/scenario-runs.json`. Plan:
`docs/plans/architecture/a3-remediation-plan.json`. Review:
`docs/plans/architecture/data-architecture-review.md`.
