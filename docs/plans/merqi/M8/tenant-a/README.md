---
document: merqi/M8/tenant-a/README
version: 1
status: draft
project: M8
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
tenant: nonagentic
tenant_role: A
subject: conveyor
---

# conveyor (tenant A) — strategy + brand content package

**Issue:** #3337 (M-A: tenant A strategy + brand content, merqi M8) · **Status:** prepared —
live-pending · **Version:** 1 · **Subject:** conveyor · **Tenant:** tenant A (`nonagentic`).

This package is the versioned, evidence-backed strategy and brand content set for conveyor
itself — the first subject M8 serves
(`docs/plans/merqi/M8/strategy-capability.md` § The strategy + brand set, § Tenant isolation and
subjects; `docs/plans/merqi/V2-ROADMAP.md` § Rulings 25–36 ruling 27). It covers all six
required elements: **positioning, ICP, personas, evidence-backed claims, messaging** and
**brand identity** (name, voice, visuals, narrative and Perceived Value Index candidate
identity).

**What is live-pending.** Live tenant-A authoring through `documents.*` and `strategy.*`, and
person approval (`approvals.request` / `approvals.decide`) of every claim and the brand identity,
are owner acts and are recorded as live-pending in [`evidence.md`](evidence.md) and
[`evidence.json`](evidence.json). No approval row, live tenant row or agent self-approval is
claimed. See the evidence record for the full list of live-pending decisions (canonical
tagline/mark, PVI definition, external ICP/market sizing, commercial model, tenant source
documents, person approvals).

## Package files

| File | Role |
|---|---|
| [`manifest.json`](manifest.json) | Package manifest: schema, version, subject, tenant, files with SHA-256, live-pending pointers |
| [`strategy-set.json`](strategy-set.json) | Machine-readable versioned strategy set: positioning, ICP, personas, claims (28, each citing a published repository document and section + evidence quotes), messaging (hierarchy + 7 placements), brand identity and provenance |
| [`strategy.md`](strategy.md) | Human-readable rendering of the same strategy + brand set |
| [`brand-facts.json`](brand-facts.json) | Recorded brand facts and provenance, each traced to a published repository source (name, tagline variants, light/dark palette, brand mark, typography, voice rules) |
| [`evidence.md`](evidence.md) | Evidence record: live-pending owner acts, per-claim and brand identity person approvals, live-pending decisions, what is not claimed |
| [`evidence.json`](evidence.json) | Machine-readable evidence record read by MA.2 |

## Grounding rule

Every claim in `strategy-set.json` cites an existing published repository Markdown document and
a real section heading, with `evidence_quotes` that occur inside that section; the local
harness resolves each path, heading and quote and refuses a missing path, missing section,
missing quote or unrecorded brand fact. Brand facts trace to recorded repository sources:
`docs/design/studio.css` `:root` / `:root[data-theme="dark"]` and `.brand-mark`, the local IBM
Plex font stylesheets under `apps/web/public/assets/`, `apps/web/src/app.rs` (app shell brand),
`docs/design/v2.js`, `docs/design/enterprise.js`, `docs/design/studio.js`,
`docs/design/legacy/workspace.js`, `docs/SPEC.md` § 3 (D15 name), `README.md`, and the recorded
voice rules in `docs/plans/merqi/M0/governance.md` § 1, § 5, `docs/plans/merqi/M0/mandate.md`
§ 4, `docs/plans/merqi/M8/strategy-capability.md` § Person approval and `docs/SPEC_V2.md` § 3.

Facts with no published source are not invented: they are omitted or marked live-pending in
the package and evidence record. In particular: canonical tagline/mark selection; the Perceived
Value Index definition and score; external market sizing, firmographics and buyer titles;
pricing, offers and commercial model; and tenant source document ids / approvals.

## Mapping to the M8 actions (live tenant-A authoring, not performed)

| Package element | M8 action (`docs/plans/merqi/M8/strategy-capability.md` § Design; `crates/actions/src/strategy.rs`) |
|---|---|
| Positioning, ICP, personas, messaging | `strategy.set_create` (input shape in `strategy-set.json`) |
| Each claim C-01…C-28 | `strategy.claim_add` with `source_id` + `source_ref`; consumes after person approval via `strategy.claim_use` |
| Brand identity + recorded brand facts | `strategy.brand_identity_set` with `brand_identity.brand_facts` and `brand_identity.brand_facts_provenance` |
| Governed source and strategy documents | `documents.compose` → `documents.request_publish` → `documents.publish` (after person approval) |
| Person approval of every claim | `approvals.request` / `approvals.decide`, gate `strategy.claim.approve`, target `strategy_claim/<claim-id>` |
| Person approval of brand identity | `approvals.request` / `approvals.decide`, gate `strategy.brand_identity.approve`, target `strategy_brand_identity/<identity-id>` |

## Verify

```bash
bash scripts/ci/tests/merqi_tenant_a_content.sh MA.1
bash scripts/ci/tests/merqi_tenant_a_content.sh MA.2
```

Each scenario prints one `ok: <id>` / `FAIL: <id>` line and exits non-zero on failure. The harness is
offline, deterministic and source-reading only (no network, database, clock or compile); it
uses negative fixtures to prove a missing cited section, missing path, unrecorded brand colour
and a claimed approval are refused.

## See also

- `docs/plans/merqi/M8/strategy-capability.md` — M8 strategy + brand capability brief/design
- `docs/plans/merqi/V2-ROADMAP.md` — merqi v2 roadmap, rulings 25–36, Wave D
- `docs/plans/merqi/M0/owner-vision-coverage.md` — G8 strategy gap coverage
- `crates/actions/src/strategy.rs` — `strategy.*` actions and approval gates
- `docs/design/data/actions.json` — action registry entries for `strategy.*`
