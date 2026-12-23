---
document: architecture-buildout/phase-g-compliance-coverage
version: 1
status: prepared-live-pending
category: evidence-pack
owner: programme-architect
reviewer: programme owner / Architecture Board
review_date: 2027-01-15
---

# Phase-G compliance-review coverage — prepared evidence and decision pack (conveyor#3185)

**Status: prepared, live-pending.** P1 re-measured the live record **read-only** on 2026-12-22
(tenant `nonagentic`); P2 and P3 are prepared live-act plans only.

- **P1 is a read-only measurement.** Only `SELECT`s ran (on the PostgreSQL 19 primary database
  `conveyor` via the cluster control plane); no INSERT, UPDATE, DELETE, DDL or migration ran.
  The measured counts below are current at 2026-12-22T10:27Z and replace the 2026-12-16 study
  as the working scope.
- **No live write is claimed.** No architecture contract, compliance review, waiver, project
  meta or owner/approval/signature row was written by this pack. P2 and P3 live acts remain
  `live-pending` in [`prepared-live-acts.md`](prepared-live-acts.md).
- **No owner, approver or signature row is written.** The programme owner / SRO and the
  Architecture Board decide the distinct reviewer/approver and the disposition for each row.
- **The 2026-12-16 study is historical only, not current.** The baseline in
  `governance-baseline.md` §7 and `ARCHITECTURE-VISION.md` §3 G-07 (173 reviews covering 51 of
  151 live contracts; 100 live contracts without a review; 20 of 73 projects without a live
  contract) is quoted below only as the historical comparison.
- **No contract, status, review level, waiver, owner or reason is invented.**
- **Privacy redaction (2026-12-22).** Host addresses, the operator SSH key path and node
  names in `evidence.json` are replaced with role aliases (the control-plane node); counts,
  queries, results and named rows are unchanged.

Machine-readable evidence: [`evidence.json`](evidence.json) (all counts, the exact queries and
results, and all 100 named uncovered contracts and 73 named projects without a live contract).
Prepared live-act tables: [`prepared-live-acts.md`](prepared-live-acts.md).

## 1. P1 — live measurement (2026-12-22, read-only)

**Method.** Read-only `SELECT`s executed on the cluster control plane against the PostgreSQL 19
primary database `conveyor` (`sudo -u postgres psql -d conveyor -At -F '|' -c "<sql>"`), tenant
`nonagentic` (`01a1cf6d-23af-7e0e-8b07-89c8f06bafb4`), read at 2026-12-22T10:27:11Z. The
deployed conveyor image was
`ghcr.io/nonagenticai/conveyor:latest@sha256:62c8eba5b80fd031fc17fe65f6d3aff53839da14bb5f3aa088f59287770454b5`
(2/2 replicas). A single read-only action invocation (`architecture.contracts_list`, effect
`read`) confirmed the deployed pod serves reads; every count below comes from the SELECT
queries recorded verbatim in `evidence.json` `p1_measurement.queries` (Q1–Q15). No live write,
migration or mutation ran.

| Metric | Historical 2026-12-16 study (NOT current) | Current measured 2026-12-22 |
|---|---:|---:|
| Live contracts | 151 | **153** |
| Compliance reviews (rows) | 173 | **175** |
| Live contracts with a compliance review | 51 | **53** |
| Live contracts without a compliance review | 100 | **100** |
| Projects | 73 | **127** |
| Projects with a live contract | 53 | **54** |
| Projects without a live contract | 20 | **73** |
| Waivers (rows) | — | **0** |
| Self-reviews (reviewed_by = requested_by) | — | **0** |

The uncovered-contract count happens to be 100 again, but on a different measured base: 153
live contracts (not 151) and 53 covered (not 51), with 175 reviews (not 173). The project base
moved from 73 to 127 (54 with a live contract, 73 without). No 2026-12-16 number is claimed
current; every current number is backed by a recorded query and result in `evidence.json`.

### Breakdowns (measured 2026-12-22)

