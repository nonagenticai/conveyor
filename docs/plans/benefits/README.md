---
document: benefits/README
version: 1
status: current
category: benefit-profile-index
programme: conveyor buildout
owner: BCM
reviewer: SRO
review_date: 2027-01-15
---

# Benefits — profiles, strategy and realization

This is the index of the programme's benefits documentation: **B1–B12 and B-LOOP**, all 13
registered in the live record (B9–B12 as draft profiles baselined on 2026-12-16). The measurement method for every benefit is in
[`BENEFITS-STRATEGY.md`](BENEFITS-STRATEGY.md); the transition, embedding and post-closure
measurement plan is in [`REALIZATION-PLAN.md`](REALIZATION-PLAN.md); the narrative definition is
[`../P0-programme-definition.md`](../P0-programme-definition.md) §6 and the live programme record
is [`../PROGRAMME-PROGRESS.md`](../PROGRAMME-PROGRESS.md) §5.

**The benefits baseline at the 2026-12-16 live snapshot** (`docs/design/data/msp.json`):
**13 registered benefit profiles** (B1–B12, B-LOOP: 3 `realized`, 4 `active`, 6 `draft`),
**31 measurements** (19 baseline, 3 interim, 9 post), **13 transitions**, **18 benefit links**
and **13 realisation rows** — 4 `realised` (B-LOOP, B3, B7, B8), 4 `transitioned` (B1, B2, B5, B6)
and 5 `baselined` (B4, B9, B10, B11, B12).

## The profiles

