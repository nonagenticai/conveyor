---
document_id: "01a26624-feb9-77d2-854b-01f9064d1a48"
version: 1
title: "Tranche 8 review — continue, and tranche 9 authorised"
project: "P0"
unit: "tranche-8"
category: "tranche-review"
published_at: "2026-12-11T18:05:22.146562+00:00"
---

# Tranche 8 review — continue, and tranche 9 authorised

Recorded on the live record at 2026-11-30T06:12:12Z as review `01a22b15-203b-76d3-b396-cfbe9e57aca2`
(decision `continue`), under the `tranches.review` gate approval `01a22b14-ab10-7f86-a660-cb7f12565253`.
The reviewer of record is the distinct delegate `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, acting as a
rule under the published standing delegation `01a2021d-cca2-757c-bfc2-21bd4e4b6d85`.

## Evidence

The exit was measured at the deployed head `d23efc0e854d0a0c643dc590155035be4fdc33df` (snapshot
generated 2026-11-29T21:45:45Z, migration 116, manifest sha256 `8e05e273…`). Every member is green
and fresh at that head:

| Member | State | Checks | Receipt |
|---|---|---|---|
| S06d | closed | 18/18 | `docs/evidence/rework/S06d.json` |
| S13 | closed | 18/18 | `docs/evidence/rework/S13.json` |
| S19 | active (by its own instrument) | 16/16 | `docs/evidence/rework/S19.json` |

`scripts/check-tranche-exit.py --tranche 8` exits 0 with `ready: true`. The conformance audit at the
same snapshot reports **zero** open packages of any severity for S06d, S13 and S19; the
programme-wide counts (P0 9 / P1 40 / P2 3) sit on later-tranche subjects.

Baselines: the three programme baselines — management `01a1fba9-308c-7cde-9d00-edb7f483f3af`,
governance `01a1fba9-9afd-72e3-b41b-dc4287153c35`, boundary
`01a1fba9-d095-757c-91ed-afd21ecfa960` — and the nine project baselines of the three members
(scope, schedule and cost each, all approved).

Blueprint alignment: each member's delivery contract is board-approved by a decision whose approver
differs from the requester, and each Phase-G review is `compliant` and cites a published delegation:
S06d contract `01a2292f-381b-78ab-8da2-53c67441b256` / review
`01a22930-66be-7a47-a273-f6fa6d503d5b`, S13 contract
`01a22938-6c71-770e-93c7-2ac3aba71dcf` / review `01a22939-a6bd-7ead-bcad-ff1cad4e15ae`,
S19 contract `01a22941-06d6-7d24-bead-8ce9762d54c1` / review
`01a22942-8b1e-716b-87f1-5eb8830dd84f`. S06d and S13 close through a distinct-approver closure
gate; no member carries an active waiver.

## Benefit status

Eight benefit profiles are on the record: B1, B2, B4, B5, B6 and B7 active; B3 and B8 draft. Nine
measurements and eight realisation rows exist. This review makes no realisation claim — unmeasured
stays unmeasured — and the tranche's enabling benefits (B1 auditable decisions, B3 self-development,
B6 predictable delivery) are enabled by the delivered receipts, not measured by this act.

## Risk and issue register

The register carries 562 rows, of which 107 are project-owned risks; 96 are open and none is closed.
The ten risks of the three members are open:

- **S06d** — the close sweep's notification half can lose a closure notice; a webhook sender can
  replay a command when a business refusal is read as a serve; migration 0038 lifts FORCE RLS on
  membership for the service-identity backfill.
- **S13** — the reusable workflow catalogue was unshipped (this tranche ships it); the bus delivery
  proof is CI-only in this environment; the laya request shape is unpinned until the first live call.
- **S19** — S16's inference ledger is planned and not built, so cost derivation has no source; a
  silently substituted served model invalidates every comparison; without the tick finaliser a run
  stays running after its last case; case text is untrusted input and reaches a rendered frame.

None of these ten rows currently names an owner job on the record; they remain open into tranche 9
rather than being closed by this review.

## Decision

**Continue.** The sponsoring group recorded `continue` at 2026-11-30T06:12:12Z — review id
`01a22b15-203b-76d3-b396-cfbe9e57aca2`, gate approval `01a22b14-ab10-7f86-a660-cb7f12565253`
(requester `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` ≠ approver
`01a1e8a7-8b23-76a9-9114-aafb95f7a545`, a `rule` under delegation
`01a2021d-cca2-757c-bfc2-21bd4e4b6d85`). Tranche 8 is closed and tranche 9 is authorised with
authorisation review id `01a22b15-203b-76d3-b396-cfbe9e57aca2`.