| Dimension | Counts |
|---|---|
| Live contracts by kind | `delivery_contract` 54 · `statement_of_architecture_work` 53 · `statement_of_intent` 41 · `request_for_architecture` 5 |
| Uncovered live contracts by kind | `statement_of_architecture_work` 53 · `statement_of_intent` 41 · `request_for_architecture` 5 · `delivery_contract` 1 |
| Uncovered live contracts by phase_code | `a` 98 · `f` 1 · `h` 1 |
| Compliance review levels | `compliant` 128 · `consistent` 40 · `conformant` 4 · `non_conformant` 3 |
| Contracts by status | live 153 · superseded 169 · draft 1 (total 323) |
| Projects by status (total / with live / without live) | active 81 / 45 / 36 · closed 33 / 8 / 25 · archived 9 / 0 / 9 · draft 2 / 0 / 2 · paused 2 / 1 / 1 |
| Projects by `meta.adm_phase` | G 55 · none 50 · A 12 · Preliminary 8 · B 1 · C 1 |
| Projects by programme | conveyor buildout `01a1d039-0d24-7d16-ae52-4841e96ccfac` 80 · none 47 |

The 100 uncovered live contracts span 54 distinct projects; 99 were requested by
`01a1cf1e-09dd-7580-99cc-de395f3e86cc` and 1 by `01a1e607-17d9-77d3-98d3-a43a87c4633d`;
all 100 have a recorded `approved_by` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), 0 have a
recorded requester missing, and 0 are self-reviewed.

### Named uncovered live contracts (100, grouped by project — full rows in `evidence.json`)

The evidence names every uncovered contract with its id, project id/key, kind, phase_code,
title, requested_by, approved_by and created_at in `p1_measurement.named_uncovered_live_contracts`.


