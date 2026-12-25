---
document: merqi/M8/tenant-b/README
version: 1
status: draft
project: M8
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
tenant: raisemyticket
tenant_role: B
site_slug: raisemytickets
subject: raisemytickets
---

# raisemytickets (tenant B) — strategy + brand content package

**Issue:** Wave E.4 / WP-M2 (client-tenant B/C campaigns; local definitions) · **Status:** local
definitions — live-pending · **Version:** 1 · **Subject:** raisemytickets · **Tenant:** tenant B
(`raisemyticket`, site slug `raisemytickets`).

This package is the versioned, evidence-backed strategy and brand content set for
raisemytickets.com — the ticketing-sales product application served as client tenant B
(`docs/plans/merqi/wave-e/client-tenant-campaigns.md`; `docs/plans/merqi/M8/strategy-capability.md`
§ Tenant isolation and subjects; `docs/plans/merqi/V2-ROADMAP.md` § Rulings 25–36 ruling 27;
`docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` § Decision ruling 8, B (RMT)). It covers
all six required elements: **positioning, ICP, personas, evidence-backed claims, messaging** and
**brand identity** (name, voice, visuals, narrative and Perceived Value Index candidate identity).

**What is live-pending.** Live tenant-B authoring through `documents.*` and `strategy.*`, and
person approval (`approvals.request` / `approvals.decide`) of every claim and the brand identity,
are owner acts and are recorded as live-pending in [`evidence.md`](evidence.md) and
[`evidence.json`](evidence.json). No approval row, live tenant row, campaign, lead, conversation
or agent self-approval is claimed. The live campaign run is blocked by the Wave D tenant A proof
(#3164, #3337), owner approval and the ruling 26 lift (local definitions only).

## Package files

| File | Role |
|---|---|
| [`manifest.json`](manifest.json) | Package manifest: schema, version, subject, tenant, files with SHA-256, live-pending pointers |
| [`strategy-set.json`](strategy-set.json) | Machine-readable versioned strategy set: positioning, ICP, personas, claims (32, each citing a published repository document and section + evidence quotes), messaging (hierarchy + 6 placements), brand identity and provenance |
| [`strategy.md`](strategy.md) | Human-readable rendering of the same strategy + brand set |
| [`brand-facts.json`](brand-facts.json) | Recorded brand facts and provenance, each traced to a published repository source, with unavailable fields recorded as GAPs |
| [`evidence.md`](evidence.md) | Evidence record: live-pending owner acts, per-claim and brand identity person approvals, live-pending decisions, what is not claimed |
| [`evidence.json`](evidence.json) | Machine-readable evidence record read by the local harness |

## Grounding rule

Every claim in `strategy-set.json` cites an existing published repository Markdown document and a
real section heading, with `evidence_quotes` that occur inside that section; the local harness
resolves each path, heading and quote and refuses a missing path, missing section, missing quote,
a copied sibling-tenant citation or an unrecorded brand fact. Brand facts trace to recorded
repository sources: `docs/plans/web-presence/site-parity-inventory.md` § 2.2 (name `RaiseMyTickets`,
demo page title `Ask RaiseMyTickets — live demo`, web-chat display colour `#0B1437`), § 1 and § 4;
`docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md`; `docs/plans/merqi/V2-ROADMAP.md`;
`docs/plans/merqi/M8/strategy-capability.md`; `docs/plans/merqi/wave-e/client-tenant-campaigns.md`;
`docs/plans/merqi/M0/governance.md` § 1, § 5; `docs/plans/merqi/M0/mandate.md` § 4; and
`docs/SPEC_V2.md` § 3.

Facts with no published source are not invented: they are omitted or recorded as **GAP /
unavailable** in the package and evidence record. In particular: the light and dark brand
palettes, brand mark and typography for raisemytickets are unavailable; the canonical
tagline/wordmark casing selection is live-pending; the Perceived Value Index definition and score
are live-pending; external market sizing, firmographics and buyer titles are unavailable; and
pricing, offers and the commercial model are GAP. The only recorded colour is the web-chat
display colour `#0B1437`.

## Mapping to the M8 actions (live tenant-B authoring, not performed)

| Package element | M8 action (`docs/plans/merqi/M8/strategy-capability.md` § Design; `crates/actions/src/strategy.rs`) |
|---|---|
| Positioning, ICP, personas, messaging | `strategy.set_create` (input shape in `strategy-set.json`) |
| Each claim B-01…B-32 | `strategy.claim_add` with `source_id` + `source_ref`; consumes after person approval via `strategy.claim_use` |
| Brand identity + recorded brand facts | `strategy.brand_identity_set` with `brand_identity.brand_facts` and `brand_identity.brand_facts_provenance` (requires at least one recorded palette colour, typography family or voice term; the recorded palette colour `#0B1437` satisfies this) |
| Governed source and strategy documents | `documents.compose` → `documents.request_publish` → `documents.publish` (after person approval) |
| Person approval of every claim | `approvals.request` / `approvals.decide`, gate `strategy.claim.approve`, target `strategy_claim/<claim-id>` |
| Person approval of brand identity | `approvals.request` / `approvals.decide`, gate `strategy.brand_identity.approve`, target `strategy_brand_identity/<identity-id>` |

The same five `strategy.*` actions serve tenant B as tenant A and tenant C; there is no forked
procedure or client-specific action.

## Verify

```bash
bash scripts/ci/tests/merqi_tenant_bc_content.sh WVE.4.1
bash scripts/ci/tests/merqi_tenant_bc_content.sh WVE.4.2
bash scripts/ci/tests/merqi_tenant_bc_content.sh WVE.4.3
bash scripts/ci/tests/merqi_tenant_bc_content.sh WVE.4.4
```

Each scenario prints one `ok: <id>` / `FAIL: <id>` line and exits non-zero on failure. The harness
is offline, deterministic and source-reading only (no network, database, clock or compile); it
uses negative fixtures to prove a missing cited section, missing path, fabricated quote, copied
tenant citation, unrecorded brand colour and a claimed approval are refused.

## See also

- `docs/plans/merqi/wave-e/client-tenant-campaigns.md` — Wave E.4 local definition (tenant B/C)
- `docs/plans/merqi/M8/strategy-capability.md` — M8 strategy + brand capability brief/design
- `docs/plans/merqi/V2-ROADMAP.md` — merqi v2 roadmap, rulings 25–36
- `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` — tenant B (RMT) and tenant C (`commonpractice`)
- `docs/plans/merqi/M8/tenant-a/README.md` — tenant A package (#3337)
- `docs/plans/merqi/M8/tenant-c/README.md` — tenant C package
- `crates/actions/src/strategy.rs` — `strategy.*` actions and approval gates
