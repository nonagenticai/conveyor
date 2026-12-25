# Strategy contract — Business Model Canvas, Operating Model and Go-to-market (decision record)

Status: decision record, 2026-12-25. Baseline `main@e1da7b1dc8`, measured again at
`origin/main@9881ea20ab` (identical for every file cited). Prepared by a session for the owner; the
owner decision is **pending** and no session signs as owner.

Source: [the GEMBA-WALK reference-gap note](../plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md)
row `Strategy`; [the game specification](GEMBA-WALK-SPEC.md) §4.1, §5, §9, §14;
[the backend feature inventory](../plans/inception/GEMBA-WALK/11-backend-feature-inventory.md) §2,
§7; rollup #1288.

## 1. Measured state

### 1.1 What the server contract already serves

The 2026-12-02 inventory recorded Strategy as ABSENT ("0 of 658" names) and predates later action
waves; the gap note itself warns that the inventory predates later action waves. Measured at the
baseline, the server now carries a complete strategy and GTM action surface:

| Family | Actions | Source |
|---|---|---|
| Strategic artefact records over governed documents | `strategy.artefact_set`, `strategy.artefact_get`, `strategy.artefact_list` | `crates/actions/src/strategy.rs:3040,3273,3314`; `crates/store/src/strategy_artefact.rs:18-26`; `migrations/0259_icp_gtm_campaign_management.sql:219-256` (`strategy_artefact_tenant_set_category_key` unique key at `:254-255`) |
| Strategy sets, claims, brand identity, ICP, personas, segments | `strategy.set_create`, `strategy.set_get`, `strategy.set_list`, `strategy.claim_add`, `strategy.claim_use`, `strategy.brand_identity_set`, `strategy.icp_set`, `strategy.icp_get`, `strategy.icp_list`, `strategy.icp_match`, `strategy.persona_set`, `strategy.segment_set` | `crates/actions/src/strategy.rs:838,992,1036,1115,1206,1240,2388,2477,2549,2879,2612,2692` |
| GTM engine: plans, cadences, loop runs, steps, campaigns, diagnostics measurements | 18 `gtm.*` actions (`gtm.plan_create/get/list`, `gtm.cadence_set/get/list`, `gtm.run_start/get/list`, `gtm.run_step_get/list/step/complete/fail`, `gtm.campaign_create`, `gtm.measurement_record/get/list`) | `crates/actions/src/gtm.rs:974-2319` |
| Strategic output-standard templates | seven categories seeded 2026-12-22: `business-model-canvas`, `target-operating-model`, `go-to-market`, `three-horizon-planning`, `enterprise-continuum`, `swot-balanced-scorecard`, `strategic-workshop-sequence` — templates only, `mandatory: true`, `due: false`, no live rows, no approvals | `seed/output-standard.json:299,6507`; [the 2026-12-22 seed note](../evidence/architecture-buildout/arch-strategic-artefact-categories-2026-12-22/README.md) |
| Approval gates | `strategy.claim.approve` and `strategy.brand_identity.approve` are decided through `approvals.request` / `approvals.decide`; the governed document's publish refuses while any claim or the identity is unapproved | `crates/actions/src/strategy.rs` module doc |
| Primary UI | the Leptos strategy rooms read `strategy.set_list/get`, `strategy.artefact_list/get`, `strategy.icp_list/get/match`, `models.list`, and `campaign.list` on go-to-market | `apps/web/src/screens/strategy.rs:6-19,499-546` |
| Action registry | 15 `strategy.*` and 18 `gtm.*` names in the 1413-name registry | `docs/design/data/actions.json` |

Each strategic artefact is **one governed document**: `strategy_artefact` stores the record
(one row per strategy set and category, unique key `strategy_artefact_tenant_set_category_key`
at `migrations/0259_icp_gtm_campaign_management.sql:254-255`), the `title`, `structure` JSON
and the cited approved claims, and links the authored content to the existing governed
`document` row (`document_id`, `document_version`, `body`; the artefact In/Out structs are
`crates/actions/src/strategy.rs:2054-2122`). `documents.*` keeps revisions and publication; the
publish gate `require_publishable_tx` (`crates/actions/src/strategy.rs:1652`; module doc
`crates/actions/src/strategy.rs:11-16`) runs in `documents.publish` and
`documents.update(publishable=true)` and refuses while any cited claim or the brand identity
lacks a current person approval.

### 1.2 What is absent at the baseline