- **DESIGN-PUBLISH** (3): `01a23cf3-caea-7b0c-b957-365c4f4fd3d6` (statement_of_architecture_work, phase `a`); `01a23f92-1c67-7c9b-bb7a-bdd3c16da97d` (statement_of_intent, phase `a`); `01a23f9b-f0d8-7949-9494-33ba46b79ad1` (request_for_architecture, phase `a`)
- **GEMBA-WALK** (3): `01a21bf7-f6f5-7a41-a88e-12389b89b42d` (statement_of_architecture_work, phase `a`); `01a23f9c-1287-7b8d-96de-30d0d1dec72b` (request_for_architecture, phase `a`); `01a23fac-e2f6-7824-bc1a-0cd48861ed68` (statement_of_intent, phase `a`)
- **M2** (1): `01a26100-44bd-70f7-bd43-3d1701600ed8` (delivery_contract, phase `f`)
- **P0** (3): `01a23cf4-6750-7c1c-9f1e-e312f5c5b7ac` (statement_of_architecture_work, phase `a`); `01a23f92-3dd3-707f-927e-4f99cc428910` (statement_of_intent, phase `a`); `01a23f9c-35cd-7740-97bd-85da39b0fb49` (request_for_architecture, phase `a`)
- **PLATFORM** (3): `01a23cf5-0256-7548-88cf-6c03bdbea11c` (statement_of_architecture_work, phase `a`); `01a23f92-5f6f-789a-96d0-8404d3f7a57c` (statement_of_intent, phase `a`); `01a23f9c-582b-7f49-8654-07c1f9c09a01` (request_for_architecture, phase `a`)
- **S00** (2): `01a23cf5-a03d-759a-b91f-cb8bd2abf1ec` (statement_of_architecture_work, phase `a`); `01a23f92-82ce-70e8-a0fb-97473969e789` (statement_of_intent, phase `a`)
- **S01** (2): `01a23cf6-78c8-737e-978d-f8504937ee40` (statement_of_architecture_work, phase `a`); `01a23f91-c19f-7a69-89b2-a7c098ec2cd7` (statement_of_intent, phase `a`)
- **S02** (2): `01a23cf7-1477-7d3f-a639-e666accc6ee6` (statement_of_architecture_work, phase `a`); `01a23f92-a685-77f9-916b-ffe7399b2a51` (statement_of_intent, phase `a`)
- **S03** (2): `01a23cf7-af02-707d-a640-03a588d3e851` (statement_of_architecture_work, phase `a`); `01a23f92-c9de-735b-bf88-a78d55b2ccb4` (statement_of_intent, phase `a`)
- **S04** (2): `01a23cf8-4f47-7b2e-843b-f3d3a9387052` (statement_of_architecture_work, phase `a`); `01a23f92-ec7e-782e-9536-c9e6ebf18c2c` (statement_of_intent, phase `a`)
- **S05** (2): `01a23cf8-f019-754c-8c33-d470ffab35cb` (statement_of_architecture_work, phase `a`); `01a23f93-0daa-7c78-a4c3-cbf4c569c5e3` (statement_of_intent, phase `a`)
- **S06** (2): `01a23cf9-8be4-75d1-a738-a3c29038b0ca` (statement_of_architecture_work, phase `a`); `01a23f93-2fea-7f71-ad44-9d9bba6fe912` (statement_of_intent, phase `a`)
- **S06b** (2): `01a23cfa-39c3-7f48-a7ad-e7c4239b80a9` (statement_of_architecture_work, phase `a`); `01a23f93-5209-760c-a9a7-04b4af3a465e` (statement_of_intent, phase `a`)
- **S06c** (2): `01a23cfb-0962-7ba1-8cb1-68d5dc5e236d` (statement_of_architecture_work, phase `a`); `01a23f93-7483-79ff-9793-b057b57554bc` (statement_of_intent, phase `a`)
- **S06d** (2): `01a23cfb-adf3-7893-9654-a4793b52fa33` (statement_of_architecture_work, phase `a`); `01a23f93-97db-76c6-bf6c-17e8165ac0c8` (statement_of_intent, phase `a`)
- **S07** (2): `01a23cfc-4465-7877-b5aa-12a0d50b8ae7` (statement_of_architecture_work, phase `a`); `01a23f93-b9bb-7ed5-9416-38264ba86384` (statement_of_intent, phase `a`)
- **S08** (2): `01a23cfc-dbe8-715f-a5a4-5542b4190f49` (statement_of_architecture_work, phase `a`); `01a23f93-da5c-7917-b942-bba28d3bbfb3` (statement_of_intent, phase `a`)
- **S09** (2): `01a23cfd-7779-7126-984f-67a959c17105` (statement_of_architecture_work, phase `a`); `01a23f93-fcd6-7bb3-8c27-e48942b63c77` (statement_of_intent, phase `a`)
- **S10** (2): `01a23cfe-150f-732c-8205-c21c9478ed9a` (statement_of_architecture_work, phase `a`); `01a23f94-1eb2-73d2-8cdf-d0089b6d3462` (statement_of_intent, phase `a`)
- **S11** (2): `01a23cfe-ac60-7dd3-afd2-5f75864eb34e` (statement_of_architecture_work, phase `a`); `01a23f94-40ff-76e2-b679-f5f3f90d6d20` (statement_of_intent, phase `a`)
- **S12** (1): `01a23cff-483b-769c-b08c-2897a1a6ffae` (statement_of_architecture_work, phase `a`)
- **S13** (2): `01a23d00-7483-723e-873b-50fe0c861326` (statement_of_architecture_work, phase `a`); `01a23f94-64f6-7a30-b941-ce3b56db47ac` (statement_of_intent, phase `a`)
- **S14** (1): `01a23d01-0c68-7c8a-a338-86abf9828fbe` (statement_of_architecture_work, phase `a`)
- **S15** (2): `01a23d01-a682-7bd4-885f-b497e50ffb15` (statement_of_architecture_work, phase `a`); `01a23f94-86ab-7db5-9744-417db7c75c0b` (statement_of_intent, phase `a`)
- **S16** (2): `01a23d02-3e5c-7827-9923-3af83d87f2c1` (statement_of_architecture_work, phase `a`); `01a23f94-aa79-7b0c-80ba-1585d8e96750` (statement_of_intent, phase `a`)
- **S17** (2): `01a23d02-d4c0-77a1-8c90-c06d4c49530b` (statement_of_architecture_work, phase `a`); `01a23f94-cbc7-7b0a-91c5-0e8c31ec4926` (statement_of_intent, phase `a`)
- **S18** (1): `01a23d03-7478-7739-b63d-a20ed78f7db4` (statement_of_architecture_work, phase `a`)
- **S19** (2): `01a23d04-14bb-7770-9346-b8dd7e7fe874` (statement_of_architecture_work, phase `a`); `01a23f94-ef4c-7c60-9b93-09d1e5796a5d` (statement_of_intent, phase `a`)
- **S20** (1): `01a23d04-aeaa-7e61-ab5f-3e1630237aca` (statement_of_architecture_work, phase `a`)
- **S21** (1): `01a23d05-48e6-7001-bfc1-a32c176646eb` (statement_of_architecture_work, phase `a`)
- **SPEC-V2** (3): `01a23d05-e2bc-7f13-b1b3-d0aac24f9903` (statement_of_architecture_work, phase `a`); `01a23f95-1228-777f-a3c7-34a29fe1aae6` (statement_of_intent, phase `a`); `01a23f9c-79ec-72e5-9f4a-18f249e2d8b6` (request_for_architecture, phase `a`)
- **T0** (2): `01a23d06-7e49-7ee0-9b10-e2283af0f106` (statement_of_architecture_work, phase `a`); `01a23f95-33fe-7fad-81fe-a864c8256aae` (statement_of_intent, phase `a`)
- **T1** (2): `01a23ac1-3973-7b09-961e-0acb53a86e47` (statement_of_architecture_work, phase `a`); `01a23f95-56ae-7ea5-86ef-9c41f936b130` (statement_of_intent, phase `a`)
- **T10** (2): `01a23ac4-7142-71e8-a5d1-8220d43b757a` (statement_of_architecture_work, phase `a`); `01a23f95-7848-7f71-8e17-6b6fb89f8c09` (statement_of_intent, phase `a`)
- **T11** (2): `01a23ac4-a7f1-7c89-a2da-3c766ad98b7e` (statement_of_architecture_work, phase `a`); `01a23f95-9aec-7b9f-a5a5-cbaec13073ac` (statement_of_intent, phase `a`)
- **T12** (1): `01a23ac7-4d8b-7b79-982c-45cdc478bd95` (statement_of_architecture_work, phase `a`)
- **T13** (2): `01a22320-e5d3-7e0e-a975-56917c1f7ba6` (statement_of_intent, phase `h`); `01a23ac5-23eb-7fda-a65b-0a32e8b9c57e` (statement_of_architecture_work, phase `a`)
- **T14** (2): `01a23ac5-5a4f-76ce-a3b7-444b6ec94268` (statement_of_architecture_work, phase `a`); `01a23f95-be06-7c0f-bbdf-c491e2307471` (statement_of_intent, phase `a`)
- **T15** (1): `01a23ac5-d458-763b-8c50-5094d0e3d068` (statement_of_architecture_work, phase `a`)
- **T16** (2): `01a23ac6-5199-70ed-9a53-7dcf261165aa` (statement_of_architecture_work, phase `a`); `01a23f95-df94-7641-941a-aa778a552fe8` (statement_of_intent, phase `a`)
- **T17** (2): `01a23ac6-ce65-7ad2-9531-f21d3caf8390` (statement_of_architecture_work, phase `a`); `01a23f95-ff9f-7023-957e-0be810737f0e` (statement_of_intent, phase `a`)
- **T18** (2): `01a23d07-1bb2-75b7-80d2-baa21214b0b0` (statement_of_architecture_work, phase `a`); `01a23f96-1f16-7c21-a69c-1d6228f57280` (statement_of_intent, phase `a`)
- **T19** (2): `01a23d07-b22f-7b87-8622-80299c6f4c8c` (statement_of_architecture_work, phase `a`); `01a23f96-41b6-712d-a367-7f5503e57718` (statement_of_intent, phase `a`)
- **T19F** (2): `01a23d08-9287-7d14-a939-e97f9638d745` (statement_of_architecture_work, phase `a`); `01a23f96-6499-7e59-ab04-b215131dedb8` (statement_of_intent, phase `a`)
- **T2** (2): `01a23ac1-e3ff-73d2-9cac-04a95a0d60dc` (statement_of_architecture_work, phase `a`); `01a23f96-86f6-77cc-a589-8dc6afc9525d` (statement_of_intent, phase `a`)
- **T20** (1): `01a25037-4b8c-7bbf-894f-a9a2f92bd3e3` (statement_of_architecture_work, phase `a`)
- **T3** (2): `01a23ac2-1737-7367-a05b-fffe9a42914f` (statement_of_architecture_work, phase `a`); `01a23f96-a892-7dbd-ad37-7e342ee1e5f6` (statement_of_intent, phase `a`)
- **T4** (2): `01a23ac2-4c2b-7310-a9ca-a1017842e78f` (statement_of_architecture_work, phase `a`); `01a23f96-cb00-7fec-9db4-60f72020c2d4` (statement_of_intent, phase `a`)
- **T5** (1): `01a23ac2-8314-742e-bbdf-d53c45a76ceb` (statement_of_architecture_work, phase `a`)
- **T6** (1): `01a23ac2-fdc6-77ed-aeff-174b6f7f7b79` (statement_of_architecture_work, phase `a`)
- **T7** (2): `01a23ac3-799a-75d9-908d-20a02759e99d` (statement_of_architecture_work, phase `a`); `01a23f96-edfa-76e4-81e1-ac86663cb848` (statement_of_intent, phase `a`)
- **T8** (1): `01a23ac3-f56d-7453-bf25-812875e3a7c2` (statement_of_architecture_work, phase `a`)
- **T9** (2): `01a23ac8-f466-7c91-8880-dcf54d7fde9c` (statement_of_architecture_work, phase `a`); `01a23f97-0fd8-7728-90b7-d8654089a521` (statement_of_intent, phase `a`)
- **m5t** (1): `01a25012-a693-774d-b5e4-13c7921f1ce0` (statement_of_architecture_work, phase `a`)

