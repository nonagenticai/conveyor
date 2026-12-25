---
document: merqi/M8/tenant-a/evidence
version: 1
status: draft
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
category: evidence
related_project: M8
tenant: nonagentic
tenant_role: A
subject: conveyor
rationale: "prepared evidence for conveyor (tenant A) strategy + brand content — the package is authored and locally checked; live tenant-A authoring through documents.* and strategy.* and person approval of every claim and the brand identity are live-pending owner acts; no approval row, live row or agent self-approval is claimed."
---

# conveyor (tenant A) strategy + brand set — evidence record (prepared, live-pending)

**Status: prepared — live-pending. This record writes nothing, approves nothing and claims no
live row.** It accompanies [version 1 of the package](README.md)
([`strategy-set.json`](strategy-set.json), [`strategy.md`](strategy.md),
[`brand-facts.json`](brand-facts.json)) for subject **conveyor** in tenant A
(`nonagentic`). The owner acts that author the package in the live tenant and person-approve
every claim and the brand identity are recorded here as **live-pending owner acts**. The
machine-readable record is [`evidence.json`](evidence.json); MA.2 reads both.

| Field | Value |
|---|---|
| Package | `docs/plans/merqi/M8/tenant-a/` (version 1) |
| Subject | conveyor |
| Tenant | tenant A — `nonagentic` |
| Status | **prepared — live-pending** (local package only) |
| Live authoring | **live-pending** — no `documents.*` or `strategy.*` invocation occurred |
| Person approval | **live-pending** — no approval row exists for any claim or the brand identity |
| Agent self-approval | **not claimed** — refused by M8 (human principal approver, distinct from requester) |
| Local harness | `bash scripts/ci/tests/merqi_tenant_a_content.sh MA.1` and `MA.2` (static, offline) |

## 1. Live tenant-A authoring — live-pending owner acts

Each act below is a governed owner act in tenant `nonagentic` through the existing
`documents.*` and `strategy.*` actions (`docs/plans/merqi/M8/strategy-capability.md` § Design;
`crates/actions/src/strategy.rs`). **None has run.**

| Act | Action | Scope | Status |
|---|---|---|---|
| LA-01 | `documents.compose` | Compose the strategy set document and the cited source/evidence documents in tenant `nonagentic` through the existing `documents.*` path. | live-pending |
| LA-02 | `documents.request_publish` | Request publication of each source/evidence document and the strategy and brand identity documents after review. | live-pending |
| LA-03 | `documents.publish` | Publish each cited source document so `strategy.claim_add` can cite an active, published tenant document; publish the strategy set and brand identity documents only after person approval. | live-pending |
| LA-04 | `strategy.set_create` | Create the conveyor strategy set in tenant `nonagentic` with the positioning, ICP, personas and messaging from `strategy-set.json`. | live-pending |
| LA-05 | `strategy.claim_add` | Add every claim C-01…C-28 with `source_id` (the tenant-published document supporting the cited repository path and section) and `source_ref`. | live-pending |
| LA-06 | `strategy.brand_identity_set` | Set the conveyor brand identity (name, voice, visuals, narrative and Perceived Value Index candidate identity) with caller-recorded `brand_facts` and provenance from `brand-facts.json` (`source: "caller"`). | live-pending |
| LA-07 | `strategy.claim_use` | Consume a claim only after its person approval holds for the current version; an unapproved claim or brand identity is refused. | live-pending |

## 2. Person approval of every claim and the brand identity — live-pending

M8 requires a person to approve every claim and the brand identity: `approvals.request` then
`approvals.decide` at gate `strategy.claim.approve` (target `strategy_claim/<claim-id>`) and gate
`strategy.brand_identity.approve` (target `strategy_brand_identity/<identity-id>`), with a
human principal approver distinct from the requester; an agent principal is refused as approver
(`docs/plans/merqi/M8/strategy-capability.md` § Person approval). Approval records the approver,
the version and the timestamp; an unapproved claim or identity cannot be used or published.

**No approval row exists for any claim or the brand identity.** Every row below is
`live-pending`, with `approval_id`, `approved_by` and `approved_at` all null.