| Gap | Measured evidence |
|---|---|
| Game strategy rooms read none of the strategy contract | `crates/walk-game/data/screens.json:5583,5617,5651` (the three entries, notes at `:5614,5648,5711`): `/strategy/business-model-canvas`, `/strategy/operating-model` and `/strategy/go-to-market` read only `models.list` (plus `campaign.list` on go-to-market); no `strategy.set_list`, `strategy.set_get`, `strategy.artefact_list`, `strategy.artefact_get` or `strategy.icp_*` read exists |
| Stale room notes | `screens.json:5614,5648,5711` say "no strategy set list read exists at HEAD", which is false: `strategy.set_list` is `crates/actions/src/strategy.rs:1036` and the web rooms call it |
| S2 stations bypass the strategy rooms | `crates/walk-game/src/building/workstations.rs:6-8` maps `bmc` → `/design/models`, `om` → `/build/process-map`, `gtm` → `/plan`; `related` (`:101`) offers `/plan`, `/portfolio`, `/meetings` |
| Spec text predates the routes | `docs/design/GEMBA-WALK-SPEC.md` §4.1 table says the three Strategic 2 rooms have "no route yet (the strategy slices are pending; honest gate)"; §14 says do not invent strategy reads |
| No game decision record | no `docs/design/GEMBA-WALK-STRATEGY-CONTRACT.md` and no decision on whether the game's Strategy wall uses documents, architecture artefacts or tenant templates |
| Standard GAPs still open | TC-GAP-01 canvas cells, TC-GAP-02 canvas-block → ArchiMate mapping, TC-GAP-03 SWOT content, TC-GAP-04 Balanced Scorecard measures, TC-GAP-05 workshop notes, TC-GAP-06 deployed solutions, TC-GAP-08 BIAN / Business Architecture Guild template content and mapping, TC-GAP-09 live `architecture_artifact` / model publication of these artefacts; only TC-GAP-07 is closed (2026-12-22) ([the 2026-12-22 seed note](../evidence/architecture-buildout/arch-strategic-artefact-categories-2026-12-22/README.md) §2) |

## 2. Options

### Option 1 — Documents with a new output category (the existing strategic artefact contract)

BMC, Operating Model and Go-to-market are governed documents tagged with a strategic
output-standard category and indexed by one `strategy_artefact` row per (strategy set, category),
which is exactly what `strategy.artefact_*` already serves. The three categories the game needs
(`business-model-canvas`, `target-operating-model`, `go-to-market`) are already seeded (2026-12-22);
a new output category is needed only if the owner wants a canvas cell, operating-model element or
GTM motion heading beyond the seeded templates.

- **Reads:** `strategy.set_list`, `strategy.set_get`, `strategy.artefact_list {strategy_set_id?,
  category?}`, `strategy.artefact_get {artefact_id}` (structure, body, document id and version),
  `documents.get`, `documents.list`, `strategy.icp_list`, `strategy.icp_get`, `strategy.icp_match`,
  `models.list`, and `campaign.list` on go-to-market. Every one exists at the baseline.
- **Writes:** `strategy.artefact_set` (create/update the record and its governed document, citing
  approved claims), `documents.update` / `documents.publish` (existing revision and publish path),
  `strategy.claim_add`, `strategy.claim_use`, `strategy.brand_identity_set`, `approvals.request` /
  `approvals.decide` under the `strategy.claim.approve` and `strategy.brand_identity.approve`
  gates. For a new category only: a template row in `seed/output-standard.json` (data, not a
  migration).
- **Cost:** no server, schema, migration or new action; the game unit is a client-only wall.

### Option 2 — Architecture artefacts under a new kind

BMC, Operating Model and Go-to-market become typed `architecture_artifact` rows (ArchiMate-aligned
artefacts) beside the strategy set, stored and published through the architecture artefact family.

- **Reads:** `architecture.artifacts_list`, `architecture.artifacts_get`,
  `architecture.artifacts_entries`, `architecture.artifacts_links`, `architecture.profile_get`,
  `models.list`.
- **Writes:** `architecture.artifacts_create`, `architecture.artifacts_update`,
  `architecture.artifacts_approve`, `architecture.artifacts_supersede`,
  `architecture.artifacts_retire`, `architecture.artifacts_link`, `models.create`,
  `approvals.request` / `approvals.decide`, plus `strategy.claim_add` for claim links.
- **Cost:** the seven strategic categories are output-standard document categories, not
  `artifact_type` rows; a new artifact kind must be added to the artefact profile and standard
  (standard + schema change), and the open TC-GAP-02 mapping and TC-GAP-09 live publication
  remain. It creates a second representation beside the governed documents the strategy contract
  already writes.

### Option 3 — Tenant templates