### Named projects without a live contract (73 — full rows in `evidence.json`)

The evidence names every project with its id, key, name, status, adm_phase, tranche,
programme_id and project_type_code in `p1_measurement.named_projects_without_live_contract`.
The planned P3 path for each is in §3 and `prepared-live-acts.md`.

| Project key | Status | adm_phase | P3 plan path |
|---|---|---|---|

| `160-P3-PROOF-TENANT-INFERENCE-EN` | closed | — | `record_explicit_reason_no_live_contract_required` |
| `2011-MODEL-ARTEFACTS-A-PLACED-VI` | active | — | `record_explicit_reason_no_live_contract_required` |
| `2012-THE-STALE-ENTITLEMENT-REFUS` | active | — | `record_explicit_reason_no_live_contract_required` |
| `2013-THE-RESEARCHER-TOOL-SCHEMAS` | active | — | `record_explicit_reason_no_live_contract_required` |
| `2014-APPROVED-UML-CLASS-AND-SEQU` | active | — | `record_explicit_reason_no_live_contract_required` |
| `A1` | closed | G | `record_explicit_reason_no_live_contract_required` |
| `A5-ENGINE-PROOF-2026-11-19` | closed | — | `record_explicit_reason_no_live_contract_required` |
| `A5-ENGINE-PROOF-2026-11-19B` | closed | — | `record_explicit_reason_no_live_contract_required` |
| `A5-ENGINE-PROOF-2026-11-19C` | closed | — | `record_explicit_reason_no_live_contract_required` |
| `A5-ENGINE-PROOF-2026-11-19D` | closed | — | `record_explicit_reason_no_live_contract_required` |
| `A5-THROWAWAY-ENGINE-PROOF-2026-1` | closed | — | `record_explicit_reason_no_live_contract_required` |
| `AAA-DEPLOYED-PROOF-1795025388213` | archived | — | `record_explicit_reason_no_live_contract_required` |
| `AAA-DEPLOYED-PROOF-1795025418946` | archived | — | `record_explicit_reason_no_live_contract_required` |
| `AAA-DEPLOYED-PROOF-1795025524027` | archived | — | `record_explicit_reason_no_live_contract_required` |
| `AAA-DEPLOYED-PROOF-1795025663574` | archived | — | `record_explicit_reason_no_live_contract_required` |
| `AAA-SELF-GATE-LIVE-1795034606734` | archived | — | `record_explicit_reason_no_live_contract_required` |
| `AAA-SELF-GATE-LIVE-1795035936153` | archived | — | `record_explicit_reason_no_live_contract_required` |
| `AAA-SELF-GATE-LIVE-1795036000652` | archived | — | `record_explicit_reason_no_live_contract_required` |
| `AAA-UI-DEBUG-1795073773480` | closed | — | `record_explicit_reason_no_live_contract_required` |
| `AAA-UI-PROOF-285-2026-11-19T07-3` | closed | — | `record_explicit_reason_no_live_contract_required` |
| `AAA-UI-PROOF-285-2026-11-19T07-3-2` | active | — | `record_explicit_reason_no_live_contract_required` |
| `AAA-UI-PROOF-285-2026-11-19T07-4` | active | — | `record_explicit_reason_no_live_contract_required` |
| `ARCH-BIZ` | active | B | `record_explicit_reason_no_live_contract_required` |
| `ARCH-DATA` | active | C | `record_explicit_reason_no_live_contract_required` |
| `ARCH-MODEL` | active | A | `request_and_approve_contract` |
| `ARCH-PRELIM` | active | Preliminary | `record_explicit_reason_no_live_contract_required` |
| `ARCH-PRINCIPLES` | active | Preliminary | `record_explicit_reason_no_live_contract_required` |
| `ASSET` | active | G | `request_and_approve_contract` |
| `BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING` | active | — | `record_explicit_reason_no_live_contract_required` |
| `BLOG-PROGRAMME` | draft | — | `record_explicit_reason_no_live_contract_required` |
| `C1` | active | G | `request_and_approve_contract` |
| `C2` | active | G | `request_and_approve_contract` |
| `CODING-DRILL` | active | — | `record_explicit_reason_no_live_contract_required` |
| `CONTENT` | active | A | `request_and_approve_contract` |
| `CONVEYOR-1921-SRE-GRANT-PROBE` | closed | — | `record_explicit_reason_no_live_contract_required` |
| `CONVEYOR-837-ENGINE-DERIVED-UNIT` | active | — | `record_explicit_reason_no_live_contract_required` |
| `ENGINE-PROOF-20261117` | closed | — | `record_explicit_reason_no_live_contract_required` |
| `ENGINE-PROOF-20261118` | closed | — | `record_explicit_reason_no_live_contract_required` |
| `M0` | active | Preliminary | `record_explicit_reason_no_live_contract_required` |
| `M1` | closed | A | `record_explicit_reason_no_live_contract_required` |
| `M3` | active | A | `request_and_approve_contract` |
| `M4` | active | A | `request_and_approve_contract` |
| `M5A` | active | A | `request_and_approve_contract` |
| `M5B` | active | A | `request_and_approve_contract` |
| `M5C` | active | A | `request_and_approve_contract` |
| `M5T` | active | G | `request_and_approve_contract` |
| `M5V` | active | G | `request_and_approve_contract` |
| `M5V-VIDEO-EDITING-STUDIO-MULTI-T` | active | — | `record_explicit_reason_no_live_contract_required` |
| `M6` | paused | A | `request_and_approve_contract` |
| `M7` | draft | G | `request_and_approve_contract` |
| `M8` | active | A | `request_and_approve_contract` |
| `OPS171PROOF` | closed | — | `record_explicit_reason_no_live_contract_required` |
| `PROBE-IT-1795073694758` | closed | — | `record_explicit_reason_no_live_contract_required` |
| `PROBE-IT-1795073714699` | closed | — | `record_explicit_reason_no_live_contract_required` |
| `S06a` | archived | G | `record_explicit_reason_no_live_contract_required` |
| `SKILL-PROOF-20261116` | closed | — | `record_explicit_reason_no_live_contract_required` |
| `SOP-PROOF-20261117` | closed | — | `record_explicit_reason_no_live_contract_required` |
| `SOP-PROOF2-20261117` | closed | — | `record_explicit_reason_no_live_contract_required` |
| `SOP-PROOF3-20261117` | closed | — | `record_explicit_reason_no_live_contract_required` |
| `SOP-PROOF4-20261117` | closed | — | `record_explicit_reason_no_live_contract_required` |
| `SOP-PROOF5-20261117` | closed | — | `record_explicit_reason_no_live_contract_required` |
| `SOP-PROOF6-20261117` | closed | — | `record_explicit_reason_no_live_contract_required` |
| `T14-PROOF` | active | — | `record_explicit_reason_no_live_contract_required` |
| `T6-PRODUCTION-DEPLOY-DRILL-3136` | active | — | `record_explicit_reason_no_live_contract_required` |
| `T6-PRODUCTION-ROLLBACK-DRILL-313` | active | — | `record_explicit_reason_no_live_contract_required` |
| `T9-ART-13-LIVE-PROOF-20261210T20` | archived | — | `record_explicit_reason_no_live_contract_required` |
| `U2PROOF` | closed | — | `record_explicit_reason_no_live_contract_required` |
| `UI-PROOF-2026-11-19T07-34-179507` | closed | — | `record_explicit_reason_no_live_contract_required` |
| `W1` | active | A | `request_and_approve_contract` |
| `WEBSITE-PROSPECTS` | active | — | `record_explicit_reason_no_live_contract_required` |
| `benchmark-01a24c7d-3f5a-791f-85f5-f3bf78dc3c43` | active | — | `record_explicit_reason_no_live_contract_required` |
| `benchmark-01a24cd5-36a4-7a84-a63e-83c40442927f` | active | — | `record_explicit_reason_no_live_contract_required` |
| `dev-1565` | active | — | `record_explicit_reason_no_live_contract_required` |