| Claim | Gate | Target | Approver requirement | Status |
|---|---|---|---|---|
| C-01 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-01>` | human principal, distinct from requester | live-pending |
| C-02 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-02>` | human principal, distinct from requester | live-pending |
| C-03 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-03>` | human principal, distinct from requester | live-pending |
| C-04 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-04>` | human principal, distinct from requester | live-pending |
| C-05 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-05>` | human principal, distinct from requester | live-pending |
| C-06 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-06>` | human principal, distinct from requester | live-pending |
| C-07 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-07>` | human principal, distinct from requester | live-pending |
| C-08 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-08>` | human principal, distinct from requester | live-pending |
| C-09 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-09>` | human principal, distinct from requester | live-pending |
| C-10 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-10>` | human principal, distinct from requester | live-pending |
| C-11 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-11>` | human principal, distinct from requester | live-pending |
| C-12 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-12>` | human principal, distinct from requester | live-pending |
| C-13 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-13>` | human principal, distinct from requester | live-pending |
| C-14 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-14>` | human principal, distinct from requester | live-pending |
| C-15 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-15>` | human principal, distinct from requester | live-pending |
| C-16 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-16>` | human principal, distinct from requester | live-pending |
| C-17 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-17>` | human principal, distinct from requester | live-pending |
| C-18 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-18>` | human principal, distinct from requester | live-pending |
| C-19 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-19>` | human principal, distinct from requester | live-pending |
| C-20 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-20>` | human principal, distinct from requester | live-pending |
| C-21 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-21>` | human principal, distinct from requester | live-pending |
| C-22 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-22>` | human principal, distinct from requester | live-pending |
| C-23 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-23>` | human principal, distinct from requester | live-pending |
| C-24 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-24>` | human principal, distinct from requester | live-pending |
| C-25 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-25>` | human principal, distinct from requester | live-pending |
| C-26 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-26>` | human principal, distinct from requester | live-pending |
| C-27 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-27>` | human principal, distinct from requester | live-pending |
| C-28 | `strategy.claim.approve` | `strategy_claim/<claim-id of C-28>` | human principal, distinct from requester | live-pending |
| Brand identity | `strategy.brand_identity.approve` | `strategy_brand_identity/<identity-id of conveyor brand identity>` | human principal, distinct from requester | live-pending |

**No agent self-approval is claimed.** The approver must be a human principal
(`ctx.actor_kind == "user"`), the requester must differ from the approver, and an agent
principal is refused as approver.

## 3. What this does not claim

- **No live invocation.** No `documents.compose`, `documents.request_publish`,
  `documents.publish`, `strategy.set_create`, `strategy.claim_add`, `strategy.brand_identity_set`
  or `strategy.claim_use` call occurred.
- **No live row.** No tenant document id, strategy set id, claim id, brand identity id, brand
  fact id or `strategy_brand_fact` row is claimed.
- **No approval.** No approval row, `approval_id`, `approved_by`, `approved_at` or `approved`
  status is claimed for any claim or the brand identity.
- **No agent self-approval.** Not claimed; refused by the M8 Person approval rule.
- **No database, migration or GitHub write.** No live database row, migration, GitHub write or
  live tenant read was performed by this package.
- **No commercial or market claim.** No price, offer, CTA, campaign, market size, segment
  sizing or PVI score is authored.

## 4. Live-pending decisions

| ID | Decision | Status | Detail |
|---|---|---|---|
| PD-01 | Canonical tagline, wordmark casing and brand mark selection | live-pending | Recorded variants: app shell `the work, not the workflow` (`apps/web/src/app.rs`); design pack `THE OPERATING SYSTEM FOR WORK` (`docs/design/v2.js`, `docs/design/enterprise.js`); studio mock `WORK, WITH INTENT` (`docs/design/studio.js`); legacy `FROM INTENT TO EVIDENCE` (`docs/design/legacy/workspace.js`); app shell letter `C` versus design pack `layers` icon. No published source selects one; the owner selects. |
| PD-02 | Perceived Value Index definition, dimensions, formula and score | live-pending | No published Perceived Value Index definition, dimensions, formula or score exists in the repository; `perceived_value_index` is recorded as a candidate identity with scoring live-pending. |
| PD-03 | External ICP firmographics, market sizing and buyer titles | live-pending | Published sources name the current tenants and programme roles only; external market sizing and buyer titles are not recorded in a published document. |
| PD-04 | Commercial model (price, revenue, unit cost) and offers | live-pending | `docs/conveyor-strategy-architecture-2026-12-19/BUSINESS-ARCHITECTURE.md` § 2 records the commercial model as GAP; no price, offer, CTA or revenue claim is authored. |
| PD-05 | Tenant source documents and `source_id`s for every claim | live-pending | Repository citations must be composed and published as tenant documents (or an evidence record) in tenant `nonagentic` before `strategy.claim_add` can cite them as active, published tenant documents; no such row exists. |
| PD-06 | Person approval of every claim and the brand identity | live-pending | Every claim (C-01…C-28) and the brand identity require `approvals.request` then `approvals.decide` by a human principal distinct from the requester; no approval row exists and no agent self-approval is claimed. |

## 5. Local checks

- `bash scripts/ci/tests/merqi_tenant_a_content.sh MA.1` — static grounding: package elements,
  every claim resolves to an existing published repository document and section with its
  evidence quote, brand identity grounded in recorded brand facts; includes negative fixtures.
- `bash scripts/ci/tests/merqi_tenant_a_content.sh MA.2` — static evidence check: live-pending
  `documents.*` / `strategy.*` authoring and person approval of every claim and the brand
  identity, with no approval row or agent self-approval claimed; includes negative fixtures.

See [`evidence.json`](evidence.json) for the machine-readable record read by MA.2.
