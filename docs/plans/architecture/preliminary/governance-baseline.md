---
document: architecture/preliminary/governance-baseline
version: 2
status: adopted
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T9, P0
rationale: the Preliminary-phase architecture governance baseline adopted by the owner on 2026-12-19 (P-BA-06; Table B #4/#5) — the Architecture Board charter and Design Board hand-off, the six compliance categories mapped to the review level, the waiver/PDCA cycle, the full contract chain, and the integration of architecture governance and risk management in the governance & compliance capability.
---

# Governance baseline — Board, compliance, waivers, contracts

**Adopted by the owner on 2026-12-19** (`P-BA-06`; `Table B #4` and `#5`,
`DECISION-REGISTER.md` §2a/§2b on the #3100 package; decision date and adoption date 2026-12-19):
architecture governance, the six compliance categories, the waiver/PDCA cycle and the full
contract chain are adopted in `C-19 Architecture governance and compliance`, `C-02 Enterprise
architecture design (ADM)` and unit `C-U3`, and architecture governance and risk management are
integrated in the governance & compliance capability (#2983). No new action family is added;
the P3 review calendar (§4) is the one additive table, and every object below names the
existing row, action or receipt it rests on.

**Revision 2026-12-21 (#3153):** §2 and §7 record the prepared Design Board charter, the four
drafted governance procedures and the prepared publication evidence as prepared and
live-pending; no live row, approval or publication is claimed.

**Revision 2026-12-21 (#3153 P2):** §5 and §7 record the contract-to-contract trace link, the
Phase-G Statement-of-Intent gate (`architecture_soi_missing`) and the SoI Phase-G alignment as
implemented at the code/static-proof level and live-pending; no live receipt is claimed. The
prepared live proof is
[`../../../evidence/governance-baseline/soi-gate-live-proof-prepared.md`](../../../evidence/governance-baseline/soi-gate-live-proof-prepared.md)
(status pending).

**Revision 2026-12-21 (#3153 P3):** §4 and §7 record the stored waiver/PDCA review calendar
(`architecture_review_calendar`, migration `0280_waiver_review_calendar.sql`), its
waiver-lifecycle wiring and dashboard read, and the prepared live waiver evidence as pending;
no live waiver receipt is claimed.

**Revision 2026-12-29 (#3153 live acts, live read-back 2026-12-29):** §2, §4 and §7 record the
live state. The Design Board `governance_body` row is recorded `active` v2
(`01a2c1cb-3132-7949-aac4-8533df2058cc`), opened via `architecture.board_open` and convened by
`architecture.board_decide` (`subject_kind: "board"`, approved) under approval
`01a2c1cb-4350-773f-b223-89b50c097eff` (decision `decided_by_kind: rule` via delegation
`01a2757d-d272-74c5-ba5e-0c063c799f5b`, actor `01a1e8a7-8b23-76a9-9114-aafb95f7a545`) — requested
and decided by the same identity `01a1e8a7-…`, not an independent approval (independence rests
only on the delegation document `01a2757d-…`, whose `documents.publish` gate was requested by
`01a1cf1e-…` and approved by `01a1e8a7-…`). The
waiver/PDCA cycle was executed on 2026-12-29 on the M2 delivery contract
`01a26100-44bd-70f7-bd43-3d1701600ed8` (project `01a260f9-567f-7bf9-a803-d62df315f434`):
compliance review `01a2c1cb-8cbe-7880-bc06-7a7a6025ac60` (level `non_conformant`, reviewer
`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), waiver `01a2c1cb-9f0e-74bb-8364-75ab8fa9caad`
(active v1 → renewed v2 → closed v3, `closed_by` `01a1cf1e-09dd-7580-99cc-de395f3e86cc`,
`closed_at` 2026-12-29T12:34:45Z) and review calendar row
`01a2c1cb-9f46-7610-80d2-ddb4c49a081a` (stages `plan` → `do` → `check` → `act`, status
`completed`, version 4); `governance.dashboard` shows the `waiver_reassessment` commitment
completed and waivers `{total: 1, closed: 1}`. The governance procedures PR-ARCH-11…PR-ARCH-14
were published on 2026-12-26 (read back with `procedures.get`: status `published`, version 1,
lock_version 2; ids in §7). The residual live-pending items are the Design Board sitting gap
(no `meeting_type` row exists; quorum and sitting rules are not set by the adopted §2
hand-off) and the #3153 P2 Statement-of-Intent gate live proof
(`soi-gate-live-proof-prepared.md`, status pending).
Identities read back on 2026-12-29: the contract was requested by `01a1cf1e-…` and approved by
`01a1e8a7-…`; the review was recorded by `01a1e8a7-…` (reviewer, distinct from the contract
requester); the waiver owner `01a1cf1e-…` renewed and closed it (`closed_by` `01a1cf1e-…`) —
owner distinct from reviewer, but the same identity owned, renewed and closed it (not dual
control); the Design Board decide was requested and decided by the same identity `01a1e8a7-…`
(not an independent approval; `docs/evidence/architecture-buildout/arch-governance-reopen-2026-12-29/identities.json`).

## 1. Architecture Board charter

**Scope boundary — the TOGAF standard's own evolution.** The Board and this governance baseline
govern the enterprise's own architecture records; they do not govern the TOGAF standard's own
evolution (The Open Group Architecture Forum, how TOGAF's own artefacts change). That absence is
expected scope, not a gap — the artefacts are there; the framework's governance is missing.

The Board is recorded as a live `governance_body(kind='architecture_board')` row: key
`conveyor-architecture-board`, id `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, status `active`,
version 2 (`docs/evidence/audit-2904/t4-board-decide.out`; schema
`migrations/0054_architecture.sql:75-101`).

| Charter field | Content |
|---|---|
| **Purpose and authority** | The board governs the conveyor programme's architecture. It supports the architecture roadmap and assesses proposed changes against it, and applies the architecture principles where the roadmap is incomplete (owner deck 1 slide 11). It adopts the principles catalogue and the tailored ADM profile, approves architecture contracts, and accepts or rejects waivers. It develops an approved change into a solution architecture and submits it to the **Design Board** before implementation. |
| **Membership** | Chair: the programme owner. Positions: programme architect, domain architect, delivery lead — **positions, not persons**; the programme architect position is held by the maintainer sessions under the owner's authority. `SPEC_V2 §8.1` names the TOGAF membership profile: enterprise architects, the CIO, business-unit leaders. |
| **Commissioning authority** | The programme owner (the sponsor and decision-maker; P0's governance row). |
| **Decision limits** | Approves `principles_catalog`, `adm_profile`, `architecture_contract`, `architecture_waiver`. **Cannot** approve a gate it requested; **cannot** waive a deviation it owns. Quorum: the chair. Every decision is recorded with the evidence it was taken on. |
| **Triggers** | Meets at each tranche review and on a contract request (live charter). Deck-typical triggers: a new CIO, cloud strategy, weak business–IT alignment, renewed enterprise architecture, or a complex organisation-wide solution (deck 1 slide 11). |

**Mechanics (as built).** `architecture.board_open|get|list|decide|sit_open|sit_decide`
(`crates/actions/src/architecture.rs`). `board_decide` records the decision through
`decide_board_tx`, which writes the `approval` / `approval_decision` rows directly
(`crates/store/src/architecture.rs`); the Board's standing sitting `board_sit_open` /
`board_sit_decide` composes `meetings.open` / `meetings.close_item` (`decide_board_sitting_tx`).
(`SPEC_V2 §8.1` describes `board_open|get|decide` as macros over `meetings`; the as-built
`board_decide` uses the approval primitives directly and `board_sit_decide` the meeting — a
recorded discrepancy.) A draft board can only decide about itself and its self-approval requires a
non-empty charter, commissioning authority and members (`decide_board_tx`). Live decisions exist:
contract board decision (`docs/evidence/audit-2904/contract-board-decision.md`) and the PF-1
principles approval (`docs/evidence/t9-live/pf1-20261211T114712Z.json`).

## 2. Design Board hand-off

The schema permits `governance_body.kind = 'design_board'` alongside `architecture_board` and
`other` (`migrations/0054_architecture.sql:80`; `open_body_tx` validates the kind). The hand-off
(owner deck 1 slides 11 and 16):

- the Architecture Board develops an **approved change** into a solution architecture and
  **submits it to the Design Board before implementation**;
- a **Request for Architecture Work** is the business request with its Lean Canvas, **reviewed by
  the Design Board** (§5, contract kind `request_for_architecture`);
- the Design Board owns solution design and delivery commitments on the `delivery_contract`
  (deck 1 slide 16).

**As built — live, active (read back 2026-12-29).** The Design Board `governance_body` row is
recorded live: id `01a2c1cb-3132-7949-aac4-8533df2058cc`, kind `design_board`, key
`conveyor-design-board`, status `active`, version 2. The hand-off above is adopted and the
charter (never invented) is recorded in [`design-board-charter.md`](design-board-charter.md):
opened through `architecture.board_open` (`kind: design_board`, three member positions/seats —
not named persons, commissioning authority owner-supplied at the live act) and convened by its
own approved `architecture.board_decide` (`subject_kind: "board"`, `decision: "approved"`)
under approval `01a2c1cb-4350-773f-b223-89b50c097eff` (decision `decided_by_kind: rule` via
delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`, actor
`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). The decision limits carry the §2 hand-off with
`quorum` and `sitting_rules` recorded as "not set by the adopted §2 hand-off"; no `meeting_type`
row exists, so a sitting is not yet possible (recorded gap, §7). The governance procedures for
compliance review, waiver and PDCA review calendar, phase advance and Board lifecycle were
published on 2026-12-26 as PR-ARCH-11…PR-ARCH-14 in
[`../../procedures/architecture-and-pm-procedures.md`](../../procedures/architecture-and-pm-procedures.md)
(read back with `procedures.get`: status `published`, version 1, lock_version 2; ids in §7),
with the publication evidence recorded live in
[`../../../evidence/governance-baseline/procedures-publication-prepared.md`](../../../evidence/governance-baseline/procedures-publication-prepared.md).

## 3. Six compliance categories mapped to the review level

The review records the Open Group relationship between the project and the architecture
specification (`deck 1 slide 13`; vocabulary `crates/domain/src/architecture.rs`
`COMPLIANCE_LEVELS`; schema CHECK `migrations/0054_architecture.sql:252-254`):

| TOGAF compliance category | Definition (owner deck 1 slide 13) | `architecture_compliance_review.level` |
|---|---|---|
| **Irrelevant** | No features in common; the question of conformance does not arise. | `irrelevant` |
| **Consistent** | Common features follow the specification; some specified features missing, extra features exist. | `consistent` |
| **Compliant** | Some specified features missing, but all implemented features are covered by and in accordance with the specification. | `compliant` |
| **Conformant** | All specified features implemented in accordance with the specification, but some more features are implemented not in accordance with it. | `conformant` |
| **Fully Conformant** | Full correspondence; all specified features implemented in accordance, no uncovered features. | `fully_conformant` |
| **Non-conformant** | Any of the above where some specified features are implemented not in accordance. | `non_conformant` |

**Enforcement (as built).** `architecture_compliance_review`
(`migrations/0054_architecture.sql:247-279`): one review per `(tenant, project, contract)` (UNIQUE
`migrations/0054_architecture.sql:270`) and a one-outcome partial index
(`migrations/0107_architecture_integrity.sql:28-30`); the review action
refuses a reviewer who is the contract requester; the Phase-G design gate `assert_phase_g_tx`
(`crates/store/src/architecture.rs`) requires a **live `delivery_contract`**, its one review, and
an **active unexpired waiver** when the level is `non_conformant` or `irrelevant`. Live: 23
reviews applied (`docs/evidence/live-contract-reviews/20261204T180500Z/summary.json`, levels
`compliant`/`consistent`); coverage gap **G-07**: 100 of 151 live contracts carry no review
(measured 2026-12-16; PT-2).

## 4. Waiver, risk acceptance and the PDCA cycle

The waiver is `architecture_waiver` (`migrations/0054_architecture.sql:281-306`): accepting owner
`owner_user_id NOT NULL`, `reason`, `cost_impact`, `risk_impact`, `reassessment_at NOT NULL`,
`status active|expired|closed`. Actions: `architecture.reviews_waive`, `architecture.waivers_list`,
`architecture.waivers_renew`, `architecture.waivers_close`. `reviews_waive` refuses the acting contract requester as the
waiving actor (`409 requester_is_waiver_owner`) and refuses the review's own reviewer (as actor
or named accepting owner); the accepting owner is distinct from the reviewer and may be the
contract requester; it requires a standing `delegation_ref` on the review, and requires an
approved **Architecture Board** decision about the review when the risk is high or unknown
(`approval_id`).

**The PDCA governance cycle** (owner deck 1 slides 13 and 51):

| Step | The practice |
|---|---|
| **Plan** | Identify the deviation from the architecture specification; decide the response: reject the proposed change, mitigate the deviation, or accept it for a defined period through a waiver; schedule the review calendar. |
| **Do** | Record the compliance review with one level; record the waiver with its accepting asset owner, reason, cost and risk and reassessment date; the asset owner accepts the risks of the deviation (`deck 1 slide 51`). |
| **Check** | Reassess the waiver at `reassessment_at` and renew it with a new future date when the deviation continues (calendar stage `check`); the review calendar (example: six risk reviews a year, `deck 1 slide 51`) drives when each waiver and risk is reviewed. |
| **Act** | Close the waiver (`waivers_close`, calendar stage `act`) or renew it when the deviation continues; escalate to the Board where the decision limit applies; require remediation where the deviation is not accepted. |

**Stored review calendar (as built, #3153 P3).** Migration
`0280_waiver_review_calendar.sql` adds the tenant-scoped `architecture_review_calendar` table
(ENABLE + FORCE RLS, tenant policy): one row per waiver linkage (`waiver_id`), `next_review_at`,
`pdca_stage` CHECK `plan | do | check | act`, `cadence`, `owner_user_id`, `reviewer_user_id`,
`status` (`scheduled | active | completed | cancelled`), `version` and timestamps. The waiver
lifecycle owns the stage: `architecture.reviews_waive` → `waive_tx` records the row at stage
`plan` (scheduled) and advances it to `do` (active) as the waiver is recorded, with lifecycle
events carrying `plan` then `do`; `architecture.waivers_renew` → `renew_waiver_tx` advances it
to `check` with the new reassessment date; and `architecture.waivers_close` → `close_waiver_tx`
advances it to `act` as `completed`, so the stored lifecycle exercises `plan` → `do` → `check`
→ `act`. A tenant-scoped read (`list_review_calendar_tx`) returns the calendar (optional
project/programme scope), and `governance.dashboard` commitments carry each scheduled, active
or completed calendar row in the existing `CommitmentOut` shape (kind `waiver_reassessment`,
subject_kind `review_calendar`, title ending in the PDCA stage; a completed row stays readable
with status `completed`). The cycle is exercised by the source tests
(`crates/actions/tests/governance_waiver.rs`) and the static harness
(`scripts/ci/tests/governance_followup.sh GOVP.3`).

**Live waiver cycle (executed 2026-12-29).** The stored lifecycle was exercised live on the M2
delivery contract `01a26100-44bd-70f7-bd43-3d1701600ed8` (project
`01a260f9-567f-7bf9-a803-d62df315f434`): `architecture.reviews_record` recorded compliance
review `01a2c1cb-8cbe-7880-bc06-7a7a6025ac60` (level `non_conformant`, reviewer
`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), `architecture.reviews_waive` recorded waiver
`01a2c1cb-9f0e-74bb-8364-75ab8fa9caad` (accepting owner
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`, active v1, reassessment 2027-03-31),
`architecture.waivers_renew` advanced it to active v2 (reassessment 2027-06-30) and
`architecture.waivers_close` closed v3 (`closed_by` the accepting owner, `closed_at`
2026-12-29T12:34:45Z, with `closure_evidence`). The `architecture_review_calendar` row
`01a2c1cb-9f46-7610-80d2-ddb4c49a081a` advanced through the stored stages `plan` → `do` →
`check` → `act` (status `completed`, version 4), the lifecycle events carry the four stages,
and `governance.dashboard` serves the `waiver_reassessment` commitment completed
(`subject_kind: review_calendar`) with waivers `{total: 1, closed: 1}`. The live read-back is
recorded in
[`../../../evidence/governance-baseline/waiver-pdca-live-proof-prepared.md`](../../../evidence/governance-baseline/waiver-pdca-live-proof-prepared.md)
(live read-back 2026-12-29). `docs/evidence/claims.json` marks `architecture.waivers_close`
and `architecture.waivers_renew` PROVEN with write-run receipts (run 51771646340, revision
`9881ea20ab0057c52ea82ca6874d13d18b2c3a61`, 2026-12-25). No PDCA practice text existed before
this page; the review-calendar schedule is now a stored row.

## 5. The contract chain

`architecture_contract` carries the four TOGAF contract kinds across the ADM
(`migrations/0054_architecture.sql:103-142`; `crates/domain/src/architecture.rs` `CONTRACT_KINDS`;
`SPEC_V2 §8.1`).

| Contract kind | Phase / point | Responsibility (deck 1 slide 16) | Live profile mapping | Actions |
|---|---|---|---|---|
| `statement_of_architecture_work` — Statement of Architecture Work | Phase A | Review in the architecture forum — assignment, scope, responsibilities, acceptance criteria; a live SoAW alone does not open the design gate | `a` | `architecture.contracts_request\|get\|list\|approve\|supersede` |
| `delivery_contract` — Delivery Contract | After Phase F | Solution design and delivery commitments — the compliance-review subject; opens the design gate | `f` | same |
| `statement_of_intent` — Statement of Intent | Phase G | Usage agreement with the asset owner — intended use and measures of effectiveness | `g` | same |
| `request_for_architecture` — Request for Architecture Work | Phase H | Business request with its Lean Canvas, reviewed by the Design Board | `h` | same |

**Chain mechanics (as built).** One live contract per `(tenant, project, kind, phase_code)
(unique live index `architecture_contract_live_idx`, `migrations/0054_architecture.sql:134-136`); a contract change is a new version via `contracts_supersede` and re-opens its gate; an
approved contract body is immutable; `architecture.phases_advance` consults
`adm_profile.contract_kinds[phase]` (live profile `conveyor-software-delivery` v3:
`a→statement_of_architecture_work`, `f→delivery_contract`, `g→statement_of_intent`,
`h→request_for_architecture`, `docs/evidence/t9-live/architecture-reads-20261210T194140Z.json`).
All four kinds appear live (`docs/evidence/asset-authoring/programme/20261204T144717Z/`).

**Contract-chain link and Statement-of-Intent gate (implemented, live-pending).** Contract
approval (`approve_contract_tx`) writes the four-kind chain as a `trace_link` edge between
`architecture_contract` ends — the live predecessor to the approved successor, kind `derives`:
`request_for_architecture` → `statement_of_architecture_work` → `delivery_contract` →
`statement_of_intent` — tolerating an existing edge so a re-approval never duplicates it. The
Phase-G gate `assert_phase_g_tx` additionally requires a live `statement_of_intent` contract for
the project; a missing or unlive SoI refuses with `ArchitectureRule::StatementOfIntentMissing`
(action error `409 architecture_soi_missing` on `architecture.phases_advance` and
`pm.route_gate`'s design gate). T9 §4.3 and `docs/SPEC_V2.md` §8.1 align the SoI to Phase G, the
live profile's `contract_kinds.g = statement_of_intent`. The source tests and the static harness
(`scripts/ci/tests/governance_followup.sh GOVP.2`) cover the link and the refusal; no live
receipt of the new gate or link is claimed — the live proof is prepared and pending in
[`../../../evidence/governance-baseline/soi-gate-live-proof-prepared.md`](../../../evidence/governance-baseline/soi-gate-live-proof-prepared.md).

## 6. Integration in the governance & compliance capability (#2983)

The governance & compliance capability built on 2026-12-18 is the action family in
`crates/actions/src/compliance.rs` and `crates/store/src/compliance.rs`: obligations, controls and
their mapping, assessments and control tests, findings with CAPA actions, and time-boxed
exceptions opened against an existing `approval` row (gate `compliance_exception`); governance
lifecycle over `governance_body` (`governance.bodies_update`, `governance.dashboard`) and policy
review metadata (`governance.policies_list|policies_set_review`). Risk management sits beside it:
the programme risk register is `project_register_item(kind='risk')` scoped to a project **or** a
programme with `review_at` and `response` (`migrations/0088_programme_risk_register.sql`),
`pi_risk` (`migrations/0146_safe_cadence.sql`), and the actions `risks.dashboard` and
`pi_risks.create|get|list|update`.

| Architecture governance object | Governance & compliance / risk surface |
|---|---|
| Architecture Board (`governance_body` kind `architecture_board`) | `governance.bodies_update`; `governance.dashboard` lists boards and decisions |
| Compliance review and waiver (`architecture_compliance_review`, `architecture_waiver`) | shown through the governance dashboard; a non-conformance finding can be recorded as a compliance finding/CAPA (`compliance.findings_*`, `compliance.capa_*`) |
| Deviation risk (waiver `cost_impact` / `risk_impact`; high/unknown risk needs a Board approval) | the risk register (`project_register_item` kind `risk`, `review_at`) and `risks.dashboard`; the waiver's reassessment date is its review date |
| Design Board / contract chain | `governance_body(kind='design_board')` kind permitted; `architecture_contract` kinds; the compliance-exception gate `compliance_exception` is an approval, distinct from an architecture waiver |

The integration adopted here is this mapping: architecture governance objects are carried by the
same governance & compliance capability (bodies, policies, findings, exceptions) and the same
risk register; no parallel governance or risk store is created.

## 7. Open gaps

- Design Board `governance_body` row: **live `active` v2** `01a2c1cb-3132-7949-aac4-8533df2058cc`
  since 2026-12-29 (charter in [`design-board-charter.md`](design-board-charter.md)); the
  residual gap is the sitting — no `meeting_type` row exists for `conveyor-design-board`, so a
  sitting is not yet possible, and `quorum` / `sitting_rules` are not set by the adopted §2
  hand-off.
- Waiver/PDCA cycle: **live-executed 2026-12-29** — compliance review
  `01a2c1cb-8cbe-7880-bc06-7a7a6025ac60` (`non_conformant`), waiver
  `01a2c1cb-9f0e-74bb-8364-75ab8fa9caad` (active v1 → renewed v2 → closed v3) and review
  calendar row `01a2c1cb-9f46-7610-80d2-ddb4c49a081a` (stages `plan` → `do` → `check` → `act`,
  status `completed`, version 4) on the M2 delivery contract
  `01a26100-44bd-70f7-bd43-3d1701600ed8`; `governance.dashboard` waivers `{total: 1, closed: 1}`.
  The live read-back is recorded in
  [`../../../evidence/governance-baseline/waiver-pdca-live-proof-prepared.md`](../../../evidence/governance-baseline/waiver-pdca-live-proof-prepared.md)
  (live read-back 2026-12-29); `docs/evidence/claims.json` marks `waivers_close` and
  `waivers_renew` PROVEN with write-run receipts. The review calendar is stored
  (`architecture_review_calendar`, migration `0280_waiver_review_calendar.sql`).
- Contract chain link and SoI gate: implemented in code (P2 — chain `trace_link` edge, live
  `statement_of_intent` required by `assert_phase_g_tx`, T9 §4.3 and SPEC_V2 aligned to Phase G);
  live proof is pending in
  [`../../../evidence/governance-baseline/soi-gate-live-proof-prepared.md`](../../../evidence/governance-baseline/soi-gate-live-proof-prepared.md)
  (status pending; no live receipt).
- G-07: 100 of 151 live contracts carry no compliance review (PT-2; measured 2026-12-16; one
  review recorded 2026-12-29).
- The governance procedures for compliance review, waiver and PDCA review calendar, phase
  advance and Board lifecycle were published on 2026-12-26 as PR-ARCH-11…PR-ARCH-14 in
  `docs/plans/procedures/architecture-and-pm-procedures.md` (read back with `procedures.get`:
  status `published`, version 1, lock_version 2): PR-ARCH-11
  `01a2b152-adcf-7900-b821-e2dde0eebdb2`, PR-ARCH-12
  `01a2b152-c2a0-7566-892d-aa4fb630e690`, PR-ARCH-13
  `01a2b152-d687-7a9e-b332-edcddda0795c`, PR-ARCH-14
  `01a2b152-eab0-7ba8-843e-ba4e7f17a2ca`. The live publication evidence is
  `docs/evidence/governance-baseline/procedures-publication-prepared.md` (live read-back
  2026-12-29).
