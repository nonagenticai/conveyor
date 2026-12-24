---
document: T20/compliance-review
version: 2
status: published
project: T20
category: compliance-review
phase: G
plateau: capability
owner: programme-architect
reviewer: Architecture Board
review_date: 2026-12-21
artifact_kind: compliance-review
---

# T20 — Org charts, the chain of command and RACI: Phase-G compliance review

> Phase-G compliance review recorded live on 2026-12-21 (issue #3142): live
> `architecture_compliance_review` **`01a29732-2df8-740a-9f70-e2a3e495ee71`**, level **`consistent`**, against the live
> delivery contract `01a25037-799b-7738-b75e-5edf39723a09`. The reviewer is
> `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), distinct from the contract
> requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc`, acting under the published standing
> delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`. Read-back:
> `docs/evidence/t20/closure/compliance-review-act/review-get.json`.

## 1. Subject

The subject of the Phase-G compliance review is the **live T20 delivery contract** (register
T20-A7, `docs/plans/T20/delivery-contract.md`): the `architecture_contract` row
`01a25037-799b-7738-b75e-5edf39723a09`, `kind=delivery_contract`, phase `f`, version 2, status
`live`, requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` via `architecture.contracts_request`,
approved by the Architecture Board decision `01a25037-8777-773d-b932-125570701595`
(`approved_by` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, decided by rule under delegation
`01a1fb9f-ac2d-732d-b274-1079be3dd2b3`, distinct from the requester). Read-back:
`docs/evidence/t20/closure/contract-get.json`.

- **Not the subject:** the T20 Statement of Architecture Work (T20-A6, live with board approval
  `01a25037-58f9-7000-9aab-3c25967bc344`). A SoAW has no compliance subject; it is reviewed as
  part of the artefact set in §3, never as the object of the level.
- **Live project:** `development_projects` row `01a249bc-6380-7de8-bf09-8367397aa880` — T20,
  `active` version 3, programme stage `capability`, ADM phase G, tranche 10.
- **Artefact profile:** the full mandatory set per owner decision 2026-11-25.
- **Precondition:** the delivery contract is live and approved at version 2; the subject is
  eligible.

## 2. Evidence to assemble

The evidence set is the **18 register rows** of `docs/plans/T20/artifact-register.md`
(T20-A0–A17) with their live artefact ids, plus the per-clause measurements from the delivery
contract §2.3:

- the live artefact id (a `documents.publish` output id, an `architecture_artifact` id, or an
  `architecture_contract` id), read back from the live record — never inferred from a file;
- the published document where the artefact is document-backed, and the entries/links where it is
  a typed artefact (T20-A5);
- the contract-§2.1 clause and unit §2.2 rows each piece of evidence supports, from
  `docs/plans/T20/evidence.md` (T20-A1) and the units' DoD;
- the Board decision and approval ids for T20-A6 and T20-A7;
- the live status of each row: a row is published only when the live record says so.

T20-A3 is read from the published `architecture-analysis` output
`01a2759c-8505-7480-a4f9-642aadcacc0b` (the live category is read on its own). T20-A5 is the live
T9 artefact set with its links, the `docs/architecture/t20/manifest.json` (`model-artefacts/v1`,
`project_key` T20, `project_id` `01a249bc-6380-7de8-bf09-8367397aa880`) and the seven live
approved rows recorded in `docs/plans/T20/architecture-design.md:85-94`. The
`meta.expected_outputs` list is the 17 categories; the declared closure output is T20-A17.

## 3. Evidence table

| Artefact | Live id | Phase / plateau | Status | Evidence ref |
|---|---|---|---|---|
| T20-A0 project-brief | `01a2759c-b2b2-777e-a77d-5b1b7feacb5d` | Preliminary / definition | published | docs/plans/T20/project-brief.md |
| T20-A1 evidence | `01a2759c-a9c3-77b5-bc55-f3294ae493ce` | G / capability | published | docs/plans/T20/evidence.md |
| T20-A2 inception-analysis | `01a2759c-b07f-7430-b078-a39b906d6a99` | Preliminary / definition | published | docs/plans/T20/inception-analysis.md |
| T20-A3 architecture-analysis | `01a2759c-8505-7480-a4f9-642aadcacc0b` | A / PSA | published | docs/plans/T20/architecture-design.md (analysis/PSA half) |
| T20-A4 architecture-design | `01a2759c-8b69-764c-974b-a5b6a5e0efa5` | A–F / PSA + HLD | published | docs/plans/T20/architecture-design.md |
| T20-A5 architecture-artifact | `01a2759b-5a07-7544-a4e6-7646f30c550e` | A–D / PSA + HLD | published | docs/architecture/t20/ manifest and live T9 rows/links |
| T20-A6 statement-of-architecture-work | `01a2759c-bfc1-7050-b8c3-dadbc557c9c3` | A / PSA | published | docs/plans/T20/statement-of-architecture-work.md; live contract 01a25037-4b8c-7bbf-894f-a9a2f92bd3e3 |
| T20-A7 delivery-contract | `01a2759c-a88c-7782-95eb-b9e4e7be8414` | F / HLD | published | docs/plans/T20/delivery-contract.md; live contract 01a25037-799b-7738-b75e-5edf39723a09 |
| T20-A8 compliance-review | `01a2759c-9967-709e-bf15-0cab059c1581` | G / capability | published (live verdict 01a29732-2df8-740a-9f70-e2a3e495ee71, level consistent) | docs/plans/T20/compliance-review.md; live review 01a29732-2df8-740a-9f70-e2a3e495ee71 |
| T20-A9 project-wbs | `01a2759c-b890-75b4-904d-a56d46a42b87` | Preliminary / definition | published | docs/plans/T20/project-wbs-baseline-registers.md (WBS) |
| T20-A10 project-baseline | `01a2759c-af3f-718d-8be6-e400e16062dd` | Preliminary / definition | published | docs/plans/T20/project-wbs-baseline-registers.md (baseline) |
| T20-A11 project-registers | `01a2759c-b7e6-701e-a8a0-c9a96bb95f7f` | Preliminary / definition | published | docs/plans/T20/project-wbs-baseline-registers.md (registers) + artifact-register.md |
| T20-A12 change-control | `01a2759c-8ffc-7062-8daa-026a7a79e979` | Preliminary / definition | published | docs/plans/T20/project-wbs-baseline-registers.md (change-control) |
| T20-A13 user-stories | `01a2759c-c7f6-7568-9524-83fceb1cb32a` | G / capability | published | docs/plans/T20/bdd-pack.md |
| T20-A14 acceptance-criteria | `01a2759c-8361-711c-ad58-02fad80eef57` | G / capability | published | docs/plans/T20/bdd-pack.md |
| T20-A15 definition-of-ready | `01a2759c-aba7-723a-9910-facd9021401b` | G / capability | published | docs/plans/T20/bdd-pack.md |
| T20-A16 definition-of-done | `01a2759c-a1f0-75ec-ab0e-dc6a98c36b85` | G / capability | published | docs/plans/T20/bdd-pack.md |
| T20-A17 closure-review (closure output) | `01a29733-6fdb-7671-be32-ff6023267143` | G / capability | published (live `documents.get` read-back) | `docs/plans/T20/closure-review.md`; `docs/evidence/t20/closure/closure-review-act/documents-get.json` |

Supporting documents outside the 17 categories: `docs/plans/T20/msp-profile.md` (`benefit-profile`)
and `docs/plans/T20/safe-epic.md` (`epic`). Determination: the applicable output-standard class
`v2-built` (track `v2`) has `now` = the 17 expected_outputs categories and `closure` =
`closure-review`; neither category is required, so no live output class is added
(`docs/evidence/t20/closure/supporting-document-determination.md`).

## 4. Review method — executed

1. **Subject check.** `architecture.contracts_get` read the live contract `01a25037-799b-7738-b75e-5edf39723a09`
   (`kind=delivery_contract`, phase f, version 2, live, approved by the distinct approver).
2. **Set completeness.** All 18 register rows resolve to live records: 17 expected outputs plus
   the closure output published, all with live artefact ids; the full mandatory set is present.
3. **Measurement.** Each §2.1 clause and §2.2 unit commitment was measured against executed
   evidence:
   - Migrations 0119, 0121, 0122 are applied forward-only on the live primary (`_sqlx_migrations`
     `success=t`; T20 tables and the four `message` seat-addressing columns exist with FORCE RLS)
     — `docs/evidence/t20/closure/live-postgres-readback.md`.
   - U2's `409 authority_escalation_denied` was proved through HTTP at the head
     (`POST /api/actions/authority.grant/invocations`, request
     `01a2972a-efb9-70c2-8fb0-d9ce65578a8c`, no authority row written) —
     `docs/evidence/t20/closure/u2-http-refusal.json`.
   - The four `apps/web` U5 Playwright specs passed 22/22 at the head in run
     `t20-web-3142-20261221T055359Z` (`docs/evidence/t20/closure/playwright-run.json`).
   - The five behavioural groups are verified against CI runs `48882598377@ec45089f26…` and
     `48889346712@d567247f98…`; the 20 executed acceptance queries are in
     `docs/evidence/t20/closure/acceptance-suites.json`; `docs/evidence/rework/T20.json` is green
     at 12 checks.
   - The 17 expected outputs, project-dossier and two architecture-artifact-instance documents are
     published live with gate, commit and owner provenance (`documents-list.json`,
     `outputs-snapshot-t20.json`); closure output `01a29733-6fdb-7671-be32-ff6023267143` is published.
4. **Distinct approver.** The review was recorded by `conveyor-approver`
   (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), distinct from the requester
   `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and from the pack author.
5. **Record.** The verdict was recorded once, live, by `architecture.reviews_record`: row
   `01a29732-2df8-740a-9f70-e2a3e495ee71`, level `consistent`, reviewed_at `2026-12-21T06:02:57.569354Z`, version 1, evidence keys
   `acceptance_suites, ci_runs, closure_contract_approval, closure_review, delegation_ref, delivery_contract, evidence, head_sha, live_postgres_readback, manifest, open_items, outputs_readback, outputs_snapshot, pack_author_distinct_from_reviewer, playwright_receipt, playwright_run, snapshot_git_sha, u2_http_refusal`.

## 5. Level determination

The single recorded level is **`consistent`**, from the closed set (`irrelevant`, `consistent`,
`compliant`, `conformant`, `fully_conformant`, `non_conformant`). The level is the one the
assembled evidence supports against the live contract's clauses; it is never read from the
existence of documents.

- Commitment 1 (migrations 0119/0121/0122 forward-only on real Postgres) — met.
- Commitment 2 (resolver withholds beyond the meta-role; U2 refusal through HTTP) — met.
- Commitment 3 (one graph; second A `409 accountable_exists`; R alone `422 responsible_required`;
  sole-holder exception; apps/web destinations) — met: the four `apps/web` specs and the walk's
  Organisation routes are proved via #3191 (`docs/evidence/t20/walk/receipt.json`, 9/9 passed; seat empty/error remain exact NOT-RUN gaps).
- Commitment 4 (three queues; a note never decides; vacant seat `409 position_vacant`) — met.
- Commitment 5 (benefit resolves to accountable seat; per-clause evidence record) — met for the
  resolution; U6's tranche-review copy of T12's re-run is recorded via #3242 (issue #3193), and the benefit
  remains unmeasured by design.

The level is `consistent` rather than `compliant` because at the 2026-12-21 determination two unit gates remained on recorded
follow-ups — the walk Organisation routes not yet proved (#3191) and U6's tranche-review copy not
yet recorded (#3193) — together with the plan/seed/model-manifest record reconciliation (#3192).
The 2026-12-23 reconciliation (issue #3479) records all three discharged with closed carriers; the live verdict `01a29732-2df8-740a-9f70-e2a3e495ee71` remains the recorded level and no second level is recorded. No waiver is proposed, accepted or implied.

## 6. What this document does not decide

- **No waiver.** None is requested and none is accepted; no owner or reassessment date is
  manufactured.
- **No owner or SRO signature.** No Board decision, approval or signature is claimed beyond the
  live record cited in §1 and §3; the approver is the designated `conveyor-approver` account
  acting under the published standing delegation, recorded by the engine.
- **No closure.** This review informs the closure review (T20-A17); the 2026-12-23 reconciliation
  records the named follow-ups #3191/#3192/#3193 discharged and leaves closure to the tranche rollup #1256 and the owner.

## 7. Sign-off

Roles only; each live reference is the recorded row or published document.

| Role | Act | Decision | Date | Live reference |
|---|---|---|---|---|
| programme-architect (preparer) | assembled the §3 evidence set and the recommendation | prepared | 2026-12-21 | review `01a29732-2df8-740a-9f70-e2a3e495ee71`; `docs/evidence/t20/closure/` |
| Architecture Board (reviewer) | reviewed the artefact set and the contract's evidence; determined the single level | `consistent` | 2026-12-21 | review `01a29732-2df8-740a-9f70-e2a3e495ee71`; contract approval `01a25037-8777-773d-b932-125570701595` |
| distinct approver (not the requester, not the author) | performed the live `architecture.reviews_record` act | recorded by `conveyor-approver` under delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` | 2026-12-21 | review `01a29732-2df8-740a-9f70-e2a3e495ee71` (`reviewed_by` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`) |
| programme-manager (closure owner) | received the recorded verdict for the closure review (T20-A17); reconciliation 2026-12-23 records the follow-ups discharged | received; project held open on #3191/#3192/#3193 at 2026-12-21, closed carriers 2026-12-21 | 2026-12-23 | closure review `01a29733-6fdb-7671-be32-ff6023267143`; superseding output `docs/evidence/t20/closure/reconcile-act/`; live project row `01a249bc-6380-7de8-bf09-8367397aa880` (`active`) |

## 8. Links

- Register: `docs/plans/T20/artifact-register.md` (T20-A8; evidence set T20-A0–A17)
- Subject: `docs/plans/T20/delivery-contract.md` (T20-A7) — live contract `01a25037-799b-7738-b75e-5edf39723a09`, board approval `01a25037-8777-773d-b932-125570701595`
- Evidence: `docs/plans/T20/evidence.md` (T20-A1, completed from executed runs); `docs/evidence/t20/closure/`
- Statement of Architecture Work: `docs/plans/T20/statement-of-architecture-work.md` (T20-A6, live `01a25037-4b8c-7bbf-894f-a9a2f92bd3e3`, reviewed in the set; not the subject)
- Rulebook: `.claude/skills/programme-architect/SKILL.md`; T9 `docs/plans/T9-architecture-capability.md` §4.3–§4.5; #395
- Spec: `docs/SPEC_V2.md` §4.7, §12 T20, §15.1 D70–D76
- Owner direction: issue #1070 (2026-11-30); full mandatory artefact set (2026-11-25)
- Closure review: `docs/plans/T20/closure-review.md` (T20-A17; live document `01a29733-6fdb-7671-be32-ff6023267143`, 2026-12-21; reconciled 2026-12-23 with superseding output under `docs/evidence/t20/closure/reconcile-act/`)
- Follow-ups: #3191, #3192, #3193 (all closed 2026-12-21); tranche rollup #1256 (open)