| Ref | Project / output | Profile | Live registration | Live realization state | Document |
|---|---|---|---|---|---|
| B-LOOP | T12 one-organisation loop | The loop's operational improvement: from a failed deploy to a resolved incident with a promoted lesson | Registered live (`01a24254-95b3-7965-a84b-7db46e35d455`, status `draft`); live-only — not in `seed/programme-definition.json` | `realised`: baseline 10.0 h, target 15.0 h, latest post 34.51 h, delta +24.51 h | live profile only (no standalone doc or published benefit-profile output) |
| B1 | T2 decision ladder; T18 real V2 UI | Auditable decisions | Registered live (`01a1e9de-4e4f-757e-a8c8-bf3522e5adcf`, status `realized`) | `transitioned`: baseline 0.15861 decisions/run (105/662), post 1.33835 (890/665); delta not recorded on the realisation row | published output [01a2757c-c301-7265-baa0-9107c0f70fc9](https://conveyor.nonagentic.ai/design/docs/output-01a2757c-c301-7265-baa0-9107c0f70fc9.html) |
| B2 | T13 tool platform | Less bespoke tooling | Registered live (`01a1e9df-0308-7fdc-8492-32db1e582a2d`, status `active`) | `transitioned`: baseline 18 `tool_call` rows | published output [01a275a9-ae40-759c-8c40-f2f6e692eacf](https://conveyor.nonagentic.ai/design/docs/output-01a275a9-ae40-759c-8c40-f2f6e692eacf.html) |
| B3 | T6 development project | Self-development | Registered live (`01a1e9df-0c4b-7807-b35c-5810ec418d45`, status `draft`) | `realised`: baseline 0, latest 1.0, delta +1.0 | published output [01a275a9-ad9a-7434-9097-e645fd71cc0e](https://conveyor.nonagentic.ai/design/docs/output-01a275a9-ad9a-7434-9097-e645fd71cc0e.html) |
| B4 | DESIGN-PUBLISH public site | Public collaboration | Registered live (`01a1e9df-1592-79a5-839e-037d8fe4251b`, status `active`) | `baselined`: baseline 0 outside contributions; no post reading | published output [01a275a9-afb1-77b9-861a-7980d5b0e25d](https://conveyor.nonagentic.ai/design/docs/output-01a275a9-afb1-77b9-861a-7980d5b0e25d.html) |
| B5 | T0 model and contracts | One model | Registered live (`01a1e9df-1e42-7199-87e1-23c577c62f8e`, status `realized`) | `transitioned`: baseline 1 store | published output [01a275a9-ae40-76a4-9ae9-1e69c94838bd](https://conveyor.nonagentic.ai/design/docs/output-01a275a9-ae40-76a4-9ae9-1e69c94838bd.html) |
| B6 | P0 + T1 plan spine | Predictable delivery | Registered live (`01a1e9df-27b8-7827-ae4e-6d48ca5904e8`, status `active`) | `transitioned`: baseline 28 open register findings | published output [01a275a9-ae9b-773c-b475-3c1dbac4e5a2](https://conveyor.nonagentic.ai/design/docs/output-01a275a9-ae9b-773c-b475-3c1dbac4e5a2.html) |
| B7 | T19 decision forums; T19F forum governance | Deliberated cross-department decisions | Registered live (`01a20c80-c0c3-7788-9cc2-bb18a102a2f7`, status `active`) | `realised`: baseline 0, latest 1.0, delta +1.0 | live profile only (no standalone doc or published benefit-profile output) |
| B8 | **Collision:** M3/M4 marketing and sales (seed definition) vs GEMBA-WALK (live profile) | Seed definition: Marketing and sales outcomes for product applications. Live profile: Enabling benefit — the Gemba Walk proves the action contract is UI-independent | Live record's B8 is the **Gemba Walk** profile (`01a21af9-cfcd-73ab-8eff-39cab33f7525`, project GEMBA-WALK); the M3/M4 marketing B8 is seed-defined but has **no live profile** | `realised` (Gemba Walk): baseline 0, target 52 destinations, latest 59.0, delta +59.0 | [`B8.md`](B8.md) — the M3/M4 seed definition, with the collision named |
| B9 | W1 web presence | Website content authored and published through one governed path | Registered live (`01a27f47-4863-7268-b892-d3468bebd96b`, status `draft`) | `baselined` 2026-12-16; no post reading | [`B9.md`](B9.md) |
| B10 | M5A content creation | Content production (text, stills, audio) usable in campaigns | Registered live (`01a27f47-4899-7328-aeee-80f416ff1699`, status `draft`) | `baselined` 2026-12-16; no post reading | [`B10.md`](B10.md) |
| B11 | C1 measurement and improvement | Configuration improvement measured before adoption | Registered live (`01a27f47-48cc-7737-a4fd-3c90e580de5d`, status `draft`) | `baselined` 2026-12-16; no post reading | [`B11.md`](B11.md) |
| B12 | A1 agent layer | One governed integration boundary for the agent platform and its product application | Registered live (`01a27f47-48ff-7731-8531-75c4fb1eac5c`, status `draft`) | `baselined` 2026-12-16; no post reading | [`B12.md`](B12.md) |

The live record carries 18 benefit links, 4 benefit dependencies (B-LOOP → B3, B6 → B4, B7 → B1,
B8 → B2) and the profile statuses shown above; the profile `status` field, the realisation `state`
field and the benefit `realised` count are different axes and are reported separately.

## The B8 collision

Two different benefits carry the reference **B8**:

- **Seed definition (`seed/programme-definition.json`, `docs/plans/benefits/B8.md`):** B8 —
  *Marketing and sales outcomes for product applications* — the M3/M4 strategic benefit, measured
  through M1 baselines BL-01, BL-02, BL-03 and BL-05. It is `status: draft` in the documentation and
  has **no row in the live `benefit_profiles` record**.
- **Live record (`docs/design/data/msp.json`, `benefit_profiles`):** B8 —
  *Enabling benefit: the Gemba Walk proves the action contract is UI-independent, so a future UI
  change is a client change and never a backend change* — profile `01a21af9-cfcd-73ab-8eff-39cab33f7525`,
  project GEMBA-WALK, status `realized`, measured 59 destinations with a passing spec against a
  target of 52.

**Resolution (2026-12-16 owner default on issue #2841):** the reference is kept, not renumbered, so
existing M3/M4 references stay valid; the collision is documented here and in `B8.md` rather than
silently rewritten. Any consumer of "B8" must say which meaning it refers to: the studio's live
Benefits view renders the **live Gemba Walk profile**; the **M3/M4 marketing B8** is the seed
definition in [`B8.md`](B8.md). Renumbering the seed or the live profile is a governed change for a
follow-up decision, not a documentation edit.

## Draft profiles B9–B12

B9–B12 are complete profiles in `seed/programme-definition.json` and this directory, mapped to W1,
M5A, C1 and A1 respectively. The 2026-12-16 live snapshot registers all four as `draft` profiles
with baselined measurements and transitions (state `baselined`), no post reading yet; each profile
document carries a status note saying so.

## Re-linked map (A2, 2026-12-26)

The 12 seed profiles and the benefits map re-linked to real outputs — WBS deliverables or the
project's declared output categories — with the measured baselines and their measured-before-
transition assertion are in [`benefits-map-2026-12-26.md`](benefits-map-2026-12-26.md) and the
machine-checked `docs/plans/architecture/a2-trace-matrix.json` `benefits` (findings A2-F-04,
A2-F-18, A2-F-23).

## Related documents

- [`BENEFITS-STRATEGY.md`](BENEFITS-STRATEGY.md) — measurement methods, review cycle, roles and
  realization process.
- [`REALIZATION-PLAN.md`](REALIZATION-PLAN.md) — per-benefit transition, embedding and
  post-closure measurement.
- [`../PROGRAMME-PROGRESS.md`](../PROGRAMME-PROGRESS.md) — the dated live-record dossier (benefits
  section).
- [`../P0-programme-definition.md`](../P0-programme-definition.md) — the definition set's benefit
  requirement (§6).
- [`../CAPABILITY-PROGRAMME-DOSSIER.md`](../CAPABILITY-PROGRAMME-DOSSIER.md) — the project context
  each benefit maps to.
- [`../../design/Program_Architecture_and_Benefits_Realization.md`](../../design/Program_Architecture_and_Benefits_Realization.md)
  — the architecture-and-benefits realization study.
