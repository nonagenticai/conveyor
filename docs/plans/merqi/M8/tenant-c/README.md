---
document: merqi/M8/tenant-c/README
version: 1
status: draft
project: M8
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
tenant: commonpractice
tenant_role: C
site_slug: commonpractice
subject: commonpractice
---

# commonpractice (tenant C) — strategy + brand content package

**Issue:** Wave E.4 / WP-M2 (client-tenant B/C campaigns; local definitions) · **Status:** local
definitions — live-pending · **Version:** 1 · **Subject:** commonpractice · **Tenant:** tenant C
(`commonpractice`, site slug `commonpractice`).

This package is the versioned, evidence-backed strategy and brand content set for
commonpractice — the second strategy subject, served as client tenant C (`docs/plans/merqi/wave-e/client-tenant-campaigns.md`;
`docs/plans/merqi/M8/strategy-capability.md` § Tenant isolation and subjects;
`docs/plans/merqi/V2-ROADMAP.md` § Rulings 25–36 rulings 27 and 31;
`docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` § Decision ruling 8, tenant C). It covers
all six required elements: **positioning, ICP, personas, evidence-backed claims, messaging** and
**brand identity** (name, voice, visuals, narrative and Perceived Value Index candidate identity).

**What is live-pending.** Live tenant-C authoring through `documents.*` and `strategy.*`, and
person approval (`approvals.request` / `approvals.decide`) of every claim and the brand identity,
are owner acts and are recorded as live-pending in [`evidence.md`](evidence.md) and
[`evidence.json`](evidence.json). No approval row, live tenant row, campaign, lead, conversation
or agent self-approval is claimed. The live campaign run is blocked by the Wave D tenant A proof
(#3164, #3337), owner approval and the ruling 26 lift (local definitions only). The book product
is a separate product with its own platform and separate GTM (ruling 29); no book plan and no
book GTM are authored here.

## Package files

| File | Role |
|---|---|
| [`manifest.json`](manifest.json) | Package manifest: schema, version, subject, tenant, files with SHA-256, live-pending pointers |
| [`strategy-set.json`](strategy-set.json) | Machine-readable versioned strategy set: positioning, ICP, personas, claims (40, each citing a published repository document and section + evidence quotes), messaging (hierarchy + 6 placements), brand identity and provenance |
| [`strategy.md`](strategy.md) | Human-readable rendering of the same strategy + brand set |
| [`brand-facts.json`](brand-facts.json) | Recorded brand facts and provenance, each traced to a published repository source, with unavailable fields recorded as GAPs |
| [`evidence.md`](evidence.md) | Evidence record: live-pending owner acts, per-claim and brand identity person approvals, live-pending decisions, what is not claimed |
| [`evidence.json`](evidence.json) | Machine-readable evidence record read by the local harness |

## Grounding rule

Every claim in `strategy-set.json` cites an existing published repository Markdown document and a
real section heading, with `evidence_quotes` that occur inside that section; the local harness
resolves each path, heading and quote and refuses a missing path, missing section, missing quote,
a copied sibling-tenant citation or an unrecorded brand fact. Brand facts trace to recorded
repository sources: `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` (tenant C =
`commonpractice`, Common Practice brand, one commonpractice site); `docs/plans/web-presence/site-parity-inventory.md`
§ 1 and § 2.4 (hosts and measured API probes); `docs/plans/merqi/V2-ROADMAP.md`;
`docs/plans/merqi/M8/strategy-capability.md`; `docs/plans/merqi/wave-e/client-tenant-campaigns.md`;
`docs/plans/merqi/M0/governance.md` § 1, § 5; `docs/plans/merqi/M0/mandate.md` § 4; and
`docs/SPEC_V2.md` § 3.

Facts with no published source are not invented: they are omitted or recorded as **GAP /
unavailable** in the package and evidence record. In particular: no commonpractice tagline, light
or dark palette, brand mark or typography is recorded in a published source (all unavailable
GAPs); the canonical wordmark casing selection is live-pending; the Perceived Value Index
definition and score are live-pending; external market sizing, firmographics and buyer titles are
unavailable; and pricing, offers and the commercial model are GAP.

## Mapping to the M8 actions (live tenant-C authoring, not performed)

| Package element | M8 action (`docs/plans/merqi/M8/strategy-capability.md` § Design; `crates/actions/src/strategy.rs`) |
|---|---|
| Positioning, ICP, personas, messaging | `strategy.set_create` (input shape in `strategy-set.json`) |
| Each claim C-01…C-40 | `strategy.claim_add` with `source_id` + `source_ref`; consumes after person approval via `strategy.claim_use` |
| Brand identity + recorded brand facts | `strategy.brand_identity_set` with `brand_identity.brand_facts` and `brand_identity.brand_facts_provenance` (requires at least one recorded palette colour, typography family or voice term; none is recorded for commonpractice yet — an owner-recorded brand fact is live-pending before this act) |
| Governed source and strategy documents | `documents.compose` → `documents.request_publish` → `documents.publish` (after person approval) |
| Person approval of every claim | `approvals.request` / `approvals.decide`, gate `strategy.claim.approve`, target `strategy_claim/<claim-id>` |
| Person approval of brand identity | `approvals.request` / `approvals.decide`, gate `strategy.brand_identity.approve`, target `strategy_brand_identity/<identity-id>` |

The same five `strategy.*` actions serve tenant C as tenant A and tenant B; there is no forked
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
- `docs/plans/merqi/M0/decisions/D12-merqi-v2-posture.md` — tenant C (`commonpractice`) and tenant B (RMT)
- `docs/plans/merqi/M8/tenant-a/README.md` — tenant A package (#3337)
- `docs/plans/merqi/M8/tenant-b/README.md` — tenant B package
- `crates/actions/src/strategy.rs` — `strategy.*` actions and approval gates
