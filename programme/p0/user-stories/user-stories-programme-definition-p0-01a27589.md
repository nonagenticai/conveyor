---
document_id: "01a27589-5405-72e6-ac24-5a06b5754c33"
version: 1
title: "User stories — Programme definition (P0)"
project: "P0"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:32:39.163885+00:00"
---

# User stories — Programme definition (P0)

## Personas

- **The sponsoring group** — owns the mandate and the business case; accepts the definition set.
- **The SRO / programme manager** — runs the tranches, the plan and the end-of-tranche reviews.
- **The PMO lead** — keeps the registers, the change control and the assurance calendar.
- **The programme architect** — owns the blueprint, the ADM profile and the artefact standard.
- **The BCM** — owns the benefit profiles, the benefits map and realization.
- **The delivery project leads** — T1–T19 and S00–S21 consume the brief template and the inception standard.
- **The public reader** — reads the published definition set on the design site.

## Stories

- As the sponsoring group, I want the mandate, programme brief, blueprint and business case accepted, so that the programme has a contract before T1–T19 start.
- As the programme manager, I want the projects dossier and the tranche plan, so that the 50 projects have a sequence, entry/exit criteria and review dates.
- As the BCM, I want one benefit profile per benefit and a map to each strategic objective, so that realization is measurable.
- As a delivery lead, I want the project brief template and the per-project inception standard, so that my brief and my first two claims are defined.
- As the programme architect, I want the architecture capability baseline — principles, ADM profile, artefact standard, board charter, maturity and skills — so that architecture work is tailored and gated.
- As the public reader, I want the definition set published on the design site, so that the programme's claims are inspectable.

## Scenarios

- Given the seed carried 47 projects and no definition project, when P0 landed, then P0 is a tranche-0 project and T1–T19 carry `blocked_by: [P0]`.
- Given the definition set, when each artefact is composed with its category, then it appears in the record with its own document and public page.
- Given a delivery project blocked by P0, when a run starts, then the start gate refuses until P0 is accepted.
- Given the live tenant, when `projects.create` is invoked for P0, then P0's board exists and the project reads back.
- Given the architecture pack, when the governance chain runs, then every artefact carries the standard's metadata and at least one link.

## Verify

- `cargo test -p conveyor-store seed_programme` — the seed is idempotent and carries P0.
- `python3 scripts/build-coverage.py --check` — P0 is tranche 0 and T1–T19 are `blocked_by: [P0]`.
- `python3 scripts/check-output-standard.py` — the P0 class carries its 21 categories.
- `python3 scripts/audit-programme-conformance.py --self-test` — the conformance contract holds.
- The published definition set and the P0 pages in `docs/design/docs/standards/`.

## Links

- Plan: `docs/plans/P0-programme-definition.md` §1, §3, §8.
- Units: #120 (project and gate), #121 (definition set), #122 (reuse map and architecture pack).
- Record: the P0 project row and its published outputs.

## Notes

Reconstructed from the programme record on 2026-11-28 for standard v4. The definition set was accepted in tranche 0; this document is the Delivery narrative the standard asks for, not a new claim.