## 2. P2 — prepared review/disposition plan (live-pending)

**Scope.** All 100 live contracts measured without
a compliance review. Each needs a compliance review recorded through
`architecture.reviews_record` by an actor other than the contract's requester, or an owned
disposition (waiver or closed/superseded with a recorded reason). **No live action has been
invoked; no live-write claim is made.**

| Existing action | Source | Rule |
|---|---|---|
| `architecture.reviews_record` | `crates/actions/src/architecture.rs:2487` | One compliance level (`irrelevant`/`consistent`/`compliant`/`conformant`/`fully_conformant`/`non_conformant`) and evidence, `delegation_ref` required. `reviewed_by = acting actor`. **Refuses `409 requester_is_reviewer` when the actor is the contract's requester** (`:2507-2516`): the reviewer must be distinct from `contract.requested_by`. |
| `architecture.reviews_waive` | `crates/actions/src/architecture.rs:2906` | Waiver attaches to an existing compliance review (`review_id`), so the waiver path starts with a recorded review. Requires accepting **owner** (`owner_user_id`), **reason**, and **reassessment / review date** (`reassessment_at`), plus cost/risk. Refuses `requester_is_waiver_owner` (`:2935`) and `reviewer_is_waiver_owner` (`:2942`); the accepting owner must differ from the reviewer (may be the requester). A high or unrecognised risk requires an approved `architecture_board` decision about the review (`board_approval_required`). |
| `architecture.contracts_supersede` | `crates/actions/src/architecture.rs:2269` | Moves a live or draft contract to `superseded`; its input (`ContractIdIn`, `:2069`) is only the contract `id` and carries no reason field. A closed/superseded disposition requires a **recorded reason**; `architecture_contract.terminal_reason` has no registered writer action (`BL-P2-1`), so the reason must be carried on a successor contract request (`supersedes_id`) or a Board-recorded disposition **before** superseding. |
| `architecture.reviews_list` / `architecture.waivers_list` / `architecture.contracts_list` | `:2457` / `:2707` / `:2107` | Read-back after each act. |

