---
document_id: "01a2757e-b775-7454-b212-3b54f27a62ef"
version: 1
title: "Evidence — T19F Forum bindings"
project: "T19F"
unit: "T19F"
category: "evidence"
published_at: "2026-12-14T17:05:09.868224+00:00"
---

# Evidence — T19F Decision-Forum Governance (retrospective, 2026-11-27)

## Claim

T19F binds the programme's decision forums to the governance record: policy changes are versioned and pinned, board sittings record per-seat decisions with `via='meeting'`, cadence slots materialise exactly one meeting, and the direct board path is unchanged.

## Evidence

`docs/evidence/t19f/live-gate-check.txt` records 13/13 PASS at 2026-11-27T00:10Z: the live project row is T19F; the v1-pinned meeting still resolves version 1; the forum type carries v1 and v2 with v2 active; the sitting's approval is approved and carries one decision row with `via.surface='meeting'` naming the chair seat; the materialised meeting names the cadence's forum type and slot and is non-cancelled. `docs/evidence/t19f/live-gate.json` carries the ids. The construction suites `meetings_authoring.rs` and `meetings_binding.rs` prove the same invariants on a clean database.

## Verification

The commands are `python3 scripts/t19f-live-gate-check.py --check` (the live gate), `cargo test -p conveyor-api --test meetings_authoring meetings_binding` and `node docs/design/scripts/check-v2.cjs` (the surface checks). The receipt for this pack is `docs/evidence/rework/T19F.json`, green on `acceptance/programme/T19F.toml` at the pinned snapshot.

## Links

The plan is `docs/plans/T19F-meeting-bindings.md`; the MSP/TOGAF/SAFe documents are `docs/plans/T19F/{msp-profile,architecture-design,safe-epic,artifact-register}.md`; the migration is `migrations/0073_meeting_bindings.sql`; the actions are in `crates/actions/src/{meetings,architecture,spine/mod}.rs`; the live gate is `scripts/t19f-live-gate-check.py`.

## Gap

The live gate's approval lookup does not page, so with 592 newer approvals it missed the sitting's row on 2026-11-27; the row is present and approved, and the instrument is fixed under T19F-R1 before the receipt is cited. The project remains active because the plan defers closure to the tranche-6 review; no closure is claimed here.
