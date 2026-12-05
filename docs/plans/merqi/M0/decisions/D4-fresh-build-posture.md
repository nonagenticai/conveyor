---
document: merqi/M0-decisions/D4-fresh-build-posture
version: 1
status: draft
project: M0
category: decision
owner: programme-architect
reviewer: SRO
review_date: 2027-01-15
---

# D4 — Fresh-build posture: the four repositories are inputs, not platforms

## Context

The pack carried D3 (2026-12-04): Twenty reuse as the working assumption, growth refactored in
place, the CRM fork depth decided at M6. The owner then asked the bottom-line question — whether
`sales_app`, `marketing`, `growth` and `twenty` should simply be read as input for a new build in
conveyor rather than kept as runtime systems — and answered it in the 2026-12-04 interview.

## Decision

**Decided by the owner, 2026-12-04.** The four repositories are **read-only inputs** to the M1
as-is audit. Conveyor gains **no runtime dependency** on any of them. The marketing, sales and CRM
capability is rebuilt in Rust inside conveyor as actions, aggregates, procedures, documents, boards
and typed cards.

**Default no to Twenty and growth.** M6 may reopen the question only if M1 measures a CRM fact or a
growth surface that conveyor's typed-card model and its existing governance primitives cannot carry
cheaply. A reopen is a recorded decision with the measured cost; it is not a default and not a
platform assumption.

**The old applications are left untouched operationally.** No freeze, no archive, no traffic change,
no data migration and no decommission by this programme. Conveyor simply does not depend on them.
M1 still reads all four sources, with the owner supplying read-only access.

**Project consequences.** M6 is re-scoped from "growth refactor and Twenty dependency" to "native CRM
cards plus the confirmed autonomy-governance gap" (see `M0/autonomy-governance-coverage.md`); if the
coverage note finds no gap, M6 retires and its remaining card work folds into M3/M4. M7 is re-scoped
to retirement of the remaining w2v services only (D2 unchanged); it does not decommission the old
sales or marketing applications. The benefit candidate "duplicated surfaces retired" is withdrawn
(the old surfaces are not retired); the flow baselines remain.

## Consequences

- D3's working assumption is superseded in part; D3 stays the factual record of what Twenty and
  growth offer.
- M2 designs native only: no Twenty GraphQL or workspace binding, no growth host, no SSO overlay,
  no workspace provisioning, no fork maintenance.
- M1's source access is the kickoff blocker: the three applications, the public Twenty checkout and
  the w2v stack are read, cited and disposed; an inaccessible source is a blocker, not `unverified`.
- The reuse map's CRM rows become input rows; no external system of record is introduced.
- The programme cannot claim a benefit from retiring surfaces it leaves running; the measurable
  benefits are the marketing/sales flow measures in `M0/programme-brief.md` §2.

## Evidence

- Owner answers, 2026-12-04 (this session): "Input only, fresh build"; "Default no, reopen on
  evidence"; "Leave untouched".
- `M0/decisions/D3-twenty-and-growth.md` — the factual description of Twenty and growth.
- `M0/autonomy-governance-coverage.md` — the measured coverage that bounds what "reopen" could mean.
- The action census and the migrations carry no growth or Twenty family; the capability is designed
  as conveyor actions (measured in the coverage note's sources).

## Alternatives

- **Strangler migration** — keep the old apps running and replace capability slice by slice.
  Rejected: the owner chose a fresh build with no runtime dependency, and coexistence is the cost the
  decision removes.
- **Twenty and growth as platforms** — the prior working assumption. Rejected as the default; a
  measured M1 case is the only reopen.
- **Drop the four from scope entirely** — not chosen: M1 still harvests facts, flows and content;
  input-only is not "ignore".
- **Freeze or archive the old apps now** — rejected: the owner chose "leave untouched"; no
  operational change is made.

## Links

- `D3-twenty-and-growth.md` (amended in part by this record)
- `D5-marketing-sales-operating-model.md`
- `D6-design-first-delivery.md`
- `../autonomy-governance-coverage.md`
- `../reuse-and-dependency-map.md` §3
- `../briefs/M1-as-is-analysis.md`, `../briefs/M6-growth-and-twenty.md`,
  `../briefs/M7-cutover-decommission.md`