The P2 plan covers every one of the 100 uncovered contracts (per-row requester and
distinct-actor rule in `evidence.json` `p2_review_disposition_plan.coverage.rows`); no live
row is written. Refusal codes and the ordered act steps are in `prepared-live-acts.md`.

## 3. P3 — prepared project contract-gap plan (live-pending)

**Scope.** All 73 projects measured without a
live contract. Each either has the contract its ADM phase requires requested and approved through
the contract chain, or records an explicit reason that no live contract is required. **No
contract, project status, contract id or approval is invented; no live write is claimed.**

| Existing action | Source | Rule |
|---|---|---|
| `architecture.contracts_request` | `crates/actions/src/architecture.rs:2018` | Request a draft contract: `project_id`, `kind`, `phase_code`, `title`, `purpose`, `scope`, `review_date`, optional `body` (`body.enacting_actions` non-empty at approval) and `supersedes_id`; `requested_by = acting actor`. |
| `architecture.contracts_approve` | `crates/actions/src/architecture.rs:2146` | Approve a draft live by an actor **other than its requester** (`409 requester_is_approver`, `:2173`), with `delegation_ref`; a delivery contract (or legacy no-requester row) requires an approved `architecture_board` decision about this contract (`409 board_approval_required`, `:2187`). |
| `architecture.board_decide` | `crates/actions/src/architecture.rs:3265` | The Board decision on `subject_kind='contract'` (approved, about this contract, citing the same `delegation_ref`). |
| `projects.update` (explicit-reason path) | `crates/actions/src/board/projects.rs:1918` | Records the explicit reason no live contract is required in project meta key `architecture_contract_disposition` (`required: false`, `reason`, `recorded_by`, `recorded_at`). `projects.update` merges non-protected meta keys; this key is not in `PROGRAMME_META_KEYS` or `START_META_KEYS`. No contract or status is invented. |