Every tenant receives seeded template rows for the canvas, operating model and go-to-market and
edits them in place, without the strategy-set governance.

- **Reads:** `strategy.set_list`, `strategy.artefact_list`, `documents.list`, `documents.get`.
- **Writes:** none of the existing actions instantiate per-tenant templates today; a new
  tenant-template seed/instantiation action and migration would be required, with its own
  lifecycle and approval story (the seven templates exist only as standard templates in
  `seed/output-standard.json`, templates only, `due: false`, no live rows).
- **Cost:** new migration and action; duplicates the standard templates per tenant; diverges from
  the existing strategy set / claim / brand-identity approval gates; the game would read a second
  store beside the existing strategic artefacts.

| | Server/schema change | Reuses existing actions | Structured cells today | Live publication |
|---|---|---|---|---|
| Option 1 — documents + categories | none for BMC/OM/GTM | `strategy.artefact_*`, `strategy.set_*`, `documents.*`, `approvals.*` | seeded templates with explicit `GAP` cells | governed document publish; TC-GAP-09 open |
| Option 2 — architecture artefacts | new artifact kind in profile/standard | `architecture.artifacts_*`, `models.*` | typed artefact entries (mapping TC-GAP-02 open) | `architecture.artifacts_approve`; TC-GAP-09 open |
| Option 3 — tenant templates | new migration + instantiation action | none for instantiation | seeded template rows | new lifecycle |

## 3. Owner decision

Status: **pending owner decision — not yet recorded.** This record is prepared by a session; no
session records the decision or signs as owner.

- **Recommendation (not a decision):** Option 1 — adopt the existing `strategy.artefact_*`
  contract for the game Strategy wall, reusing the documents and strategic categories already
  seeded on 2026-12-22 and the existing approval gates; a new output category only if the owner
  wants headings beyond the seeded templates.
- **Decision record (to be filled by the owner):** decision (Option 1, 2, 3 or other) · decider ·
  date · conditions. Until the owner records it, the field stays pending and the row reads
  `pending owner decision`.
- **Honest default while undecided:** the S2 rooms stay honest gates exactly as they are today:
  `/strategy/business-model-canvas`, `/strategy/operating-model` and `/strategy/go-to-market` keep
  their current generic reads (`models.list`, plus `campaign.list` on go-to-market) and the S2
  stations keep their current bindings; no canvas cell, operating-model element or GTM metric is
  fabricated and no strategy action is offered on a guess. The gap note row names this record and
  the pending owner decision.

## 4. Decision workflows

No new decision store or workflow is proposed: a strategy decision reuses the existing gates.
`strategy.claim.approve` and `strategy.brand_identity.approve` are decided through
`approvals.request` / `approvals.decide` and the strategy publish transitions already refuse while
a claim or the identity is unapproved (`crates/actions/src/strategy.rs` module doc). Board and
meeting decisions stay in `decisions.*` and the council rooms. The game never decides on the
player's behalf (`docs/design/GEMBA-WALK-SPEC.md` §5, Dual control). Open question 2 default: reuse
`approvals.*` and `decisions.*` unchanged.

## 5. Follow-on game unit (not this unit)

Once the owner records the decision, a separate game unit adds the adopted reads to
`crates/walk-game/data/screens.json` for the three `/strategy/*` rooms, a `model/strategy_wall.rs`
parser and a `destinations/strategy.rs` panel that render only rows the reads return (no invented
canvas cell), corrects the stale room notes and the `bmc` / `om` / `gtm` station bindings in
`crates/walk-game/src/building/workstations.rs`, and updates SPEC §4.1 and §14. This unit adds no
code, action, schema or migration; it records the contract decision and the harness only.

## 6. Verification and references

- Offline acceptance harness:
  [bevy_game_strategy_contract.sh](../../scripts/ci/tests/bevy_game_strategy_contract.sh) —
  `bash scripts/ci/tests/bevy_game_strategy_contract.sh BGG.30` emits `ok: BGG.30` when this record
  carries the measured state, the three options with their reads and writes, the owner decision or
  the honest-gate default, and the gap note row links this record.
- Gap note:
  [bevy-game-reference-gaps.md](../plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md) section
  `Strategy contract · 2026-12-25` and the `Strategy` row.
- Standard seed note:
  [arch-strategic-artefact-categories-2026-12-22](../evidence/architecture-buildout/arch-strategic-artefact-categories-2026-12-22/README.md).
- Plan: [GEMBA-WALK.md](../plans/GEMBA-WALK.md); specification: [GEMBA-WALK-SPEC.md](GEMBA-WALK-SPEC.md).