**Contract kind by ADM phase (live `adm_profile` `conveyor-software-delivery` v3).**
`a → statement_of_architecture_work`, `f → delivery_contract`, `g → statement_of_intent`,
`h → request_for_architecture` (Q13; `governance-baseline.md:188-190`). The Phase-G gate also
requires a live `delivery_contract`, its one compliance review (and an active waiver when the
level is `non_conformant`/`irrelevant`), and a live `statement_of_intent`
(`crates/store/src/architecture.rs:4478-4535` — `evaluate_design_gate_g`; `evaluate_phase_gate` follows at `:4542`).

**Prepared split of the 73 projects:**

| Plan path | Count | Meaning |
|---|---:|---|
| `request_and_approve_contract` | 16 | Phase mapped: 10 phase-A projects (SoAW) and 6 phase-G projects (live `delivery_contract` + `statement_of_intent`), requested and approved through `architecture.contracts_request` / `contracts_approve` with a distinct approver and Board decision where required. |
| `record_explicit_reason_no_live_contract_required` | 57 | Closed/archived projects (34), active projects whose recorded `adm_phase` is not mapped to a contract kind (5: B, C and three Preliminary), **17 active projects whose `adm_phase` is null**, and 1 draft project whose `adm_phase` is null. A null `adm_phase` is a measurement gap, not evidence that no contract is required: the owner records the ADM phase or an explicit reason through `projects.update` meta `architecture_contract_disposition` (prepared-pending). No contract is invented. |

All 73 rows (status, adm_phase, required contract kinds, prepared reason) are in
`evidence.json` `p3_project_contract_plan.coverage.rows` and named in `prepared-live-acts.md`.

## 4. Live-pending items and blockers

| ID | Blocker / open item |
|---|---|
| `BL-P2-1` | `architecture_contract.terminal_reason` has no registered writer action; a superseded/closed disposition reason must ride on a successor contract request (`supersedes_id`) or a Board-recorded disposition before `architecture.contracts_supersede`. |
| `BL-P2-2` | A waiver attaches to a compliance review (`review_id`); the waiver path therefore starts with `architecture.reviews_record`, then `architecture.reviews_waive`. High/unknown risk needs an approved Board decision about the review. |
| `BL-P2-3` | The distinct reviewer/approver account is open question #1 of #3185 (SRO/programme board to designate via the sanctioned gate path). No session self-reviews or invents an approver. |
| `BL-P3-1` | No dedicated action records a project-level "no live contract required" reason; the prepared path uses `projects.update` meta key `architecture_contract_disposition`. Reason text is prepared-pending, recorded live by the authorised actor, never invented. |
| `BL-P3-2` | Approving a delivery contract requires an approved `architecture_board` decision citing the same `delegation_ref` and an approver distinct from the requester; the distinct approver is open question #1 of #3185. |
| `BL-P3-3` | Phase-G projects in the gap require both a live `delivery_contract` (and its compliance review) and a live `statement_of_intent` per `evaluate_design_gate_g`; contract body must declare non-empty `enacting_actions`. |
| `BL-P3-4` | 17 active projects without a live contract have `meta.adm_phase` null (50 projects overall have no `adm_phase`): the phase mapping cannot be applied, so the owner must record the ADM phase or an explicit reason — an absent phase is not evidence no contract is required. |

## Verify (harness)

Static/offline harness: `bash scripts/ci/tests/phase_g_compliance_coverage.sh` (scenarios
`PT2GOV.1` P1 live measurement, `PT2GOV.2` P2 review/waiver disposition plan, `PT2GOV.3` P3
project contract-gap plan + negative fixtures). No live write is performed by the harness; the
prepared live acts remain live-pending.

## Files

| File | Content |
|---|---|
| `README.md` | This pack: P1 measured counts, P2/P3 prepared plans, blockers. |
| `evidence.json` | Machine-readable: P1 counts, exact queries/resources, all 100 named uncovered contracts, all 73 named projects without a live contract, P2/P3 plan rows, action citations, refusal rules, blockers. |
| `prepared-live-acts.md` | The prepared live-act list for P2 and P3, marked live-pending; no live act performed. |
